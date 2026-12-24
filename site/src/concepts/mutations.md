# Mutations

A mutation is a field of `Mutation`, and its resolver is an ordinary [field resolver](field-resolvers.md):

```graphql
{{#include ../../snippets/schemas/mutations.graphqls}}
```

```rust,ignore
{{#include ../../snippets/src/mutations.rs:resolver}}
```

The mutations of one request run one after the other, in the order of the request, as GraphQL demands. Their selections are resolved like those of queries.

To return an object that others own, or that has more fields than you have at hand, return a [reference to the node](nodes.md): `ctx.node_ref(..)`. Its resolver runs after the change and sees it, also if the node was loaded before in the same request.

## Run other operations

A mutation cannot have [required selections](required-selections.md), because it has no object and what it would read could change. It can run operations itself, at the moment it wants to:

```rust,ignore
{{#include ../../snippets/src/mutations.rs:nested}}
```

`ctx.mutation` and `ctx.query` run within the same request, with the same context. `ctx.query` is there in all resolvers, `ctx.mutation` only in those of mutations.

```graphql
{{#include ../../snippets/requests/mutations.graphql}}
```

```json
{{#include ../../snippets/requests/mutations.json}}
```
