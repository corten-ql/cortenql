// Ported from MatHelpersTest.kt. Running a resolver again with the materialization plan is tested
// with the whole engine, in `engine/wiring`.
use std::sync::Arc;

use cortenql_errors::exceptions::{TenantResolverException, TenantUsageException};
use cortenql_errors::throwable::{IllegalStateException, Throwable};
use serde_json::{json, Value as JsonValue};

use super::execution_test_helpers::{Setup, TestResolver};
use super::key_tree_test::parse_tree;
use super::mat_parameters_test::{capture, object};
use super::{failure, key, key_with, map, name};
use crate::api::engine_value::{EngineValue, ParentManagedValue, StandardResolutionValue};
use crate::api::graphql_error::GraphQLError;
use crate::api::variables_resolver::constant;
use crate::runtime::exceptions::{FieldFetchingException, InternalEngineException};
use crate::runtime::execution::parameters::{ExecutionParameters, PlanParameters};
use crate::runtime::mat::{
    failed_result, key_tree, key_tree_below, materialization_exception, materialization_plan, materialized_object,
    node_initial_resolution_filter, selected_key_tree, FilterResult, HasResolver, KeepAll, KeyTree, KeyTreeFilter,
    OutputFilter, PlanContext,
};
use crate::runtime::query_plan::{QueryPlan, Selection, SelectionSet};
use crate::runtime::resolvers::data_fetcher::DataFetcherResult;
use crate::runtime::value::cancellation;

async fn parameters(sdl: &str, coordinate: &str, query: &str) -> ExecutionParameters {
    ExecutionParameters::clone(&*capture(Setup::new(sdl), coordinate, query).await)
}
fn with_variables(parameters: &ExecutionParameters, variables: JsonValue) -> ExecutionParameters {
    let coerced_variables = Arc::new(map(variables));
    let plan = PlanParameters { coerced_variables, ..PlanParameters::clone(&parameters.plan) };
    ExecutionParameters { plan: Arc::new(plan), ..parameters.clone() }
}
fn below(parameters: &ExecutionParameters) -> KeyTree {
    key_tree_below(parameters, parameters.field().unwrap(), &KeepAll).unwrap()
}

#[tokio::test]
async fn materialized_objects_of_nested_lists() {
    let sdl = "type Query { foos: [[Foo]] } type Foo { value: String }";
    let parameters = parameters(sdl, "Query.foos", "{ foos { value } }").await;
    let expected = object(&parameters, "Foo", [("value", json!("selected").into())]);
    let managed = |value| EngineValue::ParentManaged(ParentManagedValue::new(value).unwrap());
    let inner = EngineValue::List([EngineValue::Null, managed(EngineValue::Object(expected.clone()))].into());
    let outer = [EngineValue::Null, EngineValue::StandardResolution(StandardResolutionValue::new(inner).unwrap())];
    let value = managed(EngineValue::List(outer.into()));
    let find = |indices: &[usize]| materialized_object(&parameters, &value, indices);

    let found = find(&[1, 1]).unwrap().unwrap();
    assert!(std::ptr::addr_eq(Arc::as_ptr(&found), Arc::as_ptr(&expected)));
    assert!(find(&[0, 1]).unwrap().is_none() && find(&[1, 0]).unwrap().is_none());
    // Too long, not an object, and not a list.
    for indices in [&[2][..], &[1], &[1, 1, 0]] {
        failure::<InternalEngineException>(find(indices));
    }
}

#[tokio::test]
async fn errors_of_materialized_items_are_kept() {
    let sdl = "type Query { foos: [Foo] } type Foo { value: String }";
    let parameters = parameters(sdl, "Query.foos", "{ foos { value } }").await;
    let item = DataFetcherResult {
        data: EngineValue::Object(object(&parameters, "Foo", [])),
        errors: vec![GraphQLError::new("warning")],
        ..DataFetcherResult::default()
    };
    let value = EngineValue::List([EngineValue::Null, item.into()].into());
    let messages =
        || -> Vec<_> { parameters.plan.error_accumulator.to_vec().into_iter().map(|error| error.message).collect() };
    assert!(materialized_object(&parameters, &value, &[0]).unwrap().is_none() && messages().is_empty());
    assert!(materialized_object(&parameters, &value, &[1]).unwrap().is_some());
    assert_eq!(vec!["warning"], messages());
}

