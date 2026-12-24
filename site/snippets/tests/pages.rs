//! Sends the requests of the pages to the services of the pages, and compares the responses with the files that the
//! pages show. After a change, `UPDATE_RESPONSES=1 cargo test -p docs_snippets` writes the files again: read the diff.
use std::future::Future;
use std::path::Path;
use std::sync::Arc;

use cortenql::prelude::*;
use docs_snippets::*;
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
    service.execute(input, &SchemaId::Base).await.unwrap().to_specification().into()
}

/// For the pages with nothing but a service, a request and a response.
async fn page(name: &str, service: impl Future<Output = Result<CortenQL>>) {
    let service = service.await.unwrap_or_else(|error| panic!("{name}: {error}"));
    check(name, execute(&service, ExecutionInput::new(request(name))).await);
}

#[tokio::test]
async fn the_responses_are_those_of_the_pages() {
    page("schema", schema::service()).await;
    page("tenants", tenants::service()).await;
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
    check("errors-codes", execute(&with_codes, ExecutionInput::new(request("errors-non-null"))).await);
}

#[tokio::test]
async fn a_tenant_that_is_left_out_takes_its_fields_along() {
    let service = tenants::books_only().await.unwrap();
    let response = execute(&service, ExecutionInput::new("{ bookOfTheWeek }")).await;
    assert_eq!(json!({ "data": { "bookOfTheWeek": "Tides" } }), response);
    let response = execute(&service, ExecutionInput::new("{ nextReading }")).await;
    assert!(response["errors"][0]["message"].as_str().unwrap().contains("nextReading"), "{response}");
}

#[tokio::test]
async fn resolvers_share_a_fragment() {
    let service = fragments::service().await.unwrap();
    let response = execute(&service, ExecutionInput::new("{ bookOfTheWeek { label shelfMark } }")).await;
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
        let input = access::request(&request("access"), access::Caller { is_staff }).unwrap();
        check(name, execute(&service, input).await);
        let input = access::request("mutation { closeShop }", access::Caller { is_staff }).unwrap();
        assert_eq!(is_staff, execute(&service, input).await["data"]["closeShop"] == json!(true));
    }
}

#[tokio::test]
async fn each_client_sees_its_schema() {
    let service = scopes::service().await.unwrap();
    check("scopes-website", scopes::ask_website(&service, &request("scopes")).await.unwrap());
    let till = scopes::till().unwrap().schema_id();
    let response = service.execute(ExecutionInput::new(request("scopes")), &till).await.unwrap();
    check("scopes-till", response.to_specification().into());
}

#[tokio::test]
async fn deferred_fields_come_later() {
    let service = defer::service().await.unwrap();
    check("defer", defer::payloads(&service, &request("defer")).await.unwrap().into());

    let complete = json!({"data": {"bookOfTheWeek": {"title": "Tides", "recommendations": ["Salt", "Harbour"]}}});
    assert_eq!(complete, execute(&service, ExecutionInput::new(request("defer"))).await);
}

#[tokio::test]
async fn the_log_has_all_calls_and_failures() {
    let log = instrumentation::Log::default();
    let service = instrumentation::service(log.clone()).await.unwrap();
    execute(&service, ExecutionInput::new(request("instrumentation"))).await;
    let mut lines = log.lock().unwrap().clone();
    lines.sort();
    check("instrumentation-log", lines.into());
}
