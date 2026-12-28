// The first two tests are ported from ViaductApplicationTest.kt
use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::json;
use tower::ServiceExt;

use super::*;

async fn data(cortenql: &CortenQL, query: &str) -> Value {
    let mut result = run(cortenql, query).await.unwrap();
    assert!(!result.contains_key("errors"), "{query}: {result:?}");
    result.remove("data").unwrap()
}

#[tokio::test]
async fn valid_operations() {
    let cortenql = create_cortenql().await.unwrap();
    for (query, expected) in [
        ("{ greeting }", json!({ "greeting": "Hello, World!" })),
        ("query { greeting author }", json!({ "greeting": "Hello, World!", "author": "Brian Kernighan" })),
        ("{ greet(name: \"CortenQL\") }", json!({ "greet": "Hello, CortenQL!" })),
        ("mutation { echo(message: \"hello world\") }", json!({ "echo": "hello world" })),
    ] {
        assert_eq!(expected, data(&cortenql, query).await, "{query}");
    }
}

#[tokio::test]
async fn invalid_operations() {
    let cortenql = create_cortenql().await.unwrap();
    for (query, classification) in
        [("{ invalidField }", "ValidationError"), ("invalid syntax", "InvalidSyntax"), ("{ greeting", "InvalidSyntax")]
    {
        let result = run(&cortenql, query).await.unwrap();
        assert!(result.get("data").is_none_or(Value::is_null));
        let errors = result["errors"].as_array().unwrap();
        assert_eq!(1, errors.len(), "{errors:?}");
        assert_eq!(classification, errors[0]["extensions"]["classification"], "{query}");
    }
}

#[tokio::test]
async fn ten_fields_say_hello() {
    let cortenql = create_cortenql().await.unwrap();
    for number in 1..=10 {
        let field = format!("hello{number}");
        assert_eq!("Hello!", data(&cortenql, &format!("{{ {field} }}")).await[&field]);
    }
}

/// The browser of somebody who visits a website sends its requests with the name of the website.
#[tokio::test]
async fn other_hosts_are_refused() {
    let router = server::router(create_cortenql().await.unwrap());
    for (host, status) in [("127.0.0.1:8080", StatusCode::OK), ("evil.example:8080", StatusCode::FORBIDDEN)] {
        let request = Request::get("/graphiql").header("host", host).body(Body::empty()).unwrap();
        assert_eq!(status, router.clone().oneshot(request).await.unwrap().status(), "{host}");
    }
}
