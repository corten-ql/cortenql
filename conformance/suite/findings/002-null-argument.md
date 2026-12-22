# 002: A null variable for a non-null argument fails the whole request

Oracle: A, the specification executor. Found by `selections`, `inputs` and `everything`.

## Cases

A nullable variable may be used for a non-null argument or input field if one of the two has a default (`IsVariableUsageAllowed` in the specification). It can still be null.

- [`corpus/002-argument.json`](../corpus/002-argument.json): the request gives null, `query($v4: ID = "") { node(id: $v4) { id } }` with `{"v4": null}`.
- [`corpus/002-null-default.json`](../corpus/002-null-default.json): the default is null, `query($v0: Int = null) { text(d: $v0) }` for `text(d: Int! = 0)`.
- [`corpus/002-input-field.json`](../corpus/002-input-field.json): the same for a field of an input object, `x(inp: {inp: {d: $v1}})` for `d: Int! = 0`.
- [`corpus/002-list-item.json`](../corpus/002-list-item.json) and [`corpus/002-one-of-in-list.json`](../corpus/002-one-of-in-list.json): the same for an item of a list, `i00(a1: [$v11])` for `a1: [[Int]!]`. Here the request was answered, but the resolver got a list with a null that its type excludes. Found on 2026-12-22, once the other cases were fixed.
- [`corpus/002-default-of-interface.json`](../corpus/002-default-of-interface.json): no variable at all. `Face.x(a: Int! = 1)` has a default, and `Obj.x(a: Int!)`, which implements it, has none. `{ face { x } }` is valid, but the object that is executed has no value for `a`.

| | |
| --- | --- |
| Expected | A field error. `CoerceArgumentValues`: "if argumentType is a Non-Nullable type, and either hasValue is not true or value is null, raise a field error". The field is null and its siblings are executed, as in `{"data": {"node": null}, "errors": [… path ["node"]]}`. |
| Actual | No response. `Engine::execute` returns `Err(NonNullableValueCoercedAsNullException: Argument 'id' has coerced Null value for NonNull type 'ID!')`. For the input field it is `Err(IllegalStateException: Internal error: should never happen: Should have been validated before)`. |

A client can cause this with a valid document, and one such field takes the data of all others with it.

## Upstream

`core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/FieldExecutionHelpers.kt`, `createExecutionStepInfo`, gets the arguments from `ValuesResolver.getArgumentValues` of graphql-java, which throws. `FieldResolver.kt` reads them for the key of the result store, outside of the part that turns failures into field errors. `golden/engine.jsonl` has the answer of the Kotlin engine, which is the same. The text of the second message is the one that graphql-java has.

## Probable cause

Ported faithfully: `crates/engine/src/runtime/execution/field_resolver.rs`, `resolve_field`, uses `?` on `result_key`, which computes the arguments. `dispatch_fields` passes the error on to the request. `field_completer.rs`, `FetchedField::new`, has the same pattern. `crates/graphql/src/values_resolver.rs`, `input_object`, treats the null as impossible.

## Effect on generation

Nothing is left out any more.

## Fixed, as a difference on purpose

A field with invalid arguments is not fetched, and `field_completer.rs` reports the failure as the error of that field. A selective resolver is not asked for such a field. The message for an input field is `Field 'd' has coerced Null value for NonNull type 'Int!'`.

The Kotlin engine still gives no response, so `known.toml` lists its recorded answers as different. For `002-default-of-interface` that is because graphql-java refuses the schema, as finding 009 says. `docs/differences-from-upstream.md` has the difference too.
