#!/usr/bin/env python3
"""Dokumentations-Konsistenzprüfung (3-Schichten-Doku, Rev. 16, `D-101`, `D-119`, `D-179`).

Prüft ohne Netzwerk und ohne Abhängigkeiten außer der Standardbibliothek:

  K1  Jede referenzierte Kennung `D-`, `E-`, `W-`, `PA-` in aktiven Dokumenten ist im
      Entscheidungsregister (`docs/entscheidungen/*.md`) definiert, d. h. sie steht dort in
      einer Überschrift oder der ersten Tabellenspalte; bloße Erwähnung genügt nicht (`D-181`).
  K2  Jede in aktiven Dokumenten genannte Datei (.md/.py/.sh/.toml/.yml) existiert.
  K3  `docs/WORKSPACE_MAP.md` ist exakt synchron mit `cargo metadata` und `capabilities.toml`.
  K4  Keine veralteten Namen (`AGENTS.md`, `TASKS.md`, `scripts/verify.sh`,
      `contextra-mvcc`, `docs/PRODUKTSPEZIFIKATION.md`) außerhalb von Veraltungshinweisen.
  K5  Keine unarchivierten `PLAN.md`-, `HANDOFF.md`-, `UEBERGABE.md`-Dateien außerhalb
      `docs/archiv/` und keine eingecheckten generierten Schnittstellen-/Coupling-Berichte
      unter `docs/` (`D-119`, `D-179`).
  K6  Keine offenen Formulierungen (`TBD`, `später klären`, `noch offen`, `offene Frage`,
      `vorerst offen`) in `docs/SPEC.md`.
  K7  Sprachgate `D-101`: keine unzulässigen Löschversprechen in aktiven Produkttexten.
  K8  `STORE_FORMAT` in aktiven Dokumenten stimmt mit dem Code überein.
  K9  Crate-README, Crate-API, `GLOSSAR.md`, `tools/README.md` und `.claude/**/*.md` verweisen nicht
      auf abgeschaffte Steuerdateien (`PLAN.md`, `TASKS.md`, `AGENTS.md`, `STATUS.md`,
      `docs/fehlerinventar.md`, `docs/spec/`). Ausgenommen sind als veraltet markierte Dateien.
  K10 Backlogs (`D-194`): jedes Crate hat eine `BACKLOG.md`, jede Kennung steht genau einmal und im
      Bereich ihres Crates, „Wartet auf“ bildet keinen Ring.

Aufruf:
  python3 tools/checks/docs_consistency.py [--root PFAD]
  python3 tools/checks/docs_consistency.py --self-test

Exit 0 = grün, 1 = Befunde, 2 = Aufruffehler.
"""
from __future__ import annotations

import argparse
import re
import sys
import tempfile
from pathlib import Path

_TOOLS = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(_TOOLS), str(_TOOLS / "extract")]
import backlog  # noqa: E402
import generate_workspace_map  # noqa: E402

ACTIVE_DOCS = [
    "docs/SPEC.md",
    "docs/ENTSCHEIDUNGEN.md",
    "docs/WORKSPACE_MAP.md",
    "BACKLOG.md",
    "CLAUDE.md",
    "README.md",
]

FREMD_IDS = {"E-1", "E-7", "E-9", "E-10"}
FEHLT_OK = ("nicht vorhanden", "existiert nicht", "existieren nicht", "gelöscht", "entfernt")

STALE = [
    (re.compile(r"\bAGENTS\.md\b"), "AGENTS.md"),
    (re.compile(r"\bTASKS\.md\b"), "TASKS.md"),
    (re.compile(r"scripts/verify\.sh"), "scripts/verify.sh"),
    (re.compile(r"`contextra-mvcc`"), "contextra-mvcc"),
    (re.compile(r"docs/PRODUKTSPEZIFIKATION\.md"), "docs/PRODUKTSPEZIFIKATION.md"),
]
STALE_OK = (
    "veraltet", "existiert nicht", "gibt es nicht", "nicht mehr", "entfernt",
    "kein crate", "aufgegangen", "ersetzt", "entfällt", "gelöscht", "nicht neu angelegt",
)

