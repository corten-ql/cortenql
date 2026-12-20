# A backend with a database

A blog with authors, posts and comments, on the stack of a typical Rust backend: axum, tokio, sqlx with SQLite, and tracing. Two tenant modules contribute to one schema. Run it from the root of the repository:

```sh
cargo run -p backend
```

Open http://localhost:8080/graphiql. There is nothing to install or start besides Rust and a C compiler, which builds SQLite. The data is in memory and starts with some posts.

| Variable | Default | |
| --- | --- | --- |
| `ADDRESS` | `127.0.0.1:8080` | where the server listens |
| `DATABASE_URL` | `sqlite::memory:` | `sqlite:blog.db` keeps the data in a file, which is created |
| `RUST_LOG` | `info,tower_http=debug` | what is logged. `sqlx=debug` adds every SQL statement |

Ctrl+C or SIGTERM stops the server after it has answered the requests that it already has.

## Layout

| Path | What it has |
| --- | --- |
| `schema/accounts.graphqls`, `src/accounts.rs` | the tenant module `accounts`: the type `Author` |
| `schema/blog.graphqls`, `src/blog/` | the tenant module `blog`: posts, comments, and the field `postCount` that it adds to `Author` |
| `src/main.rs` | the schema of both, the service made of them, start and shutdown |
| `src/access.rs` | who the client is, and which fields need that |
| `src/errors.rs` | what clients learn about a failure |
| `src/database.rs`, `migrations/` | the pool, and the tables with the demo data |
| `src/server.rs`, `src/config.rs` | HTTP, and the environment variables |
| `src/tests.rs` | HTTP requests to the router |

The modules do not use each other's code. A post refers to an author by ID, and the engine asks `accounts` for it. In a larger service each module would be a crate, as in [`examples/starwars`](../starwars/README.md).

## What to try

**One statement per batch.** This asks for the posts, their authors, their comments and the authors of those:

```graphql
{
  posts {
    edges { node {
      byline
      author { name postCount }
      comments { text author { name } }
    } }
  }
}
```

It runs at most five SQL statements, whether there are two posts or a hundred. Without batching, each post and each comment would need some of its own. Start the server with `RUST_LOG=sqlx=debug` to see them. `BatchNodeResolver` in `src/accounts.rs` and `BatchFieldResolver` in `src/blog/comments.rs` get everything that waits for them at once, and a test counts the statements.

**Required selections.** `byline` is made of the title and the name of the author. Its resolver in `src/blog/posts.rs` says so with `Requirements::object("title author { name }")`. The client does not have to select them, and an author that is needed twice is loaded once.

**Pages.** Put the `endCursor` of one page into `after` to get the next one:

```graphql
{ posts(first: 2) { edges { node { title } } pageInfo { hasNextPage endCursor } } }
```

The resolver reads only that page from the database. `ConnectionBuilder` makes the edges and cursors.

**Global IDs.** Copy the `id` of a post or an author. `node` finds it, whatever its type:

```graphql
query ($id: ID!) { node(id: $id) { id ... on Post { title } ... on Author { name } } }
```

**Access checks.** Emails and mutations are for authors who are signed in. The header `x-author-id` stands for that, so add `{"x-author-id": "1"}` under *Headers* in GraphiQL:

```graphql
mutation { createPost(input: { title: "Hello", body: "My first post" }) { id byline } }
```

Without the header you get an error with the code `UNAUTHENTICATED`, and nothing is written. `AccessChecks` in `src/access.rs` lists the guarded fields, and the resolvers do not check anything themselves. With curl:

```sh
curl http://localhost:8080/graphql -H 'Content-Type: application/json' -H 'x-author-id: 1' \
  -d '{"query": "{ posts(first: 1) { edges { node { author { name email } } } } }"}'
```

**Errors.** Publish a post with an empty title. The error has a message for people and a code for programs. By default, the text of every error reaches the client, so `src/errors.rs` logs failures of the database and only tells the client that something went wrong.
