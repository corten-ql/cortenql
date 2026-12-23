# Instrumentation

Metrics, traces and logs do not belong into resolvers. The engine calls hooks around its work, and the service decides what to do with them.

## Follow resolvers

```rust,ignore
{{#include ../../snippets/src/instrumentation.rs:instrumentation}}
```

The hook gets the resolver as a function and returns another one, which can do something before and after. Others are called when a batch starts and when a resolver waits for a required field. All of them have a default that does nothing.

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
| follow a request through parsing, validation, planning and fields | `with_instrumentation`, with the trait [`Instrumentation`](api:cortenql_engine/runtime/instrumentation/trait.Instrumentation.html) |
| count and time what the engine does, with the crate `metrics` | `with_meter_registry` |
| time the fields without a resolver too | `with_metrics_for_every_field(true)` |
| write log lines of the framework | nothing: it uses the crate `log`, so any logger works |

An `Instrumentation` with data for each request makes a new value in `for_request`.

The engine writes fields that it only reads from memory straight into the response, unless somebody observes fields. `with_metrics_for_every_field` does, and so does an `Instrumentation` by default. If yours has no hooks for objects, fields or data fetchers, return `false` from `observes_fields`, which makes large responses several times faster.

> [!NOTE]
> These traits are in `cortenql::engine` and not in the prelude. They follow the engine closely, so expect them to change with it.
