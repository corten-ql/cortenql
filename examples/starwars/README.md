# Star Wars

The demo app of upstream (`demoapps/starwars`) in Rust. Run it from the root of the repository:

```sh
cargo run -p starwars
```

Open http://localhost:8080/graphiql. `cargo run -p starwars -- 3000` uses another port.

## How the packages fit together

The host in `src/main.rs` selects scopes, installs the two resolver modules and starts HTTP. Each tenant owns its schema files and private implementation.

| Package | Owns |
| --- | --- |
| [filmography](modules/filmography) | Character and Film, mutations, archive client and in-memory data |
| [universe](modules/universe) | Planet, Species, Starship, Vehicle and the catalog client |
| [starwars_contract](modules/contract/src/lib.rs) | PageInfo, shared helpers and context types, FilmCastData and the generated schema |

Film references Planet and Planet references Film. The contract reads both tenants' SDL files in one `cortenql::schema!` call. It exports the generated Rust types to both libraries and `schema::SDL` to the host. Neither tenant imports its peer. A change to the shared schema can rebuild both tenants. Both resolver modules are required for this graph.

Add a schema file under its owner's `schema/` directory and list it once in the contract macro. Put resolvers in the owning library and declare their Rust module in `src/lib.rs`. The existing `tenant_module!` call collects them. Run `cargo test -p starwars` from the repository root.

Limits of this layout:

- The contract reads the SDL files of its sibling packages by relative path. That works in this checkout. To distribute the contract on its own, the seven files would have to be inside its package. All packages of the demo have `publish = false`.
- The schema is installed once on the builder, from `starwars_contract::schema::SDL`. `compose` is not used here: with a `Tenant` per module it would add the shared schema twice.
- Neither tenant can be left out, since each resolves fields of types that the other one returns.

For independently removable tenants with private generated types, see [Getting started](../../docs/getting-started.md#6-split-the-service-into-tenants).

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
