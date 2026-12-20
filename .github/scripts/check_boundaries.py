#!/usr/bin/env python3
"""Checks the direct dependencies between the packages of this repository.

Reads `cargo metadata` for the framework workspace and for the consumer in fixtures/starwars, and compares
the normal (not dev, not build) dependencies of each package, by package identity, with the table below.
Run from the root: python3 .github/scripts/check_boundaries.py
"""
import json
import subprocess
import sys

# Framework package -> the framework packages it may depend on directly. docs/architecture.md has the same tables.
FRAMEWORK = {
    "viaduct-rs": {"engine", "errors", "graphql", "macros", "service", "tenant_api", "tenant_runtime"},
    "viaduct_service": {"engine", "errors", "graphql"},
    "viaduct_tenant_runtime": {"engine", "errors", "graphql", "macros", "tenant_api"},
    "viaduct_tenant_api": {"engine", "errors", "graphql"},
    "viaduct_engine": {"errors", "graphql"},
    "viaduct_graphql": {"errors"},
    "viaduct_errors": set(),
    "viaduct_macros": {"codegen"},
    "viaduct_codegen": {"errors", "graphql"},
}
# The packages under conformance/, in the same form. The oracles must not share code with what they judge.
CONFORMANCE = {
    "viaduct_conformance_model": set(),
    "viaduct_conformance": {"conformance_model", "engine", "errors", "graphql"},
}
# Example and fixture packages -> the local packages they may depend on directly.
EXAMPLES = {
    "cli_starter": {"viaduct-rs"},
    "tutorials": {"viaduct-rs"},
    "starwars_contract": {"viaduct-rs"},
    "filmography": {"viaduct-rs", "starwars_contract"},
    "universe": {"viaduct-rs", "starwars_contract"},
    "starwars": {"viaduct-rs", "starwars_contract", "filmography", "universe"},
}
CONSUMER = {
    "characters": {"viaduct-rs"},
    "planets": {"viaduct-rs"},
    "starwars-consumer": {"viaduct-rs", "characters", "planets"},
}


def workspace(manifest):
    """Return member IDs and their direct local dependencies, keeping Cargo's source identity."""
    command = ["cargo", "metadata", "--format-version", "1", "--locked", "--manifest-path", manifest]
    metadata = json.loads(subprocess.check_output(command))
    members = set(metadata["workspace_members"])
    local = {p["id"]: p["name"] for p in metadata["packages"] if p["source"] is None}
    ids = {local[key]: key for key in members}
    edges = {
        local[node["id"]]: {
            dep["pkg"]
            for dep in node["deps"]
            if dep["pkg"] in local and any(kind["kind"] is None for kind in dep["dep_kinds"])
        }
        for node in metadata["resolve"]["nodes"]
        if node["id"] in members
    }
    return ids, edges


def main():
    problems = []
    root, framework_edges = workspace("Cargo.toml")
    fixture, consumer_edges = workspace("fixtures/starwars/Cargo.toml")

    if fixture.keys() != CONSUMER.keys():
        problems.append(f"fixtures/starwars: members are {sorted(fixture)}")
    if root.keys() & fixture.keys():
        problems.append("the independent consumer must be excluded from the root workspace")

    # A second checkout with the same package names must not satisfy the fixture's dependency.
    expected = {name: {"viaduct_" + dep for dep in deps} for name, deps in {**FRAMEWORK, **CONFORMANCE}.items()}
    expected.update(EXAMPLES)
    for rules, ids, edges in [
        (expected, root, framework_edges),
        (CONSUMER, {**fixture, "viaduct-rs": root.get("viaduct-rs")}, consumer_edges),
    ]:
        for name, deps in rules.items():
            if name not in edges:
                problems.append(f"{name}: missing workspace member")
            elif edges[name] != {ids.get(dep) for dep in deps}:
                problems.append(f"{name}: got {sorted(edges[name])}, expected local packages {sorted(deps)}")

    for problem in problems:
        print("boundary:", problem)
    if not problems:
        print(f"boundaries ok: {len(FRAMEWORK)} framework packages, {len(CONFORMANCE)} conformance packages, "
              f"{len(EXAMPLES) + len(CONSUMER)} example and fixture packages")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
