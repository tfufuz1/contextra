#!/usr/bin/env bash
# SubagentStop (nur Agent impl): ohne grünes `gate.sh fast` kein Fertig.
# Zweiter Stopp-Versuch (stop_hook_active=true) wird durchgelassen, damit
# der Agent BLOCKED melden kann statt endlos zu schleifen.
set -uo pipefail
aktiv=$(jq -r '.stop_hook_active // false')
[ "$aktiv" = "true" ] && exit 0
cd "${CLAUDE_PROJECT_DIR:-.}"
# Nichts geändert (z. B. sofort BLOCKED) → kein Gate nötig.
git diff --quiet -- '*.rs' '*.toml' && exit 0
if ! out=$(tools/cc/gate.sh fast 2>&1); then
  printf 'gate fast ist ROT. Beheben oder mit BLOCKED zurückgeben:\n%s\n' "$(echo "$out" | head -30)" >&2
  exit 2
fi
exit 0
