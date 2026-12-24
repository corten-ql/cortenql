#!/usr/bin/env bash
# Builds https://cortenql.dev into site/book: the pages, and the API reference under api/.
#
# Tests the code that the pages show, and checks all links between the pages. Needs cargo, Python 3.11 and
# mdBook 0.5 (`cargo install mdbook --locked`). `docs/site.md` has the rest.
#
#   bash tools/build-site.sh                 everything
#   bash tools/build-site.sh --skip-tests    does not run the code of the pages
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v mdbook >/dev/null || { echo "mdBook is missing: cargo install mdbook --locked"; exit 1; }
case "${1:-}" in
  "") cargo test --locked -p docs_snippets ;;
  --skip-tests) ;;
  *) echo "usage: build-site.sh [--skip-tests]"; exit 1 ;;
esac

# mdBook empties site/book, so it goes first.
mdbook build site

packages=()
for manifest in crates/*/Cargo.toml; do
  packages+=(-p "$(sed -n 's/^name = "\(.*\)"/\1/p' "$manifest" | head -1)")
done
# Other packages that were documented before would end up in the search of the reference.
cargo clean --doc --quiet
# The reference gets the colours and the bar of the pages. The encoded form keeps paths with spaces whole.
read -r -a flags <<<"${RUSTDOCFLAGS:--D warnings}"
flags+=(--extend-css "$PWD/site/theme/rustdoc.css" --html-before-content "$PWD/site/theme/rustdoc-header.html")
CARGO_ENCODED_RUSTDOCFLAGS=$(IFS=$'\x1f'; echo "${flags[*]}") cargo doc --locked --no-deps "${packages[@]}"
cp -r "${CARGO_TARGET_DIR:-target}/doc" site/book/api
rm -f site/book/api/.lock
cat >site/book/api/index.html <<'HTML'
<!DOCTYPE html>
<html lang="en">
<meta charset="utf-8">
<title>CortenQL API reference</title>
<meta http-equiv="refresh" content="0; url=cortenql/index.html">
<a href="cortenql/index.html">CortenQL API reference</a>
</html>
HTML

python3 site/check.py
# For publish-site.sh, which refuses a site that is not of the commit that is checked out.
[ -n "$(git status --porcelain)" ] || git rev-parse HEAD >site/book/.commit
echo "Built site/book. To read it: python3 -m http.server --directory site/book 8000, then http://localhost:8000"
