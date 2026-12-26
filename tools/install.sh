#!/bin/sh
# Installs the command `cortenql` on Linux, WSL and macOS, without Rust:
#
#   curl -fsSL https://raw.githubusercontent.com/corten-ql/cortenql/main/tools/install.sh | sh
#
# CORTENQL_VERSION   a version such as v0.2.0, and otherwise the newest release
# CORTENQL_BIN       the folder for the program, and otherwise ~/.local/bin
# CORTENQL_DOWNLOADS the address of a folder with the files of a release, to test one that is not published
set -eu

fail() {
  echo "error: $1" >&2
  exit 1
}

# The file that the shell of the user reads. bash leaves out ~/.profile if there is a ~/.bash_profile.
profile() {
  case "${SHELL:-}" in
    */zsh) echo "~/.zshrc" ;;
    */bash) if [ -f "${HOME:-}/.bash_profile" ]; then echo "~/.bash_profile"; else echo "~/.profile"; fi ;;
    *) echo "~/.profile" ;;
  esac
}

# In a function, so that nothing runs if the download of this script stops halfway.
main() {
  repository=corten-ql/cortenql
  bin=${CORTENQL_BIN:-$HOME/.local/bin}

  case "$(uname -s)" in
    Linux) system=unknown-linux-musl ;;
    Darwin) system=apple-darwin ;;
    *) fail "there is no program for $(uname -s). On Windows, use WSL or the zip file of the release" ;;
  esac
  case "$(uname -m)" in
    x86_64 | amd64) processor=x86_64 ;;
    arm64 | aarch64) processor=aarch64 ;;
    *) fail "there is no program for the processor $(uname -m)" ;;
  esac
  archive=cortenql-$processor-$system.tar.gz

  downloads=${CORTENQL_DOWNLOADS:-}
  if [ -z "$downloads" ]; then
    version=${CORTENQL_VERSION:-}
    if [ -z "$version" ]; then
      # Not releases/latest, which leaves out the releases that are marked as early ones.
      version=$(curl -fsSL "https://api.github.com/repos/$repository/releases?per_page=1" |
        sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p' | head -n 1)
      [ -n "$version" ] || fail "cannot find the newest release"
    fi
    version=v${version#v}
    downloads=https://github.com/$repository/releases/download/$version
  fi

  work=$(mktemp -d)
  trap 'rm -rf "$work"' EXIT
  curl -fsSL "$downloads/$archive" -o "$work/$archive" || fail "cannot download $downloads/$archive"
  curl -fsSL "$downloads/SHA256SUMS" -o "$work/SHA256SUMS" || fail "cannot download $downloads/SHA256SUMS"
  (
    cd "$work"
    grep " $archive\$" SHA256SUMS >expected || fail "SHA256SUMS does not have $archive"
    if command -v sha256sum >/dev/null; then sha256sum -c expected; else shasum -a 256 -c expected; fi
  ) >/dev/null || fail "the downloaded file is not the one of the release"

  tar -xzf "$work/$archive" -C "$work"
  mkdir -p "$bin"
  # With CDPATH, `cd` could go to another folder of this name, and prints where it went.
  bin=$(CDPATH= cd -- "$bin" && pwd)
  [ ! -d "$bin/cortenql" ] || fail "$bin/cortenql is a folder"
  # Moved and not written over, so that a running `cortenql` is not in the way. An old one stays if this one is broken.
  cp "$work/cortenql" "$bin/.cortenql.new"
  chmod +x "$bin/.cortenql.new"
  installed=$("$bin/.cortenql.new" --version) || {
    rm -f "$bin/.cortenql.new"
    fail "the program does not run on this computer"
  }
  mv "$bin/.cortenql.new" "$bin/cortenql"

  echo "Installed $installed in $bin."
  # A folder in PATH can end with a slash.
  case "$(printf '%s\n' ":$PATH:" | sed 's,//*:,:,g')" in
    *":$bin:"*)
      found=$(command -v cortenql | sed 's,//*,/,g')
      [ "$found" = "$bin/cortenql" ] || echo "But \`cortenql\` is still $found, which comes first in your PATH. Remove it."
      ;;
    *)
      # Quotes or a `$` in the folder would mean something else in a command.
      case "$bin" in
        *[\'\"\`\$\\]*) add= ;;
        *)
          case "${SHELL:-}" in
            */fish) add="fish_add_path '$bin'" ;;
            *) add="echo 'export PATH=\"$bin:\$PATH\"' >> $(profile)" ;;
          esac
          ;;
      esac
      echo "Add $bin to your PATH${add:+, for example with: $add}"
      ;;
  esac
  command -v cargo >/dev/null || echo "To run a service you also need Rust: https://rustup.rs"
}

main
