// Ported from ExecutionSelectionSetTest.kt and ResolverSelectionProjectorTest.kt. The cases that
// upstream repeats from EngineSelectionSetImplTest.kt use `Both` there.
use std::sync::Arc;

use apollo_compiler::ast::{self, Argument};
use apollo_compiler::collections::IndexSet;
use apollo_compiler::schema::ExtendedType;
use apollo_compiler::Node;
use cortenql_errors::throwable::{IllegalArgumentException, Throwable};
use serde_json::{json, Value as JsonValue};

use super::execution_test_helpers::{Setup, TestNodeResolver, TestResolver};
use super::mock_registry::MockRegistry;
use super::selection_set_test::SDL;
use super::{failure, map, schema, select};
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_selection_set::{EngineSelection, EngineSelectionSet, FieldDirectives};
use crate::api::fragment::Fragment;
use crate::api::resolver_metadata::ResolverType;
use crate::api::selections_parser::parse_selections;
use crate::api::JsonMap;
use crate::runtime::execution::collect_fields::CollectContext;
use crate::runtime::mat::PlanContext;
use crate::runtime::query_plan::factory::{DefaultQueryPlanFactory, DocumentKey, Parameters, QueryPlanFactory};
use crate::runtime::query_plan::{Fragments, QueryPlan};
use crate::runtime::resolvers::dispatcher::DispatcherRegistry;
use crate::runtime::select::{project_owned_selections, ExecutionSelectionSet};

type Set = Arc<dyn EngineSelectionSet>;

fn plan_for(schema: &EngineSchema, type_name: &str, selections: &str) -> QueryPlan {
    let document = parse_selections(type_name, selections).unwrap().to_document();
    let parameters = Parameters::new(selections, schema.clone(), Arc::new(MockRegistry::default()));
    let key = Some(DocumentKey::Fragment("Main".into()));
    QueryPlan::clone(&DefaultQueryPlanFactory.build(&parameters, &document, key, None, false).unwrap())
}
fn select_from_plan(schema: &EngineSchema, plan: QueryPlan, variables: JsonValue) -> Result<Set, Throwable> {
    let collect = CollectContext {
        schema: schema.clone(),
        variables: Arc::new(map(variables)),
        fragments: plan.fragments.clone(),
        incremental_execution_enabled: false,
    };
    let context = PlanContext { collect, collect_fields: Arc::default() };
    let type_name = plan.parent_type().clone();
    let set = ExecutionSelectionSet::create(&context, &type_name, plan.selection_set.clone(), Some(Arc::new(plan)))?;
    Ok(Arc::new(set))
}

/// The same selections from the text and from a plan. Both have to give the same answers.
pub struct Both {
    from_text: Set,
    from_plan: Set,
}
impl Both {
    pub fn new(schema: &EngineSchema, type_name: &str, selections: &str, variables: JsonValue) -> Self {
        let from_text = Arc::new(select(schema, type_name, selections, variables.clone()));
        let from_plan = select_from_plan(schema, plan_for(schema, type_name, selections), variables).unwrap();
        Self { from_text, from_plan }
    }

