#!/usr/bin/env python3
"""Dokumentations-Konsistenzprüfung (Register Rev. 13, `D-106`, `D-107`, `D-117`).

Prüft ohne Netzwerk und ohne Abhängigkeiten außer der Standardbibliothek:

  K1  Jede referenzierte Kennung `D-`, `E-`, `W-`, `PA-` ist im Register definiert.
  K2  Jede in normativen Dokumenten genannte Datei (.md/.py/.sh/.toml/.yml) existiert
      oder steht in der Liste geplanter Dateien mit WP.
  K3  Jedes Crate, `tests/arch`, `tests/e2e`, `benchmarks/contextra-bench` hat eine
      `PLAN.md` mit den 15 Pflichtüberschriften in Reihenfolge.
  K4  SPEC §3.1 („Kanten HEAD“) stimmt mit den `Cargo.toml`-Kanten überein; die Spalte
      „Ist (`capabilities.toml`)“ im Diff-Dokument stimmt mit `capabilities.toml` überein.
  K5  Keine veralteten Namen (`AGENTS.md`, `TASKS.md`, `scripts/verify.sh`,
      `contextra-mvcc` als Crate) außerhalb von Hinweisen auf ihre Veraltung.
  K6  Jede Partnerzeile in `PLAN.md` §14 hat ein Gegenstück im Partner.
  K7  Keine offenen Formulierungen („TBD“, „später klären“, „noch offen“,
      „offene Frage“, „vorerst offen“) in normativen Abschnitten.
  K8  Sprachgate `D-101` (Minimalliste): keine Löschversprechen über die
      Garantiegrenze hinaus in Produkttexten.

Aufruf:
  python3 tools/docs_consistency.py [--root PFAD]
  python3 tools/docs_consistency.py --self-test

Exit 0 = grün, 1 = Befunde, 2 = Aufruffehler.
"""
from __future__ import annotations

import argparse
import re
import sys
import tempfile
from pathlib import Path

PLAN_HEADINGS = [
    "1. Kopf", "2. Zweck und Abgrenzung", "3. Ist-Stand", "4. Abhängigkeiten",
    "5. Zielarchitektur", "6. Datenformate und Persistenz", "7. Fehlerverhalten",
    "8. Invarianten und Garantiegrenzen", "9. Öffentliche API", "10. Umsetzungsschritte",
    "11. Teststrategie", "12. Gates und Messungen", "13. Risiken und Rückfall",
    "14. Offene Abhängigkeiten zu anderen Crates", "15. Änderungsprotokoll",
]

# Dateien, die geplant sind und noch fehlen dürfen (Datei -> WP).
GEPLANT = {
    "tools/check_wording.py": "F0.5",
}

# Kennungen aus fremden Namensräumen in historischen Registertexten (W-135); nicht definierbar.
FREMD_IDS = {"E-1", "E-7", "E-9", "E-10"}

# Zeilen, die das Fehlen einer Datei selbst feststellen, sind keine Verweise (K2).
FEHLT_OK = ("nicht vorhanden", "existiert nicht", "existieren nicht", "gelöscht")

STALE = [
    (re.compile(r"\bAGENTS\.md\b"), "AGENTS.md"),
    (re.compile(r"\bTASKS\.md\b"), "TASKS.md"),
    (re.compile(r"scripts/verify\.sh"), "scripts/verify.sh"),
    (re.compile(r"`contextra-mvcc`"), "contextra-mvcc"),
]
STALE_OK = ("veraltet", "existier", "gibt es nicht", "nicht mehr", "entfernt", "kein crate",
            "aufgegangen", "w-43", "w-75", "ersetzt", "entfällt", "gelöscht")

OPEN_PHRASES = ["TBD", "später klären", "noch offen", "offene Frage", "vorerst offen"]

# Minimalliste für K8 (D-101); die vollständige Liste gehört in tools/check_wording.py (F0.5).
WORDING = ["spurlos", "unwiderruflich gelöscht", "rechtssicher gelöscht", "DSGVO-konform gelöscht",
           "garantiert gelöscht", "endgültig vernichtet", "forensisch sicher"]

