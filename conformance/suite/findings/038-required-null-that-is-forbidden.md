# 038: A resolver cannot read a null that the schema forbids

Oracle: D, the Kotlin engine. The case is that of finding 031.

## Case

[`corpus/031-class-of-null-variable.json`](../corpus/031-class-of-null-variable.json). `Obj2.i21` takes a variable from a field of the type `[ID!]`, whose list has a null in it.

| | |
| --- | --- |
| Expected | `NonNullableValueCoercedAsNullException: Variable 'r0' has an invalid value: Coerced Null value for NonNull type 'ID!'` |
| Actual | `UnreadableException: A required value could not be read` |

The data and the path of the error are the same.

## Why it stays

The Kotlin engine reads the null and fails later, when it checks the variable. Here the read fails, for whoever requires the value. A null that the schema forbids is a mistake, and a resolver or an access check that takes it for a value can give a wrong answer.

## Effect on generation

Nothing is left out.
