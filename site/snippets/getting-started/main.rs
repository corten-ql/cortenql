//! The app of `docs/getting-started.md`. `tests/documents.rs` compares the code.
use cortenql::prelude::*;

mod schema {
    cortenql::schema!("schema/greetings.graphqls");
}
use schema::query;

#[resolver]
async fn greeting(_: FieldContext<query::Greeting>) -> FieldResult<query::Greeting> {
    Ok(Some("Hello, World!".into()))
}

// ANCHOR: greet
#[resolver]
async fn greet(ctx: FieldContext<query::Greet>) -> FieldResult<query::Greet> {
    Ok(Some(format!("Hello, {}!", ctx.arguments().name()?)))
}
// ANCHOR_END: greet

#[tokio::main]
async fn main() -> Result<()> {
    let greetings = Tenant::new(schema::SDL, tenant_module!("greetings")?);
    let service: CortenQL = compose([greetings])?.build().await?;

    let query = r#"{ greeting greet(name: "Ferris") }"#;
    let result = service.execute(ExecutionInput::new(query), &SchemaId::Base).await?;
    println!("{}", serde_json::Value::from(result.to_specification()));
    Ok(())
}
