// Ported from ArbitraryConformanceTest.kt. Upstream compares with graphql-java. Here, `Reference` executes
// the same random operations, as simply as the specification describes it.
use std::collections::BTreeSet;
use std::hash::{DefaultHasher, Hash, Hasher};

use apollo_compiler::ast::{Definition, Directive, Document, Field, FragmentDefinition, Selection, Type, Value};
use apollo_compiler::collections::IndexMap;
use apollo_compiler::schema::ExtendedType;
use apollo_compiler::Node;
use serde_json::{json, Map, Value as JsonValue};
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_value::EngineValue;
use vd_engine_api::resolved_engine_object_data::ResolvedEngineObjectData;
use vd_engine_api::result_path::ResultPath;
use vd_engine_api::viaduct_data_fetching_environment::ViaductDataFetchingEnvironment;
use vd_shared_deferred::deferred::CompletableDeferred;

use super::execution_selection_set_test::Generator;
use super::execution_test_helpers::{data, error, later, Setup};
use super::{object_type, plain_schema};

const SDL: &str = "type Query { s(n: Int = 7): String a: A b: B! c: C i: I u: [U] j: [J!] l: [[I!]!] }
    interface I { s(n: Int = 7): String i: I u: U r: String! }
    interface J { j: J t: String }
    type A implements I { s(n: Int = 7): String i: I u: U r: String! a: A! b: [B!] l: [[J]] }
    type B implements I & J { s(n: Int = 7): String i: I u: U r: String! j: J t: String c: C! m: [String!]! }
    type C implements J { j: J t: String u: [U]! }
    union U = A | B | C";

/// What a fetcher gives for a field. It depends on nothing but the place in the response, the arguments and a seed.
enum Made {
    Null,
    Text(String),
    Object(String),
    List(Vec<Made>),
}
fn hash(parts: impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    parts.hash(&mut hasher);
    hasher.finish()
}
/// One of `limit` cases. The salt makes independent decisions.
fn chance(hash_of_field: u64, salt: &str, limit: u64) -> bool {
    hash((hash_of_field, salt)) % limit == 0
}
fn make(schema: &EngineSchema, ty: &Type, hash_of_field: u64) -> Made {
    if chance(hash_of_field, "null", 15) {
        return Made::Null;
    }
    if ty.is_list() {
        let items = 0..hash((hash_of_field, "length")) % 4;
        return Made::List(items.map(|index| make(schema, ty.item_type(), hash((hash_of_field, index)))).collect());
    }
    let name = ty.inner_named_type().as_str();
    if name == "String" {
        return Made::Text(format!("{hash_of_field:x}"));
    }
    let objects: Vec<_> = ["A", "B", "C"].into_iter().filter(|object| applies(schema, name, object)).collect();
    Made::Object(objects[hash((hash_of_field, "type")) as usize % objects.len()].into())
}
/// Whether the object type is the type, or one of its implementations or members.
fn applies(schema: &EngineSchema, type_name: &str, object: &str) -> bool {
    let is_member = match schema.schema().types.get(type_name) {
        Some(ExtendedType::Union(union)) => union.members.iter().any(|member| member.name.as_str() == object),
        _ => false,
    };
    let implements = &schema.schema().get_object(object).unwrap().implements_interfaces;
    type_name == object || is_member || implements.iter().any(|interface| interface.name.as_str() == type_name)
}
fn hash_of_field(seed: u64, path: &ResultPath, type_name: &str, field: &str, n: Option<&JsonValue>) -> u64 {
    hash((seed, path.to_string(), type_name, field, n.map(ToString::to_string)))
}

/// The engine, with a fetcher for every field.
fn setup(schema: &EngineSchema, seed: u64) -> Setup {
    let mut setup = Setup::new(SDL);
    for type_name in ["Query", "A", "B", "C"] {
        for (name, field) in &schema.schema().get_object(type_name).unwrap().fields {
            let (schema, ty, name) = (schema.clone(), field.ty.clone(), name.clone());
            setup = setup.fetch(&format!("{type_name}.{name}"), move |environment| {
                let n = environment.shared_arguments().get("n");
                let hash = hash_of_field(seed, environment.path(), type_name, &name, n);
                if chance(hash, "failure", 15) {
                    return Err(error("failed"));
                }
                let made = to_engine_value(&schema, make(&schema, &ty, hash));
                if chance(hash, "sync", 2) {
                    return Ok(crate::value::Value::Sync(made));
                }
                let result = CompletableDeferred::new(None);
                let deferred = result.deferred();
                tokio::spawn(async move {
                    for _ in 0..hash % 5 {
                        tokio::task::yield_now().await;
                    }
                    result.complete(made);
                });
                later(deferred)
            });
        }
    }
    setup
}
fn to_engine_value(schema: &EngineSchema, made: Made) -> EngineValue {
    match made {
        Made::Null => EngineValue::Null,
        Made::Text(text) => json!(text).into(),
        Made::Object(name) => ResolvedEngineObjectData::builder(object_type(schema, &name)).build().into(),
        Made::List(items) => items.into_iter().map(|item| to_engine_value(schema, item)).collect::<Vec<_>>().into(),
    }
}

