#!/usr/bin/env bash
# Publishes the packages in crates/ to crates.io, dependencies first. This cannot be undone.
#
# crates.io accepts five new packages at once and then one every ten minutes, so the first release takes about an
# hour. It leaves out what is already there, so it can be started again after a failure.
# Needs a token of crates.io, from `cargo login` or in CARGO_REGISTRY_TOKEN.
#
# It does not compile the packages, because that runs code of the libraries that they use, which could read the token.
# Check them first with `python3 .github/scripts/check_release.py`, as the release workflow does in a job of its own.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

# `cortenql` and the command come last, so that nobody finds a release that is not complete.
packages=(
  cortenql_errors cortenql_graphql cortenql_engine cortenql_codegen cortenql_macros
  cortenql_service cortenql_module cortenql cortenql-cli
)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)
log=$(mktemp)
trap 'rm -f "$log"' EXIT

is_published() {
  local status
  status=$(curl -sS -o /dev/null -w '%{http_code}' -A 'cortenql release' "https://crates.io/api/v1/crates/$1/$version")
  case $status in
    200) return 0 ;;
    404) return 1 ;;
    *) echo "error: crates.io answered with the status $status for $1" >&2; exit 1 ;;
  esac
}

for package in "${packages[@]}"; do
  if is_published "$package"; then
    echo "$package $version is already published"
    continue
  fi
  until cargo publish --locked --no-verify -p "$package" 2>&1 | tee "$log"; do
    grep -q "429 Too Many Requests" "$log" || { echo "error: cannot publish $package" >&2; exit 1; }
    echo "crates.io wants a pause before the next new package. Trying $package again in ten minutes."
    sleep 610
  done
done
echo "Published $version."
