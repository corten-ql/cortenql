# 015: The whole response is lost if access is denied to a node that cannot be loaded

Oracle: A, the specification executor. Found by `viaduct` in `tests/cortenql.rs`.

## Case

[`corpus/015-denied-missing-node.json`](../corpus/015-denied-missing-node.json). `{ l { s } c { id } }`, where `c` gives a node whose resolver fails, and the checker of its type denies access. `l` takes longer than both.

| | |
| --- | --- |
| Expected | `{"l": null, "c": null}` and an error at `/c`. |
| Actual | `{"data": null}` without any error. |

[`corpus/015-denied-reference.json`](../corpus/015-denied-reference.json) has the same without a node: a resolver gives a reference to a root field, and the checker of the type denies access. The check is part of loading the reference, so that fails, and then the field is checked too.

It depends on time. If the resolver of the node takes longer than `l`, the response is the expected one.

## Upstream

The Kotlin engine gives the expected response for both cases, also when the resolvers wait as in the case, see `golden/engine.jsonl`. So this is a mistake of the port.

## Probable cause

`crates/engine/src/runtime/execution/field_completer.rs`, `checked_result`: `object.is_resolved_to_null()?` fails if the loading has failed. That failure leaves the completion of the field and of all objects around it, instead of becoming the result of the field.

`combineValues` in `FieldCompleter.kt` reads the same, so the difference must be in what is around it. It was not found.

## Effect on generation

`known.toml` excludes `checked_missing_node`: if a checker can be applied to objects of a node type, or to a field that can give them, all nodes of the type can be loaded. If resolvers give references, checkers of types let resolvers read.

## Fixed

The cause was the probable one. In `FieldCompleter.kt` the check is still pending at this point, and `Value.thenCompose` makes what its block throws the failure of the field. In the port the check and the loading can both be done already. The block then runs at once, and its `Err` went past the field. `checked_result` now returns it as the failure of the field in both cases. Nothing is excluded any more.
