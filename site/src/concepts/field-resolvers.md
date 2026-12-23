# Field resolvers

A field resolver computes the value of one field. The field has `@resolver` in the schema:

```graphql
{{#include ../../snippets/schemas/fields.graphqls}}
```

The resolver is an async function with `#[resolver]`. Its first parameter names the field that it is for:

```rust,ignore
{{#include ../../snippets/src/fields.rs:resolver}}
```

- `FieldContext` has what belongs to this call. `ctx.arguments()` reads the arguments, with their defaults from the schema.
- `FieldResult<query::Price>` is a `Result` with the type of the field. `price` can be null, so here it is `Result<Option<i32>>`.
- The name of the function is up to you. You see it in [logs and metrics](instrumentation.md).
- An `Err` fails this field and not the request. See [Errors](errors.md).

```graphql
{{#include ../../snippets/requests/fields.graphql}}
```

```json
{{#include ../../snippets/requests/fields.json}}
```

## What resolvers share

What a resolver needs, such as a database or a client for another service, is a parameter after the context. `prices: &Prices` above is one of the *services* of the module, found by its type. The app gives it to the module once, and all resolvers share it:

```rust,ignore
{{#include ../../snippets/src/fields.rs:module}}
```

A module has one service of each type. Two tenants can each have their own. If a service is missing, `tenant_module!` fails and names the resolver.

### What a module provides itself

Here the app gives the prices to the module. Often a module can make a service without any help, and then nobody has to hand it over. Put [`#[provide]`](api:cortenql/attr.provide.html) on the struct, which is then made with `Default`, or on a function that returns the service:

```rust,ignore
#[provide]
#[derive(Default)]
struct Discounts(HashMap<String, i32>);

#[provide]
fn prices(discounts: Arc<Discounts>) -> Prices {
    // ...
}
```

A resolver takes it as a parameter, as before. The parameters of a function with `#[provide]` are services too, so one service can be made of others. Each is made once, when the first resolver needs it.

A service that the app gives is used in place of a provided one of the same type. That is how a test puts a fake in, and how an app passes what only it can make, such as a database connection that needs its configuration.

Things that belong to a single request, such as who is asking, are not services. They come [with the request](access-checks.md#what-a-request-carries).

### A service that has to outlive the call

`&Prices` borrows the service for as long as the resolver runs, and that is nearly always enough. If a task that the resolver starts has to keep it for longer, take `Arc<Prices>`, which shares the ownership.

### Without a function

`#[resolver]` also goes on an `impl` of [`FieldResolver`](api:cortenql/prelude/trait.FieldResolver.html) for a struct of your own, and the function is a short way to write that. It is there for a resolver that has to [put its requirements together at runtime](required-selections.md#requirements-built-at-runtime).

## Other kinds of resolvers

| To do this | Use |
| --- | --- |
| compute a field from other fields | [`#[resolver(object = "...")]`](required-selections.md) |
| load an object by its ID | [a node resolver](nodes.md) |
| compute a field for many objects with one call | [a batch resolver](batching.md) |
