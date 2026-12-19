#!/usr/bin/env bash
# Checks that need a consumer outside of this repository, and sources that do not compile.
#
# Copies fixtures/starwars to a temporary directory, points its one framework dependency at this checkout by
# an absolute path, and then:
#   1. builds and tests the copy as it is
#   2. changes the second of two schema files without a clean build: a stale field marker must not compile,
#      and after the fix the new field must be served
#   3. checks the compiler's message for an empty schema!, an unreadable file, SDL that is not valid, a marker
#      of a field that does not exist, and a resolver with the wrong result type
#
# Nothing in the checkout is changed. Usage: bash fixtures/consumer-checks.sh
# CONSUMER_TARGET_DIR can name a build directory to keep between runs.
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export CARGO_TARGET_DIR="${CONSUMER_TARGET_DIR:-$work/target}"

mkdir "$work/consumer"
(cd "$root/fixtures/starwars" && tar --exclude=./target -cf - .) | (cd "$work/consumer" && tar -xf -)
cd "$work/consumer"
sed -i "s|path = \"../../crates/viaduct\"|path = \"$root/crates/viaduct\"|" Cargo.toml
grep -q "path = \"$root/crates/viaduct\"" Cargo.toml || { echo "FAIL: the framework path was not replaced"; exit 1; }
cp -r characters "$work/characters.orig"
cp src/main.rs "$work/main.orig"

restore() {
  rm -rf characters
  cp -r "$work/characters.orig" characters
  cp "$work/main.orig" src/main.rs
}

# Runs cargo, which must fail with a message that has every given text.
must_fail() {
  local name=$1
  shift
  if cargo check --workspace --locked >"$work/out.log" 2>&1; then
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

echo "== a copy outside of the framework workspace"
cargo test --workspace --locked >"$work/out.log" 2>&1 || { tail -30 "$work/out.log"; echo "FAIL: tests of the copy"; exit 1; }
grep -E "^test result: ok. [1-9]" "$work/out.log" | sed 's/^/ok: /'
out=$(cargo run --locked 2>/dev/null)
[[ $out == *Leia* && $out == *Alderaan* ]] || { echo "FAIL: cargo run printed: $out"; exit 1; }
echo "ok: cargo run: $out"

echo "== a change to the second schema file, without a clean build"
printf '\n# No final newline' >>characters/schema/query.graphqls
printf 'extend type Query {\n  sidekick: String! @resolver\n}\n' >characters/schema/extra.graphqls
printf 'viaduct::schema!("schema/query.graphqls", "schema/extra.graphqls");\n' >characters/src/generated/mod.rs
cat >>characters/src/lib.rs <<'RUST'

struct Sidekick;

#[resolver]
impl FieldResolver<query::Sidekick> for Sidekick {
    async fn resolve(&self, _: FieldContext<query::Sidekick>) -> Result<String> {
        Ok("Chewbacca".into())
    }
}
RUST
sed -i 's/{ hero planet }/{ hero planet sidekick }/' src/main.rs
out=$(cargo run --locked 2>"$work/out.log") || { tail -30 "$work/out.log"; echo "FAIL: build with two schema files"; exit 1; }
[[ $out == *sidekick* && $out == *Chewbacca* ]] || { echo "FAIL: cargo run printed: $out"; exit 1; }
echo "ok: two files: $out"

# Populate the check artifacts too. A first-time check after the edit would
# see the new schema even if Cargo had no record of the second input.
cargo check --workspace --locked
sed -i 's/sidekick/companion/' characters/schema/extra.graphqls
must_fail "stale marker after the second file changed" "Sidekick"
sed -i 's/query::Sidekick/query::Companion/g' characters/src/lib.rs
sed -i 's/{ hero planet sidekick }/{ hero planet companion }/' src/main.rs
out=$(cargo run --locked 2>"$work/out.log") || { tail -30 "$work/out.log"; echo "FAIL: build after the fix"; exit 1; }
[[ $out == *companion* && $out == *Chewbacca* && $out != *sidekick* ]] || { echo "FAIL: cargo run printed: $out"; exit 1; }
echo "ok: the changed schema is served: $out"

echo "== sources that must not compile"
restore
printf 'viaduct::schema!();\n' >characters/src/generated/mod.rs
must_fail "schema! without files" "schema! needs at least one schema file"

restore
printf 'viaduct::schema!("schema/missing.graphqls");\n' >characters/src/generated/mod.rs
must_fail "a schema file that is not there" "cannot read the schema file \`schema/missing.graphqls\`"

restore
printf 'viaduct::schema!("%s/characters/schema/query.graphqls");\n' "$work/consumer" >characters/src/generated/mod.rs
must_fail "an absolute path" "is an absolute path"

restore
printf 'extend type Query {\n  hero: String! @resolver\n' >characters/schema/query.graphqls
must_fail "SDL that is not valid" "the schema is not valid" "schema/query.graphqls"

restore
sed -i 's/query::Hero/query::Villain/g' characters/src/lib.rs
must_fail "a marker of a field that the schema does not have" "Villain"

restore
sed -i 's/Result<String>/Result<i32>/; s/Ok("Leia".into())/Ok(1)/' characters/src/lib.rs
must_fail "a resolver with the wrong result type" "i32" "String"

restore
cargo check --workspace --locked >"$work/out.log" 2>&1 || { tail -30 "$work/out.log"; echo "FAIL: the restored copy"; exit 1; }
cargo run --locked --quiet | grep -F 'Alderaan'
echo "ok: the restored copy builds and runs"

# Cargo aliases change the import name, but module_path! starts with the original
# crate name in both libraries. Registration must distinguish the two versions.
cp -r characters "$work/previous"
sed -i 's/version = "0.1.0"/version = "0.0.9"/; /viaduct.workspace = true/d' "$work/previous/Cargo.toml"
printf 'viaduct = { package = "viaduct-rs", path = "%s/crates/viaduct" }\n' "$root" >>"$work/previous/Cargo.toml"
sed -i 's/"Leia"/"Padme"/' "$work/previous/src/lib.rs"
sed -i '/^\[dependencies\]$/a previous = { package = "characters", path = "../previous" }' Cargo.toml
sed -i '/^    let service = compose/i\    let old = compose([previous::module()?])?.build().await?;\n    let result = old.execute(ExecutionInput::new("{ hero }"), \&SchemaId::Base).await?;\n    assert_eq!(result.to_specification()["data"]["hero"], "Padme");' src/main.rs
cargo run --offline --quiet | grep -F 'Leia'
echo "ok: two versions of a tenant keep their own resolvers"
echo "All consumer checks passed."
