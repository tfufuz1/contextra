# CLAUDE.md

Contextra ist eine lokale Wissensschicht für LLMs und Agenten (Rust-Bibliothek `contextra`, Binary `contextra` mit CLI und Stdio-MCP-Server). Projektsprache in Code-Kommentaren, Doku und Commits ist Deutsch.

## Git-Workflow

Keine Branches und keine Worktrees anlegen. Alle Änderungen direkt auf `main` bearbeiten, committen und pushen.

## Normative Quellen

Rangfolge bei Widerspruch (SPEC §2, `D-106`); die niedrigere Nummer gilt. Rang 0, vor der Liste: `docs/PRODUKTSPEZIFIKATION.md` (Produktentscheidungen, Gates, Phasen 0–6; Register Teil 10, `D-153`…`D-170`).

1. `docs/SPEC.md` (MSA v5.0, Index) mit `docs/spec/01…05-*.md`. Vor jeder Änderung §1–§4 und §11 lesen (`01-auftrag-quellen.md`, `02-architektur-regeln.md`, `05-betrieb-ci-plan.md`), dazu den Abschnitt des Arbeitspakets per `tools/cc/spec.sh <Nr>`. §6.9 geht älteren Abschnitten vor.
2. `docs/ENTSCHEIDUNGEN.md` (Index) mit `docs/entscheidungen/01…09-*.md`: `D-01`…`D-148`, Errata `E-xx`, Widersprüche `W-xx`. Rev. 13 steht in Teil 6 (Entscheidungen), 7 (Widersprüche), 8 (Abdeckung, Bericht), 9 (`capabilities`-Diff). Ersetzte Einträge tragen „ersetzt durch D-1xx“; Kennungen werden nie neu vergeben.
3. `capabilities.toml`: Ring und erlaubte Kanten (`may_depend_on`); `tests/arch` prüft das. Soll-Stand in Register Teil 9.
4. `PLAN.md` im Verzeichnis jedes Crates (auch `tests/arch`, `tests/e2e`, `benchmarks/contextra-bench`): Umsetzungsschritte, Gates, Abhängigkeiten.
5. Code am HEAD mit grünen Tests.
6. `API.md`, `README.md` je Crate (generiert bzw. beschreibend).
7. Informativ: `docs/concepts/*`, `docs/research/*` (Übersicht `docs/research/INDEX.md`), `evidence/`.

**PLAN.md-Regel:** Arbeit an einem Crate beginnt mit dem nächsten offenen Schritt in §10 seiner `PLAN.md`. Test zuerst wie dort genannt. Nach dem Schritt §3 (Status E/C/T/M) und §15 (Änderungsprotokoll) aktualisieren; berührt der Schritt eine Kante aus §14, auch die `PLAN.md` des Partners. Widerspricht ein Plan der SPEC oder dem Register, gilt der höhere Rang; den Plan im selben Commit korrigieren.

Alle Befunde (`A-xx`, `ST-xx`, `BX-xx`, `AU-xx` …) stehen in `docs/fehlerinventar.md`, jeder mit Entscheidung und Arbeitspaket. `contextra-mvcc` ist kein Crate mehr (heute `crates/contextra-store/src/txn/`, Loom-Test `loom_txn`). Ältere Texte nennen Steuerdateien, die es nicht mehr gibt; diese Verweise gelten als veraltet, die alten Inhalte nicht aus der Git-Historie holen.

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
python3 tools/docs_consistency.py --self-test && python3 tools/docs_consistency.py   # Doku-Konsistenz (Rev. 13)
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

Ringe nach SPEC §3.1; Abhängigkeiten zeigen nur nach unten, Ring 0 ist frei von `tokio`, `unsafe` nur in `sys` und `simd`. Zielbild ist SPEC §6.9: ein Commit = ein `MFW5`-WAL-Frame mit atomarer `CommitSeq`, dichter `ChunkSlot`-Raum je Collection-Generation, Indizes als abgeleitete Sichten über `CommitApplier`. Der HEAD ist ein Übergangsstand; die Engine schreibt noch über den Altpfad (`begin_transaction`). Keine neuen Aufrufer dieses Altpfads (`D-118`).

| Crate | Ring | Disposition (Rev. 13) | Erstes WP |
| --- | --- | --- | --- |
| `types`, `ports`, `crypto`, `vector`, `text` | 0 | umbauen | `F1.3` / `V3E` / `F1.1` / `V1` / `V1` |
| `sys`, `simd` | 0 | behalten (einzige `unsafe`-Inseln) | `F0.5` / `F1.1` |
| `sync` | 0 | verschmelzen in `store` | `V3R` |
| `rank` | 0 | verschmelzen in `engine` | `V1` |
| `graph` | 0 | behalten, optional, Default aus | `V5` |
| `store` | 1 | umbauen (WAL, LSM, Aktor, Löschkern) | `V0` |
| `checkpoint` | 1 | umbauen (Schreiben nur über `sys`) | `F1.5` |
| `infer-http` | 2 | umbauen (Provider-Fabrik, ohne LLM-Module) | `F0.2` |
| `ingest` | 2 | in den Workspace aufnehmen, einziger Chunker | `F0.6` |
| `engine` | 3 | umbauen (Commit über `submit_commit`, `QueryScope`) | `V3E` |
| `contextra` | 4 | Fassade und Composition Root | `F0.2` |
| `mcp` | 4 | umbauen (Stdio, drei Rechte-Stufen) | `F1.8` |
| `cli` | 4 | ausbauen (Binary `contextra`) | `F0.2` |
| `gui` | 4 | nach 1.0, aus dem Workspace | `F1.9` |
| `testkit`, `tests/arch`, `tests/e2e`, `contextra-bench` | T | behalten | `V0` / `F0.5` / `F0.4` / `V1` |

