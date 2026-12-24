// Ported from QueryPlanTest.kt, QueryPlanBuildFromSelectionsTest.kt, HasResolverTest.kt and
// IsResolverSelectiveTest.kt. Most tests compare plans as text, see `describe`.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Weak};

use apollo_compiler::ast::{self, Document};
use apollo_compiler::collections::{IndexMap, IndexSet};
use cortenql_errors::throwable::{IllegalArgumentException, IllegalStateException, Throwable};
use cortenql_graphql::ast_node::parse_document;
use cortenql_graphql::parsed_selections::ParsedSelections;
use futures_util::future::BoxFuture;
use metrics_util::debugging::{DebugValue, DebuggingRecorder, Snapshotter};
use serde_json::json;

use super::mock_registry::MockRegistry;
use super::{failure, name, plain_schema, schema, select};
use crate::api::data_fetching_environment::CortenQLDataFetchingEnvironment;
use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::engine_value::EngineValue;
use crate::api::execution_attribution::ExecutionAttribution;
use crate::api::query_plan_execution_condition::{always_execute, QueryPlanExecutionCondition};
use crate::api::required_selection_set::{RequiredSelectionSet, RequiredSelectionSetId};
use crate::api::resolver_instrumentation::ResolverInstrumentationContext;
use crate::api::resolver_metadata::ResolverMetadata;
use crate::api::selection_set_variable::SelectionSetVariable;
use crate::api::selections_parser::parse_selections;
use crate::api::variables_resolver::{from_selection_set_variables, ResolveContext, VariablesResolver};
use crate::api::JsonMap;
use crate::runtime::constraints::Constraints;
use crate::runtime::field_predicate::FieldPredicate;
use crate::runtime::query_plan::cached::{
    CachedQueryPlanFactory, CACHE_LOADS_METRIC_NAME, CACHE_LOAD_DURATION_METRIC_NAME, CACHE_REQUESTS_METRIC_NAME,
    CACHE_SIZE_METRIC_NAME, DEFAULT_MAXIMUM_BYTES,
};
use crate::runtime::query_plan::factory::{DefaultQueryPlanFactory, DocumentKey, Parameters, QueryPlanFactory};
use crate::runtime::query_plan::{
    flatten_index, Field, FragmentSpread, InlineFragment, NoChildPlans, QueryPlan, QueryPlanIndex, Selection,
    SelectionSet, SelectionVariableReference, VariableUse,
};
use crate::runtime::resolvers::dispatcher::{DispatcherRegistry, EngineObjectDataFactory, FieldResolverDispatcher};

/// Such as `Query{x<Query.x:Query{y}> q{z}}`. The plans for a field's resolver and checker are in
/// angle brackets. `needs[..]` has the plans for the variables, `is[..]` those for type checkers, and
/// `^` stands for a plan that this one is in. Fields that are not always collected have a `?`.
fn describe(plan: &Arc<QueryPlan>, schema: &EngineSchema) -> String {
    Describe { schema, path: Vec::new() }.plan(plan, &QueryPlanIndex::default())
}
struct Describe<'a> {
    schema: &'a EngineSchema,
    path: Vec<RequiredSelectionSetId>,
}
impl Describe<'_> {
    fn plan(&mut self, plan: &Arc<QueryPlan>, outer: &QueryPlanIndex) -> String {
        let index = outer.merge(&plan.index());
        self.path.extend(plan.required_selection_set_id);
        let mut text = format!("{}{{{}}}", plan.parent_type(), self.set(&plan.selection_set, &index));
        if !plan.child_plan_ids.is_empty() {
            let needs: Vec<_> = plan.child_plan_ids.iter().map(|id| self.by_id(*id, &index)).collect();
            text += &format!("needs[{}]", needs.join(" "));
        }
        for (name, fragment) in plan.fragments.map.iter() {
            text += &format!(" {name}:{}{{", fragment.selection_set.parent_type);
            text += &format!("{}}}", self.set(&fragment.selection_set, &index));
        }
        if plan.required_selection_set_id.is_some() {
            self.path.pop();
        }
        text
    }
    fn by_id(&mut self, id: RequiredSelectionSetId, index: &QueryPlanIndex) -> String {
        let plan = index.get(&id).expect("the plan is in the index").clone();
        if self.path.contains(&id) {
            return "^".into();
        }
        self.plan(&plan, index)
    }
    fn set(&mut self, set: &SelectionSet, index: &QueryPlanIndex) -> String {
        let selections: Vec<_> = set.selections.iter().map(|selection| self.selection(selection, index)).collect();
        selections.join(" ")
    }
    fn selection(&mut self, selection: &Selection, index: &QueryPlanIndex) -> String {
        let ctx = crate::runtime::constraints::Ctx::default();
        let condition = match selection.constraints().solve(ctx) {
            crate::runtime::constraints::Resolution::Collect => "",
            _ => "?",
        };
        match selection {
            Selection::FragmentSpread(spread) => format!("...{}{condition}", spread.name),
            Selection::InlineFragment(fragment) => {
                let set = &fragment.selection_set;
                format!("on {}{condition}{{{}}}", set.parent_type, self.set(set, index))
            }
            Selection::Field(field) => {
                let mut text = format!("{}{condition}", field.result_key);
                for child in &field.child_plans {
                    let (type_name, field_name) = &child.origin_coordinate;
                    let plan = index.get(&child.required_selection_set_id).unwrap();
                    assert_eq!(*plan.parent_type(), child.parent_type);
                    let plan = self.by_id(child.required_selection_set_id, index);
                    text += &format!("<{type_name}.{field_name}:{plan}>");
                }
                let field_type = field.selection_set.as_ref().map(|set| &set.parent_type);
                let types = field_type.map(|ty| self.schema.rels().possible_object_types(ty).unwrap());
                let plans = types.into_iter().flat_map(|types| types.iter());
                let plans: Vec<_> = plans.flat_map(|ty| field.field_type_child_plans.plans_for(ty).unwrap()).collect();
                if !plans.is_empty() {
                    let index = index.merge(&flatten_index(&plans));
                    let ids = plans.iter().map(|plan| plan.required_selection_set_id.unwrap());
                    let plans: Vec<_> = ids.map(|id| self.by_id(id, &index)).collect();
                    text += &format!("is[{}]", plans.join(" "));
                }
                if let Some(set) = &field.selection_set {
                    text += &format!("{{{}}}", self.set(set, index));
                }
                text
            }
        }
    }
}

