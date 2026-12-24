# 019: A selective resolver loses data below an argument with a whole `BigDecimal` from a variable

Oracle: A, the specification executor. Found by `selective` in `tests/cortenql.rs`.

## Case

[`corpus/019-whole-big-decimal.json`](../corpus/019-whole-big-decimal.json). `i01(a0: {c: $v2})`, where `$v2` has a whole number as a `BigDecimal`. Later something requires another field below `i01`.

| | |
| --- | --- |
| Expected | The resolver runs again and the field is there. |
| Actual | "mat Obj3(id:3) failed when materialized …: Materialization plan omitted requested selections" |

## Upstream

`VariableInliner.literalFor` replaces the variable by `type.coercing.valueToLiteral(value)`. This gives a `FloatValue` with the same `BigDecimal`, so `5` stays `5`, and coercing it again gives an equal argument. **Only the port has the mistake.**

## Probable cause

`crates/graphql/src/scalars.rs`, `float_literal`, appends `.0` to a whole number. For a `Float` this changes nothing, but a `BigDecimal` keeps its digits, so the argument is then `5.0`. The key of the field has other arguments than before, and the plan for the second run does not find it.

## Effect on generation

`known.toml` excludes `big_decimal_argument_with_selective_resolver`: if an argument can have a `BigDecimal`, no resolver is selective.

## Fixed

The cause was the probable one. `ScalarType::value_to_literal` now gives an int literal for a whole `BigDecimal`, which prints and coerces like the `FloatValue` of `VariableInliner`. Only `Float` still gets `.0`. Nothing is excluded any more.

## The code is gone

A selective resolver is not called a second time any more: it is told everything that is needed of its object before the first call (`crates/engine/src/runtime/execution/needed_fields.rs`). So the arguments of two calls are not compared any more. The literal still matters, since it is what the resolver sees.
