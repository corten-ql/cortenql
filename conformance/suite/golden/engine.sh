#!/usr/bin/env bash
# Writes engine.jsonl: what the Kotlin engine in .port/upstream answers to the requests of tests/jvm_golden.rs.
# Needs Java 17 or later. Adds one test class to that copy of upstream, and removes it at the end.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../.." && pwd)
upstream=${UPSTREAM:-$root/.port/upstream}
class=$upstream/core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/EngineGolden.kt
work=$(mktemp -d)
trap 'rm -rf "$class" "$work"' EXIT

export CONFORMANCE_REQUESTS=$work/requests.jsonl CONFORMANCE_ANSWERS=$here/engine.jsonl
(cd "$root" && cargo test -p cortenql_conformance --test jvm_golden)
cp "$here/EngineGolden.kt" "$class"
(cd "$upstream" && bash ./gradlew --no-daemon ${GRADLE_OPTIONS:-} -p core :engine:runtime:test --rerun --tests '*EngineGolden')
wc -l "$CONFORMANCE_ANSWERS"