ID_RE = re.compile(r"`((?:D|E|W|PA)-\d+)`")
FILE_RE = re.compile(r"`((?:docs|tools|tests|crates|benchmarks|\.github)/[^`\s*{}<>…]+?\.(?:md|py|sh|toml|yml))`")
ROOT_FILE_RE = re.compile(r"`((?:CLAUDE|README|GLOSSAR|capabilities|Cargo|deny|clippy|rust-toolchain)\.(?:md|toml))`")


class Ctx:
    def __init__(self, root: Path):
        self.root = root
        self.errors: list[str] = []

    def err(self, check: str, where: str, msg: str) -> None:
        self.errors.append(f"[{check}] {where}: {msg}")

    def read(self, rel: str) -> str:
        p = self.root / rel
        return p.read_text(encoding="utf-8") if p.exists() else ""


def plan_targets(root: Path) -> list[str]:
    out = []
    crates = root / "crates"
    if crates.is_dir():
        for d in sorted(crates.iterdir()):
            if (d / "Cargo.toml").exists():
                out.append(f"crates/{d.name}")
    for extra in ("tests/arch", "tests/e2e", "benchmarks/contextra-bench"):
        if (root / extra / "Cargo.toml").exists():
            out.append(extra)
    return out


def normative_files(root: Path) -> list[str]:
    files = ["docs/SPEC.md", "CLAUDE.md", "README.md", "GLOSSAR.md", "tools/README.md",
             "tests/e2e/README.md", "docs/research/INDEX.md"]
    files += sorted(str(p.relative_to(root)) for p in (root / "docs/spec").glob("*.md"))
    files += sorted(str(p.relative_to(root)) for p in (root / "docs/entscheidungen").glob("0[6-9]-*.md"))
    files += sorted(str(p.relative_to(root)) for p in (root / "docs/entscheidungen").glob("1[0-9]-*.md"))
    files += ["docs/PRODUKTSPEZIFIKATION.md"]
    files += [f"{t}/PLAN.md" for t in plan_targets(root)]
    return [f for f in files if (root / f).exists()]


def history_line(line: str) -> bool:
    s = line.lstrip()
    return s.startswith("> **v4") or s.startswith("> **Verifikationsgrenze.**") or "Rev. 13:" in s


# ---------------------------------------------------------------- K1
def defined_ids(ctx: Ctx) -> set[str]:
    ids: set[str] = set()
    ent = ctx.root / "docs/entscheidungen"
    for p in sorted(ent.glob("*.md")):
        text = p.read_text(encoding="utf-8")
        ids.update(re.findall(r"^#+ (D-\d+)\b", text, re.M))
        ids.update(re.findall(r"^\| *`?((?:PA|W)-\d+)`?", text, re.M))
    errata = ctx.read("docs/entscheidungen/05-errata-pa-plan.md")
    m = re.search(r"^## 1e\.(.*?)^## 2\.", errata, re.S | re.M)
    if m:
        ids.update(re.findall(r"\b(E-\d+)\b", m.group(1)))
    return ids


def check_ids(ctx: Ctx) -> None:
    known = defined_ids(ctx)
    for rel in normative_files(ctx.root) + sorted(
            str(p.relative_to(ctx.root)) for p in (ctx.root / "docs/entscheidungen").glob("*.md")):
        for n, line in enumerate(ctx.read(rel).splitlines(), 1):
            for ref in ID_RE.findall(line):
                if ref not in known and ref not in FREMD_IDS:
                    ctx.err("K1", f"{rel}:{n}", f"Kennung {ref} ist im Register nicht definiert")


# ---------------------------------------------------------------- K2
def check_files(ctx: Ctx) -> None:
    for rel in normative_files(ctx.root):
        for n, line in enumerate(ctx.read(rel).splitlines(), 1):
            if history_line(line) or any(k in line for k in FEHLT_OK):
                continue
            for ref in FILE_RE.findall(line) + ROOT_FILE_RE.findall(line):
                if ref in GEPLANT or (ctx.root / ref).exists():
                    continue
                ctx.err("K2", f"{rel}:{n}", f"Datei {ref} existiert nicht")


