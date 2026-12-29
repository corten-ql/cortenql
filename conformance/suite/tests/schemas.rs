//! Schemas as text, and the parts of them that `@scope` shows.
use std::collections::{BTreeMap, BTreeSet};

use apollo_compiler::ast::{FieldDefinition, InputValueDefinition};
use apollo_compiler::introspection::partial_execute;
use apollo_compiler::request::coerce_variable_values;
use apollo_compiler::response::JsonMap;
use apollo_compiler::schema::ExtendedType;
use apollo_compiler::validation::Valid;
use apollo_compiler::{ExecutableDocument, Node, Schema};
use cortenql_conformance::adapter;
use cortenql_conformance::corpus::Known;
use cortenql_conformance::property::check_by;
use cortenql_conformance::runtime::{on_one_thread, without_panic, NoAnswer, Service};
use cortenql_conformance_model::case::{Case, SchemaSpec, TypeKind};
use cortenql_conformance_model::gen::{schemas, Draw, GenConfig};
use cortenql_conformance_model::normalize::compare;
use cortenql_conformance_model::reference::{self, ErrorKind};
use cortenql_conformance_model::scope::{self, Scopes, Scoping, SCOPES};
use cortenql_conformance_model::validity;
use cortenql_engine::api::document_parser;
use cortenql_engine::api::engine_schema::EngineSchema;
use cortenql_graphql::ast_node;
use cortenql_graphql::graphql_schema::GraphQLSchema;
use cortenql_graphql::scoped_schema_builder::{SchemaScopingMode, SchemaView, ScopedSchemaBuilder};
use cortenql_graphql::type_definition_registry::TypeDefinitionRegistry;
use serde_json::Value as JsonValue;

/// The members of each type, and everything that matters about them.
type Shape = BTreeMap<String, BTreeSet<String>>;

/// The shape of those types that the case has. The engine adds others.
fn shape(schema: &Schema, of: &SchemaSpec) -> Shape {
    let input = |input: &InputValueDefinition| {
        format!("{}: {} = {:?}", input.name, input.ty, input.default_value.as_ref().map(ToString::to_string))
    };
    let field = |field: &Node<FieldDefinition>| {
        let arguments: Vec<_> = field.arguments.iter().map(|argument| input(argument)).collect();
        format!("{}({}): {}", field.name, arguments.join(", "), field.ty)
    };
    let interface = |name: &apollo_compiler::Name| format!("implements {name}");
    let members = |ty: &ExtendedType| -> BTreeSet<String> {
        match ty {
            ExtendedType::Scalar(_) => BTreeSet::new(),
            ExtendedType::Object(ty) => {
                let interfaces = ty.implements_interfaces.iter().map(|name| interface(name));
                ty.fields.values().map(|f| field(&f.node)).chain(interfaces).collect()
            }
            ExtendedType::Interface(ty) => {
                let interfaces = ty.implements_interfaces.iter().map(|name| interface(name));
                ty.fields.values().map(|f| field(&f.node)).chain(interfaces).collect()
            }
            ExtendedType::Union(ty) => ty.members.iter().map(|name| name.to_string()).collect(),
            ExtendedType::Enum(ty) => ty.values.keys().map(ToString::to_string).collect(),
            ExtendedType::InputObject(ty) => {
                let one_of = ty.directives.has("oneOf").then(|| "oneOf".to_owned());
                ty.fields.values().map(|field| input(field)).chain(one_of).collect()
            }
        }
    };
    let types = of.types.iter().filter_map(|ty| Some((ty.name.clone(), members(schema.types.get(ty.name.as_str())?))));
    types.collect()
}
fn expected_shape(spec: &SchemaSpec) -> Result<Shape, String> {
    let sdl = validity::sdl_for_apollo(spec);
    let schema = Schema::parse_and_validate(sdl, "schema").map_err(|error| validity::messages(&error.errors))?;
    Ok(shape(&schema, spec))
}
fn same(what: &str, expected: &Shape, actual: &Shape) -> Result<(), String> {
    if expected == actual {
        return Ok(());
    }
    Err(format!("{what} gives\n{actual:#?}\ninstead of\n{expected:#?}"))
}

