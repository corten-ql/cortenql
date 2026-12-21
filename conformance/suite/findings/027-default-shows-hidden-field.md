# 027: The default of an argument can show a field that the client must not see

Oracle: the model of scopes. Found by `clients_with_scopes` in `tests/schemas.rs`.

## Case

```graphql
input In @scope(to: ["*"]) { a: Int }
extend input In @scope(to: ["internal"]) { secret: Int }
type Query @scope(to: ["*"]) { q(x: In = {secret: 7}): Int }
```

| | |
| --- | --- |
| Expected | The view of a client without `internal` does not have the name `secret`, or such a schema is refused at the start. |
| Actual | The view has `q(x: In = {secret: 7})`. Introspection gives that as the `defaultValue`, though `In` has no such field. The same is true for hidden values of enums. |

Nothing hidden can be executed this way: clients cannot use the field. They only learn its name and the value.

Whether upstream has the same was not run. By reading, `ScopedSchemaBuilder` does not look at defaults either.

## Probable cause

`crates/graphql/src/scoped_schema_builder.rs` and `scope_visitors.rs` take fields and values away, and do not look for them in the defaults of what is left.

## Effect on generation

Nothing is left out. `scopes` accepts that the view keeps defaults. `clients_with_scopes` skips a view with such a default, since no document is valid for it by the rules of the model.

## Note

Since finding 009 was fixed, a whole schema with a default that does not fit is refused. A view is built with `GraphQLSchema::make_view`, which does not check defaults, so such a view can still be built and printed.
