# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Contextra ist eine lokale Wissensschicht für LLMs und Agenten (Rust-Bibliothek `contextra`, Binary `contextra` mit CLI und Stdio-MCP-Server). Projektsprache in Code-Kommentaren, Doku und Commits ist Deutsch.

## Normative Quellen

Bei Widerspruch gilt die niedrigere Nummer (`docs/SPEC.md` §2):

1. `docs/SPEC.md` (MSA v4.4): vor jeder Änderung §1–§4 und §11 lesen, dazu den Abschnitt des Arbeitspakets (Lesekarte in §0). §6.9 (Commit- und Sichtbarkeitsmodell) geht älteren Abschnitten vor.
2. `docs/ENTSCHEIDUNGEN.md`: Entscheidungsregister `D-01`…`D-103`, Errata `E-xx`
3. `capabilities.toml`: Ring, Klasse und erlaubte interne Kanten (`may_depend_on`) je Crate; `tests/arch` prüft das
4. Code am HEAD mit grünen Tests

Die Herleitung der vertikalen Verschmelzung steht im Register (§1f, §1g), alle Befunde (`A-xx`, `SV-xx`, `BX-xx`, `AU-xx` …) in `docs/fehlerinventar.md`. SPEC Anhang A ist nur ein Verweis; Errata-Wortlaut steht allein im Register §1e. `docs/concepts/*` ist nur informativ.

**Veraltete Verweise:** SPEC, Register und Code-Kommentare nennen noch `AGENTS.md`, `TASKS.md`, `PLAN.md` und `scripts/verify.sh`. Diese Dateien gibt es nicht mehr. Die Verweise gelten als veraltet. Maßgeblich sind allein die aktuellen Dateien. `contextra-mvcc` ist kein Crate mehr; es liegt jetzt unter `crates/contextra-store/src/txn/`, der Loom-Test heißt dort `loom_txn`. Die `API.md` je Crate sind Crate-Doku (Rang 5).

## Befehle

Toolchain ist auf Rust 1.89.0 gepinnt (`rust-toolchain.toml`). `--locked` immer mitgeben, wie in der CI.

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

- Produktionscode behandelt Fehler über `Result` und `?` und greift über `get`/Iteratoren auf Elemente zu (Zero-Panic-Gate mit `-F`, siehe Befehle)
- `unsafe` gehört ausschließlich in `contextra-sys` und `contextra-simd`, jeder Block mit `// SAFETY:`
- Determinismus: Zeit über den `Clock`-Port, Zufall über `Rng`, Konfiguration als Parameter in die Kernlogik reichen, Maps als `BTreeMap` bzw. `ahash`/`twox-hash`
- Synchrone Locks vor jedem `.await` freigeben; Store-Lock-Rangordnung nach SPEC R-5 einhalten (wird unter `debug_assertions` geprüft)
- Neue `ContextraError`-Varianten am Ende anhängen
- Test-Features (`test-hooks`, `fault-injection`, `memory-only-storage`, `test-utils`) bleiben außerhalb des Release-Abhängigkeitsbaums von `contextra` (CI prüft das)
- Neue Crates nach SPEC §3.3 anlegen: `capabilities.toml` und SPEC §3.1 im selben Schritt synchron halten
- Jedes neue Gate einmal absichtlich rot laufen lassen (R-12)

Änderungen an `docs/SPEC.md`, `docs/ENTSCHEIDUNGEN.md`, `capabilities.toml`, `rust-toolchain.toml` und an den Benchmark-Baselines brauchen eine Rückfrage (`.claude/settings.json`).

## Arbeitsweise

Handle als Principal Rust Engineer (Systemprogrammierung, Durability, Concurrency). Entscheide Technisches selbst mit kurzer, verständlicher Begründung und schlage aktiv die bessere Lösung vor. Frage nach bei Produktentscheidungen, Datenverlustrisiko, Änderungen am Plattenformat und an geschützten Dateien.

### Ablauf

1. Befund am Code verifizieren (HEAD gilt, das Inventar dient als Hinweis) und Fertig-Kriterium festlegen.
2. Betroffene Tests als Baseline laufen lassen.
3. Fehler zuerst durch einen roten Test belegen.
4. Einfachste korrekte Lösung umsetzen, dann refaktorieren.
5. `fmt`, beide `clippy`-Läufe und Tests ausführen; Nebenläufiges wiederholt und mit Loom prüfen.
6. Kurz berichten: geändert, geprüft, ungeprüft, offen.

### Refactoring

- Im berührten Code jedes Optimierungspotenzial suchen: Duplikate, toter Code, überflüssige Abstraktionen und Allokationen, lange Funktionen, unklare Namen.
- Kleines direkt umsetzen, als eigener Commit mit durch Tests gesichertem, gleichem Verhalten.
- Großes oder Aufgabenfremdes mit Fundstelle, Nutzen und Risiko in `docs/fehlerinventar.md` eintragen.
- Einfachheit vor Cleverness; Abstraktionen ab dem zweiten Anwendungsfall; Performance durch Messung belegen.

### Pro-Patterns

- Fehler weitergeben oder sichtbar behandeln, besonders bei Schreiben und `fsync`.
- Erfolg erst nach dauerhafter Speicherung melden.
- Zusammengehörige Änderungen an Platte und Speicher auch bei Abbruch des Aufrufers zu Ende führen.
- Blockierende I/O in `spawn_blocking`, Store-Tasks über `StoreSpawner`.
- Puffer und Queues begrenzen, Rückstau weitergeben.
- Jedes Signal hat einen Empfänger, jede Funktion einen Aufrufer; Unfertiges liefert einen klaren Fehler.
- Ursachen beheben, Prüfschärfe und Gate-Grenzwerte beibehalten.
- Vorhandenes nutzen; neue Abhängigkeiten begründen.

### Isolation

- Eine Aufgabe je Sitzung, eigener Branch `claude/<name>` von `main`, Übernahme per Pull Request; parallel lokal mit eigenem `git worktree`.
- Nur eigene Änderungen bearbeiten; vor `stash -u`, `reset --hard`, `clean` und `push --force` nachfragen.
- Klein und lauffähig committen.

### Kontext

- Mit `rg` suchen, gezielt Zeilenbereiche lesen, lange Ausgaben in Dateien filtern.
- Alles in der Hauptsitzung erledigen.
- Projekt-Skills liegen in `.claude/skills/`; passenden Skill vor der Arbeit laden. Prüfhinweise kurz hier festhalten.

## Prüfhinweise

- Cloud-Sitzung ohne Zugriff auf Rust 1.89.0: `RUSTUP_TOOLCHAIN=stable` setzen und im Bericht angeben. `clippy`-Ergebnisse können dann von der CI abweichen.
- Stand 2026-12-08 (HEAD `de7e71e`, Rust 1.97, als root) schon ohne Änderungen rot: `no_direct_fs_in_production`, `no_untracked_spawn`, `read_path_audit::test_model_btreemap_reference_comparison`, `chaos_dropped_write` (vermutlich, weil root Schreibschutz umgeht). Nach Behebung hier streichen.

## Lokales Dev-MCP

`.mcp.json` bindet `tools/local-llm/ctx-llm` als MCP-Server `contextra-local-dev` ein (hybride Suche über Repo und Doku, Ollama auf `127.0.0.1:11435`). `./tools/local-llm/ctx-llm status` bzw. `search "<frage>"` funktionieren auch direkt.
