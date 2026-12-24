# 017: After a selective resolver runs again, resolvers of sibling items run that nothing needs

Oracle: A, the specification executor. Found by `selective` in `tests/cortenql.rs`.

## Case

[`corpus/017-selective-list-of-several-types.json`](../corpus/017-selective-list-of-several-types.json). A list of the interface `Face0` in the result of the selective resolver `Obj0.i12` has an `Obj2` and an `Obj0`. A resolver of the `Obj0` requires its field `i00`, so `Obj0.i12` runs again for that field.

| | |
| --- | --- |
| Expected | `Obj2.i00` runs once, for the one object that needs it. |
| Actual | It runs a second time, for the `Obj2` in the list. Nothing selects `i00` there. |

The response is right. The cost is resolver calls that nothing asked for, with their side effects and load.

## Upstream

`core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/QueryPlanFilter.kt`, `projectSelectionSet`: the selections of the object that lacks a field have an object type as their parent type, so they get no type condition. `MatParameters.createFromLedger` has put them below a list that can have other types, and `prepareMatPlanLaunch` then starts the plan on all items. By reading, upstream does the same. The Kotlin engine did not answer this case within 15 seconds, see `golden/engine.jsonl`, and why was not examined. The port does answer.

## Probable cause

Ported faithfully: `crates/engine/src/runtime/mat/plan_filter.rs`, `PlanFilter::project`, which uses `own_type` where the field around the selections has an abstract type.

## Effect on generation

`known.toml` excluded `mixed_list_in_selective_result`: if a resolver is selective, all objects of a list have the same type.

## The code is gone

A selective resolver is not called a second time any more: it is told everything that is needed of its object before the first call (`crates/engine/src/runtime/execution/needed_fields.rs`). So the `Obj2` is only asked for what is selected on it. `known.toml` lists the recorded answer of the Kotlin engine, since that one has none. Nothing is left out of generation any more.
