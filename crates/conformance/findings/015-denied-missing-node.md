# 015: The whole response is lost if access is denied to a node that cannot be loaded

Oracle: A, the specification executor. Found by `viaduct` in `tests/viaduct.rs`.

## Case

[`corpus/015-denied-missing-node.json`](../corpus/015-denied-missing-node.json). `{ l { s } c { id } }`, where `c` gives a node whose resolver fails, and the checker of its type denies access. `l` takes longer than both.

| | |
| --- | --- |
| Expected | `{"l": null, "c": null}` and an error at `/c`. |
| Actual | `{"data": null}` without any error. |

It depends on time. If the resolver of the node takes longer than `l`, the response is the expected one.

## Upstream

`core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/FieldCompleter.kt`, `combineValues`: `surfaceOrSuppress` asks `oer.isResolvedToNull()`, which throws if the loading has failed. If it has failed before, the call is not inside a deferred value, so the exception leaves the completion of the field and of all objects around it. By reading, upstream has the same mistake; this was not run on the JVM, so the response that its clients get is not known.

## Probable cause

Ported faithfully: `crates/engine/src/runtime/execution/field_completer.rs`, `checked_result`, `object.is_resolved_to_null()?`.

## Effect on generation

`known.toml` excludes `checked_missing_node`: if a checker can be applied to objects of a node type, or to a field that can give them, all nodes of the type can be loaded.
