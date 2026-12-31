//! Sends the requests of the pages to the services of the pages, and compares the responses with the files that the
//! pages show. After a change, `UPDATE_RESPONSES=1 cargo test -p docs_snippets` writes the files again: read the diff.
use std::future::Future;
use std::path::Path;
use std::sync::Arc;

use axum::extract::State;
use axum::http::header::{HeaderMap, HeaderValue, ACCEPT, CONTENT_TYPE};
use axum::Json;
use cortenql::prelude::*;
use docs_snippets::*;
use futures_util::StreamExt;
use serde_json::{json, Value};

/// The request with this name, as the page shows it.
fn request(name: &str) -> String {
    std::fs::read_to_string(Path::new("requests").join(format!("{name}.graphql"))).unwrap()
}

/// Compares the response with the file, or writes the file.
fn check(name: &str, response: Value) {
    let file = Path::new("requests").join(format!("{name}.json"));
    if std::env::var_os("UPDATE_RESPONSES").is_some() {
        std::fs::write(&file, serde_json::to_string_pretty(&response).unwrap() + "\n").unwrap();
    }
    let expected: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(expected, response, "{name}");
}

async fn execute(service: &CortenQL, input: ExecutionInput) -> Value {
    service.execute(input).await.unwrap().to_specification().into()
}

/// For the pages with nothing but a service, a request and a response.
async fn page(name: &str, service: impl Future<Output = Result<CortenQL>>) {
    let service = service.await.unwrap_or_else(|error| panic!("{name}: {error}"));
    check(name, execute(&service, ExecutionInput::new(request(name), SchemaId::Base)).await);
}

#[tokio::test]
async fn the_responses_are_those_of_the_pages() {
    page("schema", schema::service()).await;
    page("modules", modules::service()).await;
    page("fields", fields::service()).await;
    page("fields", provided::service()).await;
    page("requirements", requirements::service()).await;
    page("nodes", nodes::service()).await;
    page("nodes-by-id", nodes::service()).await;
    page("mutations", mutations::service()).await;
    page("connections", connections::service()).await;
    page("errors", errors::service()).await;
    page("errors-field", errors::service()).await;
    page("errors-non-null", errors::service()).await;
    let with_codes = errors::service_with_codes().await.unwrap();
    check("errors-codes", execute(&with_codes, ExecutionInput::new(request("errors-non-null"), SchemaId::Base)).await);
}

#[tokio::test]
async fn a_module_that_is_left_out_takes_its_fields_along() {
    let service = modules::books_only().await.unwrap();
    let response = execute(&service, ExecutionInput::new("{ bookOfTheWeek }", SchemaId::Base)).await;
    assert_eq!(json!({ "data": { "bookOfTheWeek": "Tides" } }), response);
    let response = execute(&service, ExecutionInput::new("{ nextReading }", SchemaId::Base)).await;
    assert!(response["errors"][0]["message"].as_str().unwrap().contains("nextReading"), "{response}");
}

#[tokio::test]
async fn resolvers_share_a_fragment() {
    let service = fragments::service().await.unwrap();
    let response =
        execute(&service, ExecutionInput::new("{ bookOfTheWeek { label shelfMark } }", SchemaId::Base)).await;
    let book = json!({ "label": "Tides by Mara Lind", "shelfMark": "Mar-T" });
    assert_eq!(json!({ "data": { "bookOfTheWeek": book } }), response);
}

#[tokio::test]
async fn a_batch_is_one_call() {
    let database = Arc::new(batching::Database::default());
    page("batching", batching::service(database.clone())).await;
    check("batching-calls", json!(*database.calls.lock().unwrap()));
}

#[tokio::test]
async fn access_depends_on_the_caller() {
    let service = access::service().await.unwrap();
    for (name, is_staff) in [("access", false), ("access-staff", true)] {
        let input = access::request(&request("access"), access::Caller { is_staff, customer: None }).unwrap();
        check(name, execute(&service, input).await);
        let input = access::request("mutation { closeShop }", access::Caller { is_staff, customer: None }).unwrap();
        assert_eq!(is_staff, execute(&service, input).await["data"]["closeShop"] == json!(true));
        for count in [100, 101] {
            let input = access::request(
                &format!("mutation {{ orderBooks(count: {count}) }}"),
                access::Caller { is_staff, customer: None },
            );
            let is_ordered = execute(&service, input.unwrap()).await["data"]["orderBooks"] == json!(true);
            assert_eq!(is_staff && count == 100, is_ordered);
        }
    }
}

#[tokio::test]
async fn a_receipt_is_for_its_customer() {
    let service = access::service().await.unwrap();
    for (customer, total) in [("Ana", json!({ "total": 640 })), ("Ben", json!(null))] {
        let caller = access::Caller { is_staff: false, customer: Some(customer.into()) };
        let input = access::request("{ receipt { total } }", caller).unwrap();
        assert_eq!(total, execute(&service, input).await["data"]["receipt"]);
    }
}

#[tokio::test]
async fn each_client_sees_its_schema() {
    let service = scopes::service().await.unwrap();
    check("scopes-website", scopes::ask_website(&service, &request("scopes")).await.unwrap());
    let till = scopes::till().unwrap().schema_id();
    let response = service.execute(ExecutionInput::new(request("scopes"), till.clone())).await.unwrap();
    check("scopes-till", response.to_specification().into());
}

