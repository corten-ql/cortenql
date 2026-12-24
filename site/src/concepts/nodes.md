# Nodes and global IDs

A *node* is an object that can be loaded by its ID: a user, a book, an order. Its type implements `Node` and has `@resolver`:

```graphql
{{#include ../../snippets/schemas/nodes.graphqls}}
```

## Load it in one place

```rust,ignore
{{#include ../../snippets/src/nodes.rs:node}}
```

This is the only code that knows how to load a book.

## Refer to it everywhere else

```rust,ignore
{{#include ../../snippets/src/nodes.rs:reference}}
```

`node_ref` does not load anything. It says "the book with this ID", and the engine calls the node resolver of `Book` when somebody selects more than the ID. A resolver of another module can do the same, and needs neither the database nor the code of the team that owns books.

```graphql
{{#include ../../snippets/requests/nodes.graphql}}
```

```json
{{#include ../../snippets/requests/nodes.json}}
```

## Global IDs

The `id` in the response is a *global ID*. It is the name of the type and the ID within the type, `222`, in one opaque text. In Rust it is a `GlobalID<Book>`, so the ID of an author cannot be used for a book by mistake. Resolvers work with `internal_id()` and never with the text.

Because the ID says what it belongs to, the field `node` can load any node. It is there as soon as a schema has nodes, as `nodes` for several:

```graphql
{{#include ../../snippets/requests/nodes-by-id.graphql}}
```

```json
{{#include ../../snippets/requests/nodes-by-id.json}}
```

An argument or a field of type `ID` with `@idOf(type: "Book")` is also a `GlobalID<Book>` in Rust. If a client sends the ID of an author there, the field that reads it fails with an error.