struct Fixture {
    parameters: Parameters,
}
impl Fixture {
    fn new(sdl: &str, registry: MockRegistry) -> Self {
        Self { parameters: Parameters::new("", plain_schema(sdl), Arc::new(registry)) }
    }
    fn with(&self, query: &str) -> Parameters {
        Parameters { query: query.into(), ..self.parameters.clone() }
    }
    /// Uses the query as the key of the cache.
    fn build(&self, factory: &dyn QueryPlanFactory, query: &str) -> Arc<QueryPlan> {
        let attribution = Some(ExecutionAttribution::default());
        factory.build(&self.with(query), &document(query), None, attribution, true).unwrap()
    }
    fn plan(&self, query: &str) -> Arc<QueryPlan> {
        self.build(&DefaultQueryPlanFactory, query)
    }
    /// The same with and without a cache.
    fn describe(&self, query: &str) -> String {
        let schema = &self.parameters.schema;
        let plan = describe(&self.plan(query), schema);
        let factory = CachedQueryPlanFactory::default();
        assert_eq!(plan, describe(&self.build(&factory, query), schema));
        plan
    }
}
fn document(text: &str) -> Document {
    parse_document(text).unwrap()
}
fn describe_plan(sdl: &str, registry: MockRegistry, query: &str) -> String {
    Fixture::new(sdl, registry).describe(query)
}

fn fields(set: &SelectionSet) -> Vec<&Arc<Field>> {
    set.selections.iter().filter_map(|s| if let Selection::Field(field) = s { Some(field) } else { None }).collect()
}
fn field<'a>(set: &'a SelectionSet, key: &str) -> &'a Arc<Field> {
    fields(set).into_iter().find(|field| field.result_key == key).unwrap()
}
/// The first plan for the resolver or checker of this field.
fn child(plan: &Arc<QueryPlan>, key: &str) -> Arc<QueryPlan> {
    let id = field(&plan.selection_set, key).child_plans[0].required_selection_set_id;
    plan.index().get(&id).unwrap().clone()
}
fn reference(name_: &str, kind: VariableUse) -> SelectionVariableReference {
    SelectionVariableReference { name: name(name_), kind }
}
fn variables(plan: &QueryPlan) -> Vec<&str> {
    plan.variable_definitions.iter().map(|definition| definition.name.as_str()).collect()
}
fn new_field(key: &str, selection_set: Option<Arc<SelectionSet>>) -> Selection {
    let syntax = ast::Field {
        alias: None,
        name: name(key),
        arguments: Vec::new(),
        directives: Default::default(),
        selection_set: Vec::new(),
    };
    Selection::Field(Arc::new(Field {
        result_key: name(key),
        constraints: Constraints::Unconstrained,
        field: syntax.into(),
        selection_set,
        child_plans: Vec::new(),
        field_type_child_plans: Arc::new(NoChildPlans),
        resolved_by_coordinate: None,
        variable_references: Vec::new(),
    }))
}
fn new_set(parent_type: &str, selections: Vec<Selection>) -> Arc<SelectionSet> {
    Arc::new(SelectionSet::new(name(parent_type), selections))
}
fn print(selections: &[ast::Selection]) -> String {
    let printed: Vec<_> = selections.iter().map(|s| s.serialize().no_indent().to_string()).collect();
    printed.join(" ")
}

#[test]
fn contains_defer_directive() {
    let fixture = Fixture::new("type Query { item: Item } type Item { value: Int }", MockRegistry::default());
    for (query, expected) in [
        ("{ item { ...Fields } } fragment Fields on Item { value }", false),
        ("{ item { ... on Item { ... @defer { value } } } }", true),
        ("{ item { ...Fields @defer } } fragment Fields on Item { value }", true),
        (
            "{ item { ...Outer } } fragment Outer on Item { ...Inner }
             fragment Inner on Item { ... @defer(if: false) { value } }",
            true,
        ),
        (
            "query Plain { item { value } } query Deferred { item { ...Fields } }
             fragment Fields on Item { ... @defer { value } }",
            false,
        ),
    ] {
        assert_eq!(expected, fixture.plan(query).contains_defer_directive(), "{query}");
    }
}

#[test]
fn merge() {
    let schema = plain_schema(
        "type Query { node: Node, union: U, y: Int } interface Node { id: ID } type A implements Node { id: ID }
         union U = A",
    );
    let fields = new_set("Query", vec![new_field("x", None)]);
    let show = reference("show", VariableUse::ConditionalDirective);
    let mut variables_only = SelectionSet::new(name("Query"), Vec::new());
    variables_only.enclosing_variable_references.push(show.clone());
    let mut exclusions_only = SelectionSet::new(name("Query"), Vec::new());
    exclusions_only.conditionally_excluded_coordinates.insert(("Query".into(), "y".into()));
    let (variables_only, exclusions_only) = (Arc::new(variables_only), Arc::new(exclusions_only));
    let sets = [&new_set("Query", vec![]), &variables_only, &fields, &exclusions_only, &variables_only, &fields]
        .map(Arc::clone);
    let merged = SelectionSet::merge(&sets, &schema).unwrap();
    assert_eq!(2, merged.selections.len());
    assert_eq!(vec![show.clone(), show], merged.enclosing_variable_references);
    assert_eq!(exclusions_only.conditionally_excluded_coordinates, merged.conditionally_excluded_coordinates);
    assert!(Arc::ptr_eq(&fields, &SelectionSet::merge(std::slice::from_ref(&fields), &schema).unwrap()));
    failure::<IllegalArgumentException>(SelectionSet::merge(&[], &schema));

    let concrete = new_set("A", vec![]);
    for type_name in ["Node", "U"] {
        let wide = new_set(type_name, vec![new_field("id", None)]);
        for sets in [[&wide, &concrete, &wide], [&concrete, &wide, &concrete]] {
            let sets = sets.map(Arc::clone);
            let merged = SelectionSet::merge(&sets, &schema).unwrap();
            assert_eq!(merged.parent_type, "A");
            assert_eq!(sets.iter().map(|set| set.selections.len()).sum::<usize>(), merged.selections.len());
        }
    }
    let incompatible = ["Node", "Node", "U"].map(|type_name| new_set(type_name, vec![]));
    let error = failure::<IllegalArgumentException>(SelectionSet::merge(&incompatible, &schema));
    assert_eq!("Cannot merge selection sets on `Node` and `U`", (*error).to_string());
}

