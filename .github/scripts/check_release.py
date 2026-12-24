"""Exercise the registry README against the exact archives built by cargo package. No uploads."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import tarfile
import tempfile
import tomllib


# The only package that nothing depends on: it has a program and no library.
COMMAND = "cortenql-cli"
ROOT = Path(__file__).resolve().parents[2]
# The crates.io categories that the packages use, from https://crates.io/category_slugs. Others are ignored there.
CATEGORIES = {"asynchronous", "development-tools::build-utils", "command-line-utilities", "web-programming"}


def published():
    """The manifests of the packages that are released, by package name."""
    manifests = {}
    for manifest in sorted((ROOT / "crates").glob("*/Cargo.toml")):
        package = tomllib.loads(manifest.read_text())["package"]
        if package.get("publish", True):
            manifests[package["name"]] = manifest
    return manifests


def check_manifests():
    """Check that nothing else can be published, and that the packages require exactly each other."""
    workspace = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]
    version = workspace["package"]["version"]
    names = published()
    for name in names.keys() - {COMMAND}:
        if workspace["dependencies"][name]["version"] != f"={version}":
            raise ValueError(f"{name}: the workspace must require ={version}")
    metadata = ["cargo", "metadata", "--no-deps", "--format-version", "1", "--locked"]
    for package in json.loads(subprocess.check_output(metadata, cwd=ROOT))["packages"]:
        # An empty list is `publish = false`.
        if package["name"] not in names and package["publish"] != []:
            raise ValueError(f"{package['manifest_path']}: needs publish = false")


def check_package(name, package, files, readme):
    """Check what crates.io and docs.rs show of a package, and that the archive has no tests."""
    for key in ("description", "license", "repository", "documentation", "readme", "rust-version"):
        if not package.get(key):
            raise ValueError(f"{name}: no {key}")
    # The documentation of the command is the site itself, and Cargo warns if both links are the same.
    if not package.get("homepage") and name != COMMAND:
        raise ValueError(f"{name}: no homepage")
    if not 1 <= len(package["keywords"]) <= 5 or any(len(keyword) > 20 for keyword in package["keywords"]):
        raise ValueError(f"{name}: crates.io takes up to five keywords of up to 20 characters")
    if not package["categories"] or not CATEGORIES.issuperset(package["categories"]):
        raise ValueError(f"{name}: unknown category in {package['categories']}")
    unneeded = [file for file in files if re.search(r"(^|/)(tests|testdata)/|^schema/", file)]
    if unneeded:
        raise ValueError(f"{name}: the archive has {unneeded}")
    # crates.io resolves relative links against the repository, where the packaged README does not exist.
    relative = re.findall(r"\]\((?!https://|#)[^)]*\)", readme)
    if relative:
        raise ValueError(f"{name}: relative links in the README: {relative}")
    if f"Rust {package['rust-version']}" not in readme and f"version is {package['rust-version']}" not in readme:
        raise ValueError(f"{name}: the README must state the minimum Rust version")


def check_archives(directory):
    """Check manifests, license data and local dependency versions in the actual tarballs."""
    packages = {}
    version = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]["package"]["version"]
    for name in published():
        stem = f"{name}-{version}"
        with tarfile.open(directory / f"{stem}.crate") as archive:
            def read(path):
                return archive.extractfile(f"{stem}/{path}").read()

            for path in ("LICENSE", "NOTICE"):
                if read(path).decode().splitlines() != (ROOT / path).read_text().splitlines():
                    raise ValueError(f"{name}: stale {path}")
            normalized = tomllib.loads(read("Cargo.toml").decode())
            for dep, config in normalized.get("dependencies", {}).items():
                if "path" in config or "git" in config or "version" not in config:
                    raise ValueError(f"{name}: {dep} must resolve through the registry")
            files = [member.name.removeprefix(f"{stem}/") for member in archive.getmembers()]
            package = normalized["package"]
            check_package(name, package, files, read(package["readme"]).decode())
            if name == "cortenql" and normalized["lib"]["name"] != "cortenql":
                raise ValueError("The public library must be imported as cortenql")
        # Cargo unpacks each archive here during verification.
        packages[name] = directory / stem
    return packages


def run_consumer(packages, toolchain):
    readme = (packages["cortenql"] / "README.md").read_text()
    with tempfile.TemporaryDirectory() as work:
        app = Path(work)
        (app / "src").mkdir()
        (app / "schema").mkdir()
        for language, filename in (("toml", "Cargo.toml"), ("graphql", "schema/greetings.graphqls"), ("rust", "src/main.rs")):
            content = re.search(r"```" + language + r"\n(.*?)```", readme, re.S)[1]
            if language == "toml":
                content = '[package]\nname = "hello-cortenql"\nversion = "0.1.0"\nedition = "2024"\n' + content
                # Only the test harness supplies these overrides. Never resolve to the source checkout.
                content += "\n[patch.crates-io]\n"
                for name, path in packages.items():
                    content += f"{name} = {{ path = {json.dumps(path.as_posix())} }}\n"
            (app / filename).write_text(content)
        cargo = ["cargo"] + (["+" + toolchain] if toolchain else [])
        subprocess.run([*cargo, "run", "--quiet"], cwd=app, check=True)
        tree = subprocess.check_output([*cargo, "tree", "--locked", "--prefix", "none"], cwd=app, text=True)
        for path in packages.values():
            if f"({path})" not in tree:
                raise ValueError(f"Consumer did not use {path}")
        print(f"README passed using all {len(packages)} packaged crates")

        # An explicitly renamed dependency needs a crate-root alias for generated code.
        manifest = app / "Cargo.toml"
        renamed, count = re.subn(r'^cortenql = "([^"]+)"$', r'graph = { package = "cortenql", version = "\1" }',
                                 manifest.read_text(), flags=re.M)
        if count != 1:
            raise ValueError("Expected the one-line cortenql dependency in the README")
        manifest.write_text(renamed)
        main = app / "src/main.rs"
        main.write_text("extern crate graph as cortenql;\n" + main.read_text())
        subprocess.run([*cargo, "run", "--locked", "--quiet"], cwd=app, check=True)
        print("Renamed dependency passed")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--allow-dirty", action="store_true")
    parser.add_argument("--consumer-toolchain", help="rustup toolchain for the fresh consumer")
    args = parser.parse_args()
    check_manifests()
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve()
    os.environ["CARGO_TARGET_DIR"] = str(target)
    command = ["cargo", "package", "--locked"]
    for name in published():
        command += ["-p", name]
    if args.allow_dirty:
        command.append("--allow-dirty")
    subprocess.run(command, cwd=ROOT, check=True)
    packages = check_archives(target / "package")
    del packages[COMMAND]
    run_consumer(packages, args.consumer_toolchain)


if __name__ == "__main__":
    main()
