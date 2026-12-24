# 035: A variable of any type can be in a list for a `JSON`

Oracle: `apollo-compiler`. Found by `verdicts` in `tests/validation.rs` with the mutation "wrong argument". It is on purpose.

## Case

[`corpus/validation/035-variable-in-list-of-json.graphql`](../corpus/validation/035-variable-in-list-of-json.graphql): `query($v: Boolean) { a(x: [$v]) }`, where `x` is a `JSON`.

| | |
| --- | --- |
| Expected | A validation error, since `apollo-compiler` takes the type of the list, `JSON`, for the type of its items, and `$v` is a `Boolean`. |
| Actual | The document is valid. |

A `JSON` can have any value in it, so nothing says which type an item has. In an object, as in `{ b: $v }`, `apollo-compiler` accepts the variable as well. graphql-js takes the type of the list for that of the items, too.

## Upstream

The same as here: `TraversalContext` of graphql-java has no type for the items if the type of the list is not a list. This was read, not run.

## Effect on generation

Nothing is left out. `tests/validation.rs` accepts this difference as `variable_in_list_of_json` if all errors of `apollo-compiler` are about an item of a list with the type `JSON`. Such an item can also be in a real `[JSON]`, so a mistake of the engine there would not be noticed.
