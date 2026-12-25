# CLAUDE.md

Contextra ist eine lokale, eingebettete DSGVO-RAG- und Retrieval-Engine in Rust (Bibliothek `contextra`, Binary `contextra` mit CLI und Stdio-MCP-Server). Physical AI: zurückgestellt, keine Zusage (`D-224`). Projektsprache in Code-Kommentaren, Doku und Commits ist Deutsch.

## Oberste Priorität: saubere Löschkette

Sichere, stabile, vollständige Löschung ohne Reste geht jeder anderen P0- und P1-Arbeit vor (`D-224`). Verbindliche Kriterien `L-1` bis `L-9`: `SPEC §9.2.1`; Reihenfolge der offenen Befunde: Wurzel-[`BACKLOG.md`](BACKLOG.md) „Löschkette“. Nie Erfolg ohne Nachweis, Ist und Soll trennen, Garantiegrenze (`SPEC §9.2` Nr. 7) nicht überschreiten.

## Git-Workflow

Jeder Implementierungsauftrag läuft in einem eigenen Worktree (`tools/cc/worktree.sh neu <kennung>`, `D-228`); integriert wird nur durch den Orchestrator als Fast-Forward nach `main`. Committen mit `git commit -- <eigene Pfade>`. Nach erledigten Aufgaben (integriert und geprüft) darf ohne Rückfrage gepusht werden; uncommittete fremde Änderungen bleiben unberührt und stehen dem Push nicht entgegen. Kein Force-Push.

## Einstieg

Zuerst Wurzel-[`BACKLOG.md`](BACKLOG.md), Abschnitt „Aufträge des Besitzers“: alle Aufträge, Stand und nächste Schritte.

1. `python3 tools/backlog.py <crate>` zeigt, was in einem Crate jetzt begonnen werden kann (ohne Argument: überall).
2. `BACKLOG.md` des Crates lesen: Aufgaben, Prüfbefehl, Wissen für Änderungen.
3. Parallel arbeitende Agenten: ein Agent je Crate, Regeln in der Wurzel-[`BACKLOG.md`](BACKLOG.md) unter „Parallel arbeiten“.

## Entscheidungen

Wer hier arbeitet, entscheidet selbst, wenn es dem Produkt hilft. Das gilt auch für SPEC, Entscheidungen, `capabilities.toml` und Toolchain, eine Rückfrage ist nicht nötig. Bedingungen: Befund am Code belegt, Grund steht in der Entscheidung, Code, SPEC, Entscheidung und Backlog ändern sich im selben Commit. Benchmark-Baselines ändern sich nur mit neuer Messung, nie um ein rotes Gate grün zu machen.

## Normative Quellen (3-Schichten-Doku, `D-179`)

Rangfolge bei Widerspruch (niedrigere Zahl gewinnt):

1. [`docs/SPEC.md`](docs/SPEC.md) (v10.3) — einziger stabiler Architektur-, Produkt- und Engineering-Vertrag (eingebettetes DSGVO-RAG, Löschkette zuerst).
2. [`docs/ENTSCHEIDUNGEN.md`](docs/ENTSCHEIDUNGEN.md) (Rev. 28) — Index, eine Datei je Entscheidung ab `D-180` bis `D-230` unter `docs/entscheidungen/`, ergänzt durch die verbindliche technische Implementierungsspezifikation [`docs/SPEC-IMPL-8R.md`](docs/SPEC-IMPL-8R.md) für **`O7 — Single-Truth-8R`**. Ältere Kennungen: `docs/entscheidungen/00-historische-kennungen.md` (Herleitungstexte entfernt, es gilt die SPEC).
3. [`capabilities.toml`](capabilities.toml) — Ringe und erlaubte Kanten (`may_depend_on`), geprüft durch `tests/arch`.
4. `BACKLOG.md` je Crate — offene Arbeit dieses Crates; [`BACKLOG.md`](BACKLOG.md) der Wurzel — Regeln, Verträge über mehrere Crates (`D-194`). Keine `PLAN.md` oder `HANDOFF.md`.
5. Code am HEAD mit grünen Tests sowie die automatisch generierte [`docs/WORKSPACE_MAP.md`](docs/WORKSPACE_MAP.md).
6. Beschreibend: `README.md` (Wurzel und je Crate), `tools/README.md`.
7. Informativ: `docs/research/` (Index [`docs/research/INDEX.md`](docs/research/INDEX.md)), `evidence/`.

**Aktualisierungsregel:** Keine neuen `PLAN.md`-, `HANDOFF.md`- oder Schatten-Auditdateien anlegen. Offene Arbeit gehört ausschließlich in die `BACKLOG.md` des betroffenen Crates. Nach Änderungen an `Cargo.toml` oder `capabilities.toml` immer `python3 tools/extract/generate_workspace_map.py` ausführen.

## Befehle

Toolchain ist auf Rust `1.89.0` gepinnt (`rust-toolchain.toml`). `--locked` immer mitgeben, wie in der CI.
Standardaufrufe knapp über `tools/cc/gate.sh fast|lint|test <filter>|arch|ci`, Details in `tools/README.md`.

**Speicher (Entwicklungsrechner: 10 GB RAM):** Cargo immer über `tools/cc/iso.sh <kommando>` starten, je Crate und mit Filter. Das Werkzeug lässt je nach freiem Speicher bis zu drei Läufe zugleich zu (Messungen und Zeitschranken: `ISO_ALLEIN=1`), begrenzt den Speicher und legt Testdaten auf die Platte statt ins tmpfs `/tmp`. Workspace-weite Läufe nur als Abschluss-Gate.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
# Zero-Panic- und Lock-Gate für Produktionscode (SPEC R-1, R-5, D-85): -F verbietet auch #[allow]
cargo clippy --workspace --lib --bins --locked -- -F clippy::unwrap_used -F clippy::expect_used -F clippy::panic -F clippy::indexing_slicing -F clippy::todo -F clippy::unimplemented -F clippy::unreachable -F clippy::await_holding_lock -F clippy::await_holding_refcell_ref -F clippy::string_slice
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

