# 007: The field of a `@oneOf` literal can be null

Oracle: the rule of `validity.rs`, which `apollo-compiler` does not have. Found by `tests/validation.rs` with the mutations "variable position" and "wrong argument".

## Cases

- [`corpus/validation/007-one-of-null.graphql`](../corpus/validation/007-one-of-null.graphql): `{ s(inp: {a: null}) }`
- [`corpus/validation/007-one-of-variable.graphql`](../corpus/validation/007-one-of-variable.graphql): `query($v0: [Inp!]) { s(inp: {d: $v0}) }`, where `$v0` can be null

| | |
| --- | --- |
| Expected | A validation error. The specification (September 2025): the value of the one field of a OneOf input object must not be null, and a variable for it must have a non-null type. |
| Actual | Both documents were valid. Whether the field is null was only seen when the field was executed. |

## Partly fixed

The first document is refused, and so is a default value of a variable with such a null. The second one is still valid.

## Upstream

graphql-java 26.2 accepts both too. This was run. For the variable, the port follows upstream, and both differ from the specification.

## Effect on generation

Nothing is left out. `tests/validation.rs` accepts this one difference as `null_for_one_of`, as long as the finding is listed. The generator of valid documents never makes such a literal.
