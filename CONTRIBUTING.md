# Contributing

## Build and test

```sh
cargo test                 # all crates and examples
cargo test -p viaduct_engine
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo bench -p tutorials   # the benchmarks
```

CI runs the format check, clippy, the tests and the docs on every push.

## Where things go

- A change of behaviour belongs in the crate that owns it. `docs/architecture.md` says which crate does what.
- Tests are in `src/tests/` of the crate, in a file named after what they cover.
- Something a service needs to call should be exported from `crates/viaduct`, and from its prelude if most services need it.
- The examples must keep running. `examples/starwars` has tests that send HTTP requests to its router.

## Generated code in the tests

`crates/codegen/testdata/*.rs` is generated from the schemas next to it, and the tests of the tenant crates include it. After a change to the generator, update it:

```sh
UPDATE_GENERATED=1 cargo test -p viaduct_codegen
```

## Behaviour compared to upstream

The engine follows Airbnb Viaduct at the commit named in `NOTICE`. If you change what a query returns or an error says, check what upstream does and note a deliberate difference in `docs/differences-from-upstream.md`.

## Style

- `rustfmt` with the settings in `rustfmt.toml` (lines up to 120 characters)
- short doc comments that say what a reader cannot see from the code
- errors are `viaduct::Throwable`; a resolver returns `viaduct::Result<T>`
