//! The methods that make the results of a batch, in a running service.
use cortenql::prelude::*;
use schema::{book, query, Book};
use serde_json::{json, Value};

mod schema {
    cortenql::schema!("tests/schema/books.graphqls");
}

struct Books;
#[resolver]
impl FieldResolver<query::Books> for Books {
    async fn resolve(&self, ctx: FieldContext<query::Books>) -> FieldResult<query::Books> {
        (1..=ctx.arguments().limit()?).map(|id| ctx.node_ref(&GlobalID::new(id.to_string()))).collect()
    }
}

struct BookNode;
#[resolver]
impl BatchNodeResolver<Book> for BookNode {
    async fn batch_resolve(&self, contexts: BatchNodeContext<Book>) -> BatchNodeResult<Book> {
        let titles = contexts.iter().map(|ctx| format!("Book {}", ctx.id().internal_id()));
        contexts.resolve_with(titles, |ctx, title| Book::builder(ctx).id(ctx.id().clone()).title(title).build())
    }
}

/// Fails for the second book, and for the whole batch if there is only one.
struct Copies;
#[resolver(object = "id")]
impl BatchFieldResolver<book::Copies> for Copies {
    async fn batch_resolve(&self, contexts: BatchFieldContext<book::Copies>) -> BatchFieldResult<book::Copies> {
        let mut books = contexts.object_values().await?;
        if books.len() == 1 {
            books.clear();
        }
        contexts.resolve_with(books, |_, book| match book.id_or_throw()?.internal_id() {
            "2" => Err(Throwable::message("Lost")),
            id => Ok(id.parse().ok()),
        })
    }
}

async fn execute(query: &str) -> Result<Value> {
    let module = tenant_module!("books")?;
    let service = compose([Tenant::new(schema::SDL, module)])?.build().await?;
    Ok(json!(service.execute(ExecutionInput::new(query), &SchemaId::Base).await?.to_specification()))
}

#[tokio::test]
async fn each_item_has_its_own_result() -> Result<()> {
    let result = execute("{ books { title copies } }").await?;
    let book = |id: i32, copies: Option<i32>| json!({ "title": format!("Book {id}"), "copies": copies });
    assert_eq!(json!({ "books": [book(1, Some(1)), book(2, None), book(3, Some(3))] }), result["data"]);
    let errors = result["errors"].as_array().unwrap();
    assert_eq!((1, json!(["books", 1, "copies"])), (errors.len(), errors[0]["path"].clone()), "{result}");
    Ok(())
}

#[tokio::test]
async fn there_is_a_value_for_each_context() -> Result<()> {
    let result = execute("{ books(limit: 1) { title copies } }").await?;
    assert_eq!(json!({ "books": [{ "title": "Book 1", "copies": null }] }), result["data"]);
    let message = result["errors"][0]["message"].to_string();
    assert!(message.contains("A batch of 1 needs as many values, and there are 0"), "{message}");
    Ok(())
}
