# Clean-All Script Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** One command, `./clean.sh`, that runs `cargo clean` in every Rust project in this repo.

**Architecture:** A single bash script at the repo root. It finds every `Cargo.toml` under a root directory (default: the script's own directory), skipping anything inside a `target/` dir, and runs `cargo clean --manifest-path <toml>` for each crate that has a `target/` dir. A bash test script builds throwaway crates in a temp dir and checks the result.

**Tech Stack:** bash, cargo, find. No new dependencies.

**Spec:** User request (2026-12-11): "I need a script that go through each rust project and run cargo clean." Repo layout today: 16 standalone crates at `lcNNNN/Cargo.toml`, no workspace, `target/` gitignored.

## Global Constraints

- Plain bash with `set -euo pipefail`; must work with GNU find (Linux) and BSD find (macOS), so no `-printf`, no `-regex` dialects.
- Script must work from any cwd. It resolves the repo root from its own location, not from `$PWD`.
- No hardcoded crate list. A new `lcNNNN/` folder must be picked up with no edits.

## Review Focus

1. **One crate fails `cargo clean`** (bad `Cargo.toml`) → the script keeps going through the rest, then exits 1 and names the failed crate.
2. **Invoked from another directory** (`cd /tmp && ~/lc-rust/clean.sh`) → still cleans the repo's crates, not `/tmp`.
3. **Path with spaces** → handled; use `find -print0` with `read -r -d ''`.
4. **Crate never built (no `target/`)** → skipped with a "skip" line, not an error.
5. **No crates found** → prints "no Cargo projects found" and exits 0.

Each of these has a test in Task 1.

---

### Task 1: `clean.sh` plus its test

**Files:**
- Create: `clean.sh` (executable)
- Create: `tests/test_clean.sh` (executable)

**Interfaces:**
- Produces: CLI `clean.sh [ROOT]`. `ROOT` defaults to the directory containing `clean.sh`. Exit 0 if every attempted `cargo clean` succeeded, 1 if any failed, 2 on usage error (more than one arg or `ROOT` not a directory).
- Output, one line per crate, relative to ROOT:
  - `clean  <dir>` on success
  - `skip   <dir> (no target/)` when no target dir
  - `FAIL   <dir>` on failure
  - final line `cleaned N, skipped M, failed K`

- [ ] **Step 1: Write the failing test `tests/test_clean.sh`**

Self-contained bash, `set -u`, creates `tmp=$(mktemp -d)` and `trap 'rm -rf "$tmp"' EXIT`. Helper `mkcrate <dir>` runs `cargo new --vcs none --name c$RANDOM "$dir"` quietly. Helper `check <desc> <cond-cmd...>` prints `ok`/`not ok` and increments a fail counter; the script exits nonzero if any check failed.

Cases (one fixture root each, under `$tmp`):

```bash
# t1 happy path: two built crates, one never built, one with a space in its path
mkcrate "$r/a"; mkcrate "$r/b c"; mkcrate "$r/d"
cargo build -q --manifest-path "$r/a/Cargo.toml"
cargo build -q --manifest-path "$r/b c/Cargo.toml"
out=$(cd / && "$SCRIPT" "$r"); rc=$?          # run from another cwd
check "t1 exit 0"            [ $rc -eq 0 ]
check "t1 a cleaned"         [ ! -d "$r/a/target" ]
check "t1 'b c' cleaned"     [ ! -d "$r/b c/target" ]
check "t1 d skipped"         grep -q '^skip   d' <<<"$out"
check "t1 summary"           grep -q '^cleaned 2, skipped 1, failed 0$' <<<"$out"

# t2 one broken crate does not stop the others
mkcrate "$r/ok"; mkcrate "$r/bad"
cargo build -q --manifest-path "$r/ok/Cargo.toml"
mkdir -p "$r/bad/target"; echo 'not toml [[[' > "$r/bad/Cargo.toml"
out=$("$SCRIPT" "$r"); rc=$?
check "t2 exit 1"            [ $rc -eq 1 ]
check "t2 ok still cleaned"  [ ! -d "$r/ok/target" ]
check "t2 bad reported"      grep -q '^FAIL   bad' <<<"$out"

# t3 empty root
out=$("$SCRIPT" "$r"); rc=$?
check "t3 exit 0"            [ $rc -eq 0 ]
check "t3 message"           grep -q 'no Cargo projects found' <<<"$out"

# t4 Cargo.toml inside target/ is ignored (cargo vendors some there)
mkcrate "$r/x"; mkdir -p "$r/x/target/pkg"; cp "$r/x/Cargo.toml" "$r/x/target/pkg/"
out=$("$SCRIPT" "$r")
check "t4 one crate only"    grep -q '^cleaned 1, skipped 0, failed 0$' <<<"$out"

# t5 usage errors
"$SCRIPT" /nonexistent >/dev/null 2>&1; check "t5 bad root exit 2" [ $? -eq 2 ]
"$SCRIPT" a b          >/dev/null 2>&1; check "t5 two args exit 2" [ $? -eq 2 ]
```

`SCRIPT` is `"$(cd "$(dirname "$0")/.." && pwd)/clean.sh"`.

- [ ] **Step 2: Run it, confirm it fails**

Run: `bash tests/test_clean.sh`
Expected: nonzero exit, `not ok` lines (clean.sh does not exist yet).

- [ ] **Step 3: Implement `clean.sh`**

- Shebang `#!/usr/bin/env bash`, `set -euo pipefail`.
- Root: `${1:-$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)}`; validate per the Interfaces exit codes, errors to stderr.
- Discovery: `find "$root" -name target -prune -o -name Cargo.toml -type f -print0 | sort -z`, loop with `while IFS= read -r -d '' toml`. Sorting keeps output stable.
- Per crate: `dir=$(dirname "$toml")`; if no `$dir/target`, print skip. Else `cargo clean --manifest-path "$toml"` with its stderr kept visible; wrap it in `if ...; then` so `set -e` does not abort the loop.
- Print `.` as the relative dir name when the crate is ROOT itself.
- `chmod +x clean.sh tests/test_clean.sh`.

- [ ] **Step 4: Run the test, confirm it passes**

Run: `bash tests/test_clean.sh`
Expected: all `ok`, exit 0.

- [ ] **Step 5: Smoke test on the real repo**

Run: `cargo build -q --manifest-path lc405/Cargo.toml && ./clean.sh && ls lc405`
Expected: `clean  lc405`, 15 `skip` lines, `cleaned 1, skipped 15, failed 0`, and no `target` in `ls lc405`.

- [ ] **Step 6: Add usage to README and commit**

Append to `README.md`:

```markdown
## Cleaning build output

    ./clean.sh

Runs `cargo clean` in every crate that has a `target/` dir.
```

```bash
git add clean.sh tests/test_clean.sh README.md docs/superpowers/plans/2026-12-11-clean-all-script.md
git commit -m "Add clean.sh to cargo clean every crate"
```
