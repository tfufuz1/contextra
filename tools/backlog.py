#!/usr/bin/env python3
"""Überblick über alle Backlogs (`D-194`).

Offene Arbeit steht je Crate in dessen `BACKLOG.md`, Übergreifendes in der Wurzel. Eine Kennung, die
in keinem Backlog mehr steht, gilt als erledigt; „Wartet auf“ wird danach aufgelöst.

Aufruf:
  python3 tools/backlog.py [crate] [--alle]     # ohne --alle nur, was jetzt beginnen kann

Die Regeln prüft K10 in `tools/checks/docs_consistency.py` über `check()`.
"""
from __future__ import annotations

import argparse
import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROW_RE = re.compile(r"^\| `(B-\d+[a-z]?)` \| (P[0-4]) \|")
ID_RE = re.compile(r"`(B-\d+[a-z]?)`")
RANGE_RE = re.compile(r"\*\*Neue Kennungen:\*\* `B-(\d+)` bis `B-(\d+)`")
EVIDENCE = {"Verifiziert", "Statisch geprüft", "Soll", "Ungeprüft"}
CRATE_GLOBS = ("crates/*/Cargo.toml", "tests/*/Cargo.toml", "benchmarks/*/Cargo.toml", "tools/storebench/Cargo.toml")


@dataclass
class Entry:
    ident: str
    prio: str
    task: str
    waits: list[str]
    evidence: str
    where: str


def files(root: Path) -> list[Path]:
    crates = [p.with_name("BACKLOG.md") for g in CRATE_GLOBS for p in sorted(root.glob(g))]
    return [p for p in [root / "BACKLOG.md", *crates] if p.exists()]


def load(root: Path) -> tuple[list[Entry], list[str]]:
    entries, errors = [], []
    for p in files(root):
        rel = p.relative_to(root).as_posix()
        for lineno, line in enumerate(p.read_text(encoding="utf-8").splitlines(), 1):
            m = ROW_RE.match(line)
            if not m:
                continue
            cells = [c.strip() for c in line.strip().strip("|").split(" | ")]
            if len(cells) != 6:
                errors.append(f"{rel}:{lineno}: {m.group(1)} hat {len(cells)} statt 6 Spalten")
                continue
            entries.append(Entry(m.group(1), m.group(2), cells[2], ID_RE.findall(cells[3]), cells[5], rel))
    return entries, errors


def cycle(entries: list[Entry]) -> list[str]:
    graph = {e.ident: e.waits for e in entries}
    done: set[str] = set()

    def visit(node: str, path: list[str]) -> list[str]:
        if node in path:
            return path[path.index(node):] + [node]
        if node in done or node not in graph:
            return []
        for nxt in graph[node]:
            if found := visit(nxt, path + [node]):
                return found
        done.add(node)
        return []

    for start in graph:
        if found := visit(start, []):
            return found
    return []


def check(root: Path) -> list[str]:
    entries, errors = load(root)
    for g in CRATE_GLOBS:
        for p in sorted(root.glob(g)):
            if not p.with_name("BACKLOG.md").exists():
                errors.append(f"{p.parent.relative_to(root).as_posix()}: BACKLOG.md fehlt")
    seen: dict[str, str] = {}
    for e in entries:
        if e.ident in seen:
            errors.append(f"{e.where}: {e.ident} steht auch in {seen[e.ident]}")
        seen[e.ident] = e.where
        if e.evidence not in EVIDENCE:
            errors.append(f"{e.where}: {e.ident} hat unbekannte Evidenz `{e.evidence}`")
    ranges: list[tuple[int, int, str]] = []
    for p in files(root):
        rel = p.relative_to(root).as_posix()
        if rel == "BACKLOG.md":
            continue
        m = RANGE_RE.search(p.read_text(encoding="utf-8"))
        if not m:
            errors.append(f"{rel}: Zeile „Neue Kennungen“ fehlt")
            continue
        lo, hi = int(m.group(1)), int(m.group(2))
        errors += [f"{rel}: Kennungsbereich überschneidet {o}" for a, b, o in ranges if lo <= b and a <= hi]
        ranges.append((lo, hi, rel))
        for e in entries:
            number = int(re.sub(r"\D", "", e.ident))
            if e.where == rel and number >= 100 and not lo <= number <= hi:
                errors.append(f"{rel}: {e.ident} liegt außerhalb von B-{lo}…B-{hi}")
    if found := cycle(entries):
        errors.append("Ringschluss in „Wartet auf“: " + " → ".join(found))
    return errors


def main() -> int:
    parser = argparse.ArgumentParser(description="Überblick über alle Backlogs.")
    parser.add_argument("crate", nargs="?", help="Verzeichnisname, z. B. contextra-store")
    parser.add_argument("--alle", action="store_true", help="auch wartende Einträge zeigen")
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parent.parent)
    args = parser.parse_args()

    entries, errors = load(args.root)
    for e in errors:
        print(e, file=sys.stderr)
    open_ids = {e.ident for e in entries}
    shown = 0
    for e in sorted(entries, key=lambda e: (e.prio, e.where)):
        place = Path(e.where).parent.name or "Wurzel"
        waiting = [w for w in e.waits if w in open_ids]
        if (args.crate and place != args.crate) or (waiting and not args.alle):
            continue
        state = "wartet auf " + ", ".join(waiting) if waiting else "frei"
        print(f"{e.prio}  {e.ident:<7} {place:<21} {state:<8}  {e.task[:110]}")
        shown += 1
    print(f"{shown} von {len(entries)} Einträgen")
    return 1 if errors else 0


if __name__ == "__main__":
    raise SystemExit(main())
