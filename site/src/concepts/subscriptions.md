# Subscriptions

A client can ask to be told when something happens. It sends one operation, and gets a result for each event until it leaves or the events end.

```graphql
{{#include ../../snippets/requests/subscriptions.graphql}}
```

After two copies are sold, the client has these two results:

```json
{{#include ../../snippets/requests/subscriptions.json}}
```

## Write one

A subscription is a field of `Subscription` with `@resolver`:

```graphql
{{#include ../../snippets/subscriptions/schema/books.graphqls}}
```

Its resolver returns a stream in place of a value. The stream has one item for each event, of the type that the field has in the schema.

```rust,ignore
{{#include ../../snippets/subscriptions/src/lib.rs:subscription}}
```

This one refers to the book by its ID, and the engine loads the book anew for each event, with the resolver of [the node](nodes.md). An event can also be a whole object from a builder, or a plain value.

Where the events come from is up to you. Within one process, a channel of tokio does it:

```rust,ignore
{{#include ../../snippets/subscriptions/src/lib.rs:source}}
```

With several servers, each only hears of its own events. Something that all of them listen to takes the place of the channel then, such as Redis or `LISTEN` of Postgres.

## Send the events

CortenQL gives the results, and the server decides how to send them. With `partial_response(true)` on the input, the result of [`execute`](api:cortenql/struct.CortenQL.html#method.execute) says that it `is_subscription()`, and `into_payloads()` is a stream with a complete result for each event. Without it, a subscription is an error, because the client expects one result.

The usual way is server-sent events, which are plain HTTP. A service made with `cortenql new` does not send any: its server gives one complete response. To turn them on, run `cargo add futures-util` and add these imports to `src/server.rs`:

```rust,ignore
{{#include ../../snippets/src/subscriptions_http.rs:imports}}
```

Change its function `graphql` in the places marked `new`:

```rust,ignore
{{#include ../../snippets/src/subscriptions_http.rs:execute}}
```

Then add this function:

```rust,ignore
{{#include ../../snippets/src/subscriptions_http.rs:events}}
```

These clients were tested with it:

- **graphql-sse 2.6** and **GraphiQL**, as this framework sets it up, need no setting.
- **urql 6** needs `fetchSubscriptions: true`.
- **Apollo Client 4** needs a link that calls `subscribe` of a `graphql-sse` client.

If your server waits for its responses when it shuts down, end the subscriptions first, as they have no end of their own. Leave out the event `complete` then, and the clients connect again.

## Good to know

- Subscriptions need version 0.2.0 or newer.
- Each event is executed like a request of its own. It sees new data, and the [access checks](access-checks.md) run again. If the check of the subscription field refuses an event, the subscription ends. If another check refuses, only its field is null.
- What the request carried stays as it was when the client connected, such as who is signed in. If a login can end, end the stream with it.
- An event that is an `Err` is the last one: the client gets the error, and the stream ends.
- The next event is taken when the client got the one before. If events come faster than that, the source has to say what happens. The one above ends the stream of a client that is more than 16 events behind.
- `ctx.query` works until the resolver returns its stream, and not in the stream. A subscription also cannot have [required selections](required-selections.md).
