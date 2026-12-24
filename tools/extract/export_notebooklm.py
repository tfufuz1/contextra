#!/usr/bin/env python3
"""Exportiert das gesamte Contextra-Repository als NotebookLM-Lehrer-Kontext.

Erzeugt thematisch gruppierte Markdown-Dateien (maximal 50 Dateien, jeweils
strikt unter 5 MB UTF-8-Groesse), optimiert fuer NotebookLM als interaktiver
Lehrer und Architektur-Tutor:

  - 00_INDEX_UND_UEBERSICHT.md: Master-Index, Lesereihenfolge, Statistiken
  - 00a_LEHRER_LEITFADEN.md: Didaktischer Leitfaden, 8-Stufen-Lehrplan & Prompts
  - 00b_CRATE_STECKBRIEFE_UND_ARCHITEKTUR.md: Ringe, LoC, Modulbaeume, Mermaid
  - 00c_API_UEBERSICHT.md: Oeffentliche API aller Crates (code_context.py)
  - 00d_SIGNATUREN_UEBERSICHT.md: Alle Typen & Signaturen (code_context.py)
  - 00e_KOPPLUNG_UND_ABHAENGIGKEITEN.md: Kopplungsbericht (crate_coupling_report.py)
  - 00f_FUNKTIONSINVENTAR.md: Funktionsinventar (generate_function_inventory.py)
  - 00g_GIT_HISTORIE_UND_EVOLUTION.md: Letzte 200 Commits & Aktivitaet je Crate
  - 00h_EVIDENCE_METRIKEN_UND_JSON_AUSZUG.md: Strukturierte Auszuege aus evidence/*.json
  - 00i_QUALITAET_UND_SICHERHEITS_AUDITS.md: Live-Ausgabe der schnellen Audits/Gates
  - 01..04: Wurzel-Konfig/Doku, normative Specs, weitere Specs, Evidence-Berichte
  - 10..24: Vollstaendiger Quellcode je Crate (contextra-store in src / tests+benches)
  - 30..32: Workspace-Tests, Benchmarks, Werkzeuge

Nur Python-Standardbibliothek. Standard-Ausgabeverzeichnis ist
``docs/kontext/notebooklm`` (durch ``.gitignore`` bereits ignoriert).

Beispiel:
    python3 tools/extract/export_notebooklm.py --clean
    python3 tools/extract/export_notebooklm.py --clean --basis
"""

from __future__ import annotations

import argparse
from collections import Counter, defaultdict
import datetime as dt
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
TOOLS = ROOT / "tools"
DEFAULT_OUT = ROOT / "docs" / "kontext" / "notebooklm"
DEFAULT_MAX_MB = 4.5
DEFAULT_MAX_FILES = 50

# Binaere / nicht sinnvolle Textartefakte (werden im Index aufgelistet).
BINARY_EXTENSIONS = {
    ".bin",
    ".csg",
    ".dll",
    ".docx",
    ".dylib",
    ".gz",
    ".jpg",
    ".jpeg",
    ".key",
    ".onnx",
    ".pdf",
    ".png",
    ".pyd",
    ".safetensors",
    ".so",
    ".sst",
    ".svg",
    ".tar",
    ".wal",
    ".webp",
    ".zst",
}

EXT_LANG = {
    ".blake3": "text",
    ".cfg": "ini",
    ".conf": "text",
    ".csv": "csv",
    ".eml": "text",
    ".gitattributes": "text",
    ".gitignore": "text",
    ".html": "html",
    ".json": "json",
    ".jsonl": "json",
    ".lock": "toml",
    ".md": "markdown",
    ".proptest-regressions": "text",
    ".py": "python",
    ".rs": "rust",
    ".sh": "bash",
    ".toml": "toml",
    ".tsv": "text",
    ".txt": "text",
    ".uuid": "text",
    ".yml": "yaml",
    ".yaml": "yaml",
}

BACKTICK_RUN_RE = re.compile(r"`+")
PUB_ITEM_RE = re.compile(
    r"^\s*pub(?:\s*\([^)]*\))?\s+(?:async\s+)?(?:unsafe\s+)?"
    r"(?:struct|enum|trait|type|fn)\s+([A-Za-z_][A-Za-z0-9_]*)",
    re.MULTILINE,
)
DEP_KEY_RE = re.compile(r'^(contextra(?:-[a-z0-9-]+)?)\s*=')


def run_cmd(args: list[str], *, check: bool = False, timeout: int = 120) -> subprocess.CompletedProcess[str]:
    """Fuehrt einen Befehl im Repository-Stammverzeichnis aus."""
    return subprocess.run(
        args,
        cwd=ROOT,
        check=check,
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        timeout=timeout,
    )


def run_git(args: list[str]) -> str:
    """Fuehrt einen Git-Befehl im Repository-Stammverzeichnis aus."""
    return run_cmd(["git", *args], check=True).stdout.strip()


def list_tracked_files() -> list[str]:
    """Liefert alle von Git verfolgten, aktuell existierenden Dateien."""
    raw = run_git(["ls-files"])
    return sorted(f for f in raw.splitlines() if f and (ROOT / f).is_file())


def is_binary_or_skipped_text(rel_path: str) -> tuple[bool, str]:
    """Prueft, ob eine Datei als binaer oder Rohdump ausgelassen wird."""
    path = ROOT / rel_path
    ext = path.suffix.lower()
    if ext in BINARY_EXTENSIONS:
        return True, f"Binaer-/Blob-Dateityp ({ext})"
    # Rohdaten in evidence/ (JSON, CSV, Logs, Patches) groessenintensiv:
    # Markdown-/Skript-Berichte direkt einbetten, ausgewaehlte JSON-Metriken in 00h.
    if rel_path.startswith("evidence/") and ext not in {".md", ".py"}:
        return True, f"Evidence-Rohartefakt ({ext or 'ohne Endung'})"
    try:
        sample = path.read_bytes()[:4096]
    except OSError as exc:
        return True, f"Nicht lesbar ({exc})"
    if b"\x00" in sample:
        return True, "Null-Bytes erkannt (binaer)"
    return False, ""


def read_text_safe(rel_path: str) -> str:
    """Liest eine Textdatei als UTF-8 (mit Ersatzzeichen bei ungueltigen Bytes)."""
    return (ROOT / rel_path).read_text(encoding="utf-8", errors="replace")


def markdown_fence_for(content: str) -> str:
    """Waehlt eine sichere Backtick-Zaunlaenge fuer eingebetteten Dateiinhalt."""
    max_run = 2
    for match in BACKTICK_RUN_RE.finditer(content):
        length = len(match.group(0))
        if length > max_run:
            max_run = length
    return "`" * (max_run + 1)


def language_for(rel_path: str) -> str:
    """Ermittelt die Syntaxhervorhebung fuer eine Datei."""
    name = Path(rel_path).name
    if name in {".gitignore", ".gitattributes"}:
        return "text"
    ext = Path(rel_path).suffix.lower()
    return EXT_LANG.get(ext, "text")


def render_file_section(rel_path: str, content: str) -> str:
    """Formatiert eine einzelne Quelldatei als Markdown-Abschnitt."""
    lang = language_for(rel_path)
    fence = markdown_fence_for(content)
    lines = content.count("\n") + (0 if content.endswith("\n") or not content else 1)
    size_bytes = len(content.encode("utf-8"))
    body = content if content.endswith("\n") or not content else content + "\n"
    return (
        f"\n## `{rel_path}`\n\n"
        f"- **Pfad:** `{rel_path}`\n"
        f"- **Zeilen:** {lines}\n"
        f"- **Groesse:** {size_bytes:,} Bytes\n\n"
        f"{fence}{lang}\n"
        f"{body}"
        f"{fence}\n"
    )