    #[track_caller]
    fn same<T: PartialEq + std::fmt::Debug>(
        &self,
        ask: impl Fn(&dyn EngineSelectionSet) -> Result<T, Throwable>,
    ) -> Result<T, Throwable> {
        let (from_text, from_plan) = (ask(&*self.from_text), ask(&*self.from_plan));
        match (&from_text, &from_plan) {
            (Err(a), Err(b)) => assert_eq!(a.is::<IllegalArgumentException>(), b.is::<IllegalArgumentException>()),
            (a, b) => assert_eq!(a.as_ref().ok(), b.as_ref().ok(), "{:?}, {:?}", a.as_ref().err(), b.as_ref().err()),
        }
        from_text
    }
    #[track_caller]
    fn always<T: PartialEq + std::fmt::Debug>(&self, ask: impl Fn(&dyn EngineSelectionSet) -> T) -> T {
        self.same(|set| Ok(ask(set))).unwrap()
    }
    #[track_caller]
    fn both(&self, ask: impl Fn(&dyn EngineSelectionSet) -> Result<Set, Throwable>) -> Result<Set, Throwable> {
        match (ask(&*self.from_text), ask(&*self.from_plan)) {
            (Ok(from_text), Ok(from_plan)) => Ok(Arc::new(Self { from_text, from_plan })),
            (Err(failure), Err(_)) => Err(failure),
            (a, b) => panic!("from the text: {:?}, from the plan: {:?}", a.err(), b.err()),
        }
    }
}
impl EngineSelectionSet for Both {
    fn type_name(&self) -> &str {
        assert_eq!(self.from_text.type_name(), self.from_plan.type_name());
        self.from_text.type_name()
    }
    fn schema(&self) -> &EngineSchema {
        self.from_text.schema()
    }
    fn variables(&self) -> Result<JsonMap, Throwable> {
        self.same(|set| set.variables())
    }
    fn selections(&self) -> Vec<EngineSelection> {
        self.always(|set| set.selections())
    }
    fn conditionally_excluded_result_keys(&self) -> IndexSet<String> {
        self.always(|set| set.conditionally_excluded_result_keys())
    }
    fn traversable_selections(&self) -> Vec<EngineSelection> {
        self.always(|set| set.traversable_selections())
    }
    /// They are structured differently.
    fn to_selection_set(&self) -> Result<Vec<ast::Selection>, Throwable> {
        unimplemented!()
    }
    fn to_executable_selection_set(&self) -> Result<Vec<ast::Selection>, Throwable> {
        unimplemented!()
    }
    fn to_fragment(&self) -> Result<Fragment, Throwable> {
        unimplemented!()
    }
    fn print_as_field_set(&self) -> Result<String, Throwable> {
        unimplemented!()
    }
    fn add_variables(&self, variables: &JsonMap) -> Result<Set, Throwable> {
        self.both(|set| set.add_variables(variables))
    }
    fn to_nodelike_selection_set(&self, field: &str, arguments: &[Node<Argument>]) -> Result<Set, Throwable> {
        self.both(|set| set.to_nodelike_selection_set(field, arguments))
    }
    fn contains_field(&self, type_name: &str, field: &str) -> Result<bool, Throwable> {
        self.same(|set| set.contains_field(type_name, field))
    }
    fn contains_selection(&self, type_name: &str, name: &str) -> Result<bool, Throwable> {
        self.same(|set| set.contains_selection(type_name, name))
    }
    fn resolve_selection(&self, type_name: &str, name: &str) -> Result<EngineSelection, Throwable> {
        self.same(|set| set.resolve_selection(type_name, name))
    }
    fn requests_type(&self, type_name: &str) -> Result<bool, Throwable> {
        self.same(|set| set.requests_type(type_name))
    }
    fn selection_set_for_field(&self, type_name: &str, field: &str) -> Result<Set, Throwable> {
        self.both(|set| set.selection_set_for_field(type_name, field))
    }
    fn selection_set_for_selection(&self, type_name: &str, name: &str) -> Result<Set, Throwable> {
        self.both(|set| set.selection_set_for_selection(type_name, name))
    }
    fn selection_set_for_type(&self, type_name: &str) -> Result<Set, Throwable> {
        self.both(|set| set.selection_set_for_type(type_name))
    }
    fn is_empty(&self) -> bool {
        self.always(|set| set.is_empty())
    }
    fn is_transitively_empty(&self) -> Result<bool, Throwable> {
        self.same(|set| set.is_transitively_empty())
    }
    fn arguments_of_selection(&self, type_name: &str, name: &str) -> Result<Option<JsonMap>, Throwable> {
        self.same(|set| set.arguments_of_selection(type_name, name))
    }
    fn field_directives_of_selection(
        &self,
        type_name: &str,
        name: &str,
    ) -> Result<Option<Arc<dyn FieldDirectives>>, Throwable> {
        let from_text = self.from_text.field_directives_of_selection(type_name, name)?;
        let from_plan = self.from_plan.field_directives_of_selection(type_name, name)?;
        assert_eq!(from_text.is_some(), from_plan.is_some());
        Ok(from_text.zip(from_plan).map(|both| Arc::new(BothDirectives(both)) as Arc<dyn FieldDirectives>))
    }
    fn is_equal(&self, other: &dyn EngineSelectionSet) -> bool {
        let other = (other as &dyn std::any::Any).downcast_ref::<Self>().unwrap();
        let is_equal = self.from_text.is_equal(&*other.from_text);
        assert_eq!(is_equal, self.from_plan.is_equal(&*other.from_plan));
        is_equal
    }
}
struct BothDirectives((Arc<dyn FieldDirectives>, Arc<dyn FieldDirectives>));
impl FieldDirectives for BothDirectives {
    fn has_directive(&self, name: &str, args: Option<&dyn Fn(&JsonMap) -> bool>) -> Result<bool, Throwable> {
        let has = self.0 .0.has_directive(name, args)?;
        assert_eq!(has, self.0 .1.has_directive(name, args)?);
        Ok(has)
    }
}

