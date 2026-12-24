# Preparing a crates.io release

The facade package and its library target are both named `cortenql`.

## Consumer contract

After publication a single application adds `cortenql = "0.1"` under `[dependencies]` and imports `cortenql::prelude::*`. For a workspace that inherits a dependency named `cortenql`, declare `cortenql = "0.1"` once in `[workspace.dependencies]`. The [package README](../crates/cortenql/README.md) contains the tested example.

Rust 1.89 is the minimum for consumers. Use current stable Rust for development and packaging. Some workspace-only dev dependencies require a newer compiler. Run the tests in the checkout, where the tenant crates share the generator's golden files.

## Local rehearsal

Use a recent stable Cargo with multi-package packaging, Python 3.11 or newer, and the minimum toolchain installed through rustup. From the repository root run

```sh
rustup toolchain install 1.89.0 --profile minimal --no-self-update
python3 .github/scripts/check_boundaries.py
python3 .github/scripts/check_release.py --consumer-toolchain 1.89.0
```

The release check calls `cargo package` for the nine library packages, checks the normalized manifests, compares LICENSE and NOTICE with the root files and runs a clean application from the packaged README. Only the temporary consumer uses Cargo patches to resolve the nine unpublished packages from the verified archives. Its dependency tree must contain all nine extracted packages. It also checks a renamed dependency. These checks perform no publication and need no registry token.

For local iteration only, pass `--allow-dirty` to the release check. Rebuild from a clean commit before release. Cargo places archives in the target directory under `package/`. Check their file lists with `cargo package --list -p 'cortenql*'`. Confirm the README links, version, changelog, attribution, package ownership and registry availability again. Names are never reserved by these checks.

Cargo keeps the unpacked and compiled packages of a rehearsal by their version. If the code has changed since the last rehearsal and the version has not, the check can compile against the old ones. Then use a new directory: `CARGO_TARGET_DIR=$(mktemp -d)`.

Run the [workspace tests and the consumer check](../CONTRIBUTING.md) and confirm both Linux and Windows CI. A successful rehearsal validates local artifacts. Registry acceptance, indexing and installation without patches can only be confirmed after an authorized release.

## What a package has

Every package under `crates/` is published, except for the command line tool in `crates/cli` for now. The examples, `conformance/`, `site/snippets` and the fuzz targets have `publish = false`.

Services depend on `cortenql`. The other eight packages are only there because crates.io needs every dependency of a package. Their README, `docs/internal-crates.md`, says that. Build scripts may use `cortenql_codegen` directly.

Description, license, repository, homepage, minimum Rust version and README are in each manifest or in `[workspace.package]`. There are no features and no `cfg`s that docs.rs would need to know, so there is no `[package.metadata.docs.rs]`. Unit tests and test data are excluded: they use files of other packages and could not run from an archive. `check_release.py` fails if any of this changes.

## Versions

All nine packages always have the same version, and they require exactly each other: `cortenql` 0.1.1 needs `cortenql_macros` `=0.1.1`. The code that the macros and `cortenql_codegen` generate uses items of `cortenql_tenant_api` and `cortenql_tenant_runtime` that are public but not documented. With a looser requirement, `cargo update -p cortenql_macros` could combine a macro with a runtime that it does not fit. There is no release of a single package.

Before 1.0, a breaking change of `cortenql` raises the second number and everything else the third. A change that only breaks users of an internal package, such as `cortenql_engine`, counts as breaking too, because `cortenql` exports it as a module.

To raise the version:

1. Change `version` in `[workspace.package]` and the nine `version = "=..."` entries in `[workspace.dependencies]` of the root `Cargo.toml`.
2. Run `cargo check --workspace` to update `Cargo.lock`, and search the repository for the old version. `cortenql = "0.1"` in the documents changes only with the second number.
3. Give the changes a heading with the version and the date in `CHANGELOG.md`. `0.1.0` is a tag and a pre-release on GitHub but was never published to crates.io. If the code has changed since the tag, the first release on crates.io is `0.1.1`.
4. Merge that, and rehearse on the merged commit.

