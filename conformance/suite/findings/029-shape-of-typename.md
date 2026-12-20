# 029: `__typename` can have the key of an object field of another type

Oracle: `apollo-compiler`. Found by `verdicts` in `tests/validation.rs` with the mutation "fragment cycle".

## Case

[`corpus/validation/029-typename-and-object.graphql`](../corpus/validation/029-typename-and-object.graphql): `{ u { ... on A { k: __typename } ... on B { k: u { __typename } } } }`

| | |
| --- | --- |
| Expected | A validation error. The specification ("Field Selection Merging", `SameResponseShape`): fields with the same key must have the same shape, also on different object types. Here `k` is a string or an object. |
| Actual | The document is valid. |

The answer itself is right for each object. Only clients that expect one type for `k` can have a problem.

## Upstream

The Kotlin engine accepts it too, also in the other order and with an `Int` instead of an object. It rejects the same document with another `Int` field instead of `__typename`. This was run. So the port follows upstream.

## Cause

`Validator::collect_fields` in `crates/graphql/src/validation.rs` finds no type for `__typename`, since it is not among the fields of the type. Fields without a type are not compared.

## Effect on generation

Nothing is left out. `tests/validation.rs` accepts this difference as `shape_of_typename` if the document is valid once all `__typename` have their own name as the key.
