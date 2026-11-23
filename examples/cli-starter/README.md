# Viaduct CLI starter

A small service with three queries and a mutation. Run these commands from the root of the repository.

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

To add a field, put it in `schema.graphqls` with `@resolver`, and add a resolver in `src/resolvers.rs`. The service does not start if one is missing.
