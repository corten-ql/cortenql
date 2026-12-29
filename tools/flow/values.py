"""Runs in gdb, with the printers of Rust. Writes what the variables hold when each line runs for the first time, and who called.

  rust-gdb -batch -ex "py ROOT, LINES, OUT = '/repository/', 'lines.txt', 'values.json'" -x values.py --args app query

LINES has a place, its address and whether to find the callers on each line.
"""
import json
import os
import re

import gdb

LONGEST = 160  # characters of a text
ITEMS = 5  # entries of a list or a map
SIMPLE = (gdb.TYPE_CODE_INT, gdb.TYPE_CODE_BOOL, gdb.TYPE_CODE_FLT, gdb.TYPE_CODE_CHAR, gdb.TYPE_CODE_ENUM)
COMPLETE = 0  # what `OnceLock` has when it is set
PARTS = 50  # parts of a variable
DEPTH = 4
FRAMES = 80  # that are searched for callers
CALLERS = 12
# These only hold another value, which is what matters.
WRAPPERS = {"Arc", "Rc", "Box", "Cell", "RefCell", "UnsafeCell", "SyncUnsafeCell", "NonNull", "Unique", "Pin", "Mutex", "RwLock",
            "ManuallyDrop", "MaybeDangling", "OnceCell", "Node", "AssertUnwindSafe", "Ref", "RefMut"}
INNER = ("value", "__0", "data", "pointer", "__pointer", "inner", "ptr")
# What a map needs besides its entries, and what helps only the compiler.
HIDDEN = {"PhantomData", "RandomState", "Notify", "LinkedList", "Global"}
# These hold a whole schema or a whole program, which would hide the rest.
LARGE = {"DispatcherRegistry", "Document", "ExecutableDocument", "RequestState", "DocumentCache", "QueryPlanCache", "EngineSchema", "GraphQLSchema", "Schema", "StandardEngine", "EngineConfiguration", "Instant", "Waker", "Notify", "Context", "DefaultHasher", "AtomicWaker"}
printers = {}
sources = {}
left = 0


def base_of(kind):
    """Return the name of a type without its path and its generic arguments."""
    return str(kind).split("<")[0].split("::")[-1]


def printer_of(value, kind):
    """Return the printer of Rust for a value. Looking it up is slow, so each type is looked up once."""
    name = str(kind)
    if name not in printers:
        found = gdb.default_visualizer(value)
        printers[name] = found and type(found)
        return found
    return printers[name] and printers[name](value)


def quoted(text):
    text = text if len(text) <= LONGEST else text[:LONGEST] + "…"
    return json.dumps(text, ensure_ascii=False)


def plain(value):
    """Return the number inside of an atomic number or a similar wrapper."""
    while value.type.strip_typedefs().code == gdb.TYPE_CODE_STRUCT:
        value = value[max(value.type.strip_typedefs().fields(), key=lambda field: field.type.sizeof)]
    return value


def held(value):
    """Return what is inside of the cells of a value that is set later."""
    while base_of(value.type.strip_typedefs()) in ("UnsafeCell", "MaybeUninit"):
        names = [field.name for field in value.type.strip_typedefs().fields()]
        value = value["value" if "value" in names else "__0"]
    return value


def bytes_at(address, size):
    """Return the text that is at an address."""
    size = min(int(size), 4 * LONGEST)
    return bytes(gdb.selected_inferior().read_memory(int(address), size)).decode("utf-8", "replace") if size else ""


def text_of(value, depth=DEPTH):
    """Return a value as text that looks like Rust, or `…` for one that is not there, such as one that was moved."""
    try:
        return read(value, depth)
    except (gdb.error, AttributeError, IndexError, OverflowError, TypeError, ValueError):
        return "…"


