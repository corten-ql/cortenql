# 004: The literal `-0` for an `ID`

Oracle: the golden file of graphql-java's scalars, in `tests/scalars.rs`.

| | |
| --- | --- |
| Case | `{ node(id: -0) { id } }`, or `scalar_type("ID").parse_literal` with the literal `-0` |
| Expected | `"0"`, which graphql-java 26.2 gives |
| Actual | `"-0"` |

## Upstream

graphql-java's `IntValue` has a `BigInteger`, which has no negative zero. `GraphqlIDCoercing.parseLiteral` prints it.

## Probable cause

`crates/graphql/src/scalars.rs`, `parse_literal` for `ID`, takes the text of the literal. Only `-0` is affected, since the syntax of GraphQL does not have other ways to write one integer.

## Fixed

`parse_literal` for `ID` gives `"0"` for `-0`.
