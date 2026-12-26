# Modules and composition

A *module* is one team's part of the service: some schema files, the resolvers for them, and nothing else. The program that runs the service, the *host*, only lists the modules.

Rust uses the word too: there, a module is what `mod books;` makes, a part of a crate. On these pages, a module is a CortenQL module, and the other one is called a *Rust module*.

## A module

In a real service each module is a library crate in the folder `modules`:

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

One line in `lib.rs` makes the crate a module: `cortenql::module!();`. It reads every file in the folder `schema`, generates the Rust types in `crate::schema`, and collects every `#[resolver]` of the crate. There is no list of files or resolvers to keep up to date. The host lists the modules in `compose([books::module(), authors::module()])`. What resolvers need from the host, such as a database, it gives once for all modules, with `compose(modules)?.provide(database)` before `build()`, and a resolver takes it as a parameter, `database: &Database`. What a module can make itself has [`#[provide]`](field-resolvers.md#what-a-module-provides-itself) where it is defined, and needs no line in `lib.rs`.

To add a module to an app, run `cortenql add module films`. It creates the crate `modules/films`, adds it to the dependencies of the app, and adds `films::module()` to `compose`. Nothing else changes.

The name of the crate identifies the module in errors and metrics.

The types exist only in the compiler. If you want to open them as a file, a `build.rs` can write it: see [Where the generated code is](schema.md#where-the-generated-code-is).

## By hand

The parts of `module!` also work alone, for example for several small modules in one crate:

```rust,ignore
{{#include ../../snippets/src/modules.rs:books}}
```

`schema!` generates the types of the files that you list. `resolvers!` collects every `#[resolver]` in the Rust module it is called in and in the Rust modules below.

## The host

```rust,ignore
{{#include ../../snippets/src/modules.rs:host}}
```

Both modules add to the same `Query`, and a client sees one schema:

```graphql
{{#include ../../snippets/requests/modules.graphql}}
```

```json
{{#include ../../snippets/requests/modules.json}}
```

Leave a module out of the list, and its fields are gone from the schema. Nothing else has to change.

`build()` checks that the parts fit: the schema follows the [rules](schema.md), every field with `@resolver` has exactly one resolver, no two modules define the same thing, and everything that resolvers [require](required-selections.md) exists. A service that starts has passed these checks.

## When types refer to each other

Often a `Film` of one team has a list of `Planet`s of another, and the other way around. Write the schemas like that. The crates in `modules` do not depend on each other, but `module!` generates the Rust types for the schemas of all of them, so the module of the films can use `schema::Planet`, as in the [Star Wars example](../examples/starwars.md). It returns a reference to a planet, and the engine asks the other module for its fields.

Only fields with `@backingData` stay in the module that declares them. If two modules need each other's types, neither can be left out: the service does not start without one of them. The [blog app](../examples/blog-app.md) is built like this.
