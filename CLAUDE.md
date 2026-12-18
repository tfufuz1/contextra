# CLAUDE.md

Contextra ist eine lokale, eingebettete Wissens-, Retrieval- und Physical-AI-Langzeitgedächtnis-Engine in Rust (Bibliothek `contextra`, Binary `contextra` mit CLI und Stdio-MCP-Server; ab 1.1 C-ABI `contextra-ffi`). Projektsprache in Code-Kommentaren, Doku und Commits ist Deutsch.

## Git-Workflow

Keine Branches und keine Worktrees anlegen. Alle Änderungen direkt auf `main` bearbeiten und mit `git commit -- <eigene Pfade>` committen. Gepusht wird nur, wenn keine fremden Änderungen im Arbeitsbaum liegen.

## Einstieg

1. `python3 tools/backlog.py <crate>` zeigt, was in einem Crate jetzt begonnen werden kann (ohne Argument: überall).
2. `BACKLOG.md` des Crates lesen: Aufgaben, Prüfbefehl, Wissen für Änderungen.
3. Parallel arbeitende Agenten: ein Agent je Crate, Regeln in der Wurzel-[`BACKLOG.md`](BACKLOG.md) unter „Parallel arbeiten“.

## Entscheidungen

Wer hier arbeitet, entscheidet selbst, wenn es dem Produkt hilft. Das gilt auch für SPEC, Entscheidungen, `capabilities.toml` und Toolchain, eine Rückfrage ist nicht nötig. Bedingungen: Befund am Code belegt, Grund steht in der Entscheidung, Code, SPEC, Entscheidung und Backlog ändern sich im selben Commit. Benchmark-Baselines ändern sich nur mit neuer Messung, nie um ein rotes Gate grün zu machen.

## Normative Quellen (3-Schichten-Doku, `D-179`)

Rangfolge bei Widerspruch (niedrigere Zahl gewinnt):

1. [`docs/SPEC.md`](docs/SPEC.md) (v10.1) — einziger stabiler Architektur-, Produkt- und Engineering-Vertrag (Dual-Purpose: DSGVO-RAG + Physical AI auf einem Kern).
2. [`docs/ENTSCHEIDUNGEN.md`](docs/ENTSCHEIDUNGEN.md) (Rev. 22) — Index, eine Datei je Entscheidung ab `D-180` bis `D-208` unter `docs/entscheidungen/`. Ältere Kennungen: `docs/entscheidungen/00-historische-kennungen.md` (Herleitungstexte entfernt, es gilt die SPEC).
3. [`capabilities.toml`](capabilities.toml) — Ringe und erlaubte Kanten (`may_depend_on`), geprüft durch `tests/arch`.
4. `BACKLOG.md` je Crate — offene Arbeit dieses Crates; [`BACKLOG.md`](BACKLOG.md) der Wurzel — Regeln, Verträge über mehrere Crates (`D-194`). Keine `PLAN.md` oder `HANDOFF.md`.
5. Code am HEAD mit grünen Tests sowie die automatisch generierte [`docs/WORKSPACE_MAP.md`](docs/WORKSPACE_MAP.md).
6. Beschreibend: `README.md` (Wurzel und je Crate), `tools/README.md`.
7. Informativ: `docs/physical-ai/` (historische Recherchen & Audit-Vorlagen, vollständig in `docs/SPEC.md` konsolidiert), `docs/research/` (Index [`docs/research/INDEX.md`](docs/research/INDEX.md)), `evidence/`.

**Aktualisierungsregel:** Keine neuen `PLAN.md`-, `HANDOFF.md`- oder Schatten-Auditdateien anlegen. Offene Arbeit gehört ausschließlich in die `BACKLOG.md` des betroffenen Crates. Nach Änderungen an `Cargo.toml` oder `capabilities.toml` immer `python3 tools/extract/generate_workspace_map.py` ausführen.

## Befehle

Toolchain ist auf Rust `1.89.0` gepinnt (`rust-toolchain.toml`). `--locked` immer mitgeben, wie in der CI.
Standardaufrufe knapp über `tools/cc/gate.sh fast|lint|test <filter>|arch|ci`, Details in `tools/README.md`.