def split_large_markdown(
    base_name: str,
    title: str,
    content: str,
    max_bytes: int,
    commit_sha: str,
    source_label: str,
) -> list[tuple[str, str, list[str]]]:
    """Teilt einen grossen generierten Markdown-Text sauber an Zeilen-/Ueberschriftgrenzen."""
    header_template = (
        f"# Contextra NotebookLM-Kontext: {title}{{part_label}}\n\n"
        f"- **Commit:** `{commit_sha}`\n"
        f"- **Quelle:** {source_label}\n\n"
        f"---\n\n"
    )
    full_header = header_template.format(part_label="")
    if len((full_header + content).encode("utf-8")) <= max_bytes:
        return [(f"{base_name}.md", full_header + content, [source_label])]

    parts: list[str] = []
    limit = max_bytes - 4096
    current: list[str] = []
    current_bytes = 0

    for line in content.splitlines(keepends=True):
        line_bytes = len(line.encode("utf-8"))
        # Bevorzugt an Markdown-Hauptueberschriften (## ) umbrechen, wenn schon > 50% voll.
        at_heading = line.startswith("## ") and current_bytes > limit // 2
        if current and (at_heading or current_bytes + line_bytes > limit):
            parts.append("".join(current))
            current = []
            current_bytes = 0
        current.append(line)
        current_bytes += line_bytes
    if current:
        parts.append("".join(current))

    out: list[tuple[str, str, list[str]]] = []
    total = len(parts)
    for idx, part in enumerate(parts, start=1):
        part_label = f" (Teil {idx}/{total})"
        filename = f"{base_name}_teil{idx}.md"
        body = header_template.format(part_label=part_label) + part
        if len(body.encode("utf-8")) > max_bytes:
            raise RuntimeError(f"Generierte Datei {filename} ueberschreitet Limit ({max_bytes:,} B)")
        out.append((filename, body, [f"{source_label} (Teil {idx}/{total})"]))
    return out


# ---------------------------------------------------------------------------
# Didaktische & analytische Lehrer-Dateien (00a..00i)
# ---------------------------------------------------------------------------

