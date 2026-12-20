# Rust framework integration plan

## Findings

The framework already had a public facade, internal crates for the engine and tenant APIs, and resolver collection scoped by Rust module path. Those boundaries support a small consumer API. The original Star Wars binary shared a single Rust crate, so either tenant could use the other's internals. Its build script and runtime maintained separate schema lists. A workspace-only example also made it easy to miss dependencies that an outside application would need.

## Acceptance criteria and implementation

| Consumer requirement | Implementation | Verification |
| --- | --- | --- |
| One CortenQL dependency per package | The facade exports `schema!`, `Tenant` and `compose`. Code generation runs on the compiler host. | Build and test a [copy of the CLI starter](../.github/scripts/check_consumer.sh) outside of the repository in CI. |
| Remove a tenant without leaving fields behind | Each independent tenant supplies SDL and scoped registrations together. | Query both fields, then omit planets while its crate is still linked and check the field is rejected. |
| Keep implementation details private | Separate Cargo packages own resolver code, services and schema files. | Check neither tenant has a dependency on its peer. |
| Support a graph with cycles | One shared contract generates both sides of the graph once. The host installs both resolver modules. | Run the existing Star Wars HTTP tests, including scopes, mutations and cross-tenant queries. |

The schema macro generates Rust types at compile time. The service still assembles and validates the schema and resolver wiring at startup. Planning and execution stay in the existing engine. Cargo boundaries enforce source visibility, not runtime sandboxing.

## Acceptance review

All ten criteria in the [implementation brief](fable-handoff.md#acceptance-matrix) passed in the reviewed working tree on stable Rust under Linux in WSL. The root suite passed 1,404 tests with 39 ignored. The workspace passed formatting and Clippy with warnings denied. The consumer workspace that this review also covered has since been removed; its checks now run on a copy of the CLI starter. Framework documentation built with warnings denied.

| Check | Evidence |
| --- | --- |
| A1–A3 | [Facade integration tests](../crates/cortenql/tests/compose.rs) compare structured responses in both tenant orders, assert omitted fields by name and exercise concurrent service lifetimes. |
| A4–A5 | [Facade integration tests](../crates/cortenql/tests/compose.rs) exercise service injection, separate state, duplicate names, conflicting definitions, multiple resolvers and missing resolvers. |
| A6–A7 | [Consumer script](../.github/scripts/check_consumer.sh) verified six invalid inputs, a comment without a final newline, rejection of a stale marker after a second-file edit, and the corrected live response. The script warms the same Cargo check before editing. |
| A8 | All 18 [Star Wars HTTP tests](../examples/starwars/src/tests.rs) passed. In a temporary workspace, adding a field to Film after a successful check caused Cargo to recheck the contract, both tenants and the host. |
| A9 | The [boundary check](../.github/scripts/check_boundaries.py) verified 18 packages by Cargo identity. A temporary external copy ran successfully with a local facade path. |
| A10 | The workspace suite covered the starter, tutorials, generated code and parity tests. A fresh application built from the getting-started snippets returned the expected greeting. |

The registry package and the library are named `cortenql`. Resolver discovery uses package name, version and module path. The external consumer script also exercises two versions of the same library. The shared-contract demo intentionally requires both modules.

## Before release

1. Run `bash .github/scripts/check_consumer.sh` and the root CI suite. Change one tenant's field in a temporary checkout and confirm that rebuilding catches a stale marker without a clean build.
2. Test a fresh consumer against a pinned Git revision once pushed. The full demo reads sibling SDL files and is intended to ship as one checkout. To distribute its contract separately, package all seven inputs inside the contract crate first.
3. Verify registry names, licenses and package contents. Dry-run publication in dependency order and test a clean consumer with the published version before advertising a crates.io one-liner. Internal path dependencies now carry version requirements. No packages have been published by this change.

The tutorials retain the lower-level build-script API for consumers that need generated files on disk. Keep both generation paths covered when changing the generator.
