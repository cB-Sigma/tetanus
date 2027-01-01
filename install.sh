#!/bin/sh
# Builds tetanus from this checkout and installs it to ~/.tetanus/bin (or $TETANUS_HOME/bin).
#   ./install.sh            also turns on the `blood` wrapper
#   ./install.sh --no-wrap  installs only the `tetanus` command
set -eu
cd "$(dirname "$0")"
say() { printf '%s\n' "$*"; }
need() { command -v "$1" >/dev/null 2>&1 || { say "missing: $1. $2" >&2; exit 1; }; }
need blood "Install Blood 0.0.28 or newer: https://blood-lang.org"
need cargo "Install Rust 1.82 or newer: https://rustup.rs"
need clang "Install Clang 16 or newer (macOS: xcode-select --install)"

bin="${TETANUS_HOME:-$HOME/.tetanus}/bin"
say "building the Rust half"
cargo build --quiet --release --locked --manifest-path rust/Cargo.toml -p tetanus-bridge
target=$(cargo metadata --format-version 1 --no-deps --manifest-path rust/Cargo.toml | sed 's/.*"target_directory":"\([^"]*\)".*/\1/')
mkdir -p rust/gen/blood/vendor/lib "$bin"
cp "$target/release/libtetanus_bridge.a" rust/gen/blood/vendor/lib/
say "building the Blood half"
# The wrapper would call the tool that is being built, so go past it.
PATH=$(printf %s "$PATH" | tr ':' '\n' | grep -vxF -- "$bin" | paste -sd: -) blood build --release -o "$bin/tetanus.new" >/dev/null
mv "$bin/tetanus.new" "$bin/tetanus"
say "installed $bin/tetanus"
[ "${1:-}" = --no-wrap ] || "$bin/tetanus" on
