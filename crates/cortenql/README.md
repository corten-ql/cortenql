# CortenQL

Build a GraphQL service from tenant libraries. Each library owns its schema files and resolvers. The host chooses which tenants to serve.

The Cargo package and the Rust library are both named `cortenql`. It is at an early stage: it has not been used in production, and its API can still change. [cortenql.dev](https://cortenql.dev) explains the concepts, and [docs.rs](https://docs.rs/cortenql) has the API reference.

## Add the framework

Use Rust 1.89 or newer. There are no feature flags.

```toml
[dependencies]
cortenql = "0.1"
tokio = { version = "1", features = ["macros", "rt"] }

[build-dependencies]
cortenql = "0.1"
```

Tokio runs this example. If you already have an async runtime, use it instead.

Create the folder `schema` next to your package's `Cargo.toml`, and in it `greetings.graphqls`.

```graphql
extend type Query {
  greeting: String! @resolver
}
```

Next to `Cargo.toml`, `build.rs` generates the Rust types from that folder. They are in a file, so your IDE can open them.

```rust,ignore
fn main() {
    cortenql::build();
}
```

In `src/main.rs`, `module!` includes the types, and `#[resolver]` registers the resolver.

```rust,ignore
use cortenql::prelude::*;

cortenql::module!();

struct Greeting;

#[resolver]
impl FieldResolver<schema::query::Greeting> for Greeting {
    async fn resolve(&self, _: FieldContext<schema::query::Greeting>) -> Result<String> {
        Ok("Hello, World!".into())
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let service = compose([module()])?.build().await?;
    let response = service.execute(ExecutionInput::new("{ greeting }"), &SchemaId::Base).await?;
    assert_eq!(response.to_specification()["data"]["greeting"], "Hello, World!");
    Ok(())
}
```

Run `cargo run`. Every `.graphqls` file in the folder is part of the schema, and there is no list of files or resolvers. The service validates the combined schema and resolver bindings at startup.

When the service grows, give each subject a library in the folder `modules`, each with its own `schema` folder, `build.rs` and `cortenql::module!()`, and pass them to `compose`: `compose([posts::module(), authors::module()])`. Their types can refer to each other, and the libraries do not depend on each other.

See the [examples](https://github.com/corten-ql/cortenql/tree/main/examples), from a small starter to a [service whose modules refer to each other](https://github.com/corten-ql/cortenql/tree/main/examples/starwars).

This Apache-2.0 licensed port of [Airbnb Viaduct](https://github.com/airbnb/viaduct) is not affiliated with or endorsed by Airbnb.