# ---------------------------------------------------------------- K3
def plan_sections(text: str) -> dict[str, str]:
    parts = re.split(r"^## (.+)$", text, flags=re.M)
    return {parts[i].strip(): parts[i + 1] for i in range(1, len(parts) - 1, 2)}


def check_plans(ctx: Ctx) -> None:
    for t in plan_targets(ctx.root):
        rel = f"{t}/PLAN.md"
        text = ctx.read(rel)
        if not text:
            ctx.err("K3", rel, "PLAN.md fehlt")
            continue
        found = re.findall(r"^## (.+)$", text, re.M)
        if found != PLAN_HEADINGS:
            missing = [h for h in PLAN_HEADINGS if h not in found]
            ctx.err("K3", rel, f"Pflichtüberschriften fehlen oder falsche Reihenfolge: {missing or found}")


# ---------------------------------------------------------------- K4
def manifest_deps(path: Path) -> set[str]:
    if not path.exists():
        return set()
    deps: set[str] = set()
    section = ""
    for line in path.read_text(encoding="utf-8").splitlines():
        s = line.strip()
        if s.startswith("["):
            section = s
            continue
        if section != "[dependencies]":
            continue
        m = re.match(r"^(contextra(?:-[a-z0-9-]+)?)\s*=", s)
        if m:
            deps.add(m.group(1))
    return deps


def short(name: str) -> str:
    return name[len("contextra-"):] if name.startswith("contextra-") else name


def cell_names(cell: str) -> set[str]:
    out: set[str] = set()
    for tok in re.findall(r"`([a-z0-9-]+)`", cell):
        out.add(tok)
    return out


SPEC_PATH = {"tests/arch": "tests/arch", "tests/e2e": "tests/e2e", "contextra-bench": "benchmarks/contextra-bench"}


def check_spec_map(ctx: Ctx) -> None:
    spec = ctx.read("docs/spec/02-architektur-regeln.md")
    m = re.search(r"^### 3\.1 .*?\n(.*?)^### 3\.2", spec, re.S | re.M)
    if not m:
        ctx.err("K4", "docs/spec/02-architektur-regeln.md", "Abschnitt 3.1 nicht gefunden")
        return
    rows = [r for r in m.group(1).splitlines() if r.startswith("| `")]
    head = [h.strip() for h in m.group(1).splitlines()[[i for i, r in enumerate(m.group(1).splitlines()) if r.startswith("| Crate")][0]].strip("|").split("|")] if "| Crate" in m.group(1) else []
    for col in ("E", "C", "T", "M"):
        if col not in head:
            ctx.err("K4", "SPEC §3.1", f"Statusspalte {col} fehlt (D-107)")
    seen = set()
    for r in rows:
        cells = [c.strip() for c in r.strip().strip("|").split("|")]
        name = cells[0].strip("`")
        seen.add(name)
        path = SPEC_PATH.get(name, f"crates/{name}")
        actual = {short(d) for d in manifest_deps(ctx.root / path / "Cargo.toml")}
        claimed = {n for n in cell_names(cells[3]) if n != "opt"}
        if actual != claimed:
            ctx.err("K4", f"SPEC §3.1 {name}", f"Kanten HEAD {sorted(claimed)} ≠ Cargo.toml {sorted(actual)}")
    for t in plan_targets(ctx.root):
        n = t.split("/")[-1] if t.startswith("crates/") else ("contextra-bench" if "bench" in t else t)
        if n not in seen:
            ctx.err("K4", "SPEC §3.1", f"{t} fehlt in der Crate-Karte")
    # Diff-Dokument gegen capabilities.toml
    caps = ctx.read("capabilities.toml")
    cap_deps: dict[str, set[str]] = {}
    cur = None
    for line in caps.splitlines():
        mm = re.match(r"^\[crates\.([a-z0-9-]+)\]", line.strip())
        if mm:
            cur = mm.group(1)
            cap_deps[cur] = set()
            continue
        mm = re.match(r"^may_depend_on\s*=\s*\[(.*)\]", line.strip())
        if mm and cur:
            cap_deps[cur] = {short(x) for x in re.findall(r"['\"]([a-z0-9-]+)['\"]", mm.group(1))}
    diff = ctx.read("docs/entscheidungen/09-capabilities-diff.md")
    for line in diff.splitlines():
        if not line.startswith("| `") or "| Ist (`capabilities.toml`)" in line:
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) < 6:
            continue
        name = cells[0].split("`")[1]
        if name.startswith("tests/"):
            continue
        if name not in cap_deps:
            ctx.err("K4", f"09-capabilities-diff {name}", "Crate fehlt in capabilities.toml")
            continue
        claimed = {n for n in cell_names(cells[1])}
        if cap_deps[name] != claimed:
            ctx.err("K4", f"09-capabilities-diff {name}", f"Ist {sorted(claimed)} ≠ capabilities.toml {sorted(cap_deps[name])}")


