# Preparing a crates.io release

The facade package and its library target are both named `cortenql`.

## Consumer contract

After publication a single application adds `cortenql = "0.1"` under `[dependencies]` and imports `cortenql::prelude::*`. For a workspace that inherits a dependency named `cortenql`, declare `cortenql = "0.1"` once in `[workspace.dependencies]`. The [package README](../crates/cortenql/README.md) contains the tested example.

Rust 1.89 is the minimum for consumers. Use current stable Rust for development and packaging. Some workspace-only dev dependencies require a newer compiler. Run the tests in the checkout, where the packages share the generator's golden files.

## Local rehearsal

Use a recent stable Cargo with multi-package packaging, Python 3.11 or newer, and the minimum toolchain installed through rustup. From the repository root run

```sh
rustup toolchain install 1.89.0 --profile minimal --no-self-update
python3 .github/scripts/check_boundaries.py
python3 .github/scripts/check_release.py --consumer-toolchain 1.89.0
```

The release check calls `cargo package` for the nine packages, checks the normalized manifests, compares LICENSE and NOTICE with the root files and runs a clean application from the packaged README. Only the temporary consumer uses Cargo patches to resolve the eight unpublished libraries from the verified archives. Its dependency tree must contain all eight extracted libraries. It also checks a renamed dependency. These checks perform no publication and need no registry token.

For local iteration only, pass `--allow-dirty` to the release check. Rebuild from a clean commit before release. Cargo places archives in the target directory under `package/`. Check their file lists with `cargo package --list -p 'cortenql*'`. Confirm the README links, version, changelog, attribution, package ownership and registry availability again. Names are never reserved by these checks.

Cargo keeps the unpacked and compiled packages of a rehearsal by their version. If the code has changed since the last rehearsal and the version has not, the check can compile against the old ones. Then use a new directory: `CARGO_TARGET_DIR=$(mktemp -d)`.

Run the [workspace tests and the consumer check](../CONTRIBUTING.md) and confirm both Linux and Windows CI. A successful rehearsal validates local artifacts. Registry acceptance, indexing and installation without patches can only be confirmed after an authorized release.

## What a package has

Every package under `crates/` is published. The examples, `conformance/`, `site/snippets` and the fuzz targets have `publish = false`.

Services depend on `cortenql`, and `cortenql-cli` has the command `cortenql`. The other seven packages are only there because crates.io needs every dependency of a package. Their README, `docs/internal-crates.md`, says that. Build scripts may use `cortenql_codegen` directly.

Description, license, repository, homepage, minimum Rust version and README are in each manifest or in `[workspace.package]`. Only `cortenql-cli` has no homepage: its documentation is the site already, and Cargo warns if both links are the same. There are no features and no `cfg`s that docs.rs would need to know, so there is no `[package.metadata.docs.rs]`. Unit tests and test data are excluded: they use files of other packages and could not run from an archive. `check_release.py` fails if any of this changes.

## Versions

All nine packages always have the same version, and the libraries require exactly each other: `cortenql` 0.1.1 needs `cortenql_macros` `=0.1.1`. The code that the macros and `cortenql_codegen` generate uses items of `cortenql_module` that are public but not documented. With a looser requirement, `cargo update -p cortenql_macros` could combine a macro with a runtime that it does not fit. There is no release of a single package.

Before 1.0, a breaking change of `cortenql` raises the second number and everything else the third. A change that only breaks users of an internal package, such as `cortenql_engine`, counts as breaking too, because `cortenql` exports it as a module.

To raise the version:

1. Change `version` in `[workspace.package]` and the eight `version = "=..."` entries in `[workspace.dependencies]` of the root `Cargo.toml`.
2. Run `cargo check --workspace` to update `Cargo.lock`, and search the repository for the old version. `cortenql = "0.1"` in the documents changes only with the second number.
3. Give the changes a heading with the version and the date in `CHANGELOG.md`.
4. Merge that, and rehearse on the merged commit.

## Publishing

Publishing cannot be undone, so the maintainer starts it, after the rehearsal above.

1. The first time, make an API token on [crates.io](https://crates.io/settings/tokens) with the scopes `publish-new` and `publish-update`, and save it as the secret `CARGO_REGISTRY_TOKEN` under Settings > Secrets and variables > Actions of the repository. crates.io needs a verified e-mail address in the account.
2. Start the workflow [Release](https://github.com/corten-ql/cortenql/actions/workflows/release.yml) on `main` with "Run workflow".
3. Copy the file `cortenql.rb` of the release to `Formula/cortenql.rb` in the public repository `corten-ql/homebrew-tap`. `brew install corten-ql/tap/cortenql` reads it from there.

The workflow builds the command for Linux, macOS and Windows, and installs it with `tools/install.sh` and with Homebrew. It also runs the release check from above. Then it publishes the packages with `tools/publish-crates.sh`, and makes the tag and the release on GitHub from the same commit. It refuses a version whose tag exists. A pull request that changes the command runs all but the release and this check, which CI has for every pull request.

The job that publishes has the tokens for crates.io and GitHub, and compiles nothing. Compiling runs build scripts and macros of the libraries that CortenQL uses, and they could read the tokens. So keep every step that builds something in the other jobs.

crates.io accepts five new packages at once and then one every ten minutes, so the first release takes about an hour. If it stops halfway, use "Re-run failed jobs", which takes the same commit. That matters, because the archives record it. Packages that are already there are left out. If the code has to change, raise the version of all nine and start again. `cortenql` and `cortenql-cli` come last, so a release that stops halfway is not visible to users.

`tools/publish-crates.sh` also works from a clean checkout of `main` after `cargo login`. It does not compile the packages, so run the release check before it.

## The examples

`examples/` has its own workspace, which takes CortenQL from crates.io. After a release, change the versions of `cortenql` and `cortenql_codegen` in `examples/Cargo.toml`, run `cargo update -p cortenql -p cortenql_codegen` there, and make the changes that the new version needs, in a pull request of its own. Until then the examples stay on the version before.

## Yanking

A yanked version stays on crates.io and keeps working for projects that have it in their `Cargo.lock`. It is not chosen for new projects.

Because of the exact versions, yanking one internal package makes the whole release impossible to resolve for new projects, with a confusing error about that package. So yank a release as a whole, with `cortenql` first:

```sh
for package in cortenql-cli cortenql cortenql_module cortenql_service \
  cortenql_macros cortenql_codegen cortenql_engine cortenql_graphql cortenql_errors; do
  cargo yank --version 0.2.0 "$package"
done
```

Version 0.1.0 has `cortenql_tenant_runtime` and `cortenql_tenant_api` in place of `cortenql_module`.

Publish the fixed version before that if there is one, so that nobody is left without a version. Yanking does not remove secrets or code. Anything that was published stays public.

## Before the first release

- Check again that the names are free. Names are only reserved by publishing.
- Review the public API. Everything that is `pub` in the libraries is covered by the version rules, and the modules of `cortenql::engine` and `cortenql::graphql` export far more than services need.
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
| 4 | `cortenql_macros`, `cortenql_service` |
| 5 | `cortenql_module` |
| 6 | `cortenql` |
| 7 | `cortenql-cli`, whose services need the others |

Wait for dependencies to be indexed before releasing their dependents. The examples stay unpublished. After release, repeat the package README in a fresh directory without any path overrides and check the docs.rs build.
