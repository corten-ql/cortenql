# 021: A reference to a root field fails if everything below it is skipped

Oracle: A, the specification executor. Found by `viaduct` in `tests/cortenql.rs`.

## Case

[`corpus/021-reference-without-selections.json`](../corpus/021-reference-without-selections.json). The resolver of `Query.root` gives a reference to a root field, and the only selection below `root` has `@include(if: false)`.

| | |
| --- | --- |
| Expected | `{"root": {}}` |
| Actual | `{"root": null}` with an error: `Could not parse selections _rfr_…: the_Obj0(id: $__rfr_id) {  }` |

A client gets this from a query where a variable switches off all fields of an object. The message shows internal text of the engine.

## Upstream

`core/engine/wiring/src/main/kotlin/viaduct/engine/EngineImpl.kt`, `resolveRootFieldReference`: puts the printed selections into `{ … }` and parses that. An empty selection set is a syntax error for graphql-java too. `golden/engine.jsonl` has the answer of the Kotlin engine, which is the same but for the text of the syntax error.

## Probable cause

Ported faithfully: `crates/engine/src/wiring/engine_impl.rs`, `resolve_reference`.

## Effect on generation

`known.toml` excludes `reference_without_selections`: if resolvers give references, every object has the selection `__typename`.
