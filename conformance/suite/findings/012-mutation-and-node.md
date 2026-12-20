# 012: The next field of a mutation does not wait for a node of which nothing is needed

Oracle: A, the order of calls. Found by `checkers` in `tests/cortenql.rs`.

## Case

[`corpus/012-mutation-and-node.json`](../corpus/012-mutation-and-node.json). `mutation { q0 { i00 } q2 }`, where `q0` gives a reference to a node, and `i00` has its own resolver.

| | |
| --- | --- |
| Expected | `q2` starts when everything of `q0` has finished, as the specification says for mutations. |
| Actual | `q2` starts when `i00` has finished, while the resolver of the node still runs. |

If a selected field needs the data of the node, `q2` does wait. The same holds for required selections: if a resolver fails because of one of them, the next field does not wait for the others. It does not wait for the checker of a field below `q0` either.

## Upstream

`core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/FieldResolver.kt`, `lazyObjectEngineResult`: it starts the loading of the node and returns at once, and nothing in the barrier of the field waits for it. By reading, upstream behaves the same; this was not run on the JVM.

## Probable cause

Ported faithfully: `crates/engine/src/runtime/execution/field_resolver.rs`.

## Effect on the checks

`check_order_of_mutation` in `normalize.rs` does not count checkers and the resolvers of nodes and of required selections as running. All others count. Since the check allows it, the case passes, and the finding is not in `known.toml`.
