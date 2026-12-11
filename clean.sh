#!/usr/bin/env bash
# Run `cargo clean` in every Cargo project under ROOT (default: this script's dir).
# Usage: clean.sh [ROOT]
# Exit: 0 all ok, 1 some crate failed, 2 usage error.
set -euo pipefail

# CDPATH makes `cd` echo the path, which corrupts $(cd ... && pwd).
unset CDPATH
# This script cleans each crate's own target/. With a shared target dir set,
# `cargo clean` would wipe that dir instead, so drop it and say so.
if [ -n "${CARGO_TARGET_DIR:-}${CARGO_BUILD_TARGET_DIR:-}" ]; then
    echo "warning: ignoring CARGO_TARGET_DIR/CARGO_BUILD_TARGET_DIR; only per-crate target/ dirs are cleaned" >&2
    unset CARGO_TARGET_DIR CARGO_BUILD_TARGET_DIR
fi

if [ $# -gt 1 ]; then
    echo "usage: $0 [ROOT]" >&2
    exit 2
fi
root=${1:-$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)}
if [ ! -d "$root" ]; then
    echo "error: not a directory: $root" >&2
    exit 2
fi
root=$(cd "$root" && pwd)

cleaned=0 skipped=0 failed=0 found=0
# Prune target/ so manifests vendored inside build output are ignored.
while IFS= read -r -d '' toml; do
    found=1
    dir=$(dirname "$toml")
    rel=${dir#"$root"}
    rel=${rel#/}
    rel=${rel:-.}
    if [ ! -d "$dir/target" ]; then
        echo "skip   $rel (no target/)"
        skipped=$((skipped + 1))
    elif cargo clean -q --manifest-path "$toml"; then
        echo "clean  $rel"
        cleaned=$((cleaned + 1))
    else
        echo "FAIL   $rel"
        failed=$((failed + 1))
    fi
done < <(find "$root" -name target -prune -o -name Cargo.toml -type f -print0 | sort -z)

if [ "$found" -eq 0 ]; then
    echo "no Cargo projects found under $root"
    exit 0
fi
echo "cleaned $cleaned, skipped $skipped, failed $failed"
[ "$failed" -eq 0 ] || exit 1
