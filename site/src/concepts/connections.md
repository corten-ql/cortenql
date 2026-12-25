# Connections and pages

Long lists are delivered in pages. CortenQL follows the [Relay connection specification](https://relay.dev/graphql/connections.htm), which many clients support: a *connection* has edges, each edge has a node and a *cursor*, and `pageInfo` says whether there is more.

The types are marked with `@connection` and `@edge`. `PageInfo` is there already.

```graphql
{{#include ../../snippets/schemas/connections.graphqls}}
```

The builder of a connection makes the edges, the cursors and the page info from a list:

```rust,ignore
{{#include ../../snippets/src/connections.rs:resolver}}
```

```graphql
{{#include ../../snippets/requests/connections.graphql}}
```

```json
{{#include ../../snippets/requests/connections.json}}
```

The client gets the next page with `after` and the last cursor. `last` and `before` go backwards.

Without `check_page_size`, a client can ask for the whole list with `first: 2147483647`. With it, that is an error that names the maximum.

## If the list is not in memory

| You have | Use |
| --- | --- |
| all items | `from_list` |
| one page from a database, by offset and limit | `from_slice`, with `ctx.arguments().to_offset_limit(..)` for the query |
| edges with cursors of your own | `from_edges` |

Cursors stand for a position in the list. If items are added or removed between two requests, a page can repeat an item or miss one. If that matters, make edges with cursors that stand for an item.
