// Ported from QueryPlanFilterTest.kt. The tests compare the filtered plans as text.
use std::sync::Arc;

use apollo_compiler::collections::IndexSet;
use cortenql_errors::throwable::{IllegalArgumentException, IllegalStateException, Throwable};
use cortenql_graphql::ast_node::parse_document;
use futures_util::future::BoxFuture;
use serde_json::{json, Value as JsonValue};

use super::key_tree_test::parse_tree;
use super::mock_registry::MockRegistry;
use super::{failure, map, name, plain_schema};
use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_schema::EngineSchema;
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::selections_parser::parse_selections;
use crate::api::variables_resolver::{ResolveContext, VariablesResolver};
use crate::api::JsonMap;
use crate::runtime::execution::collect_fields::{CollectContext, CollectFields, DefaultCollectFields};
use crate::runtime::mat::{filter_plan, PlanContext};
use crate::runtime::query_plan::factory::{DefaultQueryPlanFactory, Parameters, QueryPlanFactory};
use crate::runtime::query_plan::{Field, QueryPlan, Selection, SelectionSet};

struct Fixture {
    schema: EngineSchema,
    plan: QueryPlan,
    variables: JsonValue,
    incremental: bool,
}
impl Fixture {
    fn new(sdl: &str, query: &str) -> Self {
        Self::with(sdl, query, MockRegistry::default())
    }
    fn with(sdl: &str, query: &str, registry: MockRegistry) -> Self {
        let schema = plain_schema(sdl);
        let parameters = Parameters::new(query, schema.clone(), Arc::new(registry));
        let document = parse_document(query).unwrap();
        let plan = DefaultQueryPlanFactory.build(&parameters, &document, None, None, false).unwrap();
        Self { schema, plan: QueryPlan::clone(&plan), variables: json!({}), incremental: false }
    }
    fn context(&self, plan: &QueryPlan, variables: JsonValue) -> PlanContext {
        let collect = CollectContext {
            schema: self.schema.clone(),
            variables: Arc::new(map(variables)),
            fragments: plan.fragments.clone(),
            field_rss_origin_filtering_kill_switch_enabled: false,
            incremental_execution_enabled: self.incremental,
        };
        PlanContext { collect, collect_fields: Arc::default() }
    }
    /// A shape that is not on the query type is for the selections below the first field.
    fn try_filter(&self, shape: &str) -> Result<QueryPlan, Throwable> {
        let root = &self.plan.selection_set;
        let source = match shape.starts_with("Query") {
            true => root,
            false => fields(root)[0].selection_set.as_ref().unwrap(),
        };
        let context = self.context(&self.plan, self.variables.clone());
        filter_plan(&self.plan, &parse_tree(shape), &context, source, None)
    }
    fn filter(&self, shape: &str) -> QueryPlan {
        let filtered = self.try_filter(shape).unwrap();
        assert!(filtered.fragments.map.is_empty());
        filtered
    }
    fn text(&self, plan: &QueryPlan) -> String {
        let selections = plan.selection_set.to_ast(self.schema.schema());
        let printed: Vec<_> = selections.iter().map(|s| s.serialize().no_indent().to_string()).collect();
        printed.join(" ")
    }
    /// The result keys that are selected with these variables.
    fn collected(&self, plan: &QueryPlan, set: &Arc<SelectionSet>, on: &str, variables: JsonValue) -> Vec<String> {
        let context = self.context(plan, variables).collect;
        let collected = DefaultCollectFields.collect(&context, set, &name(on), None).unwrap();
        collected.fields.keys().map(ToString::to_string).collect()
    }
}
fn fields(set: &SelectionSet) -> Vec<&Arc<Field>> {
    set.selections.iter().filter_map(|s| if let Selection::Field(field) = s { Some(field) } else { None }).collect()
}
fn variables(plan: &QueryPlan) -> Vec<&str> {
    let mut names: Vec<_> = plan.variable_definitions.iter().map(|definition| definition.name.as_str()).collect();
    names.sort_unstable();
    names
}

const FOO: &str = "type Query { foo: Foo z(arg: String): String }
    type Foo { x: ID y(arg: String): String z: Foo next: Foo } directive @tag(value: Int!) on FIELD";
const ABSTRACT: &str = "type Query { value: Abstract } interface Abstract { x: Int y: Int }
    type Impl1 implements Abstract { x: Int y: Int } type Impl2 implements Abstract { x: Int y: Int }";

