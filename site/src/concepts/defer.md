# `@defer`

A client can mark a part of a query that may arrive later. It gets the rest at once, and does not wait for the slowest field.

```graphql
{{#include ../../snippets/requests/defer.graphql}}
```

Resolvers do not change. What changes is how the service executes the request: `reactive_execute` gives a stream of payloads in place of one result.

```rust,ignore
{{#include ../../snippets/src/defer.rs:execute}}
```

These are the payloads of the query above, in a list:

```json
{{#include ../../snippets/requests/defer.json}}
```

The first has the data that did not wait and announces what is `pending`. The later ones bring the missing fields, each with the `id` it belongs to, and `hasNext` says when to stop. If a deferred field fails, its error comes in its own payload.

## Good to know

- With `execute`, `@defer` has no effect: the client gets one complete result.
- Nothing runs before the stream is polled, and dropping the stream cancels the request.
- The examples have no server that sends the payloads over HTTP. GraphQL clients usually expect them as `multipart/mixed`.
- The operations that a resolver runs itself with `ctx.query` cannot use `@defer`.
