# 033: An object from a selective resolver has one value for a field, whatever the arguments are

Oracle: A, the specification executor. Found by `selective` in `tests/cortenql.rs`. It is on purpose.

## Cases

A service does not start with the schemas of these cases: a field with arguments has to have `@resolver`, and then its own resolver gets the arguments. The cases go directly to the engine, which does not check this again.

[`corpus/033-arguments-from-data-in-selective-result.json`](../corpus/033-arguments-from-data-in-selective-result.json). `Book` is a node with a selective resolver. The resolver of `Book.label` requires `price`, with an argument that has its value from `id`. Nothing resolves `price`.

| | |
| --- | --- |
| Expected | `price` is read from the object. |
| Actual | It fails with a `ResolverOutputMissingFieldException`, and so does what requires it. The resolver of the node was not told about the field, because the argument was not known. |

[`corpus/033-different-arguments-in-selective-result.json`](../corpus/033-different-arguments-in-selective-result.json) passes. The resolver of `Obj1.f0` requires `i10` and `i10(a1: [])`, which nothing resolves. The resolver of the node is told the first arguments, and its value is the one for all of them.

## Upstream

The rule is only checked when code is generated. If the flag for materialization is on, the resolver runs again with the other arguments. Without it, the field has the value for the first ones.

## Effect on generation

`known.toml` excludes `different_arguments_in_selective_result`: if a field without a resolver could be there with different arguments, or with some that depend on data or on an argument that has several values, no resolver is selective.
