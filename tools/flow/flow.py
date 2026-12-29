#!/usr/bin/env python3
"""Records which lines of the engine run for a few requests, and says what changed.

Builds the app and the tracer of this folder and runs each request. Nothing about the engine is written down here, so
this follows the code by itself.

  python3 tools/flow/flow.py                       writes flow.json and summary.md to tools/flow/target
  python3 tools/flow/flow.py --before old.json     compares with that flow.json
"""
import argparse
import json
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OUT = HERE / "target"

# These read text, check schemas and count bytes. They would hide the rest.
LEFT_OUT = ("crates/graphql/", "crates/errors/", "crates/engine/src/runtime/argument_size.rs",
            "crates/engine/src/runtime/cache_weight.rs", "crates/engine/src/runtime/index.rs")


class Function:
    """A function of the source, found by its indentation, since rustfmt has formatted it."""

    def __init__(self, file, name, first):
        self.name, self.first = name, first
        self.key = f"{file} {name}"


def functions(file):
    """Return for each line the innermost function that it is in."""
    lines = (ROOT / file).read_text().split("\n")
    at, owner = [None] * (len(lines) + 1), {}
    for number, line in enumerate(lines, 1):
        impl = re.match(r"( *)(?:unsafe )?(?:impl\b(?:<.*?>)? (?:.* for )?|trait |pub trait )(?:\w+::)*(\w+)", line)
        if impl:
            owner = {**owner, len(impl[1]): impl[2]}
        elif re.match(r" *\}$", line):
            owner.pop(len(line) - 1, None)
        found = re.match(r"( *)(?:pub(?:\(.*?\))? )?(?:const |async |unsafe |extern \"C\" )*fn (\w+)", line)
        if not found:
            continue
        indent = found[1]
        last = number
        if not line.endswith("}"):
            while last < len(lines) and lines[last - 1] not in (indent + "}", indent + ");"):
                last += 1
        name = "::".join([*[owner[i] for i in sorted(owner) if i < len(indent)][-1:], found[2]])
        function = Function(file, name, number)
        for inside in range(number, last + 1):
            at[inside] = function
    return at


def steps(trace, sources):
    """Turn the lines that ran into steps [file, function, lines]. Each line is there once, when it runs first."""
    entered, seen, found = set(), set(), []
    for place in trace:
        file, line = place.rsplit(":", 1)
        line = int(line)
        if file.startswith(LEFT_OUT) or place in seen:
            continue
        if file not in sources:
            sources[file] = (ROOT / file).read_text().split("\n"), functions(file)
        text, at = sources[file]
        function = at[line]
        if function is None:
            continue
        # Whether a map compares two keys depends on chance.
        if function.name.endswith(("::eq", "::hash")):
            continue
        # The compiler can load a constant of a function early, such as a message, although the function does not run.
        if line == function.first:
            entered.add(function)
        if function not in entered or not re.search(r"\w", text[line - 1]):
            continue
        seen.add(place)
        if not found or found[-1][1] is not function:
            found.append([file, function, []])
        found[-1][2].append(line)
    return found


def record():
    """Build the app and the tracer, and run each request in the tracer."""
    subprocess.run(["cargo", "build", "--locked", "--bins"], cwd=HERE, check=True)
    metadata = subprocess.check_output(["cargo", "metadata", "--format-version", "1", "--no-deps"], cwd=HERE)
    programs = Path(json.loads(metadata)["target_directory"]) / "debug"
    OUT.mkdir(exist_ok=True)

    def run(request):
        name, title, _ = request
        lines = OUT / f"{name}.txt"
        subprocess.check_output([programs / "trace", ROOT, lines, programs / "app", name], timeout=300)
        return name, title, lines.read_text().split()

    with ThreadPoolExecutor(os.cpu_count()) as pool:
        return list(pool.map(run, json.loads(subprocess.check_output([programs / "app"]))))


def compare(flow, before):
    """Return the functions of each request that are new, that run other lines, and that no longer run."""
    changes = {}
    for request in flow.keys() & before.keys():
        now, old = flow[request], before[request]
        other = [key for key in now if key in old and set(now[key]) != set(old[key])]
        found = [key for key in now if key not in old], other, [key for key in old if key not in now]
        if any(found):
            changes[request] = found
    return changes


def summary(changes, titles):
    """Write the changes as Markdown, for the overview of the run on GitHub."""
    if not changes:
        return "The requests run through the same lines as before.\n"
    text = ""
    for number, word in enumerate(("New in the flow", "Runs other lines", "No longer runs")):
        where = {}
        for request, title in titles.items():
            for key in changes.get(request, [[], [], []])[number]:
                where.setdefault(key, []).append(title)
        rows = []
        for key, found in where.items():
            file, name = key.split(" ")
            requests = ", ".join(found) if len(found) < 4 else f"{len(found)} of {len(titles)} requests"
            rows.append(f"- `{name}` in `{file}`: {requests}")
        if rows:
            more = [f"- and {len(rows) - 50} more"] if len(rows) > 50 else []
            text += "\n".join([f"### {word}\n", *rows[:50], *more]) + "\n\n"
    return text


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--before", type=Path, help="the flow.json of the code to compare with")
    before = parser.parse_args().before

    sources, titles, flow = {}, {}, {}
    for name, title, trace in record():
        titles[name] = title
        ran = flow[name] = {}
        for file, function, lines in steps(trace, sources):
            text = sources[file][0]
            ran.setdefault(function.key, []).extend(text[line - 1].strip() for line in lines)
        if not ran:
            sys.exit(f"{name}: no line of CortenQL was recorded")

    changes = compare(flow, json.loads(before.read_text())) if before and before.exists() else None
    (OUT / "flow.json").write_text(json.dumps(flow))
    text = "There is no earlier flow to compare with.\n" if changes is None else summary(changes, titles)
    (OUT / "summary.md").write_text(text)
    print(text)


if __name__ == "__main__":
    main()