#[test]
fn to_ast() {
    let schema = plain_schema(
        "type Query { left: Query, right: Query, value: Int, u: U, a: A, r: R } type R { u: U } union U = A | B
         type A { x: Int } type B { y: Int }",
    );
    let schema = schema.schema();
    // A set that is used twice gives the same nodes.
    let shared = new_set("Query", vec![new_field("value", None)]);
    let inline = Selection::InlineFragment(InlineFragment {
        selection_set: shared.clone(),
        constraints: Constraints::Unconstrained,
        variable_references: Vec::new(),
        inline_fragment: None,
    });
    let spread = Selection::FragmentSpread(FragmentSpread {
        name: name("F"),
        constraints: Constraints::Unconstrained,
        variable_references: Vec::new(),
        fragment_spread: None,
    });
    let (left, right) = (new_field("left", Some(shared.clone())), new_field("right", Some(shared)));
    let converted = new_set("Query", vec![left, right, inline, spread]).to_ast(schema);
    assert_eq!("left { value } right { value } ... { value } ...F", print(&converted));
    let first = |selection: &ast::Selection| match selection {
        ast::Selection::Field(field) => field.selection_set[0].as_field().unwrap().clone(),
        ast::Selection::InlineFragment(fragment) => fragment.selection_set[0].as_field().unwrap().clone(),
        ast::Selection::FragmentSpread(_) => unreachable!(),
    };
    assert!(first(&converted[0]).ptr_eq(&first(&converted[1])) && first(&converted[0]).ptr_eq(&first(&converted[2])));

    // What encloses a shared set decides whether it needs a type condition.
    let shared = new_set("A", vec![new_field("x", None)]);
    let (u, a) = (new_field("u", Some(shared.clone())), new_field("a", Some(shared.clone())));
    let in_order = new_set("Query", vec![u.clone(), a.clone()]).to_ast(schema);
    assert_eq!("u { ... on A { x } } a { x }", print(&in_order));
    assert_eq!("a { x } u { ... on A { x } }", print(&new_set("Query", vec![a, u]).to_ast(schema)));
    assert_eq!("... on A { x }", print(&shared.to_ast_within("U", schema)));
    assert_eq!("x", print(&shared.to_ast(schema)));

    let fixture = Fixture {
        parameters: Parameters::new(
            "",
            plain_schema("type Query { u: U } union U = A | B type A { x: Int } type B { y: Int }"),
            Arc::new(MockRegistry::default()),
        ),
    };
    let plan = fixture.plan("{ u { __typename ... on A { x } } }");
    let schema = fixture.parameters.schema.schema();
    assert_eq!("u { __typename ... on A { x } }", print(&plan.selection_set.to_ast(schema)));
}

#[test]
fn selections() {
    let sdl = "type Query { x: Int, q: Query }";
    for (query, expected) in [
        ("{ x }", "Query{x}"),
        ("{ a: x }", "Query{a}"),
        ("{ x @skip(if: $v) }", "Query{x?}"),
        ("{ q { __typename } }", "Query{q{__typename}}"),
        ("{ ... { x } }", "Query{on Query{x}}"),
        ("{ ...F } fragment F on Query { x }", "Query{...F} F:Query{x}"),
        (
            "{ ...F ...F } fragment F on Query { q { ...G } } fragment G on Query { x }",
            "Query{...F ...F} G:Query{x} F:Query{q{...G}}",
        ),
        ("{ __schema { queryType { name } } }", "Query{__schema{queryType{name}}}"),
        ("fragment F on Query { x }", "Query{x}"),
        // Dropped for good.
        ("{ x @skip(if: true) q @include(if: false) { x } }", "Query{}"),
        ("{ ... @skip(if: $v) { x @include(if: $v) } }", "Query{on Query?{}}"),
        ("{ ...F @skip(if: true) } fragment F on Query { x }", "Query{}"),
        // Not valid, but this must end.
        ("{ ...F } fragment F on Query { q { ...F } }", "Query{...F} F:Query{q{}}"),
    ] {
        assert_eq!(expected, describe_plan(sdl, MockRegistry::default(), query), "{query}");
    }
}

#[test]
fn invalid_documents() {
    let fixture = Fixture::new("type Query { x: Int }", MockRegistry::default());
    let build = |query: &str, key| {
        let parameters = fixture.with(query);
        failure::<IllegalStateException>(DefaultQueryPlanFactory.build(&parameters, &document(query), key, None, true))
    };
    let operation = |name: &str| Some(DocumentKey::Operation(Some(name.into())));
    for (query, key, message) in [
        ("{ x }", operation("A"), "Operation `A` not found in document"),
        ("{ x }", Some(DocumentKey::Fragment("F".into())), "Fragment `F` not found in document"),
        ("mutation { x }", None, "The schema has no mutation type"),
        ("{ y }", None, "Field Query.y not found in schema."),
        ("{ ...F }", None, "Missing fragment definition: F"),
        ("{ ... on Missing { x } }", None, "Type Missing not found in schema."),
        ("type A { x: Int }", None, "document contains no fragment or operation definitions"),
    ] {
        assert_eq!(message, (*build(query, key)).to_string());
    }
    let query = "query A { x } query B { b: x }";
    let plan = DefaultQueryPlanFactory.build(&fixture.with(query), &document(query), operation("B"), None, true);
    assert_eq!("Query{b}", describe(&plan.unwrap(), &fixture.parameters.schema));
}

