# Getting started

Build a small GraphQL service: one crate, a schema with two fields, and a resolver for each. It takes about ten minutes.

You need Rust 1.89 or newer. `rustc --version` says which one you have, and [rustup](https://rustup.rs) installs it.

## 1. Create the app

```sh
cargo new my-app
cd my-app
```

At the end the app has three files:

```text
my-app/
  Cargo.toml
  schema/greetings.graphqls
  src/main.rs
```

## 2. Add CortenQL

Under `[dependencies]` in `Cargo.toml`:

```toml
cortenql = { git = "https://github.com/corten-ql/cortenql", tag = "v0.1.0" }
serde_json = "1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

`cortenql` is the only crate of the framework that an app depends on. Tokio runs the async code, and `serde_json` prints the response.

> CortenQL 0.1 is not on crates.io yet, so Cargo takes it from GitHub. Once it is published, the line becomes `cortenql = "0.1"`, and `cargo add cortenql` writes it for you.

## 3. Write the schema

Create `schema/greetings.graphqls`. `Query` and `Mutation` already exist, so a schema extends them. `@resolver` marks the fields that have code.

```graphql
extend type Query {
  greeting: String @resolver
  greet(name: String!): String @resolver
}
```

## 4. Write the resolvers

Replace `src/main.rs`. First, `schema!` reads the schema while the code compiles and generates a Rust type for everything in it, such as `query::Greeting` for the field `greeting`. The path is relative to `Cargo.toml`.

```rust
use cortenql::prelude::*;

mod schema {
    cortenql::schema!("schema/greetings.graphqls");
}
use schema::query;
```

A resolver is a type that implements `FieldResolver` for one field. The first one has nothing to look up:

```rust
struct Greeting;
#[resolver]
impl FieldResolver<query::Greeting> for Greeting {
    async fn resolve(&self, _: FieldContext<query::Greeting>) -> Result<Option<String>> {
        Ok(Some("Hello, World!".into()))
    }
}
```

The second one reads its argument. `name()` exists because the schema says that `greet` has a `name`:

```rust
struct Greet;
#[resolver]
impl FieldResolver<query::Greet> for Greet {
    async fn resolve(&self, ctx: FieldContext<query::Greet>) -> Result<Option<String>> {
        Ok(Some(format!("Hello, {}!", ctx.arguments().name()?)))
    }
}
```

A resolver for a field that the schema does not have, or with the wrong type, does not compile.

## 5. Run a query

Below the resolvers, in the same file:

```rust
#[tokio::main]
async fn main() -> Result<()> {
    let greetings = Tenant::new(schema::SDL, tenant_module!("greetings")?);
    let service: CortenQL = compose([greetings])?.build().await?;

    let query = r#"{ greeting greet(name: "Ferris") }"#;
    let result = service.execute(ExecutionInput::new(query), &SchemaId::Base).await?;
    println!("{}", serde_json::Value::from(result.to_specification()));
    Ok(())
}
```

`tenant_module!` collects every `#[resolver]` of this file, and `Tenant` puts them together with the schema. `compose` builds the service from its tenants, and it does not start if a field with `@resolver` has no resolver. `to_specification()` gives the response as the GraphQL specification describes it, and `serde_json` writes it as JSON.

```sh
cargo run
```

It prints the response:

```json
{"data":{"greeting":"Hello, World!","greet":"Hello, Ferris!"}}
```

To serve it over HTTP with GraphiQL, copy [`src/server.rs` of the CLI starter](../examples/cli-starter/src/server.rs), which does it with axum in 60 lines.

## 6. Add another module

One file is enough for one subject. When the service grows, or a second team joins, each subject gets a library crate of its own, a *module*:

```text
my-app/
  Cargo.toml
  src/main.rs
  modules/greetings/
    Cargo.toml
    schema/greetings.graphqls
    src/lib.rs
  modules/films/
    ...
```

A module has its part of the schema and its resolvers, and a function that gives both to the app:

```rust
pub fn module() -> Result<Tenant> {
    Ok(Tenant::new(schema::SDL, tenant_module!("greetings")?))
}
```

The app lists its modules and nothing else: no schema files and no resolvers.

```rust
let service = compose([greetings::module()?, films::module()?])?.build().await?;
```

To add the module `films`:

| Step | File |
| --- | --- |
| Create the library, with `cortenql` as a dependency | `modules/films/Cargo.toml` |
| Write its part of the schema | `modules/films/schema/films.graphqls` |
| Generate the types: `mod schema { cortenql::schema!("schema/films.graphqls"); }` | `modules/films/src/lib.rs` |
| Write the resolvers and `pub fn module()` | `modules/films/src/lib.rs` |
| Add the dependency | `Cargo.toml` of the app |
| Add `films::module()?` to `compose` | `src/main.rs` |

No file of another module changes. The framework calls what a module gives to the app a *tenant*. `compose` refuses two tenants with one name, and the service does not start if two of them define the same field or resolve the same field.

The [CLI starter](../examples/cli-starter) has this layout. [`examples/blog-app`](../examples/blog-app/README.md) is a small service whose modules refer to each other's types, and [`examples/starwars`](../examples/starwars/README.md) a larger one.

> **After 0.1.0** most of these steps are gone. `cortenql::module!();` in `lib.rs` replaces `mod schema`, the list of files and `pub fn module()`, and the types of modules can refer to each other. In 0.1.0, one crate has to generate the types for all modules that do.

## Where the generated code is

- **`module!`** generates the types inside the compiler, so there is no file to open. To get one, add `cortenql` to the `[build-dependencies]` of the module, and a `build.rs` whose `main` function calls `cortenql::build();`. The file is `schema.rs` in `OUT_DIR`, a folder below `target/`.
- **`schema!`** generates the types inside the compiler. Only the macro call is in your sources. Cargo rebuilds when a listed file changes; a new file has to be added to the call.
- **A build script** with `cortenql_codegen::generate_from_files` writes the same code to a file in `OUT_DIR`, which you `include!`. Use it if you want to read the generated file or generate from files that are found at build time. [`examples/tutorials`](../examples/tutorials) does this.

## What to read next

| To do this | Look at |
| --- | --- |
| Serve GraphQL over HTTP with GraphiQL | `examples/cli-starter/src/server.rs` |
| Call it from a page in the browser | `examples/todo-app/static/app.js` |
| Use a database, with one statement per batch | `examples/blog-app/modules/accounts/src/lib.rs` |
| Give resolvers a database or a client | `#[resolver(database)]` in `examples/tutorials/src/users.rs` |
| Load objects by ID | `NodeResolver` in `examples/tutorials/src/users.rs` |
| Fetch many objects with one call | `examples/tutorials/src/batching.rs` |
| Compute a field from other fields | `#[resolver(object = "..")]` in `examples/starwars/modules/filmography/src/character_fields.rs` |
| Page through a list | `ConnectionBuilder` in `examples/starwars/modules/universe/src/` |
| Give clients different schemas | `examples/tutorials/src/scopes.rs` |
| Check who the caller is | `AccessChecks` in `examples/blog-app/src/access.rs` |
| Give clients a message and a code for an error | `FieldError` in `examples/blog-app/errors/src/lib.rs` |
