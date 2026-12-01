#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../../.." && pwd)"
cd "${REPO_ROOT}"

CRATE="${1:-}"

if [[ -n "${CRATE}" ]]; then
  echo "=== Abhaengigkeits-Budget (${CRATE}) ==="
  python3 tools/abhaengigkeits_budget.py --crate "${CRATE}"
  echo "=== Cargo Tree (${CRATE}, normal edges) ==="
  cargo tree -p "${CRATE}" --edges normal --locked
else
  echo "=== Abhaengigkeits-Budget (Workspace) ==="
  python3 tools/abhaengigkeits_budget.py
fi
