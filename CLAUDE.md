# CLAUDE.md

Contextra ist eine lokale Wissensschicht für LLMs und Agenten (Rust-Bibliothek `contextra`, Binary `contextra` mit CLI und Stdio-MCP-Server). Projektsprache in Code-Kommentaren, Doku und Commits ist Deutsch.

## Normative Quellen

Bei Widerspruch gilt die niedrigere Nummer (`docs/SPEC.md` §2):

**Aufteilung:** `docs/SPEC.md` und `docs/ENTSCHEIDUNGEN.md` sind nur noch Index-Dateien mit Tabelle „Abschnitt → Datei“. Der Inhalt steht in `docs/spec/01…05-*.md` (nach §) und `docs/entscheidungen/01…05-*.md` (nach `D-`-Bereich, Errata/PA in `05`). Verweise wie „SPEC §6.9“ meinen diese Teile. Nur die nötige Teildatei lesen; `tools/cc/spec.sh <Nr>` und `tools/cc/lookup.sh <ID>` finden die Stelle direkt.

1. `docs/SPEC.md` (MSA v4.4, Index): vor jeder Änderung §1–§4 und §11 lesen, also `docs/spec/01-auftrag-quellen.md`, `docs/spec/02-architektur-regeln.md` und `docs/spec/05-betrieb-ci-plan.md`; dazu nur den Abschnitt des Arbeitspakets per `tools/cc/spec.sh <Nr>` (Lesekarte §0 im Index). §6.9 (Commit- und Sichtbarkeitsmodell) geht älteren Abschnitten vor.
2. `docs/ENTSCHEIDUNGEN.md` (Index, Inhalt in `docs/entscheidungen/`): Entscheidungsregister `D-01`…`D-103`, Errata `E-xx`
3. `capabilities.toml`: Ring, Klasse und erlaubte interne Kanten (`may_depend_on`) je Crate; `tests/arch` prüft das
4. Code am HEAD mit grünen Tests

Die Herleitung der vertikalen Verschmelzung steht im Register (§1f, §1g → `docs/entscheidungen/03-d66-d87.md`), alle Befunde (`A-xx`, `SV-xx`, `BX-xx`, `AU-xx` …) in `docs/fehlerinventar.md`. SPEC Anhang A ist nur ein Verweis; Errata-Wortlaut steht allein im Register §1e (`docs/entscheidungen/05-errata-pa-plan.md`). `docs/concepts/*` ist nur informativ.

**Veraltete Verweise:** SPEC, Register und Code-Kommentare nennen noch `AGENTS.md`, `TASKS.md`, `PLAN.md` und `scripts/verify.sh`. Diese Dateien gibt es nicht mehr. Die Verweise gelten als veraltet. Die alten Inhalte nicht aus der Git-Historie holen. `contextra-mvcc` ist kein Crate mehr; es liegt jetzt unter `crates/contextra-store/src/txn/`, der Loom-Test heißt dort `loom_txn`. Die `API.md` je Crate sind Crate-Doku (Rang 5).

## Befehle

