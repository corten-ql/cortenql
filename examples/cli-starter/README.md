# Viaduct CLI starter

A small service with ten resolvers: those of the upstream starter, and some for books that share a database. Run these commands from the root of the repository.

Run a query and print the result:

```sh
cargo run -p cli_starter
cargo run -p cli_starter -- '{ greet(name: "Viaduct") }'
```

Start a server on port 8080. `serve 3000` uses another port:

```sh
cargo run -p cli_starter -- serve
```

Open http://localhost:8080/graphiql to try queries in the browser, or send one to `/graphql`:

```sh
curl http://localhost:8080/graphql -H 'Content-Type: application/json' \
  -d '{"query": "query ($name: String!) { greet(name: $name) }", "variables": {"name": "Viaduct"}}'
```

To add a field, put it in `schema.graphqls` with `@resolver`, and add a resolver with `#[resolver]` in one of the files in `src/resolvers`. It does not have to be listed anywhere. The service does not start if one is missing.
