#!/bin/sh
# Packs the tool's source into bundle.txt, which cargo-tetanus unpacks and builds: a crate can only hold files from
# its own folder. `bundle.sh --check` only compares.
set -eu
cd "$(dirname "$0")/.."
make() {
    git ls-files -- '*.blood' rust | grep -v -e '^tests/' -e '^install.blood$' | LC_ALL=C sort | while IFS= read -r f; do
        printf '==== %s %s\n' "$(wc -c < "$f" | tr -d ' ')" "$f"
        cat "$f"
        printf '\n'
    done
}
if [ "${1:-}" = --check ]; then
    make | cmp -s - cargo-tetanus/bundle.txt || { echo "bundle.txt is stale: run cargo-tetanus/bundle.sh" >&2; exit 1; }
else make > cargo-tetanus/bundle.txt; fi
