# Required selections

A resolver can say which other fields it needs. The engine resolves them first and then calls the resolver. This is the central idea of CortenQL, and of Viaduct before it: code of one team uses data of another through the schema, without calling its code.

Here, `label` is made from the title and the author:

```graphql
{{#include ../../snippets/schemas/requirements.graphqls}}
```

```rust,ignore
{{#include ../../snippets/src/requirements.rs:resolver}}
```

`object` is a selection on the object that has the field, written like a GraphQL query, and `ctx.object_value()` gives the object with these fields. `query` selects from `Query` instead, for `ctx.query_value()`. A resolver can have both.

```graphql
{{#include ../../snippets/requests/requirements.graphql}}
```

```json
{{#include ../../snippets/requests/requirements.json}}
```

The client did not ask for the title or the author, and does not get them.

## What this gives you

- **It does not matter who resolves a field.** `country` has a resolver of its own. It could belong to another tenant, and `label` would not change.
- **Nothing runs twice.** If the client also selects `title`, or three resolvers require it, each object resolves it once.
- **Mistakes are found early.** A selection that does not fit the schema, or a circle of resolvers that wait for each other, stops the service when it starts.

Only fields that are required can be read. Reading another one is an error, also if the client happens to select it, so a resolver cannot work by accident. That is why there are two ways to read a field: `title_or_throw()` fails if the field failed, and `title()` gives `None` in its place.

## Variables

Required selections can have variables. Here `$withCountry` has the value of the argument `withCountry`, so the country is only resolved if the label needs it. The value can also come from another required field, with `object_field("author.name")` or `query_field("...")` in place of `argument("...")`. A function can compute values from the arguments as well: see [`variables.rs`](repo:examples/tutorials/src/variables.rs) in the tutorials, and [`#[resolver]`](api:cortenql/attr.resolver.html) for everything that the attribute takes.

## Fragments that resolvers share

If several resolvers of a module need the same fields, the fields can have a name. Put a GraphQL fragment into a constant with [`#[fragment]`](api:cortenql/attr.fragment.html), in any file of the module, and spread it where it is needed:

```rust,ignore
#[fragment]
const BOOK_CREDITS: &str = "fragment BookCredits on Book { title author { name } }";

#[resolver(object = "...BookCredits")]
async fn label(ctx: FieldContext<book::Label>) -> FieldResult<book::Label> {
    // ...
}
```

The module finds the constant by itself, so there is no list of fragments to keep up to date. The queries that a resolver runs with `ctx.query` can spread the fragment as well.

A fragment is known to the module it is written in, and not to others. A syntax mistake in it is a compile error. A field that the type does not have stops the service when it starts, as for any required selection.

## Requirements built at runtime

The attribute takes only fixed text. If a resolver has to put its requirements together when the service starts, it is a struct with an `impl` of `FieldResolver` in place of a function. There it implements the method `requires`, which takes the place of `object` and `query` and returns [`Requirements`](api:cortenql/prelude/struct.Requirements.html).
