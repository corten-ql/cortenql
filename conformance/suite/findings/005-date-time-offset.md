# 005: `DateTime` accepts an offset without a colon

Oracle: the golden file of graphql-java's scalars, in `tests/scalars.rs`.

| | |
| --- | --- |
| Case | `"2020-01-01T10:00:00+0200"` as a variable, a literal or a result of type `DateTime` |
| Expected | An error. graphql-java-extended-scalars 24.1: "could not be parsed, unparsed text found at index 22". The same with Java 17, 21 and 25 |
| Actual | Accepted, as `+02:00` |

The offset `+02` without minutes is accepted by both, and RFC 3339 allows neither of the two.

## Upstream

`graphql.scalars.datetime.DateTimeScalar` uses `OffsetDateTime.parse` with `DateTimeFormatter.ISO_OFFSET_DATE_TIME`.

## Probable cause

`crates/graphql/src/temporal.rs`, `parse_date_time`, calls the scanner for the time with a flag for lenient offsets, which takes more than Java's lenient mode for the pattern `+HH:MM:ss`.

## Fixed

The offset needs its colons, as Java's lenient pattern `+HH:MM:ss` does. `+02` is still accepted.

## Later

`Date`, `DateTime` and `Time` follow RFC 3339 now and not `java.time`, see `docs/differences-from-upstream.md`. `tests/scalars.rs` compares the engine with oracle A for them, and not with graphql-java.
