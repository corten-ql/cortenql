#!/usr/bin/env python3
"""Checks the direct dependencies between the packages of this repository.

Reads `cargo metadata` and compares the normal (not dev, not build) dependencies of each package, by package
identity, with the table below.
Run from the root: python3 .github/scripts/check_boundaries.py
"""
import json
import subprocess
import sys

# Framework package -> the framework packages it may depend on directly. docs/architecture.md has the same tables.
FRAMEWORK = {
    "cortenql": {"engine", "errors", "graphql", "macros", "service", "tenant_api", "tenant_runtime"},
    "cortenql_service": {"engine", "errors", "graphql"},
    "cortenql_tenant_runtime": {"engine", "errors", "graphql", "macros", "tenant_api"},
    "cortenql_tenant_api": {"engine", "errors", "graphql"},
    "cortenql_engine": {"errors", "graphql"},
    "cortenql_graphql": {"errors"},
    "cortenql_errors": set(),
    "cortenql_macros": {"codegen"},
    "cortenql_codegen": {"errors", "graphql"},
}
# The packages under conformance/, in the same form. The oracles must not share code with what they judge.
CONFORMANCE = {
    "cortenql_conformance_model": set(),
    "cortenql_conformance": {"conformance_model", "engine", "errors", "graphql"},
}
# Example packages -> the local packages they may depend on directly.
EXAMPLES = {
    "greetings": {"cortenql"},
    "cli_starter": {"cortenql", "greetings"},
    "tasks": {"cortenql"},
    "todo_app": {"cortenql", "tasks"},
    "blog_contract": {"cortenql"},
    "accounts": {"cortenql", "blog_contract"},
    "posts": {"cortenql", "blog_contract"},
    "blog_app": {"cortenql", "blog_contract", "accounts", "posts"},
    "tutorials": {"cortenql"},
    "docs_snippets": {"cortenql"},
    "starwars_contract": {"cortenql"},
    "filmography": {"cortenql", "starwars_contract"},
    "universe": {"cortenql", "starwars_contract"},
    "starwars": {"cortenql", "starwars_contract", "filmography", "universe"},
}


def workspace():
    """Return member IDs and their direct local dependencies, keeping Cargo's source identity."""
    command = ["cargo", "metadata", "--format-version", "1", "--locked"]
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
    ids, edges = workspace()
    expected = {name: {"cortenql_" + dep for dep in deps} for name, deps in {**FRAMEWORK, **CONFORMANCE}.items()}
    expected.update(EXAMPLES)

    for name in sorted(ids.keys() - expected.keys()):
        problems.append(f"{name}: this workspace member has no rule")
    for name, deps in expected.items():
        if name not in edges:
            problems.append(f"{name}: missing workspace member")
        elif edges[name] != {ids.get(dep) for dep in deps}:
            problems.append(f"{name}: got {sorted(edges[name])}, expected local packages {sorted(deps)}")

    for problem in problems:
        print("boundary:", problem)
    if not problems:
        print(f"boundaries ok: {len(FRAMEWORK)} framework packages, {len(CONFORMANCE)} conformance packages, "
              f"{len(EXAMPLES)} example packages")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
