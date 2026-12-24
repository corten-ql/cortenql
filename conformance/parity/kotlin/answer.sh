#!/usr/bin/env bash
# answer.sh FILE: asks Viaduct. Adds its answers to the requests in the file, or replaces the ones that are there.
# Needs Java 17 or later, and Viaduct in $UPSTREAM or .port/upstream, at the commit that NOTICE names. Puts the Kotlin
# side of the app into one of its packages, and removes it at the end.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../.." && pwd)
upstream=${UPSTREAM:-$root/.port/upstream}
export PARITY_REQUESTS
PARITY_REQUESTS=$(realpath "$1")
# A failure that happens often keeps its message, and there is memory for what Viaduct keeps about each query. Gradle sets
# a limit of its own, which only this variable overrides.
export _JAVA_OPTIONS="${_JAVA_OPTIONS:-} -XX:-OmitStackTraceInFastThrow -Xmx4g"

package=$upstream/core/tenant/tutorials
app=$package/src/test/kotlin/viaduct/tenant/parity
schema=$package/src/testFixtures/kotlin/viaduct/tenant/parity
build=$(mktemp)
cp "$package/build.gradle.kts" "$build"
trap 'cp "$build" "$package/build.gradle.kts"; rm -rf "$app" "$schema" "$build"' EXIT

mkdir -p "$app" "$schema"
cp "$here"/*.kt "$app"
sed -i 's/^    testImplementation(libs.guice)$/&\n    testImplementation(libs.jackson.databind)/' "$package/build.gradle.kts"
{
    cat <<'KOTLIN'
package viaduct.tenant.parity

import viaduct.api.testing.TestSchema
import viaduct.api.testing.featureapp.KotlinFeatureAppTestContractBase

@TestSchema(
    """
KOTLIN
    # The class for backing data and the directive that hides a field have other names.
    sed 's/crate::books::StatsData/viaduct.tenant.parity.StatsData/; s/@inaccessible/@tenantLocal/' "$here"/../schema/*.graphqls
    cat <<'KOTLIN'
"""
)
abstract class ParityContractTest : KotlinFeatureAppTestContractBase()
KOTLIN
} >"$schema/ParityContractTest.kt"

cd "$upstream"
bash ./gradlew ${GRADLE_OPTIONS:-} -p core :tenant:tutorials:test --rerun --tests '*parity.ParityTest'
