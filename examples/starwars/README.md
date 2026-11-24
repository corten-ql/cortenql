# Star Wars

The demo app of upstream (`demoapps/starwars`) in Rust. Run it from the root of the repository:

```sh
cargo run -p starwars
```

Open http://localhost:8080/graphiql. `cargo run -p starwars -- 3000` uses another port.

## What it shows

- two tenant modules, `filmography` and `universe`, that refer to each other only through the schema
- batching, pages in both directions, nodes by ID, fields that need other fields, private backing data
- queries and mutations that run another one
- a schema for each kind of client: `/graphql` has the public one, and `/extras/graphql` also has the fields with the scope `extras`
- request context: mutations need the header `security-access: admin`

```sh
curl http://localhost:8080/graphql -H 'Content-Type: application/json' -H 'security-access: admin' \
  -d '{"query": "mutation { createCharacter(input: { name: \"Chewbacca\" }) { id displayName } }"}'
```

## Differences from upstream

- `limit` also works on the lists of films and planets, and planets have their climates and terrains. Upstream ignores the one and leaves out the other.
- A character is only added to a film if both exist, and deleting a character removes it from all films.
- Fields without a value are `null` in responses. Upstream leaves them out.
