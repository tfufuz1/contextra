#!/usr/bin/env bash
# CI-Gate (WP-7B): Verhindert versioniertes Schlüsselmaterial (.wal_integrity_key),
# temporäre Messverzeichnisse (tmp/) und Criterion-Rohdaten (evidence/.../criterion/)
# im Git-Index.
set -euo pipefail

PATTERN='wal_integrity_key|(^|/)tmp/|(^|/)evidence/(.*/)?criterion/'

match_stream() {
  if command -v rg >/dev/null 2>&1; then
    rg -n "$PATTERN"
  else
    grep -En "$PATTERN"
  fi
}

check_repo() {
  local repo="$1"
  local files total hits count

  if ! files="$(git -C "$repo" ls-files)"; then
    echo "Gate-Fehler: git ls-files in $repo fehlgeschlagen" >&2
    return 1
  fi

  total="$(printf '%s\n' "$files" | sed '/^$/d' | wc -l | tr -d ' ')"
  if [[ "$total" -eq 0 ]]; then
    echo "Gate-Fehler: 0 getrackte Dateien in $repo, Prüfung wäre wirkungslos" >&2
    return 1
  fi

  if hits="$(printf '%s\n' "$files" | match_stream)"; then
    count="$(printf '%s\n' "$hits" | wc -l | tr -d ' ')"
    echo "Gate-Fehler (WP-7B): $count verbotene Datei(en) im Git-Index von $repo:" >&2
    printf '%s\n' "$hits" | sed -n '1,20p' >&2
    if [[ "$count" -gt 20 ]]; then
      echo "... ($((count - 20)) weitere Treffer)" >&2
    fi
    return 1
  fi

  echo "ok: keine Schlüssel-, tmp/- oder evidence-criterion/-Dateien im Git-Index ($total getrackte Dateien geprüft)"
  return 0
}

self_test() {
  local tmp
  tmp="$(mktemp -d)"
  # shellcheck disable=SC2064
  trap "rm -rf '$tmp'" RETURN

  git -C "$tmp" init -q
  printf 'ok\n' >"$tmp/README.md"
  git -C "$tmp" add README.md
  check_repo "$tmp" >/dev/null

  # Rotfall 1: .wal_integrity_key
  printf 'dummy-key\n' >"$tmp/.wal_integrity_key"
  git -C "$tmp" add -f .wal_integrity_key
  if check_repo "$tmp" >/dev/null 2>&1; then
    echo "Selbsttest fehlgeschlagen: .wal_integrity_key nicht erkannt" >&2
    return 1
  fi
  git -C "$tmp" rm -q -f --cached .wal_integrity_key

  # Rotfall 2: evidence/.../tmp/
  mkdir -p "$tmp/evidence/run-1/tmp/.tmpABC"
  printf 'dummy-key\n' >"$tmp/evidence/run-1/tmp/.tmpABC/.wal_integrity_key"
  printf 'wal\n' >"$tmp/evidence/run-1/tmp/wal.log"
  git -C "$tmp" add -f evidence/run-1/tmp/wal.log
  if check_repo "$tmp" >/dev/null 2>&1; then
    echo "Selbsttest fehlgeschlagen: evidence/.../tmp/ nicht erkannt" >&2
    return 1
  fi
  git -C "$tmp" rm -q -f --cached evidence/run-1/tmp/wal.log

  # Rotfall 3: evidence/.../criterion/
  mkdir -p "$tmp/evidence/run-1/criterion/bench"
  printf '{}\n' >"$tmp/evidence/run-1/criterion/bench/estimates.json"
  git -C "$tmp" add -f evidence/run-1/criterion/bench/estimates.json
  if check_repo "$tmp" >/dev/null 2>&1; then
    echo "Selbsttest fehlgeschlagen: evidence/.../criterion/ nicht erkannt" >&2
    return 1
  fi
  git -C "$tmp" rm -q -f --cached evidence/run-1/criterion/bench/estimates.json

  # Grünfall nach Bereinigung
  check_repo "$tmp" >/dev/null
  echo "Selbsttest ok (3 rot, 2 grün)"
}

main() {
  if [[ "${1:-}" == "--self-test" ]]; then
    self_test
    return 0
  fi

  local repo
  if [[ $# -ge 1 ]]; then
    repo="$1"
  else
    repo="$(cd "$(dirname "$0")/../.." && pwd)"
  fi

  check_repo "$repo"
}

main "$@"
