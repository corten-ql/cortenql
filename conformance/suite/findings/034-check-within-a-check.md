# 034: A check within a check can run without what it requires

Oracle: A, the specification executor. Found by `deferred` in `tests/service.rs`. Fixed.

## Case

[`corpus/034-check-within-a-check.json`](../corpus/034-check-within-a-check.json). The check of `Obj1.i00` requires `i20` of an `Obj0`. The check of `Obj0.i20` requires `i00`, which has a selective resolver, of the same object.

| | |
| --- | --- |
| Expected, and CortenQL now | What a check requires is read without its own checks, so the check of `i20` does not run. If a client or a resolver asks for `i20` too, it runs with all that it requires. |
| CortenQL before | The check of `i20` ran, but the engine did not ask selective resolvers for what it requires. It could read null, and resolvers and checks below that could run once more. |

No response depended on it.

## Upstream

The Kotlin engine runs the check of `i20` too. `golden/engine.jsonl` has two generated cases in which it calls one check more than CortenQL, with the same response. `known.toml` only lists the finding for them.

## Cause

The engine keeps the value of a field together with the result of its check, and a client that selects the same field gets both. So the check could not be left out, and it was started with the value. Now it waits there until somebody asks for it.

## Oracle

A reference to a root field still checks the type of its object, also for a check that reads through it. References to one object share that field, so they share the check. The oracle expected one for each reference.
