# Getting started

Build a service with two greeting fields in a new binary package. The [CLI starter](../examples/cli-starter) also shows how to serve queries over HTTP.

## 1. Dependencies

```toml
[dependencies]
cortenql = { path = "../cortenql/crates/cortenql" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

Use Rust 1.89 or newer. Adjust the path to your checkout. After publication, replace the path dependency with `cortenql = "0.1"`. Tokio runs the async code.

## 2. The schema

`schema.graphqls`, next to `Cargo.toml`. `Query` and `Mutation` already exist, so a schema extends them. `@resolver` marks what has code.

```graphql
extend type Query {
  greeting: String @resolver
  greet(name: String!): String @resolver
}
```

## 3. Generate the types

In `src/main.rs`, declare the schema once. Paths are relative to the package's `Cargo.toml`. Cargo tracks edits to each listed file. Add new paths to the macro when you add files.

```rust
mod schema {
    cortenql::schema!("schema.graphqls");
}
```

The macro emits Rust types, field markers such as `query::Greeting`, and `schema::SDL` in memory. No build script or checked-in generated files are required.

## 4. Resolvers

```rust
mod resolvers {
    use cortenql::prelude::*;

    use crate::schema::query;

    pub fn module() -> Result<Tenant> {
        Ok(Tenant::new(crate::schema::SDL, tenant_module!("hello")?))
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
}
```

`tenant_module!` collects every `#[resolver]` in the Rust module it is called in and in the modules below it. A resolver for the wrong field does not compile, and the service does not start if a field with `@resolver` has none.

## 5. Run operations

```rust
use cortenql::prelude::*;

#[tokio::main]
async fn main() -> Result<()> {
    let cortenql: CortenQL = compose([resolvers::module()?])?.build().await?;
    let result = cortenql.execute(ExecutionInput::new("{ greeting }"), &SchemaId::Base).await?;
    println!("{:?}", result.to_specification());
    Ok(())
}
```

`CortenQL` is the running service. `to_specification()` gives the response as the GraphQL specification describes it, ready to send as JSON.

## 6. Split the service into tenants

A tenant is a library crate with its schema files, a module for the generated types and its resolvers. Its entry point gives both to the host:

```rust
pub fn module() -> cortenql::Result<cortenql::Tenant> {
    Ok(cortenql::Tenant::new(generated::SDL, cortenql::tenant_module!("characters")?))
}
```

The host lists the tenants and nothing else: no schema files and no resolvers.

```rust
let service = compose([characters::module()?, planets::module()?])?.build().await?;
```

To add a third tenant, `films`, to a workspace like this:

| Step | File |
| --- | --- |
| Create the library with `cortenql.workspace = true` | `films/Cargo.toml` |
| Write its part of the schema | `films/schema/query.graphqls` |
| Generate the types: `mod generated { cortenql::schema!("schema/query.graphqls"); }` | `films/src/lib.rs` |
| Write the resolvers and `pub fn module()` | `films/src/lib.rs` |
| Add the member and the dependency | the root `Cargo.toml` |
| Add `films::module()?` to `compose` | `src/main.rs` |

No file of the framework and no file of another tenant changes. `compose` refuses two tenants with one name, and the service does not start if two tenants define the same field or resolve the same field.

If the types of tenants refer to each other, they cannot be generated tenant by tenant. One crate then generates the whole schema and the host installs it once; see the [shared contract example](../examples/starwars/README.md).

## Where the generated code is

- **`schema!`** generates the types inside the compiler. Only the macro call is in your sources. Cargo rebuilds when a listed file changes; a new file has to be added to the call.
- **A build script** with `cortenql_codegen::generate_from_files` writes the same code to a file in `OUT_DIR`, which you `include!`. Use it if you want to read the generated file or generate from files that are found at build time. [`examples/tutorials`](../examples/tutorials) does this.

## What to read next

| To do this | Look at |
| --- | --- |
| Serve GraphQL over HTTP with GraphiQL | `examples/cli-starter/src/server.rs` |
| Call it from a page in the browser | `examples/web-ui/static/app.js` |
| Use a database, with one statement per batch | `examples/backend/src/accounts.rs` |
| Give resolvers a database or a client | `#[resolver(database)]` in `examples/tutorials/src/users.rs` |
| Load objects by ID | `NodeResolver` in `examples/tutorials/src/users.rs` |
| Fetch many objects with one call | `examples/tutorials/src/batching.rs` |
| Compute a field from other fields | `Requirements::object(..)` in `examples/starwars/modules/filmography/src/character_fields.rs` |
| Page through a list | `ConnectionBuilder` in `examples/starwars/modules/universe/src/` |
| Give clients different schemas | `examples/tutorials/src/scopes.rs` |
| Check who the caller is | `AccessChecks` in `examples/backend/src/access.rs` |
| Give clients a message and a code for an error | `FieldError` in `examples/backend/src/errors.rs` |
