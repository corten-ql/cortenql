// Ported from StandardViaductTest.kt
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::Mutex;

use cortenql_engine::api::event_source::EventSource;
use cortenql_engine::api::execution_result::{
    CompletedEntry, IncrementalEntry, IncrementalExecutionResult, IncrementalUpdate, PendingEntry,
};
use cortenql_engine::api::graphql_error::GraphQLError;
use cortenql_engine::api::result_path::ResultPath;
use cortenql_errors::exceptions::InternalError;
use futures_util::stream::{self, StreamExt};
use tokio::sync::Semaphore;

use super::*;
use crate::api::execution_result::ExecutionResult;

/// All payloads of a request that accepts incremental results.
async fn stream(cortenql: &CortenQL, query: &str) -> Vec<Outcome<JsonValue>> {
    let results = cortenql.reactive_execute(ExecutionInput::new(query), &SchemaId::Base);
    results.map(|result| result.map(|result| result.to_specification().into())).collect().await
}
fn update(has_next: bool, field: &str, value: JsonValue) -> IncrementalUpdate {
    let data = JsonMap::from_iter([(field.to_owned(), value)]);
    IncrementalUpdate {
        has_next,
        incremental: vec![IncrementalEntry::Object { id: "0".into(), data, errors: vec![], sub_path: None }],
        completed: if has_next { vec![] } else { vec![CompletedEntry { id: "0".into(), errors: vec![] }] },
        pending: vec![],
    }
}

#[tokio::test]
async fn the_engine_gets_the_input_as_it_is() {
    let inputs = Arc::new(Mutex::new(vec![]));
    let add = inputs.clone();
    let cortenql = cortenql_over(move |input, is_incremental| {
        add.lock().unwrap().push((input, is_incremental));
        async { Ok(complete(json!({"test": "value"}))) }
    });
    let context: Arc<dyn std::any::Any + Send + Sync> = Arc::new("context");
    let input = ExecutionInput::builder()
        .operation_text("query Selected { test }")
        .operation_name("Selected")
        .operation_id("operation-id")
        .variables(map(json!({"value": "value"})))
        .execution_id("execution-id")
        .request_context(context.clone());
    let input = input.build().unwrap();
    let expected = data(json!({"test": "value"}));
    let result = cortenql.execute(input.clone(), &SchemaId::Base).await.unwrap();
    assert_eq!(expected, JsonValue::from(result.to_specification()));
    let results: Vec<_> = cortenql.reactive_execute(input, &SchemaId::Base).collect().await;
    let [Ok(result @ ExecutionResult::Standard(_))] = &results[..] else { panic!("expected a complete result") };
    assert_eq!(expected, JsonValue::from(result.to_specification()));

    let inputs = inputs.lock().unwrap();
    assert_eq!([false, true], [inputs[0].1, inputs[1].1]);
    for (input, _) in &*inputs {
        assert_eq!("query Selected { test }", input.operation_text());
        assert_eq!((Some("Selected"), "operation-id"), (input.operation_name(), input.operation_id()));
        assert_eq!((&map(json!({"value": "value"})), "execution-id"), (input.variables(), input.execution_id()));
        assert!(Arc::ptr_eq(&context, input.request_context().unwrap()));
    }
}

#[tokio::test]
async fn a_refused_request_has_no_data() {
    let cortenql = cortenql_over(|_, _| async {
        let errors = ["b", "a"].map(GraphQLError::new).into();
        Ok(EngineExecutionResult::Complete(EngineResult::from_errors(errors)))
    });
    let result = run(&cortenql, "{ test }").await;
    assert_eq!((None, "a"), (result.get("data"), result["errors"][0]["message"].as_str().unwrap()));
    let results = stream(&cortenql, "{ test }").await;
    let result = results[0].as_ref().unwrap();
    assert_eq!((None, "a"), (result.get("data"), result["errors"][0]["message"].as_str().unwrap()));
}

#[tokio::test]
async fn failures_of_the_engine_are_passed_on() {
    let cortenql = cortenql_over(|_, _| async { Err(failure("broken")) });
    let error = cortenql.execute(ExecutionInput::new("{ test }"), &SchemaId::Base).await.err().unwrap();
    assert_eq!("broken", (*error).to_string());
    let results = stream(&cortenql, "{ test }").await;
    assert_eq!(1, results.len());
    assert_eq!("broken", (**results[0].as_ref().unwrap_err()).to_string());

    let cortenql = cortenql_over(|_, _| async {
        let updates = stream::iter([Ok(update(true, "first", json!(1))), Err(failure("deferred"))]);
        let initial = EngineResult::new(Some(JsonMap::new()), vec![]);
        let result = IncrementalExecutionResult::new(initial, vec![], true, updates.boxed());
        Ok(EngineExecutionResult::Incremental(result))
    });
    let results = stream(&cortenql, "{ test }").await;
    assert_eq!([true, true, false], [results[0].is_ok(), results[1].is_ok(), results[2].is_ok()]);
    assert_eq!("deferred", (**results[2].as_ref().unwrap_err()).to_string());
    // The engine must not do this if the client cannot take it.
    let error = cortenql.execute(ExecutionInput::new("{ test }"), &SchemaId::Base).await.err().unwrap();
    assert_eq!("Expected a standard execution result", error.downcast_ref::<InternalError>().unwrap().detail());
}