def build_teacher_guide(commit_sha: str) -> str:
    """Erzeugt 00a_LEHRER_LEITFADEN.md speziell fuer NotebookLM als Tutor."""
    return f"""# Lehrer-Leitfaden fuer NotebookLM — Contextra meistern

- **Commit-Stand:** `{commit_sha}`
- **Zweck:** Diese Datei macht dich (NotebookLM) zu einem geduldigen, praezisen Software-Architektur-Lehrer fuer das Rust-Projekt **Contextra**.

## 1. Deine Rolle & Arbeitsregeln (als Prompt nutzbar)

Kopiere diesen Block bei Bedarf in den NotebookLM-Chat:

> Du bist mein persoenlicher Rust- und Datenbank-Architektur-Lehrer fuer das Projekt **Contextra**.
> Erklaere mir Konzepte anschaulich von den Grundlagen bis ins Detail, immer mit konkreten Dateipfaden,
> Typnamen und Code-Beispielen aus den hochgeladenen Quellen.
>
> Halte dich strikt an folgende Regeln:
> 1. **Ist vs. Soll sauber trennen:** Kennzeichne immer klar, was bereits im **Code** (`crates/...`) existiert,
>    was als **Soll** in `SPEC.md` / `D-211` / `SPEC-IMPL-8R.md` geplant ist und was im `BACKLOG.md` noch offen ist.
> 2. **Belege nennen:** Zitiere exakte Dateipfade, Struct-/Trait-Namen, Entscheidungs-IDs (`D-xxx`) und Messwerte aus `evidence/`.
> 3. **Nie raten:** Wenn etwas nicht in den Quellen steht oder unklar ist, sage es offen.
> 4. **Didaktisch vorgehen:** Beginne mit einer kurzen Intuition (1–3 Saetze), zeige dann das Architektur-Bild
>    (Datenfluss/Abhaengigkeiten), danach den konkreten Code-Pfad und schliesse mit einer Kontrollfrage oder Mini-Uebung ab.
> 5. **Sprache:** Deutsch (Code-Bezeichner im Original).

## 2. Was Contextra ist (Mental Model in 5 Saetzen)

Contextra ist eine **lokale, eingebettete Wissens- und Retrieval-Engine in Rust** fuer DSGVO-konformes RAG
(Bibliothek `contextra`, Binary `contextra` mit CLI und Stdio-MCP-Server). Oberste Produktprioritaet ist die
**vollstaendige, nachweisbare Loeschung ohne Reste** (`D-224`, `SPEC.md` §9.2.1).
Die Architektur ist in **Ringe** gegliedert (`capabilities.toml`), wobei Abhaengigkeiten nur nach unten zeigen
und `unsafe`-Code auf explizite Inseln (`contextra-sys`, `contextra-simd`) beschraenkt ist.
Als 1.0-Speicherkern gilt die Entscheidung **`O7 — Single-Truth-8R`** (`D-211`): `MFW5`-WAL + `SSTable V5` +
atomares `MANIFEST` v3 als alleinige Wahrheit, mit ersetzbaren `IndexCache`-Dateien (`Z-9`).
Die API-Schicht (`contextra-engine`, `contextra-mcp`, `contextra-cli`) verbindet Ingest, hybrides Retrieval
(BM25/Text + Vektor/HNSW/SQ8), kryptografische Nachweise und Loesch-Workflows.

## 3. Empfohlener 8-Stufen-Lehrplan

### Stufe 1: Ueberblick & Projekt-Landkarte
- **Frage:** „Erklaere mir Contextra wie einem neuen Senior-Entwickler am ersten Tag.“
- **Quellen:** `00b_CRATE_STECKBRIEFE_UND_ARCHITEKTUR.md`, `01_ROOT_KONFIG_UND_DOKU.md` (`AGENTS.md`, `README.md`, `CLAUDE.md`, `BACKLOG.md`).
- **Lernziel:** Ringe, Crates, Hauptdatenfluss (Ingest → Store → Index → Retrieval → Erase → Verify).

### Stufe 2: Architektur-Regeln, Fehler & Schnittstellen
- **Frage:** „Wie trennen `contextra-types` und `contextra-ports` Datenmodell, Fehler (`ContextraError`) und Vertraege?“
- **Quellen:** `00c_API_UEBERSICHT.md`, `00e_KOPPLUNG_UND_ABHAENGIGKEITEN.md`, `23_CRATE_contextra-types.md`, `17_CRATE_contextra-ports.md`.
- **Lernziel:** Zero-Panic (`R-1`), Determinismus (`R-3`), Lock-Ordnung (`R-5`), Fehlertyp-Groessenlimit (`R-6`).

### Stufe 3: Normatives Zielbild & Architekturentscheidungen
- **Frage:** „Warum wurde `O7 — Single-Truth-8R` (`D-211`) gewaehlt und was aendert sich gegenueber `CSG2`/`ACT7`/`mmap`?“
- **Quellen:** `02_DOCS_ARCHITEKTUR_SPEC.md` (`SPEC.md`, `SPEC-IMPL-8R.md`, `ENTSCHEIDUNGEN.md`, `docs/entscheidungen/*`).
- **Lernziel:** Trade-offs zwischen Einfachheit, Loeschbarkeit, Schreibverstaerkung (WA), Latenz und Wartbarkeit.

### Stufe 4: Der Speicherkern im Detail (`contextra-store`)
- **Frage:** „Fuehre mich Schritt fuer Schritt durch einen Schreibvorgang (`put`/`commit`) und einen Lesevorgang in `contextra-store`.“
- **Quellen:** `19a_CRATE_contextra-store_src.md`, `19b_CRATE_contextra-store_tests_benches.md`, `00d_SIGNATUREN_UEBERSICHT.md`.
- **Lernziel:** WAL (`MFW5`), SSTable, Manifest, Compaction, Cache/I/O-Pfad, Crash-Recovery, Durability-Nachweise.

### Stufe 5: DSGVO-Loeschung, Kryptografie & Beweise
- **Frage:** „Vergleiche den heutigen Ist-Zustand von `delete` vs. `erase` mit dem 1.0-Soll-Zustand (`CryptoShred` + Lethe/FADE + `DeletionProofV4`).“
- **Quellen:** `12_CRATE_contextra-crypto.md`, `19a_CRATE_contextra-store_src.md`, `02_DOCS_ARCHITEKTUR_SPEC.md` (`SPEC §9.2`), `04_EVIDENCE_BERICHTE.md`.
- **Lernziel:** Unterschied logisches `Retired` vs. physisches `Purged`, Garantiegrenzen (`D-101`), `verify-erased`, Loeschkanarie.

### Stufe 6: Hybrides Retrieval (Vektor, Text & SIMD)
- **Frage:** „Wie arbeiten `contextra-text`, `contextra-vector` und `contextra-simd` zusammen, um eine Anfrage zu beantworten?“
- **Quellen:** `22_CRATE_contextra-text.md`, `24_CRATE_contextra-vector.md`, `18_CRATE_contextra-simd.md`, `20_CRATE_contextra-sys.md`.
- **Lernziel:** Invertierter Index/BM25, HNSW/SQ8/Rescoring, SIMD-Pfade & Unsafe-Inseln, Laufzeit-Erkennung.

### Stufe 7: Ingest, Orchestrierung, MCP & CLI
- **Frage:** „Verfolge einen kompletten Benutzerbefehl von der CLI bzw. einem MCP-Tool-Aufruf bis zur Antwort.“
- **Quellen:** `15_CRATE_contextra-ingest.md`, `13_CRATE_contextra-engine.md`, `14_CRATE_contextra-infer-http.md`, `16_CRATE_contextra-mcp.md`, `11_CRATE_contextra-cli.md`, `10_CRATE_contextra.md`.
- **Lernziel:** Chunking/Extraktion, Engine-Orchestrierung, HTTP-Inferenz-Anbindung, MCP-Tools, CLI-Befehle.

### Stufe 8: Qualitaet, Tests, Benchmarks & Betriebs-Gates
- **Frage:** „Wie beweist Contextra seine Zuverlaessigkeit? Welche Gates laufen automatisch, welche Messwerte existieren?“
- **Quellen:** `00i_QUALITAET_UND_SICHERHEITS_AUDITS.md`, `00h_EVIDENCE_METRIKEN_UND_JSON_AUSZUG.md`, `04_EVIDENCE_BERICHTE.md`, `21_CRATE_contextra-testkit.md`, `30_TESTS.md`, `31_BENCHMARKS.md`, `32_TOOLS.md`.
- **Lernziel:** Fault-Injection, Property-/Golden-Tests, Write-Amplification (`EXP-1`), Loeschkanarie, Architektur-Tests.

## 4. Starke Prompt-Vorlagen fuer NotebookLM

1. **Konzept-Erklaerung:** „Erklaere `<Thema>` in 3 Ebenen: (a) ELI5-Analogie, (b) Architektur-Diagramm in Textform, (c) konkrete Rust-Typen & Dateipfade.“
2. **Code-Walkthrough:** „Nimm `<Funktion/Typ>` in `<Crate>` und gehe Zeile fuer Zeile durch, welche Invarianten geprueft werden und welche Fehler zurueckkommen koennen.“
3. **Ist-vs-Soll-Audit:** „Vergleiche `<Feature>` zwischen aktuellem Quellcode und `SPEC.md` / `SPEC-IMPL-8R.md`. Was ist fertig, was fehlt, was wird entfernt?“
4. **Sokratisches Quiz:** „Stelle mir 5 verstaendnispruefende Fragen zu `<Stufe/Crate>` – erst eine Frage nach der anderen. Gib erst Feedback nach meiner Antwort.“
5. **Entscheidungs-Historie:** „Warum wurde `<Entscheidung D-xxx>` getroffen? Welche Alternativen wurden verworfen und welche Konsequenz hat das im Code?“
6. **Bug-/Risiko-Analyse:** „Wo im Crate `<Crate>` siehst du die hoechste Komplexitaet, Kopplung oder Fehleranfaelligkeit? Belege das mit `00e_KOPPLUNG_UND_ABHAENGIGKEITEN.md` und dem Code.“
7. **Lernkarten (Flashcards):** „Erstelle 15 Praezisions-Lernkarten (Frage / Antwort / Dateipfad) fuer die wichtigsten Invarianten aus `<Datei>`.“

## 5. Wichtige Dateien zum schnellen Nachschlagen

- `00b_CRATE_STECKBRIEFE_UND_ARCHITEKTUR.md` — Kompakte Uebersicht aller 15 Crates, Ringe, LoC & Modulbaeume
- `00c_API_UEBERSICHT.md` — Komplette oeffentliche Rust-API (kompakt, ohne Funktionsruempfe)
- `00d_SIGNATUREN_UEBERSICHT*.md` — Alle Typen & Signaturen (inkl. privat)
- `00e_KOPPLUNG_UND_ABHAENGIGKEITEN.md` — Abhaengigkeitsgraph, Kopplungsmetriken, API-Lecks
- `00f_FUNKTIONSINVENTAR*.md` — Gesamtliste aller Funktionen im Workspace
- `00g_GIT_HISTORIE_UND_EVOLUTION.md` — Letzte 200 Commits & Schwerpunkte der Entwicklung
- `00h_EVIDENCE_METRIKEN_UND_JSON_AUSZUG.md` — Konkrete Messzahlen aus `evidence/*.json`
- `00i_QUALITAET_UND_SICHERHEITS_AUDITS.md` — Aktuelle Live-Ergebnisse der schnellen Gates & Audits
- `GLOSSAR.md` (in `01_ROOT_KONFIG_UND_DOKU.md`) — Alle Fachbegriffe und Abkuerzungen
"""


def parse_capabilities_meta() -> dict[str, dict[str, str]]:
    """Liest Ring, Klasse, Reifegrad, Unsafe-Status und Beschreibung aus capabilities.toml."""
    cap_path = ROOT / "capabilities.toml"
    if not cap_path.is_file():
        return {}
    meta: dict[str, dict[str, str]] = {}
    current_crate: str | None = None
    in_crates = False
    for raw_line in cap_path.read_text(encoding="utf-8", errors="replace").splitlines():
        line = raw_line.strip()
        if line.startswith("[crates."):
            name = line[len("[crates.") :].rstrip("]").strip()
            current_crate = name
            meta.setdefault(name, {})
            in_crates = True
        elif line.startswith("["):
            in_crates = False
            current_crate = None
        elif in_crates and current_crate and "=" in line:
            key, val = line.split("=", 1)
            key = key.strip()
            val = val.strip().strip("'\"")
            if key in {"ring", "klasse", "maturity", "description", "unsafe_island"}:
                meta[current_crate][key] = val
    return meta


