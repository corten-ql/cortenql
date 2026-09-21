use std::sync::{Arc, Mutex};

use serde_json::{json, Value};
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::viaduct_resolver_instrumentation::{InstrumentationState, ViaductResolverInstrumentation};

use super::harness::*;

struct ExpectedState;
impl InstrumentationState for ExpectedState {}

#[derive(Default)]
struct Invocations(Mutex<Vec<(String, usize)>>);
impl ViaductResolverInstrumentation for Invocations {
    fn create_instrumentation_state(&self) -> Arc<dyn InstrumentationState> {
        Arc::new(ExpectedState)
    }
    fn on_batch_resolver_invocation(
        &self,
        metadata: &ResolverMetadata,
        batch_size: usize,
        state: Option<&Arc<dyn InstrumentationState>>,
    ) {
        let state: &dyn std::any::Any = &**state.unwrap();
        assert!(state.is::<ExpectedState>());
        self.0.lock().unwrap().push((metadata.name.clone(), batch_size));
    }
}

#[tokio::test]
async fn instrumentation_sees_batches_also_when_resolvers_fail() {
    let sdl = "extend type Query { value: String, user: User } type User implements Node { id: ID!, name: String }";
    for fails in [false, true] {
        let invocations = Arc::new(Invocations::default());
        let instrumentation = invocations.clone();
        let value = Resolver::batch(move |selectors, _| async move {
            if fails {
                return Err(failure("field failure"));
            }
            each(selectors, |_| Ok(json!("value").into()))
        });
        let user = NodeResolver::batch(move |selectors, context| async move {
            if fails {
                return Err(failure("node failure"));
            }
            each(selectors, |_| Ok(object(context.full_schema(), "User", json!({"name": "Ada"})) as _))
        });
        let runner = module(sdl)
            .config(|config| config.resolver_instrumentation = instrumentation)
            .field("Query.value", value.named("BatchField"))
            .field("Query.user", Resolver::new(|call| async move { Ok(call.node("User", "1")) }))
            .node("User", user)
            .engine();
        let result = runner.run("{ value user { name } }").await;
        if fails {
            assert_eq!((json!({"value": null, "user": null}), 2), (data(&result), result.errors.len()));
        } else {
            let expected = json!({"value": "value", "user": {"name": "Ada"}});
            assert_eq!((expected, Vec::new()), (data(&result), errors(&result)));
        }
        let mut batches = invocations.0.lock().unwrap().clone();
        batches.retain(|(name, _)| name != "mock-resolver-name");
        batches.sort();
        assert_eq!(vec![("BatchField".to_owned(), 1), ("Node:User".to_owned(), 1)], batches);
    }
}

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
