#!/usr/bin/env bash
# Contextra — Benchmark- & Deep-Check-Umgebungsprüfung (Preflight & Setup-Hilfe)
# Aufruf:
#   ./tools/bench/setup_bench_env.sh          (nur prüfen & konkrete Befehle ausgeben)
#   source ./tools/bench/setup_bench_env.sh   (setzt TMPDIR, BENCH_DATA_DIR, CARGO_BUILD_JOBS in der aktuellen Shell)

set -u

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
DATA_DIR="${BENCH_DATA_DIR:-$REPO_ROOT/target/bench-data}"
mkdir -p "$DATA_DIR"

export TMPDIR="$DATA_DIR"
export BENCH_DATA_DIR="$DATA_DIR"

# RAM-schonendes CARGO_BUILD_JOBS (verhindert Swap durch competitive_kv ~3 GiB/Job)
MEM_GIB=$(awk '/MemAvailable:/ {printf "%d", $2/1024/1024}' /proc/meminfo 2>/dev/null || echo 4)
MEM_AVAIL_MIB=$(awk '/MemAvailable:/ {printf "%d", $2/1024}' /proc/meminfo 2>/dev/null || echo 4096)
NCPU=$(nproc 2>/dev/null || echo 2)
SAFE_JOBS=$(( MEM_GIB / 3 ))
if [ "$SAFE_JOBS" -lt 1 ]; then SAFE_JOBS=1; fi
if [ "$SAFE_JOBS" -gt "$NCPU" ]; then SAFE_JOBS="$NCPU"; fi
export CARGO_BUILD_JOBS="$SAFE_JOBS"

echo "=== Contextra Benchmark- & Deep-Check-Preflight ==="
echo "Repo:             $REPO_ROOT"
echo "TMPDIR/DATA_DIR:  $DATA_DIR"
echo "CARGO_BUILD_JOBS: $CARGO_BUILD_JOBS (MemAvailable=${MEM_AVAIL_MIB} MiB, CPUs=${NCPU})"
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

# 2. Swap-Check (ruhender Swap vs. MemAvailable)
SWAP_USED_MIB=$(awk '/SwapTotal:/{t=$2} /SwapFree:/{f=$2} END{printf "%d", (t-f)/1024}' /proc/meminfo 2>/dev/null || echo 0)
if [ "$SWAP_USED_MIB" -gt 1 ]; then
    echo "[HINWEIS] Swap belegt: ${SWAP_USED_MIB} MiB (MemAvailable=${MEM_AVAIL_MIB} MiB)."
    echo "          Ruhender Swap wird durch Live-Paging-Telemetrie toleriert; aktives Thrashing markiert Messungen als INVALID."
    echo "          Für maximale Reinheit: sudo swapoff -a && sudo swapon -a"
else
    echo "[OK]   Swap belegt: ${SWAP_USED_MIB} MiB"
fi

# 2b. MemorySwapMax=0 (cgroup v2): Messung ohne Swap-Moeglichkeit
CG_REL=$(awk -F'::' '/^0::/{print $2}' /proc/self/cgroup 2>/dev/null || true)
SWAP_MAX=$(cat "/sys/fs/cgroup${CG_REL}/memory.swap.max" 2>/dev/null || echo "unlesbar")
if [ "$SWAP_MAX" = "0" ]; then
    echo "[OK]   MemorySwapMax=0"
else
    echo "[WARN] MemorySwapMax=${SWAP_MAX} (Pflicht: 0; Messlauf DEGRADED)"
    echo "       -> systemd-run --user --scope -p MemorySwapMax=0 python3 tools/bench/bench_all.py ..."
fi

# 2c. Turbo/Boost: pruefen, bei Schreibrecht ausschalten, sonst melden
AMD_BOOST=/sys/devices/system/cpu/cpufreq/boost
INTEL_NT=/sys/devices/system/cpu/intel_pstate/no_turbo
TURBO_SEEN=0
if [ -e "$AMD_BOOST" ]; then
    TURBO_SEEN=1
    if [ "$(cat "$AMD_BOOST" 2>/dev/null)" = "0" ]; then
        echo "[OK]   AMD-Boost aus"
    elif [ -w "$AMD_BOOST" ]; then
        echo 0 > "$AMD_BOOST" && echo "[OK]   AMD-Boost ausgeschaltet" || echo "[WARN] AMD-Boost nicht abschaltbar (DEGRADED)"
    else
        echo "[WARN] AMD-Boost aktiv, kein Schreibrecht (DEGRADED): echo 0 | sudo tee $AMD_BOOST"
    fi
