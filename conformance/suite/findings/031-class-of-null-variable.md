# 031: A null for a required non-null variable has another error class

Oracle: D, the Kotlin engine. The case was found by `viaduct` in `tests/cortenql.rs`, where path and kind of the error are the same.

## Case

[`corpus/031-class-of-null-variable.json`](../corpus/031-class-of-null-variable.json). `Obj2.i21` requires a field with a variable of type `[ID!]`, whose value comes from a list with a null in it.

| | |
| --- | --- |
| Expected | `NonNullableValueCoercedAsNullException: Variable 'r0' has an invalid value: Coerced Null value for NonNull type 'ID!'` |
| Actual | `InvalidVariableException: Variable 'r0' has an invalid value: …` |

The class is in the message and in the extension `fullyQualifiedErrorClass`. Everything else is the same.

## Probable cause

`crates/graphql/src/values_resolver.rs`, `coerce_variable_values`, wraps this failure in an `InvalidVariableException`, as it does with a `CoercingException`. The message of the Kotlin engine has the name of the variable too, but the class is `NonNullableValueCoercedAsNullException`.

## Effect on generation

Nothing is left out.

## Fixed

`InvalidVariableException` remembers that its cause was a null where the type is non-null, and then has the class name `NonNullableValueCoercedAsNullException`. `tests/jvm_golden.rs` leaves out the package `graphql.` of a class, as it does for `java.` and `viaduct.`.