#[test]
fn excluded_coordinates() {
    let fixture = Fixture::new(
        "type Query { x: Int, y: Int, z: Int, i: I, j: J } interface J { x: Int } interface I { x: Int } type A implements I { x: Int, a: Int }
         type B implements I { x: Int }",
        MockRegistry::default(),
    );
    let excluded = |set: &SelectionSet| -> Vec<String> {
        let mut all: Vec<_> =
            set.conditionally_excluded_coordinates.iter().map(|(ty, f)| format!("{ty}.{f}")).collect();
        all.sort();
        all
    };
    for (query, expected) in [
        ("{ x @skip(if: $v) y }", vec![]),
        ("{ a: x @skip(if: true) y }", vec!["Query.a"]),
        (
            "{ ... @skip(if: true) { x ... { y } ...F } } fragment F on Query { z ...F }",
            vec!["Query.x", "Query.y", "Query.z"],
        ),
        (
            "{ ...F @include(if: false) } fragment F on Query { x ...G ...G } fragment G on Query { y }",
            vec!["Query.x", "Query.y"],
        ),
    ] {
        assert_eq!(expected, excluded(&fixture.plan(query).selection_set), "{query}");
    }
    let plan = fixture.plan("{ i { ... on A { ... on B { x } a @skip(if: true) } x @skip(if: true) } }");
    let i = field(&plan.selection_set, "i").selection_set.as_ref().unwrap();
    assert_eq!(vec!["I.x"], excluded(i));
    // No object is a `J`, which is not the same as being excluded by a condition.
    let j = fixture.plan("{ j { x } }");
    let j = field(&j.selection_set, "j").selection_set.as_ref().unwrap();
    assert!(j.selections.is_empty() && excluded(j).is_empty());
    // `... on B` can never apply in `... on A`, so `x` is not excluded by a condition.
    let Selection::InlineFragment(on_a) = &i.selections[0] else { panic!() };
    assert_eq!(vec!["A.a"], excluded(&on_a.selection_set));
}

#[test]
fn variable_references() {
    let fixture = Fixture::new(
        "directive @definition(arg: Boolean) on FRAGMENT_DEFINITION
         type Query { x(a: Int): Int, q: Query }",
        MockRegistry::default(),
    );
    let plan = fixture.plan(
        "query ($a: Int, $f: Boolean!, $s: Boolean!, $d: Boolean, $i: Boolean!, $o: Boolean!, $unused: Int) {
            ...F @skip(if: $s)
            ... @include(if: $i) { q @include(if: $o) { x } ... @skip(if: $s) { x } }
            x(a: $unused) @skip(if: true)
         }
         fragment F on Query @definition(arg: $d) { x(a: $a) @include(if: $f) }",
    );
    let conditional = |name| reference(name, VariableUse::ConditionalDirective);
    let [Selection::FragmentSpread(spread), Selection::InlineFragment(inline)] = &plan.selection_set.selections[..]
    else {
        panic!()
    };
    assert_eq!(vec![conditional("s")], spread.variable_references);
    let definition = plan.fragments.get("F").unwrap();
    assert_eq!(vec![reference("d", VariableUse::Directive)], definition.variable_references);
    let x = field(&definition.selection_set, "x");
    assert_eq!(vec![reference("a", VariableUse::FieldArgument), conditional("f")], x.variable_references);
    // Nested sets know the conditions of what they are in, up to the closest field.
    assert_eq!(vec![conditional("i")], inline.selection_set.enclosing_variable_references);
    let q = field(&inline.selection_set, "q").selection_set.as_ref().unwrap();
    assert_eq!(vec![conditional("o")], q.enclosing_variable_references);
    let Selection::InlineFragment(nested) = &inline.selection_set.selections[1] else { panic!() };
    assert_eq!(vec![conditional("i"), conditional("s")], nested.selection_set.enclosing_variable_references);
    // As upstream, there is no definition for `d`, which is only used on the fragment definition.
    let mut names = variables(&plan);
    names.sort();
    assert_eq!(vec!["a", "f", "i", "o", "s"], names);
}

#[test]
fn child_plans_of_fields() {
    let sdl = "type Query { x: Int, y: Int, z: Int }";
    let registry = || MockRegistry::default().field_resolver("Query.x", "y", vec![]);
    assert_eq!("Query{x<Query.x:Query{y}>}", describe_plan(sdl, registry(), "{ x }"));
    let both = registry().field_checker("Query.x", "z", vec![]);
    assert_eq!("Query{x<Query.x:Query{y}><Query.x:Query{z}>}", describe_plan(sdl, both, "{ x }"));
    // Fragments share their plans with the spreads.
    let in_fragment = describe_plan(sdl, registry(), "{ ...F } fragment F on Query { x }");
    assert_eq!("Query{...F} F:Query{x<Query.x:Query{y}>}", in_fragment);

    let sdl = "type Query { e: Entity } interface Entity { id: ID }
               type User implements Entity { id: ID, r: String } type Admin implements Entity { id: ID, r: String }";
    let registry =
        MockRegistry::default().field_resolver("User.r", "id", vec![]).field_resolver("Admin.r", "id", vec![]);
    let query = "{ e { ... on User { r } ... on Admin { r } } }";
    let expected = "Query{e{on User{r<User.r:User{id}>} on Admin{r<Admin.r:Admin{id}>}}}";
    assert_eq!(expected, describe_plan(sdl, registry, query));
    // A field of an interface has the plans of all implementations.
    let registry = MockRegistry::default().field_checker("User.id", "r", vec![]).field_checker("Admin.id", "r", vec![]);
    let description = describe_plan(sdl, registry, "{ e { id } }");
    for part in ["<User.id:User{r}>", "<Admin.id:Admin{r}>"] {
        assert!(description.contains(part), "{description}");
    }
}

#[test]
fn parent_fields() {
    let schema = schema(
        "extend type Query { company: Company } type Company { companyName: String, user: User }
         type User { parent: Company @parent, name: String }",
    );
    for (selections, expected) in [
        ("parent { companyName }", "Query{company{user{name<User.name:User{parent{companyName}}>}}}"),
        ("parent { user { name } }", "Query{company{user{name<User.name:User{parent{user{name<User.name:^>}}}>}}}"),
    ] {
        let registry = MockRegistry::default().field_resolver("User.name", selections, vec![]);
        let fixture = Fixture { parameters: Parameters::new("", schema.clone(), Arc::new(registry)) };
        assert_eq!(expected, fixture.describe("{ company { user { name } } }"));
    }
}