# ---------------------------------------------------------------- K5
def check_stale(ctx: Ctx) -> None:
    for rel in normative_files(ctx.root):
        for n, line in enumerate(ctx.read(rel).splitlines(), 1):
            if history_line(line):
                continue
            low = line.lower()
            for rx, label in STALE:
                if rx.search(line) and not any(k in low for k in STALE_OK):
                    ctx.err("K5", f"{rel}:{n}", f"veralteter Name {label}")


# ---------------------------------------------------------------- K6
def check_edges(ctx: Ctx) -> None:
    names: dict[str, str] = {}
    partners: dict[str, set[str]] = {}
    for t in plan_targets(ctx.root):
        text = ctx.read(f"{t}/PLAN.md")
        m = re.search(r"^# PLAN `([^`]+)`", text, re.M)
        if not m:
            continue
        names[t] = m.group(1)
        sec = plan_sections(text).get("14. Offene Abhängigkeiten zu anderen Crates", "")
        partners[m.group(1)] = {r.split("`")[1] for r in sec.splitlines() if r.startswith("| `")}
    for a, ps in partners.items():
        for b in ps:
            if b not in partners:
                ctx.err("K6", f"PLAN {a}", f"Partner {b} hat keine PLAN.md")
            elif a not in partners[b]:
                ctx.err("K6", f"PLAN {a}", f"Gegenstück in PLAN {b} §14 fehlt")


# ---------------------------------------------------------------- K7
def check_open(ctx: Ctx) -> None:
    files = ["docs/SPEC.md"] + [f for f in normative_files(ctx.root)
                                if f.startswith("docs/spec/") or f.endswith("PLAN.md")
                                or f.startswith("docs/entscheidungen/06")]
    for rel in files:
        for n, line in enumerate(ctx.read(rel).splitlines(), 1):
            if history_line(line):
                continue
            for ph in OPEN_PHRASES:
                if ph.lower() in line.lower():
                    ctx.err("K7", f"{rel}:{n}", f"offene Formulierung „{ph}“")


# ---------------------------------------------------------------- K8
def check_wording(ctx: Ctx) -> None:
    files = ["README.md", "GLOSSAR.md"] + [f for f in normative_files(ctx.root)
                                          if f.startswith("docs/spec/") or f.endswith("PLAN.md")]
    for rel in files:
        for n, line in enumerate(ctx.read(rel).splitlines(), 1):
            for w in WORDING:
                if w.lower() in line.lower():
                    ctx.err("K8", f"{rel}:{n}", f"Löschversprechen „{w}“ (D-101)")


CHECKS = [check_ids, check_files, check_plans, check_spec_map, check_stale, check_edges, check_open, check_wording]


def run(root: Path) -> list[str]:
    ctx = Ctx(root)
    for c in CHECKS:
        c(ctx)
    return ctx.errors


# ---------------------------------------------------------------- Selbsttest
def _write(root: Path, rel: str, text: str) -> None:
    p = root / rel
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(text, encoding="utf-8")


def _plan(name: str, partner: str | None) -> str:
    body = [f"# PLAN `{name}`"]
    for h in PLAN_HEADINGS:
        body.append(f"## {h}\n")
        if h.startswith("14.") and partner:
            body.append(f"| Partner | x | y |\n| --- | --- | --- |\n| `{partner}` | a | b |\n")
    return "\n".join(body)