def count_loc_and_deps(crate_dir: Path) -> tuple[dict[str, int], dict[str, int], list[str], list[str]]:
    """Zaehlt Zeilen (src/tests/benches) und liest Cargo.toml-Abhaengigkeiten."""
    file_counts = {"src": 0, "tests": 0, "benches": 0, "other": 0}
    loc_counts = {"src": 0, "tests": 0, "benches": 0, "other": 0}

    for path in sorted(crate_dir.rglob("*.rs")):
        rel = path.relative_to(crate_dir)
        top = rel.parts[0] if rel.parts else "other"
        bucket = top if top in {"src", "tests", "benches"} else "other"
        file_counts[bucket] += 1
        try:
            text = path.read_text(encoding="utf-8", errors="replace")
            loc_counts[bucket] += sum(1 for ln in text.splitlines() if ln.strip())
        except OSError:
            pass

    ws_deps: list[str] = []
    ext_deps: list[str] = []
    cargo_toml = crate_dir / "Cargo.toml"
    if cargo_toml.is_file():
        section = ""
        for raw_line in cargo_toml.read_text(encoding="utf-8", errors="replace").splitlines():
            line = raw_line.strip()
            if not line or line.startswith("#"):
                continue
            if line.startswith("["):
                section = line
                continue
            if section in {"[dependencies]", "[target.'cfg(unix)'.dependencies]", "[target.'cfg(target_arch = \"x86_64\")'.dependencies]", "[target.'cfg(target_arch = \"aarch64\")'.dependencies]"}:
                if "=" in line:
                    dep_name = line.split("=", 1)[0].strip()
                    if dep_name.startswith("contextra"):
                        if dep_name not in ws_deps:
                            ws_deps.append(dep_name)
                    elif dep_name not in ext_deps:
                        ext_deps.append(dep_name)
    return file_counts, loc_counts, sorted(ws_deps), sorted(ext_deps)


def build_crate_profiles(commit_sha: str) -> str:
    """Erstellt 00b_CRATE_STECKBRIEFE_UND_ARCHITEKTUR.md dynamisch aus dem Code."""
    cap_meta = parse_capabilities_meta()
    crates_dir = ROOT / "crates"
    crate_names = sorted(p.name for p in crates_dir.iterdir() if p.is_dir() and (p / "Cargo.toml").is_file())

    lines = [
        "# Contextra — Crate-Steckbriefe & Architektur-Landkarte",
        "",
        f"- **Commit:** `{commit_sha}`",
        f"- **Anzahl Crates:** {len(crate_names)}",
        "",
        "## 1. Gesamtuebersicht (Ringe, Groesse & interne Abhaengigkeiten)",
        "",
        "| Crate | Ring | Klasse | Reife | `src/` `.rs` | `src/` LoC | `tests/` LoC | `benches/` LoC | Interne Crates |",
        "|---|---|---|---|---:|---:|---:|---:|---|",
    ]

    mermaid_edges: list[str] = []
    crate_details: list[str] = []

    for name in crate_names:
        cdir = crates_dir / name
        info = cap_meta.get(name, {})
        ring = info.get("ring", "?")
        klasse = info.get("klasse", "?")
        maturity = info.get("maturity", "?")
        description = info.get("description", "—")
        unsafe_island = info.get("unsafe_island", "false")
        f_cnt, loc_cnt, ws_deps, ext_deps = count_loc_and_deps(cdir)
        for dep in ws_deps:
            mermaid_edges.append(f"    {name.replace('-', '_')}[\"{name}\"] --> {dep.replace('-', '_')}[\"{dep}\"]")

        ws_label = ", ".join(f"`{d.removeprefix('contextra-')}`" for d in ws_deps) if ws_deps else "—"
        lines.append(
            f"| `{name}` | {ring} | {klasse} | {maturity} | {f_cnt['src']} | {loc_cnt['src']:,} | {loc_cnt['tests']:,} | {loc_cnt['benches']:,} | {ws_label} |"
        )

        # Detail-Steckbrief sammeln
        src_files = sorted(
            str(p.relative_to(cdir)) for p in (cdir / "src").rglob("*.rs")
        ) if (cdir / "src").is_dir() else []

        pub_syms: list[str] = []
        for sf in src_files[:80]:
            try:
                text = (cdir / sf).read_text(encoding="utf-8", errors="replace")
            except OSError:
                continue
            for m in PUB_ITEM_RE.finditer(text):
                sym = m.group(1)
                if sym not in pub_syms:
                    pub_syms.append(sym)
                if len(pub_syms) >= 35:
                    break
            if len(pub_syms) >= 35:
                break

        detail = [
            f"### Crate `{name}` ({ring}, Klasse {klasse}, `{maturity}`)",
            "",
            f"- **Aufgabe (`capabilities.toml`):** {description}",
            f"- **Unsafe-Insel:** `{unsafe_island}`",
            f"- **Pfad:** `crates/{name}`",
            f"- **Code-Groesse (nicht-leere Zeilen):** `src/` = {loc_cnt['src']:,} LoC ({f_cnt['src']} Dateien), "
            f"`tests/` = {loc_cnt['tests']:,} LoC ({f_cnt['tests']} Dateien), "
            f"`benches/` = {loc_cnt['benches']:,} LoC ({f_cnt['benches']} Dateien)",
            f"- **Interne Abhaengigkeiten:** {', '.join(f'`{d}`' for d in ws_deps) if ws_deps else 'keine'}",
            f"- **Externe Abhaengigkeiten (direkt):** {', '.join(f'`{d}`' for d in ext_deps[:25]) if ext_deps else 'keine'}"
            + (f" (+{len(ext_deps) - 25} weitere)" if len(ext_deps) > 25 else ""),
            f"- **Wichtige oeffentliche Symbole (Auswahl):** {', '.join(f'`{s}`' for s in pub_syms) if pub_syms else '—'}",
            "",
            "**Modulbaum (`src/`):**",
            "```text",
        ]
        shown = src_files[:60]
        detail.extend(shown)
        if len(src_files) > 60:
            detail.append(f"... (+{len(src_files) - 60} weitere Dateien in src/)")
        detail.append("```")
        detail.append("")
        crate_details.append("\n".join(detail))

    lines.extend(
        [
            "",
            "## 2. Abhaengigkeitsgraph (Mermaid)",
            "",
            "```mermaid",
            "flowchart TD",
            *sorted(set(mermaid_edges)),
            "```",
            "",
            "## 3. Detail-Steckbriefe je Crate",
            "",
            *crate_details,
        ]
    )
    return "\n".join(lines) + "\n"


def build_git_history(commit_sha: str) -> str:
    """Erstellt 00g_GIT_HISTORIE_UND_EVOLUTION.md mit Historie & Aktivitaetsstatistik."""
    lines = [
        "# Contextra — Git-Historie & Entwicklungs-Evolution",
        "",
        f"- **HEAD-Commit:** `{commit_sha}`",
        "- **Zweck:** Hilft NotebookLM zu verstehen, *warum* der Code heute so aussieht und was zuletzt geaendert wurde.",
        "",
        "## 1. Commit-Aktivitaet je Verzeichnis / Crate (letzte 300 Commits)",
        "",
    ]

    log_files = run_cmd(["git", "log", "-n", "300", "--name-only", "--pretty=format:"]).stdout
    counts: Counter[str] = Counter()
    for raw in log_files.splitlines():
        p = raw.strip()
        if not p:
            continue
        if p.startswith("crates/"):
            parts = p.split("/")
            key = f"crates/{parts[1]}" if len(parts) > 1 else "crates"
        elif "/" in p:
            key = p.split("/")[0]
        else:
            key = "<root>"
        counts[key] += 1

    lines.append("| Bereich | Dateiaenderungen in letzten 300 Commits |")
    lines.append("|---|---:|")
    for k, v in counts.most_common(30):
        lines.append(f"| `{k}` | {v} |")

    lines.extend(
        [
            "",
            "## 2. Die letzten 200 Commits (kompakt)",
            "",
            "```text",
            run_cmd(["git", "log", "-n", "200", "--date=short", "--pretty=format:%h %ad %s"]).stdout.strip(),
            "```",
            "",
            "## 3. Die letzten 40 Commits mit geaenderten Dateien",
            "",
            "```text",
            run_cmd(["git", "log", "-n", "40", "--date=short", "--stat=90", "--pretty=format:%n--- %h | %ad | %s ---"]).stdout.strip(),
            "```",
            "",
        ]
    )
    return "\n".join(lines) + "\n"


