#!/usr/bin/env bash
# Checks what only a project outside of this repository can show: that it needs no other framework crate than
# `cortenql`, that Cargo notices changes to its schema files, and what the compiler says about mistakes.
#
# Copies examples/cli-starter to a temporary directory, with a workspace manifest whose one framework dependency
# is the checkout, and then:
#   1. builds, tests and runs the copy as it is
#   2. changes the second of two schema files without a clean build: a stale field marker must not compile,
#      and after the fix the new field must be served
#   3. checks the compiler's message for an empty schema folder, an unreadable file, SDL that is not valid, a marker
#      of a field that does not exist, a resolver with the wrong result type, and an unknown property of #[resolver]
#   4. links two versions of one tenant crate, which must keep their own resolvers. One generates its types in a
#      build script
#   5. creates a service with the command `cortenql`, adds a module to it, and sends it a request
#
# Nothing in the checkout is changed. Usage: bash .github/scripts/check_consumer.sh
# CONSUMER_TARGET_DIR can name a build directory to keep between runs.
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export CARGO_TARGET_DIR="${CONSUMER_TARGET_DIR:-$work/target}"

mkdir "$work/consumer"
cp -r "$root/examples/cli-starter" "$work/consumer/app"
# The versions that the checkout was tested with. Cargo takes out what the copy does not need.
cp "$root/Cargo.lock" "$work/consumer/"
cd "$work/consumer"
# What the starter inherits from its workspace. Nothing else of the checkout's manifest is there.
cat >Cargo.toml <<TOML
[workspace]
resolver = "2"
members = ["app", "app/modules/*"]

[workspace.package]
version = "0.1.0"
edition = "2021"
license = "Apache-2.0"

[workspace.dependencies]
cortenql = { path = "$root/crates/cortenql" }
serde_json = "1"

[workspace.lints]
TOML
cp -r app "$work/app.orig"
module=app/modules/greetings

restore() {
  rm -rf app
  cp -r "$work/app.orig" app
}

# Runs cargo, which must fail with a message that has every given text.
must_fail() {
  local name=$1
  shift
  if cargo check --locked >"$work/out.log" 2>&1; then
    echo "FAIL: $name: the build passed"
    exit 1
  fi
  for text in "$@"; do
    if ! grep -qF -- "$text" "$work/out.log"; then
      echo "FAIL: $name: no '$text' in the diagnostic:"
      grep -E "^error" -A12 "$work/out.log" | head -40
      exit 1
    fi
  done
  echo "ok: $name: $(grep -m1 -E '^error' "$work/out.log")"
}

# Runs an operation, whose printed result must have the given text.
must_print() {
  local query=$1 expected=$2 out
  out=$(cargo run --locked -- "$query" 2>"$work/out.log") ||
    { tail -30 "$work/out.log"; echo "FAIL: cargo run -- '$query'"; exit 1; }
  [[ $out == *"$expected"* ]] || { echo "FAIL: '$query' printed: $out"; exit 1; }
  echo "ok: $query: $expected"
}

echo "== a copy outside of the framework workspace"
cargo metadata --format-version 1 >/dev/null 2>"$work/out.log" || { cat "$work/out.log"; exit 1; }
[[ $(cargo tree --locked --depth 1 --prefix none | grep -o '^cortenql[a-z_]*' | sort -u) == cortenql ]] ||
  { cargo tree --locked --depth 1; echo "FAIL: the starter must depend on cortenql and no other framework crate"; exit 1; }
cargo test --locked >"$work/out.log" 2>&1 || { tail -30 "$work/out.log"; echo "FAIL: tests of the copy"; exit 1; }
grep -E "^test result: ok. [1-9]" "$work/out.log" | sed 's/^/ok: /'
must_print '{ greeting }' '"greeting": "Hello, World!"'

echo "== a change to the second schema file, without a clean build"
printf 'extend type Query {\n  sidekick: String! @resolver\n}\n' >$module/schema/extra.graphqls
# Cargo does not see the new file, and the program says so.
if cargo run --locked -- '{ greeting }' >"$work/out.log" 2>&1 || ! grep -q "built without its schema file schema/extra.graphqls" "$work/out.log"; then
  tail -5 "$work/out.log"; echo "FAIL: a new schema file was not noticed"; exit 1
fi
echo "ok: a new schema file without a build is reported"
printf '\n# No final newline' >>$module/schema/greetings.graphqls
cat >>$module/src/starter.rs <<'RUST'

#[resolver]
async fn sidekick(_: FieldContext<query::Sidekick>) -> FieldResult<query::Sidekick> {
    Ok("Chewbacca".into())
}
RUST
must_print '{ greeting sidekick }' '"sidekick": "Chewbacca"'
# Populate the check artifacts too. A first-time check after the edit would
# see the new schema even if Cargo had no record of the second input.
cargo check --locked --quiet
sed -i 's/sidekick/companion/' $module/schema/extra.graphqls
must_fail "stale marker after the second file changed" "Sidekick"
sed -i 's/query::Sidekick/query::Companion/g' $module/src/starter.rs
must_print '{ greeting companion }' '"companion": "Chewbacca"'

