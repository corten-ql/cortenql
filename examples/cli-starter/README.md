# CortenQL CLI starter

A small service: the four resolvers of the upstream starter, and ten more that say hello. Run these commands from the root of the repository.

Run a query and print the result:

```sh
cargo run -p cli_starter
cargo run -p cli_starter -- '{ greet(name: "CortenQL") }'
```

Start a server on port 8080. `serve 3000` uses another port:

```sh
cargo run -p cli_starter -- serve
```

Open http://localhost:8080/graphiql to try queries in the browser, or send one to `/graphql`:

```sh
curl http://localhost:8080/graphql -H 'Content-Type: application/json' \
  -d '{"query": "query ($name: String!) { greet(name: $name) }", "variables": {"name": "CortenQL"}}'
```

## Layout

| Path | What it has |
| --- | --- |
| `modules/greetings/schema/` | the schema |
| `modules/greetings/build.rs` | generates the Rust types of the schema into a file that an IDE can open |
| `modules/greetings/src/` | the resolvers. `cortenql::module!()` in `lib.rs` finds them and the schema |
| `src/` | the app: it composes the modules, runs queries and serves HTTP. It has no schema and no resolvers |

To add a field, put it in `modules/greetings/schema/greetings.graphqls` with `@resolver`, and add a resolver with `#[resolver]` in one of the files next to `lib.rs`. It does not have to be listed anywhere. The service does not start if one is missing.

For another subject, add a crate next to `greetings` and its `module()` to `compose` in `src/main.rs`. It needs a folder `schema`, a `build.rs` like that of `greetings` with `cortenql` in its `[build-dependencies]`, and `cortenql::module!();` in its `lib.rs`.
