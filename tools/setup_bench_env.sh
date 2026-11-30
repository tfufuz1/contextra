#!/usr/bin/env bash
# Contextra — Benchmark- & Deep-Check-Umgebungsprüfung (Preflight & Setup-Hilfe)
# Aufruf:
#   ./tools/setup_bench_env.sh          (nur prüfen & konkrete Befehle ausgeben)
#   source ./tools/setup_bench_env.sh   (setzt TMPDIR, BENCH_DATA_DIR, CARGO_BUILD_JOBS in der aktuellen Shell)

set -u

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DATA_DIR="${BENCH_DATA_DIR:-$REPO_ROOT/target/bench-data}"
mkdir -p "$DATA_DIR"

export TMPDIR="$DATA_DIR"
export BENCH_DATA_DIR="$DATA_DIR"

# RAM-schonendes CARGO_BUILD_JOBS (verhindert Swap durch competitive_kv ~3 GiB/Job)
MEM_GIB=$(awk '/MemAvailable:/ {printf "%d", $2/1024/1024}' /proc/meminfo 2>/dev/null || echo 4)
NCPU=$(nproc 2>/dev/null || echo 2)
SAFE_JOBS=$(( MEM_GIB / 3 ))
if [ "$SAFE_JOBS" -lt 1 ]; then SAFE_JOBS=1; fi
if [ "$SAFE_JOBS" -gt "$NCPU" ]; then SAFE_JOBS="$NCPU"; fi
export CARGO_BUILD_JOBS="$SAFE_JOBS"

echo "=== Contextra Benchmark- & Deep-Check-Preflight ==="
echo "Repo:             $REPO_ROOT"
echo "TMPDIR/DATA_DIR:  $DATA_DIR"
echo "CARGO_BUILD_JOBS: $CARGO_BUILD_JOBS (MemAvailable=${MEM_GIB} GiB, CPUs=${NCPU})"
echo ""

# 1. Dateisystem-Check (tmpfs verhindern!)
FS_TYPE=$(findmnt -no FSTYPE -T "$DATA_DIR" 2>/dev/null || echo "unknown")
FS_SRC=$(findmnt -no SOURCE -T "$DATA_DIR" 2>/dev/null || echo "unknown")
if [[ "$FS_TYPE" == "tmpfs" || "$FS_TYPE" == "ramfs" ]]; then
    echo "[FAIL] Messverzeichnis liegt auf $FS_TYPE ($FS_SRC)! fsync ist dort wirkungslos."
    echo "       -> BENCH_DATA_DIR auf ein echtes ext4/xfs-Blockgeraet setzen."
else
    echo "[OK]   Messmedium: $FS_TYPE auf $FS_SRC (kein tmpfs)"
fi

# 2. Swap-Check
SWAP_USED_MIB=$(awk '/SwapTotal:/{t=$2} /SwapFree:/{f=$2} END{printf "%d", (t-f)/1024}' /proc/meminfo 2>/dev/null || echo 0)
if [ "$SWAP_USED_MIB" -gt 1 ]; then
    echo "[FAIL] Swap belegt: ${SWAP_USED_MIB} MiB (blockiert Messungen & erzeugt CV > 30%)"
    echo "       -> Programme schliessen, dann: sudo swapoff -a && sudo swapon -a"
else
    echo "[OK]   Swap belegt: ${SWAP_USED_MIB} MiB"
fi

# 3. RLIMIT_MEMLOCK
MEMLOCK_HARD=$(ulimit -Hl 2>/dev/null || echo "0")
if [ "$MEMLOCK_HARD" != "unlimited" ] && [ "${MEMLOCK_HARD:-0}" -lt 262144 ]; then
    echo "[WARN] RLIMIT_MEMLOCK hard=${MEMLOCK_HARD} KiB (< 256 MiB; sys_bench/Compliance mlock kann scheitern)"
    echo "       -> Dauerhaft in /etc/security/limits.conf:"
    echo "          $USER soft memlock unlimited"
    echo "          $USER hard memlock unlimited"
else
    echo "[OK]   RLIMIT_MEMLOCK hard=${MEMLOCK_HARD}"
fi

# 4. CPU Governor
GOV=$(cat /sys/devices/system/cpu/cpu0/cpufreq/scaling_governor 2>/dev/null || echo "unbekannt")
if [ "$GOV" = "performance" ]; then
    echo "[OK]   CPU-Governor: performance"
else
    echo "[WARN] CPU-Governor: $GOV (empfohlen: sudo cpupower frequency-set -g performance)"
fi

# 5. Rust-Toolchains & Deep-Check-Werkzeuge
echo ""
echo "=== Werkzeuge ==="
check_cmd() {
    local label="$1"; shift
    if "$@" >/dev/null 2>&1; then
        echo "[OK]   $label"
    else
        echo "[FEHLT] $label"
    fi
}
check_cmd "rustc 1.89.0" rustc --version
check_cmd "nightly + miri" cargo +nightly miri --version
check_cmd "cargo-nextest" cargo nextest --version
check_cmd "cargo-deny" cargo deny --version
check_cmd "cargo-audit" cargo audit --version
check_cmd "cargo-fuzz" cargo fuzz --version
check_cmd "cargo-mutants" cargo mutants --version
check_cmd "cargo-llvm-cov" cargo llvm-cov --version
check_cmd "strace" strace -V
check_cmd "perf" perf --version

echo ""
echo "=== Schnellbefehle (mit isoliertem CARGO_TARGET_DIR) ==="
echo "  Loom:   RUSTFLAGS='--cfg loom' LOOM_MAX_PREEMPTIONS=3 CARGO_TARGET_DIR=target/loom cargo test -p contextra-mvcc --release --locked --test loom_snapshot_registry"
echo "  Miri:   MIRIFLAGS='-Zmiri-strict-provenance' CARGO_TARGET_DIR=target/miri cargo +nightly miri test -p contextra-simd --locked --lib"
echo "  ASan:   RUSTFLAGS='-Zsanitizer=address' CARGO_TARGET_DIR=target/asan cargo +nightly test -p contextra-simd --locked --target x86_64-unknown-linux-gnu -Zbuild-std --lib"
echo "  Store:  cargo nextest run -p contextra-store --locked --features fault-injection,inspect,legacy-wal-key,test-hooks"
echo "  Bench:  python3 tools/contextra_bench_all.py --profil smoke --data-dir \"$DATA_DIR\" --jobs $CARGO_BUILD_JOBS"
