# Star Wars

The demo app of upstream (`demoapps/starwars`) in Rust. Run it from the folder `examples` of the repository:

```sh
cargo run -p starwars
```

Open http://localhost:8080/graphiql. `cargo run -p starwars -- 3000` uses another port.

## How the packages fit together

| Package | Has |
| --- | --- |
| [filmography](modules/filmography) | characters and films, the residents of a planet, mutations and who may run them, the archive client and the data in memory |
| [universe](modules/universe) | planets, species, starships, vehicles and the catalog client |
| the app in `src/` | composes the modules, chooses the scopes and serves HTTP |

Each module has its schema in its folder `schema` and `cortenql::module!` in its `lib.rs`. To add a type, add a file to the folder. To add a resolver, write it with `#[resolver]` in any file of the module. What resolvers share, such as the data of the films, has `#[provide]` where it is defined, and a resolver takes it as a parameter.

A film refers to planets and a planet to films. Each module has the Rust types of both schemas, so neither imports the other. They share no Rust code at all. Neither can be left out, since each resolves fields of types that the other one returns.

## What it shows

- two modules, `filmography` and `universe`, that refer to each other only through the schema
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
- The residents of a planet are the characters with this homeworld, also new ones. Upstream has a fixed list, which breaks when one of them is deleted.
- `isAdult` is null if the birth year is missing or not a number with an era. Upstream says `false` for the one and fails for the other.
- Fields without a value are `null` in responses. Upstream leaves them out.
- Lists and their items are never null: a list without items is empty. Upstream allows null for both.