OPEN_PHRASES = ["TBD", "später klären", "noch offen", "offene Frage", "vorerst offen"]

WORDING = [
    "spurlos", "unwiderruflich gelöscht", "rechtssicher gelöscht",
    "DSGVO-konform gelöscht", "garantiert gelöscht", "endgültig vernichtet",
    "forensisch sicher",
]
WORDING_OK = ("keine versprechen wie", "verboten", "nicht erfasst", "nicht zugesagt", "keine zusagen")

RETIRED_RE = re.compile(r"\b(?:PLAN|TASKS|AGENTS|STATUS)\.md\b|fehlerinventar|docs/spec/|PRODUKTSPEZIFIKATION")
RETIRED_GLOBS = (
    "crates/*/README.md", "crates/*/API.md", "GLOSSAR.md", "tools/README.md", ".claude/**/*.md",
)
OUTDATED_MARK = "> **Veraltet (Stand "

ID_RE = re.compile(r"`((?:D|E|W|PA)-\d+)`")
FILE_RE = re.compile(r"`((?:docs|tools|tests|crates|benchmarks|\.github)/[^`\s*{}<>…]+?\.(?:md|py|sh|toml|yml))`")
ROOT_FILE_RE = re.compile(r"`((?:CLAUDE|README|BACKLOG|GLOSSAR|capabilities|Cargo|deny|clippy|rust-toolchain)\.(?:md|toml))`")


class Ctx:
    def __init__(self, root: Path):
        self.root = root
        self.errors: list[str] = []

    def err(self, check: str, where: str, msg: str) -> None:
        self.errors.append(f"[{check}] {where}: {msg}")

    def read(self, rel: str) -> str:
        p = self.root / rel
        return p.read_text(encoding="utf-8") if p.exists() else ""


def active_files(root: Path) -> list[str]:
    entscheidungen = sorted((root / "docs/entscheidungen").glob("*.md"))
    return [f for f in ACTIVE_DOCS if (root / f).exists()] + [
        p.relative_to(root).as_posix() for p in entscheidungen + backlog.files(root)[1:]
    ]


def defined_ids(ctx: Ctx) -> set[str]:
    ids: set[str] = set()
    ent = ctx.root / "docs/entscheidungen"
    if not ent.is_dir():
        return ids
    for p in sorted(ent.glob("*.md")):
        for line in p.read_text(encoding="utf-8").splitlines():
            for m in re.finditer(r"^(?:#+\s+|\|\s*)`?((?:D|E|W|PA)-\d+)", line):
                ids.add(m.group(1))
    return ids


def check_k1_ids(ctx: Ctx) -> None:
    defined = defined_ids(ctx) | FREMD_IDS
    for rel in active_files(ctx.root):
        for lineno, line in enumerate(ctx.read(rel).splitlines(), 1):
            for m in ID_RE.finditer(line):
                ident = m.group(1)
                if ident not in defined:
                    ctx.err("K1", f"{rel}:{lineno}", f"Kennung {ident} ist im Register nicht definiert")


def check_k2_files(ctx: Ctx) -> None:
    for rel in active_files(ctx.root):
        for lineno, line in enumerate(ctx.read(rel).splitlines(), 1):
            low = line.lower()
            if any(ok in low for ok in FEHLT_OK):
                continue
            for rx in (FILE_RE, ROOT_FILE_RE):
                for m in rx.finditer(line):
                    ref = m.group(1)
                    if not (ctx.root / ref).exists():
                        ctx.err("K2", f"{rel}:{lineno}", f"Datei {ref} existiert nicht")


def check_k3_workspace_map(ctx: Ctx, skip_cargo: bool = False) -> None:
    target = ctx.root / "docs/WORKSPACE_MAP.md"
    if not target.exists():
        ctx.err("K3", "docs/WORKSPACE_MAP.md", "Datei fehlt (erzeugen mit tools/extract/generate_workspace_map.py)")
        return
    if skip_cargo:
        return
    expected = generate_workspace_map.render(ctx.root)
    if target.read_text(encoding="utf-8") != expected:
        ctx.err("K3", "docs/WORKSPACE_MAP.md", "veraltet gegenüber cargo metadata / capabilities.toml")