/// Printing a schema and reading it again changes nothing. A view is read as one: its defaults can name what it
/// hides (finding 027), which a whole schema may not.
fn check_text(schema: &GraphQLSchema, of: &SchemaSpec, is_view: bool) -> Result<(), String> {
    let sdl = schema.registry().to_sdl();
    let registry = TypeDefinitionRegistry::parse(&sdl, "again").map_err(|error| format!("{error}\n{sdl}"))?;
    if registry.to_sdl() != sdl {
        return Err(format!("printed again, this is different:\n{sdl}\n{}", registry.to_sdl()));
    }
    let again =
        if is_view { GraphQLSchema::make_view(registry) } else { GraphQLSchema::make_unexecutable_schema(registry) };
    let again = again.map_err(|error| format!("{error}\n{sdl}"))?;
    same("reading again what was printed", &shape(schema, of), &shape(&again, of))
}

#[test]
fn text() {
    let judge = |case: &Case, _| {
        let schema = adapter::schema(case).map_err(|error| error.to_string())?;
        same("the engine", &expected_shape(&case.schema)?, &shape(schema.schema(), &case.schema))?;
        check_text(schema.schema(), &case.schema, false)?;
        Ok(["schema"])
    };
    check_by("text", GenConfig::default(), &[("schema", 100)], judge, |_| String::new());
}

