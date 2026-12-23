#!/usr/bin/env bash
# Führt die Projekt-Gates mit knapper Ausgabe aus.
# Volle Ausgabe landet in target/cc-logs/<modus>-<UTC-Zeit>.log.
# Auf stdout nur "OK <schritt> (<s>s)" bzw. "FAIL <schritt> (<s>s)".
# Aufruf: tools/cc/gate.sh fast|lint|test <filter>|arch|ci [loom|e2e]

set -euo pipefail

# In die Repo-Wurzel wechseln, damit die relativen Pfade stimmen.
cd "$(dirname "$0")/../.."

usage() {
    echo "Aufruf: tools/cc/gate.sh fast|lint|test <filter>|arch|ci [loom|e2e]|bericht" >&2
    exit 2
}

[ "$#" -ge 1 ] || usage
MODUS="$1"
shift

mkdir -p target/cc-logs
LOG="target/cc-logs/${MODUS}-$(date -u +%Y%m%dT%H%M%SZ).log"
: > "$LOG"

# run_step <name> <befehl...>: führt einen Schritt aus, meldet OK oder FAIL.
# Bei FAIL: gefilterte Fehlerzeilen (max. 60) und Log-Pfad. Rückgabe ungleich 0.
run_step() {
    local name="$1"
    shift
    local start_zeile rc t0 t1
    start_zeile=$(wc -l < "$LOG")
    t0=$(date +%s)
    echo "\$ $*" >> "$LOG"
    if "$@" >> "$LOG" 2>&1; then
        rc=0
    else
        rc=$?
    fi
    t1=$(date +%s)
    if [ "$rc" -eq 0 ]; then
        echo "OK $name ($((t1 - t0))s)"
        return 0
    fi
    echo "FAIL $name ($((t1 - t0))s), Exit $rc"
    # Nur der Abschnitt dieses Schritts, gefiltert und gekürzt.
    local treffer
    treffer=$(tail -n +"$((start_zeile + 1))" "$LOG" \
        | grep -E -C2 'error|FAILED|panicked|warning' | head -n 60 || true)
    if [ -z "$treffer" ]; then
        treffer=$(tail -n +"$((start_zeile + 1))" "$LOG" | tail -n 20)
    fi
    echo "$treffer"
    echo "Log: $LOG"
    return "$rc"
}

# Cargo-Test mit nextest; ohne nextest Fallback auf cargo test.
test_befehl() {
    if cargo nextest --version >/dev/null 2>&1; then
        cargo nextest run --locked "$@"
    else
        echo "Hinweis: cargo-nextest fehlt, nutze cargo test" >> "$LOG"
        cargo test --locked -q "$@"
    fi
}

mode_fast() {
    run_step fmt cargo fmt --all -- --check || return 1
    run_step check cargo check --workspace --locked --message-format=short || return 1
}

mode_lint() {
    run_step clippy-standard cargo clippy --workspace --all-targets --locked \
        --message-format=short -- -D warnings || return 1
    run_step clippy-zero-panic cargo clippy --workspace --lib --bins --locked \
        --message-format=short -- \
        -F clippy::unwrap_used -F clippy::expect_used -F clippy::panic \
        -F clippy::indexing_slicing -F clippy::todo -F clippy::unimplemented \
        -F clippy::unreachable \
        -F clippy::await_holding_lock -F clippy::await_holding_refcell_ref || return 1
    # Code hinter Features sieht der Workspace-Lauf nicht; ein Bruch dort fiele sonst erst in
    # der CI auf.
    run_step clippy-store-fault cargo clippy -p contextra-store --all-targets \
        --features fault-injection --locked --message-format=short -- -D warnings || return 1
    run_step clippy-simd-avx512 cargo clippy -p contextra-simd --all-targets \
        --features simd-avx512 --locked --message-format=short -- -D warnings || return 1
    run_step clippy-ingest-formate cargo clippy -p contextra-ingest --all-targets \
        --all-features --locked --message-format=short -- -D warnings || return 1
}

mode_arch() {
    run_step arch cargo test -p contextra-arch-tests --locked -q || return 1
}

mode_test() {
    if [ "$#" -eq 0 ]; then
        echo "test braucht einen Filter, z. B. tools/cc/gate.sh test -p contextra-store wal" >&2
        exit 2
    fi
    run_step "test $*" test_befehl "$@" || return 1
}

# BERICHT, kein Gate (B-950): zählt Treffer des noch nicht scharfen Lints string_slice in
# Produktionscode. Blockiert nie; Compilerfehler melden den Lauf als fehlgeschlagen. Scharf
# wird der Lint erst, wenn die Treffer behoben sind und er in mode_lint mit -F steht.
mode_bericht() {
    local ausgabe rc=0 treffer
    ausgabe=$(cargo clippy --workspace --lib --bins --locked --message-format=short -- \
        -W clippy::string_slice 2>&1) || rc=$?
    echo "$ausgabe" >> "$LOG"
    # Mit -W endet Clippy bei reinen Treffern mit 0; ein Exit ungleich 0 ist ein echter Fehler
    # (Compilerfehler oder ein workspace-weit auf deny stehender Lint).
    if [ "$rc" -ne 0 ]; then
        echo "FAIL bericht (Exit $rc). Log: $LOG"
        return 1
    fi
    treffer=$(echo "$ausgabe" | grep -c 'string_slice' || true)
    echo "BERICHT string_slice (kein Gate, blockiert nicht): $treffer Treffer. Liste: grep string_slice $LOG"
}

mode_ci() {
    mode_fast || return 1
    mode_lint || return 1
    mode_arch || return 1
    run_step erasure-selftest python3 tools/checks/erasure_gates.py --self-test || return 1
    run_step erasure python3 tools/checks/erasure_gates.py || return 1
    run_step global-faults-selftest python3 tools/checks/check_no_global_faults.py --self-test || return 1
    run_step global-faults python3 tools/checks/check_no_global_faults.py || return 1
    run_step bench-inventory-selftest python3 tools/checks/bench_inventory_gate.py --self-test || return 1
    run_step git-hygiene-selftest tools/checks/check_git_hygiene.sh --self-test || return 1
    run_step git-hygiene tools/checks/check_git_hygiene.sh || return 1
    for zusatz in "$@"; do
        case "$zusatz" in
            loom) mode_loom || return 1 ;;
            e2e) mode_e2e || return 1 ;;
            *) echo "Unbekannter Zusatz: $zusatz" >&2; exit 2 ;;
        esac
    done
}

mode_loom() {
    run_step loom-engine env RUSTFLAGS="--cfg contextra_engine_loom" cargo test -p contextra-engine \
        --locked --release --test loom_cutover_snapshot --test loom_vis_table -q || return 1
    run_step loom-gate env RUSTFLAGS="--cfg contextra_loom" cargo test -p contextra-store \
        --locked --release --test loom_gate --test loom_budget --test loom_sync_facade \
        --test loom_txn -q || return 1
}

mode_e2e() {
    run_step e2e-build cargo build --release --locked -p contextra-cli || return 1
    run_step e2e-test cargo test -p contextra-e2e --features acceptance --locked -q || return 1
}

case "$MODUS" in
    fast) mode_fast ;;
    lint) mode_lint ;;
    arch) mode_arch ;;
    test) mode_test "$@" ;;
    # Kein Gate: eigene Schlusszeile, damit niemand "Gate bericht: OK" liest.
    bericht) mode_bericht; exit 0 ;;
    ci) mode_ci "$@" ;;
    *) usage ;;
esac || exit 1

echo "Gate $MODUS: alle Schritte OK. Log: $LOG"
