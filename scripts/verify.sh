#!/usr/bin/env bash
# Deterministischer Verifikations-Harness für Contextra (Gates 0–5 + Metriken).
# Gibt bei vollständigem Erfolg aller angeforderten Gates <promise>COMPLETE</promise> aus.

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${REPO_ROOT}"

PACKAGES=()
USE_WORKSPACE=0
USE_NEXTEST=0
RUN_FAULT=0
DURABILITY_CHECK_ONLY=0
RUN_MIRI=0
RUN_DENY=0
CONTEXT_ONLY=0
SHOW_METRICS=0

FAILED_GATE=""
RECORD_METRICS=0
START_EPOCH="$(date +%s)"
AGENTS_LINES=0
CLAUDE_BYTES=0
SCOPE_LABEL=""

usage() {
  cat <<'EOF'
Nutzung: ./scripts/verify.sh [OPTIONEN]

Modi (mindestens eine Auswahl erforderlich):
  -p, --package <crate>   Prüft gezielt ein oder mehrere Crates (mehrfach angebbar)
  --workspace             Prüft den gesamten Workspace
  --context-only          Führt nur Gate 0 (Context-Budgets & Git-Hygiene) aus
  --metrics               Zeigt Loop-Konvergenz & Context-Budget-Metriken an

Optionale Gate-Flags:
  --nextest               Nutzt cargo nextest run + cargo test --doc statt cargo test
  --fault                 Führt zusätzlich Tests mit --features fault-injection aus
  --durability-check      Prüft nur, ob Durability-Pfade ohne --fault geändert wurden (Exit 1)
  --miri                  Führt zusätzlich cargo +nightly miri test aus
  --deny                  Führt zusätzlich cargo deny check aus
  -h, --help              Zeigt diese Hilfe an
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    -p|--package)
      if [[ $# -lt 2 || -z "${2:-}" ]]; then
        echo "[FAIL] Option $1 benötigt einen Crate-Namen." >&2
        exit 2
      fi
      PACKAGES+=("$2")
      shift 2
      ;;
    --workspace)
      USE_WORKSPACE=1
      shift
      ;;
    --nextest)
      USE_NEXTEST=1
      shift
      ;;
    --fault)
      RUN_FAULT=1
      shift
      ;;
    --durability-check)
      DURABILITY_CHECK_ONLY=1
      shift
      ;;
    --miri)
      RUN_MIRI=1
      shift
      ;;
    --deny)
      RUN_DENY=1
      shift
      ;;
    --context-only)
      CONTEXT_ONLY=1
      shift
      ;;
    --metrics)
      SHOW_METRICS=1
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "[FAIL] Unbekannte Option: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

show_metrics() {
  local agents_l claude_l claude_b tasks_l know_l prog_l
  agents_l="$(wc -l < AGENTS.md | tr -d ' ')"
  claude_l="$(wc -l < CLAUDE.md | tr -d ' ')"
  claude_b="$(wc -c < CLAUDE.md | tr -d ' ')"
  tasks_l="$(wc -l < TASKS.md | tr -d ' ')"
  know_l="$(wc -l < KNOWLEDGE.md | tr -d ' ')"
  prog_l="$(wc -l < PROGRESS.log | tr -d ' ')"

  echo "=== Context-Budgets ==="
  printf "%-16s | %-18s | %-12s\n" "Datei" "Ist" "Budget"
  printf "%-16s-+-%-18s-+-%-12s\n" "----------------" "------------------" "------------"
  printf "%-16s | %-18s | %-12s\n" "AGENTS.md" "${agents_l} Zeilen" "<= 150 Z."
  printf "%-16s | %-18s | %-12s\n" "CLAUDE.md" "${claude_l} Z. / ${claude_b} B" "<= 30 Z. / 2048 B"
  printf "%-16s | %-18s | %-12s\n" "KNOWLEDGE.md" "${know_l} Zeilen" "<= 200 Z."
  printf "%-16s | %-18s | %-12s\n" "TASKS.md" "${tasks_l} Zeilen" "schrumpfend"
  printf "%-16s | %-18s | %-12s\n" "PROGRESS.log" "${prog_l} Zeilen" "append-only"
  echo ""

  local metrics_file="${REPO_ROOT}/target/agent-metrics.jsonl"
  echo "=== Loop-Metriken (target/agent-metrics.jsonl) ==="
  if [[ ! -f "${metrics_file}" ]]; then
    echo "Noch keine Gate-Läufe protokolliert."
    return 0
  fi

  python3 - "${metrics_file}" <<'PY'
import json
import sys

path = sys.argv[1]
rows = []
with open(path, "r", encoding="utf-8") as fh:
    for line in fh:
        line = line.strip()
        if line:
            rows.append(json.loads(line))

total = len(rows)
passed = sum(1 for r in rows if r.get("status") == "PASS")
failed = total - passed
rate = (passed / total * 100.0) if total else 0.0
avg_dur = (sum(r.get("duration_s", 0) for r in rows) / total) if total else 0.0

print(f"Läufe gesamt: {total} | PASS: {passed} | FAIL: {failed} | Konvergenzrate: {rate:.1f}% | Ø Dauer: {avg_dur:.1f}s")
print("Letzte 5 Läufe:")
for r in rows[-5:]:
    fg = f" (failed_gate={r['failed_gate']})" if r.get("failed_gate") else ""
    print(f"  {r['timestamp']} | {r['scope']} | {r['status']}{fg} | {r['duration_s']}s | {r['head']}")
PY
}

