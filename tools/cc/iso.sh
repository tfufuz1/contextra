#!/usr/bin/env bash
# Führt EIN Kommando isoliert aus, nie zwei zugleich (weitere Aufrufe warten): hartes Speicherlimit, wenige Kerne, Testdaten auf der Platte.
# Ein Überlauf beendet nur dieses Kommando, nicht die Sitzung. Danach folgen Laufzeit und Spitze.
# Aufruf: tools/cc/iso.sh <kommando …>
#   ISO_MEM (Standard 3G), ISO_CPUS (Standard 2), ISO_MIN_FREE_MB (Standard 2500)
#   ISO_TEST_THREADS (Standard 1; höher nur für Tests ohne Zeit- oder RSS-Schranken)

set -euo pipefail

cd "$(dirname "$0")/../.."
[ "$#" -ge 1 ] || { echo "Aufruf: tools/cc/iso.sh <kommando …>" >&2; exit 2; }

MEM="${ISO_MEM:-3G}"
CPUS="${ISO_CPUS:-2}"
MIN_FREE="${ISO_MIN_FREE_MB:-2500}"

# Parallele Agenten teilen sich den Rechner: Die Sperre hält bis zum Ende des Kommandos.
# Arbeitskopien unter target/ (Mutationsproben) nehmen die Sperre des äußeren Repositorys,
# sonst liefen zwei Läufe zugleich.
mkdir -p target/tmp
SPERRE="${PWD%%/target/*}/target/iso.lock"
exec 9>"$SPERRE"
if ! flock -n 9; then
    echo "iso: anderer Lauf aktiv, warte" >&2
    flock 9
fi

frei=$(awk '/^MemAvailable/ {print int($2 / 1024)}' /proc/meminfo)
if [ "$frei" -lt "$MIN_FREE" ]; then
    echo "iso: nur $frei MiB verfügbar (< $MIN_FREE), nicht gestartet" >&2
    exit 75
fi

# /tmp ist tmpfs und zählt als RAM.
export TMPDIR="$PWD/target/tmp"
export CARGO_BUILD_JOBS="$CPUS" RUST_TEST_THREADS="${ISO_TEST_THREADS:-1}"

for arg in "$@"; do
    case "$arg" in
        *bench_all.py|*bench_micro.py|*bench_scale.py|*storebench|bench)
            echo "iso: WARNUNG - Benchmark unter CPUQuota=${CPUS}00%, nice=10, MemoryMax=${MEM} verfaelscht reale Messungen; fuer ungedrosselte Messungen direkt ohne iso.sh starten" >&2
            break
            ;;
    esac
done

exec systemd-run --user --scope --quiet --collect \
    -p "MemoryMax=$MEM" -p MemorySwapMax=256M -p OOMPolicy=continue -p "CPUQuota=$((CPUS * 100))%" \
    nice -n 10 bash -c '
        SECONDS=0
        rc=0
        "$@" || rc=$?
        cg=/sys/fs/cgroup$(cut -d: -f3 /proc/self/cgroup)
        spitze=$(cat "$cg/memory.peak" 2>/dev/null || echo 0)
        echo "iso: exit=$rc zeit=${SECONDS}s spitze=$((spitze / 1048576))MiB" >&2
        exit "$rc"' iso "$@"