#[test]
fn impossible_fragments_are_left_out() {
    let registry = MockRegistry::default()
        .field_resolver("Foo.x", "... on Shared { ... on Bar { y } }", vec![])
        .field_resolver("Bar.y", "z", vec![]);
    let sdl = "type Query { foo: Foo } interface Shared { x: Int } type Foo implements Shared { x: Int }
               type Bar implements Shared { x: Int, y: Int, z: Int }";
    let fixture = Fixture::new(sdl, registry);
    let required = fixture.parameters.registry.for_field("Foo", "x").remove(0);
    for factory in [&DefaultQueryPlanFactory as &dyn QueryPlanFactory, &CachedQueryPlanFactory::default()] {
        let plan = factory.build_from_required_selection_set(&fixture.parameters, &required).unwrap();
        assert_eq!(Some(required.id()), plan.required_selection_set_id);
        assert_eq!("Foo{on Shared{}}", describe(&plan, &fixture.parameters.schema));
    }
}

struct CountingResolver {
    name: String,
    required: Arc<RequiredSelectionSet>,
    reads: AtomicUsize,
}
impl CountingResolver {
    fn new(name: &str) -> Arc<Self> {
        let required = RequiredSelectionSet::new(parse_selections("Query", "z").unwrap(), vec![], false).unwrap();
        Arc::new(Self { name: name.into(), required: Arc::new(required), reads: AtomicUsize::new(0) })
    }
}
impl VariablesResolver for CountingResolver {
    fn variable_names(&self) -> IndexSet<String> {
        [self.name.clone()].into_iter().collect()
    }
    fn required_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        self.reads.fetch_add(1, Ordering::Relaxed);
        Some(&self.required)
    }
    fn resolve<'a>(
        &'a self,
        _: &'a ResolveContext,
        _: &'a Arc<dyn EngineExecutionContext>,
    ) -> BoxFuture<'a, Result<JsonMap, Throwable>> {
        unreachable!()
    }
}

#[test]
fn plans_for_variables() {
    let sdl = "type Query { x: Int, y(a: Int): Int, z: Int, c: Container } type Container { y(a: Int): Int }";
    for (selections, is_needed, expected) in [
        ("y(a: $v)", true, "y"),
        ("y @skip(if: $v)", true, "y?"),
        ("c { y(a: $v) }", true, "c{y}"),
        ("c { ... { y(a: $v) } }", true, "c{on Container{y}}"),
        ("... { y(a: $v) }", true, "on Query{y}"),
        ("... @include(if: $v) { y }", true, "on Query?{y?}"),
        ("fragment Main on Query { c { ...T } } fragment T on Container { y(a: $v) }", true, "c{...T}"),
        ("fragment Main on Query { ...T } fragment T on Query { y(a: $v) }", true, "...T"),
        ("fragment Main on Query { ...T @include(if: $v) } fragment T on Query { y }", true, "...T?"),
        ("y @include(if: false) @skip(if: $v)", false, ""),
        ("fragment Main on Query { ...T @skip(if: true) } fragment T on Query { y(a: $v) }", false, ""),
    ] {
        let resolver = CountingResolver::new("v");
        let registry = MockRegistry::default().field_checker("Query.x", selections, vec![resolver.clone()]);
        let fixture = Fixture::new(sdl, registry);
        let outer = fixture.plan("{ x }");
        assert_eq!(usize::from(is_needed), resolver.reads.load(Ordering::Relaxed), "{selections}");
        let plan = child(&outer, "x");
        assert_eq!(if is_needed { vec!["v"] } else { vec![] }, variables(&plan), "{selections}");
        assert_eq!(usize::from(is_needed), plan.variables_resolvers.len());
        assert!(outer.child_plan_ids.is_empty());
        let description = describe(&plan, &fixture.parameters.schema);
        let needs = if is_needed { "needs[Query{z}]" } else { "" };
        assert!(description.starts_with(&format!("Query{{{expected}}}{needs}")), "{description}");
        assert_eq!(!is_needed, plan.fragments.map.is_empty() && !is_needed);
    }
}

#[test]
fn plans_for_type_checkers() {
    let sdl = "type Query { x: X, w: X } type X { y: Int, z: Int }";
    let registry = MockRegistry::default().type_checker("X", "z", vec![]);
    assert_eq!("Query{xis[X{z}]{y}}", describe_plan(sdl, registry, "{ x { y } }"));

    let sdl = "type Query { n: Node } interface Node { id: Int, y: Int } type X implements Node { id: Int, y: Int }
               type Y implements Node { id: Int, y: Int, z: Int }";
    let registry = MockRegistry::default().type_checker("X", "id", vec![]).type_checker("Y", "z", vec![]);
    let plan = Fixture::new(sdl, registry).plan("{ n { y } }");
    let plans = &field(&plan.selection_set, "n").field_type_child_plans;
    for (type_name, key) in [("X", "id"), ("Y", "z")] {
        let plans = plans.plans_for(type_name).unwrap();
        assert_eq!(1, plans.len());
        assert_eq!(plans[0].selection_set.parent_type, type_name);
        field(&plans[0].selection_set, key);
    }
    assert!(plans.plans_for("Query").unwrap().is_empty());
}

#[test]
fn cycles() {
    let variable = |name: &str| {
        let z = parse_selections("Query", "z").unwrap();
        let binding = [SelectionSetVariable::from_object_field(name, "z")];
        from_selection_set_variables(Some(&z), None, &binding, true, None).unwrap()
    };
    let sdl = "type Query { x: Int, y(a: Int): Int, z: Int, zz: String, a: Int, b: Int }";
    let registry = MockRegistry::default().field_checker("Query.x", "x", vec![]);
    assert_eq!("Query{x<Query.x:Query{x<Query.x:^>}>}", describe_plan(sdl, registry, "{ x }"));

    let registry = MockRegistry::default().field_checker("Query.a", "b", vec![]).field_checker("Query.b", "a", vec![]);
    let expected = "Query{a<Query.a:Query{b<Query.b:Query{a<Query.a:^>}>}>}";
    assert_eq!(expected, describe_plan(sdl, registry, "{ a }"));

    let registry = MockRegistry::default()
        .field_checker("Query.x", "y(a: $v)", variable("v"))
        .field_resolver("Query.z", "zz", vec![])
        .field_checker("Query.z", "x", vec![]);
    let z = "z<Query.z:Query{zz}><Query.z:Query{x<Query.x:^>}>";
    assert_eq!(format!("Query{{x<Query.x:Query{{y}}needs[Query{{{z}}}]>}}"), describe_plan(sdl, registry, "{ x }"));

    let sdl = "type Query { x: X } type X { y: X, z: Int }";
    let registry = MockRegistry::default().type_checker("X", "y { z }", vec![]);
    assert_eq!("Query{xis[X{yis[^]{z}}]{z}}", describe_plan(sdl, registry, "{ x { z } }"));
}