**Speicher (Entwicklungsrechner: 10 GB RAM):** Cargo immer über `tools/cc/iso.sh <kommando>` starten, je Crate und mit Filter. Das Werkzeug lässt nur einen Lauf zugleich zu, begrenzt den Speicher und legt Testdaten auf die Platte statt ins tmpfs `/tmp`. Workspace-weite Läufe nur als Abschluss-Gate.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
# Zero-Panic-Gate für Produktionscode (SPEC R-1, D-85): -F verbietet auch #[allow]
cargo clippy --workspace --lib --bins --locked -- -F clippy::unwrap_used -F clippy::expect_used -F clippy::panic -F clippy::indexing_slicing -F clippy::todo -F clippy::unimplemented -F clippy::unreachable
cargo test --workspace --locked                                     # inkl. tests/arch
cargo test -p contextra-store --features fault-injection --test fault --locked
cargo test -p contextra-arch-tests --locked                         # Ring-, Unsafe- und Kanten-Gate
cargo deny check
```

Weitere CI- und Doku-Gates (Linux):

```sh
python3 tools/checks/erasure_gates.py --self-test && python3 tools/checks/erasure_gates.py
python3 tools/checks/check_no_global_faults.py --self-test && python3 tools/checks/check_no_global_faults.py
python3 tools/checks/bench_inventory_gate.py --self-test
python3 tools/checks/docs_consistency.py --self-test && python3 tools/checks/docs_consistency.py
python3 tools/extract/generate_workspace_map.py --check
tools/checks/check_git_hygiene.sh --self-test && tools/checks/check_git_hygiene.sh
tools/checks/check_release_without_fault_code.sh
# Loom
RUSTFLAGS="--cfg contextra_loom" cargo test -p contextra-store --locked --release --test loom_gate
```

Produkt-Abnahme `E2E-0`…`E2E-3` gegen das Release-Binary ohne Testfeatures (SPEC R-11, `tests/e2e/README.md`):

```sh
cargo build --release --locked -p contextra-cli
cargo test -p contextra-e2e --features acceptance --locked
```

Nicht-`default-members` (`contextra-graph`, `contextra-infer-http`, `contextra-bench`, `contextra-e2e`, `storebench`) laufen nur mit `--workspace` oder `-p`. Vollständige Crate-, Feature- und Abhängigkeitskarte: [`docs/WORKSPACE_MAP.md`](docs/WORKSPACE_MAP.md).

## Architektur (Kurzfassung)

- **Ringe (`SPEC §3`):** Abhängigkeiten zeigen nur nach unten; Ring 0 ist frei von `tokio` (normale Deps); `unsafe` nur in `contextra-sys`, `contextra-simd` (und ab 1.1 `contextra-ffi`).
- **Speicherkern (`SPEC §5`, `D-207`, `D-208`):** Zwei Kerne unterscheiden (Hybridlösung `H1`/`H3` verworfen; `F2` ausschließlich schlafender Notfall-Fallback).
  - **Ist (heutiger Kern, `STORE_FORMAT = 8`):** `contextra-engine` schreibt ausschließlich über `LsmStorage::submit_commit` (`MFW5`-WAL-Frame, atomare `CommitSeq`, `CSG2`-Segmente). Er wird in Phase 1 abgenommen (`D-207` Abschnitt 1.5, `B-539`). Erlaubt sind Befund-Korrekturen der Abnahme und formatunabhängige Spur-A-Korrekturen (`D-208`: `B-55b`, `B-546`, `B-547`, `B-549`), keine neuen Fachfunktionen und keine Format-9-Vorgriffe.
  - **Entwurf (neuer Kern, Zielformat 9):** ein Wert-Log als einzige Wahrheit, Schlüsselindex mit Zeigern, Superblock als einziger Publikationspunkt, Suchindizes als ersetzbarer Cache, kein `tokio` im Store. Kein Code dafür, bevor die Abnahme zum Neubau führt (`D-207` Wellen 0–3). Byte-Layouts und Signaturen nur nach `D-207` Abschnitt 3; Abweichungen zuerst dort ändern.
  - Lesepfad: `O_DIRECT` + S3-FIFO (`D-196`), kein `mmap`.
- **Dual-Purpose & EPAG (`SPEC §2–§8`, `D-180`, `D-200`):** B2B-DSGVO-RAG und Physical AI teilen sich denselben Kern über vier kanonische Nähte (`CommitApplier`+`_ctx.`, `QueryScope`+`SearchBudget`, `ErasureLayer`+`LayerScanner`, `I-FAS-2`-Sub-Handles). Historische Algorithmen werden strikt per EPAG wiederhergestellt; adaptive Module (`contextra-adapt`, 1.2) unterliegen der Schattenpflicht (`INV-ROB-8`).
- **Löschsemantik (`D-01`, `D-34`, `D-158`, `D-203`):** `delete` ist überall (Rust-API, MCP, künftig CLI) logisches Ausblenden (`Retired`); physische Bereinigung erfolgt über `erase(…, Purged)` (CLI: `contextra erase --stage purged`; der 0.x-Befehl `contextra delete` wird vor 1.0 als eindeutiges `contextra erase` vereinheitlicht). Kombiniert mit getrenntem Schlüsselmedium `keys/subjects.kdb` (`CryptoShred`) und zweistufigem `verify-erased`; `LegalHold` → `Restricted` + `Hold-DEK`. Garantiegrenze nach `SPEC §9.2` beachten.

## Harte Code-Regeln (SPEC §4)

- Kein `unwrap`/`expect`/`panic!`/`todo!`/`unreachable!`/Indexierung per `[]` im Produktionscode (`-F` verbietet auch `#[allow]`).
- `unsafe` nur in `contextra-sys` und `contextra-simd`, jeder Block mit `// SAFETY:`.
- Determinismus: Zeit nur über `Clock`, Zufall über `Rng`, kein `std::env::var` in Kernlogik, kein `std::collections::HashMap`/`HashSet` in Entscheidungslogik.
- Kein `.await` unter synchronem Lock; Lock-Rangordnung nach `SPEC §4 R-5` (im neuen Kern als Typparameter).
- Neue `ContextraError`-Varianten nur am Ende anhängen (`size_of <= 24`).
- Test-Features (`test-hooks`, `fault-injection`, `memory-only-storage`, `test-utils`) dürfen nie in den Release-Abhängigkeitsbaum von `contextra` gelangen.
- Jedes neue Gate einmal absichtlich rot laufen lassen (`R-12`).