if [[ "${SHOW_METRICS}" -eq 1 ]]; then
  show_metrics
  exit 0
fi

# Pfade mit Schreib- und Durability-Verhalten (AGENTS.md Regel 4). Die Erkennung
# ist bewusst grob: lieber ein Fehlalarm als ein ungeprueftes Durability-Risiko.
DURABILITY_PATH_RE='(wal|flush|manifest|atomic|fsync|checkpoint)'

durability_touched_files() {
  local base="${VERIFY_BASE:-main}"
  {
    if git rev-parse --verify -q "${base}^{commit}" >/dev/null 2>&1; then
      git diff --name-only "${base}...HEAD" 2>/dev/null || true
    fi
    git diff --name-only HEAD 2>/dev/null || true
    git ls-files --others --exclude-standard 2>/dev/null || true
  } | sort -u | grep -E "${DURABILITY_PATH_RE}" || true
}

# Gibt Fehler (Rueckgabe 1) aus, wenn Durability-Pfade beruehrt sind und --fault fehlt.
durability_gate() {
  local touched
  touched="$(durability_touched_files)"
  if [[ -n "${touched}" && "${RUN_FAULT}" -eq 0 ]]; then
    echo "[FAIL] Durability-relevante Pfade geaendert, aber --fault wurde nicht ausgefuehrt (AGENTS.md Regel 4):" >&2
    while IFS= read -r f; do
      echo "  ${f}" >&2
    done <<< "${touched}"
    echo "       Bitte mit --fault erneut ausfuehren. Kein COMPLETE." >&2
    return 1
  fi
  return 0
}

if [[ "${DURABILITY_CHECK_ONLY}" -eq 1 ]]; then
  durability_gate
  echo "ok: Durability-Scope geprueft (--fault=${RUN_FAULT})"
  exit 0
fi

if [[ "${CONTEXT_ONLY}" -eq 0 && "${USE_WORKSPACE}" -eq 0 && "${#PACKAGES[@]}" -eq 0 ]]; then
  echo "[FAIL] Bitte -p <crate>, --workspace, --context-only oder --metrics angeben." >&2
  usage >&2
  exit 2
fi

if [[ "${CONTEXT_ONLY}" -eq 1 ]]; then
  SCOPE_LABEL="context-only"
elif [[ "${USE_WORKSPACE}" -eq 1 ]]; then
  SCOPE_LABEL="workspace"
else
  SCOPE_LABEL="packages:$(IFS=,; echo "${PACKAGES[*]}")"
fi

record_metric_on_exit() {
  local exit_code=$?
  if [[ "${RECORD_METRICS}" -ne 1 ]]; then
    return 0
  fi

  local end_epoch duration status_str head_sha ts
  end_epoch="$(date +%s)"
  duration=$((end_epoch - START_EPOCH))
  if [[ "${exit_code}" -eq 0 ]]; then
    status_str="PASS"
    FAILED_GATE=""
  else
    status_str="FAIL"
    if [[ -z "${FAILED_GATE}" ]]; then
      FAILED_GATE="unknown"
    fi
  fi

  head_sha="$(git rev-parse --short HEAD 2>/dev/null || echo "unknown")"
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  mkdir -p "${REPO_ROOT}/target"

  python3 - "${REPO_ROOT}/target/agent-metrics.jsonl" \
    "${ts}" "${head_sha}" "${SCOPE_LABEL}" "${status_str}" "${FAILED_GATE}" \
    "${duration}" "${AGENTS_LINES}" "${CLAUDE_BYTES}" <<'PY'
import json
import sys

path, ts, head, scope, status, failed_gate, duration, agents_lines, claude_bytes = sys.argv[1:]
entry = {
    "timestamp": ts,
    "head": head,
    "scope": scope,
    "status": status,
    "failed_gate": failed_gate or None,
    "duration_s": int(duration),
    "agents_md_lines": int(agents_lines),
    "claude_md_bytes": int(claude_bytes),
}
with open(path, "a", encoding="utf-8") as fh:
    fh.write(json.dumps(entry, ensure_ascii=False) + "\n")
PY
}

