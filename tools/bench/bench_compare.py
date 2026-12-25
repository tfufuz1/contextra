#!/usr/bin/env python3
"""
bench_compare.py - Regressions-Gate und Evidenz-Dashboard fuer Contextra.

Vergleicht zwei Benchmark-Ergebnisverzeichnisse (3xMAD + Telemetrie-Check) oder
erstellt eine kompakte Uebersicht ueber alle gesicherten Evidenzlaeufe.
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from bench_lib import compare_bench_runs, write_atomic  # noqa: E402


def build_overview(evidence_dir: Path) -> tuple[str, list[dict]]:
    rows: list[dict] = []
    if evidence_dir.is_dir():
        for d in sorted(evidence_dir.iterdir()):
            if not d.is_dir():
                continue
            rj = d / "results.json"
            if not rj.is_file():
                continue
            try:
                data = json.loads(rj.read_text(encoding="utf-8"))
            except (OSError, ValueError):
                continue
            meta = data.get("meta", {})
            steps = data.get("steps", [])
            counts = {"PASS": 0, "FAIL": 0, "SKIPPED": 0, "ABGEBROCHEN": 0, "OTHER": 0}
            qualities = {"CLEAN": 0, "UNGEPRUEFT": 0, "DEGRADED": 0, "INVALID": 0}
            for s in steps:
                st = s.get("status", "OTHER")
                if st in counts:
                    counts[st] += 1
                else:
                    counts["OTHER"] += 1
                q = s.get("quality") or ""
                if q in qualities:
                    qualities[q] += 1
            rows.append(
                {
                    "run": d.name,
                    "commit": meta.get("commit", "?"),
                    "profil": meta.get("profil", "?"),
                    "duration_min": meta.get("duration_min", "?"),
                    "pass": counts["PASS"],
                    "fail": counts["FAIL"],
                    "skipped": counts["SKIPPED"],
                    "aborted": counts["ABGEBROCHEN"],
                    "clean": qualities["CLEAN"],
                    "ungeprueft": qualities["UNGEPRUEFT"],
                    "degraded": qualities["DEGRADED"],
                    "invalid": qualities["INVALID"],
                }
            )

    lines = [
        "# Evidenz-Uebersicht",
        "",
        f"Verzeichnis: `{evidence_dir}` ({len(rows)} Laeufe mit `results.json`)",
        "",
        "| Lauf | Commit | Profil | Min | PASS | FAIL | SKIP | ABBR | CLEAN | UNGEPR | DEGR | INV |",
        "|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|",
    ]
    for r in rows:
        lines.append(
            f"| `{r['run']}` | `{r['commit']}` | {r['profil']} | {r['duration_min']} | "
            f"{r['pass']} | {r['fail']} | {r['skipped']} | {r['aborted']} | "
            f"{r['clean']} | {r['ungeprueft']} | {r['degraded']} | {r['invalid']} |"
        )
    return "\n".join(lines) + "\n", rows


def main() -> int:
    ap = argparse.ArgumentParser(description="Regressionsvergleich & Evidenz-Dashboard")
    ap.add_argument("--compare", nargs=2, metavar=("DIR_A", "DIR_B"), help="Zwei Ergebnisverzeichnisse vergleichen")
    ap.add_argument("--overview", metavar="EVIDENCE_DIR", help="Alle Laeufe in evidence/ zusammenfassen")
    ap.add_argument("--out", help="Optionaler Ausgabepfad (.md)")
    ap.add_argument("--json", action="store_true", help="JSON-Ausgabe")
    args = ap.parse_args()

    if not args.compare and not args.overview:
        ap.error("Bitte --compare DIR_A DIR_B oder --overview EVIDENCE_DIR angeben")

    if args.compare:
        dir_a, dir_b = Path(args.compare[0]).resolve(), Path(args.compare[1]).resolve()
        out_md = Path(args.out).resolve() if args.out else None
        rc, text, summary = compare_bench_runs(dir_a, dir_b, out_md=out_md)
        if args.json:
            print(json.dumps(summary, indent=2, ensure_ascii=False))
        else:
            print(text, end="")
        return rc

    ev_dir = Path(args.overview).resolve()
    md_text, rows = build_overview(ev_dir)
    if args.json:
        out_txt = json.dumps(rows, indent=2, ensure_ascii=False) + "\n"
    else:
        out_txt = md_text
    print(out_txt, end="")
    if args.out:
        write_atomic(Path(args.out), out_txt)
    return 0


if __name__ == "__main__":
    sys.exit(main())
