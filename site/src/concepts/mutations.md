# Mutations

A mutation is a field of `Mutation`, and its resolver is an ordinary [field resolver](field-resolvers.md):

```graphql
{{#include ../../snippets/schemas/mutations.graphqls}}
```

```rust,ignore
{{#include ../../snippets/src/mutations.rs:resolver}}
```

The mutations of one request run one after the other, in the order of the request, as GraphQL demands. Their selections are resolved like those of queries.

If a mutation fails and its type in the schema is non-null, such as `Book!`, the whole answer is null, and the mutations after it do not run. What the ones before it did stays done. With a type that can be null, such as `Book`, only that field is null, and the next mutation runs. The same holds for the mutations in an object with `@namespaceType`: if one of them makes that object null, the others in it do not run.

To return an object that others own, or that has more fields than you have at hand, return a [reference to the node](nodes.md): `ctx.node_ref(..)`. Its resolver runs after the change and sees it, also if the node was loaded before in the same request.

## Run other operations

A mutation cannot have [required selections](required-selections.md), because it has no object and what it would read could change. It can run operations itself, at the moment it wants to:

```rust,ignore
{{#include ../../snippets/src/mutations.rs:nested}}
```

`ctx.mutation` and `ctx.query` run within the same request, with the same context. `ctx.query` is there in all resolvers, `ctx.mutation` only in those of mutations.

The mutations in one `ctx.mutation` also stop after a failure of one whose type is non-null. The call itself gives a result, and reading the mutation that failed, or one that did not run, is an error.

```graphql
{{#include ../../snippets/requests/mutations.graphql}}
```

```json
{{#include ../../snippets/requests/mutations.json}}
```