RECORD_METRICS=1
trap record_metric_on_exit EXIT

echo "=== Gate 0: Context-Budgets & Git-Hygiene ==="
FAILED_GATE="gate0_context_budget"

for req in AGENTS.md CLAUDE.md docs/SPEC.md TASKS.md KNOWLEDGE.md PROGRESS.log; do
  if [[ ! -f "${req}" ]]; then
    echo "[FAIL] Pflichtdatei fehlt: ${req}" >&2
    exit 1
  fi
done

if [[ -e "${REPO_ROOT}/SPEC.md" ]]; then
  echo "[FAIL] Verbotene Root-SPEC.md gefunden! Kanonische Norm ist ausschließlich docs/SPEC.md." >&2
  exit 1
fi

AGENTS_LINES="$(wc -l < AGENTS.md | tr -d ' ')"
CLAUDE_LINES="$(wc -l < CLAUDE.md | tr -d ' ')"
CLAUDE_BYTES="$(wc -c < CLAUDE.md | tr -d ' ')"
KNOWLEDGE_LINES="$(wc -l < KNOWLEDGE.md | tr -d ' ')"
KNOWLEDGE_BYTES="$(wc -c < KNOWLEDGE.md | tr -d ' ')"

if [[ "${AGENTS_LINES}" -gt 150 ]]; then
  echo "[FAIL] AGENTS.md überschreitet Budget: ${AGENTS_LINES} > 150 Zeilen." >&2
  exit 1
fi
if [[ "${CLAUDE_LINES}" -gt 30 ]]; then
  echo "[FAIL] CLAUDE.md überschreitet Zeilen-Budget: ${CLAUDE_LINES} > 30 Zeilen." >&2
  exit 1
fi
if [[ "${CLAUDE_BYTES}" -gt 2048 ]]; then
  echo "[FAIL] CLAUDE.md überschreitet Byte-Budget: ${CLAUDE_BYTES} > 2048 Bytes." >&2
  exit 1
fi
if ! grep -q "@AGENTS.md" CLAUDE.md; then
  echo "[FAIL] CLAUDE.md muss '@AGENTS.md' enthalten." >&2
  exit 1
fi
if [[ "${KNOWLEDGE_LINES}" -gt 200 ]]; then
  echo "[FAIL] KNOWLEDGE.md überschreitet Budget: ${KNOWLEDGE_LINES} > 200 Zeilen." >&2
  exit 1
fi
# F4-09: Zeilenbudget allein reicht nicht; lange Zeilen umgehen es.
if [[ "${KNOWLEDGE_BYTES}" -gt 20000 ]]; then
  echo "[FAIL] KNOWLEDGE.md überschreitet Byte-Budget: ${KNOWLEDGE_BYTES} > 20000 Bytes." >&2
  exit 1
fi

echo "ok: Budgets eingehalten (AGENTS.md=${AGENTS_LINES} Z., CLAUDE.md=${CLAUDE_LINES} Z./${CLAUDE_BYTES} B, KNOWLEDGE.md=${KNOWLEDGE_LINES} Z./${KNOWLEDGE_BYTES} B)"

FAILED_GATE="gate0_git_hygiene"
./tools/check_git_hygiene.sh

if [[ "${CONTEXT_ONLY}" -eq 1 ]]; then
  FAILED_GATE=""
  echo "<promise>COMPLETE</promise>"
  exit 0
fi

# Toolchain- & Ressourcen-Schutz
if ! rustc --version >/dev/null 2>&1; then
  export RUSTUP_TOOLCHAIN=stable
  echo "[WARN] Gepinnte Toolchain nicht verfügbar; nutze Fallback RUSTUP_TOOLCHAIN=stable ($(rustc --version))." >&2
fi

