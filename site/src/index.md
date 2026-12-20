# CortenQL

CortenQL is a GraphQL framework for Rust, for one schema that many teams contribute to.

Each team owns a *tenant*: a part of the schema and the resolvers for it. The service puts the tenants together. For every request, CortenQL plans which resolvers have to run, collects what can be fetched together into batches, and puts the response together.

> [!WARNING]
> CortenQL is at an early stage. It is **not yet on crates.io**, it has not been used in production, and its API can still change. For now you use it from a checkout of the repository.

## What a resolver looks like

```graphql
{{#include ../snippets/schemas/fields.graphqls}}
```

```rust,ignore
{{#include ../snippets/src/fields.rs:resolver}}
```

`schema!` reads the schema while the code compiles, so a resolver for a field that does not exist, or with the wrong type, is a compile error. A field that has no resolver stops the service when it starts, and not a request later.

## Where to go next

- [When to use it](when-to-use.md), and when not.
- [A first service](getting-started.md) in five minutes.
- The concepts, starting with [the schema](concepts/schema.md).
- The [examples](examples/index.md) and the [API reference](api-reference.md).

## A port of Airbnb Viaduct

CortenQL is a Rust port of the engine of [Airbnb Viaduct](https://github.com/airbnb/viaduct), which is written in Kotlin. The ideas on these pages are Viaduct's. [CortenQL and Airbnb Viaduct](project/viaduct.md) says what was ported and what is different.

**This project is not affiliated with or endorsed by Airbnb.** It has the Apache 2.0 license, like the original. See [LICENSE](repo:LICENSE) and [NOTICE](repo:NOTICE).