#[test]
fn only_the_shape_is_kept() {
    let nested = "query ($y: String, $z: String) { foo { ...Outer x } z(arg: $z) }
        fragment Outer on Foo { ...Inner } fragment Inner on Foo { y(arg: $y) next { x } }";
    for (sdl, query, shape, expected, expected_variables) in [
        // Aliases, arguments and directives stay.
        (
            FOO,
            "query ($i: Boolean!, $y: String, $z: String) { foo { aliasY: y(arg: $y) @include(if: $i) x } z(arg: $z) }",
            "Query.foo[Foo.aliasY:y(arg=\"y\")]",
            "foo { aliasY: y(arg: $y) @include(if: $i) }",
            &["i", "y"][..],
        ),
        // Each occurrence of a field stays.
        (
            FOO,
            "{ foo @tag(value: 1) { x } foo @tag(value: 2) { y } }",
            "Query.foo[Foo.x Foo.y]",
            "foo @tag(value: 1) { x } foo @tag(value: 2) { y }",
            &[],
        ),
        (
            FOO,
            "{ foo { next { next { __typename } } next { next { next { __typename } } } } }",
            "Foo.next[Foo.next[Foo.next]]",
            // The shape has nothing below the last one.
            "next { next { __typename } } next { next { next } }",
            &[],
        ),
        // A field that is not selected is not added.
        (FOO, "{ foo { x } }", "Query.foo[Foo.x Foo.y]", "foo { x }", &[]),
        // Fragments are filtered for each place on their own.
        (
            FOO,
            "{ foo { ...F z { ...F } } } fragment F on Foo { x y }",
            "Query.foo[Foo.x Foo.z[Foo.y]]",
            "foo { x z { y } }",
            &[],
        ),
        (FOO, "{ foo { ... on Foo { x y } z { x } } }", "Query.foo[Foo.x]", "foo { x }", &[]),
        (FOO, "{ foo { ...F y } } fragment F on Foo { x }", "Query.foo[Foo.y]", "foo { y }", &[]),
        (FOO, nested, "Query.foo[Foo.y(arg=\"y\")]", "foo { y(arg: $y) }", &["y"]),
        (
            FOO,
            "{ foo { ...F ...G @skip(if: true) } } fragment F on Foo { x y } fragment G on Foo { z { x } }",
            "Query.foo[Foo.x]",
            "foo { x }",
            &[],
        ),
        // Conditions of fragments are applied, those of fields are kept.
        (
            FOO,
            "query ($i: Boolean!, $j: Boolean!) { ... @include(if: $i) { foo @include(if: $j) { x } } }",
            "Query.foo[Foo.x]",
            "foo @include(if: $j) { x }",
            &["j"],
        ),
        (FOO, "{ foo { x @skip(if: true) y } }", "Query.foo[Foo.x Foo.y]", "foo { y }", &[]),
        // Every object type has its own selections.
        (
            ABSTRACT,
            "query ($i: Boolean!) { value { ... on Impl1 @include(if: $i) { x } } }",
            "Query.value[Impl1.x]",
            "value { ... on Impl1 { x } }",
            &[],
        ),
        (
            ABSTRACT,
            "{ value { x y } }",
            "Query.value[Impl1.x Impl2.y]",
            "value { ... on Impl1 { x } ... on Impl2 { y } }",
            &[],
        ),
        (ABSTRACT, "{ value { x y } }", "Impl1.x Impl2.y", "... on Impl1 { x } ... on Impl2 { y }", &[]),
        (FOO, "{ foo { x y } }", "Foo.x", "x", &[]),
        // Selections stay valid if nothing is left.
        (FOO, "{ foo { x @skip(if: true) } }", "Query.foo[Foo]", "foo { __typename }", &[]),
    ] {
        let mut fixture = Fixture::new(sdl, query);
        fixture.variables = json!({ "i": true, "j": true, "y": "y", "z": "z" });
        let filtered = fixture.filter(shape);
        assert_eq!(expected, fixture.text(&filtered), "{query}");
        assert_eq!(expected_variables, variables(&filtered), "{query}");
    }
}

#[test]
fn composite_fields_stay_traversable() {
    let fixture = Fixture::new(FOO, "{ foo { x @skip(if: true) } }");
    let filtered = fixture.filter("Query.foo");
    assert!(fields(&filtered.selection_set)[0].selection_set.is_some());
}

#[test]
fn deferred_occurrences_are_kept() {
    let query = "{ ...F @defer(label: \"first\") ...F @defer(label: \"second\") } fragment F on Query { foo { x y } }";
    for (incremental, expected) in [(true, "foo { x } foo { x }"), (false, "foo { x }")] {
        let fixture = Fixture { incremental, ..Fixture::new(FOO, query) };
        assert_eq!(expected, fixture.text(&fixture.filter("Query.foo[Foo.x]")));
    }
}

