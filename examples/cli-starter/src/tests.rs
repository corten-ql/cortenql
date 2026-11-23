// Ported from ViaductApplicationTest.kt
use serde_json::json;

use super::*;

async fn assert_data(query: &str, expected: Value) {
    let result = run(query).await.unwrap();
    assert_eq!(json!({ "data": expected }), Value::Object(result), "{query}");
}

#[tokio::test]
async fn valid_operations() {
    assert_data("{ greeting }", json!({ "greeting": "Hello, World!" })).await;
    assert_data("query { greeting author }", json!({ "greeting": "Hello, World!", "author": "Brian Kernighan" })).await;
    assert_data("{ greet(name: \"Viaduct\") }", json!({ "greet": "Hello, Viaduct!" })).await;
    assert_data("mutation { echo(message: \"hello world\") }", json!({ "echo": "hello world" })).await;
}

#[tokio::test]
async fn invalid_operations() {
    for (query, classification) in
        [("{ invalidField }", "ValidationError"), ("invalid syntax", "InvalidSyntax"), ("{ greeting", "InvalidSyntax")]
    {
        let result = run(query).await.unwrap();
        assert!(result.get("data").is_none_or(Value::is_null));
        let errors = result["errors"].as_array().unwrap();
        assert_eq!(1, errors.len(), "{errors:?}");
        assert_eq!(classification, errors[0]["extensions"]["classification"], "{query}");
    }
}
