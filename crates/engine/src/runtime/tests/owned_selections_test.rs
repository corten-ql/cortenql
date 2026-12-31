// Ported from ResolverSelectionProjectorTest.kt.
use std::sync::Arc;

use apollo_compiler::schema::ExtendedType;
use cortenql_errors::error::Error;
use futures_util::future::BoxFuture;
use serde_json::{json, Value as JsonValue};

use super::{map, schema, select};
use crate::api::coordinate::Coordinate;
use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::field_resolver_executor::{FieldResolverExecutor, FieldResults, FieldSelector};
use crate::api::node_resolver_executor::{NodeResolverExecutor, NodeResults, NodeSelector};
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::resolver_metadata::{ResolverMetadata, ResolverType};
use crate::runtime::resolvers::dispatcher::DispatcherRegistry;
use crate::runtime::resolvers::loaders::{FieldResolverDispatcher, NodeResolverDispatcher};
use crate::runtime::select::project_owned_selections;

type Set = Arc<dyn EngineSelectionSet>;

/// Such as `Foo{id child{Bar{x}}}`: each object type with its selections. Keys that are missing
/// because of a condition have a `!`.
fn describe(set: &dyn EngineSelectionSet) -> String {
    let possible = set.schema().rels().possible_object_types(set.type_name()).unwrap().clone();
    let mut types: Vec<_> = possible.iter().map(ToString::to_string).collect();
    types.sort();
    let mut described = Vec::new();
    for type_name in types {
        let set = set.selection_set_for_type(&type_name).unwrap();
        let mut names: Vec<String> = Vec::new();
        for selection in set.selections() {
            let name = selection.selection_name.to_string();
            if set.contains_selection(&type_name, &name).unwrap() && !names.contains(&name) {
                names.push(name);
            }
        }
        let has_selections = |name: &String| set.traversable_selections().iter().any(|s| s.selection_name == *name);
        let fields = names.iter().map(|name| match has_selections(name) {
            true => format!("{name}{{{}}}", describe(&*set.selection_set_for_selection(&type_name, name).unwrap())),
            false => name.clone(),
        });
        let mut fields: Vec<_> = fields.collect();
        let mut excluded: Vec<_> = set.conditionally_excluded_result_keys().into_iter().collect();
        excluded.sort();
        fields.extend(excluded.into_iter().map(|key| format!("!{key}")));
        if !fields.is_empty() {
            described.push(format!("{type_name}{{{}}}", fields.join(" ")));
        }
    }
    described.join(" ")
}

/// A resolver that is never called.
struct Unused {
    name: String,
    metadata: ResolverMetadata,
}
impl FieldResolverExecutor for Unused {
    fn object_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        None
    }
    fn query_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        None
    }
    fn is_selective(&self) -> bool {
        false
    }
    fn metadata(&self) -> &ResolverMetadata {
        &self.metadata
    }
    fn resolver_id(&self) -> &str {
        &self.name
    }
    fn is_batching(&self) -> bool {
        false
    }
    fn batch_resolve<'a>(
        &'a self,
        _: &'a [Arc<FieldSelector>],
        _: &'a Arc<dyn EngineExecutionContext>,
    ) -> BoxFuture<'a, Result<FieldResults, Error>> {
        unreachable!()
    }
}
impl NodeResolverExecutor for Unused {
    fn type_name(&self) -> &str {
        &self.name
    }
    fn metadata(&self) -> &ResolverMetadata {
        &self.metadata
    }
    fn is_batching(&self) -> bool {
        false
    }
    fn is_selective(&self) -> bool {
        false
    }
    fn resolve<'a>(
        &'a self,
        _: &'a [NodeSelector],
        _: &'a Arc<dyn EngineExecutionContext>,
    ) -> BoxFuture<'a, Result<NodeResults, Error>> {
        unreachable!()
    }
}

/// A dot stands for a field with a resolver. Other names are those of types with one.
fn registry(resolvers: &[&str]) -> DispatcherRegistry {
    let mut registry = DispatcherRegistry::default();
    for name in resolvers {
        let unused = Arc::new(Unused { name: name.to_string(), metadata: ResolverMetadata::for_mock(*name) });
        match name.split_once('.') {
            Some((type_name, field_name)) => {
                let coordinate = Coordinate { type_name: type_name.into(), field_name: field_name.into() };
                registry.field_resolvers.insert(coordinate, Arc::new(FieldResolverDispatcher::new(unused).unwrap()));
            }
            None => {
                registry.node_resolvers.insert(name.to_string(), Arc::new(NodeResolverDispatcher::new(unused)));
            }
        }
    }
    registry
}

