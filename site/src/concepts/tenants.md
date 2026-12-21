# Tenants and composition

A *tenant* is one team's part of the service: some schema files, the resolvers for them, and nothing else. The program that runs the service, the *host*, only lists the tenants.

## A module

In a real service each tenant is a library crate in the folder `modules`, a *module*:

```text
my-app/
  src/main.rs
  modules/books/
    Cargo.toml
    schema/books.graphqls
    src/lib.rs
  modules/authors/
    ...
```

One line in `lib.rs` makes the crate a module: `cortenql::module!();`. It reads every file in the folder `schema`, generates the Rust types in `crate::schema`, and collects every `#[resolver]` of the crate. There is no list of files or resolvers to keep up to date. The host lists the modules in `compose([books::module(), authors::module()])`. What resolvers need from the host, such as a database, it adds with `books::module().with_service(database)`, and `#[resolver(database)]` takes it.

The name of the crate identifies the tenant in errors and metrics.

## By hand

The parts of `module!` also work alone, for example for several small tenants in one crate:

```rust,ignore
{{#include ../../snippets/src/tenants.rs:books}}
```

`schema!` generates the types of the files that you list. `tenant_module!` collects every `#[resolver]` in the Rust module it is called in and in the modules below.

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

Then one small crate, the *contract*, lists the schema files of all tenants in a single `schema!` call. The tenants depend on the contract and not on each other, and the host gives the schema to `CortenQL::builder()` once, in place of `module!` and `compose`. The price is that tenants of such a graph cannot be left out one by one. The [blog app](../examples/blog-app.md) and the [Star Wars example](../examples/starwars.md) are built like this.
