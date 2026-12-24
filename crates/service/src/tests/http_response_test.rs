use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

use cortenql_engine::api::execution_result::{IncrementalExecutionResult, PendingEntry};
use cortenql_engine::api::result_path::ResultPath;
use futures_util::stream::{self, StreamExt};
use tokio::sync::Semaphore;

use super::*;
use crate::http_response::{accepts_parts, HttpResponse};

const DEFERRING: &str = "{ fast ... @defer(label: \"later\") { slow } }";
const PARTS: &str = "multipart/mixed;incrementalSpec=v0.2, application/json;q=0.9";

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
async fn respond(cortenql: &CortenQL, query: &str, accept: Option<&str>) -> HttpResponse {
    cortenql.respond(ExecutionInput::new(query), &SchemaId::Base, accept).await.unwrap()
}
async fn body(response: HttpResponse) -> String {
    response.map(Result::unwrap).collect().await
}

#[tokio::test]
async fn deferred_fields_are_a_part_of_their_own() {
    let (cortenql, release, _) = service().await;
    let mut response = respond(&cortenql, DEFERRING, Some(PARTS)).await;
    assert_eq!("multipart/mixed; boundary=\"-\"; incrementalSpec=v0.2", response.content_type());
    // The line after a part comes with the part, although `slow` is not there yet.
    let first = "---\r\nContent-Type: application/json; charset=utf-8\r\n\r\n\
        {\"data\":{\"fast\":\"fast\"},\"pending\":[{\"id\":\"0\",\"path\":[],\"label\":\"later\"}],\"hasNext\":true}\r\n---";
    assert_eq!(first, response.next().await.unwrap().unwrap());
    release.add_permits(1);
    let second = "\r\nContent-Type: application/json; charset=utf-8\r\n\r\n\
        {\"hasNext\":false,\"incremental\":[{\"id\":\"0\",\"data\":{\"slow\":\"slow\"}}],\"completed\":[{\"id\":\"0\"}]}\r\n-----\r\n";
    assert_eq!(second, response.next().await.unwrap().unwrap());
    assert!(response.next().await.is_none());
}

#[tokio::test]
async fn everything_else_is_one_json_object() {
    let (cortenql, release, _) = service().await;
    release.add_permits(2);
    let complete = r#"{"data":{"fast":"fast","slow":"slow"}}"#;
    for (query, accept, expected) in [
        (DEFERRING, None, complete),
        (DEFERRING, Some("multipart/mixed;deferSpec=20220824, application/json"), complete),
        ("{ fast }", Some(PARTS), r#"{"data":{"fast":"fast"}}"#),
        ("{ fast ... @defer(if: false) { fast } }", Some(PARTS), r#"{"data":{"fast":"fast"}}"#),
    ] {
        let response = respond(&cortenql, query, accept).await;
        assert_eq!("application/json", response.content_type(), "{query} {accept:?}");
        assert_eq!(expected, body(response).await, "{query} {accept:?}");
    }
    // Neither has data: an operation that is not valid, and a schema that does not exist.
    for (query, id) in [("{ missing ... @defer { slow } }", SchemaId::Base), (DEFERRING, SchemaId::None)] {
        let result = cortenql.execute(ExecutionInput::new(query), &id).await.unwrap();
        assert_eq!(1, result.errors().len());
        let expected = JsonValue::from(result.to_specification()).to_string();
        for accept in [None, Some(PARTS)] {
            let response = cortenql.respond(ExecutionInput::new(query), &id, accept).await.unwrap();
            assert_eq!("application/json", response.content_type());
            assert_eq!(expected, body(response).await);
        }
    }
}

#[tokio::test]
async fn dropping_the_response_stops_the_resolver() {
    let (cortenql, _release, [begun, ended]) = service().await;
    let mut response = respond(&cortenql, DEFERRING, Some(PARTS)).await;
    response.next().await.unwrap().unwrap();
    let is_pending = tokio::time::timeout(std::time::Duration::from_millis(20), response.next()).await.is_err();
    assert_eq!((true, 1, 0), (is_pending, begun.load(SeqCst), ended.load(SeqCst)));
    drop(response);
    // The task of the request stops the next time that the runtime gets to it.
    tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    assert_eq!(1, ended.load(SeqCst));
}

#[tokio::test]
async fn a_failure_after_the_first_part_breaks_off_the_body() {
    let cortenql = cortenql_over(|_, _| async {
        let entries = vec![PendingEntry { id: "0".into(), path: ResultPath::root(), label: None }];
        let updates = stream::once(async { Err(failure("the engine is broken")) }).boxed();
        let initial = EngineResult::new(Some(JsonMap::new()), vec![]);
        Ok(EngineExecutionResult::Incremental(IncrementalExecutionResult::new(initial, entries, true, updates)))
    });
    let mut response = respond(&cortenql, "{ test }", Some(PARTS)).await;
    assert!(response.next().await.unwrap().unwrap().ends_with("\r\n---"));
    let error = response.next().await.unwrap().unwrap_err();
    assert!(error.to_string().contains("the engine is broken"), "{error}");
    assert!(response.next().await.is_none());
}

#[test]
fn only_a_client_that_can_read_the_parts_gets_them() {
    for (accept, expected) in [
        // Apollo Client, GraphiQL and urql.
        ("multipart/mixed;incrementalSpec=v0.2,application/graphql-response+json,application/json;q=0.9", true),
        ("application/json, multipart/mixed", true),
        ("application/graphql-response+json, application/json, text/event-stream, multipart/mixed", true),
        ("Multipart/Mixed; incrementalSpec=\"v0.2\"; q=0.5", true),
        // Older formats, a subscription, and clients that do not ask for parts.
        ("multipart/mixed;deferSpec=20220824,application/json", false),
        ("multipart/mixed;incrementalSpec=v0.1", false),
        ("multipart/mixed;boundary=graphql;subscriptionSpec=1.0,application/json", false),
        ("multipart/mixed;q=0, application/json", false),
        ("application/json", false),
        ("*/*", false),
        ("", false),
    ] {
        assert_eq!(expected, accepts_parts(accept), "{accept}");
    }
}
