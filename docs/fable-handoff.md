# CortenQL implementation brief for Fable

## Assignment

Take the current working tree through a verified consumer integration. Use the small Star Wars app as the acceptance test. Preserve behavior in the full demo and the Kotlin parity suite. Deliver reviewable changes and test evidence. Leave final API review, optional reorganizations and release approval to the maintainer and Codex.

Read this entire brief, `CONTRIBUTING.md`, `NOTICE`, `docs/architecture.md` and both Star Wars READMEs first. The handoff includes local edits, moved files and untracked directories. Inspect `git status --short --untracked-files=all` and `git diff` before editing. Do not reset, clean, revert, stage unrelated work, publish, push or regenerate the port. If working from a different checkout, verify that it contains the current fixture, demo modules and facade changes. If they are absent, explicitly identify the mismatch and use the target below as the implementation specification.

## What already exists in the handoff

- The root is a virtual Cargo workspace. It has nine framework packages, three example applications and three packages under the full Star Wars application. The independent consumer workspace is excluded from the root.
- The current draft adds `cortenql::schema!`, `Tenant` and `compose`, changes the starter, splits the full demo and adds a consumer CI test. Look for these before implementing anything twice.
- Locked Cargo metadata for Linux and formatting passed during preparation. Compilation, Clippy, rustdoc, runtime tests and packaging were **not** verified. Treat the draft as unproven. Record initial failures separately from later changes.
- The Rust service still builds and validates a schema at startup and plans and executes GraphQL requests at runtime. Compile-time schema generation produces types, field markers and embedded SDL. Do not claim that it eliminates the runtime. Engine 2 and new execution semantics are outside scope.

## Architectural decision

