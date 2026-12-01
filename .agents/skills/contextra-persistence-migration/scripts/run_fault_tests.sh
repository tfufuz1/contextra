#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../../.." && pwd)"
cd "${REPO_ROOT}"

CRATE="${1:-contextra-store}"

echo "=== Global-Fault-Scanner ==="
python3 tools/check_no_global_faults.py

echo "=== Release-Fault-Code-Check ==="
bash tools/check_release_without_fault_code.sh

echo "=== Fault-Injection Verify (${CRATE}) ==="
./scripts/verify.sh -p "${CRATE}" --fault
