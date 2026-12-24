# Guide to the examples

The examples are in [`examples/`](repo:examples) of the repository. They use the CortenQL of crates.io, as your own service does, and they are never published as packages. Run them from the folder `examples` of a checkout.

| Example | Read it for |
| --- | --- |
| [CLI starter](cli-starter.md) | the smallest complete service: one tenant, a command line and an HTTP server with GraphiQL |
| [Todo app](todo-app.md) | a list of tasks with a page in the browser: queries, mutations and errors, seen from the client |
| [Blog app](blog-app.md) | a blog with a database, on axum and sqlx: two tenants, batching, pages, access checks, errors with codes |
| [Star Wars](starwars.md) | a larger graph: two tenants whose types refer to each other, pages, mutations, private data, request context |
| [`tutorials`](repo:examples/tutorials) | one short file for each topic, without a server: resolvers, batching, scopes, variables. Its types come from a build script |

All but the tutorials have the same layout: each crate in `modules/` has a part of the schema and its resolvers, and `src/` only has the app that runs them.

Start with the CLI starter for the basics, or with the blog app to copy something for a real service. The files of the tutorials are the shortest way to the answer to "how do I write a resolver that does this?":

- [`users.rs`](repo:examples/tutorials/src/users.rs): fields, nodes, interfaces, mutations, a shared database
- [`batching.rs`](repo:examples/tutorials/src/batching.rs): many nodes at once, and leaving out what nobody selects
- [`scopes.rs`](repo:examples/tutorials/src/scopes.rs): a schema for each kind of client
- [`variables.rs`](repo:examples/tutorials/src/variables.rs): variables in what a resolver requires

Their tests are next to them, in [`src/tests`](repo:examples/tutorials/src/tests).

## The code of these pages

The snippets in the concepts are not from the examples but from a crate of their own, [`site/snippets`](repo:site/snippets). Each page has one small service there, about a bookshop. `cargo test -p docs_snippets` compiles them, sends the requests that the pages show and compares the responses.
