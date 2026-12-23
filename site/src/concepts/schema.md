# The schema

In CortenQL the schema comes first. You write it in GraphQL's own language, in files that end with `.graphqls`, and the Rust types are generated from it.

```graphql
{{#include ../../snippets/schemas/schema.graphqls}}
```

Three things are particular to CortenQL:

- `Query` and `Mutation` exist already, so a schema *extends* them. That is what lets several teams add fields to them.
- `@resolver` marks a field that has code. A field without it, such as `title`, is plain data: the resolver that makes the `Book` sets it.
- Directives such as `@resolver` and `@scope`, the interface `Node`, `PageInfo` and some scalars are added for you. Do not define them.

## Generate the types

```rust,ignore
{{#include ../../snippets/getting-started/main.rs:module}}
```

[`module!`](api:cortenql/macro.module.html) goes into `lib.rs` or `main.rs`, once. It reads every `.graphqls` file in the folder `schema` next to the `Cargo.toml`, and puts the types into `crate::schema`. There is no list of files. Several schemas in one crate need [the parts of `module!`](tenants.md#by-hand).

This is what the schema above becomes:

| In the schema | In Rust |
| --- | --- |
| `type Book` | `Book`, with a method for each field, and `Book::builder(&ctx)` |
| `enum Format` | an enum with `Format::Hardcover` and `Format::Paperback` |
| `input BookFilter` | `BookFilter`, with a method for each field |
| the field `Query.books` | `query::Books`, a *marker* that stands for the field |
| the arguments of `Query.books` | `QueryBooksArguments`, with a method for each argument |
| `String!` and `String` | `String` and `Option<String>` |

## Use them

```rust,ignore
{{#include ../../snippets/src/schema.rs:resolver}}
```

Methods that read a value return a `Result`, which is why there are so many `?`. A builder keeps the first mistake and reports it from `build()`.

```graphql
{{#include ../../snippets/requests/schema.graphql}}
```

```json
{{#include ../../snippets/requests/schema.json}}
```

## When something is wrong

A schema that is not valid is a compile error with the name of the file. So is a resolver for a marker that does not exist or with the wrong type. Change the schema and the compiler shows you which resolvers have to follow.

## Where the generated code is

`module!` makes the types inside the compiler. An editor completes them, but there is no file to open. To get one, add `cortenql` to the `[build-dependencies]` as well, and a `build.rs` next to the `Cargo.toml` whose `main` function calls `cortenql::build();`. The types are then in `schema.rs`, in a folder below `target/`.