echo "== sources that must not compile"
restore
rm $module/schema/*
must_fail "a schema folder without files" "there are no schema files"

restore
echo 'mod listed { cortenql::schema!("missing.graphqls"); }' >>$module/src/lib.rs
must_fail "a schema file that is not there" "cannot read the schema file \`missing.graphqls\`"

restore
echo "mod listed { cortenql::schema!(\"$work/consumer/$module/schema/greetings.graphqls\"); }" >>$module/src/lib.rs
must_fail "an absolute path" "is an absolute path"

restore
printf 'extend type Query {\n  greeting: String @resolver\n' >$module/schema/greetings.graphqls
must_fail "SDL that is not valid" "the schema is not valid" "greetings.graphqls"

restore
sed -i 's/query::Author/query::Villain/g' $module/src/starter.rs
must_fail "a marker of a field that the schema does not have" "Villain"

restore
sed -i 's/Ok(Some("Brian Kernighan".into()))/Ok(Some(1i32))/' $module/src/starter.rs
must_fail "a resolver with the wrong result type" "i32" "String"

restore
sed -i '0,/#\[resolver\]/s//#[resolver(objct = "id")]/' $module/src/starter.rs
must_fail "a property that #[resolver] does not have" "unknown property \`objct\`"

echo "== two versions of one tenant crate"
restore
# Cargo aliases change the import name, but module_path! starts with the original crate name in both
# libraries. Registration must distinguish the two versions. One workspace cannot have both.
for version in 1.0.0 2.0.0; do
  tenant="$work/tenant-$version"
  mkdir -p "$tenant/src" "$tenant/schema"
  printf 'extend type Query {\n  release: String! @resolver\n}\n' >"$tenant/schema/release.graphqls"
  cat >"$tenant/Cargo.toml" <<TOML
[package]
name = "tenant"
version = "$version"
edition = "2021"
[dependencies]
cortenql = { path = "$root/crates/cortenql" }
TOML
  cat >"$tenant/src/lib.rs" <<RUST
use cortenql::prelude::*;
cortenql::module!();
#[resolver]
async fn release(_: FieldContext<schema::query::Release>) -> FieldResult<schema::query::Release> {
    Ok("$version".into())
}
RUST
done
# The second one generates its types in a build script, so both ways of module! are there.
printf '[build-dependencies]\ncortenql = { path = "%s/crates/cortenql" }\n' "$root" >>"$work/tenant-2.0.0/Cargo.toml"
printf 'fn main() {\n    cortenql::build();\n}\n' >"$work/tenant-2.0.0/build.rs"
sed -i '/^\[dependencies\]$/a old = { package = "tenant", path = "../../tenant-1.0.0" }\nnew = { package = "tenant", path = "../../tenant-2.0.0" }' app/Cargo.toml
cat >>app/src/tests.rs <<'RUST'

#[tokio::test]
async fn two_versions_of_a_tenant() {
    for (tenant, version) in [(old::module(), "1.0.0"), (new::module(), "2.0.0")] {
        let cortenql = compose([tenant]).unwrap().build().await.unwrap();
        assert_eq!(json!({ "release": version }), data(&cortenql, "{ release }").await);
    }
}
RUST
cargo test --offline -p cli_starter two_versions >"$work/out.log" 2>&1 || { tail -30 "$work/out.log"; echo "FAIL: two versions"; exit 1; }
grep -q "^test result: ok. 1 passed" "$work/out.log" || { echo "FAIL: the test of two versions did not run"; exit 1; }
echo "ok: two versions of a tenant keep their own resolvers"
# Found by its text, because the folder of a build script has another name in newer versions of Cargo.
find "$CARGO_TARGET_DIR" -path '*/out/schema.rs' -exec grep -l '"schema/release.graphqls"' {} + | grep -q . ||
  { echo "FAIL: cortenql::build wrote no file"; exit 1; }
echo "ok: a module with cortenql::build has its types in a file"

echo "== a service made with the command cortenql"
cargo build --locked --manifest-path "$root/Cargo.toml" -p cortenql-cli >"$work/out.log" 2>&1 ||
  { tail -30 "$work/out.log"; echo "FAIL: building the command"; exit 1; }
mkdir "$work/created"
cd "$work/created"
"$CARGO_TARGET_DIR/debug/cortenql" new my-app --cortenql-path "$root/crates/cortenql" >/dev/null
cd my-app
cargo fmt --all -- --check || { echo "FAIL: the created files are not formatted"; exit 1; }
"$CARGO_TARGET_DIR/debug/cortenql" add module user-accounts >/dev/null
cp "$root/Cargo.lock" .
cargo build >"$work/out.log" 2>&1 || { tail -30 "$work/out.log"; echo "FAIL: building the created service"; exit 1; }
if grep -q '^warning' "$work/out.log"; then
  cat "$work/out.log"; echo "FAIL: the created service has warnings"; exit 1
fi
port=18473
"$CARGO_TARGET_DIR/debug/my-app" "$port" >"$work/out.log" 2>&1 &
server=$!
trap 'kill "$server" 2>/dev/null || true; rm -rf "$work"' EXIT
answer=$(curl -sS --retry 10 --retry-connrefused --retry-delay 1 "http://127.0.0.1:$port/graphql" \
  -H 'Content-Type: application/json' -d '{"query": "{ greet(name: \"Ferris\") userAccounts }"}') ||
  { cat "$work/out.log"; echo "FAIL: the created service does not answer"; exit 1; }
[[ $answer == '{"data":{"greet":"Hello, Ferris!","userAccounts":"Hello from user-accounts!"}}' ]] ||
  { echo "FAIL: the created service answered: $answer"; exit 1; }
echo "ok: the created service answers for both modules"
echo "All consumer checks passed."
