//! The app of `docs/getting-started.md`. `tests/documents.rs` compares the code.
use cortenql::prelude::*;

mod schema {
    cortenql::schema!("schema/greetings.graphqls");
}
use schema::query;

struct Greeting;
#[resolver]
impl FieldResolver<query::Greeting> for Greeting {
    async fn resolve(&self, _: FieldContext<query::Greeting>) -> Result<Option<String>> {
        Ok(Some("Hello, World!".into()))
    }
}

// ANCHOR: greet
struct Greet;
#[resolver]
impl FieldResolver<query::Greet> for Greet {
    async fn resolve(&self, ctx: FieldContext<query::Greet>) -> Result<Option<String>> {
        Ok(Some(format!("Hello, {}!", ctx.arguments().name()?)))
    }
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