#[tokio::test]
async fn selected_trees() {
    let items = "type Query { item: Item } interface Item { common: Int }
        type Foo implements Item { common: Int foo: Int } type Bar implements Item { common: Int bar: Int }";
    let foo = "type Query { x(n: Int): Int foo: Foo } type Foo { x: Int y: Int }";
    for (sdl, coordinate, query, selected, under) in [
        (foo, "Query.x", "{ x }", "Query.x", ""),
        (foo, "Query.x", "{ alias: x(n: 1) }", "Query.alias:x(n=1)", ""),
        (foo, "Query.foo", "{ foo { x } }", "Query.foo[Foo.x]", "Foo.x"),
        (items, "Query.item", "{ item { common } }", "Query.item[Foo.common Bar.common]", "Foo.common Bar.common"),
    ] {
        let parameters = parameters(sdl, coordinate, query).await;
        assert_eq!(parse_tree(selected), selected_key_tree(&parameters).unwrap(), "{query}");
        assert_eq!(parse_tree(under), below(&parameters), "{query}");
        let selection_set = Arc::new(SelectionSet::new(name("Query"), vec![]));
        assert!(selected_key_tree(&ExecutionParameters { selection_set, ..parameters }).unwrap().is_empty());
    }

    let query = "{ item { common ... on Foo { foo } ... on Bar { bar } } }";
    let parameters = parameters(items, "Query.item", query).await;
    let set = parameters.field().unwrap().selection_set().unwrap().unwrap().clone();
    for (object_type, expected) in [("Foo", "Foo.common Foo.foo"), ("Bar", "Bar.common Bar.bar")] {
        let tree = key_tree(&parameters.plan.query_plan, &parameters, &set, Some(&name(object_type))).unwrap();
        assert_eq!(parse_tree(expected), tree);
    }
}

#[tokio::test]
async fn required_selections_are_not_part_of_trees() {
    let resolver = TestResolver::batching(|fields| fields.iter().map(|_| Ok(EngineValue::Null)).collect());
    let setup = Setup::new("type Query { foo: Foo } type Foo { x: Int y: Int }");
    let setup = setup.resolver("Foo.y", resolver.on_object("Foo", "x"));
    let parameters = capture(setup, "Query.foo", "{ foo { y } }").await;
    assert_eq!(parse_tree("Query.foo[Foo.y]"), selected_key_tree(&parameters).unwrap());
    assert_eq!(parse_tree("Foo.y"), below(&parameters));
    let owned = OutputFilter::for_field(Arc::new(|_, field| field == "y"));
    assert!(key_tree_below(&parameters, parameters.field().unwrap(), &owned).unwrap().is_empty());
}

#[tokio::test]
async fn trees_are_shared_within_an_execution() {
    let parameters = parameters("type Query { x(a: Int): Int }", "Query.x", "query ($a: Int = 1) { x(a: $a) }").await;
    let tree = |on| key_tree(&parameters.plan.query_plan, &parameters, &parameters.selection_set, on).unwrap();
    assert!(tree(None).same(&tree(None)));
    assert!(tree(None).same(&tree(Some(&name("Query")))));

    let rebound = with_variables(&parameters, json!({ "a": 2 }));
    assert_eq!(parse_tree("Query.x(a=2)"), selected_key_tree(&rebound).unwrap());
    assert_eq!(parse_tree("Query.x(a=1)"), selected_key_tree(&parameters).unwrap());
}

#[tokio::test]
async fn trees_leave_out_fields_with_invalid_arguments() {
    let parameters = parameters("type Query { x(a: Int!): Int }", "Query.x", "query ($a: Int! = 2) { x(a: $a) }").await;
    assert!(selected_key_tree(&with_variables(&parameters, json!({}))).unwrap().is_empty());
}

#[tokio::test]
async fn materialization_plans() {
    let sdl = "type Query { x(n: Int!): Int y(mode: Mode!): Int z: Int } enum Mode { A }";
    let query = "query ($n: Int! = 2, $mode: Mode! = A, $yes: Boolean! = true) {
        x(n: $n) y(mode: $mode) @include(if: $yes) z }";
    let mut parameters = parameters(sdl, "Query.z", query).await;
    // The resolvers already ran. Here they would give another value.
    let mut plan = QueryPlan::clone(&parameters.plan.query_plan);
    plan.variables_resolvers = vec![constant(map(json!({ "n": 1 })))];
    Arc::make_mut(&mut parameters.plan).query_plan = Arc::new(plan);
    for shape in ["Query.x(n=2)", "Query.y(mode=\"A\")", "Query.z"] {
        let plan = materialization_plan(&parameters, &parse_tree(shape)).unwrap();
        assert!(plan.variables_resolvers.is_empty() && plan.child_plan_ids.is_empty());
        assert_eq!(parse_tree(shape), key_tree(&plan, &parameters, &plan.selection_set, None).unwrap());
    }
    let error = failure::<IllegalStateException>(materialization_plan(&parameters, &parse_tree("Query.x(n=1)")));
    assert!((*error).to_string().starts_with("Materialization plan omitted requested selections"));
}

