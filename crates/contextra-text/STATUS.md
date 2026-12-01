# STATUS.md — `contextra-text` (Live-Board)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.1, HEAD `4769da7a0`).
> Pflege-Regeln → `AGENTS.md` §2. Erledigte Details werden zu einer Zeile verdichtet.

## 1. Gesamtstand
- **Phase:** MSA v3.1 Abgleich abgeschlossen; **0/9 WPs** umgesetzt.
- **Letzter verifizierter Build-/Test-Stand:** Statischer Audit der Codebasis dokumentiert (`docs/SPEC.md` §7.4, §9); `bincode`, `erasure.rs`, `scanner.rs`, `purge.rs` und `'0'`-Bug in `wand.rs:297` noch im Code am `HEAD`.
- **Aktive Blocker:**
  - `R0.3` / `WP-01`: Rückbau `erasure.rs`, `inverted/{scanner,purge}.rs` (`D-34`) + Feature-Hygiene + Test-Konsolidierung (`R-9`).
  - `R1.3` / `WP-04`: `bincode`-Entfernung via `CTM2`/`CTF2` (`R-7`).
  - `R2.2` / `WP-06..08`: In-RAM Tombstone-Set (`R-02a`), `DeltaPostingBuffer` (`R-02b`), 64-MiB-SIEVE-Cache (`R-02c`), `docid-128` + `compound_splitter` (`R-02d`).

## 2. Work-Package-Board
| WP-ID | Titel | Status | Owner/Lock | Berührte Dateien (Kurz) | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|
| `WP-01` | Rückbau Erasure/Purge/Scanner (`D-34`/`R0.3`) & Test-Konsolidierung (`R-9`) | **TODO** | – | `Cargo.toml`, `lib.rs`, `inverted.rs`, −`erasure.rs`, −`inverted/{scanner,purge}.rs`, `tests/` | – | Tote Module & Tests entfernen, `autotests = false` |
| `WP-02` | Feature-Hygiene (`DEC-02`), `docid-128` Codec (`R-02d`) & ID-Safety (`DEC-03`) | **TODO** | – | `Cargo.toml`, `types.rs`, `bm25.rs`, `posting_list.rs` | `WP-01` | 128-Bit-Varint/LE16 in `posting_list.rs:219` |
| `WP-03` | `normalize.rs` (`DEC-21`), `compound_splitter` (`R-02d`) & `text_bench` | **TODO** | – | `normalize.rs` (neu), `domain/*`, `morphology/compound_splitter.rs`, `benches/text_bench.rs` | `WP-01` | `min_component_len` je Teilkomponente + 500-Komposita-Test |
| `WP-04` | Binär-Codecs `CTM2`/`CTF2` + V1-Fallback statt `bincode` (`R-7`/`R1.3`) | **TODO** | – | `Cargo.toml`, `inverted/codecs.rs` (neu), `inverted/types.rs` | `WP-01` | `bincode` raus, goldene V1/V2-Fixtures |
| `WP-05` | `MemoryTextIndex` Update/Snapshot-Fix (`DEC-04`/`DEC-05`) & `Indexer`-Logging | **TODO** | – | `memory_index.rs`, `error.rs` | `WP-02` | `forward`-Bereinigung + private `IndexSnapshot`-Felder |
| `WP-06` | `inverted/keys.rs`, In-RAM Tombstone-Set (`R-02a`) & `wand.rs` (0 LSM-Scans) | **TODO** | – | `inverted/keys.rs` (neu), `inverted/tombstones.rs` (neu), `wand.rs` | `WP-02,04` | `'0'`-Bug in `wand.rs:297` raus, 0 LSM-Scans |
| `WP-07` | SIEVE-Posting-Cache (`R-02c`) & `DeltaPostingBuffer` (`R-02b`) | **TODO** | – | `posting_list.rs`, `inverted/delta_buffer.rs` (neu) | `WP-02,04` | 64-MiB-SIEVE + 4096-Postings-Batch-Merge |
| `WP-08` | `InvertedIndex` Staging-Overlay, `CommitGate`, `meta:analyzer` & `compact` | **TODO** | – | `inverted/index_struct.rs`, `tokenizer.rs`, `stream.rs` | `WP-03,06,07` | Staging-Buffer, `CTM2`/`CTF2`-Integration, `[]` → `.get()` |
| `WP-09` | Deprecations (`DEC-16`), `#[tracing::instrument(skip_all)]` & Doku-Sync | **TODO** | – | `lib.rs`, `inverted/morph_index.rs`, `*.md` | alle | Abschluss-Sweep & `--no-default-features` Gate |

## 3. Offene Übergaben / Handoff-Notizen
- `[2026-12-01] [principal-eng] [MSA-v3.1]`: `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md` und `AGENTS.md` auf `docs/SPEC.md` (MSA v3.1) synchronisiert. `TextErasure`/`TextScanner`/`TextPurger` entfallen (`D-34`); `bincode` wird durch `CTM2`/`CTF2` ersetzt (`R-7`); `R-02a..d` (`wand.rs` 0 LSM-Scans, `DeltaPostingBuffer`, 64-MiB-SIEVE-Cache, `docid-128`, `compound_splitter`) in `WP-02..08` verankert.
- `[2026-12-01] [principal-eng] [WP-08 → contextra-engine]`: `InvertedIndex` benötigt beim `open`/`load_stats` das einmalige Laden der aktiven Tombstones (`__txt:{col}:tbs:`) sowie `flush()`/`compact()` für den `DeltaPostingBuffer`; `contextra-engine` (`collection/mod.rs`, `maintenance.rs`) ruft dies synchron mit `drop_collection`/`compact` (`docs/SPEC.md` §5) auf.
