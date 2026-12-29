# 011: Whether a scoped view exists can depend on the names of types

Oracle: the model of `@scope` in `cortenql_conformance_model::scope`. Found by `scopes` in `tests/schemas.rs`.

## Case

The view for the scope `internal` of

```graphql
type A @scope(to: ["*"]) { b: B }
type B @scope(to: ["partner"]) { u: U }
union U @scope(to: ["*"]) = A
type Query @scope(to: ["*"]) { q: Int }
```

| | |
| --- | --- |
| Expected | Only `Query`. `B` is hidden, so `A` has nothing left, so `U` has nothing left. |
| Actual | `SchemaProblem: U has no member types`. If `A` and `U` change names, there is a view. |

## Upstream

`TypeRemovalVisitor` in `core/shared/graphql/src/main/kotlin/viaduct/graphql/scopes/visitors/` looks at each type once when it enters and once when it leaves, in one traversal that `SchemaScopeTransformer` starts. `U` is left before `A` is removed. The port says that it follows the order of graphql-java's `Traverser`. So upstream most likely has the same problem, but this was only read and not run.

## Fixed

`VisibleSchema::new` in `crates/graphql/src/scope_filter.rs` looks at all types again until none is removed. So the order does not matter, and there is always a view here. A circle in which no type is hidden, such as `type A { b: B } type B { a: A }`, stays as it was.
