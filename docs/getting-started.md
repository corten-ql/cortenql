# Getting started

**1. Install the command.** You need [Rust](https://rustup.rs) 1.89 or newer.

```sh
cargo install cortenql-cli
```

**2. Create a service and run it.**

```sh
cortenql new my-app
cd my-app
cargo run
```

Open http://localhost:8080/graphiql and send `{ greet(name: "World") }`. The `data` of the answer is:

```json
{"greet":"Hello, World!"}
```

**3. Look at the schema** in `modules/greetings/schema/greetings.graphqls`. Every `.graphqls` file in the folder `schema` is found by itself, and `@resolver` marks the fields that have code. This is the field that you sent:

```graphql
extend type Query {
  greet(name: String!): String! @resolver
}
```

**4. Look at its resolver** in `modules/greetings/src/lib.rs`. `cortenql::module!()` makes the Rust types from the schema and finds your resolvers. For a field of your own, add it to the schema with `@resolver`, and write a function like this one:

```rust
#[resolver]
async fn greet(ctx: FieldContext<query::Greet>) -> FieldResult<query::Greet> {
    Ok(format!("Hello, {}!", ctx.arguments().name()?))
}
```

**5. Add a module** for the next subject. It gets a schema and resolvers of its own in `modules/films`, and the app serves it after the next `cargo run`.

```sh
cortenql add module films
```

Next: look at [the examples](../examples), or add CortenQL to a project that you have with `cargo add cortenql`, as [its page on crates.io](https://crates.io/crates/cortenql) shows.
