use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

use cortenql_engine::api::execution_result::{IncrementalExecutionResult, PendingEntry};
use cortenql_engine::api::result_path::ResultPath;
use futures_util::stream::{self, StreamExt};
use tokio::sync::Semaphore;

use super::*;
use crate::api::execution_result::OperationResult;

const DEFERRING: &str = "{ fast ... @defer(label: \"later\") { slow } }";

/// A service whose field `slow` waits for the semaphore, and counts how often it began and ended.
async fn service() -> (CortenQL, Arc<Semaphore>, [Arc<AtomicUsize>; 2]) {
    let (release, calls) = (Arc::new(Semaphore::new(0)), [(); 2].map(|_| Arc::new(AtomicUsize::new(0))));
    let (wait, [begun, ended]) = (release.clone(), calls.clone());
    struct Ends(Arc<AtomicUsize>);
    impl Drop for Ends {
        fn drop(&mut self) {
            self.0.fetch_add(1, SeqCst);
        }
    }
    let module = Module::new("test").value("Query.fast", json!("fast")).field("Query.slow", move |_, _| {
        begun.fetch_add(1, SeqCst);
        let (wait, ends) = (wait.clone(), Ends(ended.clone()));
        async move {
            let _ends = ends;
            wait.acquire().await.unwrap().forget();
            Ok(json!("slow").into())
        }
    });
    let sdl = "extend type Query { fast: String @resolver  slow: String @resolver }";
    (module.builder(sdl).build().await.unwrap(), release, calls)
}
async fn execute(cortenql: &CortenQL, query: &str, partial_response: bool) -> OperationResult {
    let input = ExecutionInput::builder().operation_text(query).partial_response(partial_response);
    cortenql.execute(input.build().unwrap(), &SchemaId::Base).await.unwrap()
}

#[tokio::test]
async fn deferred_fields_come_after_a_partial_result() {
    let (cortenql, release, _) = service().await;
    let result = execute(&cortenql, DEFERRING, true).await;
    let first = json!({
        "data": {"fast": "fast"}, "pending": [{"id": "0", "path": [], "label": "later"}], "hasNext": true,
    });
    assert!(result.is_partial() && result.is_data_present() && result.errors().is_empty());
    assert_eq!(Some(&map(json!({"fast": "fast"}))), result.data());
    assert_eq!(first, JsonValue::from(result.to_specification()));

    let mut payloads = result.into_payloads();
    let payload = payloads.next().await.unwrap().unwrap();
    assert_eq!((first, true), (payload.to_specification().into(), payload.has_next()));
    release.add_permits(1);
    let payload = payloads.next().await.unwrap().unwrap();
    let last = json!({
        "hasNext": false, "incremental": [{"id": "0", "data": {"slow": "slow"}}], "completed": [{"id": "0"}],
    });
    assert_eq!((last, false), (payload.to_specification().into(), payload.has_next()));
    assert!(payloads.next().await.is_none());
}

#[tokio::test]
async fn a_result_is_complete_if_nothing_is_deferred_or_the_input_does_not_allow_parts() {
    let (cortenql, release, _) = service().await;
    release.add_permits(1);
    let invalid = "{ missing ... @defer { slow } }";
    let error = execute(&cortenql, invalid, false).await.to_specification();
    for (query, partial_response, expected) in [
        (DEFERRING, false, data(json!({"fast": "fast", "slow": "slow"}))),
        ("{ fast }", true, data(json!({"fast": "fast"}))),
        ("{ fast ... @defer(if: false) { fast } }", true, data(json!({"fast": "fast"}))),
        (invalid, true, error.into()),
    ] {
        let result = execute(&cortenql, query, partial_response).await;
        assert!(!result.is_partial(), "{query}");
        assert_eq!(expected, JsonValue::from(result.to_specification()), "{query}");
        let payloads: Vec<_> = result.into_payloads().map(Result::unwrap).collect().await;
        assert_eq!((1, false), (payloads.len(), payloads[0].has_next()));
        assert_eq!(expected, JsonValue::from(payloads[0].to_specification()), "{query}");
    }
}

#[tokio::test]
async fn dropping_a_partial_result_stops_the_resolver() {
    let (cortenql, _release, [begun, ended]) = service().await;
    let mut payloads = execute(&cortenql, DEFERRING, true).await.into_payloads();
    payloads.next().await.unwrap().unwrap();
    let is_pending = tokio::time::timeout(std::time::Duration::from_millis(20), payloads.next()).await.is_err();
    assert_eq!((true, 1, 0), (is_pending, begun.load(SeqCst), ended.load(SeqCst)));
    drop(payloads);
    // The task of the request stops the next time that the runtime gets to it.
    tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    assert_eq!(1, ended.load(SeqCst));
}

#[tokio::test]
async fn a_failure_of_the_engine_comes_after_the_first_part() {
    let cortenql = cortenql_over(|_, _| async {
        let entries = vec![PendingEntry { id: "0".into(), path: ResultPath::root(), label: None }];
        let updates = stream::once(async { Err(failure("the engine is broken")) }).boxed();
        let initial = EngineResult::new(Some(JsonMap::new()), vec![]);
        Ok(EngineExecutionResult::Incremental(IncrementalExecutionResult::new(initial, entries, true, updates)))
    });
    let mut payloads = execute(&cortenql, "{ test }", true).await.into_payloads();
    assert!(payloads.next().await.unwrap().is_ok());
    assert_eq!("the engine is broken", (*payloads.next().await.unwrap().unwrap_err()).to_string());
    assert!(payloads.next().await.is_none());
}
