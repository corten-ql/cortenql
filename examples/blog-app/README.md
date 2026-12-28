# Blog app

A blog with authors, posts and comments, on the stack of a typical Rust backend: axum, tokio, sqlx with SQLite, and tracing. Two modules contribute to one schema. Run it from the folder `examples` of the repository:

```sh
cargo run -p blog_app
```

Open http://localhost:8080/graphiql. There is nothing to install or start besides Rust and a C compiler, which builds SQLite. The data is in memory and starts with some posts.

| Variable | Default | |
| --- | --- | --- |
| `ADDRESS` | `127.0.0.1:8080` | where the server listens. It only answers requests for `localhost` and `127.0.0.1`: for another name, change `only_this_computer` in `src/server.rs` |
| `DATABASE_URL` | `sqlite::memory:` | `sqlite:blog.db` keeps the data in a file, which is created |
| `RUST_LOG` | `info,tower_http=debug` | what is logged. `sqlx=debug` adds every SQL statement |

Ctrl+C or SIGTERM stops the server after it has answered the requests that it already has.

## Layout

| Path | What it has |
| --- | --- |
| `modules/accounts/` | the type `Author`, and `viewer`, the author who sent the request |
| `modules/posts/` | posts, comments, and the field `postCount` that it adds to `Author` |
| `errors/` | the errors that clients get, the only Rust code that the modules share |
| `src/main.rs` | the service made of the modules, start and shutdown |
| `src/access.rs` | who the client is, and which fields need that |
| `src/database.rs`, `migrations/` | opens the database, and the tables with the demo data |
| `src/server.rs`, `src/config.rs` | HTTP, and the environment variables |
| `src/tests.rs` | HTTP requests to the router |

Each module is a crate with its schema in the folder `schema`, and `cortenql::module!()` finds the schema and the resolvers. The app gives both the connection pool, and each has the SQL for its own tables. Neither module uses the other's code. The types of posts and authors refer to each other, and each module has the Rust types of both schemas. A post refers to an author by ID, and the engine asks `accounts` for it.

## What to try

**One statement per batch.** This asks for the posts, their authors, their comments and the authors of those:

```graphql
{
  posts {
    edges { node {
      byline
      author { name postCount }
      comments { edges { node { text author { name } } } }
    } }
  }
}
```

It runs at most five SQL statements, whether there are two posts or a hundred. Without batching, each post and each comment would need some of its own. Start the server with `RUST_LOG=sqlx=debug` to see them. `author_node` in `modules/accounts/src/lib.rs` and `comments_of_post` in `modules/posts/src/comments.rs` get everything that waits for them at once, and a test counts the statements.

**Required selections.** `byline` is made of the title and the name of the author. Its resolver in `modules/posts/src/posts.rs` says so with `#[resolver(object = "title author { name }")]`. The client does not have to select them, and an author that is needed twice is loaded once.

**Queries between modules.** `createPost` needs to know who the client is, which only `accounts` knows. So `viewer_key` in `modules/posts/src/lib.rs` runs the query `{ viewer { id } }` within the same request. It gets the author through the schema, like a client, and needs no code of the other module. Clients can select `viewer` too:

```graphql
{ viewer { name email postCount } }
```

**Pages.** Put the `endCursor` of one page into `after` to get the next one:

```graphql
{ posts(first: 2) { edges { node { title } } pageInfo { hasNextPage endCursor } } }
```

The resolver reads only that page from the database. The comments of a post have pages too, and one statement reads the first page for all posts. A page has at most 100 items. The cursor of an item is its primary key and not its position, so a new post does not move the pages after it. `Page` in `modules/posts/src/lib.rs` has more about this.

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

**Errors.** Publish a post with an empty title. The error has a message for people and a code for programs. By default, the text of every error reaches the client, so `errors/src/lib.rs` logs failures of the database and only tells the client that something went wrong.
