# Getting started

Build a small GraphQL service with two fields: write the schema, write a function for each field, and run it. You need [Rust](https://rustup.rs) 1.89 or newer.

## 1. Create the app

```sh
cargo new my-app
cd my-app
cargo add cortenql --git https://github.com/corten-ql/cortenql
cargo add serde_json
cargo add tokio --features macros,rt-multi-thread
```

CortenQL is not on crates.io yet, so Cargo takes it from GitHub.

## 2. Write the schema

Create the folder `schema`, and in it `greetings.graphqls`:

```graphql
extend type Query {
  greeting: String @resolver
  greet(name: String!): String @resolver
}
```

`@resolver` marks a field that has code. `Query` exists already, so a schema extends it.

CortenQL reads every `.graphqls` file in this folder. The names of the files are up to you, and you do not list them anywhere.

## 3. Write the resolvers

Replace `src/main.rs`:

```rust
use cortenql::prelude::*;

cortenql::module!();
use schema::query;

#[resolver]
async fn greeting(_: FieldContext<query::Greeting>) -> FieldResult<query::Greeting> {
    Ok(Some("Hello, World!".into()))
}

#[resolver]
async fn greet(ctx: FieldContext<query::Greet>) -> FieldResult<query::Greet> {
    Ok(Some(format!("Hello, {}!", ctx.arguments().name()?)))
}

#[tokio::main]
async fn main() -> Result<()> {
    let service: CortenQL = compose([module()])?.build().await?;

    let query = r#"{ greeting greet(name: "Ferris") }"#;
    let result = service.execute(ExecutionInput::new(query), &SchemaId::Base).await?;
    println!("{}", serde_json::Value::from(result.to_specification()));
    Ok(())
}
```

- **`module!`** reads the folder `schema` and makes a Rust type for each field, such as `query::Greet`. It also finds every `#[resolver]`.
- **A resolver** is an async function. The type of its first parameter says which field it is for, and `ctx.arguments()` has the arguments of that field.
- **`compose`** builds the service.

If a resolver does not fit the schema, it does not compile. If a field with `@resolver` has none, the service does not start.

## 4. Run it

```sh
cargo run
```

```json
{"data":{"greeting":"Hello, World!","greet":"Hello, Ferris!"}}
```

To serve it over HTTP with GraphiQL, copy [`src/server.rs` of the CLI starter](../examples/cli-starter/src/server.rs), which does it with axum in 60 lines.

## Add a module

When the service grows, or a second team joins, a subject gets a crate of its own, a *module*. Each has its own folder `schema`:

```sh
cargo new --lib modules/films
cargo add films --path modules/films
cargo add cortenql --git https://github.com/corten-ql/cortenql --manifest-path modules/films/Cargo.toml
```

Put its schema into `modules/films/schema/`, and start `modules/films/src/lib.rs` like `main.rs`, with `cortenql::module!();` and the resolvers. Then add it to the app:

```rust
let service: CortenQL = compose([module(), films::module()])?.build().await?;
```

Nothing else changes. Modules can use the types of each other's schemas, and [`examples/starwars`](../examples/starwars/README.md) shows that in a larger service.

## Where the generated code is

`module!` makes the types inside the compiler. An editor completes them, but there is no file to open. To get one, add `cortenql` to the `[build-dependencies]` as well, and a `build.rs` next to `Cargo.toml`:

```rust
fn main() {
    cortenql::build();
}
```

The types are then in `schema.rs`, in a folder below `target/`.

## What to read next

| To do this | Look at |
| --- | --- |
| Serve GraphQL over HTTP with GraphiQL | `examples/cli-starter/src/server.rs` |
| Call it from a page in the browser | `examples/todo-app/static/app.js` |
| Use a database, with one statement per batch | `examples/blog-app/modules/accounts/src/lib.rs` |
| Give resolvers a database or a client | the parameter `database` in `examples/tutorials/src/users.rs` |
| Load objects by ID | `NodeContext` in `examples/tutorials/src/users.rs` |
| Fetch many objects with one call | `examples/tutorials/src/batching.rs` |
| Compute a field from other fields | `#[resolver(object = "..")]` in `examples/starwars/modules/filmography/src/character_fields.rs` |
| Page through a list | `ConnectionBuilder` in `examples/starwars/modules/universe/src/` |
| Give clients different schemas | `examples/tutorials/src/scopes.rs` |
| Check who the caller is | `AccessChecks` in `examples/blog-app/src/access.rs` |
| Give clients a message and a code for an error | `FieldError` in `examples/blog-app/errors/src/lib.rs` |
