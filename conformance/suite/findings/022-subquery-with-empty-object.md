# 022: A subquery never ends if everything below one of its objects is skipped

Oracle: A, the specification executor, and the bound on virtual time. Found by `viaduct` in `tests/cortenql.rs`.

## Case

[`corpus/022-subquery-with-empty-object.json`](../corpus/022-subquery-with-empty-object.json). A mutation resolver asks for `allCharacters { formattedDescription @skip(if: true) } __typename` with `Context.query`.

| | |
| --- | --- |
| Expected | The resolver gets `allCharacters`, here null, and the mutation gives its result. |
| Actual | The resolver waits without end, and so does the request. Nothing will ever wake it. |

The condition can be a variable, so whether a resolver hangs can depend on its arguments. If the object is the only selection of the subquery, it fails with `Failed to build QueryPlan for subquery execution` instead.

## Upstream

`core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/ExecutionSelectionSet.kt`, `toSelectionSet(retainEmptyCompositeFields = false)`: an object without selections is left out of what is planned, so it is never fetched. `SyncEngineObjectDataFactory.resolve` then reads by the original selections, which still have it, and awaits a value that nobody computes. The Kotlin engine hangs as well, see `golden/engine.jsonl`.

## Probable cause

Ported faithfully: `crates/engine/src/runtime/select/execution_selection_set.rs`, `to_selection_set`, together with `crates/engine/src/wiring/engine_impl.rs`, `resolve_selections`.

## Effect on generation

Nothing is left out any more.

## Fixed, as a difference on purpose

The plan of a subquery is made from `EngineSelectionSet::to_executable_selection_set`, which keeps such an object with `__typename`. It also works if the object is the only selection. The Kotlin engine still hangs, so `known.toml` lists the recorded answer as different. `docs/differences-from-upstream.md` has it too.
