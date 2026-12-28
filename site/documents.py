#!/usr/bin/env python3
"""A preprocessor for mdBook, so that every text of the repository has one source.

    {{#document docs/architecture.md}}                   the whole file
    {{#document conformance/suite/README.md#Coverage}}   the text of one section, without its heading
    [text](repo:examples/starwars)                       a file or directory of the repository, on GitHub
    [text](api:cortenql/struct.CortenQL.html)            a page of the API reference

Relative links in a document go to the page that shows the target, and to GitHub if there is none. Paths are
relative to the root of the repository. A target that does not exist fails the build. The pictures of a document are
in `site/src/images`, so that the site has them too.
"""
import json
import os
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[1]
GITHUB = "https://github.com/corten-ql/cortenql"
DOCUMENT = re.compile(r"^\{\{#document ([^}#]+)(?:#([^}]+))?\}\}$", re.M)
LINK = re.compile(r"\]\(([^()\s]+)\)")
PICTURE = re.compile(r'\b(src|srcset)="([^":]+)"')
FENCE = re.compile(r"(^```.*?^```[ ]*$)", re.M | re.S)


def outside_code(text, change):
    """Applies `change` to the parts of the text that are not in code blocks."""
    return "".join(part if part.startswith("```") else change(part) for part in FENCE.split(text))


def section(text, title):
    """What is below the heading with this title, up to the next heading of the same or a higher level."""
    heading = re.search(r"^(#+) " + re.escape(title) + r"$", text, re.M)
    if not heading:
        raise SystemExit(f"documents.py: no section '{title}'")
    rest = text[heading.end():]
    end = re.search(r"^#{1," + str(len(heading[1])) + r"} ", rest, re.M)
    return rest[: end.start()] if end else rest


def github(path):
    target = ROOT / path
    if not target.exists():
        raise SystemExit(f"documents.py: a link to '{path}', which is not in the repository")
    return f"{GITHUB}/{'tree' if target.is_dir() else 'blob'}/main/{path}"


def relative(target, page):
    """The link from one file of the book to another."""
    return os.path.relpath(target, os.path.dirname(page) or ".").replace(os.sep, "/")


def document(path, title, page, pages):
    """The document or its section, with links that work on this page."""
    text = (ROOT / path).read_text(encoding="utf-8")
    if title:
        text = section(text, title)

    def link(match):
        target, _, anchor = match[1].partition("#")
        if not target or re.match(r"[a-z]+:", target):
            return match[0]
        target = os.path.normpath(os.path.join(os.path.dirname(path), target)).replace(os.sep, "/")
        url = relative(pages[target], page) if target in pages else github(target)
        return f"]({url}{'#' + anchor if anchor else ''})"

    def picture(match):
        target = (ROOT / path).parent.joinpath(match[2]).resolve()
        source = ROOT / "site/src"
        if not target.is_file() or source not in target.parents:
            raise SystemExit(f"documents.py: a picture '{match[2]}', which is not in site/src")
        return f'{match[1]}="{relative(target.relative_to(source).as_posix(), page)}"'

    return outside_code(text, lambda part: PICTURE.sub(picture, LINK.sub(link, part))).strip()


def own_links(page):
    def link(match):
        kind, _, target = match[1].partition(":")
        if kind == "repo":
            return f"]({github(target)})"
        if kind == "api":
            return f"]({relative('api/' + target, page)})"
        return match[0]

    return lambda part: LINK.sub(link, part)


def chapters(items):
    for item in items:
        if isinstance(item, dict) and "Chapter" in item:
            yield item["Chapter"]
            yield from chapters(item["Chapter"]["sub_items"])


def main():
    if sys.argv[1:2] == ["supports"]:
        return
    _, book = json.load(sys.stdin)
    # mdBook 0.5 says `items` where 0.4 said `sections`.
    all_chapters = [chapter for chapter in chapters(book.get("items", book.get("sections"))) if chapter["path"]]
    # The page that shows a whole document stands for it.
    pages = {}
    for chapter in all_chapters:
        for path, title in DOCUMENT.findall(chapter["content"]):
            if not title:
                pages[path] = chapter["path"]
    for chapter in all_chapters:
        page = chapter["path"]
        content = outside_code(chapter["content"], own_links(page))
        chapter["content"] = DOCUMENT.sub(lambda it: document(it[1], it[2], page, pages), content)
    json.dump(book, sys.stdout)


if __name__ == "__main__":
    main()