struct Owned {
    sdl: &'static str,
    variables: JsonValue,
    resolver_type: ResolverType,
}
impl Owned {
    fn new(sdl: &'static str) -> Self {
        Self { sdl, variables: json!({}), resolver_type: ResolverType::Field }
    }
    /// What a resolver is responsible for.
    fn describe(&self, type_name: &str, selections: &str, resolvers: &[&str]) -> String {
        let set: Set = Arc::new(select(&schema(self.sdl), type_name, selections, self.variables.clone()));
        describe(&*project_owned_selections(&set, &registry(resolvers), self.resolver_type).unwrap())
    }
    #[track_caller]
    fn check(&self, (type_name, selections): (&str, &str), resolvers: &[&str], expected: &str) {
        assert_eq!(expected, self.describe(type_name, selections, resolvers), "{selections}");
    }
}

const LISTINGS: &str = "
    interface Contact { label: String }
    type User implements Contact & Node { id: ID! label: String name: String }
    type LocalContact implements Contact { label: String hours: String }
    type OtherContact implements Contact { label: String note: String }
    type Address { city(language: String): String country: String }
    type Metadata { score: Int }
    type Price { amount: Int }
    type Listing {
        title: String address: Address metadata: Metadata host: User price: Price contact: Contact
    }";

#[test]
fn owned_selections_end_at_resolvers() {
    let all = "title address { city } metadata { score } host { name } price { amount }
        contact { label ... on User { name } ... on LocalContact { hours } }";
    let owned = Owned::new(LISTINGS);
    let others = ["User", "LocalContact", "OtherContact"];
    for (selections, resolvers, expected) in [
        (
            ("Listing", all),
            &["Metadata.score", "Listing.price", "User"][..],
            "Listing{title address{Address{city}} metadata{Metadata{__typename}} \
             contact{LocalContact{label hours} OtherContact{label}}}",
        ),
        (("Listing", "contact { label }"), &others, ""),
        (("Listing", "contact { ... on LocalContact { hours } }"), &["User"], "Listing{contact{LocalContact{hours}}}"),
        (
            ("Contact", "label ... on User { name } ... on LocalContact { hours }"),
            &["User"],
            "LocalContact{label hours} OtherContact{label}",
        ),
        (
            ("Listing", "contact { label }"),
            &["LocalContact.label", "User"],
            "Listing{contact{LocalContact{__typename} OtherContact{label}}}",
        ),
        (
            ("Listing", "a: address { x: city(language: \"en\") country } b: address { country }"),
            &[],
            "Listing{a{Address{x country}} b{Address{country}}}",
        ),
        (
            ("Listing", "address { city } title address { country }"),
            &[],
            "Listing{address{Address{city country}} title}",
        ),
        (("Contact", "... on LocalContact { ... on Contact { label } }"), &[], "LocalContact{label}"),
    ] {
        owned.check(selections, resolvers, expected);
    }
    owned.check(("User", "id name"), &["User"], "");
    let node = Owned { resolver_type: ResolverType::Node, ..owned };
    node.check(("User", "id name"), &["User"], "User{name}");
}

/// Each level is written once for each type.
#[test]
fn owned_selections_have_a_largest_size() {
    let sdl = "type Query { item: Item } interface Item { parent: Item name: String }
        type A implements Item { parent: Item name: String } type B implements Item { parent: Item name: String }";
    let project = |levels: usize| {
        let text = format!("item {{ {} name {}", "parent { ".repeat(levels), "} ".repeat(levels + 1));
        let set: Set = Arc::new(select(&schema(sdl), "Query", &text, json!({})));
        project_owned_selections(&set, &registry(&[]), ResolverType::Field).map(|_| ())
    };
    project(5).unwrap();
    assert!(project(40).unwrap_err().to_string().contains("The query is too large."));
}

#[test]
fn owned_selections_keep_arguments_and_directives() {
    let text = "selected: address @include(if: true) { first: city(language: \"en\") last: country }";
    let set: Set = Arc::new(select(&schema(LISTINGS), "Listing", text, json!({})));
    let owned = project_owned_selections(&set, &registry(&[]), ResolverType::Field).unwrap();
    let directives = owned.field_directives_of_selection("Listing", "selected").unwrap().unwrap();
    assert!(directives.has_directive("include", None).unwrap());
    let below = owned.selection_set_for_selection("Listing", "selected").unwrap();
    let arguments = below.arguments_of_selection("Address", "first").unwrap();
    assert_eq!(Some(map(json!({ "language": "en" })).into()), arguments);
}

