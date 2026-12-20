# CortenQL

Build a GraphQL service from tenant libraries. Each library owns its schema files and resolvers. The host chooses which tenants to serve.

The Cargo package and the Rust library are both named `cortenql`. It is at an early stage: it has not been used in production, and its API can still change. [cortenql.dev](https://cortenql.dev) explains the concepts, and [docs.rs](https://docs.rs/cortenql) has the API reference.

## Add the framework

Use Rust 1.89 or newer. There are no feature flags.

```toml
[dependencies]
cortenql = "0.1"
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
use cortenql::prelude::*;

mod generated {
    cortenql::schema!("schema.graphqls");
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

For independent tenant libraries, return a `Tenant` from each and pass them to `compose`. When types reference each other across tenants, generate the shared types once in a contract library and use `CortenQL::builder()`.

See the [examples](https://github.com/corten-ql/cortenql/tree/main/examples), from a small starter to a [service with a shared schema](https://github.com/corten-ql/cortenql/tree/main/examples/starwars).

This Apache-2.0 licensed port of [Airbnb Viaduct](https://github.com/airbnb/viaduct) is not affiliated with or endorsed by Airbnb.