## Ablauf je Aufgabe & Anti-Patterns

1. **Verstehen:** Befund direkt am Code prüfen (Doku nie ungeprüft übernehmen).
2. **Baseline & Test zuerst:** Betroffene Tests laufen lassen; bei Fehlern zuerst einen roten Test schreiben.
3. **Umsetzen & Prüfen:** Einfachste korrekte Lösung; `fmt`, beide `clippy`-Läufe, Tests mit `--locked` prüfen; bei Nebenläufigkeit mehrfach und unter Loom testen.
4. **Berichten:** Strikt trennen zwischen **Verifiziert**, **Statisch geprüft**, **Soll / Ziel** und **Ungeprüft**.

**Anti-Patterns:** Fehler verschlucken (`let _ =`, `.ok()`, nur `warn!`), Erfolg vor Dauerhaftigkeit melden, blockierende I/O auf dem Tokio-Executor, unbegrenzte Queues, Stubs die Erfolg vortäuschen, Tests abschwächen oder ignorieren.

## Werkzeuge: Code lesen, messen, prüfen

Einstieg ist `python3 tools/ctx.py` (ohne Argument: alle Aktionen; `<aktion> --help`: Optionen). Details in `tools/README.md`.

```sh
# Kontext ohne Quellcodezugriff
python3 tools/ctx.py doku                                          # alles nach docs/kontext/ (git-ignoriert)
python3 tools/ctx.py kontext --liste                               # vorhandene Crates
python3 tools/ctx.py kontext -c store --ebene api --stdout         # öffentliche Schnittstellen
python3 tools/ctx.py kontext -c store --ebene signaturen --stdout  # alle Typen und Signaturen
python3 tools/ctx.py kontext -c store --ebene voll --tests -o target/reports/kontext/store.md

# Orientierung
python3 tools/ctx.py backlog            # offene Arbeit
python3 tools/ctx.py crate --all        # Kennzahlen und Kanten je Crate
python3 tools/ctx.py kopplung           # Kopplungs-/Entkopplungsbericht
python3 tools/ctx.py funktionen         # Funktionsinventar (CSV + Markdown)
python3 tools/ctx.py karte              # docs/WORKSPACE_MAP.md erzeugen

# Audit
python3 tools/ctx.py panics             # Zero-Panic-Heuristik (verbindlich bleibt clippy -F)
python3 tools/ctx.py unsafe             # unsafe-Inseln (auch: unsafe-spur)
python3 tools/ctx.py ringe              # Abhängigkeitsringe (auch: budget)
python3 tools/ctx.py muster             # Mustersuche (auch: toter-code, toter-code-probe)

# Messen
python3 tools/ctx.py bench-doctor       # Gerät messbereit?
python3 tools/ctx.py bench-micro --crate store --bench wal_bench --profil laptop
python3 tools/ctx.py bench-scale --preset tiny
python3 tools/ctx.py bench-nacht --profil laptop --compare-prev --max-hours 8

# Prüfen
python3 tools/ctx.py checks             # alle schnellen Gates ohne Cargo
python3 -m unittest discover -s tools/tests
```

## Kontext schonen

- Erst mit `rg` suchen, dann nur nötige Zeilenbereiche lesen.
- `tools/cc/lookup.sh <ID>` für einzelne Entscheidungs-IDs nutzen, statt alte Registerdateien komplett zu laden.
- Cargo-Ausgaben kurz halten (`--message-format=short`, `-q`, bei Fehlern `2>&1 | head -60`).
- Generierte Berichte nur nach `target/reports/` oder ins ignorierte `docs/kontext/` schreiben, nie einchecken (`D-119`).