fn from_plan(sdl: &str, type_name: &str, selections: &str, variables: JsonValue) -> Set {
    let schema = schema(sdl);
    select_from_plan(&schema, plan_for(&schema, type_name, selections), variables).unwrap()
}

#[test]
fn to_selection_set() {
    let sdl = "extend type Query { x: Int q: Query }";
    for (text, expected) in [
        ("x @skip(if:true)", ""),
        ("x q { x @skip(if:true) }", "... on Query { x }"),
        ("x @skip(if:$v)", "... on Query { x @skip(if: $v) }"),
        (
            "q @skip(if: $v) { a: x b: x @include(if: $v) }",
            "... on Query { q @skip(if: $v) { ... on Query { a: x } } }",
        ),
        (
            "fragment Main on Query { x q { a:x ... F1 } }
          fragment F1 on Query { b:x, ... F2 } fragment F2 on Query { c:x }",
            "... on Query { x q { ... on Query { a: x b: x c: x } } }",
        ),
    ] {
        assert_eq!(expected, from_plan(sdl, "Query", text, json!({})).print_as_field_set().unwrap(), "{text}");
    }
    let bound = from_plan(sdl, "Query", "x @skip(if:$v)", json!({ "v": false }));
    assert_eq!("... on Query { x @skip(if: $v) }", bound.print_as_field_set().unwrap());

    let fragment = from_plan(SDL, "Foo", "id int @skip(if: $v)", json!({ "v": true })).to_fragment().unwrap();
    assert_eq!(map(json!({ "v": true })), *fragment.variables());
    let document = fragment.document();
    let words: Vec<_> = document.split_whitespace().collect();
    assert_eq!("fragment Main on Foo { ... on Foo { id } }", words.join(" "));
}

#[test]
fn to_executable_selection_set() {
    let sdl = "extend type Query { x: Int q: Query }";
    for (selections, expected) in [
        ("x q { x @skip(if: true) }", "... on Query { x q { __typename } }"),
        ("q { ... on Query { x @include(if: $v) } }", "... on Query { q { __typename } }"),
        ("x @skip(if: true) q @skip(if: true) { x }", "__typename"),
        ("q @include(if: $w) { x }", "... on Query { q @include(if: $w) { x } }"),
    ] {
        let text = |selections: &dyn EngineSelectionSet| {
            let selections = selections.to_executable_selection_set().unwrap();
            selections.iter().map(|it| it.serialize().no_indent().to_string()).collect::<Vec<_>>().join(" ")
        };
        let variables = json!({ "v": false });
        assert_eq!(expected, text(&select(&schema(sdl), "Query", selections, variables.clone())), "{selections}");
        // From a plan, the fields are in one more fragment.
        let of_plan = text(&*from_plan(sdl, "Query", selections, variables));
        assert_eq!(expected.replace("q @include(if: $w) { x }", "q @include(if: $w) { ... on Query { x } }"), of_plan);
    }
}

#[test]
fn to_nodelike_selection_set() {
    let node = |text| Both::new(&schema(SDL), "Foo", text, json!({})).to_nodelike_selection_set("node", &[]).unwrap();
    let foo =
        |text| node(text).selection_set_for_field("Query", "node").unwrap().selection_set_for_type("Foo").unwrap();
    assert!(foo("int").contains_field("Foo", "int").unwrap() && !foo("int").contains_field("Node", "int").unwrap());
    assert!(node("int @skip(if: true)").is_empty());

    // Text does not keep what was dropped.
    let node = from_plan(SDL, "Foo", "id int @skip(if: true)", json!({})).to_nodelike_selection_set("node", &[]);
    let node = node.unwrap().selection_set_for_field("Query", "node").unwrap();
    let excluded = node.selection_set_for_type("Foo").unwrap().conditionally_excluded_result_keys();
    assert_eq!(vec!["int"], excluded.into_iter().collect::<Vec<_>>());
}