Keep a single flat `crates/` directory and the existing package names. Cargo accepts member paths and globs, including nested paths. The directory label is conventional. A crate boundary earns its place through dependency direction, compilation role or a distinct API. A folder grouping alone enforces none of these. See [Cargo workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html) and [Cargo targets](https://doc.rust-lang.org/cargo/reference/cargo-targets.html).

Use this map in contributor documentation. The left column is the existing directory under `crates/`. Dependency entries cover direct CortenQL production dependencies, excluding development dependencies. The package name is `cortenql_<directory>` except for the facade itself.

| Directory | Owns | Direct internal dependencies |
| --- | --- | --- |
| cortenql | Consumer imports, prelude, tenant composition | engine, errors, graphql, macros, service, tenant_api, tenant_runtime |
| service | Startup, schema registry, scopes, request API | engine, errors, graphql |
| tenant_runtime | Registration, services, adapters into engine executors | engine, errors, graphql, macros, tenant_api |
| tenant_api | Resolver traits, contexts, generated type support | engine, errors, graphql |
| engine | Planning, execution, batching, wiring | errors, graphql |
| graphql | SDL, schema model, coercion, validation, scopes | errors |
| errors | Shared errors and exception behavior | none |
| macros | Compiler-side schema and resolver macros | codegen |
| codegen | Rust generation for macros and build scripts | errors, graphql |

Keep code generation on the build host. Preserve the separate proc-macro target. Keep the service independent of tenant implementation crates and the engine independent of the service, tenant layers and examples. Keep examples out of all framework dependencies. Do not merge packages, rename packages, introduce new layers, change edition or MSRV, or split the engine as part of this task. There are relative test includes into `crates/codegen/testdata` and generated references to facade paths. Preserve both.

### Target tree

```text
Cargo.toml, Cargo.lock               framework workspace
crates/                              nine packages as above
docs/                                user and contributor guides
examples/
  cli-starter/                       simplest HTTP service
  tutorials/                         advanced usage and build-script coverage
  starwars/
    Cargo.toml
    src/                             composition, HTTP, end-to-end tests
    modules/
      contract/                      shared Rust types and PageInfo SDL
      filmography/                   Character and Film SDL, private implementation
      universe/                      Planet, Species, Starship, Vehicle SDL, private implementation
fixtures/starwars/                   independently resolved consumer workspace
  Cargo.toml, Cargo.lock
  src/main.rs                        composition and consumer tests
  characters/
    Cargo.toml
    schema/query.graphqls
    src/generated/mod.rs
    src/lib.rs
  planets/                           same layout as characters
```

Keep the separate consumer workspace. A successful root test can mask missing consumer dependencies through feature unification. Leave the fixture out of root membership and run its checks explicitly. Leave local build output, IDE files, ignored port sources and personal settings untouched.

## Work order

### 1. Establish the baseline and write the tests first

Run the commands under Verification. Save the first failing diagnostics, including the failing package. If the draft cannot compile, make the smallest correction necessary to reach the behavioral tests. Separate these fixes from file moves. Check existing coverage before adding tests. For each new behavior, reproduce the defect or show the test already passes. Never weaken the existing response assertions, snapshot checks, scope rules or strict resolver validation to obtain a green build.

### 2. Make the independent consumer the reference implementation

The root manifest of the consumer should declare one framework source under `[workspace.dependencies]`.

```toml
[workspace.dependencies]
cortenql = { path = "../../crates/cortenql" }
```

Each consuming package uses `cortenql.workspace = true`. The host depends on both tenant libraries and an async runtime. Each tenant should require only the facade for this example. No direct internal framework dependencies, build dependency, framework CLI, build script, network service, environment-specific absolute path or repository source include. Keep the name `cortenql` for generated paths. Document that dependency renaming is unsupported unless separately implemented and tested.

Each tenant owns its schema, private resolver, optional per-tenant services and private `generated` module. Each `src/generated/mod.rs` contains only the declaration and any necessary documentation.

```rust
cortenql::schema!("schema/query.graphqls");
```

The characters tenant extends Query with `hero: String! @resolver`. Its resolver returns Leia. The planets tenant extends Query with `planet: String! @resolver` and returns Alderaan. Both can use the same private Rust identifier `Lookup`. Each public library entry point returns a schema and its resolver registrations together.

```rust
pub fn module() -> cortenql::Result<cortenql::Tenant> {
    Ok(cortenql::Tenant::new(generated::SDL, cortenql::tenant_module!("characters")?))
}
```

The host should need only the following framework code to compose both tenants.

```rust
use cortenql::prelude::*;

let service = compose([characters::module()?, planets::module()?])?.build().await?;
let response = service.execute(ExecutionInput::new("{ hero planet }"), &SchemaId::Base).await?;
```

The host should never enumerate SDL files, import a resolver, discover all linked tenants automatically or build a shared database for unrelated tenants. A new independent tenant should require a new library, workspace membership, host dependency and one explicit composition entry. The developer supplies the schema and resolvers. No framework edit should be necessary.

### 3. Harden schema generation and composition

Start in `crates/macros/src/lib.rs`, `crates/codegen/src/lib.rs`, `crates/cortenql/src/lib.rs` and `crates/tenant_runtime/src/registration.rs`.

- Keep the single- and multiple-file macro forms, including a trailing comma. Resolve literal UTF-8 paths from the invoking package manifest. Reject absolute paths and missing inputs with an actionable diagnostic. Preserve relative sibling paths used by the full contract. Never scan the whole repository.
- Ensure listed files are tracked by stable Rust, including edits to a non-first file without a clean rebuild. Newly created files must be explicitly listed. Use the same ordered, newline-separated text for generation and runtime. Cover a file ending in a GraphQL comment without a trailing newline. Preserve useful filenames and locations in diagnostics. Do not silently ignore malformed SDL.
- Emit the generated public types and `SDL` inside the caller's module. No writes into application source. Keep `cortenql_codegen::generate_from_files` working for tutorials and preserve the internal generation path used by golden tests. Centralize facade path rendering. Avoid adding any more global string replacements. If changing rendering, verify that literals and backing type paths survive unmodified.
- Keep the public signatures of `Tenant::new` and `compose`. Preserve input order and pass the combined schema and scoped resolver sets through the existing service builder. Preserve builder options such as MAT and instrumentation. Document that setting a replacement schema on that builder overrides the composed schema.
- Reject duplicate tenant identities in the new composition path, with the tenant name in the error. Reuse existing validation for conflicting SDL and duplicate resolver ownership where possible. Fail by service startup at the latest. Never silently overwrite a field. Preserve valid separate extensions of Query. Do not change the existing low-level builder's compatibility semantics.
- Verify that registration matches the exact Rust module or a descendant separated by `::`. A matching string prefix alone is insufficient. Keep registrations scoped to selected tenants even when other tenant crates are linked. Scoped services of the same Rust type must be resolved from each tenant's own `Services`. If the current registration mechanism cannot distinguish two crate versions with identical module paths, document the limitation for review. Avoid redesigning inventory without a failing case.
- Preserve compile-time validation of marker types and resolver signatures. Keep missing resolver, missing dependency and schema composition errors distinguishable. Surface errors through existing `Result` and `Throwable` conventions. No new consumer-facing panics or blanket lint suppression.

### 4. Finish the full Star Wars migration

The full demo is a connected graph. Film refers to Planet and Planet refers back to Film. A tenant that references an external type cannot generate a complete typed API from its own incomplete fragment. Keep one shared generated schema for this graph. Do not generate duplicate definitions, use stubs, or introduce a cycle between tenant crates.

- `filmography` owns Character and Film schema files, character data, archive integration, mutations, fragments, field and node resolvers.
- `universe` owns Planet, Species, Starship and Vehicle schema files, catalog data and resolvers.
- `starwars_contract` owns PageInfo, the single ordered list of seven inputs, shared context and shared Rust types needed by generation. Verify the `@backingData` path for FilmCastData resolves in the generating crate and that the field remains hidden from clients. Keep concrete clients, databases, resolver implementations and business rules out of the shared crate. Avoid expanding a generic common module. Group existing helpers by purpose if moving them improves ownership.
- Each resolver package depends on the facade and contract, with no dependency on its peer or host. Expose the module factory and keep implementation modules private. The host installs the schema once, loads both modules, configures MAT and both scope sets, serves HTTP and owns the existing HTTP tests. Do not append the same contract twice through `compose`.
- Keep `cargo run -p starwars`, existing ports, routes, GraphiQL, request headers, JSON shapes, error behavior, pagination, mutation authorization, fragments, node IDs, batching and both schema scopes intact. Preserve all existing assertions. Add a nested cross-tenant operation in both directions if missing. Confirm a shared schema edit reaches both consumers.
- Keep this demo publish-disabled. Reading sibling SDL files works within the checkout. A distributable contract package would have to include those sources. Document that limitation. The connected demo does not promise independent tenant removal.

### 5. Simplify the public surface people see

The draft examples still contain many imports through `cortenql::tenant_api`, `cortenql::tenant_runtime` and `cortenql::service`. Migrate ordinary example code to the existing facade and prelude. Use explicit imports when glob imports cause ambiguity. Make a small, additive re-export only where a common example needs it. Keep advanced codec, batching and exception APIs explicitly qualified where appropriate. Report remaining deep imports with a reason. Do not add a wildcard export of an internal crate, remove compatibility paths or make existing modules private.

For navigation, separate the two macro implementations into private source modules under `crates/macros/src/` if the added diagnostics and tests warrant it. Keep proc-macro entry points in `lib.rs`. Move composition implementation and its focused tests into `crates/cortenql/src/tenant.rs` and re-export `Tenant` and `compose` at their current paths. Keep the facade's crate-level guide, re-exports and prelude easy to find. No additional crates are needed.

### 6. Documentation and CI

- Make the primary README lead with the standalone application and the shortest working consumer example. Explain the difference between one framework dependency, a dependency declaration per consuming package and optional application dependencies such as Tokio or Axum.
- Align `docs/getting-started.md`, `docs/architecture.md`, `CONTRIBUTING.md`, the Star Wars READMEs and the facade rustdoc. Show how to add a third tenant and where each file goes. Distinguish generated code in memory from the checked-in macro declaration and the optional build-script workflow. Link to advanced tutorials separately.
- Label the architecture by responsibility in the contributor guide. Include the dependency table and the two composition patterns. Keep the root tree shallow. Consolidate temporary planning material after maintainer review.
- Add independent fixture formatting and lint checks alongside its locked test in CI. Keep root formatting, Clippy, tests and rustdoc checks. If adding a dependency-boundary check, use Cargo metadata and compare direct normal dependencies by package identity. Do not infer boundaries by grepping import strings.
- Keep lockfiles reproducible and avoid unrelated updates. Do not claim crates.io availability. Retain local path installation instructions. A pinned Git dependency can be documented once the referenced revision contains the new API.

## Acceptance matrix

| ID | Test and required observation |
| --- | --- |
| A1 | Build the consumer independently. Both fields resolve to the expected data with no errors. Reversing tenant order gives the same response. |
| A2 | With both libraries linked, compose each tenant alone. Its own field works. Querying the omitted field yields a validation error naming that field. An arbitrary execution failure is insufficient. |
| A3 | Build two services in the same process with different tenant selections. Exercise both after initialization. Registrations and state cannot leak between them. |
| A4 | Two tenants use the same service type with different values. Each resolver receives its own value. A missing service produces a useful error naming the resolver or dependency. |
| A5 | Duplicate tenant identity, conflicting field definitions, duplicate resolver and missing required resolver each fail deterministically. Exercise the right layer for each test. Include one valid pair of distinct Query extensions. |
| A6 | Empty macro argument list, unreadable path, malformed SDL, invalid field marker and incompatible resolver signature fail with meaningful diagnostics. Use isolated compile-fail tests or temporary consumer copies. Do not add invalid packages to normal workspace membership. |
| A7 | Edit the second of two declared schema files in a temporary consumer without cleaning. A stale marker must fail, then the corrected resolver must work and the updated SDL must be served. Never modify the developer's working schemas for this test. |
| A8 | Full HTTP suite passes with nested cross-tenant traversal, public and extras scopes, private backing fields, admin rejection and successful authorized mutation. Preserve batching and paging checks. |
| A9 | The independent fixture and the full demo have no tenant-to-peer dependency. Framework packages depend on no example. A temporary consumer copy outside the framework workspace works after changing only its facade source path to an absolute local checkout path. |
| A10 | Starter, tutorials, generated golden tests, engine parity tests and docs pass. No unexplained regenerated output, leaked temporary files or unrelated dependency churn. |

Keep repeatable behavioral tests in the repository. For any manual compile-fail or incremental test, provide exact reproduction steps, exit status and relevant diagnostic. An unrun check remains unverified.

## Verification commands

Run from the framework root on stable Rust. Record toolchain versions, exit status and test counts. Avoid re-resolving unrelated dependencies. If a manifest change requires a lockfile update, regenerate it with Cargo, review the delta and repeat the locked commands.

```sh
rustc -Vv
cargo -V
cargo metadata --format-version 1 --locked
cargo metadata --manifest-path fixtures/starwars/Cargo.toml --format-version 1 --locked
cargo fmt --all -- --check
cargo fmt --manifest-path fixtures/starwars/Cargo.toml --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy --manifest-path fixtures/starwars/Cargo.toml --workspace --all-targets --locked -- -D warnings
cargo test --manifest-path fixtures/starwars/Cargo.toml --workspace --locked
cargo run --manifest-path fixtures/starwars/Cargo.toml --locked
cargo test -p starwars --locked
cargo test --workspace --locked
cargo doc --workspace --no-deps --locked
git diff --check
git status --short --untracked-files=all
```

Set `RUSTDOCFLAGS=-D warnings` for the documentation command as in CI. Inspect the package graphs from both metadata runs. The standalone workspace must contain only its host and two tenants as members. Check A9 using a separate temporary directory with its own target output. Keep the original checkout and lockfiles intact.

## Handoff back to Codex

Return a short report organized by A1–A10 with pass, fail or unverified status, test locations and evidence. Include the initial failures, any changed public signatures, a file move map, remaining deep imports, any changed generated files and unresolved risks. Separate mechanical moves from behavioral patches in the report. Do not commit or publish unless explicitly asked.

Codex will independently review the diff, rerun the independent consumer and parity checks, inspect macro diagnostics and package boundaries, trim unnecessary abstractions and reconcile the final docs. Publishing, a registry name decision, MSRV certification, more aggressive API restriction and any engine redesign require a separate review.