## Publishing

Publishing cannot be undone, so the maintainer does it by hand from a clean checkout of `main`, after the rehearsal above. Log in once with `cargo login` and a token that may publish new crates.

```sh
cargo publish --workspace --locked --dry-run
cargo publish --workspace --locked
git tag v0.1.0
git push origin v0.1.0
```

Cargo 1.90 and newer publish the members without `publish = false`, dependencies first, and wait for each to be in the index. If that stops halfway, for example because crates.io limits how many new crates one may publish in a short time, continue with the packages that are missing, in this order:

```sh
cargo publish --locked -p cortenql_errors
cargo publish --locked -p cortenql_graphql
cargo publish --locked -p cortenql_engine
cargo publish --locked -p cortenql_codegen
cargo publish --locked -p cortenql_macros
cargo publish --locked -p cortenql_service
cargo publish --locked -p cortenql_tenant_api
cargo publish --locked -p cortenql_tenant_runtime
cargo publish --locked -p cortenql
```

`cortenql` is last, so a release that stops halfway is not visible to users. Finish it with the same commit: the archives record it. If the code has to change, raise the version of all nine and start again.

## The command line tool

The pushed tag starts `.github/workflows/release.yml`. It builds the command `cortenql` for Linux, macOS and Windows, installs it with `tools/install.sh` and with Homebrew, and makes a draft of the release with the files. The tag must be the version in `Cargo.toml`. Services that this command creates use the framework of the tag.

1. Look at the draft on GitHub, write its notes and publish it. The install script finds it from then on.
2. Copy the file `cortenql.rb` of the release to `Formula/cortenql.rb` in the repository `corten-ql/homebrew-tap`, which must be public. `brew install corten-ql/tap/cortenql` reads it from there.

A pull request that changes the tool runs the same workflow without the draft.

## Yanking

A yanked version stays on crates.io and keeps working for projects that have it in their `Cargo.lock`. It is not chosen for new projects.

Because of the exact versions, yanking one internal package makes the whole release impossible to resolve for new projects, with a confusing error about that package. So yank a release as a whole, with `cortenql` first:

```sh
for package in cortenql cortenql_tenant_runtime cortenql_tenant_api cortenql_service \
  cortenql_macros cortenql_codegen cortenql_engine cortenql_graphql cortenql_errors; do
  cargo yank --version 0.1.0 "$package"
done
```

Publish the fixed version before that if there is one, so that nobody is left without a version. Yanking does not remove secrets or code. Anything that was published stays public.

## Before the first release

- Check again that the names are free. Names are only reserved by publishing.
- Review the public API. Everything that is `pub` in the nine packages is covered by the version rules, and the modules of `cortenql::engine` and `cortenql::graphql` export far more than services need.
- Decide about the open findings in `conformance/suite/findings/known.toml`.
- Publish the site, since `homepage` is `https://cortenql.dev`.
- Enable private vulnerability reporting on GitHub and then add a `SECURITY.md` that points to it.

## Package dependency order

All nine packages use the release version from the root manifest. Update the workspace dependency versions and the lockfile together. Keep copies of LICENSE and NOTICE in every package synchronized with the root.

| Stage | Packages |
| --- | --- |
| 1 | `cortenql_errors` |
| 2 | `cortenql_graphql` |
| 3 | `cortenql_engine`, `cortenql_codegen` |
| 4 | `cortenql_macros`, `cortenql_service`, `cortenql_tenant_api` |
| 5 | `cortenql_tenant_runtime` |
| 6 | `cortenql` |

Wait for dependencies to be indexed before releasing their dependents. The examples stay unpublished. After release, repeat the package README in a fresh directory without any path overrides and check the docs.rs build.
