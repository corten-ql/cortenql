# 030: The message for a wrong date does not say where it is wrong

Oracle: D, the Kotlin engine. Found by `tests/jvm_golden.rs` once finding 003 was fixed. Before, there was no response to compare.

## Case

[`corpus/003-date-time.json`](../corpus/003-date-time.json), the text `""` for a `DateTime`.

| | |
| --- | --- |
| Expected | `… because of : 'Text '' could not be parsed at index 0'` |
| Actual | `… because of : 'Text '' could not be parsed'` |

The response is the same otherwise. The end of the message comes from the JDK: an index, or a reason such as `Invalid value for MonthOfYear (valid values 1 - 12): 13`. `Date` and `Time` have it too. Finding 024 names this difference as one on purpose, and `tests/scalars.rs` does not compare it, but `tests/jvm_golden.rs` compares whole responses.

## Probable cause

`crates/graphql/src/scalars.rs`, `invalid`, has no detail. The parsers only say that a text is wrong, and not where.

## Effect on generation

Nothing is left out.
