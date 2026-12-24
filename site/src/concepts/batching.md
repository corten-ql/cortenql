# Batching

A list of 100 books whose stock is looked up one by one makes 100 calls to a database. A *batch resolver* gets all 100 at once. Nodes and fields can both be batched, with `isBatching: true`:

```graphql
{{#include ../../snippets/schemas/batching.graphqls}}
```

## Nodes

```rust,ignore
{{#include ../../snippets/src/batching.rs:node}}
```

## Fields

```rust,ignore
{{#include ../../snippets/src/batching.rs:field}}
```

`BatchNodeContext<Book>` is a list with the context of each book, and `BatchFieldContext` is the same for a field. The names of the results match: `BatchNodeResult<Book>` has one result for each context.

Three helpers are there so that you do not have to build that list yourself:

- `contexts.resolve_with(values, |ctx, value| ..)` goes through the contexts together with a list of values in the same order, such as what the database returned. It fails if there are more or fewer values than contexts.
- `contexts.resolve_each(|ctx| ..)` does the same without values. It fits if you look each object up in a map.
- `contexts.object_values().await?` has the [required fields](required-selections.md) of each object.

An `Err` from the closure fails one object. An `Err` from the function, such as from a `?` outside of the closure, fails all of them.

## What happens

```graphql
{{#include ../../snippets/requests/batching.graphql}}
```

```json
{{#include ../../snippets/requests/batching.json}}
```

The database of the snippet writes down its calls. For this request with three books, one of them twice, it got these two:

```json
{{#include ../../snippets/requests/batching-calls.json}}
```

There is nothing to configure. The engine collects the calls of the same resolver that start together, also if they come from different parts of the request. A node that is asked for twice is loaded once. A batch of a field has one context for each place the field is selected, so a book that is in the list twice is there twice as well.

## Fetch only what is needed

With `isSelective: true` a resolver can also see what is selected, and leave out expensive fields that nobody asked for. [`batching.rs`](repo:examples/tutorials/src/batching.rs) in the tutorials combines both.

The resolver also sees the fields that nobody selected but that others need, such as those that the resolver or the access check of a field below it requires. So it is enough to return what `ctx.selections()` contains.

An object has one value for each field. If a field with arguments is needed twice with different ones, as in `price(currency: EUR)` for the client and `price(currency: USD)` for a resolver, the second is an error. So is one whose argument is the value of another field, because that is not known when the resolver is called. Give such a field a resolver of its own, which is called once for each argument.
