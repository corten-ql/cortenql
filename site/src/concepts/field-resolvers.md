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

What a resolver needs, such as a database or a client for another service, is a parameter after the context. `prices: &Prices` above is one of the *services* of the module, found by its type. This module is put together by hand, and gives it to its resolvers:

```rust,ignore
{{#include ../../snippets/src/fields.rs:module}}
```

Modules with `module!` get their services from the app, which gives each one once for all modules: `compose(modules)?.provide(database).build()`. There is one service of each type. If two modules need different ones, such as two databases, give each a type of its own: `struct PostsDatabase(SqlitePool)`.

If a service is missing, the app does not start, and the error names the resolver.

### What a module provides itself

Often a module can make a service without any help, and then nobody has to hand it over. Put [`#[provide]`](api:cortenql/attr.provide.html) on the struct, which is then made with `Default`, or on a function that returns the service:

```rust,ignore
{{#include ../../snippets/src/provided.rs:provide}}
```

A resolver takes it as a parameter, as before. The parameters of a function with `#[provide]` are services too, so one service can be made of others. Each is made once, when the first resolver needs it.

A service that the app gives is used in place of a provided one of the same type. That is how a test puts a fake in, and how an app passes what only it can make, such as a database connection that needs its configuration. The service does not start if the app gives something that no module needs. If a resolver takes a `&dyn Names`, the app has to give an `Arc<dyn Names>`: `let names: Arc<dyn Names> = Arc::new(Fake);`.

Things that belong to a single request, such as who is asking, are not services. They come [with the request](access-checks.md#what-a-request-carries).

### A service that has to outlive the call

`&Prices` borrows the service for as long as the resolver runs, and that is nearly always enough. If a task that the resolver starts has to keep it for longer, take `Arc<Prices>`, which shares the ownership.

## Other kinds of resolvers

| To do this | Use |
| --- | --- |
| compute a field from other fields | [`#[resolver(object = "...")]`](required-selections.md) |
| load an object by its ID | [a node resolver](nodes.md) |
| compute a field for many objects with one call | [a batch resolver](batching.md) |
