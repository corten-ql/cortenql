# Access checks

## What a request carries

The service can attach a value to each request, such as the user that the HTTP server found in a token:

```rust,ignore
{{#include ../../snippets/src/access.rs:request}}
```

Resolvers get it with `request_context`, by its type. For a single field, that is all you need:

```rust,ignore
{{#include ../../snippets/src/access.rs:in_resolver}}
```

## Checks of a module

A check in a resolver is only there if somebody wrote it into the resolver. An access check stands next to it, and the service finds it by itself, as it finds a resolver:

```rust,ignore
{{#include ../../snippets/src/access.rs:access_check}}
```

`FieldCheckContext<mutation::OrderBooks>` says which field it guards. `Ok(())` allows access, and an error denies it. The check can have [services](field-resolvers.md#what-resolvers-share) as parameters, as a resolver can. The field needs no resolver.

A module can only guard the fields in its own schema files, and the compiler says so for any other. If a field has several checks, all of them must allow access.

## Checks of the app

The app can guard the fields of all its modules. Take the field `purchasePrice`:

```graphql
{{#include ../../snippets/schemas/access.graphqls}}
```

`AccessChecks` guards fields wherever they appear and whoever resolved them. It takes the marker of a field and a function that allows access with `Ok`, or denies it with the error that the client gets:

```rust,ignore
{{#include ../../snippets/src/access.rs:checks}}
```

A check on a field of an interface guards the field in every type that implements the interface. `with_checker_executor_factory` can be called several times. If the module has a check for the field as well, both must allow access.

The same request, from a customer and from staff:

```graphql
{{#include ../../snippets/requests/access.graphql}}
```

```json
{{#include ../../snippets/requests/access.json}}
```

```json
{{#include ../../snippets/requests/access-staff.json}}
```

A field that is denied to the client is also denied to a resolver that [requires](required-selections.md) it. A denied mutation does not run. The resolver of any other field can run, but the client does not get its value. If it fails, the client only gets the error of the check, and the failure goes to the [error reporter](instrumentation.md#get-every-failure).

The [blog app](../examples/blog-app.md) guards mutations and emails like this.

## Checks for objects

A check with a `TypeCheckContext` guards every object of a type, wherever it appears. With `object`, the check names the fields that it needs, as a resolver [does](required-selections.md):

```rust,ignore
{{#include ../../snippets/src/access.rs:type_check}}
```

The engine resolves these fields first, whether or not the client selects them, and their own checks do not apply. A `FieldCheckContext` can require fields of its object in the same way, except for a mutation or a subscription: reading their object would run them.

If a check cannot read a value that it requires, access is denied with an error. That is so if a resolver left the field out of its object, if the field failed, or if it is null and its type does not allow that. A null that a resolver has set is a value, and the check decides what it means.

For checks that the framework has no function for, there is the engine's own trait [`CheckerExecutorFactory`](api:cortenql_engine/api/checker_executor/trait.CheckerExecutorFactory.html). It takes much more code, and it is not part of the prelude.

## Or leave it out of the schema

If a client should not even know about a field, use [scopes](scopes.md). Scopes are about kinds of clients and are fixed when the service starts. Checks decide for each request.
