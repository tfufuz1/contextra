# CLAUDE.md — Contextra

Contextra ist ein Rust-Workspace (Edition 2021, MSRV 1.89, `MIT OR Apache-2.0`) für eine eingebettete, durable Speicher- und Abrufmaschine für RAG-Agenten. Diese Datei ist die Arbeitsanweisung für Claude im gesamten Repository. Repository-weite Regeln für alle Agenten stehen in `AGENTS.md`, crate-spezifische in `crates/<crate>/AGENTS.md`, die Norm in `docs/SPEC.md`.

## 1. Quellen und Rangfolge

Bei Widerspruch gewinnt die niedrigere Nummer (`docs/SPEC.md` §2):

1. `docs/SPEC.md` — Master-Spezifikation (normativ).
2. `capabilities.toml` — Ring, Klasse, Reife, erlaubte interne Abhängigkeiten.
3. Code am HEAD mit grünen Tests — Ist-Zustand.
4. Detailspezifikationen — Index mit Status in `docs/README.md`.
5. Generierte Berichte — nur informativ.

Abweichungen werden nicht stillschweigend korrigiert. Ein Erratum ist ein Eintrag in `docs/SPEC.md` Anhang A mit Begründung und Beleg (`Datei:Zeile`).

## 2. Arbeitsregeln