struct Reference<'a> {
    schema: &'a EngineSchema,
    seed: u64,
    fragments: IndexMap<&'a str, &'a Node<FragmentDefinition>>,
    variables: &'a Map<String, JsonValue>,
    /// The paths of the errors.
    errors: BTreeSet<String>,
    /// The paths of the values that are null because something below them is.
    nulled: BTreeSet<String>,
}
/// A null where none is allowed.
struct Bubbles;
type Fields<'a> = IndexMap<&'a str, Vec<&'a Field>>;

impl<'a> Reference<'a> {
    fn value(&self, value: &Value) -> Option<JsonValue> {
        match value {
            Value::Variable(name) => self.variables.get(name.as_str()).cloned(),
            Value::Boolean(value) => Some(json!(value)),
            Value::Int(value) => Some(json!(value.try_to_i32().unwrap())),
            other => panic!("the generator does not make {other:?}"),
        }
    }
    fn is_included(&self, directives: &[Node<Directive>]) -> bool {
        directives.iter().all(|directive| {
            let is_true = self.value(&directive.arguments[0].value) == Some(json!(true));
            is_true == (directive.name == "include")
        })
    }
    fn collect(
        &self,
        object: &str,
        selections: &'a [Selection],
        seen: &mut BTreeSet<&'a str>,
        fields: &mut Fields<'a>,
    ) {
        for selection in selections {
            let directives = match selection {
                Selection::Field(field) => &field.directives,
                Selection::FragmentSpread(spread) => &spread.directives,
                Selection::InlineFragment(fragment) => &fragment.directives,
            };
            if !self.is_included(directives) {
                continue;
            }
            let (on, below) = match selection {
                Selection::Field(field) => {
                    fields.entry(field.response_name().as_str()).or_default().push(field);
                    continue;
                }
                Selection::FragmentSpread(spread) => {
                    let fragment = self.fragments[spread.fragment_name.as_str()];
                    if !seen.insert(&fragment.name) {
                        continue;
                    }
                    (Some(&fragment.type_condition), &fragment.selection_set)
                }
                Selection::InlineFragment(fragment) => (fragment.type_condition.as_ref(), &fragment.selection_set),
            };
            if on.map_or(true, |on| applies(self.schema, on, object)) {
                self.collect(object, below, seen, fields);
            }
        }
    }
    /// All fields are executed, also if one of them already makes the object null.
    fn object(&mut self, object: &str, sets: &[&'a [Selection]], path: &ResultPath) -> Result<JsonValue, Bubbles> {
        let (mut fields, mut seen) = (Fields::default(), BTreeSet::new());
        sets.iter().for_each(|selections| self.collect(object, selections, &mut seen, &mut fields));
        let values: Vec<_> = fields
            .into_iter()
            .map(|(key, fields)| Ok((key.to_owned(), self.field(object, &fields, &path.segment(key))?)))
            .collect();
        Ok(JsonValue::Object(values.into_iter().collect::<Result<_, _>>()?))
    }
    fn field(&mut self, object: &str, fields: &[&'a Field], path: &ResultPath) -> Result<JsonValue, Bubbles> {
        let name = &fields[0].name;
        if name == "__typename" {
            return Ok(json!(object));
        }
        let schema = self.schema;
        let definition = &schema.schema().get_object(object).unwrap().fields[name];
        let given = fields[0].arguments.first().and_then(|argument| self.value(&argument.value));
        let n = given.or_else(|| (!definition.arguments.is_empty()).then(|| json!(7)));
        let hash = hash_of_field(self.seed, path, object, name, n.as_ref());
        let made = match chance(hash, "failure", 15) {
            true => {
                self.errors.insert(path.to_string());
                Made::Null
            }
            false => make(schema, &definition.ty, hash),
        };
        let below: Vec<_> = fields.iter().map(|field| &field.selection_set[..]).collect();
        self.complete(&definition.ty, made, &below, path)
    }
    fn complete(
        &mut self,
        ty: &Type,
        made: Made,
        below: &[&'a [Selection]],
        path: &ResultPath,
    ) -> Result<JsonValue, Bubbles> {
        let value = match made {
            Made::Null => Ok(JsonValue::Null),
            Made::Text(text) => Ok(json!(text)),
            Made::Object(object) => self.object(&object, below, path),
            Made::List(items) => {
                let items = items.into_iter().enumerate();
                let items: Vec<_> = items
                    .map(|(index, item)| self.complete(ty.item_type(), item, below, &path.segment(index)))
                    .collect();
                items.into_iter().collect::<Result<Vec<_>, _>>().map(JsonValue::Array)
            }
        };
        match value {
            Ok(JsonValue::Null) if ty.is_non_null() => {
                self.errors.insert(path.to_string());
                Err(Bubbles)
            }
            Err(Bubbles) if !ty.is_non_null() => {
                self.nulled.insert(path.to_string());
                Ok(JsonValue::Null)
            }
            value => value,
        }
    }
}

fn is_below(path: &str, ancestor: &str) -> bool {
    path.strip_prefix(ancestor).is_some_and(|rest| rest.starts_with(['/', '[']))
}
/// If a value is null because of one below it, the engine does not wait for the others below it. Their errors
/// can be missing, but there is at least one.
fn assert_errors(reference: &Reference<'_>, actual: &BTreeSet<String>, description: &str) {
    let is_dropped = |path: &str| reference.nulled.iter().any(|nulled| is_below(path, nulled));
    assert!(actual.is_subset(&reference.errors), "{actual:?} instead of {:?} in {description}", reference.errors);
    for path in reference.errors.difference(actual) {
        assert!(is_dropped(path), "no error for {path} in {description}");
    }
    for nulled in reference.nulled.iter().filter(|path| !is_dropped(path)) {
        assert!(actual.iter().any(|path| is_below(path, nulled)), "no error below {nulled} in {description}");
    }
}

#[tokio::test]
async fn random_operations() {
    let schema = plain_schema(SDL);
    let mut generator = Generator { schema: &schema, state: 2024, has_literals: false, fragments: Vec::new() };
    let (mut with_errors, mut without_data, mut objects) = (0, 0, 0);
    for round in 0..600 {
        generator.fragments.clear();
        generator.has_literals = round % 2 == 0;
        // The first mistake that is found should be in a small case.
        let main = generator.selections("Query", 1 + round / 150);
        let mut query = format!("query ($yes: Boolean!, $no: Boolean = false, $n: Int = 5) {{ {main} }}");
        for (index, (on, selections)) in generator.fragments.iter().enumerate() {
            query += &format!(" fragment F{index} on {on} {{ {selections} }}");
        }
        let document = Document::parse(&query, "query.graphql").unwrap();
        let (mut operation, mut fragments) = (None, IndexMap::default());
        for definition in &document.definitions {
            match definition {
                Definition::OperationDefinition(definition) => operation = Some(&definition.selection_set[..]),
                Definition::FragmentDefinition(fragment) => {
                    fragments.insert(fragment.name.as_str(), fragment);
                }
                _ => unreachable!(),
            }
        }
        // The same operation with other variables.
        for (variables, all) in [
            (json!({"yes": true}), json!({"yes": true, "no": false, "n": 5})),
            (json!({"yes": false, "no": true, "n": 2}), json!({"yes": false, "no": true, "n": 2})),
            (json!({"yes": true, "n": null}), json!({"yes": true, "no": false, "n": null})),
        ] {
            let seed = round as u64;
            let mut setup = setup(&schema, seed);
            setup.variables = variables.clone();
            let result = setup.run(&query).await;
            let mut reference = Reference {
                schema: &schema,
                seed,
                fragments: fragments.clone(),
                variables: all.as_object().unwrap(),
                errors: BTreeSet::new(),
                nulled: BTreeSet::new(),
            };
            let expected = reference.object("Query", &[operation.unwrap()], &ResultPath::root());
            let expected = expected.unwrap_or_else(|Bubbles| {
                reference.nulled.insert(String::new());
                JsonValue::Null
            });
            let description = format!("{query} with {variables} and seed {seed}");
            // As text, so that the order of the fields counts too.
            assert_eq!(expected.to_string(), data(&result).to_string(), "{description}");
            let paths: BTreeSet<_> =
                result.errors.iter().map(|error| error.path.as_ref().unwrap().to_string()).collect();
            assert_errors(&reference, &paths, &description);
            with_errors += usize::from(!paths.is_empty());
            without_data += usize::from(expected.is_null());
            objects += expected.to_string().matches('{').count();
        }
    }
    // The random cases must be interesting.
    assert!(with_errors > 200 && without_data > 20 && objects > 5000, "{with_errors} {without_data} {objects}");
}
