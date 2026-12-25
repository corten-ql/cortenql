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

A service made with `cortenql new` does not use `@defer`: its server sends one complete response. Turn it on if your clients need it.

CortenQL gives the payloads, and the server sends them. GraphQL clients expect a response of the type `multipart/mixed`, with one part for each payload. For the server of `cortenql new`, run `cargo add futures-util` and add these imports to `src/server.rs`:

```rust,ignore
{{#include ../../snippets/src/defer_http.rs:imports}}
```

Change its function `graphql` in the three places marked `new`:

```rust,ignore
{{#include ../../snippets/src/defer_http.rs:execute}}
```

Then add these two functions. A client that does not ask for `multipart/mixed` still gets one complete response.

```rust,ignore
{{#include ../../snippets/src/defer_http.rs:parts}}
```

These clients were tested with this code:

- **Apollo Client 4** needs `incrementalHandler: new GraphQL17Alpha9Handler()`, from `@apollo/client/incremental`. With `Defer20220824Handler` it asks for an older format, and gets one complete response.
- **urql 6** needs no setting.

A proxy between the server and the client can hold the response back until it is complete, and then `@defer` gains nothing. nginx does so unless it has `proxy_buffering off`, or the response has the header `X-Accel-Buffering: no`.

## Good to know

- `partial_response` is off by default. Then `@defer` has no effect, and the result is complete.
- `partial_response` needs version 0.2.0 or newer.
- Dropping the result or the stream of payloads cancels what is left of the request.
- The GraphQL specification does not have `@defer` yet. The payloads have the format of the current draft, which clients call `incrementalSpec=v0.2` and which can still change.
- The operations that a resolver runs itself with `ctx.query` cannot use `@defer`.
