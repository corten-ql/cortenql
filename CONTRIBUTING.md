# Contributing

## Build and test

```sh
cargo test                 # all crates and examples
cargo test -p cortenql_engine
cargo test -p cortenql_conformance   # generated requests, see conformance/suite/README.md
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo bench -p tutorials   # the benchmarks
```

The consumer in `fixtures/starwars` is a workspace of its own and not a member of the root one, so that it fails if a consumer would need more than the `cortenql` crate. Check it separately:

```sh
cargo test --manifest-path fixtures/starwars/Cargo.toml --workspace --locked
bash fixtures/consumer-checks.sh               # a copy outside the repository, incremental builds, compile errors
python3 .github/scripts/check_boundaries.py    # which package may depend on which
```

CI runs the format check, clippy, the tests, the docs and these three on every push.

## Where things go

- A change of behaviour belongs in the crate that owns it. `docs/architecture.md` says which crate does what.
- Put unit tests in `src/tests/` or beside the code they cover. Use `crates/cortenql/tests/` for public API integration tests and `fixtures/starwars/` for independent consumer checks.
- Something a service needs to call should be exported from `crates/cortenql`, and from its prelude if most services need it.
- A new dependency between framework packages needs a reason, and a change of the tables in `docs/architecture.md` and in `.github/scripts/check_boundaries.py`.
- The conformance tests are in `conformance/`, outside of `crates/`, which holds the framework and nothing else.
- The examples must keep running. `examples/starwars` has tests that send HTTP requests to its router.

## Generated code in the tests

`crates/codegen/testdata/*.rs` is generated from the schemas next to it, and the tests of the tenant crates include it. After a change to the generator, update it:

```sh
UPDATE_GENERATED=1 cargo test -p cortenql_codegen
```

## Behaviour compared to upstream

The engine follows Airbnb Viaduct at the commit named in `NOTICE`. If you change what a query returns or an error says, check what upstream does and note a deliberate difference in `docs/differences-from-upstream.md`.

## Style

- `rustfmt` with the settings in `rustfmt.toml` (lines up to 120 characters)
- short doc comments that say what a reader cannot see from the code
- errors are `cortenql::Throwable`; a resolver returns `cortenql::Result<T>`
