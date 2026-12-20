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


ROOT = Path(__file__).resolve().parents[2]


def published():
    """The manifests of the packages that are released, by package name."""
    manifests = {}
    for manifest in sorted((ROOT / "crates").glob("*/Cargo.toml")):
        package = tomllib.loads(manifest.read_text())["package"]
        if package.get("publish", True):
            manifests[package["name"]] = manifest
    return manifests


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
                if "path" in config or "version" not in config:
                    raise ValueError(f"{name}: {dep} must resolve through the registry")
            if name == "viaduct-rs" and normalized["lib"]["name"] != "viaduct":
                raise ValueError("The public library must be imported as viaduct")
        # Cargo unpacks each archive here during verification.
        packages[name] = directory / stem
    return packages


def run_consumer(packages, toolchain):
    readme = (packages["viaduct-rs"] / "README.md").read_text()
    with tempfile.TemporaryDirectory() as work:
        app = Path(work)
        (app / "src").mkdir()
        for language, filename in (("toml", "Cargo.toml"), ("graphql", "schema.graphqls"), ("rust", "src/main.rs")):
            content = re.search(r"```" + language + r"\n(.*?)```", readme, re.S)[1]
            if language == "toml":
                content = '[package]\nname = "hello-viaduct"\nversion = "0.1.0"\nedition = "2024"\n' + content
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
        renamed, count = re.subn(r'^viaduct-rs = "([^"]+)"$', r'graph = { package = "viaduct-rs", version = "\1" }',
                                 manifest.read_text(), flags=re.M)
        if count != 1:
            raise ValueError("Expected the one-line viaduct-rs dependency in the README")
        manifest.write_text(renamed)
        main = app / "src/main.rs"
        main.write_text("extern crate graph as viaduct;\n" + main.read_text())
        subprocess.run([*cargo, "run", "--locked", "--quiet"], cwd=app, check=True)
        print("Renamed dependency passed")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--allow-dirty", action="store_true")
    parser.add_argument("--consumer-toolchain", help="rustup toolchain for the fresh consumer")
    args = parser.parse_args()
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve()
    os.environ["CARGO_TARGET_DIR"] = str(target)
    command = ["cargo", "package", "--locked"]
    for name in published():
        command += ["-p", name]
    if args.allow_dirty:
        command.append("--allow-dirty")
    subprocess.run(command, cwd=ROOT, check=True)
    run_consumer(check_archives(target / "package"), args.consumer_toolchain)


if __name__ == "__main__":
    main()
