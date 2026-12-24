#!/usr/bin/env bash
# Prints the Homebrew formula of a release. Usage: tools/homebrew-formula.sh VERSION FOLDER [DOWNLOADS]
# FOLDER has the archives and SHA256SUMS. DOWNLOADS is their address, and otherwise the release on GitHub.
set -euo pipefail

version=$1 folder=$2
downloads=${3:-https://github.com/corten-ql/cortenql/releases/download/v$version}

# The address and the checksum of the archive for a target.
source_of() {
  local archive=cortenql-$1.tar.gz sum
  sum=$(awk -v archive="$archive" '$2 == archive { print $1 }' "$folder/SHA256SUMS")
  [[ $sum =~ ^[0-9a-f]{64}$ ]] || { echo "SHA256SUMS does not have $archive" >&2; exit 1; }
  printf '      url "%s"\n      sha256 "%s"' "$downloads/$archive" "$sum"
}
mac_arm=$(source_of aarch64-apple-darwin)
mac_intel=$(source_of x86_64-apple-darwin)
linux_arm=$(source_of aarch64-unknown-linux-musl)
linux_intel=$(source_of x86_64-unknown-linux-musl)

cat <<RUBY
class Cortenql < Formula
  desc "Create CortenQL services and add modules to them"
  homepage "https://cortenql.dev"
  version "$version"
  license "Apache-2.0"

  on_macos do
    on_arm do
$mac_arm
    end
    on_intel do
$mac_intel
    end
  end

  on_linux do
    on_arm do
$linux_arm
    end
    on_intel do
$linux_intel
    end
  end

  def install
    bin.install "cortenql"
  end

  test do
    system bin/"cortenql", "new", "my-app"
    assert_path_exists testpath/"my-app/Cargo.toml"
  end
end
RUBY
