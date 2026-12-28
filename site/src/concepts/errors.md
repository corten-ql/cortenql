# Errors

A resolver that fails does not fail the request. Its field becomes null, the response has an entry in `errors`, and all other fields arrive as usual.

```graphql
{{#include ../../snippets/schemas/errors.graphqls}}
```

Every fallible call returns a `Result` with a `Throwable`. For many errors, a message is enough:

```rust,ignore
{{#include ../../snippets/src/errors.rs:message}}
```

```graphql
{{#include ../../snippets/requests/errors.graphql}}
```

```json
{{#include ../../snippets/requests/errors.json}}
```

A panic in a resolver is caught and only fails its field.

An error of another library needs nothing more than `?`. Here `parse` fails if the text is not a number, and the same works for a query to a database:

```rust,ignore
{{#include ../../snippets/src/errors.rs:library}}
```

Clients do not read the text of such an error, because it can have the name of a table or of a server. They get `The field could not be loaded.`, and the log has the rest. The same holds for a panic, and for your own error types. Clients read only what you wrote for them, with `Throwable::message` or `Throwable::for_clients`.

A client is whoever sends the query, so also somebody who looks at the network traffic of your page. While you develop, you want to read the reason in the response. Turn that on with `with_error_details`, but not in production:

```rust,ignore
let builder = CortenQL::builder().with_error_details(cfg!(debug_assertions));
```

`cfg!(debug_assertions)` is true for `cargo run` and false for `cargo run --release`. The response then has the type of the error, its message and its causes. The log always has them, with the path of the field and the name of the operation.

`?` works for every type that implements Rust's `std::error::Error`. The error type of the crate `anyhow` and `Box<dyn Error>` do not, so turn them into a message with `.map_err(|error| Throwable::message(error.to_string()))`.

## Null where null is not allowed

`price` is an `Int!`, so it cannot be null. GraphQL's rule is that the null moves up to the closest field that can be, here the whole book:

```graphql
{{#include ../../snippets/requests/errors-non-null.graphql}}
```

```json
{{#include ../../snippets/requests/errors-non-null.json}}
```

Keep that in mind when you write a schema. `!` on a field that depends on another system makes a small failure large.

## Errors made for clients

With a `FieldError`, the `extensions` can have more, such as a code for programs:

```rust,ignore
{{#include ../../snippets/src/errors.rs:field_error}}
```

```json
{{#include ../../snippets/requests/errors-field.json}}
```

A function that makes such an error saves the repetition, as in [`errors/src/lib.rs`](repo:examples/blog-app/errors/src/lib.rs) of the blog app.

## Errors with a type

If code has to tell errors apart, give them a type of their own. Any type that implements `std::error::Error` will do. `for_clients` says that clients may read the message:

```rust,ignore
{{#include ../../snippets/src/errors.rs:exception}}
```

## What clients see

An error builder decides for all resolvers in one place what a client gets:

```rust,ignore
{{#include ../../snippets/src/errors.rs:builder}}
```

```json
{{#include ../../snippets/requests/errors-codes.json}}
```

The original error, also one that clients cannot read, goes to the [error reporter](instrumentation.md#get-every-failure).

If the engine itself makes a mistake, clients only see `Internal error`. The log has the details, and the line of the code. Please [report it](https://github.com/corten-ql/cortenql/issues).

## Errors that stop more

- A document that is not valid is not executed at all. The response has `errors` and no `data`, not even `"data": null`. The same holds for variables that do not fit, and for a subscription whose only field is left out with `@skip` or `@include`. `is_data_present()` of the result tells you which one it is.
- A mistake in the schema or in the resolvers stops `build()`, so the service does not start.
- `execute` itself returns `Err` only if the engine failed. Invalid requests and failed resolvers are part of the result.
