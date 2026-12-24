# 014: The error of a required field is lost if its key is the one of the field that requires it

Oracle: A, the specification executor. Found by `checkers` in `tests/cortenql.rs`.

## Case

[`corpus/014-same-key.json`](../corpus/014-same-key.json). The resolver of `x` requires `x1: a`, and the resolver of `a` fails. The client asks for `{ a1 { x1: x } }`, so both fields are at `/a1/x1`.

| | |
| --- | --- |
| Expected | `x1` is null with the error of `a`. This is what the client gets for `{ a1 { x2: x } }`. |
| Upstream, and CortenQL before | `x1` is null with the error "FieldFetchingException should not be recursively applied for the same field". |

Clients choose their aliases freely, so any of them can meet this. The data is right, but the cause is hidden from the client and from the logs.

## Upstream

`core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/exceptions/FieldFetchingException.kt`: `require(cause !is FieldFetchingException || this.path != cause.path)` takes fields with the same path for the same field. `golden/engine.jsonl` has the answer of the Kotlin engine, which is the same.

## Fixed

`FieldFetchingException::wrap` in `crates/engine/src/runtime/exceptions.rs` keeps a failure that has the same path already. The same happened if a resolver passed on the failure of its own `ctx.query`. `known.toml` only lists it because the Kotlin engine answers differently, and the generators make such cases now.
