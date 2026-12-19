#!/usr/bin/env python3
"""B-528: LazyFS-Absturz-Läufer (≥ 300 Zyklen, ≥ 3.500 quittierte Writes).

Prüft, dass jede Quittung aus dem externen AckLog nach dem Neustart auffindbar ist.
Fail-closed: bricht ab, wenn `lazyfs` fehlt oder das Datenverzeichnis auf tmpfs/ramfs liegt.
"""
from __future__ import annotations

import argparse
import shutil
import subprocess
import sys
from pathlib import Path

MIN_CYCLES = 300
MIN_ACKED_WRITES = 3500


def fs_type_for(path: Path) -> str:
    out = subprocess.check_output(["df", "-T", str(path)], text=True)
    lines = out.strip().splitlines()
    if len(lines) < 2:
        return ""
    return lines[1].split()[1]


def verify_acks(acked: set[int], recovered: set[int]) -> list[int]:
    """Gibt alle quittierten IDs zurück, die nach Neustart fehlen (leer = bestanden)."""
    return sorted(acked - recovered)


def self_test() -> int:
    # Positivkontrolle (R-12): eine künstlich verschluckte Quittung muss gefunden werden.
    acked = set(range(MIN_ACKED_WRITES))
    recovered_ok = set(acked)
    assert verify_acks(acked, recovered_ok) == [], "vollständige Wiederherstellung muss bestehen"
    recovered_lost = set(acked)
    recovered_lost.remove(1337)
    missing = verify_acks(acked, recovered_lost)
    assert missing == [1337], f"Positivkontrolle fehlgeschlagen: {missing}"
    print(f"lazyfs_runner self-test OK (min_cycles={MIN_CYCLES}, min_acks={MIN_ACKED_WRITES})")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser(description="LazyFS-Absturz-Läufer (B-528)")
    ap.add_argument("--self-test", action="store_true")
    ap.add_argument("--data-dir", type=Path)
    ap.add_argument("--cycles", type=int, default=MIN_CYCLES)
    ap.add_argument("--min-acks", type=int, default=MIN_ACKED_WRITES)
    args = ap.parse_args()

    if args.self_test:
        return self_test()

    if args.cycles < MIN_CYCLES or args.min_acks < MIN_ACKED_WRITES:
        print(
            f"FEHLER: mindestens {MIN_CYCLES} Zyklen und {MIN_ACKED_WRITES} Quittungen Pflicht",
            file=sys.stderr,
        )
        return 2

    if args.data_dir is None:
        print("FEHLER: --data-dir ist Pflicht", file=sys.stderr)
        return 2

    fst = fs_type_for(args.data_dir)
    if fst in {"tmpfs", "ramfs"}:
        print(
            f"FEHLER: '{args.data_dir}' liegt auf {fst} (kein echtes fsync, B-528/B-1071)",
            file=sys.stderr,
        )
        return 1

    if shutil.which("lazyfs") is None:
        print(
            "FEHLER: lazyfs ist nicht installiert; Lauf UNGEPRÜFT (fail-closed)",
            file=sys.stderr,
        )
        return 3

    print("FEHLER: Mount-Integration noch nicht mit echtem LazyFS verifiziert", file=sys.stderr)
    return 3


if __name__ == "__main__":
    raise SystemExit(main())
