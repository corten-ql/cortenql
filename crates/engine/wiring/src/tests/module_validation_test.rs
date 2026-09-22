// Ported from the cases about invalid modules in RequiredSelectionsContract.kt, FromFieldVariablesContract.kt,
// BasicFeatureExecutionContract.kt, VariablesResolverContract.kt, ResolverValidationContract.kt and
// CycleDetectorFeatureTest.kt. Invalid syntax is tested with `parse_selections`.
use serde_json::{json, Value};
use vd_engine_api::selection_set_variable::SelectionSetVariable;
use vd_engine_runtime::tenant_loading::checker_validators::ParentFieldInCheckerSelectionSetException;
use vd_engine_runtime::tenant_loading::required_selection_set_graph::RequiredSelectionsCycleException;
use vd_engine_runtime::tenant_loading::required_selections_validators::RequiredSelectionsAreInvalid;
use vd_engine_runtime::tenant_loading::resolver_validators::BadResolverSelectionSetTypeException;
use vd_engine_runtime::tenant_loading::variable_validators::InvalidVariableException;
use vd_shared_errors::throwable::{Throwable, ViaductException};

use super::harness::*;

/// The error of a module where `coordinate` has these selections.
#[track_caller]
fn invalid<E: ViaductException>(
    sdl: &str,
    coordinate: &str,
    object: &str,
    query: &str,
    variables: &[SelectionSetVariable],
) -> Throwable {
    let type_name = coordinate.split('.').next().unwrap();
    let resolver = Resolver::value(json!(0)).selecting(type_name, object, query, variables).unwrap();
    let error = module(sdl).field(coordinate, resolver).invalid();
    assert!(error.is::<E>(), "{error}");
    error
}

#[test]
fn selections_that_the_schema_does_not_have() {
    let sdl = "extend type Query { field: String result: String } type Other { field: String }";
    for (object, query, message) in [
        ("missing", "", "Field 'missing' in type 'Query' is undefined"),
        ("", "missing", "Field 'missing' in type 'Query' is undefined"),
        ("", "... on Other { field }", "Other"),
    ] {
        let error = invalid::<RequiredSelectionsAreInvalid>(sdl, "Query.result", object, query, &[]);
        assert!(error.to_string().contains(message), "{error}");
    }
}

#[test]
fn mutations_can_not_require_selections() {
    let sdl = "extend type Mutation { x: Int y(b: Int): Int z: Int } extend type Query { z: Int }";
    let object = [SelectionSetVariable::from_object_field("b", "z")];
    let query = [SelectionSetVariable::from_query_field("b", "z")];
    for (object, query, variables) in
        [("y(b: $b) z", "", &object[..]), ("y(b: $b)", "z", &query[..]), ("", "z", &[])]
    {
        let error = invalid::<BadResolverSelectionSetTypeException>(sdl, "Mutation.x", object, query, variables);
        assert!(error.to_string().contains("Mutation.x"), "{error}");
    }
}

#[test]
fn checkers_can_not_select_parent_fields() {
    let sdl = "extend type Query { company: Company }
        type Company { companyName: String user: User }
        type User { parent: Company @parent profile: String }";
    let checker = Checker::allowing().requiring("company", required("User", "parent { companyName }"));
    let error = module(sdl).value("User.profile", json!("allowed")).checker("User.profile", checker).invalid();
    assert!(error.is::<ParentFieldInCheckerSelectionSetException>(), "{error}");
    let message = "Field checker for User.profile selects @parent fields (company: [User.parent])";
    assert!(error.to_string().contains(message), "{error}");
}

#[test]
fn variables_that_do_not_fit() {
    let from_field = |name: &str, path: &str| [SelectionSetVariable::from_object_field(name, path)];
    let nullable = "extend type Query { x: Int y(b: Int!): Int! z: Int }";
    let other_type = "extend type Query { x: Int y(b: Int!): Int! z: String! }";
    let condition = "extend type Query { x: String y: Boolean z: Boolean! }";
    let union = "type Foo { value: String } union Union = Foo
        extend type Query { x: String y(b: String): String z: Union }";
    let object = "extend type Query { x: Int y(b: Int): Int z: Query w: Int }";
    let list = "extend type Query { y(b: [Boolean!]!): [Boolean!] x(flags: [Boolean!]): [Boolean!] }";
    for (sdl, selections, variables) in [
        (nullable, "y(b: $b) z", from_field("b", "z")),
        (other_type, "y(b: $b) z", from_field("b", "z")),
        (condition, "y @skip(if: $b) z", from_field("b", "z")),
        (union, "y(b: $b) z { ... on Foo { value } }", from_field("b", "z.value")),
        (object, "y(b: $b) z { w }", from_field("b", "z")),
        (list, "y(b: $b)", [SelectionSetVariable::from_argument("b", "flags")]),
    ] {
        let error = invalid::<InvalidVariableException>(sdl, "Query.x", selections, "", &variables);
        assert_eq!("b", error.downcast_ref::<InvalidVariableException>().unwrap().variable_name);
    }
}

#[test]
fn resolvers_can_not_require_each_other() {
    let sdl = "extend type Query { x(a: Int): Int y(b: Int): Int z: Int }";
    let resolver = |selections: &str, variables: &[SelectionSetVariable]| {
        Resolver::value(json!(0)).selecting("Query", selections, "", variables).unwrap()
    };
    let variable = |name: &str| [SelectionSetVariable::from_object_field(name, "z")];
    for (x, y) in [
        (resolver("y", &[]), resolver("x", &[])),
        (resolver("y(b: $b) z", &variable("b")), resolver("x(a: $a) z", &variable("a"))),
    ] {
        let error = module(sdl).field("Query.x", x).field("Query.y", y).invalid();
        assert!(error.is::<RequiredSelectionsCycleException>(), "{error}");
    }
}

#[tokio::test]
async fn data_can_stand_in_for_a_missing_resolver() {
    let sdl = "extend type Query { item: Item @resolver } type Item { value: String @resolver }";
    let run = |item: Value| async move {
        module(sdl).object("Query.item", item).engine().run("{ item { alias: value } }").await
    };
    for value in [json!("data"), Value::Null] {
        let result = run(json!({"value": value})).await;
        assert_eq!(json!({"item": {"alias": value}}), data(&result));
        assert_eq!(0, errors(&result).len());
    }
    let result = run(json!({})).await;
    assert_eq!(json!({"item": {"alias": null}}), data(&result));
    assert_eq!(vec!["/item/alias"], error_paths(&result));
}