#[test]
fn many_cycles_between_implementations() {
    let mut registry = MockRegistry::default();
    for ty in ["A", "B"] {
        let frag = format!("fragment Main on {ty} {{ ...F }} fragment F on I {{ x y z }}");
        registry = registry
            .type_checker(ty, &frag, vec![])
            .field_checker(&format!("{ty}.x"), &frag, vec![])
            .field_checker(&format!("{ty}.y"), &frag, vec![])
            .field_checker_on("Query", &format!("{ty}.z"), "v { v }", vec![]);
    }
    let sdl = "interface I { x: Int, y: Int, z: Int } type A implements I { x: Int, y: Int, z: Int }
               type B implements I { x: Int, y: Int, z: Int } type V { v: String } type Query { i: I, v: V }";
    let fixture = Fixture::new(sdl, registry);
    assert_eq!(1, fixture.plan("{ i { x } }").selection_set.selections.len());
    assert!(fixture.describe("{ i { x } }").contains("<A.z:Query{v{v}}>"));
}

#[test]
fn execution_conditions() {
    let registry = MockRegistry::default().field_resolver("Query.x", "y", vec![]);
    let mut fixture = Fixture::new("type Query { x: Int, y: Int }", registry);
    assert!(fixture.plan("{ x }").execution_condition.should_execute(None));
    let never: Arc<dyn QueryPlanExecutionCondition> = Arc::new(|_: Option<&dyn CortenQLDataFetchingEnvironment>| false);
    fixture.parameters.execution_condition = never;
    let plan = fixture.plan("{ x }");
    assert!(!plan.execution_condition.should_execute(None));
    assert!(child(&plan, "x").execution_condition.should_execute(None));
}

struct MockResolver {
    is_selective: bool,
    metadata: ResolverMetadata,
}
impl FieldResolverDispatcher for MockResolver {
    fn object_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        None
    }
    fn query_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        None
    }
    fn is_selective(&self) -> bool {
        self.is_selective
    }
    fn resolver_metadata(&self) -> &ResolverMetadata {
        &self.metadata
    }
    fn resolve<'a>(
        &'a self,
        _: JsonMap,
        _: Arc<dyn EngineObjectDataFactory>,
        _: Arc<dyn EngineObjectDataFactory>,
        _: Option<Arc<dyn EngineSelectionSet>>,
        _: &'a Arc<dyn EngineExecutionContext>,
        _: Option<&'a ResolverInstrumentationContext>,
    ) -> BoxFuture<'a, Result<EngineValue, Throwable>> {
        unreachable!()
    }
}
/// `Query.q` has a resolver and `Query.s` a selective one.
fn dispatchers() -> Arc<DispatcherRegistry> {
    let mut registry = DispatcherRegistry::default();
    for (field, is_selective) in [("q", false), ("s", true)] {
        let resolver = MockResolver { is_selective, metadata: ResolverMetadata::for_mock(field) };
        registry.field_resolvers.insert(("Query".into(), field.into()), Arc::new(resolver));
    }
    Arc::new(registry)
}

#[test]
fn resolved_by() {
    let mut fixture = Fixture::new("type Query { q: Query, s: Query, x: Query }", MockRegistry::default());
    fixture.parameters.dispatcher_registry = dispatchers();
    let plan = fixture.plan("{ x { x { __typename } } q { x { ... { x { __typename } } } } }");
    let resolved_by = |field: &Field| field.resolved_by_coordinate.as_ref().map(|(_, field)| field.clone());
    let below = |found: &Arc<Field>| field(found.selection_set.as_ref().unwrap(), "x").clone();
    let (x, q) = (field(&plan.selection_set, "x"), field(&plan.selection_set, "q"));
    assert_eq!((None, None), (resolved_by(x), resolved_by(&below(x))));
    assert_eq!((Some("q".into()), Some("q".into())), (resolved_by(q), resolved_by(&below(q))));
    let below_q = below(q);
    let Selection::InlineFragment(inline) = &below_q.selection_set.as_ref().unwrap().selections[0] else { panic!() };
    assert_eq!(Some("q".into()), resolved_by(field(&inline.selection_set, "x")));
}

#[test]
fn field_predicates() {
    let (has_resolver, is_selective) =
        (FieldPredicate::has_resolver(dispatchers()), FieldPredicate::is_resolver_selective(dispatchers()));
    let test = |predicate: &FieldPredicate| ["q", "s", "x"].map(|field| predicate.test("Query", field));
    assert_eq!([true, true, false], test(&has_resolver));
    assert_eq!([false, true, false], test(&is_selective));
    assert!(!has_resolver.test("Other", "q"));
    let is_x = FieldPredicate::new(|_, field| field == "x");
    assert_eq!([false, true, true], test(&is_selective.clone().or(is_x)));
    for (predicate, expected) in [(FieldPredicate::NEVER, [false, true, false]), (FieldPredicate::ALWAYS, [true; 3])] {
        assert_eq!(expected, test(&predicate.clone().or(is_selective.clone())));
        assert_eq!(expected, test(&is_selective.clone().or(predicate)));
    }
}

