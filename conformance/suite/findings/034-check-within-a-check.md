# 034: A check within a check can run without what it requires

Oracle: A, the specification executor. Found by `deferred` in `tests/service.rs`. It stays as it is.

## Case

[`corpus/034-check-within-a-check.json`](../corpus/034-check-within-a-check.json). The check of `Obj1.i00` requires `i20` of an `Obj0`. The check of `Obj0.i20` requires `i00`, which has a selective resolver, of the same object.

| | |
| --- | --- |
| Expected | What a check requires is read without its own checks, so the result of the check of `i20` does not matter. If it runs, it gets what it requires. |
| Actual | The check of `i20` runs, but the engine does not ask selective resolvers for what it requires. It can read null, and resolvers and checks below that can run once more. |

No response depends on it.

## Cause

`crates/engine/src/runtime/execution/needed_fields.rs` leaves out the checks of what a check requires. With them, it would not end for a check that requires a field of its own type.

The check cannot be skipped where it runs, either. The engine keeps the value of a field together with the result of its check, and a client that selects the same field gets both. Without the check, that client could see the value unchecked.

## Effect on generation

`known.toml` excludes `check_within_a_check`: if a checker requires a field that is guarded by a checker with requirements, no resolver is selective.
