# Cortenql

Cortenql lets several teams build one GraphQL service. Each team owns a Rust library with its schema and resolvers. The host selects the libraries to serve.

A Rust port of the original engine of [Airbnb Viaduct](https://github.com/airbnb/viaduct/tree/d5f17d42d3683b207a495b6b54f209517aafe463). It is not affiliated with or endorsed by Airbnb, and it has not been used in production.

## Try it

Run the [standalone Star Wars app](fixtures/starwars/README.md) from the repository root.

```sh
cargo run --manifest-path fixtures/starwars/Cargo.toml --locked
```

The host queries `{ hero planet }`. Two independent libraries supply the response.

```json
{"hero":"Leia","planet":"Alderaan"}
```

Follow [Getting started](docs/getting-started.md) to build your own service. For a graph where types reference each other across libraries, see the [full Star Wars demo](examples/starwars/README.md).

## Writing a service

Start the characters tenant with a field in `schema/query.graphqls`.

```graphql
extend type Query {
  hero: String! @resolver
}
```

`src/lib.rs`:

```rust
use cortenql::prelude::*;

mod generated {
    cortenql::schema!("schema/query.graphqls");
}

struct Lookup;

#[resolver]
impl FieldResolver<generated::query::Hero> for Lookup {
    async fn resolve(&self, _: FieldContext<generated::query::Hero>) -> Result<String> {
        Ok("Leia".into())
    }
}

pub fn module() -> Result<Tenant> {
    Ok(Tenant::new(generated::SDL, tenant_module!("characters")?))
}
```

The host composes the tenants that it wants, and runs operations:

```rust
use cortenql::prelude::*;

let service: Cortenql = compose([characters::module()?, planets::module()?])?.build().await?;
let response = service.execute(ExecutionInput::new("{ hero planet }"), &SchemaId::Base).await?;
```

`schema!` generates the Rust types at compile time and keeps the schema text as `SDL`. `#[resolver]` registers a resolver, and `tenant_module!` collects the resolvers of its Rust module and the modules below it. The service still builds and validates the whole schema when it starts, and plans and executes each request at run time.

### Installation

The public package and its Rust library are both named **`cortenql`**. Types that come from upstream keep their names, so that the sources can be compared: `Cortenql` is an alias of `StandardViaduct`. Use Rust 1.89 or newer for consumers and current stable Rust for development.

After the first release, add `cortenql = "0.1"` under `[dependencies]` or run `cargo add cortenql`. The [package quickstart](crates/viaduct/README.md) includes a complete application.

- **One framework dependency.** Import the library with `use cortenql::prelude::*;`. Generated code uses `::cortenql`. If your manifest uses another alias such as `graph`, add `extern crate graph as cortenql;` at your crate root.
- **Declared in each package that uses it.** A workspace names the source once under `[workspace.dependencies]`, and the host and every tenant have `cortenql.workspace = true`.
- **Application dependencies.** The host starts an async runtime such as Tokio. Add an HTTP server such as Axum to serve requests over the network.

```toml
[workspace.dependencies]
cortenql = { path = "../cortenql/crates/viaduct" }
```

Until publication, use the checkout path above. See the [release checks](docs/release.md) for local verification.

### Two ways to compose

| | Independent tenants | A shared schema |
| --- | --- | --- |
| When | tenants do not refer to each other's types | types of tenants refer to each other |
| Types are generated | in each tenant, from its own files | once, in a contract crate that lists all files |
| The host calls | `compose([a::module()?, b::module()?])` | `Cortenql::builder()` with the contract's `SDL` and `load_modules` |
| Leaving a tenant out | removes its fields and resolvers | is not possible: the graph needs all of it |
| Example | [fixtures/starwars](fixtures/starwars/README.md) | [examples/starwars](examples/starwars/README.md) |

[Getting started](docs/getting-started.md) goes through a first service step by step.

`examples/cli-starter` is a small service that you can run, with a GraphQL server:

```sh
cargo run -p cli_starter -- serve
```

`examples/starwars` is the larger demo of upstream, with two tenant modules, batching, pages, scopes and mutations.

`examples/tutorials` has the advanced topics, and generates its types in a build script with `cortenql_codegen` for services that want the generated files on disk: resolvers, mutations, batching, scopes and variables. Resolvers that need something, like a database, get it from the services of their module with `#[resolver(database)]`. `TenantModule::with_field` and its siblings register a resolver by hand, as the tests do.

## Layout

```
crates/
  viaduct/         what a service depends on: re-exports of the crates below, and a prelude
  errors/          the errors that the other crates share
  graphql/         GraphQL documents and schemas, and the checks of Cortenql's schemas
  engine/          planning and executing operations, with its async results and batching
  service/         the public API of a service and its setup
  tenant_api/      what resolver authors use
  tenant_runtime/  runs the resolvers of tenant modules on the engine
  codegen/         generates Rust types for schema! and build scripts
  macros/          schema! and the #[resolver] attribute
fixtures/          a consumer workspace of its own with two tenant crates, and the checks that copy it
examples/          services that you can run, the tutorials and the benchmarks
docs/              getting started, the architecture, and the differences from upstream
```

[The architecture](docs/architecture.md) describes what each crate does, which crate may depend on which, and how a request runs.

Most unit tests live under `src/tests/` or beside the code they cover. [Facade integration tests](crates/viaduct/tests/compose.rs) exercise the public API from a separate crate.

## Status

Every crate is ported from the Kotlin source, together with its tests:

```sh
cargo test
```

`cargo bench -p tutorials` measures whole operations.

[Differences from upstream](docs/differences-from-upstream.md) has the full list. Left out on purpose:

- Engine 2, and the flags that choose between engines
- the Java API, the other demo apps, Gradle plugins, build logic and experimental `x` modules
- the bytecode generators and the Kotlin compiler plugin, which the generator in `crates/codegen` replaces
- what only those used: the binary schema format, the schema builder and the converters to graphql-java schemas
- loading modules, schema files and `scopes.yaml` from class path resources, and the injectors of the JVM: modules are Rust values, and the scopes are those that the schema uses
- the generators of random schemas and values (`shared/arbitrary`) and the JVM benchmarks

## Porting reference

The ignored `.port` folder is local only. It holds the pinned Kotlin source (`upstream`), the untouched draft (`draft/mechanical`) and the crates that were taken out (`removed`).

Licensed under Apache 2.0, like the original. See LICENSE and NOTICE. This project is not affiliated with Airbnb.
