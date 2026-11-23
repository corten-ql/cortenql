// The first two tests are ported from ViaductApplicationTest.kt
use serde_json::json;

use super::*;

async fn data(viaduct: &StandardViaduct, query: &str) -> Value {
    let mut result = run(viaduct, query).await.unwrap();
    assert!(!result.contains_key("errors"), "{query}: {result:?}");
    result.remove("data").unwrap()
}

#[tokio::test]
async fn valid_operations() {
    let viaduct = create_viaduct().await.unwrap();
    for (query, expected) in [
        ("{ greeting }", json!({ "greeting": "Hello, World!" })),
        ("query { greeting author }", json!({ "greeting": "Hello, World!", "author": "Brian Kernighan" })),
        ("{ greet(name: \"Viaduct\") }", json!({ "greet": "Hello, Viaduct!" })),
        ("mutation { echo(message: \"hello world\") }", json!({ "echo": "hello world" })),
    ] {
        assert_eq!(expected, data(&viaduct, query).await, "{query}");
    }
}

#[tokio::test]
async fn invalid_operations() {
    let viaduct = create_viaduct().await.unwrap();
    for (query, classification) in
        [("{ invalidField }", "ValidationError"), ("invalid syntax", "InvalidSyntax"), ("{ greeting", "InvalidSyntax")]
    {
        let result = run(&viaduct, query).await.unwrap();
        assert!(result.get("data").is_none_or(Value::is_null));
        let errors = result["errors"].as_array().unwrap();
        assert_eq!(1, errors.len(), "{errors:?}");
        assert_eq!(classification, errors[0]["extensions"]["classification"], "{query}");
    }
}

#[tokio::test]
async fn books_can_be_added_and_removed() {
    let viaduct = create_viaduct().await.unwrap();
    let add = "mutation { addBook(title: \"Dune\", author: \"Frank Herbert\", year: 1965) { id summary } }";
    let book = data(&viaduct, add).await["addBook"].take();
    assert_eq!("Dune by Frank Herbert (1965)", book["summary"]);
    let id = &book["id"];

    let find = format!("{{ book(id: {id}) {{ title year }} }}");
    assert_eq!(json!({ "book": { "title": "Dune", "year": 1965 } }), data(&viaduct, &find).await);
    let remove = format!("mutation {{ removeBook(id: {id}) }}");
    assert_eq!(json!({ "removeBook": true }), data(&viaduct, &remove).await);
    assert_eq!(json!({ "removeBook": false }), data(&viaduct, &remove).await);

    let titles = json!([{ "title": "The C Programming Language" }, { "title": "The Rust Programming Language" }]);
    assert_eq!(json!({ "books": titles }), data(&viaduct, "{ books { title } }").await);
    let missing = run(&viaduct, &find).await.unwrap();
    assert_eq!(json!({ "book": null }), missing["data"]);
    assert!(missing["errors"][0]["message"].as_str().unwrap().contains("Book not found"), "{missing:?}");
}