Reihenfolge der Arbeitspakete: SPEC §11 (`D-115`). Löschsemantik (`D-01`, `D-34`): `delete` ist ein Retire über einen Tombstone; physisch entfernt wird erst durch `erase(…, AwaitLevel::Purged)`.

## Harte Code-Regeln (SPEC §4, erzwungen durch Workspace-Lints und `clippy.toml`)

- Kein `unwrap`/`expect`/`panic!`/`todo!`/`unreachable!`/Indexierung per `[]` im Produktionscode; `#[allow]` hilft wegen `-F` nicht
- `unsafe` nur in `contextra-sys` und `contextra-simd`, jeder Block mit `// SAFETY:`
- Determinismus: Zeit nur über den `Clock`-Port (`Instant::now`/`SystemTime::now` verboten), Zufall über `Rng`, kein `std::env::var` in der Kernlogik, kein `std::collections::HashMap`/`HashSet` (`BTreeMap` bzw. `ahash`/`twox-hash`)
- Kein `.await` unter einem synchronen Lock; Store-Lock-Rangordnung nach SPEC R-5 (wird unter `debug_assertions` geprüft)
- Neue `ContextraError`-Varianten nur am Ende anhängen
- Test-Features (`test-hooks`, `fault-injection`, `memory-only-storage`, `test-utils`) dürfen nie in den Release-Abhängigkeitsbaum von `contextra` gelangen (CI prüft das)
- Neue Crates nur nach SPEC §3.3: `capabilities.toml` und SPEC §3.1 im selben Schritt synchron halten
- Jedes neue Gate einmal absichtlich rot laufen lassen (R-12)

Änderungen an `docs/SPEC.md`, `docs/spec/*`, `docs/ENTSCHEIDUNGEN.md`, `docs/entscheidungen/*`, `capabilities.toml`, `rust-toolchain.toml` und an den Benchmark-Baselines brauchen eine Rückfrage (`.claude/settings.json`).

## Rolle und Anspruch

Arbeite als erfahrener Rust-Systemingenieur (Durability, Concurrency, Speicherkerne):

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
- Breite Suche und Gate-Läufe an die Haiku-Agenten `scout` bzw. `gate` geben; nur deren Zusammenfassung landet im Kontext.
- Cargo kurz halten: `cargo check --workspace --locked --message-format=short`, `cargo clippy … --message-format=short`, Tests mit `-q` oder `cargo nextest run <filter>`, bei Fehlern nur `2>&1 | head -60`.
- Vor dem Lesen eines Befunds im Code `docs/fehlerinventar.md` nach der ID suchen (`rg "ST-08"`), statt die ganze Datei zu öffnen.
- Zwischen unabhängigen Aufgaben `/clear` nutzen; vor einem langen Lauf gezielt `/compact <Fokus>` verwenden.

## Modell- und Effort-Routing

**Planer/Umsetzer:** Die Hauptsitzung (Sonnet 5.5, `low`) plant und schreibt keinen Produktionscode. Umsetzung über den Agenten `impl` (Haiku 5.5, `medium`, isolierter Kontext, ohne CLAUDE.md, mit Skill `rust-rules`), Übergabe nach Skill `brief`. `impl` bekommt nie `store`/txn/WAL/Loom/`unsafe`/Locks oder mehr als 3 Dateien; dafür `/deep`. PLAN.md-Schritte über Skill `/plan-step <crate>`.

- **Haiku** (Agent `impl` über `/mini`; Agent `gate` über `/gate`; `/wrap`): bei `/mini` höchstens 1 Datei und etwa 30 Zeilen, ohne neue Logik (Tippfehler, Umbenennung, Doku-Zeile, Kommentar).
- **Sonnet mit `low`** (`/st <ID>`): Standard für Befunde und für einen `PLAN.md`-Schritt der Größe S oder M.
- **`/deep <ID>`** (Sonnet, `medium`): unbekannte Ursache, Nebenläufigkeit, WAL/MVCC, Loom, mehr als 3 Dateien oder ein `PLAN.md`-Schritt der Größe L (z. B. `V3E`). Beginnt mit einem Plan.
- Nach zwei gescheiterten Versuchen anhalten, Ursache in drei Zeilen melden, `/deep` empfehlen.
- Commands in `.claude/commands/`, Agenten in `.claude/agents/`, Skills in `.claude/skills/`, Hook-Skripte in `.claude/hooks/`.

## Token-Budget

- `tools/cc/lookup.sh <ID>` und `tools/cc/spec.sh <Nr>` statt Volllektüre von `docs/SPEC.md`, `docs/ENTSCHEIDUNGEN.md`, `docs/fehlerinventar.md`.
- Keine dieser Dateien vollständig laden. Große Dateien nur per `rg -n` und `sed -n a,bp`.
- `/clear` zwischen Aufgaben. Nur die Agenten `scout`, `impl`, `gate` (`.claude/agents/`), keine Verschachtelung.
