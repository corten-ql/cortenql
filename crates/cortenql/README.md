# CortenQL

Build a GraphQL service from modules. Each module is a library that owns its schema files and resolvers. The host chooses which modules to serve.

The Cargo package and the Rust library are both named `cortenql`. It is at an early stage: [SideNote](https://sidenote.md) runs on it, but its API can still change. [cortenql.dev](https://cortenql.dev) explains the concepts, and [docs.rs](https://docs.rs/cortenql) has the API reference.

## Add the framework

Use Rust 1.89 or newer. There are no feature flags.

```toml
[dependencies]
cortenql = "0.2"
tokio = { version = "1", features = ["macros", "rt"] }
```

Tokio runs this example. If you already have an async runtime, use it instead.

Create the folder `schema` next to your package's `Cargo.toml`, and in it `greetings.graphqls`.

```graphql
extend type Query {
  greeting: String! @resolver
}
```

In `src/main.rs`, `module!` generates the types from that folder, and `#[resolver]` registers the resolver.

```rust
use cortenql::prelude::*;

cortenql::module!();

#[resolver]
async fn greeting(_: FieldContext<schema::query::Greeting>) -> FieldResult<schema::query::Greeting> {
    Ok("Hello, World!".into())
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

When the service grows, give each subject a library in the folder `modules`, each with its own `schema` folder and `cortenql::module!()`, and pass them to `compose`: `compose([posts::module(), authors::module()])`. Their types can refer to each other, and the libraries do not depend on each other.

See the [examples](https://github.com/corten-ql/cortenql/tree/main/examples), from a small starter to a [service whose modules refer to each other](https://github.com/corten-ql/cortenql/tree/main/examples/starwars).

This Apache-2.0 licensed port of [Airbnb Viaduct](https://github.com/airbnb/viaduct) is not affiliated with or endorsed by Airbnb.
