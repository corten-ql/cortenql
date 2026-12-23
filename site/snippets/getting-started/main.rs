//! The app of `docs/getting-started.md`. `tests/documents.rs` compares the code.
use cortenql::prelude::*;

// ANCHOR: module
cortenql::module!();
use schema::query;
// ANCHOR_END: module

// ANCHOR: greet
#[resolver]
async fn greet(ctx: FieldContext<query::Greet>) -> FieldResult<query::Greet> {
    Ok(format!("Hello, {}!", ctx.arguments().name()?))
}
// ANCHOR_END: greet

#[tokio::main]
async fn main() -> Result<()> {
    let service = compose([module()])?.build().await?;
    let query = ExecutionInput::new(r#"{ greet(name: "World") }"#);
    let response = service.execute(query, &SchemaId::Base).await?;
    println!("{}", response.to_specification()["data"]);
    Ok(())
}
