# Instrumentation

Metrics, traces and logs do not belong into resolvers. The engine calls code of the service around its work, in places that are called hooks.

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

## Follow requests and operations

[`Instrumentation`](api:cortenql_engine/runtime/instrumentation/trait.Instrumentation.html) has three hooks, which work the same way:

| Hook | What it can do |
| --- | --- |
| `around_request` | follow a request from its text to its result, and change the input or the result |
| `around_operation` | follow the query, mutation or subscription, with its name. Not called if the request is invalid |
| `around_resolver` | follow each call of a resolver, and change what it returns |

To keep data for each request, return a new value from `for_request`. To use several instrumentations, combine them with `ChainedInstrumentation`.

Fields without a resolver have no hook. The engine writes them straight into the response, and a hook for each of them would make large responses several times slower.

## Metrics and logs

`with_metrics_recorder` counts and times what the engine does, with the crate `metrics`: each request, each operation, and the resolver of each field. For the log lines of the framework there is nothing to set up. It uses the crate `log`, so any logger works.

> [!NOTE]
> This trait is in `cortenql::engine` and not in the prelude. It follows the engine closely, so expect it to change.