def _fixture(root: Path) -> None:
    _write(root, "docs/entscheidungen/05-errata-pa-plan.md",
           "## 1e. Errata\n**Erratum `E-1`**\n## 2. PA\n| PA-1 | x |\n| W-1 | y |\n")
    _write(root, "docs/entscheidungen/06-rev13-entscheidungen.md", "### D-1 Titel\nVerweis `D-1`, `E-1`, `PA-1`, `W-1`.\n")
    _write(root, "docs/entscheidungen/09-capabilities-diff.md",
           "| Crate | Ist (`capabilities.toml`) | b | c | d | e |\n| --- |\n| `contextra-a` | `types` | x | x | x | x |\n")
    _write(root, "capabilities.toml", "[crates.contextra-a]\nmay_depend_on = ['contextra-types']\n")
    _write(root, "docs/SPEC.md", "Siehe `docs/spec/02-architektur-regeln.md`.\n")
    _write(root, "docs/spec/02-architektur-regeln.md",
           "### 3.1 Karte\n| Crate | Ring | Zweck | Kanten HEAD | Ziel | Disp | E | C | T | M | WP |\n| --- |\n"
           "| `contextra-a` | 0 | z | `types` | – | d | ✔ | ✔ | ✔ | – | V0 |\n"
           "| `contextra-types` | 0 | z | – | – | d | ✔ | ✔ | ✔ | – | V0 |\n### 3.2 R\n")
    _write(root, "crates/contextra-a/Cargo.toml", "[dependencies]\ncontextra-types = { path = \"../t\" }\n")
    _write(root, "crates/contextra-types/Cargo.toml", "[dependencies]\n")
    _write(root, "crates/contextra-a/PLAN.md", _plan("contextra-a", "contextra-types"))
    _write(root, "crates/contextra-types/PLAN.md", _plan("contextra-types", "contextra-a"))
    _write(root, "README.md", "Ein Dokument wird entfernt.\n")


def self_test() -> int:
    failures = []
    with tempfile.TemporaryDirectory() as d:
        root = Path(d)
        _fixture(root)
        errs = run(root)
        if errs:
            failures.append(f"saubere Fixture meldet Befunde: {errs}")
        probes = {
            "K1": lambda r: _write(r, "docs/SPEC.md", "Verweis `D-999`.\n"),
            "K2": lambda r: _write(r, "docs/SPEC.md", "Siehe `docs/fehlt.md`.\n"),
            "K3": lambda r: _write(r, "crates/contextra-a/PLAN.md", "# PLAN `contextra-a`\n## 1. Kopf\n"),
            "K4": lambda r: _write(r, "crates/contextra-a/Cargo.toml", "[dependencies]\n"),
            "K5": lambda r: _write(r, "docs/SPEC.md", "Plan steht in `TASKS.md`.\n"),
            "K6": lambda r: _write(r, "crates/contextra-types/PLAN.md", _plan("contextra-types", None)),
            "K7": lambda r: _write(r, "docs/spec/03-x.md", "Wert: TBD\n"),
            "K8": lambda r: _write(r, "README.md", "Daten werden spurlos entfernt.\n"),
        }
        for check, mutate in probes.items():
            with tempfile.TemporaryDirectory() as d2:
                r2 = Path(d2)
                _fixture(r2)
                mutate(r2)
                errs = run(r2)
                if not any(e.startswith(f"[{check}]") for e in errs):
                    failures.append(f"{check}: Rot-Probe schlägt nicht an ({errs})")
    if failures:
        print("SELBSTTEST ROT")
        for f in failures:
            print("  " + f)
        return 1
    print(f"Selbsttest grün: saubere Fixture ohne Befund, {len(CHECKS)} Rot-Proben schlagen an.")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--root", type=Path, default=Path(__file__).resolve().parent.parent)
    ap.add_argument("--self-test", action="store_true")
    a = ap.parse_args()
    if a.self_test:
        return self_test()
    if not (a.root / "docs").is_dir():
        print(f"kein Repository unter {a.root}", file=sys.stderr)
        return 2
    errs = run(a.root)
    for e in errs:
        print(e)
    print(f"docs_consistency: {len(errs)} Befund(e)" if errs else "docs_consistency: grün")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main())
