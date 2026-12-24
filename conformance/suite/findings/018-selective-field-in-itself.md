# 018: A selective resolver loses data if a field with a requirement is directly below a field with the same key

Oracle: A, the specification executor. Found by `selective` in `tests/cortenql.rs`.

## Case

[`corpus/018-selective-field-in-itself.json`](../corpus/018-selective-field-in-itself.json). `{ q0 { i00 { i00 { __typename } } } }`, where `q0` has a selective resolver, and the checker of `Obj0.i00` requires the field `f0` of its object.

| | |
| --- | --- |
| Expected | `{"q0": {"i00": [{"i00": [{"__typename": "Obj0"}]}]}}` |
| Actual | The inner `i00` is null, with the error "mat Query.q0 failed when materialized for KeyTree(Obj0={i00}): Required value was null." |

Any type that refers to itself can have this, such as `parent { parent { … } }` or `friends { friends { … } }`, if the field has a checker or a resolver with required selections, and the data came from a selective resolver.

## Upstream

`core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/MatParameters.kt`, `routeFor`: it goes up from the field that requires something to the field that led to its object, and takes the first one with the right key. The field itself is the first one that it looks at. If it has the same key, the object around it is taken for the one further up, which has no ledger, and `prepareMatPlanLaunch` fails. `golden/engine.jsonl` has the answer of the Kotlin engine, which is the same.

## Probable cause

Ported faithfully: `crates/engine/src/runtime/mat/parameters.rs`, `route_to`. It should begin at the field around the object, not at the field that is read.

## Effect on generation

Nothing is left out any more.

## Fixed, as a difference on purpose

`route_to` only takes a field that led to an object, so it skips the field that requires something. The Kotlin engine still loses the data, so `known.toml` lists the recorded answer as different. `docs/differences-from-upstream.md` has it too.

## The code is gone

A selective resolver is not called a second time any more: it is told everything that is needed of its object before the first call (`crates/engine/src/runtime/execution/needed_fields.rs`). So there is no way up to the field that led to the object, and `route_to` is gone with the rest of `runtime/mat`.
