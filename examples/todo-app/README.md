# Todo app

A list of tasks that you can use right away. The server has the page, the GraphQL API behind it and GraphiQL in one program. The page is plain HTML, CSS and JavaScript: no Node, no build step, and nothing loaded from elsewhere. Run it from the root of the repository:

```sh
cargo run -p todo_app
```

Open http://localhost:8080. `cargo run -p todo_app -- 3000` uses another port.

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
| `modules/tasks/schema/tasks.graphqls` | the type `Task`, two queries and two mutations |
| `modules/tasks/build.rs` | generates the Rust types of the schema into a file that an IDE can open |
| `modules/tasks/src/resolvers.rs` | a resolver for each field with `@resolver` |
| `modules/tasks/src/store.rs` | the tasks in memory |
| `src/main.rs` | the app: it composes the modules and starts the server |
| `src/server.rs` | the routes: the page, `/graphql` and `/graphiql` |
| `static/app.js` | the requests of the page, and what it does with the answers |
| `src/tests.rs` | sends the operations of `app.js` to the server |

- **A module for the tasks.** The crate `tasks` has the schema and all that is behind it. The app only calls `tasks::module()`.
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

Next: [`examples/blog-app`](../blog-app/README.md) has a database, batching, pages and access checks.
