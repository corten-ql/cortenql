//! This package as a module of a service. Its schema is in the folder `schema`.
use std::sync::Arc;

use cortenql::prelude::*;

cortenql::module!(with_name);
use schema::query;

struct Name(&'static str);

/// What the module has itself. The host can replace it.
fn with_name(module: Tenant) -> Tenant {
    module.with_service(Arc::new(Name("World")))
}

struct Greeting {
    name: Arc<Name>,
}
#[resolver(name)]
impl FieldResolver<query::Greeting> for Greeting {
    async fn resolve(&self, _: FieldContext<query::Greeting>) -> Result<Option<String>> {
        Ok(Some(format!("Hello, {}!", self.name.0)))
    }
}

struct Greet;
#[resolver]
impl FieldResolver<query::Greet> for Greet {
    async fn resolve(&self, ctx: FieldContext<query::Greet>) -> Result<Option<String>> {
        Ok(Some(format!("Hello, {}!", ctx.arguments().name()?)))
    }
}

#[tokio::test]
async fn a_module_has_the_schema_the_resolvers_and_the_services() -> Result<()> {
    assert_eq!("docs_snippets", module().name());
    for (module, greeting) in
        [(module(), "Hello, World!"), (module().with_service(Arc::new(Name("host"))), "Hello, host!")]
    {
        let service = compose([module])?.build().await?;
        let result = service.execute(ExecutionInput::new("{ greeting }"), &SchemaId::Base).await?;
        assert_eq!(greeting, result.to_specification()["data"]["greeting"]);
    }
    Ok(())
}