/// A type that has nothing left because of a condition keeps `__typename`.
#[test]
fn owned_selections_with_conditions() {
    let sdl = "interface I { x: String } type A implements I { x: String y: String } type B implements I { x: String }
        type C { z: String } union U = A | C type Wrapper { i: I u: U a: A }";
    let owned = Owned { variables: json!({ "v": true }), ..Owned::new(sdl) };
    for (text, expected) in [
        ("a { x @skip(if: true) y }", "Wrapper{a{A{y}}}"),
        ("i { x @skip(if: $v) }", "Wrapper{i{A{__typename} B{__typename}}}"),
        ("i { ... on A { x } ... on B { x @skip(if: true) } }", "Wrapper{i{A{x} B{__typename}}}"),
        ("i { ... on A { ... on I { x @skip(if: true) } } }", "Wrapper{i{A{__typename}}}"),
        ("i { ... on A { ... on I { x @skip(if: $v) } y } }", "Wrapper{i{A{y}}}"),
        ("i { x @skip(if: true) ... on A { y } }", "Wrapper{i{A{y} B{__typename}}}"),
        ("u { ... on A { ... on U { __typename @skip(if: true) } x } }", "Wrapper{u{A{x}}}"),
    ] {
        assert_eq!(expected, owned.describe("Wrapper", text, &[]), "{text}");
    }
}

/// Fields by name and arguments. Types without selections are missing, and so is `__typename` next
/// to other fields. The order does not count.
fn normalized(set: &dyn EngineSelectionSet) -> Vec<String> {
    let mut paths = Vec::new();
    for type_name in set.schema().rels().possible_object_types(set.type_name()).unwrap().iter() {
        let set = set.selection_set_for_type(type_name).unwrap();
        let mut own = Vec::new();
        for selection in set.selections() {
            let name = &*selection.selection_name;
            if !set.contains_selection(type_name, name).unwrap() {
                continue;
            }
            let arguments = set.arguments_of_selection(type_name, name).unwrap().unwrap();
            let path = format!("{type_name}.{name}:{}{}", selection.field_name, JsonValue::from((*arguments).clone()));
            if set.traversable_selections().iter().any(|traversable| traversable.selection_name == name) {
                let below = normalized(&*set.selection_set_for_selection(type_name, name).unwrap());
                own.extend(below.iter().map(|below| format!("{path}/{below}")));
            }
            own.push(path);
        }
        own.sort();
        own.dedup();
        if own.iter().any(|path| !path.contains(".__typename")) {
            let typename = format!("{type_name}.__typename");
            own.retain(|path| !path.starts_with(&typename));
        }
        paths.extend(own);
    }
    paths
}

#[track_caller]
fn assert_same_paths(expected: &[String], actual: &[String], description: &str) {
    let missing: Vec<_> = expected.iter().filter(|path| !actual.contains(path)).collect();
    let unexpected: Vec<_> = actual.iter().filter(|path| !expected.contains(path)).collect();
    assert!(missing.is_empty() && unexpected.is_empty(), "-{missing:?} +{unexpected:?} in {description}");
}

/// Makes random selections that are valid for a schema.
pub(super) struct Generator<'a> {
    pub schema: &'a EngineSchema,
    pub state: u64,
    /// Whether some conditions do not need a variable, so that planning applies them.
    pub has_literals: bool,
    /// The type and the text of each fragment.
    pub fragments: Vec<(String, String)>,
}
impl Generator<'_> {
    pub fn random(&mut self, limit: usize) -> usize {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.state >> 33) as usize % limit
    }
    fn directive(&mut self) -> &'static str {
        let directives = [
            "@skip(if: $yes)",
            "@include(if: $yes)",
            "@skip(if: $no)",
            "@include(if: $no)",
            "@skip(if: true)",
            "@include(if: true)",
        ];
        match self.random(3) {
            0 => directives[self.random(if self.has_literals { 6 } else { 4 })],
            _ => "",
        }
    }
    pub fn selections(&mut self, type_name: &str, depth: usize) -> String {
        let count = 1 + self.random(4);
        (0..count).map(|_| self.selection(type_name, depth)).collect::<Vec<_>>().join(" ")
    }
    fn selection(&mut self, type_name: &str, depth: usize) -> String {
        let schema = self.schema.schema();
        if depth > 0 && self.random(3) == 0 {
            let types = ["I", "J", "U", "A", "B", "C"];
            let on = types[self.random(types.len())];
            if self.schema.rels().is_spreadable(type_name, on).unwrap() {
                let known = self.fragments.iter().position(|(ty, _)| ty == on);
                let fragment = match (self.random(3), known) {
                    (0, Some(index)) => format!("F{index}"),
                    (1, _) => {
                        let text = self.selections(on, depth - 1);
                        self.fragments.push((on.into(), text));
                        format!("F{}", self.fragments.len() - 1)
                    }
                    _ => format!("on {on}"),
                };
                let below = match fragment.contains(' ') {
                    true => format!("{{ {} }}", self.selections(on, depth - 1)),
                    false => String::new(),
                };
                return format!("... {fragment} {} {below}", self.directive());
            }
        }
        let fields: Vec<_> = match schema.types.get(type_name) {
            Some(ExtendedType::Object(object)) => object.fields.values().collect(),
            Some(ExtendedType::Interface(interface)) => interface.fields.values().collect(),
            _ => Vec::new(),
        };
        if fields.is_empty() || self.random(8) == 0 {
            return format!("__typename {}", self.directive());
        }
        let field = fields[self.random(fields.len())];
        let is_scalar = field.ty.inner_named_type() == "String";
        if depth == 0 && !is_scalar {
            return "__typename".into();
        }
        let name = &field.name;
        let arguments = [String::new(), "a1: ".to_owned() + name + "(n: 1)", "a2: ".to_owned() + name + "(n: $n)"];
        let field_text = match field.arguments.is_empty() {
            true => [name.to_string(), format!("other_{name}: {name}")][self.random(2)].clone(),
            false => match self.random(3) {
                0 => name.to_string(),
                index => arguments[index].clone(),
            },
        };
        let below = match is_scalar {
            true => String::new(),
            false => format!("{{ {} }}", self.selections(field.ty.inner_named_type(), depth - 1)),
        };
        format!("{field_text} {} {below}", self.directive())
    }
}

