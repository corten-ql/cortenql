# 037: A batch resolver may not be called for an object that is denied

Oracle: D, the Kotlin engine. Found by `tests/jvm_golden.rs` with the generated cases `viaduct-54` and `selective-54`. It is on purpose.

## Case

`Query.b` refers to a node of the type `B`, and the access check of `B` denies it. The client asks for `b { m }`, and the resolver of `B.m` is a batch resolver with required fields.

| | |
| --- | --- |
| The Kotlin engine | Calls the resolver of `B.m`, although nobody gets its value. |
| CortenQL | The request can be over before `B.m` joins a batch, so its resolver is not called. |

The response is the same: `b` is denied, with the same errors.

## Why

A batch waits for the required fields of all its items. In the Kotlin engine, an item joins a batch before its object is there. If the access check of that object, or the resolver of its node, needs another item of the same batch, the request never ends. Here an item joins once its object is there (`wait_for_object` in `crates/engine/src/runtime/resolvers/loaders.rs`).

## Effect on generation

Nothing is left out. The model takes a call whose result nobody sees for optional.
