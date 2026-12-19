# Viaduct in Rust

A port of [Airbnb Viaduct](https://github.com/airbnb/viaduct/tree/d5f17d42d3683b207a495b6b54f209517aafe463) to Rust, covering its current engine only. A service with resolvers works from schema to response, but it has not been used in production.

## Writing a service

A service depends on the `viaduct` crate. A build script generates Rust types from the schema, and resolvers implement a trait for a field or a node type:

```rust
use viaduct::prelude::*;

struct FullName;
#[resolver]
impl FieldResolver<user::FullName> for FullName {
    fn requires(&self) -> Requirements<NoArguments> {
        Requirements::object("firstname lastname")
    }
    async fn resolve(&self, ctx: FieldContext<user::FullName>) -> Result<String> {
        let user = ctx.object_value().await?;
        Ok(format!("{} {}", user.firstname_or_throw()?, user.lastname_or_throw()?))
    }
}
```

`#[resolver]` registers it. `tenant_module!("users")` then makes a module of all resolvers in a Rust module and the ones below it. The service gets the schema and the modules as values:

```rust
StandardViaduct::builder()
    .with_schema_configuration(SchemaConfiguration::from_files(["schema.graphqls"]))
    .with_modules(load_modules([users::module()?])?)
    .build()
    .await
```

[Getting started](docs/getting-started.md) goes through a first service step by step.

`examples/cli-starter` is a small service that you can run, with a GraphQL server:

```sh
cargo run -p cli_starter -- serve
```

`examples/starwars` is the larger demo of upstream, with two tenant modules, batching, pages, scopes and mutations.

`examples/tutorials` has more examples with their build script: resolvers, mutations, batching, scopes and variables. Resolvers that need something, like a database, get it from the services of their module with `#[resolver(database)]`. `TenantModule::with_field` and its siblings register a resolver by hand, as the tests do.

## Layout

```
crates/
  viaduct/         what a service depends on: re-exports of the crates below, and a prelude
  errors/          the errors that the other crates share
  graphql/         GraphQL documents and schemas, and the checks of Viaduct's schemas
  engine/          planning and executing operations, with its async results and batching
  service/         the public API of a service and its setup
  tenant_api/      what resolver authors use
  tenant_runtime/  runs the resolvers of tenant modules on the engine
  codegen/         generates Rust types from a schema, for build scripts
  macros/          the #[resolver] attribute
examples/          services that you can run, the tutorials and the benchmarks
docs/              getting started, the architecture, and the differences from upstream
```

[The architecture](docs/architecture.md) describes what each crate does and how a request runs.

Inside a crate, code is in `src/` and tests are in `src/tests/` next to the code they cover. A few small tests sit at the end of the file they cover, as is usual in Rust. A crate at `crates/errors` is named `viaduct_errors`.

## Status

Every crate is ported from the Kotlin source, together with its tests:

```sh
cargo test
```

`cargo bench -p tutorials` measures whole operations.

[Differences from upstream](docs/differences-from-upstream.md) has the full list. Left out on purpose:

- Engine 2, and the flags that choose between engines
- the Java API, the other demo apps, Gradle plugins, build logic and experimental `x` modules
- the bytecode generators and the Kotlin compiler plugin, which the generator in `crates/codegen` replaces
- what only those used: the binary schema format, the schema builder and the converters to graphql-java schemas
- loading modules, schema files and `scopes.yaml` from class path resources, and the injectors of the JVM: modules are Rust values, and the scopes are those that the schema uses
- the generators of random schemas and values (`shared/arbitrary`) and the JVM benchmarks

## Porting reference

The ignored `.port` folder is local only. It holds the pinned Kotlin source (`upstream`), the untouched draft (`draft/mechanical`) and the crates that were taken out (`removed`).

Licensed under Apache 2.0, like the original. See LICENSE and NOTICE. This project is not affiliated with Airbnb.
