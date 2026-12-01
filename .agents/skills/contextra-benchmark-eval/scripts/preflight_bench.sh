#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../../.." && pwd)"
cd "${REPO_ROOT}"

echo "=== Bench Preflight (Hardware, Thermik, Swap, fsync) ==="
python3 tools/bench_doctor.py

echo "=== Criterion Harness Gate ==="
python3 tools/bench_inventory_gate.py
