//! The library crate of `docs/getting-started.md`, here as a module.
mod schema {
    cortenql::schema!("schema/greetings.graphqls");
}

use cortenql::prelude::*;

use schema::query;

pub fn module() -> Result<Tenant> {
    Ok(Tenant::new(schema::SDL, tenant_module!("greetings")?))
}

struct Greeting;
#[resolver]
impl FieldResolver<query::Greeting> for Greeting {
    async fn resolve(&self, _: FieldContext<query::Greeting>) -> Result<Option<String>> {
        Ok(Some("Hello, World!".into()))
    }
}

struct Greet;
#[resolver]
impl FieldResolver<query::Greet> for Greet {
    async fn resolve(&self, ctx: FieldContext<query::Greet>) -> Result<Option<String>> {
        Ok(Some(format!("Hello, {}!", ctx.arguments().name()?)))
    }
}
