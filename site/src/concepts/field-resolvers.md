# Field resolvers

A field resolver computes the value of one field. The field has `@resolver` in the schema:

```graphql
{{#include ../../snippets/schemas/fields.graphqls}}
```

The resolver is a type that implements `FieldResolver` for the marker of the field:

```rust,ignore
{{#include ../../snippets/src/fields.rs:resolver}}
```

- `FieldContext` has what belongs to this call. `ctx.arguments()` reads the arguments, with their defaults from the schema.
- The result has the type of the field. `price` can be null, so it is an `Option`.
- An `Err` fails this field and not the request. See [Errors](errors.md).

```graphql
{{#include ../../snippets/requests/fields.graphql}}
```

```json
{{#include ../../snippets/requests/fields.json}}
```

## What resolvers share

A resolver is an ordinary value that lives as long as the service. What it needs, such as a database or a client for another service, is a field of it. `#[inject(prices)]`, below `#[resolver]`, fills the field `prices` from the *services* of the module, by its type:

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

`#[inject(prices)]` finds it by its type, as before. The parameters of a function are services too, so one service can be made of others. Each is made once, when the first resolver needs it.

A service that the app gives is used in place of a provided one of the same type. That is how a test puts a fake in, and how an app passes what only it can make, such as a database connection that needs its configuration.

Things that belong to a single request, such as who is asking, are not services. They come [with the request](access-checks.md#what-a-request-carries).

## Other kinds of resolvers

| To do this | Use |
| --- | --- |
| compute a field from other fields | [`#[resolver(object = "...")]`](required-selections.md) |
| load an object by its ID | [a node resolver](nodes.md) |
| compute a field for many objects with one call | [a batch resolver](batching.md) |
