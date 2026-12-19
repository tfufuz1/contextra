#!/usr/bin/env bash
# B-528: dm-log-writes Prüfläufer (--check fua).
# Fail-closed: bricht ab, wenn `replay-log` fehlt oder das Ziel auf tmpfs/ramfs liegt.
set -euo pipefail

usage() {
    echo "Verwendung: $0 --log <log-dev> --replay <replay-dev> --check fua [--data-dir <pfad>]" >&2
    exit 2
}

LOG_DEV=""
REPLAY_DEV=""
CHECK_MODE=""
DATA_DIR=""

while [ "$#" -gt 0 ]; do
    case "$1" in
        --log) LOG_DEV="${2:-}"; shift 2 ;;
        --replay) REPLAY_DEV="${2:-}"; shift 2 ;;
        --check) CHECK_MODE="${2:-}"; shift 2 ;;
        --data-dir) DATA_DIR="${2:-}"; shift 2 ;;
        *) usage ;;
    esac
done

[ -n "$LOG_DEV" ] && [ -n "$REPLAY_DEV" ] && [ "$CHECK_MODE" = "fua" ] || usage

if [ -n "$DATA_DIR" ]; then
    fs_type="$(df -T "$DATA_DIR" | awk 'NR==2 {print $2}')"
    if [ "$fs_type" = "tmpfs" ] || [ "$fs_type" = "ramfs" ]; then
        echo "FEHLER: '$DATA_DIR' liegt auf $fs_type (kein echtes fsync, B-528/B-1071)" >&2
        exit 1
    fi
fi

if ! command -v replay-log >/dev/null 2>&1; then
    echo "FEHLER: replay-log (dm-log-writes) ist nicht installiert; Prüfung UNGEPRÜFT (fail-closed)" >&2
    exit 3
fi

exec replay-log --log "$LOG_DEV" --replay "$REPLAY_DEV" --find-next-fua --check fua