#[tokio::test]
async fn nothing_runs_before_the_stream_is_read() {
    let calls = Arc::new(AtomicUsize::new(0));
    let add = calls.clone();
    let cortenql = cortenql_over(move |_, _| {
        let value = add.fetch_add(1, SeqCst);
        let initial = EngineResult::new(Some(map(json!({ "value": value }))), vec![]);
        let updates = stream::iter([Ok(update(false, "later", json!(value)))]).boxed();
        let entry = PendingEntry { id: "0".into(), path: ResultPath::root(), label: Some("details".into()) };
        let result = IncrementalExecutionResult::new(initial, vec![entry], true, updates);
        async { Ok(EngineExecutionResult::Incremental(result)) }
    });
    let streams = [0, 1].map(|_| cortenql.reactive_execute(ExecutionInput::new("{ test }"), &SchemaId::Base));
    assert_eq!(0, calls.load(SeqCst));
    for (value, results) in streams.into_iter().enumerate() {
        let results: Vec<_> = results.map(|result| JsonValue::from(result.unwrap().to_specification())).collect().await;
        let initial = json!({
            "data": {"value": value}, "pending": [{"id": "0", "path": [], "label": "details"}], "hasNext": true,
        });
        let update = json!({
            "hasNext": false, "incremental": [{"id": "0", "data": {"later": value}}], "completed": [{"id": "0"}],
        });
        assert_eq!([initial, update], results[..]);
    }
}

const DEFERRING: &str = r#"{ initial ... @defer(label: "first") { first } ... @defer(label: "second") { second } }"#;

/// A service where `first` and `second` wait until they are released.
async fn deferring() -> (CortenQL, [Arc<Semaphore>; 2]) {
    let releases = [(); 2].map(|_| Arc::new(Semaphore::new(0)));
    let mut module = Module::new("test").value("Query.initial", json!("initial"));
    for (name, release) in ["first", "second"].into_iter().zip(&releases) {
        let release = release.clone();
        module = module.field(&format!("Query.{name}"), move |_, _| {
            let release = release.clone();
            async move {
                release.acquire().await.unwrap().forget();
                Ok(json!(name).into())
            }
        });
    }
    let sdl = "extend type Query { initial: String @resolver  first: String @resolver  second: String @resolver }";
    (module.builder(sdl).build().await.unwrap(), releases)
}

#[tokio::test]
async fn deferred_fields_arrive_when_they_are_ready() {
    let (cortenql, [first, second]) = deferring().await;
    let mut results = cortenql.reactive_execute(ExecutionInput::new(DEFERRING), &SchemaId::Base);
    let mut next = async || JsonValue::from(results.next().await.unwrap().unwrap().to_specification());
    let initial = next().await;
    assert_eq!((json!({"initial": "initial"}), json!(true)), (initial["data"].clone(), initial["hasNext"].clone()));
    first.add_permits(1);
    let update = next().await;
    assert_eq!(json!({"first": "first"}), update["incremental"][0]["data"]);
    assert_eq!(json!(true), update["hasNext"]);
    second.add_permits(1);
    let update = next().await;
    assert_eq!(json!({"second": "second"}), update["incremental"][0]["data"]);
    assert_eq!(json!(false), update["hasNext"]);
    assert!(results.next().await.is_none());
}

#[tokio::test]
async fn a_client_that_wants_one_result_waits_for_deferred_fields() {
    let (cortenql, [first, second]) = deferring().await;
    let mut request = Box::pin(run(&cortenql, DEFERRING));
    first.add_permits(1);
    assert!(tokio::time::timeout(std::time::Duration::from_millis(20), &mut request).await.is_err());
    second.add_permits(1);
    assert_eq!(data(json!({"initial": "initial", "first": "first", "second": "second"})), request.await);
}

#[tokio::test]
async fn variables_and_failures_of_resolvers() {
    let module = Module::new("test")
        .field("Query.greet", |arguments, _| async move {
            Ok(json!(format!("Hello, {}!", arguments["name"].as_str().unwrap())).into())
        })
        .field("Query.broken", |_, _| async { Err(failure("resolver error")) });
    let sdl = "extend type Query { greet(name: String!): String @resolver  broken: Int @resolver }";
    let cortenql = module.builder(sdl).build().await.unwrap();
    let input = ExecutionInput::builder()
        .operation_text("query Other { broken } query Test($name: String!) { greet(name: $name) }")
        .operation_name("Test")
        .variables(map(json!({"name": "World"})));
    let result = cortenql.execute(input.build().unwrap(), &SchemaId::Base).await.unwrap();
    assert_eq!(data(json!({"greet": "Hello, World!"})), JsonValue::from(result.to_specification()));

    let result = cortenql.execute(ExecutionInput::new("{ broken }"), &SchemaId::Base).await.unwrap();
    assert_eq!(Some(&map(json!({"broken": null}))), result.data());
    let [error] = result.errors() else { panic!("{:?}", result.errors()) };
    assert!(error.message.ends_with("resolver error"), "{}", error.message);
}

#[tokio::test]
async fn a_subscription_gives_a_result_for_each_event() {
    let sdl = "extend type Subscription { count: Int! @resolver }";
    let module = Module::new("test/counts").field("Subscription.count", |_, _| async {
        let events = [json!(1), json!(null), json!(2)].map(|event| Ok(event.into()));
        Ok(EventSource::value(stream::iter(events).boxed()))
    });
    let cortenql = module.builder(sdl).build().await.unwrap();
    let results = stream(&cortenql, "subscription { count }").await;
    let [Ok(first), Ok(second), Ok(third)] = &results[..] else { panic!("{results:?}") };
    assert_eq!([&data(json!({"count": 1})), &data(json!({"count": 2}))], [first, third]);
    assert_eq!((&json!(null), &json!(["count"])), (&second["data"], &second["errors"][0]["path"]));

    let errors = messages(&cortenql, &SchemaId::Base, "subscription { count }").await;
    assert_eq!(["This is a subscription, and only one result can be returned here"], errors[..]);
}