Nicht-`default-members` (`contextra-infer-http`, `contextra-bench`, `contextra-e2e`, `storebench`) laufen nur mit `--workspace` oder `-p`. Vollständige Crate-, Feature- und Abhängigkeitskarte: [`docs/WORKSPACE_MAP.md`](docs/WORKSPACE_MAP.md).

## Architektur (Kurzfassung)

- **Ringe (`SPEC §3`):** Abhängigkeiten zeigen nur nach unten; Ring 0 ist frei von `tokio` (normale Deps); `unsafe` nur in `contextra-sys`, `contextra-simd`.
- **Speicherkern (`SPEC §5`, `D-207`, `D-208`, `D-211`):** Finaler 1.0-Architekturentscheid ist **`O7 — Single-Truth-8R`** ([`docs/SPEC-IMPL-8R.md`](docs/SPEC-IMPL-8R.md)). Fremd-Engines (`O4`) sind eliminiert; `F2` (`redb`-Zeigerindex) bleibt ausschließlich schlafender Notfall-Fallback.
  - **Ist → Ziel 1.0 (`Single-Truth-8R`, `STORE_FORMAT = 8`, `MANIFEST` v3):** Reduktion des heutigen Kerns auf `MFW5`-WAL und `SSTable V5` als alleinige Datenwahrheit; vollständige Entfernung von `CSG2`/`ACT7` und `use_mmap`; atomares `MANIFEST` v3 (`BLAKE3`-Digests + `DurableFileWitness`); Lethe/FADE-Tombstone-Compaction + `keys/subjects.kdb` (`RESERVE 20/72/264 MiB`); ersetzbare `IndexCache`-Dateien (`Kind 4`, `Z-9`: `MandatorySync` vs. `RankingAsync`); synchroner `0-tokio`-Kern (`CommitActor`/`MaintActor`, `CommitTicket`, Compile-Time-`RankedMutex`, `<= 30.000 Prod-LoC` in `contextra-store/src`). Umsetzung streng nach dem VoI-gegateten Fünf-Phasen-Pfad (Phase 0 Messhygiene & VoI → Phase 1 Spur A Indizes/SIMD → Phase 2 Compliance → Phase 3 `Single-Truth-8R` & `0 tokio` → Phase 4 Verifikation & revidierte Abnahme `B-539`).
  - **Bedingte Eskalation (`D-207 §1.5`, `D-211`):** Bei reinem `AB-5`-Verstoß (`Block-WA ≥ 6,0×` mit bestandenem `AB-6`) greift inkrementelles `Blob-V6` (`docs/SPEC-IMPL-8R.md §11.2`). **Format 9S (`O2`, [`docs/Contextra-Store_Format_9S.md`](docs/Contextra-Store_Format_9S.md))** ist ausschließlich bedingter Fallback bei `≥ 2` strukturellen Defekten am eingefrorenen 8R-Prüfling, gemeinsamem Scheitern von `AB-5` + `AB-6` oder Phase-3-Aufwand `> 10 PW`; vorher entsteht kein Format-9S-Code.
  - Lesepfad: `O_DIRECT` + S3-FIFO (`D-196`) mit Laufzeit-`KernelCapabilities::probe` (Fallbacks für JetPack 6.x Linux 5.15 & 7.x Linux 6.8; formatneutraler `BufferedNoCache`-Fallback nach `EXP-3`), kein `mmap`.
- **Nähte & EPAG (`SPEC §2–§3`, `D-200`):** Alle Funktionen binden an den Kern über vier kanonische Nähte (`CommitApplier`+`_ctx.`, `QueryScope`+`SearchBudget`, `ErasureLayer`+`LayerScanner`, `I-FAS-2`-Sub-Handles). Historische Algorithmen werden strikt per EPAG wiederhergestellt; adaptive Module (`contextra-adapt`, 1.2) unterliegen der Schattenpflicht (`INV-ROB-8`).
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
4. **Backlog als Protokoll pflegen (`D-194`):** Das `BACKLOG.md` je Crate während größerer Aufgaben zwischendrin aktuell halten. Nach jeder abgeschlossenen Aufgabe die `BACKLOG.md` aller betroffenen Crates **und** die Wurzel-[`BACKLOG.md`](BACKLOG.md) überarbeiten und alles Wichtige für nachfolgende Implementierer festhalten (Ergebnis, Commit-Hash, verifizierte Tests/Messwerte, offene Reste, Schnittstellenänderungen). Keine separaten `HANDOFF.md`- oder `PLAN.md`-Dateien anlegen.
5. **Berichten:** Strikt trennen zwischen **Verifiziert**, **Statisch geprüft**, **Soll / Ziel** und **Ungeprüft**.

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

**Google Colab** (vollständig messen, Kompatibilität prüfen): `tools/bench/colab_bench.py` über den MCP-Server `colab-mcp`, Ablauf in [`tools/bench/README.md`](tools/bench/README.md).

## Kontext schonen

- Erst mit `rg` suchen, dann nur nötige Zeilenbereiche lesen.
- `tools/cc/lookup.sh <ID>` für einzelne Entscheidungs-IDs nutzen, statt alte Registerdateien komplett zu laden.
- Cargo-Ausgaben kurz halten (`--message-format=short`, `-q`, bei Fehlern `2>&1 | head -60`).
- Generierte Berichte nur nach `target/reports/` oder ins ignorierte `docs/kontext/` schreiben, nie einchecken (`D-119`).
