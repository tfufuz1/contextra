#!/usr/bin/env python3
"""Einstiegspunkt für alle Entwicklerwerkzeuge von Contextra.

    python3 tools/ctx.py                      Übersicht aller Aktionen
    python3 tools/ctx.py doku                 kompletten Kontext nach docs/kontext/ schreiben
    python3 tools/ctx.py checks               alle schnellen Python-/Shell-Gates
    python3 tools/ctx.py <aktion> [args...]   Einzelaktion; args gehen unverändert ans Skript
    python3 tools/ctx.py <aktion> --help      Hilfe des jeweiligen Skripts

Jedes Skript bleibt auch direkt aufrufbar. Nur Standardbibliothek.
"""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

TOOLS = Path(__file__).resolve().parent
ROOT = TOOLS.parent

# Gruppe -> Aktion -> (Skript relativ zu tools/, Kurzbeschreibung)
AKTIONEN: dict[str, dict[str, tuple[str, str]]] = {
    "Orientieren und extrahieren": {
        "backlog": ("backlog.py", "offene Aufgaben, optional je Crate"),
        "kontext": ("extract/code_context.py", "Typen, Signaturen, Schnittstellen oder ganzer Code als Markdown"),
        "kopplung": ("extract/crate_coupling_report.py", "Kopplung zwischen Crates, Zyklen, API-Lecks"),
        "funktionen": ("extract/generate_function_inventory.py", "Inventar aller Funktionen (CSV + Markdown)"),
        "crate": ("extract/crate_inspector.py", "ein Crate im Detail"),
        "karte": ("extract/generate_workspace_map.py", "docs/WORKSPACE_MAP.md erzeugen (--check prüft)"),
    },
    "Auditieren": {
        "panics": ("audit/zero_panic_analyzer.py", "unwrap/expect/panic im Code finden"),
        "unsafe": ("audit/unsafe_boundary_auditor.py", "unsafe-Grenzen prüfen"),
        "unsafe-spur": ("audit/unsafe_boundary_tracer.py", "unsafe-Verwendungen nachverfolgen"),
        "muster": ("audit/pattern_diagnostic.py", "problematische Codemuster"),
        "toter-code": ("audit/dead_code_pruner.py", "Kandidaten für toten Code"),
        "toter-code-probe": ("audit/dead_code_microprobe.py", "einzelne Symbole auf Verwendung prüfen"),
        "ringe": ("audit/dependency_rings.py", "Abhängigkeiten gegen die Ringe"),
        "budget": ("audit/dependency_budget.py", "Abhängigkeitsbudget"),
    },
    "Messen": {
        "bench": ("bench/bench_all.py", "alle Messungen in einem Lauf"),
        "bench-audit": ("bench/full_audit.py", "Messung und Audit zusammen"),
        "bench-micro": ("bench/bench_micro.py", "Mikrobenchmarks"),
        "bench-scale": ("bench/bench_scale.py", "Skalierungsmessung"),
        "bench-compare": ("bench/bench_compare.py", "zwei Läufe vergleichen"),
        "bench-verify": ("bench/bench_verify.py", "Messergebnisse verifizieren"),
        "bench-doctor": ("bench/bench_doctor.py", "Messumgebung prüfen"),
        "bench-nacht": ("bench/bench_overnight.py", "langer Lauf über Nacht"),
    },
    "Gates (einzeln)": {
        "check-doku": ("checks/docs_consistency.py", "Doku-Konsistenz"),
        "check-loeschen": ("checks/erasure_gates.py", "Lösch-Gates"),
        "check-faults": ("checks/check_no_global_faults.py", "keine globalen Fault-Schalter"),
        "check-bench": ("checks/bench_inventory_gate.py", "Benchmark-Inventar"),
        "check-git": ("checks/check_git_hygiene.sh", "keine Schlüssel oder tmp-Dateien im Index"),
        "check-release": ("checks/check_release_without_fault_code.sh", "kein Fault-Code im Release (baut mit Cargo)"),
    },
}

CHECKS: list[list[str]] = [
    ["check-loeschen"],
    ["check-faults"],
    ["check-bench", "--self-test"],
    ["check-doku"],
    ["karte", "--check"],
    ["check-git"],
]

KONTEXT_DIR = "docs/kontext"
DOKU: list[list[str]] = [
    ["karte"],
    ["kontext", "--ebene", "api", "--out", f"{KONTEXT_DIR}/gesamt.api.md"],
    ["kontext", "--ebene", "signaturen", "--out", f"{KONTEXT_DIR}/gesamt.signaturen.md"],
    ["kontext", "--ebene", "voll", "--tests", "--out", f"{KONTEXT_DIR}/gesamt.voll.md"],
    ["kopplung", "--mermaid", "--out", f"{KONTEXT_DIR}/kopplung.md"],
    ["funktionen", "--out-md", f"{KONTEXT_DIR}/funktionen.md", "--out-csv", f"{KONTEXT_DIR}/funktionen.csv"],
]


def befehl(aktion: str, args: list[str]) -> list[str] | None:
    for gruppe in AKTIONEN.values():
        if aktion in gruppe:
            pfad = TOOLS / gruppe[aktion][0]
            start = ["bash"] if pfad.suffix == ".sh" else [sys.executable, "-B"]
            return [*start, str(pfad), *args]
    return None


def folge(schritte: list[list[str]]) -> int:
    """Führt alle Schritte aus, auch nach einem Fehler, und nennt am Ende die roten."""
    rot = []
    for schritt in schritte:
        name = " ".join(schritt)
        print(f"\n── {name}", flush=True)
        cmd = befehl(schritt[0], schritt[1:])
        if cmd is None or subprocess.call(cmd, cwd=ROOT) != 0:
            rot.append(name)
    print(f"\n{len(schritte) - len(rot)}/{len(schritte)} Schritte erfolgreich")
    for name in rot:
        print(f"  FEHLER: {name}")
    return 1 if rot else 0


def uebersicht() -> None:
    print(__doc__)
    for titel, gruppe in AKTIONEN.items():
        print(f"{titel}:")
        for name, (_, text) in gruppe.items():
            print(f"  {name:<18} {text}")
        print()


def main(argv: list[str] | None = None) -> int:
    argv = sys.argv[1:] if argv is None else argv
    if not argv or argv[0] in ("-h", "--help", "hilfe"):
        uebersicht()
        return 0
    aktion, rest = argv[0], argv[1:]
    if aktion == "doku":
        return folge(DOKU)
    if aktion == "checks":
        return folge(CHECKS)
    cmd = befehl(aktion, rest)
    if cmd is None:
        print(f"Unbekannte Aktion: {aktion}. `python3 tools/ctx.py` zeigt alle.", file=sys.stderr)
        return 2
    return subprocess.call(cmd, cwd=ROOT)


if __name__ == "__main__":
    sys.exit(main())