/// All that clients can ask about a schema.
const INTROSPECTION: &str = "
    query($all: Boolean = true) {
      __schema {
        description queryType { name } mutationType { name } subscriptionType { name } types { ...T }
        directives { name description isRepeatable locations args(includeDeprecated: $all) { ...I } }
      }
      __type(name: \"Query\") { ...T }
      missing: __type(name: \"Missing\") { name }
    }
    fragment T on __Type {
      kind name description specifiedByURL
      fields(includeDeprecated: $all) {
        name description isDeprecated deprecationReason args(includeDeprecated: $all) { ...I } type { ...R }
      }
      some: fields { name args { name } }
      inputFields(includeDeprecated: $all) { ...I }
      someInput: inputFields { name }
      interfaces { ...R } possibleTypes { ...R }
      enumValues(includeDeprecated: $all) { name description isDeprecated deprecationReason }
      someValues: enumValues { name }
    }
    fragment I on __InputValue { name description defaultValue isDeprecated deprecationReason type { ...R } }
    fragment R on __Type { kind name ofType { kind name ofType { kind name ofType { kind name ofType { name } } } } }";
/// What `INTROSPECTION` is asked about besides generated schemas, which have no descriptions and directives.
const DESCRIBED: &str = r#"
    "Marks" directive @mark("How" level: Int = 1, old: String @deprecated) repeatable on FIELD | OBJECT
    "A time" scalar Moment @specifiedBy(url: "https://example.com/moment")
    "A \"shape\"" interface Shape { "Its size" size(unit: Unit = CM): Float, name: String @deprecated(reason: "unused") }
    type Circle implements Shape { size(unit: Unit = CM): Float, name: String }
    union Any = Circle | Query
    enum Unit { CM "Old" INCH @deprecated }
    input Box { a: [Int!]! = [1, 2], b: Box = {a: 3, b: null}, s: String = "q\"é", old: Int @deprecated(reason: "gone") }
    """
    Many
    lines
    """
    type Query { x(box: Box = {a: [1]}): Int, all: [[Any!]]! }
"#;

/// Lists of named things in the order of their names. The specification has no order for them.
fn in_order(value: JsonValue) -> JsonValue {
    match value {
        JsonValue::Array(items) => {
            let mut items: Vec<_> = items.into_iter().map(in_order).collect();
            items.sort_by_key(|item| item.get("name").map_or_else(|| item.to_string(), JsonValue::to_string));
            items.into()
        }
        JsonValue::Object(fields) => {
            JsonValue::Object(fields.into_iter().map(|(name, value)| (name, in_order(value))).collect())
        }
        other => other,
    }
}
/// Oracle: the introspection of `apollo-compiler`. The engine has its own.
fn check_introspection(case: &Case, schema: EngineSchema) -> Result<(), String> {
    let valid = Valid::assume_valid(Schema::clone(schema.schema()));
    let document = ExecutableDocument::parse_and_validate(&valid, INTROSPECTION, "introspection.graphql");
    let document = document.map_err(|error| error.to_string())?;
    let operation = document.operations.get(None).map_err(|_| "there is no operation")?;
    let variables = coerce_variable_values(&valid, operation, &JsonMap::new()).map_err(|error| format!("{error:?}"))?;
    let expected = partial_execute(&valid, &valid.implementers_map(), &document, operation, &variables);
    let expected = serde_json::to_value(expected.map_err(|error| format!("{error:?}"))?).expect("it is JSON");
    assert!(expected.get("errors").is_none(), "the oracle fails: {expected}");

    let mut case = case.clone();
    case.operation.operation_name = None;
    case.variables.clear();
    let engine = adapter::engine_for(&case, schema.clone(), schema).map_err(|error| error.to_string())?;
    let actual = on_one_thread(async { Service::of(engine).answer(&case, INTROSPECTION).await });
    let actual = actual.map_err(|error| error.to_string())?;
    let (expected, data) = (in_order(expected["data"].clone()), in_order(actual.data.unwrap_or_default()));
    let mut differences = Vec::new();
    differ("", &expected, &data, &mut differences);
    differences.truncate(5);
    match differences.is_empty() && actual.errors.is_empty() {
        true => Ok(()),
        false => Err(format!("introspection, errors {:?}:\n{}", actual.messages, differences.join("\n"))),
    }
}
fn differ(path: &str, expected: &JsonValue, actual: &JsonValue, differences: &mut Vec<String>) {
    match (expected, actual) {
        (JsonValue::Object(a), JsonValue::Object(b)) if a.keys().eq(b.keys()) => {
            a.iter().for_each(|(key, value)| differ(&format!("{path}.{key}"), value, &b[key], differences));
        }
        (JsonValue::Array(a), JsonValue::Array(b)) if a.len() == b.len() => {
            a.iter().zip(b).enumerate().for_each(|(i, (a, b))| differ(&format!("{path}.{i}"), a, b, differences));
        }
        _ if expected == actual => {}
        _ => differences.push(format!("{path}: expected {expected}, but got {actual}")),
    }
}

#[test]
fn introspection() {
    let judge = |case: &Case, _| {
        let schema = adapter::schema(case).map_err(|error| error.to_string())?;
        check_introspection(case, schema).map(|()| ["schema"])
    };
    check_by("introspection", GenConfig::default(), &[("schema", 100)], judge, |_| String::new());
}
#[test]
fn introspection_of_descriptions() {
    let mut case = GenConfig::default().generate(0);
    case.schema = schemas::parse("type Query { x: Int }");
    (case.resolvers, case.nodes, case.checkers) = Default::default();
    case.data.clear();
    let schema = adapter::schema_of(&case.schema, DESCRIBED.into()).expect("the schema is valid");
    check_introspection(&case, schema).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Whether a field has an argument of a type that the view does not have. Upstream does not look at arguments, so
/// there is no rule for such a field.
fn has_lost_argument(schema: &SchemaSpec, view: &SchemaSpec) -> bool {
    let fields = schema.types.iter().flat_map(|ty| schema.fields(&ty.name));
    let mut names = fields.flat_map(|field| &field.arguments).map(|argument| argument.ty.name());
    names.any(|name| schema.get(name).is_some() && view.get(name).is_none())
}
/// Whether the view has an input type without a field of it that is required, so that nobody could use the type.
fn loses_required_field(schema: &SchemaSpec, view: &SchemaSpec) -> bool {
    view.types.iter().any(|ty| {
        let (TypeKind::Input { fields: visible, .. }, Some(TypeKind::Input { fields, .. })) =
            (&ty.kind, schema.get(&ty.name))
        else {
            return false;
        };
        let mut hidden = fields.iter().filter(|field| visible.iter().all(|other| other.name != field.name));
        hidden.any(|field| field.ty.is_non_null() && field.default.is_none())
    })
}
fn judge_scopes(case: &Case, number: u64) -> Result<&'static str, String> {
    let mut draw = Draw::new(number);
    let scoping = Scoping::generate(&case.schema, &mut draw);
    let selected = scope::some(&Scopes::from(SCOPES), 0.3, &mut draw);
    let sdl = scoping.to_sdl(&case.schema);
    let with_schema = |problem: String| format!("{problem}\nfor {selected:?} of\n{sdl}");
    let schema = match adapter::schema_of(&case.schema, sdl.clone()) {
        // The engine demands a `PageInfo` like that of the Relay specification, without extensions.
        Err(error) if error.to_string().contains("PageInfo type does not conform") => return Ok("other_page_info"),
        schema => schema.map_err(|error| with_schema(error.to_string()))?,
    };
    let complete = shape(schema.schema(), &case.schema);
    same("the schema with scopes", &expected_shape(&case.schema)?, &complete).map_err(with_schema)?;

    let mode = SchemaScopingMode::scope_aware(SCOPES).map_err(|error| error.to_string())?;
    let view = SchemaView::scoped(selected.iter().copied()).map_err(|error| error.to_string())?;
    let actual = ScopedSchemaBuilder::new(schema.schema().clone(), mode).build(&view);
    if !scoping.follows_rules(&case.schema) {
        return match actual {
            Ok(_) => Err(with_schema("a reference that nobody can see is accepted".into())),
            Err(_) => Ok("broken_rule"),
        };
    }
    let expected = scoping.view(&case.schema, &selected);
    if has_lost_argument(&case.schema, &expected) {
        return Ok("lost_argument");
    }
    if loses_required_field(&case.schema, &expected) {
        return match actual {
            Ok(_) => Err(with_schema("a view without a required input field is accepted".into())),
            Err(_) => Ok("lost_field"),
        };
    }
    let actual = match (actual, expected_shape(&expected)) {
        (Ok(actual), _) => actual,
        // Nothing is left that could be a schema.
        (Err(_), Err(_)) => return Ok("no_view"),
        // The engine keeps types that only lead to each other, and refuses the view if one of them lacks a field of its
        // interface. The model removes such types, so nothing is left there that could be wrong.
        (Err(error), Ok(_))
            if error.to_string().contains("does not satisfy interface")
                && scoping.loses_circle(&case.schema, &selected) =>
        {
            return Ok("lost_circle")
        }
        (Err(error), Ok(_)) => return Err(with_schema(format!("there is a view, but: {error}"))),
    };
    let view = shape(&actual, &case.schema);
    for (name, members) in &view {
        let all = &complete[name];
        if !members.is_subset(all) {
            return Err(with_schema(format!("{name} has {members:?} and not only {all:?}")));
        }
    }
    // Without a `Query` of its own the view only has types that lead to each other.
    let expected = expected_shape(&expected).unwrap_or_default();
    for (name, members) in &expected {
        let actual = view.get(name).cloned().unwrap_or_default();
        // What leads to types that only lead to each other can be there too.
        if let Some(missing) = members.difference(&actual).next() {
            return Err(with_schema(format!("{name} does not have {missing}")));
        }
        let hidden = actual.difference(members).find(|member| !leads_nowhere(member, &view, &expected));
        if let Some(hidden) = hidden {
            return Err(with_schema(format!("{name} shows {hidden}")));
        }
    }
    check_text(&actual, &case.schema, true).map_err(with_schema)?;
    Ok(if view == complete { "everything" } else { "a_part" })
}
/// Whether the member refers to a type that the engine kept although nothing but such types can be reached from it.
fn leads_nowhere(member: &str, view: &Shape, expected: &Shape) -> bool {
    // The forms that `shape` writes: `name(arguments): Type`, `name: Type = default`, `implements Name` and `Name`.
    let ty = match (member.rsplit_once("): "), member.split_once(" = ")) {
        (Some((_, ty)), _) => ty,
        (None, Some((input, _))) => input.rsplit(' ').next().unwrap_or(input),
        (None, None) => member.trim_start_matches("implements "),
    };
    let ty = ty.replace(['[', ']', '!'], "");
    view.contains_key(&ty) && !expected.contains_key(&ty)
}

#[test]
fn scopes() {
    let required = [("a_part", 15), ("broken_rule", 3), ("no_view", 1)];
    let judge = |case: &Case, number| judge_scopes(case, number).map(|feature| [feature]);
    check_by("scopes", GenConfig::default(), &required, judge, |_| String::new());
}

/// Clients that see a part of the schema get the same answers, but only if the operation stays within that part, and
/// without the objects of types that are hidden from them.
#[test]
fn clients_with_scopes() {
    let judge = |case: &Case, number: u64| {
        let mut draw = Draw::new(number);
        let scoping = Scoping::generate(&case.schema, &mut draw);
        let selected = scope::some(&Scopes::from(SCOPES), 0.5, &mut draw);
        if !scoping.follows_rules(&case.schema) || reference::execute(case).is_too_large() {
            return Ok(None);
        }
        let view = scoping.view(&case.schema, &selected);
        if has_lost_argument(&case.schema, &view) || scoping.loses_circle(&case.schema, &selected) {
            return Ok(None);
        }
        let Ok(schema) = adapter::schema_of(&case.schema, scoping.to_sdl(&case.schema)) else { return Ok(None) };
        let mode = SchemaScopingMode::scope_aware(SCOPES).expect("these are scopes");
        let scoped = SchemaView::scoped(selected.iter().copied()).expect("these are scopes");
        // The property above says when there has to be a view.
        let Ok(visible) = ScopedSchemaBuilder::new(schema.schema().clone(), mode).build(&scoped) else {
            return Ok(None);
        };
        // Finding 027: a default can have what the view hides. Then no document is valid for the model.
        if validity::check_document(&view, "{ __typename }").is_err() {
            return Ok(None);
        }
        let document = case.operation.to_document();
        let is_allowed = validity::check_document(&view, &document).is_ok();
        let result = without_panic(case, || {
            on_one_thread(async {
                let engine = adapter::engine_for(case, schema, EngineSchema::new(visible));
                let engine = engine.map_err(|error| NoAnswer::NotBuilt(error.to_string()))?;
                Service::of(engine).answer(case, &document).await
            })
        });
        let observed = result.and_then(|result| result).map_err(|problem| problem.to_string())?;
        let with_view = |problem: String| format!("{problem}\nfor {selected:?} of\n{}", scoping.to_sdl(&case.schema));
        if is_allowed {
            compare(&reference::execute_for(case, &view), &observed).map_err(with_view)?;
            return Ok(Some("allowed"));
        }
        let is_rejected = observed.data.is_none() && observed.errors.iter().all(|(_, e)| *e == ErrorKind::Request);
        if !is_rejected || !observed.journal.is_empty() {
            return Err(with_view("an operation is executed that uses what is hidden".into()));
        }
        Ok(Some("hidden"))
    };
    check_by("client", GenConfig::default(), &[("allowed", 10), ("hidden", 4)], judge, |_| String::new());
}

/// `U` only leads to `A`, which leads to nothing that is visible. The names must not matter.
#[test]
fn scopes_in_a_circle() {
    for names in [["A", "B", "U"], ["U", "B", "A"]] {
        let [a, b, u] = names;
        let sdl = format!(
            "type {a} @scope(to: [\"*\"]) {{ b: {b} }} type {b} @scope(to: [\"partner\"]) {{ u: {u} }} \
             union {u} @scope(to: [\"*\"]) = {a} type Query @scope(to: [\"*\"]) {{ q: Int }}"
        );
        let spec = SchemaSpec { types: Vec::new() };
        let schema = adapter::schema_of(&spec, sdl).expect("it is valid");
        let mode = SchemaScopingMode::scope_aware(SCOPES).expect("these are scopes");
        let view = SchemaView::scoped(["internal"]).expect("it is a scope");
        let visible = ScopedSchemaBuilder::new(schema.schema().clone(), mode).build(&view);
        let visible = visible.unwrap_or_else(|error| panic!("{names:?}: {error}"));
        assert!(names.iter().all(|name| !visible.types.contains_key(*name)), "{names:?}");
    }
}

/// Wrong text gives an error, whatever characters it has.
#[test]
fn mistakes_in_unusual_text() {
    let texts = ["é", "😀", "a\u{301}", "\u{10ffff}", "漢字漢字", "\\u{1F600}"];
    let documents =
        ["{ a(b: \"TEXT\" }", "{ a } TEXT", "{ a(b: \"TEXT\") \"TEXT\" }", "{ a # TEXT\n", "\"TEXT", "\"\"\"TEXT"];
    let schemas = [
        "\"TEXT\" type Query { a: Nope }",
        "type Query { \"TEXT\" a: Nope }",
        "type Query { a(x: Int = \"TEXT\", y: Nope): Int }",
        "type Query { a: Int @deprecated(reason: \"TEXT\", nope: \"TEXT\") }",
        "type Query { a: Int } TEXT",
        "\"\"\"\nTEXT\n\"\"\" type Query { a(x: Int = \"TEXT\"): Nope }",
    ];
    type Parse = fn(&str) -> bool;
    let parse_document: Parse = |text| document_parser::parse_document(text).is_ok();
    let parse_node: Parse = |text| ast_node::parse_document(text).is_ok();
    let parse_schema: Parse = |text| GraphQLSchema::parse(text, "schema").is_ok();
    let functions: [(&str, Parse, &[&str]); 3] = [
        ("document_parser::parse_document", parse_document, &documents),
        ("ast_node::parse_document", parse_node, &documents),
        ("GraphQLSchema::parse", parse_schema, &schemas),
    ];
    // The other tests must not take these panics for theirs.
    let case = GenConfig::default().generate(0);
    let (mut panics, mut accepted) = (Vec::new(), Vec::new());
    for (name, parse, templates) in functions {
        for template in templates {
            for text in texts {
                let input = template.replace("TEXT", text);
                match without_panic(&case, || parse(&input)) {
                    Ok(is_accepted) => accepted.extend(is_accepted.then(|| format!("{name} {input}"))),
                    Err(_) => panics.push((format!("{name} {input:?}"), "it panics".to_owned())),
                }
            }
        }
    }
    // An error about two files shows parts of both. Where these are matters, so there are some places for each text.
    for (text, space) in texts.iter().flat_map(|text| (0..4).map(move |space| (text, " ".repeat(space)))) {
        let second = format!("enum E {{ {space}\"{}\" A }} interface Face {{ b: Int }}", text.repeat(20));
        let parse = || {
            let mut registry = TypeDefinitionRegistry::new();
            for (name, sdl) in [("a", "type Query implements Face { a: Int }"), ("b", &second)] {
                registry.parse_more(sdl, name).expect("the definitions are fine");
            }
            GraphQLSchema::make_unexecutable_schema(registry).is_ok()
        };
        match without_panic(&case, parse) {
            Ok(is_accepted) => accepted.extend(is_accepted.then(|| second.clone())),
            Err(_) => panics.push((format!("two files {text}"), "it panics".to_owned())),
        }
    }
    assert!(accepted.is_empty(), "{accepted:#?}");
    Known::load().compare("text: ", &panics);
}

/// Schemas and whether graphql-java accepts them, which was run with `UnExecutableSchemaGenerator` of version 26.2.
#[test]
fn default_values() {
    let schemas = [
        (true, "type Query { a(x: Int = 1): Int }"),
        (true, "input I { a: Int } type Query { a(x: I = {a: 1}): Int }"),
        (false, "type Query { a(x: Int = \"a\"): Int }"),
        (false, "input I { a: Int = \"a\" } type Query { a(x: I): Int }"),
        (false, "enum E { A } type Query { a(x: E = B): Int }"),
        (false, "type Query { a(x: Int! = null): Int }"),
        (false, "input I { a: Int } type Query { a(x: I = {b: 1}): Int }"),
        (false, "input I @oneOf { a: Int b: Int } type Query { a(x: I = {a: 1, b: 1}): Int }"),
    ];
    let mut different = Vec::new();
    for (expected, sdl) in schemas {
        let actual = GraphQLSchema::parse(sdl, "schema").is_ok();
        if actual != expected {
            different.push((sdl.to_owned(), format!("accepted: {actual}, but by graphql-java: {expected}")));
        }
    }
    Known::load().compare("default: ", &different);
}