if [[ -z "${CARGO_BUILD_JOBS:-}" && -r /proc/meminfo ]]; then
  MEM_AVAIL_KB="$(awk '/MemAvailable:/ {print $2}' /proc/meminfo || echo 0)"
  if [[ "${MEM_AVAIL_KB}" -gt 0 && "${MEM_AVAIL_KB}" -lt 8388608 ]]; then
    export CARGO_BUILD_JOBS=2
    echo "[INFO] MemAvailable < 8 GiB -> CARGO_BUILD_JOBS=2 gesetzt."
  fi
fi

PKG_ARGS=()
ESCALATE_WS_CHECK=0
if [[ "${USE_WORKSPACE}" -eq 1 ]]; then
  PKG_ARGS=(--workspace)
else
  for pkg in "${PACKAGES[@]}"; do
    PKG_ARGS+=(-p "${pkg}")
    if [[ "${pkg}" == "contextra-types" || "${pkg}" == "contextra-ports" ]]; then
      ESCALATE_WS_CHECK=1
    fi
  done
fi

echo "=== Gate 1: cargo fmt ==="
FAILED_GATE="gate1_fmt"
if [[ "${USE_WORKSPACE}" -eq 1 ]]; then
  cargo fmt --all -- --check
else
  cargo fmt "${PKG_ARGS[@]}" -- --check
fi

echo "=== Gate 2: cargo check ==="
FAILED_GATE="gate2_check"
cargo check "${PKG_ARGS[@]}" --all-targets --locked
if [[ "${USE_WORKSPACE}" -eq 0 && "${ESCALATE_WS_CHECK}" -eq 1 ]]; then
  echo "[INFO] contextra-types/contextra-ports betroffen -> eskaliere auf cargo check --workspace --locked"
  cargo check --workspace --locked
fi

echo "=== Gate 3: cargo clippy ==="
FAILED_GATE="gate3_clippy"
if [[ "${USE_WORKSPACE}" -eq 1 ]]; then
  cargo clippy --workspace --all-targets -- -D warnings
else
  cargo clippy "${PKG_ARGS[@]}" --all-targets --no-deps -- -D warnings
fi

echo "=== Gate 3b: Panic-Ratchet ==="
FAILED_GATE="gate3b_panic_ratchet"
if [[ "${USE_WORKSPACE}" -eq 1 ]]; then
  python3 tools/zero_panic_analyzer.py --baseline .panic-baseline.json
else
  for pkg in "${PACKAGES[@]}"; do
    if [[ -d "crates/${pkg}" ]]; then
      python3 tools/zero_panic_analyzer.py --crate "${pkg}" --baseline .panic-baseline.json
    fi
  done
fi

echo "=== Gate 4: Tests ==="
FAILED_GATE="gate4_test"
if [[ "${USE_NEXTEST}" -eq 1 ]]; then
  cargo nextest run "${PKG_ARGS[@]}" --locked
  cargo test "${PKG_ARGS[@]}" --doc --locked
else
  cargo test "${PKG_ARGS[@]}" --locked
fi

if [[ "${RUN_FAULT}" -eq 1 ]]; then
  echo "=== Gate 5a: fault-injection Tests ==="
  FAILED_GATE="gate5_fault_injection"
  cargo test "${PKG_ARGS[@]}" --features fault-injection --locked
  # Die Suiten `fault` und `legacy` in contextra-store werden ohne diese Features
  # stillschweigend übersprungen (required-features, K-031).
  if [[ "${USE_WORKSPACE}" -eq 1 || " ${PACKAGES[*]} " == *" contextra-store "* ]]; then
    cargo test -p contextra-store --features fault-injection,test-hooks,legacy-wal-key --locked
  fi
fi

if [[ "${RUN_MIRI}" -eq 1 ]]; then
  echo "=== Gate 5b: cargo +nightly miri test ==="
  FAILED_GATE="gate5_miri"
  cargo +nightly miri test "${PKG_ARGS[@]}" --locked
fi

if [[ "${RUN_DENY}" -eq 1 ]]; then
  echo "=== Gate 5c: cargo deny check ==="
  FAILED_GATE="gate5_deny"
  cargo deny check
fi

if [[ "${RUN_FAULT}" -eq 0 ]]; then
  echo "[INFO] Nicht gelaufen: fault-injection-Suiten (--fault). Bei Durability-Änderungen Pflicht."
fi

FAILED_GATE="gate6_durability_scope"
durability_gate
FAILED_GATE=""
echo "<promise>COMPLETE</promise>"
