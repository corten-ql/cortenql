# Viaduct for Rust

Build a GraphQL service from tenant libraries. Each library owns its schema files and resolvers. The host chooses which tenants to serve.

The Cargo package is `viaduct-rs`. The Rust library is `viaduct`. The separate package named `viaduct` on crates.io is unrelated.

## Add the framework

Use Rust 1.89 or newer.

```toml
[dependencies]
viaduct-rs = "0.1"
tokio = { version = "1", features = ["macros", "rt"] }
```

Tokio runs this example. If you already have an async runtime, use it instead.

Create `schema.graphqls` next to your package's `Cargo.toml`.

```graphql
extend type Query {
  greeting: String! @resolver
}
```

In `src/main.rs`, generate the types and register the resolver.

```rust
use viaduct::prelude::*;

mod generated {
    viaduct::schema!("schema.graphqls");
}

struct Greeting;

#[resolver]
impl FieldResolver<generated::query::Greeting> for Greeting {
    async fn resolve(&self, _: FieldContext<generated::query::Greeting>) -> Result<String> {
        Ok("Hello, World!".into())
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let hello = Tenant::new(generated::SDL, tenant_module!("hello")?);
    let service = compose([hello])?.build().await?;
    let response = service.execute(ExecutionInput::new("{ greeting }"), &SchemaId::Base).await?;
    assert_eq!(response.to_specification()["data"]["greeting"], "Hello, World!");
    Ok(())
}
```

Run `cargo run`. Cargo tracks the schema inputs to `schema!`. You can list multiple files in one call. The service validates the combined schema and resolver bindings at startup.

For independent tenant libraries, return a `Tenant` from each and pass them to `compose`. When types reference each other across tenants, generate the shared types once in a contract library and use `StandardViaduct::builder()`.

See the [standalone consumer](https://github.com/kristileka/viaduct-rs/tree/main/fixtures/starwars) and [shared schema service](https://github.com/kristileka/viaduct-rs/tree/main/examples/starwars).

This Apache-2.0 licensed port of [Airbnb Viaduct](https://github.com/airbnb/viaduct) is independent of Airbnb.
