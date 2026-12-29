# 024: A few messages about scalars are not those of graphql-java

Oracle: graphql-java 26.2 and its extended scalars. This was run, see `golden/scalars.jsonl`. Found by `tests/scalars.rs`, once it compared messages.

## Cases

| Case | Expected | Actual |
| --- | --- | --- |
| A literal that is no `BigInteger` or `BigDecimal`, such as `"abc"` | `Unable to turn AST input into a 'BigInteger' : 'StringValue{value='abc'}'` | `… : 'abc'` |
| `"10:00:00+19:00"` for a `Time` | `Unable to obtain OffsetTime from TemporalAccessor: …` | `Invalid RFC3339 full time value : …` |

Only the text is different. What is accepted is the same. For the last one the message of the port is the better one, since the other is an accident of the JDK.

One difference is on purpose and not compared: the packages of classes.

## Probable cause

`crates/graphql/src/scalars.rs`, `parse_literal`, uses the text of the literal and not `literal_text`.

## Effect on generation

Nothing is left out.

## Partly fixed

The messages for `BigInteger` and `BigDecimal` print the literal as graphql-java does, with a float in the form of Java's `BigDecimal.toString`.

The other row is accepted, because the message of the port is the better one.

## Later

`Date`, `DateTime` and `Time` follow RFC 3339 now and not `java.time`, see `docs/differences-from-upstream.md`. `tests/scalars.rs` compares the engine with oracle A for them, and not with graphql-java.

Messages about a value of the wrong type are not compared with graphql-java any more, since they name no classes of Java now.
