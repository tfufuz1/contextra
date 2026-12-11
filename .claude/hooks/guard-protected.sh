#!/usr/bin/env bash
# PreToolUse (nur Agent impl): verbietet Edits an geschützten Dateien hart.
# Exit 2 = Aufruf blockiert, stderr geht an das Modell.
set -euo pipefail
f=$(jq -r '.tool_input.file_path // empty')
f=${f#"${CLAUDE_PROJECT_DIR:-$PWD}/"}
case "$f" in
  docs/SPEC.md|docs/spec/*|docs/ENTSCHEIDUNGEN.md|docs/entscheidungen/*|capabilities.toml|rust-toolchain.toml|Cargo.lock|benchmarks/contextra-bench/baseline_*|benchmarks/results_old/*|.claude/*|CLAUDE.md)
    echo "Geschützte Datei $f: nicht ändern. Mit 'BLOCKED: geschützte Datei $f' an den Planer zurückgeben." >&2
    exit 2 ;;
esac
exit 0
