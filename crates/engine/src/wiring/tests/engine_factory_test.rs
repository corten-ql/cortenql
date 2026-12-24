use serde_json::{json, Value};

use super::harness::*;

#[tokio::test]
async fn resolvers_get_the_request_context() {
    let resolver = Resolver::new(|call| async move {
        let context = call.context.request_context().map(|context| *context.downcast_ref::<&'static str>().unwrap());
        Ok(context.map_or(Value::Null, Value::from))
    });
    let runner = module("extend type Query { value: String }").field("Query.value", resolver).engine();
    assert_eq!(json!({"aliased": "me"}), data(&runner.run_for("{ aliased: value }", "me").await));
    runner.assert_data("{ aliased: value }", json!({"aliased": null})).await;
}

#[tokio::test]
async fn deferred_fields_are_part_of_a_complete_result() {
    let runner = module("extend type Query { value: Int }").value("Query.value", json!(42)).engine();
    for query in ["{ value }", "{ ... @defer(if: false) { value } }", "{ ... @defer { value } }"] {
        runner.assert_data(query, json!({"value": 42})).await;
    }
}
