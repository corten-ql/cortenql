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
    "cortenql": {"codegen", "engine", "errors", "graphql", "macros", "service", "tenant_api", "tenant_runtime"},
    "cortenql_service": {"engine", "errors", "graphql"},
    "cortenql_tenant_runtime": {"engine", "errors", "graphql", "macros", "tenant_api"},
    "cortenql_tenant_api": {"engine", "errors", "graphql"},
    "cortenql_engine": {"errors", "graphql"},
    "cortenql_graphql": {"errors"},
    "cortenql_errors": set(),
    "cortenql_macros": {"codegen"},
    "cortenql_codegen": {"errors", "graphql"},
    "cortenql-cli": set(),
}
# The packages under conformance/, in the same form. The oracles must not share code with what they judge.
CONFORMANCE = {
    "cortenql_conformance_model": set(),
    "cortenql_conformance": {"conformance_model", "engine", "errors", "graphql"},
}
# Apps outside of examples/ -> the local packages they may depend on directly.
APPS = {
    "cortenql_parity": {"cortenql", "cortenql_conformance_model"},
    "docs_snippets": {"cortenql"},
}
# The packages of the workspace in examples/, in the same form. Their `cortenql` is the one of crates.io.
EXAMPLES = {
    "greetings": {"cortenql"},
    "cli_starter": {"cortenql", "greetings"},
    "tasks": {"cortenql"},
    "todo_app": {"cortenql", "tasks"},
    "blog_errors": {"cortenql"},
    "accounts": {"cortenql", "blog_errors"},
    "posts": {"cortenql", "blog_errors"},
    "blog_app": {"cortenql", "accounts", "posts"},
    "tutorials": {"cortenql"},
    "filmography": {"cortenql"},
    "universe": {"cortenql"},
    "starwars": {"cortenql", "filmography", "universe"},
}


def workspace(manifest):
    """Return member IDs and their direct dependencies on local and framework packages, by Cargo's identity."""
    command = ["cargo", "metadata", "--format-version", "1", "--locked", "--manifest-path", manifest]
    metadata = json.loads(subprocess.check_output(command))
    members = set(metadata["workspace_members"])
    local = {p["id"]: p["name"] for p in metadata["packages"]
             if p["source"] is None or p["name"].startswith("cortenql")}
    ids = {name: key for key, name in local.items()}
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


def check(manifest, expected):
    """Return where the members of a workspace differ from the table."""
    problems = []
    ids, edges = workspace(manifest)
    for name in sorted(edges.keys() - expected.keys()):
        problems.append(f"{name}: this workspace member has no rule")
    for name, deps in expected.items():
        if name not in edges:
            problems.append(f"{name}: missing workspace member")
        elif edges[name] != {ids.get(dep) for dep in deps}:
            problems.append(f"{name}: got {sorted(edges[name])}, expected packages {sorted(deps)}")
    return problems


def main():
    expected = {name: {"cortenql_" + dep for dep in deps} for name, deps in {**FRAMEWORK, **CONFORMANCE}.items()}
    problems = check("Cargo.toml", {**expected, **APPS}) + check("examples/Cargo.toml", EXAMPLES)

    for problem in problems:
        print("boundary:", problem)
    if not problems:
        print(f"boundaries ok: {len(FRAMEWORK)} framework packages, {len(CONFORMANCE)} conformance packages, "
              f"{len(APPS)} apps, {len(EXAMPLES)} example packages")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
