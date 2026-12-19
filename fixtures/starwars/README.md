# A standalone Star Wars consumer

This directory is its own Cargo workspace. The host links two tenant libraries. Each library has its own schema, generated Rust module and private resolver named `Lookup`. Neither library depends on the other.

```text
Cargo.toml                         host and workspace dependencies
src/main.rs                        composition and query
src/tests.rs                       acceptance tests
characters/
  Cargo.toml
  schema/query.graphqls            owns Query.hero
  src/generated/mod.rs             declares the private generated module
  src/lib.rs                       registers Lookup and exports module()
planets/
  Cargo.toml
  schema/query.graphqls            owns Query.planet
  src/generated/mod.rs             declares the private generated module
  src/lib.rs                       registers Lookup and exports module()
```

From this directory run `cargo run` to query `{ hero planet }`. Expect Leia and Alderaan. Run `cargo test --workspace --locked` to check both the combined service and a characters-only service while both libraries are linked.

## Use this layout in another repository

1. Copy this workspace. Its only reference to the framework checkout is the `viaduct` path in the root manifest. Point it at your checkout of `crates/viaduct`. Once the changes are pushed, you can use the Git dependency below instead. Regenerate the lockfile after changing source.
2. Each tenant inherits `viaduct.workspace = true`. The host also uses Tokio to run asynchronous operations. Generated code uses `::viaduct`. If you rename the dependency to `graph`, add `extern crate graph as viaduct;` at the crate root.
3. For a new tenant, copy `characters/`, change the package name, field, generated marker and tenant name, then add the package to the workspace members and host dependencies. Add its `module()?` to the host's `compose` call.

```toml
[workspace.dependencies]
viaduct = { package = "viaduct-rs", git = "https://github.com/kristileka/viaduct-rs", rev = "<a revision that has schema!, Tenant and compose>" }
```

The tenant declares its inputs once in `src/generated/mod.rs`, relative to its own manifest.

```rust
viaduct::schema!("schema/query.graphqls");
```

Commit the macro invocation. The generated types exist only in the compiler. List additional files as arguments in the same call. Cargo tracks changes to listed files. The tenant returns `Tenant::new(generated::SDL, tenant_module!("characters")?)` so the host can select the schema and resolvers together.

From the root of the framework checkout, `bash fixtures/consumer-checks.sh` copies this workspace to a temporary directory, points it at the checkout by an absolute path and checks it there: the tests, a change to a second schema file without a clean build, and the compiler's messages for mistakes such as a missing schema file or a resolver for a field that does not exist.

Each tenant must generate against a complete schema fragment plus Viaduct defaults. For types that refer to each other across tenants, use the [full demo's shared contract](../../examples/starwars/README.md).
