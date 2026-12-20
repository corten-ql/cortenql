# Tasks, with a page in the browser

A list of tasks that you can use right away. The server has the page, the GraphQL API behind it and GraphiQL in one program. The page is plain HTML, CSS and JavaScript: no Node, no build step, and nothing loaded from elsewhere. Run it from the root of the repository:

```sh
cargo run -p web_ui
```

Open http://localhost:8080. `cargo run -p web_ui -- 3000` uses another port.

## What you see

Three tasks, each with a checkbox and a title that you can edit in place, and `1 of 3 done` above them.

- Type a title at the bottom and press **Add**. The new task appears at the end.
- Tick a task. Its title is struck through and the count changes.
- Click a title, change it and press Enter.
- Press **Add** without a title. The server refuses that, and the page shows its message: "A task needs a title."
- Follow the link to GraphiQL to send requests of your own. Unlike the page, GraphiQL loads its scripts from the internet.

The tasks are in memory, so they start over with the server.

## How it works

| File | What it has |
| --- | --- |
| `schema.graphqls` | the type `Task`, two queries and two mutations |
| `src/tasks.rs` | the tasks in memory, and a resolver for each field with `@resolver` |
| `src/server.rs` | the routes: the page, `/graphql` and `/graphiql` |
| `static/app.js` | the requests of the page, and what it does with the answers |
| `src/tests.rs` | sends the operations of `app.js` to the server |

- **Shared state.** The resolvers get the tasks from the `Services` of their module, with `#[resolver(tasks)]`.
- **A field made of others.** `progress` requires `tasks { isDone }`. The engine resolves `tasks` once, although the page selects it too.
- **Errors.** A failed resolver does not fail the request. The response has the status 200, a null for the field and the error in `errors`, which is where the page looks. A `FieldError` has exactly the message that people should read.

These are the requests that the page makes. Try them in GraphiQL:

```graphql
query { progress tasks { id title isDone } }
mutation { addTask(title: "Read the README") { id } }
mutation { updateTask(id: "1", isDone: true) { title isDone } }
mutation { addTask(title: "") { id } }
```

Next: [`examples/backend`](../backend/README.md) has a database, batching, pages and access checks.
