# AGENTS.md — `contextra-text`

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Crate-spezifische Sync- & Governance-Regeln. Ergänzen `/AGENTS.md` und `/CLAUDE.md`.
> Norm-Rangfolge (`docs/SPEC.md` §2): `docs/SPEC.md` (MSA v3.2) → `docs/ENTSCHEIDUNGEN.md` → `capabilities.toml` → Code am HEAD → `SPEC.md` (Crate).

| Merkmal | Wert |
| --- | --- |
| Pfad / Ring / Klasse / Reife | `crates/contextra-text` / Ring 0 / A / beta |
| Unsafe | verboten (`#![forbid(unsafe_code)]`) |
| Interne Abhängigkeiten (`docs/SPEC.md` §3.1) | `contextra-ports`, `contextra-types` (optional über `types-compat`) |
| Features (`Cargo.toml`) | `default = ["std", "types-compat"]`, `types-compat`, `ports-compat`, `docid-128`, `bm25f`, `inspect`, `std` |
| Implementierungsspezifikation (verbindlich, disjunktiv) | [PLAN.md](PLAN.md) *(Sub-Spezifikation aus `docs/SPEC.md` MSA v3.2, `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` & `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md`)* |
| Testbefehl | `cargo test -p contextra-text --locked` (Fallback: `RUSTUP_TOOLCHAIN=stable`) |

## 1. Kontextschonende Lesereihenfolge
1. `AGENTS.md` (diese Datei)
2. `STATUS.md` (Live-Board, Blocker, Handoffs)
3. `API.md` (nur bei Änderungen an `pub`-API, Features oder Persistenzformaten)
4. `SPEC.md` (nur relevante `DEC-xx`, Lock-Hierarchie §5, Schnittstellentabelle §6)
5. `PLAN.md` (nur dein zugewiesenes `WP-xx` + Disjunktheitstabelle)
6. Erst danach gezielt `src/`-Dateien per `rg` / Line-Range lesen.

## 2. Synchronisations-Trigger-Matrix
| Änderung | Pflicht-Update (im selben PR) |
| --- | --- |
| `pub`-Item, Re-Exports in `lib.rs`, `Cargo.toml` (Features/Deps), Persistenzformate (`CTM2`/`CTF2`/`plb:`) | `API.md` |
| Interne Module, `pub(crate)`-Signaturen, Locks/Atomics, Invarianten | `SPEC.md` |
| WP-Abschluss, Split, Scope-Änderung oder neue Schwachstelle | `PLAN.md` **und** `STATUS.md` |
| Neue Architekturentscheidung | Neue `DEC-xx` (fortlaufend) in `SPEC.md` §2 |

## 3. Harte Regeln
- **Schlanker Löschkern (`D-34` Rev. 6, `F1.2`):** `TextErasure` (`src/erasure.rs`) und `TextScanner` (`src/inverted/scanner.rs`) bleiben erhalten und werden in `LayerRegistry` verdrahtet (und bei `F1.5` auf `CTM2`/`CTF2` umgestellt); entfernt wird nur das `#[deprecated]`-Modul `src/inverted/purge.rs` (`TextPurger`). Reguläre Löschung läuft über Tombstones (`tbs:`, In-RAM-Set) + `compact()`.
- **Kein `bincode` (`R-7`, `F1.5`):** `CTM2` (28 B) und `CTF2` als Little-Endian-Codecs mit V1-Read-Only-Fallback + Fixture-Test.
- **Skalierung & Korrektheit (`R-02a..d`, `F3.5`):** 0 LSM-Scans in `wand.rs` (In-RAM Tombstone-Set); `DeltaPostingBuffer` ($O(1)$ Insert, Batch-Merge ab 4.096 Postings); SIEVE-Cache mit 64 MiB Default-Budget & Staging-Buffer (kein Dirty-Read, $O(1)$-Rollback); `docid-128` ohne `as u64`-Truncation; `compound_splitter` prüft `min_component_len` je Teilkomponente.
- **Lock-Hierarchie (`SPEC.md` §5):** `L0 CommitGate (tokio::sync::Mutex)` → `L1 staged` → `L2 resident` → `L3 {tombstones, delta_buffer, stats}` (nie L1–L3 über `.await`).
- **Zero-Panic & Determinismus (`R-1`, `R-3`):** Keine `unwrap`/`expect`/`panic!`/Slice-Indexierung `[]` im Produktionscode; Treffer total geordnet (Score ↓, `DocId` ↑).

## 3a. Performance-Regeln (Rev. 7, Erratum `E-43`)

- **Abfragepfad ohne LSM-Scan und ohne Set-Klon:** Tombstones aus dem In-RAM-Set (`R-02a`); jede Änderung am WAND-Pfad belegt per Zähler `0` LSM-Scans.
- **Analyzer allokationsarm:** Tokens als Spannen/`Cow`, wiederverwendete Scratch-Puffer; Semantikänderungen nur mit Golden-Test-Beleg.
- **Messung des Nutzerpfads:** Performance-PRs zeigen `bm25_query_*` über 1k/10k/100k (Median, CV < 15 %).

## 4. Definition of Done (DoD)
1. Code im zugewiesenen `WP`-Scope sauber implementiert.
2. `cargo fmt --all --check`, `cargo clippy -p contextra-text --all-targets -- -D warnings`, `cargo test -p contextra-text --locked`, `cargo test -p contextra-text --no-default-features --locked` und `cargo test -p contextra-text --all-features --locked` grün.
3. Bei `pub`/Port-Änderung: `cargo check --workspace --locked` und `cargo test -p contextra-engine --locked` grün.
4. `API.md`, `SPEC.md`, `PLAN.md` und `STATUS.md` gemäß Trigger-Matrix synchronisiert.
5. Ehrlicher Prüfbericht (ausgeführte vs. nicht ausgeführte Checks).
