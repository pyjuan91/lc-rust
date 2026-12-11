#!/usr/bin/env bash
# Tests for clean.sh. Builds throwaway crates in a temp dir.
set -u

# Never let fixtures touch the caller's shared build dir.
unset CARGO_TARGET_DIR CARGO_BUILD_TARGET_DIR CDPATH

SCRIPT="$(cd "$(dirname "$0")/.." && pwd)/clean.sh"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fails=0

mkcrate() { cargo new -q --vcs none --name "c$RANDOM" "$1"; }
build() { cargo build -q --manifest-path "$1/Cargo.toml"; }
check() {
    local desc=$1; shift
    if "$@"; then echo "ok     $desc"; else echo "not ok $desc"; fails=$((fails + 1)); fi
}

# t1: happy path, run from another cwd, space in a path, unbuilt crate skipped
r="$tmp/t1"; mkdir -p "$r"
mkcrate "$r/a"; mkcrate "$r/b c"; mkcrate "$r/d"
build "$r/a"; build "$r/b c"
out=$(cd / && "$SCRIPT" "$r"); rc=$?
check "t1 exit 0"        [ $rc -eq 0 ]
check "t1 a cleaned"     [ ! -d "$r/a/target" ]
check "t1 'b c' cleaned" [ ! -d "$r/b c/target" ]
check "t1 d skipped"     grep -q '^skip   d' <<<"$out"
check "t1 summary"       grep -q '^cleaned 2, skipped 1, failed 0$' <<<"$out"

# t2: one broken crate does not stop the others
r="$tmp/t2"; mkdir -p "$r"
mkcrate "$r/ok"; mkcrate "$r/bad"
build "$r/ok"
mkdir -p "$r/bad/target"; echo 'not toml [[[' > "$r/bad/Cargo.toml"
out=$("$SCRIPT" "$r" 2>/dev/null); rc=$?
check "t2 exit 1"           [ $rc -eq 1 ]
check "t2 ok still cleaned" [ ! -d "$r/ok/target" ]
check "t2 bad reported"     grep -q '^FAIL   bad' <<<"$out"
check "t2 summary"          grep -q '^cleaned 1, skipped 0, failed 1$' <<<"$out"

# t3: empty root
r="$tmp/t3"; mkdir -p "$r"
out=$("$SCRIPT" "$r"); rc=$?
check "t3 exit 0"  [ $rc -eq 0 ]
check "t3 message" grep -q 'no Cargo projects found' <<<"$out"

# t4: Cargo.toml inside target/ is ignored
r="$tmp/t4"; mkdir -p "$r"
mkcrate "$r/x"; mkdir -p "$r/x/target/pkg"; cp "$r/x/Cargo.toml" "$r/x/target/pkg/"
out=$("$SCRIPT" "$r")
check "t4 one crate only" grep -q '^cleaned 1, skipped 0, failed 0$' <<<"$out"

# t5: usage errors
"$SCRIPT" /nonexistent >/dev/null 2>&1; rc=$?
check "t5 bad root exit 2" [ $rc -eq 2 ]
"$SCRIPT" a b >/dev/null 2>&1; rc=$?
check "t5 two args exit 2" [ $rc -eq 2 ]

# t6: CARGO_TARGET_DIR set: clean each crate's own target/, never the shared dir
r="$tmp/t6"; mkdir -p "$r" "$tmp/shared"; touch "$tmp/shared/keep"
mkcrate "$r/b"; build "$r/b"
out=$(CARGO_TARGET_DIR="$tmp/shared" "$SCRIPT" "$r" 2>"$tmp/t6.err"); rc=$?
check "t6 exit 0"           [ $rc -eq 0 ]
check "t6 b/target cleaned" [ ! -d "$r/b/target" ]
check "t6 shared untouched" [ -f "$tmp/shared/keep" ]
check "t6 warns"            grep -q 'CARGO_TARGET_DIR' "$tmp/t6.err"

# t7: exported CDPATH with a relative ROOT
r="$tmp/t7"; mkdir -p "$r"
mkcrate "$r/a"; build "$r/a"
out=$(cd "$tmp" && CDPATH=.:/nonexistent "$SCRIPT" t7); rc=$?
check "t7 exit 0"    [ $rc -eq 0 ]
check "t7 cleaned"   [ ! -d "$r/a/target" ]
check "t7 summary"   grep -q '^cleaned 1, skipped 0, failed 0$' <<<"$out"

echo "$fails failure(s)"
[ "$fails" -eq 0 ]