def read(value, depth):
    global left
    left -= 1
    if left < 0 or depth < 0:
        return "…"
    kind = value.type.strip_typedefs()
    if kind.code in (gdb.TYPE_CODE_PTR, gdb.TYPE_CODE_REF):
        target = kind.target().strip_typedefs()
        if target.code == gdb.TYPE_CODE_FUNC:
            return "a function"
        return "null" if int(value) == 0 else text_of(value.dereference(), depth)
    if kind.code != gdb.TYPE_CODE_STRUCT:
        # Not an array or a union: gdb would print all of it.
        return str(value).split("::")[-1] if kind.code in SIMPLE else "…"

    base = base_of(kind)
    fields = [field for field in kind.fields() if not field.artificial]
    names = [field.name for field in fields]
    if "vtable" in names:
        return named_trait(str(kind))
    if names == ["data_ptr", "length"] and base in ("&str", "&mut str"):
        size = int(value["length"])
        return quoted(value["data_ptr"].string("utf-8", "replace", size)) if size else '""'
    if base in LARGE:
        return base
    if base.startswith("{closure"):
        return "a closure"
    if base.startswith("{async") or base in ("Receiver", "Sender", "Shared") and "futures" in str(kind):
        return "a future"
    if re.match(r"(core|alloc|std|hashbrown|indexmap)::(\w+::)*(iter|into_iter|drain)\w*::", str(kind)):
        return "an iterator"
    if base.startswith("Atomic"):
        return text_of(plain(value), depth)
    if base == "SetOnce":
        return text_of(held(value["value"]), depth) if int(plain(value["value_set"])) else "not set yet"
    if base == "MutexGuard":
        return text_of(value["lock"].dereference(), depth)
    if base == "HeaderSlice":
        return text_of(value["slice"], depth)
    # A type, a field or something else of a schema or a query.
    if str(kind).startswith("apollo_compiler::") and "name" in names:
        name = text_of(value["name"], depth)
        return base if name == "None" else f"{base} {name}"
    if str(kind).startswith(("serde_json", "apollo_compiler::response::", "serde_json_bytes")) and names in (["map"], ["n"]):
        inner = text_of(value[names[0]], depth)
        return inner if base == "Map" else inner.strip('"')
    if base == "OnceLock":
        if int(plain(value["once"]["inner"]["state_and_queued"])) != COMPLETE:
            return "not set yet"
        return text_of(held(value["value"]), depth)
    if base == "MaybeUninit":
        return "…"
    if base == "Name" and "len" in names:
        return quoted(bytes_at(value["ptr"]["pointer"], value["len"]))
    if base == "String":
        inner = value["vec"]
        return quoted(bytes_at(address_in(inner), inner["len"]))
    if base == "IndexMap":
        return listed(value["core"]["entries"], depth, "{}", lambda entry, depth: pair(entry["key"], entry["value"], depth))
    if base == "IndexSet":
        return listed(value["map"]["core"]["entries"], depth, "{}", lambda entry, depth: text_of(entry["key"], depth))
    if base in ("Vec", "VecDeque"):
        return listed(value, depth, "[]", text_of)
    if names == ["data_ptr", "length"]:
        first, size = value["data_ptr"], int(value["length"])
        shown = [text_of((first + index).dereference(), depth - 1) for index in range(min(size, ITEMS))]
        return "[" + ", ".join(shown + ["…"] * (size > ITEMS)) + "]"
    if base in ("HashMap", "HashSet"):
        return hashed(value, depth, base)
    # One case of an enum, such as `Some(1)`.
    if len(names) == 1 and names[0] and names[0][0].isupper():
        inner = value[fields[0]]
        parts = [field for field in inner.type.fields() if not field.artificial]
        if not parts:
            return names[0]
        if base == "Value" and "json" in str(kind).lower():
            return text_of(inner[parts[0]], depth)
        return names[0] + body(inner, parts, depth)

    if base not in WRAPPERS:
        printer = printer_of(value, kind)
        hint = printer.display_hint() if hasattr(printer, "display_hint") else None
        if hint in ("array", "map"):
            return items(printer.children(), depth, hint)
        if hint == "string":
            shown = printer.to_string()
            return quoted(shown if isinstance(shown, str) else shown.value().string("utf-8", "replace", shown.length))
    elif base in ("Arc", "Rc"):
        inner = value["ptr" if "ptr" in names else "p"]["pointer"]
        if inner.type.strip_typedefs().code == gdb.TYPE_CODE_STRUCT:
            of = str(kind)
            return named_trait(of) if "dyn " in of else "[…]"
        return text_of(inner.dereference()["value" if base == "Rc" else "data"], depth)
    for name in INNER:
        if base in WRAPPERS and name in names:
            return text_of(value[name], depth)
    return base + (body(value, fields, depth) if fields else "")


def named_trait(kind):
    """Return the trait of a value of which only the trait is known."""
    return "dyn " + re.search(r"dyn (?:\w+::)*(\w+)", kind)[1]


def address_in(vec):
    """Return where the entries of a `Vec` are."""
    pointer = vec["buf"]["inner"]["ptr"]
    while pointer.type.strip_typedefs().code == gdb.TYPE_CODE_STRUCT:
        pointer = pointer[pointer.type.strip_typedefs().fields()[0]]
    return int(pointer)


def pair(key, value, depth):
    return f"{text_of(key, depth)}: {text_of(value, depth)}"


def listed(vec, depth, brackets, show):
    size = int(vec["len"])
    entry = vec.type.strip_typedefs().template_argument(0)
    first = gdb.Value(address_in(vec)).cast(entry.pointer())
    # The entries of a `VecDeque` start anywhere, and go on at the front.
    start, room = 0, size
    if base_of(vec.type) == "VecDeque":
        start, room = int(vec["head"]), max(int(plain(vec["buf"]["inner"]["cap"])), 1)
    places = [(start + index) % room for index in range(min(size, ITEMS))]
    shown = [show((first + place).dereference(), depth - 1) for place in places]
    return brackets[0] + ", ".join(shown + ["…"] * (size > ITEMS)) + brackets[1]