#[tokio::test]
async fn deferred_fields_come_later() {
    let service = defer::service().await.unwrap();
    check("defer", defer::payloads(&service, &request("defer")).await.unwrap().into());

    let complete = json!({"data": {"bookOfTheWeek": {"title": "Tides", "recommendations": ["Salt", "Harbour"]}}});
    assert_eq!(complete, execute(&service, ExecutionInput::new(request("defer"), SchemaId::Base)).await);
}

#[tokio::test]
async fn a_server_sends_deferred_fields_in_a_part_of_their_own() {
    let service = Arc::new(defer::service().await.unwrap());
    let send = |accept: &'static str| {
        let request = defer_http::Request { query: request("defer"), operation_name: None, variables: None };
        let headers = HeaderMap::from_iter([(ACCEPT, HeaderValue::from_static(accept))]);
        let response = defer_http::graphql(State(service.clone()), headers, Ok(Json(request)));
        async {
            let response = response.await;
            let content_type = response.headers()[CONTENT_TYPE].to_str().unwrap().to_string();
            let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
            (content_type, String::from_utf8(body.to_vec()).unwrap())
        }
    };
    let (content_type, body) = send("multipart/mixed;incrementalSpec=v0.2, application/json").await;
    assert_eq!("multipart/mixed; boundary=\"-\"; incrementalSpec=v0.2", content_type);
    let expected: Value = serde_json::from_str(include_str!("../requests/defer.json")).unwrap();
    let [first, second] = [&expected[0], &expected[1]];
    let head = "Content-Type: application/json\r\n\r\n";
    assert_eq!(format!("---\r\n{head}{first}\r\n---\r\n{head}{second}\r\n-----\r\n"), body);

    for accept in ["application/json", "multipart/mixed;deferSpec=20220824, application/json"] {
        let (content_type, body) = send(accept).await;
        assert_eq!("application/json", content_type);
        assert!(body.contains("recommendations") && !body.contains("hasNext"), "{body}");
    }
}

#[tokio::test]
async fn each_sale_is_an_event() {
    let (service, stock) = docs_snippets_subscriptions::service().await.unwrap();
    let input = ExecutionInput::builder()
        .schema_id(SchemaId::Base)
        .operation_text(request("subscriptions"))
        .partial_response(true);
    let result = service.execute(input.build().unwrap()).await.unwrap();
    assert!(result.is_subscription());
    let mut results = result.into_payloads();
    let mut responses: Vec<Value> = vec![];
    // A book that does not exist must not break the stock for the others.
    stock.sell("999");
    // The ID is `Book:999`.
    let unknown = ExecutionInput::new(r#"{ node(id: "Qm9vazo5OTk=") { id } }"#, SchemaId::Base);
    let response = service.execute(unknown).await.unwrap().to_specification();
    assert!(response["errors"][0]["message"].as_str().unwrap().contains("There is no book 999"));
    for _ in 0..2 {
        stock.sell("111");
        stock.sell("222");
        responses.push(results.next().await.unwrap().unwrap().to_specification().into());
    }
    check("subscriptions", responses.into());
}

#[tokio::test]
async fn a_server_sends_events() {
    let (service, stock) = docs_snippets_subscriptions::service().await.unwrap();
    let service = Arc::new(service);
    let send = |query: String, accept: &'static str| {
        let request = defer_http::Request { query, operation_name: None, variables: None };
        let headers = HeaderMap::from_iter([(ACCEPT, HeaderValue::from_static(accept))]);
        subscriptions_http::graphql(State(service.clone()), headers, Ok(Json(request)))
    };
    let response = send(request("subscriptions"), "text/event-stream, application/json").await;
    assert_eq!("text/event-stream", response.headers()[CONTENT_TYPE]);
    let expected: Value = serde_json::from_str(include_str!("../requests/subscriptions.json")).unwrap();
    let mut body = response.into_body().into_data_stream();
    for event in expected.as_array().unwrap() {
        stock.sell("222");
        assert_eq!(format!("event: next\ndata: {event}\n\n"), body.next().await.unwrap().unwrap());
    }

    let (typename, data) = ("{ __typename }", r#"{"data":{"__typename":"Query"}}"#);
    let text = |response: axum::response::Response| async {
        String::from_utf8(axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap().to_vec()).unwrap()
    };
    let response = send(typename.into(), "text/event-stream").await;
    assert_eq!(format!("event: next\ndata: {data}\n\nevent: complete\n\n"), text(response).await);
    assert_eq!(data, text(send(typename.into(), "text/event-stream, application/json").await).await);
    let response = text(send(request("subscriptions"), "application/json").await).await;
    assert!(response.contains("This is a subscription"), "{response}");
}

#[tokio::test]
async fn the_log_has_all_calls_and_failures() {
    let log = instrumentation::Log::default();
    let service = instrumentation::service(log.clone()).await.unwrap();
    execute(&service, ExecutionInput::new(request("instrumentation"), SchemaId::Base)).await;
    let mut lines = log.lock().unwrap().clone();
    lines.sort();
    check("instrumentation-log", lines.into());
}
