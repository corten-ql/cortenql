// The first two tests are ported from ViaductApplicationTest.kt
use serde_json::json;

use super::*;

async fn data(cortenql: &Cortenql, query: &str) -> Value {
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
        ("{ greet(name: \"Cortenql\") }", json!({ "greet": "Hello, Cortenql!" })),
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
