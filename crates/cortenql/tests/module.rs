//! This package as a module of a service. Its schema is in the folder `schema`.
use std::sync::Arc;

use cortenql::prelude::*;

cortenql::module!();

struct Name(&'static str);

/// What the module has itself. The host can replace it.
#[provide]
fn name() -> Name {
    Name("World")
}

#[resolver]
async fn greeting(_: FieldContext<schema::query::Greeting>, name: &Name) -> FieldResult<schema::query::Greeting> {
    Ok(format!("Hello, {}!", name.0))
}

#[tokio::test]
async fn a_module_has_the_schema_the_resolvers_and_the_services() -> Result<()> {
    assert_eq!("cortenql", module().name());
    let app = compose([module()])?;
    for (app, greeting) in [(app.clone(), "Hello, World!"), (app.provide(Arc::new(Name("host"))), "Hello, host!")] {
        let service = app.build().await?;
        let result = service.execute(ExecutionInput::new("{ greeting }"), &SchemaId::Base).await?;
        assert_eq!(greeting, result.to_specification()["data"]["greeting"]);
    }
    Ok(())
}

#[tokio::test]
async fn a_service_that_no_module_needs_stops_the_start() -> Result<()> {
    let error = compose([module()])?.provide(Arc::new(1u8)).build().await.err().unwrap();
    let message = "The service was given a u8, which nothing in it needs. It needs: module::Name.";
    assert!(error.to_string().contains(message), "{error}");
    // Without `compose`, there are no modules that could take it.
    let app =
        CortenQL::builder().with_schema_configuration(SchemaConfiguration::from_sdl("extend type Query { a: Int }"));
    let error = app.provide(Arc::new(1u8)).build().await.err().unwrap();
    assert!(error.to_string().contains("Nothing takes the u8 given with provide"), "{error}");
    Ok(())
}