- Kontext sparen: mit `rg` oder `grep` gezielt suchen und mit `sed -n` lesen. Große Dateien nie vollständig laden, insbesondere `docs/CONTEXTRA_INTERFACE_SPECIFICATION.md` (rund 8 000 Zeilen, generiert) und `docs/crate-coupling-report.md`.
- Immer nur ein Arbeitspaket bearbeiten und vollständig abschließen, bevor das nächste beginnt.
- Vor jeder Änderung `git rev-parse HEAD` prüfen. Die Dokumente nennen unterschiedliche HEADs; siehe `docs/README.md` §3.
- Persistenzformate sind bindend: SSTable V4, WAL, Manifest, HNSW-Header und Schlüsselformate ändern sich nur mit Migration, Kompatibilitätstest und Fixture.
- Keine neue interne Abhängigkeit ohne gleichzeitige Aktualisierung von `capabilities.toml`, `docs/SPEC.md` §3.1 und Anhang A.
- `unsafe` ist nur in den Inseln `contextra-sys` und `contextra-simd` erlaubt; jeder Block braucht `// SAFETY:`.
- Produktionscode ohne `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, `dbg!` und ohne Indexierung über `[]` (Workspace-Lints). Tests dürfen `unwrap` und `expect`.
- Keine Sperren über `.await`-Punkte.
- Fail-closed: Fehler führen zu einem sauberen Abbruch, nie zu einem stillen Teilerfolg.

## 3. Umgebung (in dieser Sandbox geprüft, 29.11.2026)

**Toolchain.** `rust-toolchain.toml` pinnt `1.89.0`. Der rustup-Download schlägt fehl, weil `static.rust-lang.org` nicht erreichbar ist (`unsuccessful tunnel`). Installiert ist `stable` (cargo 1.97.0). Bis der Pin erfüllbar ist, Befehle so ausführen:

```bash
export RUSTUP_TOOLCHAIN=stable
```

Geprüft: `cargo check -p contextra-types --locked` (rund 24 s) und `cargo test -p contextra-rank --locked` laufen grün.

**MSRV 1.89 ist damit nicht abgedeckt.** Der Weg über conda-forge aus `docs/SPEC.md` §10.1 ist vorgesehen. `conda.anaconda.org` antwortet, der Download von `micromamba-2.3.0` liefert HTTP 200. Der vollständige Solve für `rust=1.89` ist in dieser Session nicht durchgeführt worden:

```bash
mkdir -p $HOME/mm && curl -sSfL https://conda.anaconda.org/conda-forge/linux-64/micromamba-2.3.0-0.tar.bz2 | tar -xj -C $HOME/mm bin/micromamba
MAMBA_ROOT_PREFIX=$HOME/mamba $HOME/mm/bin/micromamba create -y -q -p $HOME/rust189 -c conda-forge rust=1.89
export PATH=$HOME/rust189/bin:$PATH
```

**Netz.** Ausgehender Traffic läuft über den Agent-Proxy. Erreichbar in dieser Session: `index.crates.io`, `conda.anaconda.org`, GitHub (Klon). Bei 403 oder 407 nicht umgehen, sondern das gesperrte Ziel melden. Zertifikatsfehler werden über `/root/.ccr/ca-bundle.crt` gelöst, nie durch Abschalten der Prüfung.

**Cargo-Alias.** `.cargo/config.toml` definiert `xtask`, das Paket `xtask` existiert nicht. Den Alias nicht verwenden.

**CI.** Vorhanden ist nur `.github/workflows/erasure-gates.yml` (Erasure-Gates, Testkit, Loom, Feature-Grenze). Die `ci_class = 'pr'`-Angaben im Manifest werden für die übrigen Crates nicht automatisch durchgesetzt. Die Tests deshalb lokal ausführen.

## 4. Befehle

| Zweck | Befehl |
| --- | --- |
| Workspace-Metadaten | `cargo metadata --no-deps --locked` |
| Build | `cargo build --workspace --locked` |
| Tests eines Crates | `cargo test -p <crate> --locked` |
| Alle Tests | `cargo test --workspace --locked` |
| Lints | `cargo clippy -p <crate> --all-targets -- -D warnings` |
| Lizenzen und Advisories | `cargo deny check` |
| Erasure-Gates (wie CI) | `python3 tools/erasure_gates.py --self-test && python3 tools/erasure_gates.py` |
| MCP-Launcher | `cd crates/contextra-mcp/python && python3 -m pytest tests/` |
| Loom-Modell | `RUSTFLAGS="--cfg loom" cargo test -p <crate> --test loom_<name> --locked` |

Vor allen cargo-Befehlen `RUSTUP_TOOLCHAIN=stable` setzen, solange der 1.89-Pin nicht erfüllbar ist.

## 5. Bekannte Befunde (HEAD `d5fa77f`)

Vollständige Liste als Errata in `docs/SPEC.md` Anhang A (Einträge `E-DOC-…`). Die wichtigsten:

- **Fehlschlagender Test:** `contextra-testkit`, `invariant_coverage::every_invariant_test_id_exists_or_is_pending`, liest `docs/erasure/13-contextra-testkit.md`. Die Datei fehlt (`crates/contextra-testkit/tests/invariant_coverage.rs:18,121`). Den Pfad nicht auf eine andere Datei umbiegen.
- **Fehlende Referenzdokumente:** `docs/erasure/00–14`, `docs/REDUCTION_SPEC.md` (`tests/arch/src/lib.rs:10`), `docs/specs/CONTEXTRA_SPEC_v2.md` (Kommentare in store und vector), `ARCHITECTURE.md`, `CONSTITUTION.md`, `VETOES.md`, `PLAN.md`. Die Lesekarte in `docs/SPEC.md` §0 verweist darauf.
- **Veraltete Verweise:** `docs/SPEC.md` §7.7 wird in `crates/contextra-sys` zitiert, existiert aber nicht. Die Lesekarte in §0 nennt für Vector und Store Dokumente, die laut ihrem eigenen Kopf überholt sind.
- **Reife-Widersprüche:** `contextra-rank` (Modul-Doku „Experimentell / Aktiv“ gegen Manifest `stable`) und `contextra-durable-fs` (README „Stabil“ gegen Manifest `beta`). Es gilt das Manifest.
- **Drift Manifest ↔ SPEC §3.1** (E-12): z. B. `contextra-vector` erlaubt im Manifest zusätzlich `crypto`; `contextra-sync` fehlt in §3.1 ganz.
- **Feature-Doppelung:** `auto-extraction-opt-out` in `contextra-types` und `contextra-engine`.

## 6. Konventionen

- Doku auf Deutsch. Code-Identifier, Fehlercodes und Log-Texte bleiben so, wie sie im bestehenden Code stehen.
- Neue Doku-Dateien in kebab-case mit dem Metadaten-Block aus `docs/README.md` §2.
- Commit-Betreffzeile kurz und im Imperativ, mit Bereichspräfix (`docs:`, `fix(store):`, `chore:`). Die bisherige Historie gibt wenig her (im Klon nur `Shell-Commit`), die Präfixe sind daher eine Empfehlung.
- Keine rechtlichen Compliance-Aussagen im Code oder in der Dokumentation.
- Keine echten personenbezogenen Daten in Tests oder Benchmarks.

## 7. Leseweg für eine Aufgabe

1. Diese Datei, dann `AGENTS.md` und `crates/<crate>/AGENTS.md` des betroffenen Crates.
2. `docs/SPEC.md` §0 (Lesekarte), §1 bis §4 und §10, dazu der Abschnitt zur eigenen Aufgabe.
3. Detaildokumente nur an der genannten Stelle, mit `sed -n` oder `rg`.
