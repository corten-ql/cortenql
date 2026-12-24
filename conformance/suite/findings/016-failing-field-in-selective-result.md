# 016: One failing field takes the whole object of a selective resolver with it

Oracle: A, the specification executor. Found by `selective` in `tests/cortenql.rs`.

## Case

[`corpus/016-failing-field-in-selective-result.json`](../corpus/016-failing-field-in-selective-result.json). `{ root { i00 { __typename } } }`, where `root` is a node with a selective resolver, and the object that it gives fails when `i00` is read.

| | |
| --- | --- |
| Expected | `{"root": {"i00": null}}` and an error at `/root/i00`. The same resolver gives this if it is not selective. |
| Actual | `{"root": null}` and an error "mat Obj0(id:1) failed when materialized" at `/root`. All other fields are lost. |

Only fields with an object, an interface or a union are affected, since only they are read early.

## Upstream

`core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/EngineObjectDataToKeyTree.kt`: it reads these fields to find out what the resolver gave, and nothing catches a failure of `readForCoverage`. `golden/engine.jsonl` has the answer of the Kotlin engine, which is the same.

## Probable cause

Ported faithfully: `crates/engine/src/runtime/mat/returned_coverage.rs`, `CoverageFinder::fields`.

## Effect on generation

Nothing is left out any more.

## Fixed, as a difference on purpose

`CoverageFinder::fields` treats a field that cannot be read like null, so the failure comes from whoever reads the field. The Kotlin engine still loses the object, so `known.toml` lists the recorded answer as different. `docs/differences-from-upstream.md` has it too.

## The code is gone

A selective resolver is not called a second time any more: it is told everything that is needed of its object before the first call (`crates/engine/src/runtime/execution/needed_fields.rs`). So nothing reads its fields early, and `CoverageFinder` is gone with the rest of `runtime/mat`.
