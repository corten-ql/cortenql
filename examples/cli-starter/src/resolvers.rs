use vd_tenant_api::resolver::FieldResolver;
use vd_tenant_api::resolver_context::FieldContext;
use vd_tenant_api::Result;
use vd_tenant_runtime::tenant_module::TenantModule;

use crate::schema::{mutation, query};

pub fn module() -> TenantModule {
    TenantModule::new("hello-world")
        .with_field::<query::Greeting, _>(Greeting)
        .with_field::<query::Author, _>(Author)
        .with_field::<query::Greet, _>(Greet)
        .with_field::<mutation::Echo, _>(Echo)
}

struct Greeting;
impl FieldResolver<query::Greeting> for Greeting {
    async fn resolve(&self, _: FieldContext<query::Greeting>) -> Result<Option<String>> {
        Ok(Some("Hello, World!".into()))
    }
}

struct Author;
impl FieldResolver<query::Author> for Author {
    async fn resolve(&self, _: FieldContext<query::Author>) -> Result<Option<String>> {
        Ok(Some("Brian Kernighan".into()))
    }
}

struct Greet;
impl FieldResolver<query::Greet> for Greet {
    async fn resolve(&self, ctx: FieldContext<query::Greet>) -> Result<Option<String>> {
        Ok(Some(format!("Hello, {}!", ctx.arguments().name()?)))
    }
}

struct Echo;
impl FieldResolver<mutation::Echo> for Echo {
    async fn resolve(&self, ctx: FieldContext<mutation::Echo>) -> Result<Option<String>> {
        ctx.arguments().message().map(Some)
    }
}
