#!/usr/bin/env python3
"""Records what the engine does for a few requests, and writes a page that plays it.

Builds the app and the tracer of this folder, runs each request, and turns the lines that ran into steps: one for each
time that a function goes on with lines that did not run before in that request. Nothing about the engine is written
down here, so the page follows the code by itself.

  python3 tools/flow/flow.py                       writes tools/flow/target/flow.html and flow.json
  python3 tools/flow/flow.py --before old.json     also marks what is new since that flow.json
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
SHOWN = 25  # lines of code at least, so that a short function is seen with the code around it

# The boxes of the picture in the order in which they follow each other mostly, and which files belong to them. The
# longest match wins. While the app starts, the same files do something else, so there are other boxes.
BOXES = {
    "request": [
        ("Check the query", ["crates/service/", "crates/engine/src/wiring/", "crates/engine/src/api/",
                             "crates/engine/src/runtime/incremental/directive_validation.rs"]),
        ("Make a plan", ["crates/engine/src/runtime/query_plan/", "crates/engine/src/runtime/select/",
                         "crates/engine/src/runtime/constraints.rs"]),
        ("Fetch the fields", ["crates/engine/"]),
        ("Call resolvers", ["crates/module/", "crates/engine/src/runtime/resolvers/",
                            "crates/engine/src/runtime/module_loading/", "crates/cortenql/"]),
        ("Collect calls", ["crates/engine/src/dataloader/"]),
        ("Your code", ["tools/flow/"]),
        ("Write the answer", ["crates/engine/src/runtime/execution/field_completer.rs",
                              "crates/engine/src/runtime/incremental/"]),
    ],
    "start": [
        ("Your code", ["tools/flow/"]),
        ("Put the modules together", ["crates/cortenql/"]),
        ("Read the schema", ["crates/engine/src/wiring/schema_", "crates/engine/src/api/engine_schema.rs"]),
        ("Make the services", ["crates/module/src/runtime/registration.rs", "crates/engine/src/api/services.rs"]),
        ("Collect the resolvers", ["crates/module/", "crates/engine/src/runtime/module_loading/module_resolvers.rs"]),
        ("Build the engine", ["crates/service/", "crates/engine/",
                              "crates/engine/src/runtime/module_loading/dispatcher_registry_factory.rs"]),
        ("Check the resolvers", ["crates/engine/src/runtime/module_loading/", "crates/engine/src/runtime/select/",
                                 "crates/engine/src/runtime/constraints.rs"]),
    ],
}
# These read text, check schemas and count bytes. They run inside of the steps above.
LEFT_OUT = ("crates/graphql/", "crates/errors/", "crates/engine/src/runtime/argument_size.rs",
            "crates/engine/src/runtime/cache_weight.rs", "crates/engine/src/runtime/index.rs")


class Function:
    """A function of the source, found by its indentation, since rustfmt has formatted it."""

    def __init__(self, file, name, first, last, doc, type_doc):
        self.file, self.name, self.first, self.last = file, name, first, last
        self.doc, self.type_doc = doc, type_doc
        self.key = f"{file} {name}"


def doc_above(lines, number):
    """Return the doc comment above a line, with one line for each paragraph and without links."""
    doc, above = [], number - 2
    while above >= 0 and re.match(r" *(///|#\[|\)\])", lines[above]):
        if lines[above].lstrip().startswith("///"):
            doc.insert(0, lines[above].lstrip()[3:].strip())
        above -= 1
    text = re.sub(r"(?<!\n)\n(?![\n*-])", " ", "\n".join(doc))
    return re.sub(r"\[(`[^`]*`|[^\]]*)\](\([^)]*\))?", r"\1", text)


def functions(file):
    """Return for each line the innermost function that it is in."""
    lines = (ROOT / file).read_text().split("\n")
    at, owner, types = [None] * (len(lines) + 1), {}, {}
    for number, line in enumerate(lines, 1):
        found = re.match(r" *(?:pub(?:\(.*?\))? )?(?:struct|enum|trait) (\w+)", line)
        if found:
            types[found[1]] = doc_above(lines, number)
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
        doc = doc_above(lines, number)
        name = "::".join([*[owner[i] for i in sorted(owner) if i < len(indent)][-1:], found[2]])
        function = Function(file, name, number, last, doc, types.get(name.split("::")[0], ""))
        for inside in range(number, last + 1):
            at[inside] = function
    return at


def function_at(file, line, sources):
    """Return the function that a line belongs to, if any."""
    if file not in sources:
        sources[file] = (ROOT / file).read_text().split("\n"), functions(file)
    return sources[file][1][line]


def steps(trace, sources):
    """Turn the lines that ran into steps [function, lines]. Each line is there once, when it runs first.

    Also return the address of each line."""
    entered, addresses, found = set(), {}, []
    for place, address in trace:
        file, line = place.rsplit(":", 1)
        line = int(line)
        if file.startswith(LEFT_OUT) or place in addresses:
            continue
        function = function_at(file, line, sources)
        if function is None:
            continue
        text = sources[file][0]
        # Whether a map compares two keys depends on chance.
        if function.name.endswith(("::eq", "::hash")):
            continue
        # The compiler can load a constant of a function early, such as a message, although the function does not run.
        if line == function.first:
            entered.add(function)
        if function not in entered or not re.search(r"\w", text[line - 1]):
            continue
        addresses[place] = address
        if not found or found[-1][0] is not function:
            found.append([function, []])
        found[-1][1].append(line)
    return found, addresses


def record(sources):
    """Build the app and the tracer, and run each request in the tracer, and then in gdb to read the variables."""
    subprocess.run(["cargo", "build", "--locked", "--bins"], cwd=HERE, check=True)
    metadata = subprocess.check_output(["cargo", "metadata", "--format-version", "1", "--no-deps"], cwd=HERE)
    programs = Path(json.loads(metadata)["target_directory"]) / "debug"
    OUT.mkdir(exist_ok=True)

    def run(request):
        name, title, query = request
        lines = OUT / f"{name}.txt"
        answer = subprocess.check_output([programs / "trace", ROOT, lines, programs / "app", name], timeout=300)
        played, addresses = steps(map(str.split, lines.read_text().splitlines()), sources)
        if not played:
            sys.exit(f"{name}: no line of CortenQL was recorded")
        # The callers are only needed where a step begins.
        begins = {f"{function.file}:{ran[0]}" for function, ran in played}
        lines.write_text("".join(f"{place} {address} {int(place in begins)}\n" for place, address in addresses.items()))
        values = lines.with_suffix(".json")
        command = ["rust-gdb", "-batch", "-ex", f"py ROOT, LINES, OUT = {str(ROOT) + os.sep!r}, {str(lines)!r}, {str(values)!r}", "-x", HERE / "values.py"]
        subprocess.run([*command, "--args", programs / "app", name], check=True, stdout=subprocess.DEVNULL, timeout=300)
        # Paths of this computer mean nothing to a reader.
        seen = json.loads(values.read_text().replace(f"{ROOT}/", ""))
        return name, title, query, json.loads(answer or "[]"), played, seen

    with ThreadPoolExecutor(os.cpu_count()) as pool:
        return list(pool.map(run, json.loads(subprocess.check_output([programs / "app"]))))


def variables(function, lines, values):
    """Return the variables that each line sees. The first line of a function gets the arguments from the next one."""
    seen = [values[f"{function.file}:{line}"][0] for line in lines]
    if lines[0] == function.first and len(lines) > 1:
        seen[0] = seen[1]
    return seen


def waiting(function, places, sources):
    """Return the functions that wait for this one, the nearest first. A closure belongs to the function around it."""
    found = []
    for place in places:
        file, line = place.rsplit(":", 1)
        caller = function_at(file, int(line), sources)
        if caller and caller is not function and caller not in found and not file.startswith(LEFT_OUT):
            found.append(caller)
    return found


def number_of(seen, texts, sets):
    """Return the number of a set of variables, which has the numbers of its names and values."""
    numbers = tuple(texts.setdefault(text, len(texts)) for pair in seen.items() for text in pair)
    return sets.setdefault(numbers, len(sets))


def box_of(file, boxes):
    """Return the number of the box that a file belongs to."""
    return max(range(len(boxes)), key=lambda box: max([len(start) for start in boxes[box][1] if file.startswith(start)], default=0))


def code_of(function, lines):
    """Return the first line to show and the text from there: the function, its comment and the code around it."""
    start = function.first
    while start > 1 and re.match(r" *(///|#\[|\)\])", lines[start - 2]):
        start -= 1
    missing = max(SHOWN - (function.last - start + 1), 0)
    start = max(start - missing // 2, 1)
    last = min(max(function.last, start + SHOWN - 1), len(lines) - 1)
    start = max(min(start, last - SHOWN + 1), 1)
    return start, lines[start - 1:last]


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

    sources, numbers, shown, requests, flow = {}, {}, [], [], {}
    # Many lines see the same variables, so each text and each set of variables is there once.
    texts, sets = {}, {}

    def show(function):
        """Return the number of a function on the page."""
        if function not in numbers:
            numbers[function] = len(shown)
            start, text = code_of(function, sources[function.file][0])
            shown.append({"file": function.file, "name": function.name, "first": function.first,
                          "last": function.last, "start": start,
                          "doc": function.doc, "typeDoc": function.type_doc,
                          "box": {kind: box_of(function.file, boxes) for kind, boxes in BOXES.items()},
                          "text": text})
        return numbers[function]

    for name, title, query, answer, played, values in record(sources):
        ran, shown_steps = flow.setdefault(name, {}), []
        for function, lines in played:
            text = sources[function.file][0]
            ran.setdefault(function.key, []).extend(text[line - 1].strip() for line in lines)
            seen = [number_of(seen, texts, sets) for seen in variables(function, lines, values)]
            callers = waiting(function, values[f"{function.file}:{lines[0]}"][1], sources)
            shown_steps.append([show(function), lines, seen, [show(caller) for caller in callers]])
        requests.append({"name": name, "title": title, "query": query, "answer": answer, "steps": shown_steps})

    changes = compare(flow, json.loads(before.read_text())) if before and before.exists() else None
    commit = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    data = {"commit": commit, "functions": shown, "requests": requests,
            "boxes": {kind: [name for name, _ in boxes] for kind, boxes in BOXES.items()},
            "texts": list(texts), "sets": list(sets), "changes": changes}
    page = (HERE / "flow.html").read_text()
    page = page.replace("/*DATA*/", json.dumps(data, separators=(",", ":")).replace("</", "<\\/"))
    (OUT / "flow.html").write_text(page)
    (OUT / "flow.json").write_text(json.dumps(flow))
    titles = {request["name"]: request["title"] for request in requests}
    text = "There is no earlier flow to compare with.\n" if changes is None else summary(changes, titles)
    (OUT / "summary.md").write_text(text)
    print(text + f"Wrote {OUT / 'flow.html'}")


if __name__ == "__main__":
    main()
