# `@defer`

A client can mark a part of a query that may arrive later. It gets the rest at once, and does not wait for the slowest field.

```graphql
{{#include ../../snippets/requests/defer.graphql}}
```

Resolvers do not change. What changes is the input: `partial_response(true)` allows a result whose parts come later, and `into_payloads` gives them one by one.

```rust,ignore
{{#include ../../snippets/src/defer.rs:execute}}
```

These are the payloads of the query above, in a list:

```json
{{#include ../../snippets/requests/defer.json}}
```

The first has the data that did not wait and announces what is `pending`. The later ones bring the missing fields, each with the `id` it belongs to, and `hasNext` says when to stop. If a deferred field fails, its error comes in its own payload.

## Over HTTP

CortenQL gives the payloads, and the server decides how to send them. A service made with `cortenql new` has [such a server](repo:crates/cli/templates/app/server.rs.txt), which you can change or copy. It does this:

- It turns `partial_response` on only if the header `Accept` of the request has `multipart/mixed`. Any other client gets one complete JSON object.
- If the result `is_partial()`, it answers with the type `multipart/mixed` and sends each payload as a part of the response, as soon as it is ready.
- It sends the line that ends a part together with the part. A client knows only then that the part is complete.

These clients were tested with it:

- **Apollo Client 4** needs `incrementalHandler: new GraphQL17Alpha9Handler()`, from `@apollo/client/incremental`. With `Defer20220824Handler` it asks for an older format, and gets one complete response.
- **urql 6** needs no setting.

A proxy between the server and the client can hold the response back until it is complete, and then `@defer` gains nothing. nginx does so unless it has `proxy_buffering off`, or the response has the header `X-Accel-Buffering: no`.

## Good to know

- `partial_response` is off by default. Then `@defer` has no effect, and the result is complete.
- `partial_response` came after version 0.1.0.
- Dropping the result or the stream of payloads cancels what is left of the request.
- The GraphQL specification does not have `@defer` yet. The payloads have the format of the current draft, which clients call `incrementalSpec=v0.2` and which can still change.
- The operations that a resolver runs itself with `ctx.query` cannot use `@defer`.
