#!/usr/bin/env bash
#
# Builds the release download for one target into dist/. Used by
# 'just package' and by .github/workflows/release.yml.
#
#   ./package.sh            for this computer
#   ./package.sh <target>   x86_64-unknown-linux-musl or aarch64-apple-darwin

set -euo pipefail
cd "$(dirname "$0")"

die() {
    echo "package: $1" >&2
    exit 1
}

target="${1:-}"
if [ -z "$target" ]; then
    case "$(uname -s)-$(uname -m)" in
        Linux-x86_64) target=x86_64-unknown-linux-musl ;;
        Darwin-arm64) target=aarch64-apple-darwin ;;
        *) die "no download is made for $(uname -s) $(uname -m), use 'cargo build --release'" ;;
    esac
fi

# musl links everything in, so the binary runs on every Linux and WSL
# distribution, however old its glibc is.
case "$target" in
    x86_64-unknown-linux-musl) name=braillegame-linux-x86_64 ;;
    aarch64-apple-darwin) name=braillegame-macos-arm64 ;;
    *) die "unknown target '$target'" ;;
esac

rustup target add "$target"
cargo build --release --locked --target "$target"

rm -rf "dist/$name"
mkdir -p "dist/$name"
cp "target/$target/release/braillegame" README.md CHANGELOG.md "dist/$name/"

# Input that ends at once has to end the game cleanly.
"dist/$name/braillegame" < /dev/null > /dev/null || die "the built game does not start"

cd dist
tar -czf "$name.tar.gz" "$name"
shasum -a 256 "$name.tar.gz" > "$name.tar.gz.sha256"
rm -rf "$name"
echo "Built dist/$name.tar.gz"