fi
if [ -e "$INTEL_NT" ]; then
    TURBO_SEEN=1
    if [ "$(cat "$INTEL_NT" 2>/dev/null)" = "1" ]; then
        echo "[OK]   Intel-Turbo aus (no_turbo=1)"
    elif [ -w "$INTEL_NT" ]; then
        echo 1 > "$INTEL_NT" && echo "[OK]   Intel-Turbo ausgeschaltet" || echo "[WARN] Intel-Turbo nicht abschaltbar (DEGRADED)"
    else
        echo "[WARN] Intel-Turbo aktiv, kein Schreibrecht (DEGRADED): echo 1 | sudo tee $INTEL_NT"
    fi
fi
[ "$TURBO_SEEN" = 1 ] || echo "[WARN] Turbo-Zustand nicht lesbar (DEGRADED)"

# 3. Live-Temperatur (AMD k10temp / acpitz)
CPU_TEMP="unbekannt"
for h in /sys/class/hwmon/hwmon*; do
    [ -d "$h" ] || continue
    HNAME=$(cat "$h/name" 2>/dev/null || true)
    if [[ "$HNAME" == "k10temp" || "$HNAME" == "coretemp" || "$HNAME" == "acpitz" ]]; then
        if [ -r "$h/temp1_input" ]; then
            CPU_TEMP=$(awk '{printf "%.1f C (%s)", $1/1000, "'"$HNAME"'"}' "$h/temp1_input" 2>/dev/null || echo "unbekannt")
            [ "$HNAME" != "acpitz" ] && break
        fi
    fi
done
echo "[INFO] CPU-Temperatur: $CPU_TEMP"

# 4. RLIMIT_MEMLOCK
MEMLOCK_HARD=$(ulimit -Hl 2>/dev/null || echo "0")
if [ "$MEMLOCK_HARD" != "unlimited" ] && [ "${MEMLOCK_HARD:-0}" -lt 262144 ]; then
    echo "[WARN] RLIMIT_MEMLOCK hard=${MEMLOCK_HARD} KiB (< 256 MiB; sys_bench/Compliance mlock kann scheitern)"
else
    echo "[OK]   RLIMIT_MEMLOCK hard=${MEMLOCK_HARD}"
fi

# 5. CPU Governor
GOV=$(cat /sys/devices/system/cpu/cpu0/cpufreq/scaling_governor 2>/dev/null || echo "unbekannt")
if [ "$GOV" = "performance" ]; then
    echo "[OK]   CPU-Governor: performance"
else
    echo "[WARN] CPU-Governor: $GOV (empfohlen: sudo cpupower frequency-set -g performance)"
fi

# 6. target/-Speicherbelegung (zeigt großes target/debug)
if [ -d "$REPO_ROOT/target" ]; then
    echo ""
    echo "=== target/ Speicherbelegung (Top 5) ==="
    du -sh "$REPO_ROOT/target/"* 2>/dev/null | sort -hr | head -n 5 || true
fi

# 7. Rust-Toolchains & Deep-Check-Werkzeuge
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
check_cmd "strace" strace -V
check_cmd "perf" perf --version

echo ""
echo "=== Empfohlene feingranulare Werkzeuge (Laptop / wenig RAM) ==="
echo "  Diagnose:         python3 tools/bench/bench_doctor.py"
echo "  Microbench:       python3 tools/bench/bench_micro.py --crate store --profil laptop"
echo "  Skalierung:       python3 tools/bench/bench_scale.py --preset laptop"
echo "  Audit + Fsync:    python3 tools/bench/bench_verify.py --suites static,fsync"
echo "  Stress (Nextest): python3 tools/bench/bench_verify.py --suites stress --crates store,mvcc"
echo "  Vergleich:        python3 tools/bench/bench_compare.py --overview evidence/"
echo "  Voll-Lauf:        python3 tools/bench/bench_all.py --profil laptop --data-dir \"$DATA_DIR\" --jobs $CARGO_BUILD_JOBS"