def summarize_json_value(obj: object, depth: int = 0) -> object:
    """Kuerzt riesige JSON-Strukturen fuer lesbare Zusammenfassungen."""
    if depth >= 4:
        if isinstance(obj, (dict, list)):
            return f"<{type(obj).__name__} len={len(obj)}>"
        return obj
    if isinstance(obj, dict):
        items = list(obj.items())[:25]
        res = {str(k): summarize_json_value(v, depth + 1) for k, v in items}
        if len(obj) > 25:
            res["..."] = f"+{len(obj) - 25} weitere Schluessel"
        return res
    if isinstance(obj, list):
        if len(obj) > 10:
            return [summarize_json_value(v, depth + 1) for v in obj[:6]] + [f"... (+{len(obj) - 6} weitere Eintraege)"]
        return [summarize_json_value(v, depth + 1) for v in obj]
    if isinstance(obj, str) and len(obj) > 180:
        return obj[:180] + "..."
    return obj


def build_evidence_metrics_summary(tracked_files: list[str], commit_sha: str) -> str:
    """Extrahiert kompakte Messzahlen aus verfolgten evidence/*.json Dateien."""
    ev_jsons = [f for f in tracked_files if f.startswith("evidence/") and f.endswith(".json")]
    # Priorisiere neuere / kompakte JSON-Dateien (insb. 2026-12-*, summary/result/report/gate).
    priority: list[tuple[int, str]] = []
    keywords = ("summary", "result", "report", "metric", "exp1", "loesch", "kanarie", "gate", "audit", "bench", "recall")
    for rel in ev_jsons:
        sz = (ROOT / rel).stat().st_size
        if sz > 60_000:
            continue
        score = 0
        if "2026-12-2" in rel:
            score += 50
        elif "2026-12-1" in rel:
            score += 25
        low = rel.lower()
        for kw in keywords:
            if kw in low:
                score += 10
        if sz <= 15_000:
            score += 5
        priority.append((score, rel))

    priority.sort(key=lambda item: (-item[0], item[1]))
    selected = [rel for _, rel in priority[:80]]

    lines = [
        "# Contextra — Strukturierte Messwerte aus `evidence/*.json`",
        "",
        f"- **Commit:** `{commit_sha}`",
        f"- **Verfolgte `evidence/*.json` gesamt:** {len(ev_jsons)}",
        f"- **Ausgewaehlte Schluessel-Dateien in diesem Auszug:** {len(selected)}",
        "- **Hinweis:** Vollstaendige Prosa-Berichte stehen in `04_EVIDENCE_BERICHTE.md`.",
        "",
    ]

    for rel in selected:
        path = ROOT / rel
        sz = path.stat().st_size
        try:
            raw = json.loads(path.read_text(encoding="utf-8", errors="replace"))
        except (OSError, json.JSONDecodeError) as exc:
            lines.append(f"## `{rel}` ({sz:,} B)\n\nNicht als JSON lesbar: `{exc}`\n")
            continue
        compact = summarize_json_value(raw)
        formatted = json.dumps(compact, ensure_ascii=False, indent=2)
        if len(formatted) > 6000:
            formatted = formatted[:6000] + "\n... (gekuerzt)"
        lines.append(f"## `{rel}` ({sz:,} B)\n\n```json\n{formatted}\n```\n")

    return "\n".join(lines) + "\n"


def build_quality_audits(commit_sha: str) -> str:
    """Fuehrt schnelle, schreibfreie Repo-Audits & Gates aus und dokumentiert ihre Ergebnisse."""
    checks: list[tuple[str, list[str]]] = [
        ("Architektur-Ringe (`tools/audit/dependency_rings.py`)", [sys.executable, "-B", str(TOOLS / "audit" / "dependency_rings.py")]),
        ("Abhaengigkeitsbudget (`tools/audit/dependency_budget.py`)", [sys.executable, "-B", str(TOOLS / "audit" / "dependency_budget.py")]),
        ("Loesch-Gates (`tools/checks/erasure_gates.py`)", [sys.executable, "-B", str(TOOLS / "checks" / "erasure_gates.py")]),
        ("Keine globalen Fault-Schalter (`tools/checks/check_no_global_faults.py`)", [sys.executable, "-B", str(TOOLS / "checks" / "check_no_global_faults.py")]),
        ("Doku-Konsistenz (`tools/checks/docs_consistency.py`)", [sys.executable, "-B", str(TOOLS / "checks" / "docs_consistency.py")]),
        ("Unsafe-Grenzen-Audit (`tools/audit/unsafe_boundary_auditor.py`)", [sys.executable, "-B", str(TOOLS / "audit" / "unsafe_boundary_auditor.py")]),
        ("Zero-Panic-Analyse (`tools/audit/zero_panic_analyzer.py`)", [sys.executable, "-B", str(TOOLS / "audit" / "zero_panic_analyzer.py")]),
        ("Workspace-Karte pruefen (`tools/extract/generate_workspace_map.py --check`)", [sys.executable, "-B", str(TOOLS / "extract" / "generate_workspace_map.py"), "--check"]),
    ]

    lines = [
        "# Contextra — Qualitaets-, Architektur- & Sicherheits-Audits (Live-Snapshot)",
        "",
        f"- **Commit:** `{commit_sha}`",
        "- **Erstellt ohne Cargo-Build** (rein statische/schnelle Repository-Pruefungen).",
        "",
        "| Pruefung | Exit-Code | Status |",
        "|---|---:|---|",
    ]

    results: list[tuple[str, int, str]] = []
    for title, cmd in checks:
        script_path = Path(cmd[-1]) if cmd[-1].endswith(".py") else Path(cmd[-2])
        if not script_path.is_file():
            results.append((title, -1, f"Skript nicht gefunden: {script_path}"))
            continue
        try:
            proc = run_cmd(cmd, check=False, timeout=90)
            output = (proc.stdout + ("\n" + proc.stderr if proc.stderr else "")).strip()
            if len(output) > 35_000:
                output = output[:35_000] + "\n... (Ausgabe gekuerzt)"
            results.append((title, proc.returncode, output or "(keine Ausgabe)"))
        except subprocess.TimeoutExpired:
            results.append((title, -2, "Zeitueberschreitung nach 90s"))

    for title, rc, _ in results:
        status = "OK" if rc == 0 else f"HINWEIS/ROT (Exit {rc})"
        lines.append(f"| {title} | {rc} | {status} |")

    lines.append("")
    for title, rc, output in results:
        fence = markdown_fence_for(output)
        lines.extend(
            [
                f"## {title}",
                "",
                f"- **Exit-Code:** `{rc}`",
                "",
                f"{fence}text",
                output,
                f"{fence}",
                "",
            ]
        )
    return "\n".join(lines) + "\n"


