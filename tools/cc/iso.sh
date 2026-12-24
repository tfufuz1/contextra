#!/usr/bin/env bash
# Führt ein Kommando isoliert aus: hartes Speicherlimit, wenige Kerne, Testdaten auf der Platte.
# Mehrere Läufe zugleich sind erlaubt, solange der freie Speicher reicht; sonst wartet der Aufruf.
# Ein Überlauf beendet nur dieses Kommando, nicht die Sitzung. Danach folgen Laufzeit und Spitze.
# Aufruf: tools/cc/iso.sh <kommando …>
#   ISO_MEM (Standard 3G), ISO_CPUS (Standard 2), ISO_MIN_FREE_MB (Standard 1500, Bedarf je Lauf;
#   90 % der gemessenen Läufe blieben unter 1700 MiB)
#   ISO_SLOTS (Standard 3): höchstens so viele Läufe zugleich
#   ISO_ALLEIN=1: wartet, bis kein anderer Lauf aktiv ist, und läuft allein (Messungen, Zeitschranken)
#   ISO_VORRANG=1: kommt vor allen anderen wartenden Aufrufen dran (kritischer Pfad)
#   ISO_TEST_THREADS (Standard 1; höher nur für Tests ohne Zeit- oder RSS-Schranken)

set -euo pipefail

cd "$(dirname "$0")/../.."
[ "$#" -ge 1 ] || { echo "Aufruf: tools/cc/iso.sh <kommando …>" >&2; exit 2; }

# Volle Debug-Daten machen das Linken der vielen Test-Binaries langsam und target/ groß;
# Zeilentabellen reichen für Backtraces. Für einen Debugger auf 2 setzen.
export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-line-tables-only}"

MEM="${ISO_MEM:-3G}"
CPUS="${ISO_CPUS:-2}"
BEDARF="${ISO_MIN_FREE_MB:-1500}"
SLOTS="${ISO_SLOTS:-3}"
ALLEIN="${ISO_ALLEIN:-0}"
VORRANG="${ISO_VORRANG:-0}"

for arg in "$@"; do
    case "$arg" in
        *bench_all.py|*bench_micro.py|*bench_scale.py|*storebench|bench)
            echo "iso: WARNUNG - Benchmark unter CPUQuota=${CPUS}00%, nice=10, MemoryMax=${MEM} verfaelscht reale Messungen; fuer ungedrosselte Messungen direkt ohne iso.sh starten" >&2
            ALLEIN=1
            break
            ;;
    esac
done

# Arbeitskopien unter target/ (Mutationsproben) nehmen die Sperren des äußeren Repositorys.
mkdir -p target/tmp
# Alle Worktrees teilen sich Plätze und Speicherreserve, sonst startete jeder eigene drei Läufe.
HAUPT="${PWD%%/target/*}"
if GEMEINSAM=$(git -C "$HAUPT" rev-parse --path-format=absolute --git-common-dir 2>/dev/null); then
    HAUPT="${GEMEINSAM%/.git}"
fi
BASIS="$HAUPT/target"
mkdir -p "$BASIS"
MAX_SLOTS=8
[ "$SLOTS" -ge 1 ] && [ "$SLOTS" -le "$MAX_SLOTS" ] || { echo "iso: ISO_SLOTS muss 1 bis $MAX_SLOTS sein" >&2; exit 2; }

# Platz 1 ist `iso.lock`, weitere Plätze `iso.lock.N`. Die Sperre hält bis zum Ende des Kommandos.
slot_datei() { if [ "$1" -eq 1 ]; then echo "$BASIS/iso.lock"; else echo "$BASIS/iso.lock.$1"; fi; }

verfuegbar_mb() { awk '/^MemAvailable/ {print int($2 / 1024)}' /proc/meminfo; }

# Laufende Kommandos wachsen noch: je belegtem Platz bleibt der Bedarf abzüglich des schon
# benutzten Speichers reserviert.
reserve_mb() {
    local cg anon rest
    cg=$(cat "$BASIS/iso.cg.$1" 2>/dev/null || true)
    anon=0
    if [ -n "$cg" ] && [ -r "$cg/memory.stat" ]; then
        anon=$(awk '$1 == "anon" {print int($2 / 1048576)}' "$cg/memory.stat" 2>/dev/null || echo 0)
    fi
    rest=$((BEDARF - ${anon:-0}))
    if [ "$rest" -gt 0 ]; then echo "$rest"; else echo 0; fi
}

