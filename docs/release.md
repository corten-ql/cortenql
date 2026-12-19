# Preparing a crates.io release

The facade package is `viaduct-rs`. Its library target is `viaduct`. The [unrelated package named viaduct](https://docs.rs/viaduct/latest/viaduct/) implements a pipe transport. Keep the distinction in installation instructions.

## Consumer contract

After publication a single application adds `viaduct-rs = "0.1"` under `[dependencies]` and imports `viaduct::prelude::*`. For a workspace that inherits a dependency named `viaduct`, declare `viaduct = { package = "viaduct-rs", version = "0.1" }` once in `[workspace.dependencies]`. The [package README](../crates/viaduct/README.md) contains the tested example.

Rust 1.89 is the minimum for consumers. Use current stable Rust for development and packaging. Some workspace-only dev dependencies require a newer compiler. Run the tests in the checkout, where the tenant crates share the generator's golden files.

## Local rehearsal

Use a recent stable Cargo with multi-package packaging, Python 3.11 or newer, and the minimum toolchain installed through rustup. From the repository root run

```sh
rustup toolchain install 1.89.0 --profile minimal --no-self-update
python3 .github/scripts/check_boundaries.py
python3 .github/scripts/check_release.py --consumer-toolchain 1.89.0
```

The release check calls `cargo package` for the nine library packages, checks the normalized manifests, compares LICENSE and NOTICE with the root files and runs a clean application from the packaged README. Only the temporary consumer uses Cargo patches to resolve the nine unpublished packages from the verified archives. Its dependency tree must contain all nine extracted packages. It also checks a renamed dependency. These checks perform no publication and need no registry token.

For local iteration only, pass `--allow-dirty` to the release check. Rebuild from a clean commit before release. Cargo places archives in the target directory under `package/`. Check their file lists with `cargo package --list -p 'viaduct*'`. Confirm the README links, version, changelog, attribution, package ownership and registry availability again. Names are never reserved by these checks.

Run the [workspace and consumer suites](../CONTRIBUTING.md) and confirm both Linux and Windows CI. A successful rehearsal validates local artifacts. Registry acceptance, indexing and installation without patches can only be confirmed after an authorized release.

## Package dependency order

All nine packages use the release version from the root manifest. Update workspace dependency versions and both lockfiles together. Keep copies of LICENSE and NOTICE in every package synchronized with the root.

| Stage | Packages |
| --- | --- |
| 1 | `viaduct_errors` |
| 2 | `viaduct_graphql` |
| 3 | `viaduct_engine`, `viaduct_codegen` |
| 4 | `viaduct_macros`, `viaduct_service`, `viaduct_tenant_api` |
| 5 | `viaduct_tenant_runtime` |
| 6 | `viaduct-rs` |

Wait for dependencies to be indexed before releasing their dependents. The application examples, shared contract and independent fixture stay unpublished. After release, repeat the package README in a fresh directory without any path overrides and check the docs.rs build.