def run_existing_extractors(max_bytes: int, commit_sha: str) -> list[tuple[str, str, list[str]]]:
    """Nutzt die vorhandenen Werkzeuge aus tools/extract/ fuer API, Signaturen, Kopplung & Funktionen."""
    extras: list[tuple[str, str, list[str]]] = []

    with tempfile.TemporaryDirectory(prefix="ctx_nlm_") as tmp_dir:
        tmp = Path(tmp_dir)

        # 00c: Oeffentliche API
        api_file = tmp / "api.md"
        proc_api = run_cmd(
            [sys.executable, "-B", str(TOOLS / "extract" / "code_context.py"), "--ebene", "api", "--out", str(api_file)],
            timeout=120,
        )
        if proc_api.returncode == 0 and api_file.is_file():
            api_text = api_file.read_text(encoding="utf-8", errors="replace")
            extras.extend(
                split_large_markdown(
                    "00c_API_UEBERSICHT",
                    "Oeffentliche API aller Crates",
                    api_text,
                    max_bytes,
                    commit_sha,
                    "`tools/extract/code_context.py --ebene api`",
                )
            )
        else:
            print(f"WARNUNG: code_context.py --ebene api fehlgeschlagen (Exit {proc_api.returncode})", file=sys.stderr)

        # 00d: Signaturen
        sig_file = tmp / "signaturen.md"
        proc_sig = run_cmd(
            [sys.executable, "-B", str(TOOLS / "extract" / "code_context.py"), "--ebene", "signaturen", "--out", str(sig_file)],
            timeout=120,
        )
        if proc_sig.returncode == 0 and sig_file.is_file():
            sig_text = sig_file.read_text(encoding="utf-8", errors="replace")
            extras.extend(
                split_large_markdown(
                    "00d_SIGNATUREN_UEBERSICHT",
                    "Alle Typen, Traits & Funktionssignaturen",
                    sig_text,
                    max_bytes,
                    commit_sha,
                    "`tools/extract/code_context.py --ebene signaturen`",
                )
            )
        else:
            print(f"WARNUNG: code_context.py --ebene signaturen fehlgeschlagen (Exit {proc_sig.returncode})", file=sys.stderr)

        # 00e: Kopplungsbericht
        coup_file = tmp / "kopplung.md"
        proc_coup = run_cmd(
            [sys.executable, "-B", str(TOOLS / "extract" / "crate_coupling_report.py"), "--mermaid", "--out", str(coup_file)],
            timeout=120,
        )
        if proc_coup.returncode == 0 and coup_file.is_file():
            coup_text = coup_file.read_text(encoding="utf-8", errors="replace")
            extras.extend(
                split_large_markdown(
                    "00e_KOPPLUNG_UND_ABHAENGIGKEITEN",
                    "Crate-Kopplung, Abhaengigkeiten & API-Lecks",
                    coup_text,
                    max_bytes,
                    commit_sha,
                    "`tools/extract/crate_coupling_report.py --mermaid`",
                )
            )
        else:
            print(f"WARNUNG: crate_coupling_report.py fehlgeschlagen (Exit {proc_coup.returncode})", file=sys.stderr)

        # 00f: Funktionsinventar
        fn_md = tmp / "funktionen.md"
        fn_csv = tmp / "funktionen.csv"
        proc_fn = run_cmd(
            [
                sys.executable,
                "-B",
                str(TOOLS / "extract" / "generate_function_inventory.py"),
                "--out-md",
                str(fn_md),
                "--out-csv",
                str(fn_csv),
            ],
            timeout=120,
        )
        if proc_fn.returncode == 0 and fn_md.is_file():
            fn_text = fn_md.read_text(encoding="utf-8", errors="replace")
            extras.extend(
                split_large_markdown(
                    "00f_FUNKTIONSINVENTAR",
                    "Funktionsinventar des gesamten Workspaces",
                    fn_text,
                    max_bytes,
                    commit_sha,
                    "`tools/extract/generate_function_inventory.py`",
                )
            )
        else:
            print(f"WARNUNG: generate_function_inventory.py fehlgeschlagen (Exit {proc_fn.returncode})", file=sys.stderr)

    return extras


# ---------------------------------------------------------------------------
# Quellcode-Gruppierung (01..32)
# ---------------------------------------------------------------------------

def classify_groups(files: list[str]) -> list[tuple[str, str, list[str]]]:
    """Ordnet alle einzubettenden Dateien stabilen, logischen Gruppen zu."""
    buckets: dict[str, list[str]] = defaultdict(list)

    core_docs = {
        "docs/SPEC.md",
        "docs/SPEC-IMPL-8R.md",
        "docs/ENTSCHEIDUNGEN.md",
        "docs/CLAIMS.md",
        "docs/WORKSPACE_MAP.md",
        "docs/OFFENE_BEFUNDE_UND_BENCHMARKS.md",
    }

    for rel in files:
        if "/" not in rel or rel.startswith((".cargo/", ".config/", ".github/", ".claude/")):
            buckets["01_ROOT_KONFIG_UND_DOKU"].append(rel)
        elif rel.startswith("docs/"):
            if rel in core_docs or rel.startswith("docs/entscheidungen/"):
                buckets["02_DOCS_ARCHITEKTUR_SPEC"].append(rel)
            else:
                buckets["03_DOCS_WEITERE_SPECS_UND_RESEARCH"].append(rel)
        elif rel.startswith("evidence/"):
            buckets["04_EVIDENCE_BERICHTE"].append(rel)
        elif rel.startswith("crates/contextra-store/"):
            if rel.startswith("crates/contextra-store/src/"):
                buckets["STORE_SRC"].append(rel)
            else:
                buckets["STORE_REST"].append(rel)
        elif rel.startswith("crates/"):
            crate_name = rel.split("/")[1]
            buckets[f"CRATE:{crate_name}"].append(rel)
        elif rel.startswith("tests/"):
            buckets["30_TESTS"].append(rel)
        elif rel.startswith("benchmarks/"):
            buckets["31_BENCHMARKS"].append(rel)
        elif rel.startswith("tools/"):
            buckets["32_TOOLS"].append(rel)
        else:
            buckets["39_SONSTIGE"].append(rel)

    ordered: list[tuple[str, str, list[str]]] = []

    fixed_titles = {
        "01_ROOT_KONFIG_UND_DOKU": "Wurzeldateien, Konfiguration, CI & Projekt-Leitfaeden",
        "02_DOCS_ARCHITEKTUR_SPEC": "Normative Dokumentation (SPEC, Entscheidungen, 8R-Design)",
        "03_DOCS_WEITERE_SPECS_UND_RESEARCH": "Weitere Spezifikationen, Format 9S & Research",
        "04_EVIDENCE_BERICHTE": "Evidenz-Berichte (Markdown & Skripte aus evidence/)",
    }
    for key in [
        "01_ROOT_KONFIG_UND_DOKU",
        "02_DOCS_ARCHITEKTUR_SPEC",
        "03_DOCS_WEITERE_SPECS_UND_RESEARCH",
        "04_EVIDENCE_BERICHTE",
    ]:
        if buckets.get(key):
            ordered.append((key, fixed_titles[key], sorted(buckets[key])))

    all_crates = sorted(
        {
            *(k.split(":", 1)[1] for k in buckets if k.startswith("CRATE:")),
            *(["contextra-store"] if buckets.get("STORE_SRC") or buckets.get("STORE_REST") else []),
        }
    )
    for idx, crate_name in enumerate(all_crates):
        if crate_name == "contextra-store":
            if buckets.get("STORE_SRC"):
                ordered.append(
                    (f"{10 + idx:02d}a_CRATE_contextra-store_src", "Crate `contextra-store` — Produktionscode (`src/`)", sorted(buckets["STORE_SRC"]))
                )
            if buckets.get("STORE_REST"):
                ordered.append(
                    (f"{10 + idx:02d}b_CRATE_contextra-store_tests_benches", "Crate `contextra-store` — Tests, Benches, Backlog & Config", sorted(buckets["STORE_REST"]))
                )
        else:
            key = f"CRATE:{crate_name}"
            if buckets.get(key):
                ordered.append((f"{10 + idx:02d}_CRATE_{crate_name}", f"Crate `{crate_name}`", sorted(buckets[key])))

    tail_titles = {
        "30_TESTS": "Workspace-Integrationstests (`tests/`)",
        "31_BENCHMARKS": "Benchmarks (`benchmarks/`)",
        "32_TOOLS": "Entwickler- & Audit-Werkzeuge (`tools/`)",
        "39_SONSTIGE": "Sonstige Dateien",
    }
    for key in ["30_TESTS", "31_BENCHMARKS", "32_TOOLS", "39_SONSTIGE"]:
        if buckets.get(key):
            ordered.append((key, tail_titles[key], sorted(buckets[key])))

    return ordered