/// A field that is left out of one type is not left out of the others.
#[test]
fn excluded_fields_belong_to_a_type() {
    let sdl = "type Query { item: Item } interface Item { x: Int } type Foo implements Item { x: Int }
        type Bar implements Item { x: Int }";
    for condition in ["true", "$v"] {
        let text = format!("... on Foo {{ x @skip(if: {condition}) }}");
        let set = Both::new(&schema(sdl), "Item", &text, json!({ "v": true }));
        let excluded = |type_name| set.selection_set_for_type(type_name).unwrap().conditionally_excluded_result_keys();
        assert_eq!((1, 0), (excluded("Foo").len(), excluded("Bar").len()), "{condition}");
    }
}

#[test]
fn excluded_fields_of_nodelike_selections_belong_to_a_type() {
    let sdl = "type Query { node: Node } interface Node { x: Int } type Foo implements Node { x: Int }
        type Bar implements Node { x: Int }";
    let set = from_plan(sdl, "Node", "__typename ... on Foo { x @skip(if: true) }", json!({}));
    let node = set.to_nodelike_selection_set("node", &[]).unwrap().selection_set_for_field("Query", "node").unwrap();
    let excluded = |type_name| node.selection_set_for_type(type_name).unwrap().conditionally_excluded_result_keys();
    assert_eq!((1, 0), (excluded("Foo").len(), excluded("Bar").len()));
}

/// Planning removes fragments that are not needed.
#[test]
fn missing_fragments() {
    let schema = schema(SDL);
    let create = |text: &str, variables| {
        let mut plan = plan_for(&schema, "Foo", text);
        plan.fragments = Fragments::default();
        select_from_plan(&schema, plan, variables)
    };
    let fields = "fragment Fields on Foo { int }";
    for skipped in ["... on Foo @skip(if: $v) { ...Fields }", "...Fields @skip(if: $v)"] {
        let text = format!("fragment Main on Foo {{ id {skipped} }} {fields}");
        let set = create(&text, json!({ "v": true })).unwrap();
        assert!(set.contains_field("Foo", "id").unwrap() && !set.contains_field("Foo", "int").unwrap());
        failure::<IllegalArgumentException>(create(&text, json!({ "v": false })));
    }
    let cyclic = "fragment A on Node { ...B } fragment B on Node { ...A } fragment Main on Node { ...A }";
    assert!(from_plan(SDL, "Node", cyclic, json!({})).is_empty());
}

#[test]
fn equality() {
    let schema = schema(SDL);
    let plan = plan_for(&schema, "Node", "id ... on Foo { foo { id } }");
    let shared = Arc::new(plan.clone());
    let create = |schema: &EngineSchema, variables| {
        let collect = CollectContext {
            schema: schema.clone(),
            variables: Arc::new(map(variables)),
            fragments: shared.fragments.clone(),
            incremental_execution_enabled: false,
        };
        let context = PlanContext { collect, collect_fields: Arc::default() };
        let set = shared.selection_set.clone();
        ExecutionSelectionSet::create(&context, "Node", set, Some(shared.clone())).unwrap()
    };
    let set = create(&schema, json!({}));
    assert!(set.is_equal(&create(&schema, json!({}))));
    assert!(!set.is_equal(&create(&schema, json!({ "v": 1 }))));
    assert!(!set.is_equal(&create(&super::schema(SDL), json!({}))));
    assert!(!set.is_equal(&*select_from_plan(&schema, plan, json!({})).unwrap()));
    assert!(!set.is_equal(&select(&schema, "Node", "id", json!({}))));
    let foo = |set: &ExecutionSelectionSet| {
        set.selection_set_for_type("Foo").unwrap().selection_set_for_field("Foo", "foo").unwrap()
    };
    assert!(foo(&set).is_equal(&*foo(&create(&schema, json!({})))));
    assert!(!set.is_equal(&*set.selection_set_for_type("Foo").unwrap()));
}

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