#[test]
fn cache() {
    let fixture = Fixture::new("type Query { x: Int, y: Int }", MockRegistry::default());
    let factory = CachedQueryPlanFactory::default();
    let plan = fixture.build(&factory, "{ x y }");
    assert!(Arc::ptr_eq(&plan, &fixture.build(&factory, "{ x y }")));
    assert!(!Arc::ptr_eq(&fixture.plan("{ x }"), &fixture.plan("{ x }")));
    let other = Fixture::new("type Query { x: Int, y: Int }", MockRegistry::default());
    assert!(!Arc::ptr_eq(&plan, &other.build(&factory, "{ x y }")));
    assert_eq!((3, 1), (factory.stats().request_count(), factory.stats().hit_count()));

    // A document that is not what the text says neither uses nor fills the cache.
    let factory = CachedQueryPlanFactory::default();
    let rewritten = || factory.build(&fixture.with("{ x y }"), &document("{ x }"), None, None, false).unwrap();
    assert_eq!(1, rewritten().selection_set.selections.len());
    assert_eq!(2, fixture.build(&factory, "{ x y }").selection_set.selections.len());
    assert_eq!(1, rewritten().selection_set.selections.len());
    assert_eq!(1, factory.stats().request_count());

    // Failures are not kept.
    let parameters = fixture.with("{ x }");
    failure::<IllegalStateException>(factory.build(&parameters, &document("{ z }"), None, None, true));
    factory.build(&parameters, &document("{ x }"), None, None, true).unwrap();
}

#[test]
fn the_cache_is_limited_by_memory() {
    let fixture = Fixture::new("type Query { x: Int, y: Int }", MockRegistry::default());
    let kept = |texts: &[String]| {
        let factory = CachedQueryPlanFactory::new(None, 100_000);
        texts.iter().for_each(|text| drop(fixture.build(&factory, text)));
        texts.len() as u64 - factory.stats().eviction_count()
    };
    let queries = |fields: &str| Vec::from_iter((0..50).map(|i| format!("{{ a{i}: x {fields} }}")));
    let (small, large, too_large) =
        (kept(&queries("")), kept(&queries(&"y ".repeat(10))), kept(&queries(&"y ".repeat(100))));
    assert!(small > large && large > 0, "{small} {large}");
    assert_eq!(0, too_large);
}

#[test]
fn cached_subqueries() {
    let fixture = Fixture::new("type Query { x: Int, y: Int }", MockRegistry::default());
    let factory = CachedQueryPlanFactory::default();
    let build = |selections: &ParsedSelections,
                 attribution: &ExecutionAttribution,
                 condition: &Arc<dyn QueryPlanExecutionCondition>| {
        let attribution = Some(attribution.clone());
        factory.build_from_parsed_selections(&fixture.parameters, selections, attribution, condition.clone()).unwrap()
    };
    let x = parse_selections("Query", "x").unwrap();
    let default = ExecutionAttribution::default();
    let never: Arc<dyn QueryPlanExecutionCondition> = Arc::new(|_: Option<&dyn CortenQLDataFetchingEnvironment>| false);
    let plan = build(&x, &default, &always_execute());
    assert!(Arc::ptr_eq(&plan, &build(&x, &default, &always_execute())));
    let patched = build(&x, &ExecutionAttribution::from_resolver("One"), &never);
    assert_eq!(Some(ExecutionAttribution::from_resolver("One")), patched.attribution);
    assert!(Arc::ptr_eq(&never, &patched.execution_condition));
    assert!(Arc::ptr_eq(&plan.selection_set, &patched.selection_set));
    assert_eq!(1, factory.stats().miss_count());

    // The same spread of different fragments. Upstream gives both the first plan.
    for field_name in ["x", "y"] {
        let text = format!("fragment Main on Query {{ ...F }} fragment F on Query {{ {field_name} }}");
        let plan = build(&parse_selections("Query", &text).unwrap(), &default, &always_execute());
        field(&plan.fragments.get("F").unwrap().selection_set, field_name);
    }
}

#[test]
fn cached_required_plans() {
    let required_x =
        MockRegistry::default().field_checker("Query.x", "z", vec![]).field_checker("Query.y", "z", vec![]);
    let fixture = Fixture::new("type Query { x: Int, y: Int, z: Int }", required_x);
    let factory = CachedQueryPlanFactory::default();
    let (one, two) = (fixture.build(&factory, "{ x y }"), fixture.build(&factory, "{ x z }"));
    assert!(Arc::ptr_eq(&child(&one, "x"), &child(&two, "x")));
    // Equal selections of two fields are still two sets.
    assert!(!Arc::ptr_eq(&child(&one, "x"), &child(&one, "y")));

    let registry = MockRegistry::default().type_checker("X", "y { z }", vec![]);
    let fixture = Fixture::new("type Query { x: X, w: X } type X { y: X, z: Int }", registry);
    let plan = fixture.build(&factory, "{ x { z } w { z } }");
    let type_plan = |set: &SelectionSet, key| field(set, key).field_type_child_plans.plans_for("X").unwrap().remove(0);
    let x = type_plan(&plan.selection_set, "x");
    assert!(Arc::ptr_eq(&x, &type_plan(&plan.selection_set, "w")));
    assert!(Arc::ptr_eq(&x, &type_plan(&x.selection_set, "y")));
}

/// `b` is built as a part of `a`, where it lacks the plan for `a`. On its own it must be complete.
#[test]
fn incomplete_plans_are_not_shared() {
    let registry = MockRegistry::default().field_checker("Query.a", "b", vec![]).field_checker("Query.b", "a", vec![]);
    let fixture = Fixture::new("type Query { a: Int, b: Int }", registry);
    let factory = CachedQueryPlanFactory::default();
    let schema = &fixture.parameters.schema;
    let a = fixture.build(&factory, "{ a }");
    let b = fixture.build(&factory, "{ b }");
    assert_eq!("Query{a<Query.a:Query{b<Query.b:Query{a<Query.a:^>}>}>}", describe(&a, schema));
    assert_eq!("Query{b<Query.b:Query{a<Query.a:Query{b<Query.b:^>}>}>}", describe(&b, schema));
}

