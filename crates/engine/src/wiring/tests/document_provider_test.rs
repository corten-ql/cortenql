//! Kotlin: `IntrospectionRestrictingPreparsedDocumentProviderTest`.
use apollo_compiler::ast::Document;
use serde_json::json;

use super::harness::*;
use crate::wiring::document_provider::check_introspections;

/// Whether the operation asks about the schema, and why it may not.
fn check(query: &str, operation_name: Option<&str>) -> (bool, Option<String>) {
    let document = Document::parse(query, "query.graphql").unwrap();
    let (is_introspection, error) = check_introspections(&document, operation_name);
    (is_introspection, error.map(|error| error.message))
}

#[test]
fn queries_can_only_ask_about_the_schema_or_for_data() {
    let mixed = "Introspective queries cannot select non-introspective fields.";
    for (query, expected) in [
        ("query Q { __schema { queryType { name } types { name kind } } }", (true, None)),
        (r#"query Q { __type(name: "User") { name fields { name } } }"#, (true, None)),
        ("query Q { helloWorld user { id name } }", (false, None)),
        ("query Q { helloWorld __typename }", (false, None)),
        ("query Q { helloWorld __schema { queryType { name } } }", (true, Some(mixed))),
        (r#"query Q { helloWorld __type(name: "User") { name } }"#, (true, Some(mixed))),
        (
            "query Q { helloWorld __schema { ...SchemaInfo } } fragment SchemaInfo on __Schema { queryType { name } }",
            (true, Some(mixed)),
        ),
        (
            "query Q { helloWorld ...Root } fragment Root on Query { __schema { queryType { name } } }",
            (true, Some(mixed)),
        ),
        ("query Q { ... { __schema { queryType { name } } } }", (true, None)),
    ] {
        assert_eq!((expected.0, expected.1.map(str::to_owned)), check(query, None), "{query}");
    }
}

#[test]
fn other_operations_cannot_ask_about_the_schema() {
    for (operation, name) in [("mutation", "MUTATION"), ("subscription", "SUBSCRIPTION")] {
        let (_, error) = check(&format!("{operation} Op {{ __schema {{ queryType {{ name }} }} }}"), None);
        assert_eq!(Some(format!("{name} operations cannot introspect the schema.")), error);
    }
}

#[test]
fn the_named_operation_is_checked() {
    let document = "query Introspection { __schema { queryType { name } } }
        query Data { helloWorld }
        query Mixed { helloWorld __schema { queryType { name } } }";
    assert_eq!((true, None), check(document, Some("Introspection")));
    assert_eq!((false, None), check(document, Some("Data")));
    assert!(check(document, Some("Mixed")).1.is_some());
    assert_eq!((true, None), check(document, None));
    assert_eq!((true, None), check(document, Some("")));
}

#[tokio::test]
async fn the_engine_refuses_mixed_queries_and_invalid_documents() {
    let runner = module("extend type Query { hello: String }").value("Query.hello", json!("world")).engine();
    for (query, message, classification) in [
        (
            "{ hello __schema { queryType { name } } }",
            "Introspective queries cannot select non-introspective fields.",
            "ValidationError",
        ),
        ("{ missing }", "Field 'missing' in type 'Query' is undefined", "ValidationError"),
        ("{ hello", "Invalid syntax", "InvalidSyntax"),
        ("", "Invalid syntax", "InvalidSyntax"),
    ] {
        let result = runner.run(query).await;
        assert!(result.data.is_none(), "{query}");
        assert_eq!(1, result.errors.len(), "{query}: {:?}", errors(&result));
        assert!(result.errors[0].message.contains(message), "{query}: {:?}", errors(&result));
        assert_eq!(classification, result.errors[0].error_type.as_str(), "{query}");
    }
}

#[tokio::test]
async fn errors_are_located_by_characters() {
    let runner =
        module("extend type Query { hello(to: String): String }").value("Query.hello", json!("world")).engine();
    for (query, column) in
        [("{ hello(to: \"ü😀\") { x } }", 3), ("{ a: hello(to: \"ü😀\") x }", 22), ("{ hello(to: \"ü😀\") ( }", 19)]
    {
        let result = runner.run(query).await;
        let location = &result.errors[0].locations.as_ref().unwrap()[0];
        assert_eq!((1, column), (location.line, location.column), "{query}: {:?}", errors(&result));
    }
}