def check_k4_stale(ctx: Ctx) -> None:
    for rel in active_files(ctx.root):
        for lineno, line in enumerate(ctx.read(rel).splitlines(), 1):
            low = line.lower()
            if any(ok in low for ok in STALE_OK):
                continue
            for rx, label in STALE:
                if rx.search(line):
                    ctx.err("K4", f"{rel}:{lineno}", f"Veralteter Verweis `{label}`")


def check_k5_no_legacy_artifacts(ctx: Ctx) -> None:
    for pattern in ("PLAN.md", "HANDOFF.md", "UEBERGABE.md"):
        for p in sorted(ctx.root.rglob(pattern)):
            rel = p.relative_to(ctx.root)
            if rel.parts[0] in (".git", "target"):
                continue
            if len(rel.parts) >= 2 and rel.parts[0] == "docs" and rel.parts[1] == "archiv":
                continue
            ctx.err("K5", str(rel), "Unarchivierte Plan-/Handoff-Datei (gehört nach docs/archiv/ oder entfernen)")
    docs_dir = ctx.root / "docs"
    if docs_dir.is_dir():
        for p in docs_dir.glob("CONTEXTRA_INTERFACE_SPECIFICATION_*.md"):
            ctx.err("K5", str(p.relative_to(ctx.root)), "Generierter Bericht in docs/ eingecheckt (D-119: nach target/reports/)")
        coupling = docs_dir / "crate-coupling-report.md"
        if coupling.exists():
            ctx.err("K5", "docs/crate-coupling-report.md", "Generierter Bericht in docs/ eingecheckt (D-119: nach target/reports/)")


def check_k6_open_phrases(ctx: Ctx) -> None:
    rel = "docs/SPEC.md"
    if not (ctx.root / rel).exists():
        return
    for lineno, line in enumerate(ctx.read(rel).splitlines(), 1):
        for phrase in OPEN_PHRASES:
            if phrase.lower() in line.lower():
                ctx.err("K6", f"{rel}:{lineno}", f"Offene Formulierung `{phrase}` in SPEC")


def check_k7_wording(ctx: Ctx) -> None:
    for rel in active_files(ctx.root):
        for lineno, line in enumerate(ctx.read(rel).splitlines(), 1):
            low = line.lower()
            if any(ok in low for ok in WORDING_OK):
                continue
            for w in WORDING:
                if w.lower() in low:
                    ctx.err("K7", f"{rel}:{lineno}", f"Unzulässiges Löschversprechen `{w}` (D-101)")


def check_k8_store_format(ctx: Ctx) -> None:
    core_rs = ctx.root / "crates/contextra-store/src/manifest/core.rs"
    if not core_rs.exists():
        return
    m_const = re.search(r"pub\s+const\s+STORE_FORMAT:\s*u32\s*=\s*(\d+)", core_rs.read_text(encoding="utf-8"))
    if not m_const:
        ctx.err("K8", "crates/contextra-store/src/manifest/core.rs", "STORE_FORMAT-Konstante nicht gefunden")
        return
    expected = m_const.group(1)
    for rel in active_files(ctx.root):
        if rel.endswith("BACKLOG.md") or rel == "docs/ENTSCHEIDUNGEN.md" or rel.startswith("docs/entscheidungen/"):
            continue
        for lineno, line in enumerate(ctx.read(rel).splitlines(), 1):
            for m in re.finditer(r"\bSTORE_FORMAT\s*=\s*(\d+)", line):
                if m.group(1) != expected:
                    ctx.err("K8", f"{rel}:{lineno}", f"STORE_FORMAT = {m.group(1)} weicht von Code ({expected}) ab")


