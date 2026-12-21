# 024: A few messages about scalars are not those of graphql-java

Oracle: graphql-java 26.2 and its extended scalars. This was run, see `golden/scalars.jsonl`. Found by `tests/scalars.rs`, once it compared messages.

## Cases

| Case | Expected | Actual |
| --- | --- | --- |
| A literal that is no `BigInteger` or `BigDecimal`, such as `"abc"` | `Unable to turn AST input into a 'BigInteger' : 'StringValue{value='abc'}'` | `… : 'abc'` |
| The variable `"1e400"` for a `Float` | `Expected a value that can be converted to type 'Float' but it was a 'Double'` | `Expected a Number input, but it was a 'String'` |
| `"10:00:00+19:00"` for a `Time` | `Unable to obtain OffsetTime from TemporalAccessor: …` | `Invalid RFC3339 full time value : …` |

Only the text is different. What is accepted is the same. For the last one the message of the port is the better one, since the other is an accident of the JDK.

Two differences are on purpose and not compared: the details that the JDK adds after `could not be parsed`, and the packages of classes.

## Probable cause

`crates/graphql/src/scalars.rs`, `parse_literal`, uses the text of the literal and not `literal_text`. `migrate_legacy_value` leaves text alone that is too large for a double, where Java gets infinity.

## Effect on generation

Nothing is left out.

## Partly fixed

The messages for `BigInteger` and `BigDecimal` print the literal as graphql-java does, with a float in the form of Java's `BigDecimal.toString`.

The other rows are accepted. For `Float`, Java turns `"1e400"` into infinity, which a JSON value cannot hold, so only the text of the message differs. For `Time`, the message of the port is the better one.
