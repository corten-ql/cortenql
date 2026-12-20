#!/usr/bin/env python3
"""Checks the site: the links inside of site/book, and that no page has code that nothing compiles.

Links to other sites are not followed; `--list-external` prints them.
"""
from html.parser import HTMLParser
from pathlib import Path
import re
import sys
from urllib.parse import unquote, urlsplit

SITE = Path(__file__).resolve().parent
BOOK = SITE / "book"


class Page(HTMLParser):
    def __init__(self, path):
        super().__init__()
        self.links, self.anchors = [], set()
        self.feed(path.read_text(encoding="utf-8"))

    def handle_starttag(self, tag, attributes):
        attributes = dict(attributes)
        if attributes.get("id"):
            self.anchors.add(attributes["id"])
        if tag == "a" and attributes.get("name"):
            self.anchors.add(attributes["name"])
        for name in ("href", "src"):
            if attributes.get(name):
                self.links.append(attributes[name])


def links(problems):
    """Every link from a page of the book. Of the API reference only the targets are read: rustdoc checks its own."""
    pages, external = {}, set()

    def page(path):
        if path not in pages:
            pages[path] = Page(path)
        return pages[path]

    count = 0
    for path in sorted(BOOK.rglob("*.html")):
        relative = path.relative_to(BOOK)
        # The 404 page is served for paths of any depth, so its links start at the root.
        if relative.parts[0] == "api" and relative != Path("api/index.html"):
            continue
        for link in page(path).links:
            url = urlsplit(link)
            if url.scheme or url.netloc:
                if url.scheme in ("http", "https"):
                    external.add(link)
                continue
            count += 1
            target = path
            if url.path:
                start = BOOK if url.path.startswith("/") or path.name == "404.html" else path.parent
                target = (start / unquote(url.path).lstrip("/")).resolve()
                if target.is_dir():
                    target /= "index.html"
            if not target.is_file():
                problems.append(f"{relative}: no page for '{link}'")
            elif url.fragment and target.suffix == ".html" and unquote(url.fragment) not in page(target).anchors:
                problems.append(f"{relative}: no anchor for '{link}'")
    return count, external


def snippets(problems):
    """Code blocks of the pages must include a file, which the tests of site/snippets compile and run."""
    count = 0
    for path in sorted((SITE / "src").rglob("*.md")):
        for language, code in re.findall(r"^```(\w*).*?\n(.*?)^```", path.read_text(encoding="utf-8"), re.M | re.S):
            if language in ("sh", "text"):
                continue
            count += 1
            if not all(re.fullmatch(r"\{\{#include \S*snippets/\S+\}\}", line) for line in code.splitlines() if line):
                problems.append(f"{path.relative_to(SITE)}: a '{language}' block that is not included:\n{code}")
    return count


def main():
    problems = []
    blocks = snippets(problems)
    count, external = links(problems)
    if "--list-external" in sys.argv:
        print("\n".join(sorted(external)))
    for problem in problems:
        print("site:", problem)
    if not problems:
        print(f"site ok: {count} internal links, {blocks} code blocks from tested files, {len(external)} external links")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
