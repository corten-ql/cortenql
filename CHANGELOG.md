# Changelog

## Unreleased

### Added
- The `cortenql` package and library, for Rust 1.89 and newer.
- `schema!`, `Tenant` and `compose` support independent tenants without consumer build scripts.
- `Cortenql`, an alias of `StandardViaduct`, in the `cortenql` crate and its prelude.
- The `cortenql` crate, which re-exports what a service needs and has a prelude.
- `#[resolver]` and `tenant_module!`, which register resolvers without a list.
- The examples `cli-starter`, `starwars` and `tutorials`.
- Benchmarks of the engine in `examples/tutorials/benches`.
- CI, `rustfmt` and `clippy` settings, and the documents in `docs/`.

### Changed
- The project is named Cortenql. The packages were `viaduct-rs` and `viaduct_*` and are now `cortenql` and `cortenql_*`, and services import `cortenql` in place of `viaduct`. Types that are named after upstream keep their names, and so do directives, metrics and messages.
- The workspace has nine crates in place of one for each module of upstream.
- Tenant modules are Rust values that a service passes to its builder. Loading modules, schema files and `scopes.yaml` from resources is gone.
- The modules of the engine are grouped by what they do, and most of them are private.

### Fixed
- Linking multiple versions of the same tenant keeps their registrations separate.
- Required selections that define their own fragment can use the named fragments of their module.
- A request with a selective resolver is freed at its end.
- A request on several threads is freed at its end, also if a field failed or background work was cancelled.
- A denied access check on a node that cannot be loaded fails its field and not the whole response.
- A selective resolver finds its data again below an argument with a whole `BigDecimal` from a variable.
- A variable with a wrong `DateTime`, `@oneOf` input or unknown input field gives a response with an error.

## 0.1.0

The port of the current engine of Airbnb Viaduct: schema handling, planning, execution, batching, selective resolvers, incremental delivery, scopes, the tenant API and code generation, with the tests of upstream.
