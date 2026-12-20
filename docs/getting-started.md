# Getting started

Build a service with two greeting fields. The schema and the resolvers are in a library crate, a module, and the app only runs it:

```
my-app/
  Cargo.toml
  src/main.rs
  modules/greetings/
    Cargo.toml
    schema/greetings.graphqls
    src/lib.rs
```

The [CLI starter](../examples/cli-starter) has this layout too, and shows how to serve queries over HTTP.

## 1. Dependencies

`Cargo.toml` of the app:

```toml
[workspace]
members = ["modules/*"]

[workspace.dependencies]
cortenql = { path = "../cortenql/crates/cortenql" }

[package]
name = "my_app"
version = "0.1.0"
edition = "2021"

[dependencies]
cortenql.workspace = true
greetings = { path = "modules/greetings" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

`modules/greetings/Cargo.toml`:

```toml
[package]
name = "greetings"
version = "0.1.0"
edition = "2021"

[dependencies]
cortenql.workspace = true
```

Use Rust 1.89 or newer. Adjust the path to your checkout. After publication, replace the path dependency with `cortenql = "0.1"`. Tokio runs the async code.

## 2. The schema

`modules/greetings/schema/greetings.graphqls`. `Query` and `Mutation` already exist, so a schema extends them. `@resolver` marks what has code.

```graphql
extend type Query {
  greeting: String @resolver
  greet(name: String!): String @resolver
}
```

## 3. Generate the types

In `modules/greetings/src/lib.rs`, declare the schema once. Paths are relative to the `Cargo.toml` of the module. Cargo tracks edits to each listed file. Add new paths to the macro when you add files.

```rust
mod schema {
    cortenql::schema!("schema/greetings.graphqls");
}
```

The macro emits Rust types, field markers such as `query::Greeting`, and `schema::SDL` in memory. No build script or checked-in generated files are required.

## 4. Resolvers

Below it, in the same file:

```rust
use cortenql::prelude::*;

use schema::query;

pub fn module() -> Result<Tenant> {
    Ok(Tenant::new(schema::SDL, tenant_module!("greetings")?))
}

struct Greeting;
#[resolver]
impl FieldResolver<query::Greeting> for Greeting {
    async fn resolve(&self, _: FieldContext<query::Greeting>) -> Result<Option<String>> {
        Ok(Some("Hello, World!".into()))
    }
}

struct Greet;
#[resolver]
impl FieldResolver<query::Greet> for Greet {
    async fn resolve(&self, ctx: FieldContext<query::Greet>) -> Result<Option<String>> {
        Ok(Some(format!("Hello, {}!", ctx.arguments().name()?)))
    }
}
```

`module()` gives the schema and the resolvers to the app. `tenant_module!` collects every `#[resolver]` in the Rust module it is called in and in the modules below it. A resolver for the wrong field does not compile, and the service does not start if a field with `@resolver` has none.

## 5. Run operations

`src/main.rs`:

```rust
use cortenql::prelude::*;

#[tokio::main]
async fn main() -> Result<()> {
    let cortenql: CortenQL = compose([greetings::module()?])?.build().await?;
    let result = cortenql.execute(ExecutionInput::new("{ greeting }"), &SchemaId::Base).await?;
    println!("{:?}", result.to_specification());
    Ok(())
}
```

`CortenQL` is the running service. `to_specification()` gives the response as the GraphQL specification describes it, ready to send as JSON.

## 6. Add another module

The app lists its modules and nothing else: no schema files and no resolvers.

```rust
let service = compose([greetings::module()?, films::module()?])?.build().await?;
```

To add the module `films`:

| Step | File |
| --- | --- |
| Create the library with `cortenql.workspace = true` | `modules/films/Cargo.toml` |
| Write its part of the schema | `modules/films/schema/films.graphqls` |
| Generate the types: `mod schema { cortenql::schema!("schema/films.graphqls"); }` | `modules/films/src/lib.rs` |
| Write the resolvers and `pub fn module()` | `modules/films/src/lib.rs` |
| Add the dependency | `Cargo.toml` of the app |
| Add `films::module()?` to `compose` | `src/main.rs` |

No file of another module changes. The framework calls what a module gives to the app a *tenant*. `compose` refuses two tenants with one name, and the service does not start if two of them define the same field or resolve the same field.

If the types of tenants refer to each other, they cannot be generated tenant by tenant. One crate then generates the whole schema and the host installs it once. [`examples/blog-app`](../examples/blog-app/README.md) is a small service like that, and [`examples/starwars`](../examples/starwars/README.md) a larger one.

## Where the generated code is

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
| Compute a field from other fields | `Requirements::object(..)` in `examples/starwars/modules/filmography/src/character_fields.rs` |
| Page through a list | `ConnectionBuilder` in `examples/starwars/modules/universe/src/` |
| Give clients different schemas | `examples/tutorials/src/scopes.rs` |
| Check who the caller is | `AccessChecks` in `examples/blog-app/src/access.rs` |
| Give clients a message and a code for an error | `FieldError` in `examples/blog-app/modules/contract/src/errors.rs` |
