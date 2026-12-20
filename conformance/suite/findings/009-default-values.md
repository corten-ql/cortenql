# 009: A schema may have default values that do not fit

Oracle: graphql-java 26.2, `UnExecutableSchemaGenerator`. This was run. Found by `tests/schemas.rs` while it looked for something else.

## Cases

```graphql
type Query { a(x: Int = "a"): Int }
input I { a: Int = "a" } type Query { a(x: I): Int }
enum E { A } type Query { a(x: E = B): Int }
type Query { a(x: Int! = null): Int }
input I { a: Int } type Query { a(x: I = {b: 1}): Int }
input I @oneOf { a: Int b: Int } type Query { a(x: I = {a: 1, b: 1}): Int }
```

| | |
| --- | --- |
| Expected | `InvalidSchemaException: invalid schema: Invalid default value StringValue{value='a'} for type Int`, and alike. |
| Actual | `GraphQLSchema::parse` accepts all of them. The mistake only shows when a request needs the default. |

graphql-java also refuses two schemas that are valid by the specification, and that the port accepts:

```graphql
interface Face { x: U } type Obj implements Face { x: U! } union U = Obj
interface Face { x(a: Int! = 1): Int } type Obj implements Face { x(a: Int!): Int }
```

The first is in `golden/engine.jsonl` as `spec-18` and in four other cases. A field with a union may not become non-null in an object type. This one is a mistake of graphql-java and not of the port.

## Probable cause

`GraphQLSchema::make_unexecutable_schema` leaves validation to `apollo-compiler`, which does not check defaults. The rule of graphql-java is `graphql.schema.validation.DefaultValuesAreValid`.

## Effect on generation

Nothing is left out. Generated schemas only have defaults that fit.

## Partly fixed

`GraphQLSchema::make_unexecutable_schema` refuses a default that does not fit its type, by the rules of graphql-java's `DefaultValuesAreValid`: no unknown or missing required fields, `@oneOf` with exactly one non-null field, and scalars and enum values that parse. A scoped view is not checked again, see finding 027.

The second part is accepted: graphql-java refuses those two schemas against the specification, and the port accepts them.
