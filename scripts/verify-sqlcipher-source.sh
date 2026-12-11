#!/usr/bin/env bash
# Provenance check for the bundled SQLCipher amalgamation (ADR 0004).
#
# sqlcipher-src is a third-party repackaging. This script rebuilds the
# amalgamation from Zetetic's official SQLCipher release tag and requires
# the bundled sqlcipher.c and sqlite3.h to match byte for byte.
#
# Runs on a disposable CI runner because it executes the release's
# configure/make. Requires: cargo (with the crate fetched), tclsh, make, cc.
set -euo pipefail

# Official release archive and its pinned SHA-256 (recorded 2026-12-11).
SQLCIPHER_VERSION="4.20.0"
ARCHIVE_SHA256="38705f51b61ac0636a5fd064f9a77fafabc7227b2aa2513f1b14c8bb1102affc"
ARCHIVE_URL="https://github.com/sqlcipher/sqlcipher/archive/refs/tags/v${SQLCIPHER_VERSION}.tar.gz"

root="$(cd "$(dirname "$0")/.." && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

lock_version="$(grep -A1 '^name = "sqlcipher-src"$' "$root/src-tauri/Cargo.lock" | sed -n 's/^version = "\(.*\)"$/\1/p')"
case "$lock_version" in
  *"+sqlcipher-${SQLCIPHER_VERSION}-"*) ;;
  *) echo "Cargo.lock has sqlcipher-src ${lock_version}; update SQLCIPHER_VERSION and ARCHIVE_SHA256 here." >&2; exit 1 ;;
esac

bundled="$(cargo metadata --format-version 1 --locked --manifest-path "$root/src-tauri/Cargo.toml" \
  | python3 -c 'import json,sys,os; d=json.load(sys.stdin); print(next(os.path.dirname(p["manifest_path"]) for p in d["packages"] if p["name"]=="sqlcipher-src"))')/sqlcipher"

curl -fsSL --max-time 300 -o "$work/release.tar.gz" "$ARCHIVE_URL"
echo "${ARCHIVE_SHA256}  $work/release.tar.gz" | sha256sum -c -
tar -xzf "$work/release.tar.gz" -C "$work"
mkdir "$work/build"
(cd "$work/build" && "../sqlcipher-${SQLCIPHER_VERSION}/configure" --with-tempstore=yes CFLAGS="-DSQLITE_HAS_CODEC" >/dev/null && make sqlite3.c sqlite3.h >/dev/null)

status=0
for pair in "sqlite3.c:sqlcipher.c" "sqlite3.h:sqlite3.h"; do
  official="$work/build/${pair%%:*}"
  vendored="$bundled/${pair##*:}"
  if cmp -s "$official" "$vendored"; then
    echo "match: ${pair##*:} ($(sha256sum "$vendored" | cut -c1-16)…)"
  else
    echo "MISMATCH: bundled ${pair##*:} differs from the official SQLCipher ${SQLCIPHER_VERSION} build" >&2
    diff -u "$official" "$vendored" | head -40 >&2 || true
    status=1
  fi
done
exit $status
