#!/usr/bin/env python3
"""Checks that the suite notices bugs. Each patch here adds one to the engine.

Copies the repository to a temporary directory, so the checkout is never changed. There it applies each patch,
checks that the result compiles, runs the tests of this package, requires that one of them fails, and reverts.
Run from anywhere: python3 conformance/suite/canaries/run.py [part of a name ...]

With --only-apply it only checks that each patch still fits the code, which takes a second. With --shard 2/4 it runs
the second quarter of the patches, so that several machines can share the work.
"""
import argparse
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
TEST = ["cargo", "test", "--locked", "-p", "cortenql_conformance", "--no-fail-fast"]


def copy_repository(target):
    """Copies all files that git tracks or would add."""
    command = ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"]
    for name in set(subprocess.check_output(command, cwd=ROOT, text=True).split("\0")):
        if name and (ROOT / name).is_file():
            (target / name).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, target / name)


def run(work, arguments=()):
    environment = {**os.environ, "CARGO_TARGET_DIR": str(work.parent / "target")}
    result = subprocess.run([*TEST, *arguments], cwd=work, env=environment, text=True, errors="replace",
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    return result.returncode == 0, result.stdout


def failures(output):
    """Returns the tests that noticed a bug. A stored case that behaves differently is not enough, so a test of
    spec.rs counts only if it found a case. The other files do not read the stored cases."""
    caught = set()
    if "the engine does not give back its thread" in output:
        # The watch ends the process, so there is no line about the test.
        caught.add("the watch for blocked threads")
    for part in re.split(r"^ +Running ", output, flags=re.M):
        is_spec = part.startswith("tests/spec.rs")
        caught.update(re.findall(r"^(\w+) fails with CONFORMANCE_SEED" if is_spec else r"^test (\w+) \.\.\. FAILED", part, re.M))
    return caught


def stale(work, patch):
    """Returns why the patch does not fit the code, or None."""
    result = subprocess.run(["git", "apply", "--check", str(patch)], cwd=work, text=True, stderr=subprocess.PIPE)
    return f"no longer fits the code, make the same mistake in the new code\n{result.stderr}" if result.returncode else None


def shard(text):
    """Reads 2/4 as (2, 4)."""
    number, count = map(int, text.split("/"))
    if not 1 <= number <= count:
        raise ValueError(text)
    return number, count


def check(work, patch):
    """Returns what is wrong with the canary, or None, and which tests failed."""
    corpus = set((work / "conformance/suite/corpus").iterdir())
    if problem := stale(work, patch):
        return problem, []
    subprocess.run(["git", "apply", str(patch)], cwd=work, check=True)
    try:
        compiles, output = run(work, ["--no-run"])
        if not compiles:
            return f"does not compile\n{output[-3000:]}", []
        passes, output = run(work)
        caught = failures(output)
        return (None, caught) if caught else (f"not caught\n{output[-3000:]}", [])
    finally:
        subprocess.run(["git", "apply", "--reverse", str(patch)], cwd=work, check=True)
        # The new cases belong to the bug that was just removed.
        for path in set((work / "conformance/suite/corpus").iterdir()) - corpus:
            path.unlink()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("names", nargs="*", metavar="part of a name")
    parser.add_argument("--only-apply", action="store_true")
    parser.add_argument("--shard", type=shard, default=(1, 1), metavar="K/N")
    options = parser.parse_args()
    patches = sorted(HERE.glob("*.patch"))
    if options.names:
        patches = [patch for patch in patches if any(part in patch.name for part in options.names)]
    number, count = options.shard
    patches = patches[number - 1::count]
    if options.only_apply:
        problems = [f"{patch.stem}: {problem}" for patch in patches if (problem := stale(ROOT, patch))]
        print("\n".join(problems) or f"All {len(patches)} canaries fit the code")
        sys.exit(bool(problems))
    with tempfile.TemporaryDirectory() as temporary:
        work = Path(temporary) / "repository"
        copy_repository(work)
        # `git apply` outside of a repository would look for one further up.
        subprocess.run(["git", "init", "--quiet"], cwd=work, check=True)
        passes, output = run(work)
        if not passes:
            sys.exit(f"The suite fails without any canary:\n{output[-5000:]}")
        missed = 0
        for patch in patches:
            problem, caught = check(work, patch)
            missed += problem is not None
            print(f"{patch.stem}: {problem or 'caught by ' + ', '.join(sorted(caught))}", flush=True)
    print(f"{len(patches) - missed} of {len(patches)} canaries caught")
    sys.exit(missed > 0)


if __name__ == "__main__":
    main()
