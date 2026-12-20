# Tenants and composition

A *tenant* is one team's part of the service: some schema files, the resolvers for them, and nothing else. In a real service each tenant is a library crate. The program that runs the service, the *host*, only lists the tenants.

## A tenant

```rust,ignore
{{#include ../../snippets/src/tenants.rs:books}}
```

The function `tenant` is all that others see. The generated types, the resolver and whatever it uses stay private. `tenant_module!` collects every `#[resolver]` in the Rust module it is called in and in the modules below, so there is no list to keep up to date. The name identifies the tenant in errors and metrics.

## The host

```rust,ignore
{{#include ../../snippets/src/tenants.rs:host}}
```

Both tenants add to the same `Query`, and a client sees one schema:

```graphql
{{#include ../../snippets/requests/tenants.graphql}}
```

```json
{{#include ../../snippets/requests/tenants.json}}
```

Leave a tenant out of the list, and its fields are gone from the schema. Nothing else has to change.

`build()` checks that the parts fit: every field with `@resolver` has exactly one resolver, no two tenants define the same thing, and everything that resolvers [require](required-selections.md) exists. A service that starts has passed these checks.

## When types refer to each other

The tenants above know nothing of each other. Often that is not enough: a `Film` of one team has a list of `Planet`s of another, and the other way around. A tenant cannot generate Rust types from half of such a schema.

Then one small crate, the *contract*, lists the schema files of all tenants in a single `schema!` call. The tenants depend on the contract and not on each other, and the host gives the schema to `CortenQL::builder()` once, in place of `compose`. The price is that tenants of such a graph cannot be left out one by one. The [blog app](../examples/blog-app.md) and the [Star Wars example](../examples/starwars.md) are built like this.
