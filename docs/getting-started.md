# Getting started

**1. Create a project.** You need [Rust](https://rustup.rs) 1.89 or newer.

```sh
cargo new my-app && cd my-app
cargo add cortenql --git https://github.com/corten-ql/cortenql
cargo add tokio --features macros,rt-multi-thread
```

**2. Write the schema** in `schema/greetings.graphqls`. Every `.graphqls` file in the folder `schema` is found by itself.

```graphql
extend type Query {
  greet(name: String!): String! @resolver
}
```

**3. Write the resolver** in `src/main.rs`. `module!` makes the Rust types from the schema and finds your resolvers.

```rust
use cortenql::prelude::*;

cortenql::module!();
use schema::query;

#[resolver]
async fn greet(ctx: FieldContext<query::Greet>) -> FieldResult<query::Greet> {
    Ok(format!("Hello, {}!", ctx.arguments().name()?))
}

#[tokio::main]
async fn main() -> Result<()> {
    let service = compose([module()])?.build().await?;
    let query = ExecutionInput::new(r#"{ greet(name: "World") }"#);
    let response = service.execute(query, &SchemaId::Base).await?;
    println!("{}", response.to_specification()["data"]);
    Ok(())
}
```

**4. Run it** with `cargo run`:

```json
{"greet":"Hello, World!"}
```

Next: [serve it over HTTP](../examples/cli-starter/src/server.rs), or look at [the examples](../examples).