def check_k9_retired_refs(ctx: Ctx) -> None:
    for pattern in RETIRED_GLOBS:
        for p in sorted(ctx.root.glob(pattern)):
            text = p.read_text(encoding="utf-8")
            if OUTDATED_MARK in text:
                continue
            rel = p.relative_to(ctx.root).as_posix()
            for lineno, line in enumerate(text.splitlines(), 1):
                if m := RETIRED_RE.search(line):
                    ctx.err("K9", f"{rel}:{lineno}", f"Verweis auf abgeschaffte Datei `{m.group(0)}`")


# K11: Kanonische Verträge des Zielkerns (`SPEC` §5.9, `D-209`).
# Jede Zeile, die eine abgelöste Form nennt, schickt folgende Agenten in die
# falsche Richtung. Ausnahme ist eine Zeile, die die Ablösung selbst beschreibt
# (erkennbar an `D-209` oder einem Verweis auf den abgelösten Zustand).
VERTRAG_ABGELOEST: tuple[tuple[str, str, str], ...] = (
    (r"\bGROUP_WINDOW_MS\b", "GROUP_WINDOW_US_MAX", "Fenster in Mikrosekunden (250), nicht 500 ms"),
    (r"\bRELOCATE_DEAD_RATIO\b(?!_BPS)", "RELOCATE_DEAD_RATIO_BPS", "ganzzahlige Basispunkte statt f64 (D-185)"),
    (r"`seg-(?:\*|\{id|<id>)[^`]*\.cseg`", "log-<id>.cseg / idx-<id>.cseg", "zwei Präfixe trennen Wahrheit von Cache ohne Dateiöffnung"),
    (r"ExpectedVersion::\{[^}]*Exactly\(u64\)", "Exactly(KeyVersion)", "KeyVersion(NonZeroU64) statt nacktem u64"),
    # Prosa-Form derselben Werte: Ein Konstantenname allein genuegt nicht, weil
    # SPEC die Werte auch ausgeschrieben fuehrt (dort stand 500 ms bis D-209).
    (r"500\s*ms[^.]{0,40}(?:gesammelt|Sammeln)|(?:gesammelt|Sammeln)[^.]{0,40}500\s*ms",
     "250 Mikrosekunden", "ausgeschriebenes Sammelfenster muss der Konstante folgen"),
    (r"(?:Anteil toter Bytes|tote[rn]? Bytes)[^.]{0,30}\b0[.,]5\b",
     "5_000 Basispunkte", "ausgeschriebene Umlagerungsschwelle muss ganzzahlig sein"),
)
VERTRAG_AUSNAHME = ("D-209", "abgelöst", "abgeloest", "vorher", "früher", "frueher", "CTX-07", "Entwurf")


def check_k11_vertraege(ctx: Ctx) -> None:
    for rel in active_files(ctx.root):
        for lineno, line in enumerate(ctx.read(rel).splitlines(), 1):
            if any(ok in line for ok in VERTRAG_AUSNAHME):
                continue
            for pattern, soll, grund in VERTRAG_ABGELOEST:
                if re.search(pattern, line):
                    ctx.err(
                        "K11",
                        f"{rel}:{lineno}",
                        f"Abgelöste Vertragsform; kanonisch ist `{soll}` ({grund}, SPEC 5.9)",
                    )