# Der Einlass prüft und belegt immer nur einen Aufruf zugleich.
exec 8>"$BASIS/iso.einlass"
# Wer mit Vorrang wartet, hält diese Sperre geteilt; andere lassen ihm dann den nächsten Platz.
exec 7>"$BASIS/iso.vorrang"
if [ "$VORRANG" = 1 ]; then flock -s 7; fi
vorrang_wartet() {
    [ "$VORRANG" != 1 ] || return 1
    if flock -n 7; then flock -u 7; return 1; fi
    return 0
}
SLOT=0
gemeldet=0
if [ "$ALLEIN" = 1 ]; then
    # Einlass behalten, damit kein neuer Lauf dazwischenkommt, bis alle Plätze frei sind.
    flock 8
    for ((i = 1; i <= MAX_SLOTS; i++)); do
        exec {fd}>"$(slot_datei "$i")"
        if ! flock -n "$fd"; then
            echo "iso: warte auf Platz $i, Lauf braucht den Rechner allein" >&2
            flock "$fd"
        fi
    done
    SLOT=1
    frei=$(verfuegbar_mb)
    if [ "$frei" -lt "$BEDARF" ]; then
        echo "iso: nur $frei MiB verfügbar (< $BEDARF), nicht gestartet" >&2
        exit 75
    fi
else
    while :; do
        flock 8
        belegt=0
        reserviert=0
        kandidat=0
        for ((i = 1; i <= MAX_SLOTS; i++)); do
            exec 9>"$(slot_datei "$i")"
            if flock -n 9; then
                flock -u 9
                if [ "$kandidat" -eq 0 ] && [ "$i" -le "$SLOTS" ]; then kandidat=$i; fi
            else
                belegt=$((belegt + 1))
                reserviert=$((reserviert + $(reserve_mb "$i")))
            fi
        done
        frei=$(verfuegbar_mb)
        if [ "$belegt" -eq 0 ] && [ "$frei" -lt "$BEDARF" ]; then
            echo "iso: nur $frei MiB verfügbar (< $BEDARF), nicht gestartet" >&2
            exit 75
        fi
        if ! vorrang_wartet && [ "$kandidat" -gt 0 ] && [ "$belegt" -lt "$SLOTS" ] && [ $((frei - reserviert)) -ge "$BEDARF" ]; then
            exec 9>"$(slot_datei "$kandidat")"
            if flock -n 9; then
                SLOT=$kandidat
                break
            fi
        fi
        exec 9>&-
        flock -u 8
        if [ "$gemeldet" -eq 0 ]; then
            echo "iso: warte ($belegt Läufe aktiv, $frei MiB frei, $reserviert MiB reserviert)" >&2
            gemeldet=1
        fi
        sleep 2
    done
fi
: >"$BASIS/iso.cg.$SLOT"
exec 8>&- 7>&-

# /tmp ist tmpfs und zählt als RAM.
export TMPDIR="$PWD/target/tmp"
# Der inkrementelle Zwischenspeicher wuchs an einem halben Tag auf 21 GB; die Platte ist knapp.
export CARGO_INCREMENTAL="${CARGO_INCREMENTAL:-0}"
export CARGO_BUILD_JOBS="$CPUS" RUST_TEST_THREADS="${ISO_TEST_THREADS:-1}"

exec systemd-run --user --scope --quiet --collect \
    -p "MemoryMax=$MEM" -p MemorySwapMax=256M -p OOMPolicy=continue -p "CPUQuota=$((CPUS * 100))%" \
    nice -n 10 bash -c '
        SECONDS=0
        rc=0
        cg=/sys/fs/cgroup$(cut -d: -f3 /proc/self/cgroup)
        echo "$cg" >"$1"
        shift
        "$@" || rc=$?
        spitze=$(cat "$cg/memory.peak" 2>/dev/null || echo 0)
        echo "iso: exit=$rc zeit=${SECONDS}s spitze=$((spitze / 1048576))MiB" >&2
        exit "$rc"' iso "$BASIS/iso.cg.$SLOT" "$@"
