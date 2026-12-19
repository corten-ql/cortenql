# 007: A nullable variable in a `@oneOf` literal is valid

Oracle: the rule of `validity.rs`, which `apollo-compiler` does not have. Found by `tests/validation.rs` with the mutation "variable position".

## Case

[`corpus/validation/007-one-of-variable.graphql`](../corpus/validation/007-one-of-variable.graphql)

```graphql
input Inp @oneOf { d: [Inp!] }
query($v0: [Inp!]) { s(inp: {d: $v0}) }
```

| | |
| --- | --- |
| Expected | A validation error. The specification of `@oneOf` (September 2025, "All Variable Usages Are Allowed"): a variable for a field of a OneOf input object must have a non-null type. |
| Actual | The document is valid. Whether the field is null is only seen with the variables. |

## Upstream

graphql-java 26.2 accepts the document too. This was run. So the port follows upstream, and both differ from the specification.

## Effect on generation

Nothing is left out. `tests/validation.rs` accepts this one difference as `nullable_variable_for_one_of`, as long as the finding is listed. The generator of valid documents only uses non-null variables there.