def check_k12_claims(ctx: Ctx) -> None:
    """K12: Claims-as-Code (`WP-J`) — Register, Store-Status-Satz und Kennzahlen in README.md."""
    claims_rel = "docs/CLAIMS.md"
    claims_path = ctx.root / claims_rel
    if not claims_path.exists():
        ctx.err("K12", claims_rel, "Claims-Register docs/CLAIMS.md fehlt")
        return

    claim_ids: set[str] = set()
    row_re = re.compile(r"^\|\s*`(C-\d+)`\s*\|[^|]+\|[^|]+\|\s*([VSHU])\s*\|")
    for line in claims_path.read_text(encoding="utf-8").splitlines():
        if m := row_re.match(line):
            claim_ids.add(m.group(1))
    if not claim_ids:
        ctx.err("K12", claims_rel, "Keine gültigen Claim-Zeilen (`C-<n>` mit Klasse V/S/H/U) gefunden")

    status_phrases = ("Format 8", "Prozessabsturz", "Fehlerinjektion", "Stromausfall-Festigkeit", "B-539")
    status_targets = (
        "README.md",
        "crates/contextra-store/README.md",
        "docs/entscheidungen/D-207-store-kern.md",
    )
    for rel in status_targets:
        p = ctx.root / rel
        if not p.exists():
            continue
        text = p.read_text(encoding="utf-8")
        missing = [ph for ph in status_phrases if ph not in text]
        if missing:
            ctx.err("K12", rel, f"Store-Status-Satz unvollständig (fehlt: {', '.join(missing)})")

    readme_path = ctx.root / "README.md"
    if readme_path.exists():
        metric_re = re.compile(r"\b\d[\d.,]*\s*(?:MiB|ms|Docs/s|LOC)\b")
        claim_ref_re = re.compile(r"\b(C-\d+)\b")
        in_code = False
        for lineno, line in enumerate(readme_path.read_text(encoding="utf-8").splitlines(), 1):
            if line.strip().startswith("```"):
                in_code = not in_code
                continue
            if in_code or "STORE_FORMAT = 8" in line:
                continue
            if metric_re.search(line):
                refs = claim_ref_re.findall(line)
                valid_refs = [r for r in refs if r in claim_ids]
                if not valid_refs:
                    ctx.err("K12", f"README.md:{lineno}", "Leistungs-/Größenkennzahl ohne gültige Claim-ID (C-<n>)")


def run_all(root: Path, skip_cargo: bool = False) -> list[str]:
    ctx = Ctx(root)
    check_k1_ids(ctx)
    check_k2_files(ctx)
    check_k3_workspace_map(ctx, skip_cargo=skip_cargo)
    check_k4_stale(ctx)
    check_k5_no_legacy_artifacts(ctx)
    check_k6_open_phrases(ctx)
    check_k7_wording(ctx)
    check_k8_store_format(ctx)
    check_k9_retired_refs(ctx)
    check_k11_vertraege(ctx)
    check_k12_claims(ctx)
    for msg in backlog.check(root):
        ctx.err("K10", "Backlog", msg)
    return ctx.errors


