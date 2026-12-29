# 010: A mistake in a schema of several files can panic instead of being reported

Oracle: nothing may panic. Found by `tests/validation.rs`, whose own messages had the same problem, and then reproduced with the engine by `tests/schemas.rs`.

## Case

Two files, of which the second has text that is not ASCII in the line that the error shows:

```graphql
# a
type Query implements Face { a: Int }
# b
enum E { "😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀" A } interface Face { b: Int }
```

| | |
| --- | --- |
| Expected | A `SchemaProblem`: `Query` does not have the field `b` of `Face`. |
| Actual | A panic in `ariadne-0.6.0/src/write.rs:267`: `end byte index 53 is not a char boundary; it is inside '😀'`. |

It depends on where the text is, and happens with Chinese text as well. Only the start of a service is affected, not requests: an error about a document has one source.

## Upstream

graphql-java reports the problem. It has nothing like this.

## Probable cause

`GraphQLSchema::make_unexecutable_schema` turns the errors of `apollo-compiler` into text with `to_string()`, which draws the source with `ariadne`. For a label in another file than the first one, `ariadne` uses an offset in characters as one in bytes. `Diagnostic::to_json` gives message and place without drawing, as `document_validation.rs` already does.

## Effect on generation

Nothing is left out. The conformance crates print such errors with `validity::messages`.

## Fixed

`GraphQLSchema::make_unexecutable_schema` lists the errors as message, file, line and column, from `to_json` and the span of each, and no longer draws them with `ariadne`.