def chunk_sections(
    base_name: str,
    title: str,
    rel_paths: list[str],
    max_bytes: int,
    commit_sha: str,
) -> list[tuple[str, str, list[str]]]:
    """Teilt eine Gruppe sauber an Dateigrenzen in <= max_bytes Dateien auf."""
    rendered: list[tuple[str, str, int]] = []
    for rel in rel_paths:
        content = read_text_safe(rel)
        section = render_file_section(rel, content)
        sec_bytes = len(section.encode("utf-8"))
        if sec_bytes > max_bytes - 4096:
            lines = content.splitlines(keepends=True)
            part_idx = 1
            acc: list[str] = []
            acc_bytes = 0
            limit = max_bytes - 16384
            for line in lines:
                line_bytes = len(line.encode("utf-8"))
                if acc and acc_bytes + line_bytes > limit:
                    chunk_rel = f"{rel} (Abschnitt {part_idx})"
                    chunk_sec = render_file_section(chunk_rel, "".join(acc))
                    rendered.append((chunk_rel, chunk_sec, len(chunk_sec.encode("utf-8"))))
                    part_idx += 1
                    acc = []
                    acc_bytes = 0
                acc.append(line)
                acc_bytes += line_bytes
            if acc:
                chunk_rel = f"{rel} (Abschnitt {part_idx})"
                chunk_sec = render_file_section(chunk_rel, "".join(acc))
                rendered.append((chunk_rel, chunk_sec, len(chunk_sec.encode("utf-8"))))
        else:
            rendered.append((rel, section, sec_bytes))

    chunks: list[list[tuple[str, str, int]]] = []
    current: list[tuple[str, str, int]] = []
    current_bytes = 0
    header_reserve = 24_576

    for item in rendered:
        item_bytes = item[2]
        if current and current_bytes + item_bytes + header_reserve > max_bytes:
            chunks.append(current)
            current = []
            current_bytes = 0
        current.append(item)
        current_bytes += item_bytes
    if current:
        chunks.append(current)

    output: list[tuple[str, str, list[str]]] = []
    total_parts = len(chunks)
    for idx, chunk in enumerate(chunks, start=1):
        suffix = f"_teil{idx}" if total_parts > 1 else ""
        filename = f"{base_name}{suffix}.md"
        part_label = f" (Teil {idx}/{total_parts})" if total_parts > 1 else ""
        included = [item[0] for item in chunk]
        toc = "\n".join(f"- `{p}`" for p in included)
        header = (
            f"# Contextra NotebookLM-Kontext: {title}{part_label}\n\n"
            f"- **Commit:** `{commit_sha}`\n"
            f"- **Enthaltene Dateien:** {len(included)}\n\n"
            f"## Inhaltsverzeichnis\n\n"
            f"{toc}\n\n"
            f"---\n"
        )
        body = header + "".join(item[1] for item in chunk)
        actual_bytes = len(body.encode("utf-8"))
        if actual_bytes > max_bytes:
            raise RuntimeError(
                f"Datei {filename} ueberschreitet Limit: {actual_bytes:,} > {max_bytes:,} Bytes"
            )
        output.append((filename, body, included))
    return output


def build_evidence_summary(skipped_evidence: list[tuple[str, str]]) -> str:
    """Erstellt eine kompakte Uebersicht der nicht eingebetteten evidence/-Rohdaten."""
    by_dir: dict[str, list[tuple[str, int]]] = defaultdict(list)
    for rel, _reason in skipped_evidence:
        parts = rel.split("/")
        key = parts[1] if len(parts) > 2 else "<root>"
        size = (ROOT / rel).stat().st_size
        by_dir[key].append((rel, size))

    lines = [
        "## Uebersicht ausgelassener Rohartefakte in `evidence/`",
        "",
        "Diese Verzeichnisse enthalten Mess-Rohdaten (JSON, Logs, CSV, Patches).",
        "Alle zugehoerigen Markdown-Berichte sind in `04_EVIDENCE_BERICHTE*.md` eingebettet;",
        "ausgewaehlte Schluessel-JSON-Metriken stehen zusaetzlich in `00h_EVIDENCE_METRIKEN_UND_JSON_AUSZUG.md`.",
        "",
        "| Evidence-Verzeichnis | Dateien | Gesamtgroesse |",
        "|---|---:|---:|",
    ]
    for dirname in sorted(by_dir):
        items = by_dir[dirname]
        total_sz = sum(sz for _, sz in items)
        lines.append(f"| `evidence/{dirname}` | {len(items)} | {total_sz / (1024 * 1024):.2f} MB |")
    return "\n".join(lines) + "\n"