def self_test() -> int:
    status_satz = (
        "Der Store-Kern (Format 8) ist gegen Prozessabsturz und Fehlerinjektion geprüft; "
        "Stromausfall-Festigkeit auf Blockgeräten und Dauerhaftigkeit bei 100.000 Dokumenten "
        "sind noch nicht nachgewiesen (Abnahme `B-539`)."
    )

    def make_clean(base: Path) -> None:
        (base / "docs/entscheidungen").mkdir(parents=True)
        (base / "docs/entscheidungen/01.md").write_text("### D-01 Test\n", encoding="utf-8")
        (base / "docs/entscheidungen/D-207-store-kern.md").write_text(
            f"# D-207\n{status_satz}\n", encoding="utf-8"
        )
        (base / "docs/CLAIMS.md").write_text(
            "| Claim-ID | Aussage | Evidenz-ID | Klasse | Ablaufdatum |\n"
            "| --- | --- | --- | --- | --- |\n"
            "| `C-01` | Store-Status | `B-539` | V | 2027-03-05 |\n",
            encoding="utf-8",
        )
        (base / "docs/SPEC.md").write_text("# SPEC\nSiehe `D-01` und `BACKLOG.md`.\n", encoding="utf-8")
        (base / "docs/ENTSCHEIDUNGEN.md").write_text("# Register\n", encoding="utf-8")
        (base / "docs/WORKSPACE_MAP.md").write_text("# Map\n", encoding="utf-8")
        (base / "BACKLOG.md").write_text("# Backlog\n", encoding="utf-8")
        (base / "CLAUDE.md").write_text("# CLAUDE\n", encoding="utf-8")
        (base / "README.md").write_text(f"# README\n{status_satz}\n", encoding="utf-8")
        (base / "crates/contextra-store/src/manifest").mkdir(parents=True)
        (base / "crates/contextra-store/README.md").write_text(f"# Store\n{status_satz}\n", encoding="utf-8")
        (base / "crates/contextra-store/src/manifest/core.rs").write_text(
            "pub const STORE_FORMAT: u32 = 8;\n", encoding="utf-8"
        )

    def row(ident: str, waits: str = "—") -> str:
        return f"| `{ident}` | P1 | Aufgabe | {waits} | — | Soll |\n"

    with tempfile.TemporaryDirectory() as td:
        clean = Path(td) / "clean"
        make_clean(clean)
        errs = run_all(clean, skip_cargo=True)
        if errs:
            print("Selbsttest FEHLER: saubere Fixture hat Befunde:", errs, file=sys.stderr)
            return 1

        probes = [
            ("K1", lambda r: (r / "docs/SPEC.md").write_text("Unbekannt `D-999`.\n", encoding="utf-8")),
            ("K1", lambda r: (r / "docs/entscheidungen/02.md").write_text(
                "### D-02 Test\nNur erwähnt: `D-998`.\n", encoding="utf-8")),
            ("K2", lambda r: (r / "docs/SPEC.md").write_text("Siehe `docs/FEHLT.md`.\n", encoding="utf-8")),
            ("K3", lambda r: (r / "docs/WORKSPACE_MAP.md").unlink()),
            ("K4", lambda r: (r / "CLAUDE.md").write_text("Nutze AGENTS.md.\n", encoding="utf-8")),
            ("K5", lambda r: (r / "PLAN.md").write_text("# Altplan\n", encoding="utf-8")),
            ("K6", lambda r: (r / "docs/SPEC.md").write_text("Details TBD.\n", encoding="utf-8")),
            ("K7", lambda r: (r / "README.md").write_text("Wird spurlos gelöscht.\n", encoding="utf-8")),
            ("K8", lambda r: (r / "README.md").write_text("STORE_FORMAT = 7\n", encoding="utf-8")),
            ("K9", lambda r: (r / "crates/contextra-store/README.md").write_text(
                "Es gilt PLAN.md.\n", encoding="utf-8")),
            ("K11", lambda r: (r / "README.md").write_text(
                "Sammeln nach `GROUP_WINDOW_MS`.\n", encoding="utf-8")),
            ("K11", lambda r: (r / "README.md").write_text(
                "Dateien heissen `seg-<id>.cseg`.\n", encoding="utf-8")),
            ("K11", lambda r: (r / "README.md").write_text(
                "Eintraege werden hoechstens 500 ms gesammelt.\n", encoding="utf-8")),
            ("K10", lambda r: (r / "crates/contextra-store/Cargo.toml").write_text("", encoding="utf-8")),
            ("K10", lambda r: (r / "BACKLOG.md").write_text(row("B-1") + row("B-1"), encoding="utf-8")),
            ("K10", lambda r: (r / "BACKLOG.md").write_text(
                row("B-1", "`B-2`") + row("B-2", "`B-1`"), encoding="utf-8")),
            ("K12", lambda r: (r / "README.md").write_text("# README ohne Status\n", encoding="utf-8")),
            ("K12", lambda r: (r / "README.md").write_text(
                f"# README\n{status_satz}\nBraucht nur 94,1 MiB RAM.\n", encoding="utf-8"
            )),
        ]
        for nr, (code, mutate) in enumerate(probes):
            d = Path(td) / f"probe_{nr}_{code}"
            make_clean(d)
            mutate(d)
            errs = run_all(d, skip_cargo=True)
            if not any(e.startswith(f"[{code}]") for e in errs):
                print(f"Selbsttest FEHLER: Rot-Probe {code} schlug nicht an (errs={errs})", file=sys.stderr)
                return 1

    print(f"Selbsttest grün: saubere Fixture ohne Befund, {len(probes)} Rot-Proben schlagen an.")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="Dokumentations-Konsistenzprüfung (Rev. 17).")
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[2])
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()

    if args.self_test:
        return self_test()

    errs = run_all(args.root)
    for e in errs:
        print(e)
    print(f"docs_consistency: {len(errs)} Befund(e)")
    return 0 if not errs else 1


if __name__ == "__main__":
    raise SystemExit(main())
