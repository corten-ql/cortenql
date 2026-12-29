# 030: The message for a wrong date does not say where it is wrong

Oracle: D, the Kotlin engine. Found by `tests/jvm_golden.rs` once finding 003 was fixed. Before, there was no response to compare.

## Case

[`corpus/003-date-time.json`](../corpus/003-date-time.json), the text `""` for a `DateTime`.

| | |
| --- | --- |
| Expected | `… because of : 'Text '' could not be parsed at index 0'` |
| Actual | `… because of : 'Text '' could not be parsed'` |

The response is the same otherwise. The end of the message comes from the JDK: an index, or a reason such as `Invalid value for MonthOfYear (valid values 1 - 12): 13`. `Date` and `Time` have it too. `tests/scalars.rs` left it out, but `tests/jvm_golden.rs` compares whole responses.

## Probable cause

`crates/graphql/src/scalars.rs`, `invalid`, has no detail. The parsers only say that a text is wrong, and not where.

## Effect on generation

Nothing is left out.

## Fixed

The parsers of `crates/graphql/src/temporal.rs` give the end of Java's message, and `tests/scalars.rs` compares it with every recorded message.

Two texts still have another end than in Java. An offset of 24 hours or more is reported as not in the valid range, like one of 19 hours, and a year of ten digits or more fails at its tenth digit.

## Later

`Date`, `DateTime` and `Time` follow RFC 3339 now and not `java.time`, see `docs/differences-from-upstream.md`. `tests/scalars.rs` compares the engine with oracle A for them, and not with graphql-java.
