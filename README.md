# Viaduct in Rust

A port of [Airbnb Viaduct](https://github.com/airbnb/viaduct/tree/d5f17d42d3683b207a495b6b54f209517aafe463) to Rust, covering its current engine only. A service with resolvers works from schema to response, but it has not been used in production.

## Writing a service

A build script generates Rust types from the schema, and resolvers implement a trait for a field or a node type:

```rust
struct FullName;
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

`crates/tenant/tutorials` has complete examples with their build script: resolvers, mutations, batching, scopes and variables.

## Layout

```
crates/
  shared/    errors, async results, batching, scopes, GraphQL schema tools
  engine/    planning and executing queries
  service/   the public API and its setup
  tenant/    what resolver authors use, and code generation
tools/port/  translator scripts, for reference
```

Inside a crate, code is in `src/` and tests are in `src/tests/`. A few small tests sit at the end of the file they cover, as is usual in Rust. A crate at `crates/shared/errors` is named `vd_shared_errors`.

## Status

`default-members` in `Cargo.toml` lists the crates that are ported and tested. The others are a mechanical draft full of `todo!()` placeholders, and most do not compile.

```sh
cargo test                            # the ported crates
cargo check --workspace --keep-going  # everything, including the drafts
```

To port a crate, rewrite it from the Kotlin source, port its tests, remove its placeholders and add it to `default-members`.

The Java API, demo apps, Gradle plugins, build logic and experimental `x` modules are left out on purpose.

## Porting reference

The ignored `.port` folder is local only. It holds the pinned Kotlin source (`upstream`), the untouched draft (`draft/mechanical`) and the crates that were taken out (`removed`). `Translate.cmd packet M020-021` exports the Kotlin and current Rust of one task to `.port/draft/packets`.

Licensed under Apache 2.0, like the original. See LICENSE.
