#!/usr/bin/env bash
# Publishes site/book to the branch gh-pages, which GitHub Pages serves at https://cortenql.dev.
#
# The site is public, also if the repository is private. `docs/site.md` says what has to be set up once.
#
#   bash tools/publish-site.sh --dry-run     makes the commit in a temporary directory and pushes nothing
#   bash tools/publish-site.sh               asks, and then pushes
#
# The branch only ever has one commit: it is output, and its history would only make clones larger.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

domain=cortenql.dev
dry_run=false
case "${1:-}" in
  "") ;;
  --dry-run) dry_run=true ;;
  *) echo "usage: publish-site.sh [--dry-run]"; exit 1 ;;
esac

for file in index.html api/cortenql/index.html; do
  [ -f "site/book/$file" ] || { echo "site/book/$file is missing: run tools/build-site.sh first"; exit 1; }
done
commit=$(git rev-parse --short HEAD)
if [ -n "$(git status --porcelain)" ]; then
  echo "The checkout has changes that are not committed, so the site would not be that of $commit."
  $dry_run || exit 1
fi
if [ "$(cat site/book/.commit 2>/dev/null)" != "$(git rev-parse HEAD)" ]; then
  echo "site/book was not built from $commit: run tools/build-site.sh again."
  $dry_run || exit 1
fi
remote=$(git remote get-url origin)
name=$(git config user.name)
email=$(git config user.email)

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp -r site/book/. "$work"
rm -f "$work/.commit"
echo "$domain" >"$work/CNAME"
# Without this file, Pages runs Jekyll, which leaves out some files.
touch "$work/.nojekyll"
git -C "$work" init --quiet --initial-branch=gh-pages
git -C "$work" config core.autocrlf false
git -C "$work" add --all
git -C "$work" -c user.name="$name" -c user.email="$email" commit --quiet --message "Site of $commit"

echo "Site of $commit: $(git -C "$work" ls-files | wc -l) files, $(du -sh --exclude=.git "$work" | cut -f1)"
echo "Domain: $(cat "$work/CNAME")"
echo "Target: branch gh-pages of $remote, which is replaced"
if $dry_run; then
  echo "Dry run: nothing was pushed."
  exit
fi
read -r -p "Publish this for everyone to read? Type 'publish': " answer
[ "$answer" = publish ] || { echo "Nothing was pushed."; exit 1; }
git -C "$work" push --force "$remote" gh-pages
