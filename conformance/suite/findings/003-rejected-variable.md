# 003: Some wrong variables fail the whole request

Oracle: A, the specification executor. Found by `inputs`, and by every property of `tests/spec.rs` once schemas had `DateTime`.

## Cases

- [`corpus/003-date-time.json`](../corpus/003-date-time.json): something else than a date and time for a `DateTime`, such as `mutation($v3: DateTime!) { q3 { i01(a2: $v3) } }` with `{"v3": ""}`.
- [`corpus/003-one-of.json`](../corpus/003-one-of.json): not exactly one field for a `@oneOf` input, `query($v0: Inp) { s(inp: $v0) }` with `{"v0": {}}`.
- [`corpus/003-unknown-field.json`](../corpus/003-unknown-field.json): a field that the input object does not have, `{"v0": {"unknown": 1}}`.

| | |
| --- | --- |
| Expected | A response with a request error and no data, as for other wrong variables. `CoerceVariableValues`: "raise a request error". |
| Actual | No response. `Engine::execute` returns `Err(CoercingException: Invalid RFC3339 value : …)`, `Err(OneOfException: Exactly one key must be specified for OneOf type 'Inp'.)` or `Err(InputMapDefinesTooManyFieldsException: …)`. |

Any client can cause this, also deep inside of lists and input objects.

## Upstream

These failures are `GraphQLError`s in graphql-java, whose `Execution.execute` turns such an exception into a response. This was run with graphql-java 26.2, for `DateTime` with an interceptor that serializes the value as `core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/graphql_java/LegacyInputInterceptor.kt` does:

- `{"errors": [{"message": "Invalid RFC3339 value : …", "extensions": {"classification": "DataFetchingException"}}]}`
- `{"errors": [{"message": "Exactly one key must be specified for OneOf type 'O'.", "extensions": {"classification": "ValidationError"}}]}`
- `{"errors": [{"message": "The variables input contains a field name 'z' that is not defined for input object type 'I' ", "extensions": {"classification": "ValidationError"}}]}`

The Kotlin engine as a whole gives such responses too, see `golden/engine.jsonl`. So this is a mistake of the port.

## Probable cause

`crates/graphql/src/values_resolver.rs`, `coerce_variable_values`, returns these failures as they are and not as an `InvalidVariableException`. `variable_error` in `crates/engine/src/runtime/execution/mod.rs` only knows that one, so `execute` returns the others as a mistake of the engine.

## Effect on generation

`known.toml` excludes `variable_without_response`: such a value in a variable is replaced by a valid one, and a case that gets one while it is shrunk does not count as a failure. `tests/coercion.rs` still checks that the function rejects all of them.

## Fixed

There were two causes. `variable_error` now makes a response of an `OneOfException` and an `InputMapDefinesTooManyFieldsException` too, with their plain message and without `locations`.

For `DateTime` the cause was `legacy_input_interceptor`, which failed at the `Serialize` stage. The Kotlin engine answers "Variable 'v3' has an invalid value: …" and not what is under "Upstream" above. Its interceptor compares the type with `Scalars.DateTimeScalar` by identity, and a schema that was read from SDL has a copy of the scalar, so the value goes to `parseValue`. This was run with graphql-java 26.2. Now a wrong value fails like that here. What is accepted has not changed.

Nothing is excluded any more. The end of the message for a `DateTime` is finding 030.