/// A condition that was applied must not be asked for again, since its variable is gone.
#[test]
fn applied_conditions_are_removed() {
    for (query, with, without) in [
        ("query ($i: Boolean!) { ... @include(if: $i) { foo { x } } }", &["foo"][..], &["foo"][..]),
        ("query ($no: Boolean!) { ... @skip(if: $no) { foo { x } } }", &["foo"], &["foo"]),
        ("query ($i: Boolean!, $j: Boolean!) { ... @include(if: $i) { foo @include(if: $j) { x } } }", &["foo"], &[]),
    ] {
        let mut fixture = Fixture::new(FOO, query);
        fixture.variables = json!({ "i": true, "j": true, "no": false });
        let plan = fixture.filter("Query.foo[Foo.x]");
        let collected = |j: bool| fixture.collected(&plan, &plan.selection_set, "Query", json!({ "j": j }));
        assert_eq!(with, collected(true));
        assert_eq!(without, collected(false));
    }
    let query = "query ($i: Boolean!) { value { ... on Impl1 @include(if: $i) { x } } }";
    let mut fixture = Fixture::new(ABSTRACT, query);
    fixture.variables = json!({ "i": true });
    let plan = fixture.filter("Query.value[Impl1.x]");
    let below = fields(&plan.selection_set)[0].selection_set.clone().unwrap();
    assert_eq!(vec!["x"], fixture.collected(&plan, &below, "Impl1", json!({})));
    assert!(fixture.collected(&plan, &below, "Impl2", json!({})).is_empty());
}

#[test]
fn excluded_keys_are_kept() {
    let fixture = Fixture::new(FOO, "{ foo { x @skip(if: true) y } }");
    let filtered = fixture.filter("Query.foo[Foo.y]");
    let below = fields(&filtered.selection_set)[0].selection_set.as_ref().unwrap();
    let excluded: Vec<_> = below.conditionally_excluded_coordinates.iter().cloned().collect();
    assert_eq!(vec![("Foo".to_owned(), "x".to_owned())], excluded);
}

#[test]
fn child_plans_stay_with_their_fields() {
    let registry = MockRegistry::default().field_checker("Foo.x", "y", vec![]).field_checker("Foo.y", "x", vec![]);
    let fixture = Fixture::with(FOO, "{ foo { x y } }", registry);
    let ids = |plan: &QueryPlan| -> Vec<_> {
        let below = fields(&plan.selection_set)[0].selection_set.clone().unwrap();
        fields(&below)[0].child_plans.iter().map(|child| child.required_selection_set_id).collect()
    };
    let filtered = fixture.filter("Query.foo[Foo.x]");
    assert_eq!(1, ids(&filtered).len());
    assert_eq!(ids(&fixture.plan), ids(&filtered));
    assert!(filtered.child_plan_ids.is_empty());
}

struct Resolver(&'static str, Arc<RequiredSelectionSet>);
impl VariablesResolver for Resolver {
    fn variable_names(&self) -> IndexSet<String> {
        [self.0.to_owned()].into_iter().collect()
    }
    fn required_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        Some(&self.1)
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
fn only_used_variables_are_resolved() {
    let sdl = "type Query { foo: Foo } type Foo { x(arg: String): String z(arg: String): String }";
    let mut fixture = Fixture::new(sdl, "query ($x: String!, $z: String!) { foo { x(arg: $x) z(arg: $z) } }");
    fixture.variables = json!({ "x": "a", "z": "b" });
    let required = |selections: &str| {
        let parsed = parse_selections("Foo", selections).unwrap();
        Arc::new(RequiredSelectionSet::new(parsed, vec![], false).unwrap())
    };
    let (for_x, for_z) = (required("x"), required("z"));
    fixture.plan.variables_resolvers = vec![Arc::new(Resolver("x", for_x.clone())), Arc::new(Resolver("z", for_z))];
    let filtered = fixture.filter("Query.foo[Foo.x(arg=\"a\")]");
    let names: Vec<_> = filtered.variables_resolvers.iter().flat_map(|resolver| resolver.variable_names()).collect();
    assert_eq!(vec!["x"], names);
    assert_eq!(vec![for_x.id()], filtered.child_plan_ids);
}

#[test]
fn impossible_shapes() {
    let fixture = Fixture::new(FOO, "{ foo { x } }");
    let error = failure::<IllegalStateException>(fixture.try_filter("Query.foo Foo.x"));
    assert_eq!("Selection set on `Query` cannot be projected to another concrete type", (*error).to_string());
    let error = failure::<IllegalArgumentException>(fixture.try_filter("Query.foo[Foo.x[Foo.x]]"));
    assert_eq!("Field `Foo.x` has child selections but is not composite", (*error).to_string());
}
