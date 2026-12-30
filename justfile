# Show all commands
default:
    @just --list

# Start the game
run:
    cargo run --release

# Run the tests
test:
    cargo test --locked

# Format the code
fmt:
    cargo fmt

# Everything the build checks: format, lints and tests
check:
    cargo fmt --check
    cargo clippy --locked --all-targets -- -D warnings
    cargo test --locked

# Build the download for this computer into dist/
package:
    ./package.sh

# Show what the next release will contain
changes:
    @awk '/^## \[Unreleased\]/ { inside = 1; next } /^## \[/ { inside = 0 } inside' CHANGELOG.md

# Release a version from develop, e.g. just release 0.2.0
release version:
    ./release.sh {{ quote(version) }}
