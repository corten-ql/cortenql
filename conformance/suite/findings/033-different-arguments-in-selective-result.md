# 033: An object from a selective resolver has one value for a field, whatever the arguments are

Oracle: A, the specification executor. Found by `selective` in `tests/cortenql.rs`. It is on purpose.

## Case

[`corpus/033-different-arguments-in-selective-result.json`](../corpus/033-different-arguments-in-selective-result.json). `Obj1` is a node with a selective resolver. The resolver of `Obj1.f0` requires `i10` and `i10(a1: [])`. Nothing resolves `i10`, so it is read from the object.

| | |
| --- | --- |
| Expected | Both are read from the object. In a case they have the same value, since plain data does not see arguments. |
| Actual | The second one fails with a `DifferentArgumentsException`, and so does what requires it. |

A selective resolver sees the arguments of the fields that it is asked for, so what it gives can depend on them. It returns one object, and the object has one value for a field. For the other arguments that value would be wrong without a sign of it. The same holds if the arguments of a required field depend on another field: the resolver could not be told about them, and the field fails with a `ResolverOutputMissingFieldException`.

## Upstream

If the flag for materialization is on, the resolver runs again with the other arguments. Without it, the field has the value for the first ones.

## Effect on generation

`known.toml` excludes `different_arguments_in_selective_result`: if a field without a resolver could be there with different arguments, or with some that depend on data or on an argument that has several values, no resolver is selective. The errors have tests in `crates/engine/src/wiring/tests`.
