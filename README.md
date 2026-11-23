# Viaduct in Rust

A port of [Airbnb Viaduct](https://github.com/airbnb/viaduct/tree/d5f17d42d3683b207a495b6b54f209517aafe463) to Rust, covering its current engine only. A service with resolvers works from schema to response, but it has not been used in production.

## Writing a service

A build script generates Rust types from the schema, and resolvers implement a trait for a field or a node type:

```rust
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

`#[resolver]` registers it. `tenant_module!("users")` then makes a module of all resolvers in a Rust module and the ones below it.

`examples/cli-starter` is a small service that you can run, with a GraphQL server:

```sh
cargo run -p cli_starter -- serve
```

`crates/tenant/tutorials` has more examples with their build script, which list their resolvers in code instead: resolvers, mutations, batching, scopes and variables.

## Layout

```
crates/
  shared/    errors, async results, batching, scopes, GraphQL schema tools
  engine/    planning and executing queries
  service/   the public API and its setup
  tenant/    what resolver authors use, and code generation
examples/    a service that you can run
tools/port/  translator scripts, for reference
```

Inside a crate, code is in `src/` and tests are in `src/tests/`. A few small tests sit at the end of the file they cover, as is usual in Rust. A crate at `crates/shared/errors` is named `vd_shared_errors`.

## Status

Every crate is ported from the Kotlin source, together with its tests:

```sh
cargo test
```

Left out on purpose:

- Engine 2, and the flags that choose between engines
- the Java API, demo apps, Gradle plugins, build logic and experimental `x` modules
- the bytecode generators and the Kotlin compiler plugin, which the generator in `crates/tenant/codegen` replaces
- what only those used: the binary schema format, the schema builder and the converters to graphql-java schemas
- the generators of random schemas and values (`shared/arbitrary`) and the JVM benchmarks

## Porting reference

The ignored `.port` folder is local only. It holds the pinned Kotlin source (`upstream`), the untouched draft (`draft/mechanical`) and the crates that were taken out (`removed`). `Translate.cmd packet M020-021` exports the Kotlin and current Rust of one task to `.port/draft/packets`.

Licensed under Apache 2.0, like the original. See LICENSE.
