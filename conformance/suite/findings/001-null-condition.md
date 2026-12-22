# 001: A null variable in `@skip` or `@include` fails the whole request

Oracle: A, the specification executor. Found by `selections` and `inputs`.

## Case

[`corpus/001-skip.json`](../corpus/001-skip.json). The variable is nullable, which its default makes valid for `Boolean!` (`IsVariableUsageAllowed` in the specification), and the request sets it to null.

```graphql
query($v0: Boolean = true) {
  __typename @skip(if: $v0)
}
```

Variables: `{"v0": null}`

| | |
| --- | --- |
| Expected | `{"data": {"__typename": "Query"}}`. `CollectFields` skips a selection if `if` "is a variable in variableValues with the value true", which null is not. For the same reason `@include` leaves the selection out. |
| Actual | No response. `Engine::execute` returns `Err(IllegalStateException: Could not collect selection: __typename @skip(if: $v0))`. |

One may also read the specification as requiring an error for a null in a non-null position. That would be an error in a response, so the actual result is wrong either way.

## Upstream

`core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/constraints/Constraints.kt`, `ConditionalDirective.solve`: a variable that is not a `Boolean` gives `Unsolved`. `execution/CollectFields.kt` throws `IllegalStateException("Could not collect selection: …")` for that. The Kotlin engine gives no response either, see `golden/engine.jsonl`. There it is a `NullPointerException`.

## Probable cause

Ported faithfully: `crates/engine/src/runtime/constraints.rs`, `ConditionalDirective::solve`, does not distinguish a variable that is not known yet, as during planning, from one that is null. `collect_fields.rs` then fails the request instead of a field.

## Effect on generation

Nothing is left out any more.

## Fixed, as a difference on purpose

`ConditionalDirective::solve` takes a null for false, and `VariableInliner` writes it as `false` when a selective resolver runs again. The Kotlin engine still gives no response, so `known.toml` lists the recorded answer as different. `docs/differences-from-upstream.md` has it too.