/// Ported from ResolverOwnedSelectionsArbitrarySchemaTest.kt, with a fixed schema. As there, the
/// selections are on an object type. For others, only text keeps a type with nothing left.
#[test]
fn random_selections() {
    let schema = schema(
        "interface I { s(n: Int): String i: I u: U } interface J { j: J t: String }
         type A implements I { s(n: Int): String i: I u: U a: A b: [B!] }
         type B implements I & J { s(n: Int): String i: I u: U j: J t: String c: C }
         type C implements J { j: J t: String u: [U] }
         union U = A | B | C",
    );
    let fields = ["A.s", "A.i", "A.u", "A.a", "A.b", "B.s", "B.i", "B.u", "B.j", "B.t", "B.c", "C.j", "C.t", "C.u"];
    let resolvers: Vec<_> = fields.into_iter().chain(["A", "B", "C"]).collect();
    let mut generator = Generator { schema: &schema, state: 4711, has_literals: false, fragments: Vec::new() };
    let mut with_result = 0;
    for round in 0..400 {
        generator.fragments.clear();
        generator.has_literals = round % 2 == 0;
        let type_name = ["A", "B", "C"][generator.random(3)];
        // The first mistake that is found should be in a small case.
        let main = generator.selections(type_name, 1 + round / 100);
        let mut text = format!("fragment Main on {type_name} {{ {main} }}");
        for (index, (on, selections)) in generator.fragments.iter().enumerate() {
            text += &format!(" fragment F{index} on {on} {{ {selections} }}");
        }
        let used: Vec<_> = resolvers.iter().copied().filter(|_| generator.random(5) == 0).collect();
        let all: Set = Arc::new(select(&schema, type_name, &text, json!({ "yes": true, "no": false, "n": 2 })));
        let registry = registry(&used);
        let description = format!("{text} with {used:?}");
        for resolver_type in [ResolverType::Field, ResolverType::Node] {
            let project = |set: &Set| project_owned_selections(set, &registry, resolver_type).unwrap();
            let owned = project(&all);
            let paths = normalized(&*owned);
            assert_same_paths(&paths, &normalized(&*project(&owned)), &description);
            with_result += usize::from(!paths.is_empty());
            for (path, resolver) in paths.iter().flat_map(|path| used.iter().map(move |name| (path, name))) {
                for (depth, step) in path.split('/').enumerate() {
                    let (on, rest) = step.split_once('.').unwrap();
                    let field = rest.split([':', '{']).nth(1).unwrap();
                    let is_node_itself = depth == 0 && resolver_type == ResolverType::Node;
                    assert!(format!("{on}.{field}") != *resolver, "{path} of {description}");
                    assert!(on != *resolver || is_node_itself, "{path} of {description}");
                }
            }
            // The result can be sent as text.
            let fragment = owned.to_fragment().unwrap();
            if owned.is_empty() {
                continue;
            }
            let parsed = select(&schema, type_name, &fragment.document(), json!({ "yes": true, "no": false, "n": 2 }));
            assert_same_paths(&paths, &normalized(&parsed), &description);
        }
    }
    assert!(with_result > 400, "only {with_result} cases select something");
}