/// A dot stands for a field with a resolver. Other names are those of types with one.
fn registry(resolvers: &[&str]) -> DispatcherRegistry {
    let mut setup = Setup::new("");
    for name in resolvers {
        setup = match name.contains('.') {
            true => setup.resolver(name, TestResolver::batching(|_| unreachable!())),
            false => setup.node_resolver(TestNodeResolver::batching(name, |_| unreachable!())),
        };
    }
    setup.registry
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
    /// What a resolver is responsible for, of the selections from the text and from a plan.
    fn describe(&self, type_name: &str, selections: &str, resolvers: &[&str]) -> [String; 2] {
        let both = Both::new(&schema(self.sdl), type_name, selections, self.variables.clone());
        let registry = registry(resolvers);
        [both.from_text, both.from_plan]
            .map(|set| describe(&*project_owned_selections(&set, &registry, self.resolver_type).unwrap()))
    }
    #[track_caller]
    fn check(&self, (type_name, selections): (&str, &str), resolvers: &[&str], expected: &str) {
        let [from_text, from_plan] = self.describe(type_name, selections, resolvers);
        assert_eq!(expected, from_text, "from the text: {selections}");
        assert_eq!(expected, from_plan, "from a plan: {selections}");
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
    // At the top, the two kinds of sets differ in how they say that nothing is left for a type.
    owned.check(("User", "id name"), &["User"], "");
    let node = Owned { resolver_type: ResolverType::Node, ..owned };
    node.check(("User", "id name"), &["User"], "User{name}");
}

#[test]
fn owned_selections_keep_arguments_and_directives() {
    let text = "selected: address @include(if: true) { first: city(language: \"en\") last: country }";
    let both = Both::new(&schema(LISTINGS), "Listing", text, json!({}));
    let project = |set: &Set| project_owned_selections(set, &registry(&[]), ResolverType::Field).unwrap();
    let owned = Both { from_text: project(&both.from_text), from_plan: project(&both.from_plan) };
    let directives = owned.field_directives_of_selection("Listing", "selected").unwrap().unwrap();
    assert!(directives.has_directive("include", None).unwrap());
    let below = owned.selection_set_for_selection("Listing", "selected").unwrap();
    let arguments = below.arguments_of_selection("Address", "first").unwrap();
    assert_eq!(Some(map(json!({ "language": "en" }))), arguments);
}

/// A type that has nothing left because of a condition keeps `__typename`. This needs a plan for
/// some cases, because text does not tell for which types a selection was dropped.
#[test]
fn owned_selections_with_conditions() {
    let sdl = "interface I { x: String } type A implements I { x: String y: String } type B implements I { x: String }
        type C { z: String } union U = A | C type Wrapper { i: I u: U a: A }";
    let owned = Owned { variables: json!({ "v": true }), ..Owned::new(sdl) };
    for (text, expected) in [
        ("a { x @skip(if: true) y }", "Wrapper{a{A{y !x}}}"),
        // As upstream, only what planning dropped is remembered, and not `x`.
        ("i { x @skip(if: $v) }", "Wrapper{i{A{__typename} B{__typename}}}"),
        // Neither is what was dropped in a fragment.
        ("i { ... on A { x } ... on B { x @skip(if: true) } }", "Wrapper{i{A{x} B{__typename}}}"),
        ("i { ... on A { ... on I { x @skip(if: true) } } }", "Wrapper{i{A{__typename}}}"),
        ("i { ... on A { ... on I { x @skip(if: $v) } y } }", "Wrapper{i{A{y}}}"),
        ("i { x @skip(if: true) ... on A { y } }", "Wrapper{i{A{y !x} B{__typename !x}}}"),
        ("u { ... on A { ... on U { __typename @skip(if: true) } x } }", "Wrapper{u{A{x}}}"),
    ] {
        assert_eq!(expected, owned.describe("Wrapper", text, &[])[1], "{text}");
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
            let path = format!("{type_name}.{name}:{}{}", selection.field_name, JsonValue::from(arguments));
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
        let both = Both::new(&schema, type_name, &text, json!({ "yes": true, "no": false, "n": 2 }));
        let registry = registry(&used);
        let description = format!("{text} with {used:?}");
        assert_same_paths(&normalized(&*both.from_text), &normalized(&*both.from_plan), &description);
        for resolver_type in [ResolverType::Field, ResolverType::Node] {
            let project = |set: &Set| project_owned_selections(set, &registry, resolver_type).unwrap();
            let owned = project(&both.from_plan);
            let paths = normalized(&*owned);
            // If nothing is left below a field, the two disagree, also upstream, on which types
            // get a `__typename` to keep the field valid.
            let data = |paths: &[String]| -> Vec<String> {
                paths.iter().filter(|path| !path.ends_with(".__typename:__typename{}")).cloned().collect()
            };
            // Also upstream, a plan forgets what planning dropped in a fragment that a variable
            // drops. That decides whether a field with nothing left is kept.
            if !generator.has_literals {
                assert_same_paths(&data(&normalized(&*project(&both.from_text))), &data(&paths), &description);
            }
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
