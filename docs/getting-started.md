# Getting started

This builds a service with one field. `examples/cli-starter` is the finished version with an HTTP server.

## 1. Dependencies

```toml
[dependencies]
viaduct = { git = "https://github.com/kristileka/viaduct-rs" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }

[build-dependencies]
viaduct_codegen = { git = "https://github.com/kristileka/viaduct-rs" }
```

## 2. The schema

`schema.graphqls`, next to `Cargo.toml`. `Query` and `Mutation` already exist, so a schema extends them. `@resolver` marks what has code.

```graphql
extend type Query {
  greeting: String @resolver
  greet(name: String!): String @resolver
}
```

## 3. Generate the types

`build.rs`:

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo::rerun-if-changed=schema.graphqls");
    let code = std::path::PathBuf::from(std::env::var("OUT_DIR")?).join("schema.rs");
    viaduct_codegen::generate_from_files(&["schema.graphqls"], &code).map_err(|error| error.to_string())?;
    Ok(())
}
```

For each type there is a struct and a builder, and for each field a marker such as `query::Greeting`.

## 4. Resolvers

```rust
#[allow(dead_code)]
mod schema {
    include!(concat!(env!("OUT_DIR"), "/schema.rs"));
}

mod resolvers {
    use viaduct::prelude::*;

    use crate::schema::query;

    pub fn module() -> Result<TenantModule> {
        tenant_module!("hello")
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
use viaduct::prelude::*;

#[tokio::main]
async fn main() -> Result<()> {
    let viaduct = StandardViaduct::builder()
        .with_schema_configuration(SchemaConfiguration::from_sdl(include_str!("../schema.graphqls")))
        .with_modules(load_modules([resolvers::module()?])?)
        .build()
        .await?;
    let result = viaduct.execute(ExecutionInput::new("{ greeting }"), &SchemaId::Base).await?;
    println!("{:?}", result.to_specification());
    Ok(())
}
```

`to_specification()` gives the response as the GraphQL specification describes it, ready to send as JSON.

## What to read next

| To do this | Look at |
| --- | --- |
| Serve GraphQL over HTTP with GraphiQL | `examples/cli-starter/src/server.rs` |
| Give resolvers a database or a client | `#[resolver(database)]` in `examples/tutorials/src/users.rs` |
| Load objects by ID | `NodeResolver` in `examples/tutorials/src/users.rs` |
| Fetch many objects with one call | `examples/tutorials/src/batching.rs` |
| Compute a field from other fields | `Requirements::object(..)` in `examples/starwars/src/filmography/character_fields.rs` |
| Page through a list | `ConnectionBuilder` in `examples/starwars/src/universe/` |
| Give clients different schemas | `examples/tutorials/src/scopes.rs` |
| Check who the caller is | `require_admin` in `examples/starwars/src/common.rs` |