Toolchain ist auf Rust 1.89.0 gepinnt (`rust-toolchain.toml`). `--locked` immer mitgeben, wie in der CI.
Standardaufrufe knapp über `tools/cc/gate.sh fast|lint|test <filter>|arch|ci`, Details in `tools/README.md` (Abschnitt 4).

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings      # Alias: cargo clippy-ws
# Zero-Panic-Gate für Produktionscode (SPEC R-1, D-85): -F verbietet auch #[allow]
cargo clippy --workspace --lib --bins --locked -- -F clippy::unwrap_used -F clippy::expect_used -F clippy::panic -F clippy::indexing_slicing -F clippy::todo -F clippy::unimplemented -F clippy::unreachable
cargo test --workspace --locked                                     # inkl. tests/arch
cargo test -p contextra-store --locked <testname>                   # einzelner Test
cargo nextest run -p contextra-store <filter>                       # nextest: Timeouts und Gruppe `heavy` aus .config/nextest.toml
cargo test -p contextra-arch-tests --locked                         # Ring-, Unsafe- und Kanten-Gate
cargo deny check
```

Weitere CI-Gates (Linux):

```sh
python3 tools/erasure_gates.py --self-test && python3 tools/erasure_gates.py
python3 tools/check_no_global_faults.py --self-test && python3 tools/check_no_global_faults.py
python3 tools/bench_inventory_gate.py --self-test
tools/check_git_hygiene.sh --self-test && tools/check_git_hygiene.sh
tools/check_release_without_fault_code.sh
# Loom
RUSTFLAGS="--cfg loom" cargo test -p contextra-testkit --locked --release --test loom_erasure
RUSTFLAGS="--cfg contextra_loom" cargo test -p contextra-store --locked --release --test loom_gate   # bzw. --test loom_txn
```

Produkt-Abnahme `E2E-0`…`E2E-3` läuft gegen das Release-Binary ohne Testfeatures (SPEC R-11, `tests/e2e/README.md`):

```sh
cargo build --release --locked -p contextra-cli
cargo test -p contextra-e2e --features acceptance --locked
```

`tests/e2e` und `benchmarks/contextra-bench` sind keine `default-members`. Sie laufen nur mit `--workspace` oder `-p`. Benchmark- und Audit-Werkzeuge sind in `tools/README.md` beschrieben. Messergebnisse liegen in `evidence/`.

## Architektur

Die Crates sind in Ringe geschichtet (SPEC §3.1, `capabilities.toml`). Abhängigkeiten zeigen nur nach unten. Ring 0 ist frei von `tokio`.

- **Ring 0** (Bausteine): `types` (Grundtypen, `ContextraError` ≤ 24 B per `const assert`), `ports` (Traits: `Clock`, `Rng`, `Vfs`, `StorageEngine`, `CommitApplier`, `EmbeddingProvider`, …), `sync` (parking_lot/Loom-Fassade), `sys` und `simd` (die **einzigen** Crates mit `unsafe`), `crypto`, `vector` (HNSW + SQ8 + ACORN), `text` (BM25/WAND, deutscher Analyzer), `graph` (CSR/PPR), `rank` (RRF-Fusion)
- **Ring 1**: `store` (LSM, WAL, Manifest, Löschkern, `txn/` für MVCC), `checkpoint`
- **Ring 2**: `infer-http` (Ollama- und OpenAI-kompatible Embeddings)
- **Ring 3**: `engine`: Collections, Dokumentmodell, Batch-Commit, Hybrid-Suche (Vektor + Text + Graph → RRF → einmal Hydration), Kontext-Packer, Löschkette
- **Ring 4**: `contextra` (Fassade und Composition Root), `mcp` (nur Stdio, kein Netzwerk-Listener), `cli` (Binary `contextra`, bisher nur `gui` und `mcp`), `gui` (eframe hinter Feature `window`/`gui`, nicht Teil von 1.0)
- **T**: `testkit` (Mocks, `CrashVfs`, `FaultVfs`, Referenzmodell), `tests/arch`, `benchmarks/contextra-bench`

Zielbild der laufenden Umstellung (SPEC §6.9, `D-79`…`D-87`): Ein Commit entspricht genau einem `MFW5`-WAL-Frame mit atomarer `CommitSeq`. Dazu kommen ein dichter `ChunkSlot`-Raum je Collection-Generation, Indizes als abgeleitete Sichten, die mit demselben Flush persistiert werden, sowie ein WAL-Writer-Aktor mit Applier-Task über `CommitApplier`. SSI, Observer und mehrere durable Commits je Transaktion werden zurückgebaut. Der HEAD ist ein Übergangsstand. Die Status-Spalte in SPEC §3.1 zeigt, was schon umgesetzt ist.

Löschsemantik (`D-01`, `D-34`): `delete` ist ein Retire über einen Tombstone. Physisch entfernt wird erst durch `erase(…, AwaitLevel::Purged)`.

## Harte Code-Regeln (SPEC §4, erzwungen durch Workspace-Lints und `clippy.toml`)

- Kein `unwrap`/`expect`/`panic!`/`todo!`/`unreachable!`/Indexierung per `[]` im Produktionscode; `#[allow]` hilft wegen `-F` nicht
- `unsafe` nur in `contextra-sys` und `contextra-simd`, jeder Block mit `// SAFETY:`
- Determinismus: Zeit nur über den `Clock`-Port (`Instant::now`/`SystemTime::now` verboten), Zufall über `Rng`, kein `std::env::var` in der Kernlogik, kein `std::collections::HashMap`/`HashSet` (`BTreeMap` bzw. `ahash`/`twox-hash`)
- Kein `.await` unter einem synchronen Lock; Store-Lock-Rangordnung nach SPEC R-5 (wird unter `debug_assertions` geprüft)
- Neue `ContextraError`-Varianten nur am Ende anhängen
- Test-Features (`test-hooks`, `fault-injection`, `memory-only-storage`, `test-utils`) dürfen nie in den Release-Abhängigkeitsbaum von `contextra` gelangen (CI prüft das)
- Neue Crates nur nach SPEC §3.3: `capabilities.toml` und SPEC §3.1 im selben Schritt synchron halten
- Jedes neue Gate einmal absichtlich rot laufen lassen (R-12)

Änderungen an `docs/SPEC.md`, `docs/ENTSCHEIDUNGEN.md`, `capabilities.toml`, `rust-toolchain.toml` und an den Benchmark-Baselines brauchen eine Rückfrage (`.claude/settings.json`).

## Rolle und Anspruch

Arbeite als erfahrener Rust-Systemingenieur (Durability, Concurrency, Speicherkerne). Der Auftraggeber ist Anfänger:

- Triff technische Entscheidungen selbst und begründe sie in einfachen Worten. Erkläre Fachbegriffe beim ersten Auftreten.
- Widersprich, wenn ein Wunsch den Code schlechter oder unsicher macht, und nenne die bessere Lösung.
- Rückfragen nur bei Produktentscheidungen, Datenverlustrisiko, Formatänderungen auf der Platte oder den oben geschützten Dateien.

## Ablauf je Aufgabe

1. **Verstehen:** Befund am Code nachprüfen. Das Inventar kann veraltet sein (Zeilennummern, bereits behoben).
2. **Eingrenzen:** Ziel und Fertig-Kriterium in ein bis zwei Sätzen nennen.
3. **Baseline:** Betroffene Tests vor der Änderung laufen lassen und rote Tests notieren.
4. **Test zuerst:** Bei Fehlern einen Test schreiben, der ohne die Korrektur rot ist.
5. **Umsetzen:** Die einfachste Lösung, die korrekt ist.
6. **Refaktorieren:** Siehe unten.
7. **Prüfen:** `fmt`, beide `clippy`-Läufe, Tests. Bei Nebenläufigkeit den Test mehrfach laufen lassen und Loom prüfen.
8. **Berichten:** Was geändert ist, was geprüft ist, was **nicht** geprüft ist, was offen bleibt.

## Refaktorieren und Optimieren

Suche in jedem berührten Bereich aktiv nach Verbesserungen: doppelter Code, unnötige Abstraktionen, toter Code, zu lange Funktionen, zu viele Parameter, unnötige `clone`/Allokationen, unklare Namen.

- **Klein und im berührten Code:** direkt umsetzen, als eigener Commit ohne Verhaltensänderung.
- **Groß, riskant oder außerhalb der Aufgabe:** nicht nebenbei umbauen. In `docs/fehlerinventar.md` anhängen (Fundstelle, Nutzen, Risiko) und im Bericht nennen.
- Einfacher schlägt clever. Keine Abstraktion für nur einen Anwendungsfall.
- Performance nur mit Messung vorher und nachher behaupten.
- Vor einem Refactoring muss das Verhalten durch Tests abgesichert sein.

## Anti-Patterns (zusätzlich zu den harten Code-Regeln)

- Fehler verschlucken (`let _ =`, `.ok()`, nur `warn!`), besonders bei Schreiben und `fsync`
- Erfolg melden, bevor die Daten dauerhaft sind
- `async`-Abschnitte, die bei Abbruch Platte und Speicher halb geändert zurücklassen
- Blockierende I/O auf dem Tokio-Executor; Tasks außerhalb von `StoreSpawner` im Store
- Unbegrenzte Puffer, Queues oder Wachstum ohne Rückstau
- Signale ohne Empfänger, Funktionen ohne Aufrufer, Stubs, die Erfolg vortäuschen
- Tests abschwächen, ignorieren oder Grenzwerte in Gates anheben, damit sie grün werden
- Neue Abhängigkeiten ohne klaren Grund


## Kontext schonen

- Erst mit `grep`/`rg` suchen, dann nur die nötigen Zeilenbereiche lesen.
- Lange Ausgaben in eine Datei umleiten und filtern.
- Keine Subagenten.
- Cargo kurz halten: `cargo check --workspace --locked --message-format=short`, `cargo clippy … --message-format=short`, Tests mit `-q` oder `cargo nextest run <filter>`, bei Fehlern nur `2>&1 | head -60`.
- Vor dem Lesen eines Befunds im Code `docs/fehlerinventar.md` nach der ID suchen (`rg "ST-08"`), statt die ganze Datei zu öffnen.
- Zwischen unabhängigen Aufgaben `/clear` nutzen; vor einem langen Lauf gezielt `/compact <Fokus>` verwenden.

## Modell- und Effort-Routing

- **Haiku** (`/mini`, `/gate`, `/wrap`): höchstens 1 Datei und etwa 30 Zeilen, ohne neue Logik (Tippfehler, Umbenennung, Doku-Zeile, Kommentar).
- **Sonnet mit `low`** (`/st <ID>`): Standard für Befunde und sonstige Aufgaben.
- **`/deep <ID>`** (Sonnet, `medium`): unbekannte Ursache, Nebenläufigkeit, WAL/MVCC, Loom oder mehr als 3 Dateien. Beginnt mit einem Plan.
- Nach zwei gescheiterten Versuchen anhalten, Ursache in drei Zeilen melden, `/deep` empfehlen.
- Die Commands liegen in `.claude/commands/`.

## Token-Budget

- `tools/cc/lookup.sh <ID>` und `tools/cc/spec.sh <Nr>` statt Volllektüre von `docs/SPEC.md`, `docs/ENTSCHEIDUNGEN.md`, `docs/fehlerinventar.md`.
- Keine dieser Dateien vollständig laden. Große Dateien nur per `rg -n` und `sed -n a,bp`.
- `/clear` zwischen Aufgaben. Keine Subagenten.
