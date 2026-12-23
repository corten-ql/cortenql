//! This package as a module of a service. Its schema is in the folder `schema`.
use std::sync::Arc;

use cortenql::prelude::*;

cortenql::module!(with_name);

struct Name(&'static str);

/// What the module has itself. The host can replace it.
fn with_name(module: Tenant) -> Tenant {
    module.with_service(Arc::new(Name("World")))
}

struct Greeting {
    name: Arc<Name>,
}
#[inject(name)]
#[resolver]
impl FieldResolver<schema::query::Greeting> for Greeting {
    async fn resolve(&self, _: FieldContext<schema::query::Greeting>) -> Result<String> {
        Ok(format!("Hello, {}!", self.name.0))
    }
}

#[tokio::test]
async fn a_module_has_the_schema_the_resolvers_and_the_services() -> Result<()> {
    assert_eq!("cortenql", module().name());
    for (module, greeting) in
        [(module(), "Hello, World!"), (module().with_service(Arc::new(Name("host"))), "Hello, host!")]
    {
        let service = compose([module])?.build().await?;
        let result = service.execute(ExecutionInput::new("{ greeting }"), &SchemaId::Base).await?;
        assert_eq!(greeting, result.to_specification()["data"]["greeting"]);
    }
    Ok(())
}
