# Instrumentation

Metrics, traces and logs do not belong into resolvers. The engine calls hooks around its work, and the service decides what to do with them.

## Follow resolvers

```rust,ignore
{{#include ../../snippets/src/instrumentation.rs:instrumentation}}
```

`around_resolver` gets the call of the resolver, which starts when it is awaited. The hook returns the call that is made instead, so it can do something before and after, or change the result.

## Get every failure

```rust,ignore
{{#include ../../snippets/src/instrumentation.rs:service}}
```

The error reporter is called for each failed resolver, with the original error and where it happened. Use it for logs and alerts. What the client sees is [another matter](errors.md#what-clients-see).

This is the log after a request for both fields, one of which fails, sorted by text:

```json
{{#include ../../snippets/requests/instrumentation-log.json}}
```

## Other hooks

| To do this | Method of the builder |
| --- | --- |
| follow a request and its operation | `with_instrumentation`, with the trait [`Instrumentation`](api:cortenql_engine/runtime/instrumentation/trait.Instrumentation.html) |
| count and time what the engine does, with the crate `metrics` | `with_meter_registry` |
| write log lines of the framework | nothing: it uses the crate `log`, so any logger works |

An `Instrumentation` with data for each request makes a new value in `for_request`.

Fields without a resolver have no hook. The engine writes them straight into the response, and a hook for each of them would make large responses several times slower.

> [!NOTE]
> This trait is in `cortenql::engine` and not in the prelude. It follows the engine closely, so expect it to change.
