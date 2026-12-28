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

A panic in a resolver is caught and treated the same way.

An error of another library needs nothing more than `?`. Here `parse` fails if the text is not a number, and the same works for a query to a database:

```rust,ignore
{{#include ../../snippets/src/errors.rs:library}}
```

This works for every type that implements Rust's `std::error::Error`. The error type of the crate `anyhow` and `Box<dyn Error>` do not, so turn them into a message with `.map_err(|error| Throwable::message(error.to_string()))`.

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

By default clients read the name of the error type and its message, as above. With a `FieldError` the message is exactly yours, and `extensions` can have more, such as a code for programs:

```rust,ignore
{{#include ../../snippets/src/errors.rs:field_error}}
```

```json
{{#include ../../snippets/requests/errors-field.json}}
```

A function that makes such an error saves the repetition, as in [`errors/src/lib.rs`](repo:examples/blog-app/errors/src/lib.rs) of the blog app.

## Errors with a type

If code has to tell errors apart, give them a type of their own. Any type that implements `std::error::Error` will do:

```rust,ignore
{{#include ../../snippets/src/errors.rs:exception}}
```

## What clients see

The default shows more than some services want. An error builder decides for all resolvers in one place what a client gets:

```rust,ignore
{{#include ../../snippets/src/errors.rs:builder}}
```

```json
{{#include ../../snippets/requests/errors-codes.json}}
```

Logs still have the original error, through the [error reporter](instrumentation.md#get-every-failure).

If the engine itself makes a mistake, clients only see `Internal error`. The log has the details, and the line of the code. Please [report it](https://github.com/corten-ql/cortenql/issues).

## Errors that stop more

- A document that is not valid is not executed at all. The response has `errors` and no `data`, not even `"data": null`. The same holds for variables that do not fit, and for a subscription whose only field is left out with `@skip` or `@include`. `is_data_present()` of the result tells you which one it is.
- A mistake in the schema or in the resolvers stops `build()`, so the service does not start.
- `execute` itself returns `Err` only if the engine failed. Invalid requests and failed resolvers are part of the result.
