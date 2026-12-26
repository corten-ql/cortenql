# Scopes

One service often has different kinds of clients: the website, internal tools, partners. A *scope* says who a part of the schema is for:

```graphql
{{#include ../../snippets/schemas/scopes.graphqls}}
```

The service then has a schema for each kind of client, made of the scopes that they may see:

```rust,ignore
{{#include ../../snippets/src/scopes.rs:service}}
```

The list of `with_scopes` is complete: without `ScopeConfig::Base` in it, no client can use the full schema.

Every request says which schema it is for. An HTTP server would decide that by the path or by who is calling:

```rust,ignore
{{#include ../../snippets/src/scopes.rs:execute}}
```

```graphql
{{#include ../../snippets/requests/scopes.graphql}}
```

The till gets both fields:

```json
{{#include ../../snippets/requests/scopes-till.json}}
```

On the website, `revenueToday` does not exist:

```json
{{#include ../../snippets/requests/scopes-website.json}}
```

A field outside of the scopes cannot be found by introspection either. Resolvers always work on the full schema, so a resolver for the website can [require](required-selections.md) a field that the website cannot see.

A resolver can also return something that the client must not see: an object of a hidden type where the field has an interface or a union, or a hidden value of an enum. The client then gets null and an error in that place.

If a schema has scopes, all types need them. `@scope(to: ["*"])` is for types that every client may use.

A scope that can see a field must also see its required arguments, and the required fields of the input types that it can see. Otherwise its clients could never use them, so the service does not start.