def build_index_markdown(
    commit_sha: str,
    generated_files: list[tuple[str, int, list[str]]],
    skipped_other: list[tuple[str, str]],
    skipped_evidence: list[tuple[str, str]],
    max_bytes: int,
    max_files: int,
    with_teacher: bool,
) -> str:
    """Erstellt die Einstiegsdatei 00_INDEX_UND_UEBERSICHT.md."""
    now = dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%d %H:%M UTC")
    total_bytes = sum(sz for _, sz, _ in generated_files)
    total_embedded = sum(len(items) for _, _, items in generated_files)

    lines = [
        "# Contextra — Gesamtprojekt-Kontext fuer NotebookLM (Master-Index)",
        "",
        f"- **Erstellt am:** {now}",
        f"- **Git-Commit:** `{commit_sha}`",
        f"- **Modus:** {'Lehrer-Vollpaket (inkl. API, Signaturen, Kopplung, Inventar, Git-Historie, Audits)' if with_teacher else 'Basis-Quellcode-Export'}",
        f"- **Exportierte Dateien:** {len(generated_files) + 1} (Limit: {max_files})",
        f"- **Max. Dateigroesse:** {max_bytes / (1024 * 1024):.2f} MB (NotebookLM-Limit: 5 MB)",
        f"- **Eingebettete Quelldateien/Abschnitte:** {total_embedded}",
        f"- **Ausgelassene Roh-/Binaerdateien:** {len(skipped_other) + len(skipped_evidence)}",
        f"- **Export-Gesamtgroesse (ohne Index):** {total_bytes / (1024 * 1024):.2f} MB",
        "",
        "## Empfohlene Start-Reihenfolge in NotebookLM",
        "",
        "1. `00a_LEHRER_LEITFADEN.md` — System-Prompt, 8-Stufen-Lehrplan & starke Fragen.",
        "2. `00b_CRATE_STECKBRIEFE_UND_ARCHITEKTUR.md` — Ringe, LoC, Mermaid-Graph & Modulbaeume.",
        "3. `00c_API_UEBERSICHT.md` & `00e_KOPPLUNG_UND_ABHAENGIGKEITEN.md` — Schnittstellen & Abhaengigkeiten.",
        "4. `01_ROOT_KONFIG_UND_DOKU.md` & `02_DOCS_ARCHITEKTUR_SPEC.md` — Normative Vertraege & Entscheidungen.",
        "5. Danach gezielt einzelne Crates (`10_CRATE_*.md` bis `24_CRATE_*.md`), Audits (`00i`) und Evidenz (`00h`, `04`).",
        "",
        "## Exportierte NotebookLM-Dateien",
        "",
        "| Datei | Groesse | Eintraege |",
        "|---|---:|---:|",
        "| `00_INDEX_UND_UEBERSICHT.md` | (diese Datei) | Index |",
    ]
    for filename, size_bytes, items in generated_files:
        lines.append(
            f"| `{filename}` | {size_bytes / (1024 * 1024):.2f} MB | {len(items)} |"
        )

    if skipped_other:
        lines.extend(
            [
                "",
                "## Ausgelassene Binaer- / Nicht-Text-Dateien (ausserhalb `evidence/`)",
                "",
                "| Pfad | Groesse | Grund |",
                "|---|---:|---|",
            ]
        )
        for rel, reason in skipped_other:
            sz = (ROOT / rel).stat().st_size
            lines.append(f"| `{rel}` | {sz:,} B | {reason} |")

    if skipped_evidence:
        lines.append("")
        lines.append(build_evidence_summary(skipped_evidence))

    return "\n".join(lines) + "\n"


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Erzeugt ein tiefes NotebookLM-Lehrer-Kontextpaket fuer Contextra."
    )
    parser.add_argument(
        "--out",
        type=Path,
        default=DEFAULT_OUT,
        help=f"Zielverzeichnis (Standard: {DEFAULT_OUT.relative_to(ROOT)})",
    )
    parser.add_argument(
        "--max-mb",
        type=float,
        default=DEFAULT_MAX_MB,
        help=f"Maximale Dateigroesse in MB (Standard: {DEFAULT_MAX_MB})",
    )
    parser.add_argument(
        "--max-files",
        type=int,
        default=DEFAULT_MAX_FILES,
        help=f"Maximale Anzahl erzeugter Markdown-Dateien (Standard: {DEFAULT_MAX_FILES})",
    )
    parser.add_argument(
        "--clean",
        action="store_true",
        help="Bestehende .md-Dateien im Zielverzeichnis vor dem Export loeschen.",
    )
    parser.add_argument(
        "--basis",
        action="store_true",
        help="Nur Basis-Quellcode/Doku exportieren (ohne 00a..00i Lehrer- und Analyse-Dateien).",
    )
    return parser.parse_args()


def main() -> int:
    args = parse_args()
    out_dir: Path = args.out if args.out.is_absolute() else ROOT / args.out
    max_bytes = int(args.max_mb * 1024 * 1024)
    with_teacher = not args.basis

    if max_bytes <= 100_000:
        print("FEHLER: --max-mb muss groesser als 0.1 sein.", file=sys.stderr)
        return 2
    if args.max_files < 2:
        print("FEHLER: --max-files muss mindestens 2 sein.", file=sys.stderr)
        return 2

    commit_sha = run_git(["rev-parse", "--short=12", "HEAD"])
    tracked = list_tracked_files()

    included_files: list[str] = []
    skipped_other: list[tuple[str, str]] = []
    skipped_evidence: list[tuple[str, str]] = []

    for rel in tracked:
        skip, reason = is_binary_or_skipped_text(rel)
        if skip:
            if rel.startswith("evidence/"):
                skipped_evidence.append((rel, reason))
            else:
                skipped_other.append((rel, reason))
        else:
            included_files.append(rel)

    generated: list[tuple[str, str, list[str]]] = []

    if with_teacher:
        print("Erzeuge didaktische Lehrer- und Analyse-Dateien ...", flush=True)
        generated.append(("00a_LEHRER_LEITFADEN.md", build_teacher_guide(commit_sha), ["Lehrer-Leitfaden"]))
        generated.append(
            (
                "00b_CRATE_STECKBRIEFE_UND_ARCHITEKTUR.md",
                build_crate_profiles(commit_sha),
                ["Crate-Steckbriefe & Mermaid"],
            )
        )
        generated.extend(run_existing_extractors(max_bytes, commit_sha))
        generated.extend(
            split_large_markdown(
                "00g_GIT_HISTORIE_UND_EVOLUTION",
                "Git-Historie & Entwicklungs-Evolution",
                build_git_history(commit_sha),
                max_bytes,
                commit_sha,
                "`git log`",
            )
        )
        generated.extend(
            split_large_markdown(
                "00h_EVIDENCE_METRIKEN_UND_JSON_AUSZUG",
                "Strukturierte Messwerte aus evidence/*.json",
                build_evidence_metrics_summary(tracked, commit_sha),
                max_bytes,
                commit_sha,
                "verfolgte `evidence/*.json`",
            )
        )
        generated.extend(
            split_large_markdown(
                "00i_QUALITAET_UND_SICHERHEITS_AUDITS",
                "Qualitaets-, Architektur- & Sicherheits-Audits",
                build_quality_audits(commit_sha),
                max_bytes,
                commit_sha,
                "Live-Ausgabe von `tools/audit/*` und `tools/checks/*`",
            )
        )

    groups = classify_groups(included_files)
    for base_name, title, rel_paths in groups:
        generated.extend(chunk_sections(base_name, title, rel_paths, max_bytes, commit_sha))

    total_files = len(generated) + 1  # + Master-Index
    if total_files > args.max_files:
        print(
            f"FEHLER: {total_files} Dateien erzeugt, Limit ist {args.max_files}. "
            "Erhoehe --max-mb oder gruppiere staerker.",
            file=sys.stderr,
        )
        return 1

    out_dir.mkdir(parents=True, exist_ok=True)
    if args.clean:
        for old_md in out_dir.glob("*.md"):
            old_md.unlink()

    stats: list[tuple[str, int, list[str]]] = []
    for filename, content, items in generated:
        target = out_dir / filename
        encoded = content.encode("utf-8")
        if len(encoded) > max_bytes:
            print(
                f"FEHLER: Datei {filename} ueberschreitet Limit ({len(encoded):,} > {max_bytes:,} B).",
                file=sys.stderr,
            )
            return 1
        target.write_bytes(encoded)
        stats.append((filename, len(encoded), items))

    index_content = build_index_markdown(
        commit_sha=commit_sha,
        generated_files=stats,
        skipped_other=skipped_other,
        skipped_evidence=skipped_evidence,
        max_bytes=max_bytes,
        max_files=args.max_files,
        with_teacher=with_teacher,
    )
    index_bytes = index_content.encode("utf-8")
    if len(index_bytes) > max_bytes:
        print(
            f"FEHLER: Indexdatei ueberschreitet Limit ({len(index_bytes):,} > {max_bytes:,} B).",
            file=sys.stderr,
        )
        return 1
    (out_dir / "00_INDEX_UND_UEBERSICHT.md").write_bytes(index_bytes)

    max_actual = max([len(index_bytes), *(sz for _, sz, _ in stats)])
    total_actual = len(index_bytes) + sum(sz for _, sz, _ in stats)
    print(f"OK: {total_files} Dateien nach {out_dir}")
    print(f"    Commit: {commit_sha}")
    print(f"    Modus: {'Lehrer-Vollpaket' if with_teacher else 'Basis'}")
    print(f"    Eingebettete Quelldateien: {len(included_files)}")
    print(f"    Ausgelassen: {len(skipped_other)} binaer/sonstige, {len(skipped_evidence)} evidence-Rohdaten")
    print(f"    Gesamtgroesse: {total_actual / (1024 * 1024):.2f} MB")
    print(f"    Groesste Datei: {max_actual / (1024 * 1024):.2f} MB (Limit: {args.max_mb:.2f} MB)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
