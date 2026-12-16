#!/usr/bin/env bash
# CI-Nachweis (WP-1): Der Release-Build von contextra-store mit Default-Features
# enthält keinen Fault-Injection-Code. Mit Positivkontrolle, damit ein leeres
# nm-Ergebnis nicht als Erfolg durchgeht.
set -euo pipefail

target="${CARGO_TARGET_DIR:-target}/fault-code-check"
pattern='wal::fault::|WalFaults|FaultGuard|take_sync_failure|take_torn_write|take_truncate_failure|FAIL_(APPEND|SYNC|TRUNCATE)|DELAY_APPEND'
syms="$(mktemp)"
trap 'rm -f "$syms"' EXIT

symbols() { # $@: zusätzliche cargo-Argumente
  rm -rf "$target"
  # Ohne LTO und Strip, damit die rlib lesbare Objektdateien mit Symbolen enthält.
  CARGO_TARGET_DIR="$target" CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_STRIP=false \
    cargo build --release -p contextra-store --locked "$@"
  nm -C "$target/release/libcontextra_store.rlib" >"$syms"
  if ! grep -q 'contextra_store::wal::' "$syms"; then
    echo "Gate-Fehler: keine Store-Symbole in der rlib, Prüfung wäre wirkungslos" >&2
    exit 1
  fi
}

symbols --features fault-injection
if ! grep -Eq "$pattern" "$syms"; then
  echo "Gate-Fehler: Positivkontrolle findet keinen Fault-Code mit Feature" >&2
  exit 1
fi
echo "Positivkontrolle: $(grep -Ec "$pattern" "$syms") Fault-Symbole mit Feature"

symbols
if grep -E "$pattern" "$syms"; then
  echo "Fault-Code im Produktionsbuild" >&2
  exit 1
fi
echo "ok: kein Fault-Code im Release-Build mit Default-Features"
rm -rf "$target"
