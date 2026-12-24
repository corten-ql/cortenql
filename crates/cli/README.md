# The command cortenql

Creates services with [CortenQL](https://crates.io/crates/cortenql), a GraphQL framework for services that many teams contribute to, and adds modules to them.

```sh
cargo install cortenql-cli
```

The package is named `cortenql-cli`, and the command that it installs is `cortenql`. It needs Rust 1.89 or newer, as the services do.

Create a service and run it:

```sh
cortenql new my-app
cd my-app
cargo run
```

Open http://localhost:8080/graphiql and try `{ greeting }`. The service has one module, `modules/greetings`, with its part of the schema and its resolvers.

Add another module from any folder of the service:

```sh
cortenql add module films
```

This creates the crate `modules/films`, adds it to the dependencies in `Cargo.toml`, and adds `films::module()` to `compose` in `src/main.rs`. If the command refuses a name, it has changed nothing.

[cortenql.dev](https://cortenql.dev) explains how to write a schema and resolvers. This Apache-2.0 licensed project is a port of [Airbnb Viaduct](https://github.com/airbnb/viaduct) and is not affiliated with or endorsed by Airbnb.