/// The syntax is what data fetchers see.
#[tokio::test]
async fn materialization_plans_have_matching_syntax() {
    let sdl = "type Query { foo: Foo } type Foo { x: Int y: Int }";
    let parameters = parameters(sdl, "Query.foo", "{ foo { x y } }").await;
    let plan = materialization_plan(&parameters, &parse_tree("Query.foo[Foo.x]")).unwrap();
    let [Selection::Field(foo)] = &plan.selection_set.selections[..] else { panic!("one field") };
    let text = foo.field.to_string();
    assert!(text.contains("x") && !text.contains("y"), "{text}");
}

#[tokio::test]
async fn fields_are_resolved_with_the_variables() {
    let query = "query ($n: Int! = 1) { alias: x(n: $n) }";
    let parameters = parameters("type Query { x(n: Int!): Int }", "Query.x", query).await;
    let context = PlanContext::new(&parameters);
    let (definition, key) = context.resolve(&name("Query"), parameters.field().unwrap()).unwrap().unwrap();
    assert_eq!("x", definition.name.as_str());
    assert_eq!(key_with("x", Some("alias"), json!({ "n": 1 })), key);
}

#[test]
fn output_filters() {
    let has_resolver = || -> HasResolver { Arc::new(|_, field| field == "resolved") };
    let (field, node) = (OutputFilter::for_field(has_resolver()), OutputFilter::for_node(has_resolver()));
    let unbounded = OutputFilter::unbounded();
    let filters: [&dyn KeyTreeFilter; 4] = [&field, &node, &node_initial_resolution_filter, &unbounded];
    for (field_name, top_level, kept) in [
        ("__typename", true, [false, false, false, false]),
        ("resolved", true, [false, false, true, true]),
        ("plain", true, [true, true, true, true]),
        ("id", true, [true, false, false, true]),
        ("id", false, [true, true, true, true]),
    ] {
        let results = filters.map(|filter| filter.apply(&name("Foo"), &key(field_name), top_level));
        let expected = kept.map(|kept| if kept { FilterResult::KeepAndRecurse } else { FilterResult::Drop });
        assert_eq!(expected, results, "{field_name}");
    }
}

#[test]
fn materialization_exceptions() {
    let exception = materialization_exception("missing value".into(), None, None);
    assert!(exception.is::<InternalEngineException>());
    assert_eq!("missing value", (*exception).to_string());
    assert_eq!(exception, materialization_exception("ignored".into(), None, Some(exception.clone())));
}

/// Readers see what the resolver failed with, unless the engine itself failed.
#[tokio::test]
async fn failed_results() {
    let parameters = parameters("type Query { x: Int }", "Query.x", "{ x }").await;
    let shape = parse_tree("Query.x");
    let result = |failure: &Throwable| {
        let result = failed_result("Foo", &shape, &parameters, failure.clone());
        assert_eq!(shape, result.coverage);
        result.source.err().unwrap()
    };
    let tenant: Throwable = TenantUsageException::new("not found", None).into();
    assert_eq!(tenant, result(&tenant));
    assert_eq!(tenant, result(&TenantResolverException::new(tenant.clone(), "Foo").into()));

    let broken: Throwable = IllegalStateException("broken".into()).into();
    let by_tenant: Throwable = TenantResolverException::new(broken.clone(), "Query.x").into();
    assert_eq!(by_tenant, result(&by_tenant));
    let by_field = FieldFetchingException::wrap(broken.clone(), parameters.path().clone(), None);
    assert_eq!(by_field, result(&by_field));
    assert!(result(&cancellation("stopped")).is::<InternalEngineException>());

    let internal = result(&broken);
    assert!(internal.is::<InternalEngineException>());
    assert_eq!(Some(&broken), internal.throwable_cause().unwrap().throwable_cause());
}