/// Plans refer to each other and to the cache. None of that may keep them alive.
#[test]
fn plans_are_freed() {
    let registry = || MockRegistry::default().type_checker("X", "y { z }", vec![]).field_checker("X.z", "z", vec![]);
    let sdl = "type Query { x: X } type X { y: X, z: Int }";
    let observe = |factory: Box<dyn QueryPlanFactory>| -> Vec<Weak<QueryPlan>> {
        let fixture = Fixture::new(sdl, registry());
        // The cache frees its entries with a delay, so this plan stays out of it.
        let plan = factory.build(&fixture.parameters, &document("{ x { z } }"), None, None, false).unwrap();
        let checker = field(&plan.selection_set, "x").field_type_child_plans.plans_for("X").unwrap().remove(0);
        let nested = field(&checker.selection_set, "y").field_type_child_plans.plans_for("X").unwrap().remove(0);
        vec![Arc::downgrade(&plan), Arc::downgrade(&checker), Arc::downgrade(&nested)]
    };
    for factory in
        [Box::new(DefaultQueryPlanFactory) as Box<dyn QueryPlanFactory>, Box::<CachedQueryPlanFactory>::default()]
    {
        assert!(observe(factory).iter().all(|plan| plan.upgrade().is_none()));
    }
    // A plan that outlives the set it was built in builds what it needs again.
    let fixture = Fixture::new(sdl, registry());
    let required = fixture.parameters.registry.for_type_checker("X").remove(0);
    let plan = DefaultQueryPlanFactory.build_from_required_selection_set(&fixture.parameters, &required).unwrap();
    let again = field(&plan.selection_set, "y").field_type_child_plans.plans_for("X").unwrap();
    assert_eq!(Some(required.id()), again[0].required_selection_set_id);
}

#[test]
fn concurrent_builds() {
    let registry = MockRegistry::default().field_checker("Query.a", "b", vec![]).field_checker("Query.b", "a", vec![]);
    let fixture = Fixture::new("type Query { a: Int, b: Int }", registry);
    for _ in 0..20 {
        let factory = CachedQueryPlanFactory::default();
        let plans: Vec<_> = std::thread::scope(|scope| {
            let build = |i: usize| fixture.build(&factory, ["{ a }", "{ b }"][i % 2]);
            let threads: Vec<_> = (0..8).map(|i| scope.spawn(move || build(i))).collect();
            threads.into_iter().map(|thread| thread.join().unwrap()).collect()
        });
        assert!(plans.iter().skip(2).zip(&plans).all(|(a, b)| Arc::ptr_eq(a, b)));
        assert_eq!((2, 8), (factory.stats().miss_count(), factory.stats().request_count()));
    }
}

fn recorded(snapshotter: &Snapshotter) -> IndexMap<String, f64> {
    let metrics = snapshotter.snapshot().into_vec().into_iter().map(|(key, _, _, value)| {
        let labels: String = key.key().labels().map(|label| format!(" {}", label.value())).collect();
        let value = match value {
            DebugValue::Counter(count) => count as f64,
            DebugValue::Gauge(value) => value.into_inner(),
            DebugValue::Histogram(values) => values.len() as f64,
        };
        (format!("{}{labels}", key.key().name()), value)
    });
    metrics.collect()
}

#[test]
fn metrics() {
    let fixture = Fixture::new("type Query { x: Int }", MockRegistry::default());
    let selections = parse_selections("Query", "x").unwrap();
    for is_document in [true, false] {
        let recorder = DebuggingRecorder::new();
        let snapshotter = recorder.snapshotter();
        let factory = CachedQueryPlanFactory::new(Some(Arc::new(recorder)), DEFAULT_MAXIMUM_BYTES);
        for _ in 0..2 {
            if is_document {
                fixture.build(&factory, "{ x }");
            } else {
                let condition = always_execute();
                factory.build_from_parsed_selections(&fixture.parameters, &selections, None, condition).unwrap();
            }
        }
        let recorded = recorded(&snapshotter);
        assert_eq!(1.0, recorded[&format!("{CACHE_REQUESTS_METRIC_NAME} miss")]);
        assert_eq!(1.0, recorded[&format!("{CACHE_REQUESTS_METRIC_NAME} hit")]);
        assert_eq!(1.0, recorded[&format!("{CACHE_LOADS_METRIC_NAME} success")]);
        assert_eq!(1.0, recorded[&format!("{CACHE_LOAD_DURATION_METRIC_NAME} success")]);
        assert_eq!(1.0, recorded[CACHE_SIZE_METRIC_NAME]);
        assert!(!recorded.contains_key(&format!("{CACHE_LOADS_METRIC_NAME} failure")));
    }
}

#[test]
fn build_from_selections() {
    let schema = schema(
        "extend type Query { user: User, item(id: ID!): Item } interface Item { id: ID! }
         type User implements Item { id: ID!, name: String, email: String, profile: Profile }
         type Profile { bio: String }",
    );
    let parameters = Parameters::new("", schema.clone(), Arc::new(MockRegistry::default()));
    let factory = CachedQueryPlanFactory::default();
    let build = |type_name: &str, selections: &str, variables| {
        let selections = select(&schema, type_name, selections, variables);
        let condition = always_execute();
        factory.build_from_selections(&parameters, &selections, None, condition, &Default::default())
    };
    for (type_name, selections, variables, expected) in [
        ("Query", "user { id name }", json!({}), "Query{on Query{user{id name}}}"),
        ("User", "userId: id name email", json!({}), "User{on User{userId name email}}"),
        ("Query", "item(id: $id) { id }", json!({ "id": "1" }), "Query{on Query{item{id}}}"),
        (
            "User",
            "fragment F on User { name email } fragment Main on User { id ...F profile { bio } }",
            json!({}),
            "User{on User{id name email profile{bio}}}",
        ),
    ] {
        let plan = build(type_name, selections, variables.clone()).unwrap();
        assert_eq!(expected, describe(&plan, &schema));
        assert!(Arc::ptr_eq(&plan, &build(type_name, selections, variables).unwrap()));
    }
    let mixed = build("Item", "id ... on User { name }", json!({})).unwrap();
    assert_eq!(2, mixed.selection_set.selections.len());
    let (user, item) = (build("User", "id", json!({})).unwrap(), build("Item", "id", json!({})).unwrap());
    assert!(*user.parent_type() == "User" && *item.parent_type() == "Item");
    let error = failure::<IllegalArgumentException>(build("Query", "user @skip(if: true) { id }", json!({})));
    assert_eq!("Empty EngineSelectionSet is not supported for subquery execution", (*error).to_string());
    let empty = ParsedSelections::empty("Query");
    failure::<IllegalArgumentException>(factory.build_from_parsed_selections(
        &parameters,
        &empty,
        None,
        always_execute(),
    ));
}
