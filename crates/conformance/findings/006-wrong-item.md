# 006: A wrong item of a list takes the whole list with it

Oracle: A, the specification executor. Found by `result_coercion`.

## Case

[`corpus/006-wrong-item.json`](../corpus/006-wrong-item.json). `type Query { nodes: [Node] }`, and the resolver gives the list `["1.5"]`, whose item is not an object.

| | |
| --- | --- |
| Expected | `{"nodes": [null]}` and an error at `/nodes[0]`. `CompleteValue` is applied to each item, and "if a List type wraps a nullable type and one of its items raises an error, that item is null". |
| Actual | `{"nodes": null}` and an error at `/nodes`. The good items are lost. |

The same happens for an item of an impossible type (`[Node]` with an object that is not a `Node`) and for an item of a list of lists that is not a list. A wrong scalar or enum value in a list is only an error of that item.

## Upstream

`core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/FieldResolver.kt`, `buildFieldResolutionResult`: the `checkNotNull` for lists and the type resolver throw while the cells of the outer list are created, which fails the fetch of the field. `golden/engine.jsonl` has the answer of the Kotlin engine, which is the same.

## Probable cause

Ported faithfully: `crates/engine/src/runtime/execution/field_resolver.rs`, `engine_result`, collects the cells into one `Outcome`.

## Effect on generation

`known.toml` excludes `wrong_item`: such an item is only wrong if the items are scalars or enum values. A wrong value for the whole field is still generated for every type that is checked.