def hashed(value, depth, base):
    """Return the first entries of a map of std. Each is before the byte that says if its place is taken."""
    while "table" not in [field.name for field in value.type.strip_typedefs().fields()]:
        value = value["base" if "base" in [field.name for field in value.type.strip_typedefs().fields()] else "map"]
    table = value["table"]
    entry = table.type.strip_typedefs().template_argument(0)
    taken = table["table"]["ctrl"]["pointer"]
    first = gdb.Value(int(taken)).cast(entry.pointer())
    found = []
    for index in range(min(int(table["table"]["bucket_mask"]) + 1, 512) if int(table["table"]["items"]) else 0):
        if int((taken + index).dereference()) & 0x80:
            continue
        if len(found) == ITEMS:
            found.append("…")
            break
        parts = (first - index - 1).dereference()
        key, held = parts[parts.type.fields()[0]], parts[parts.type.fields()[1]]
        found.append(text_of(key, depth - 1) if base == "HashSet" else pair(key, held, depth - 1))
    return "{" + ", ".join(found) + "}"


def items(children, depth, hint):
    found, size = [], 2 if hint == "map" else 1
    for index, (_, child) in enumerate(children):
        if index == ITEMS * size:
            found.append("…")
            break
        shown = text_of(child, depth - 1)
        if index % size:
            found[-1] += ": " + shown
        else:
            found.append(shown)
    return ("{%s}" if hint == "map" else "[%s]") % ", ".join(found)


def body(value, fields, depth):
    fields = [field for field in fields if base_of(field.type) not in HIDDEN]
    if all(field.name.startswith("__") for field in fields):
        return "(" + ", ".join(text_of(value[field], depth - 1) for field in fields) + ")" if fields else ""
    # Like in a pattern of Rust, two dots stand for what is not shown.
    texts = [(field.name, text_of(value[field], depth - 1)) for field in fields]
    shown = [f"{name}: {text}" for name, text in texts if text not in ("…", "not set yet", "null")]
    return " { " + ", ".join(shown + [".."] * (len(shown) < len(texts))) + " }"


def source_of(symtab, line):
    """Return the lines of a file, or empty ones if it is not there, such as for code of a macro of another crate."""
    file = symtab.fullname()
    if file not in sources:
        sources[file] = open(file).read().split("\n") if os.path.exists(file) else []
    return sources[file] if line <= len(sources[file]) else [""] * line


def is_set(symbol, line):
    """Return whether a variable has its value at a line, so whether its `let` is over."""
    if symbol.is_argument or line < symbol.line:
        return symbol.is_argument
    text, last = source_of(symbol.symtab, symbol.line), symbol.line
    let = re.match(r" *let ", text[last - 1])
    if let:
        # The first line that ends a statement and is not further inside.
        inside = " " * len(let[0].rstrip()[:-3]) + " "
        while last < len(text) and (text[last - 1].startswith(inside) or not re.search(r";( //.*)?$", text[last - 1])):
            last += 1
    return line > last


def variables(frame):
    """Return the arguments and the variables that exist at the line where the program is."""
    global left
    found = {}
    line = frame.find_sal().line
    # The compiler can load a constant text long before its line, when nothing else is ready.
    if re.match(r' *let \w+ = "', source_of(frame.find_sal().symtab, line)[line - 1]):
        return found
    block = frame.block()
    while not block.function:
        block = block.superblock
    if block.start == frame.pc():
        return found
    block = frame.block()
    while block:
        for symbol in block:
            name = symbol.name
            if not (symbol.is_variable or symbol.is_argument) or name in found or name.startswith("_") or not is_set(symbol, line):
                continue
            left = PARTS
            try:
                text = text_of(symbol.value(frame))
                # What was moved away can be gone, and something else is in its place.
                if text != "…" and not re.search(r"\ufffd|\\u00[01]", text):
                    found[name] = text
            except gdb.error:
                pass
        if block.function:
            break
        block = block.superblock
    return found


def callers(frame):
    """Return the lines of this repository that wait for the current function, the nearest first."""
    found, frame = [], frame.older()
    for _ in range(FRAMES):
        if not frame or not frame.is_valid() or len(found) == CALLERS:
            break
        place = frame.find_sal()
        file = place.symtab.fullname() if place.symtab else ""
        if file.startswith(ROOT):
            found.append(f"{file[len(ROOT):]}:{place.line}")
        frame = frame.older()
    return found


gdb.execute("set pagination off")
gdb.execute("set print frame-arguments none")
gdb.execute("set confirm off")
mark = gdb.Breakpoint("flow_begin", internal=True)
before = mark.locations[0].address
gdb.execute("run", to_string=True)
start = mark.locations[0].address - before
mark.delete()
places = {int(address) + start: (place, is_first == "1") for place, address, is_first in map(str.split, open(LINES))}
program = gdb.selected_inferior()
replaced = {}
for address in places:
    replaced[address] = bytes(program.read_memory(address, 1))
    program.write_memory(address, b"\xcc")
values = {}
while True:
    gdb.execute("continue", to_string=True)
    if not program.threads():
        break
    frame = gdb.newest_frame()
    address = frame.pc() - 1
    if address not in places:
        raise gdb.GdbError(f"the program stopped at {address:#x}")
    program.write_memory(address, replaced[address])
    gdb.execute(f"set $pc = {address}")
    frame = gdb.newest_frame()
    place, is_first = places[address]
    values[place] = variables(frame), callers(frame) if is_first else []
with open(OUT, "w") as out:
    json.dump(values, out, ensure_ascii=False)
