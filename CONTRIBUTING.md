# Contributing

## Build and test

```sh
cargo test                 # all crates and examples
cargo test -p cortenql_engine
cargo test -p cortenql_conformance   # generated requests, see conformance/suite/README.md
cargo test -p cortenql_parity        # recorded answers of Viaduct, see conformance/parity/README.md
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo bench -p tutorials   # the benchmarks
```

Two scripts check what the tests cannot:

```sh
bash .github/scripts/check_consumer.sh         # a copy of the CLI starter outside the repository, incremental builds, compile errors
python3 .github/scripts/check_boundaries.py    # which package may depend on which
```

The first one fails if a project needs more than the `cortenql` crate. CI runs the format check, clippy, the tests, the docs and these two on every push.

## Where things go

- A change of behaviour belongs in the crate that owns it. `docs/architecture.md` says which crate does what.
- Put unit tests in `src/tests/` or beside the code they cover. Use `crates/cortenql/tests/` for public API integration tests and `.github/scripts/check_consumer.sh` for what only a project outside the repository can show.
- Something a service needs to call should be exported from `crates/cortenql`, and from its prelude if most services need it.
- A new dependency between framework packages needs a reason, and a change of the tables in `docs/architecture.md` and in `.github/scripts/check_boundaries.py`.
- The conformance tests are in `conformance/`, outside of `crates/`, which holds the framework and nothing else.
- The examples must keep running. `examples/starwars` has tests that send HTTP requests to its router.

## Generated code in the tests

`crates/codegen/testdata/*.rs` is generated from the schemas next to it, and the tests of the tenant crates include it. After a change to the generator, update it:

```sh
UPDATE_GENERATED=1 cargo test -p cortenql_codegen
```

## The documentation site

The concepts are explained in `site/src`, with code from the crate `site/snippets`. The tests of the workspace run that code and compare the responses that the pages show. `bash tools/build-site.sh` builds the site and checks its links, and [docs/site.md](docs/site.md) has the details. If you change a public API or a response, the pages change with it.

## Behaviour compared to upstream

The engine follows Airbnb Viaduct at the commit named in `NOTICE`. If you change what a query returns or an error says, check what upstream does and note a deliberate difference in `docs/differences-from-upstream.md`.

The parity and conformance tests protect what was ported. They say nothing about a feature that Viaduct does not have, so their success is no evidence that it works:

- **A new feature** comes with tests of its own. If the GraphQL specification says how it behaves, as for subscriptions, extend the model in `conformance/model` as well. It cannot be in the app of `conformance/parity`, whose schema has to run on Viaduct.
- **Another way to write or set up the same thing** leaves the recorded answers as they are.
- **A deliberate difference** in an answer that Viaduct gives as well is decided by the maintainer before the tests change. After that, add it to `docs/differences-from-upstream.md` and to the known differences of the test that fails, in the same pull request.

## Style

- `rustfmt` with the settings in `rustfmt.toml` (lines up to 120 characters)
- short doc comments that say what a reader cannot see from the code
- errors are `cortenql::Throwable`; a resolver returns `cortenql::Result<T>`
