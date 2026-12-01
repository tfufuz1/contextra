# STATUS.md — `contextra-text` (Live-Board)

> **Stand:** 2026-12-01 · **Basis:** `HEAD 7c4f50b80` (`7c4f50b802c1557e899bb1102c184642731647be`)
> **Normative Basis:** `docs/SPEC.md` (MSA v3.2 – Final, inkl. Erratum `E-34`), `docs/ENTSCHEIDUNGEN.md` (Rev. 6, `D-01`..`D-37`), `capabilities.toml` (Ring 0 / Klasse A, `may_depend_on = ['contextra-ports', 'contextra-types']`), [`PLAN.md`](PLAN.md).
> **Pflege-Regeln:** [`AGENTS.md`](AGENTS.md) §2 · 1:1 synchron mit [`PLAN.md`](PLAN.md) (§2, §4, §5). Erledigte Details werden zu einer Zeile verdichtet.

---

## 1. Gesamtstand

- **Planungs- & Spezifikationsstand:** `PLAN.md` auf MSA v3.2 + `HEAD 7c4f50b80` konkretisiert und 1:1 synchronisiert; **0/9 WPs** umgesetzt.
- **Letzter verifizierter Ist-Stand (`HEAD 7c4f50b80`):**
  - `cargo fmt -p contextra-text -- --check` schlägt mit Format-Diffs fehl (`src/erasure.rs`, `src/inverted/scanner.rs`, `src/inverted.rs`, `src/lib.rs`, `src/morphology/compound_splitter.rs`, Tests).
  - `crates/contextra-text/tests/` enthält **28** separate Integrationstest-Dateien (`autotests = false` fehlt noch in `Cargo.toml`).
  - `src/inverted/purge.rs` (`TextPurger`, `#[deprecated]`, `block_on`, `bincode`) ist noch vorhanden; `TextErasure` (`src/erasure.rs`) und `TextScanner` (`src/inverted/scanner.rs`) sind in `contextra-engine` (`LayerRegistry::default()`) noch unverdrahtet, `tests/text_erasure_conformance.rs` ist ein 16-Zeilen-Stub.
  - `bincode = { workspace = true }` (`RUSTSEC-2025-0141`) ist noch in `Cargo.toml:35`, `src/inverted/index_struct.rs`, `src/erasure.rs` und `src/posting_list.rs:300-303` aktiv.
  - `src/wand.rs:295-302,340` führt weiterhin LSM-Scans pro Query aus (inkl. `take_while(|&b| b != b'0')`-Bug und `u64::MAX`); `upsert_document` (`index_struct.rs:382-394`) re-kodiert `plb:` bei jedem Insert ($O(\text{df})$); `ResidentPostingIndex` (`posting_list.rs:358-430`) hat kein SIEVE-Byte-Budget (`stats()` meldet `memory_usage_bytes: 0` in `index_struct.rs:793`) und wird bei `rollback_stats` (`:646`) geleert; `posting_list.rs:219` trunkiert `docid-128` (`as u64`); `compound_splitter.rs:234` prüft `min_component_len` nicht je Teilkomponente; `benches/text_bench.rs:62,66` misst `p_en` auf deutschen Texten.
- **Aktive Blocker (Prioritätsreihenfolge gemäß `TASKS.md`):**
  1. `R0.1` / `WP-01`: `cargo fmt` (`G-01`) + `autotests = false` Test-Binary-Konsolidierung (`28` → `≤ 7` Binaries, `R-9`) + Feature-Hygiene (`bm25f`, `docid-128`).
  2. `R0.3a` / `WP-02`: Rückbau `src/inverted/purge.rs` (`E-34`, `D-34` Rev. 6) + Härtung & Konformanztests für `TextErasure`/`TextScanner`.
  3. `R1.3` / `WP-03`: Handgeschriebene LE-Codecs `CTM2` (28 B) & `CTF2` + `FormatIncompatible`/`Serialization`-Fehler (0.1.0-Format-Cut) + vollständige Entfernung von `bincode` (`R-7`).
  4. `R2.2` / `WP-04, WP-06, WP-07, WP-08`: `R-02a` (In-RAM `TombstoneSet`, 0 LSM-Scans in `wand.rs`, `'0'`-Bug-Fix), `R-02b` (`DeltaPostingBuffer`, Schwelle `4_096`), `R-02c` (64-MiB-SIEVE-Cache & `TxOverlay` ohne Dirty-Reads/Cache-Clear), `R-02d` (`docid-128`, `compound_splitter` Teilkomponenten-Fix + ≥ 500-Golden + 0-Alloc, `text_bench` EN/DE).

---

## 2. Work-Package-Board (1:1 mit `PLAN.md` §4–§5)

| WP-ID | Workspace-Phase | Titel | Status | Owner / Lock | Berührte Dateien (Kurz) | Abhängigkeiten | Nächster Schritt |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `WP-01` | `R0.1` | Workspace-Formatierung, `autotests = false` (`≤ 7` Binaries) & Feature-Hygiene | **TODO** | – | `Cargo.toml`, `src/bm25.rs`, `tests/*` (`28` → `≤ 7` Binaries), Formatierung | `–` | `cargo fmt -p contextra-text`, `autotests = false`, `bm25f` gaten, `docid-128` forwarden |
| `WP-02` | `R0.3a` | Rückbau `inverted/purge.rs` (`E-34`) & `TextErasure`/`TextScanner`-Härtung | **TODO** | – | −`src/inverted/purge.rs`, −`tests/purge_error_injection_tests.rs`, `src/lib.rs`, `src/inverted.rs`, `src/erasure.rs`, `src/inverted/scanner.rs`, `tests/text_erasure_conformance.rs` | `WP-01` | `TextPurger` raus, `on_gate` `next`-Scope fixen, `.get(..)` statt `[]`, Konformanztests ausbauen |
| `WP-03` | `R1.3` | Handgeschriebene LE-Codecs (`CTM2` 28 B / `CTF2`), `FormatIncompatible` & `bincode`-Ablösung (`R-7`) | **TODO** | – | `Cargo.toml`, `src/inverted/codecs.rs` (neu), `src/inverted/types.rs`, `src/inverted/index_struct.rs`, `src/erasure.rs`, `src/posting_list.rs`, `tests/fixtures/text/*` | `WP-02` | `CTM2`/`CTF2` implementieren, `bincode`-Fallback `:300-303` durch `FormatIncompatible` ersetzen, `bincode` raus |
| `WP-04` | `R2.2` (`R-02d`) | `docid-128`-Varint/LE16, `normalize.rs`, `compound_splitter`-Fix & `text_bench` | **TODO** | – | `src/normalize.rs` (neu), `src/types.rs`, `src/posting_list.rs` (`:219`), `src/domain/mod.rs`, `src/morphology.rs`, `src/morphology/compound_splitter.rs`, `benches/text_bench.rs` | `WP-03` | 128-Bit-Varint in `posting_list.rs:219`, `min_component_len` je Teilkomponente + ≥ 500-Golden + 0-Alloc, EN/DE in `text_bench` trennen |
| `WP-05` | `R2.2` | `MemoryTextIndex` Update-Bereinigung, strukturelles Teilen & `IndexSnapshot`-Kapselung | **TODO** | – | `src/memory_index.rs`, `src/error.rs` | `WP-04` | `forward`-Map ergänzen, `Arc<Vec<Posting>>`, private Felder, `raw_from_key` |
| `WP-06` | `R2.2` (`R-02a`) | `inverted/keys.rs`, In-RAM `TombstoneSet` (`__txt:{col}:tbs:`) & 0-LSM-Scan-WAND | **TODO** | – | `src/inverted/keys.rs` (neu), `src/inverted/tombstones.rs` (neu), `src/inverted.rs`, `src/wand.rs` | `WP-03` | `take_while(b != b'0')` (`:297`) & `u64::MAX` (`:340`) entfernen, `0` LSM-Scans & `0` Set-Clones in `wand.rs` |
| `WP-07` | `R2.2` (`R-02b/c`) | `ResidentPostingIndex` (64-MiB-SIEVE + `published_seq`) & `DeltaPostingBuffer` (`4_096`) | **TODO** | – | `src/inverted/delta_buffer.rs` (neu), `src/posting_list.rs`, `src/inverted.rs` | `WP-04` | SIEVE-Eviction mit exakter Byte-Zählung (`max_bytes = 64 MiB`), `DeltaPostingBuffer` (`DELTA_FLUSH_THRESHOLD = 4_096`) |
| `WP-08` | `R2.2` (`R-02a..c`) | `InvertedIndex` `TxOverlay`-Staging, `CommitGate`, Lazy-Load, $O(1)$-Insert & `compact` | **TODO** | – | `src/inverted/index_struct.rs`, `src/tokenizer.rs`, `src/stream.rs`, `src/erasure.rs` | `WP-06`, `WP-07` | `upsert_document` nur `pl:` + `TxOverlay`, `CommitGate(tokio::sync::Mutex)`, `OnceCell` `ensure_loaded`, $O(1)$ `rollback`, `10k vs 1k <= 12x` |
| `WP-09` | `R2.2` | Tracing-Hygiene (`skip_all`), Deprecations & finale Doku-/§8.3-Abnahme | **TODO** | – | `src/lib.rs`, `src/inverted/morph_index.rs`, `crates/contextra-text/*.md` | `WP-05`, `WP-08` | `skip_all`, `#[deprecated]` auf Alt-Wrappern, vollständige Gate-Matrix (§6) |

---

## 3. Offene Übergaben / Handoff-Notizen

- **`[2026-12-01] [contextra-text → contextra-engine] (R0.3a / WP-02):** `TextErasure` (`src/erasure.rs`) und `TextScanner` (`src/inverted/scanner.rs`) bleiben als `ErasureLayer`/`LayerScanner` erhalten; `contextra-engine` (`collection/mod.rs` + `contextra_impl/lifecycle.rs`) registriert `TextErasure` unter `LayerOrder::Text = 10` in `LayerRegistry` mit einer konkreten `TextTxSource`-Implementierung (`D-34` Rev. 6, `E-34`). `TextPurger` (`src/inverted/purge.rs`) entfällt.
- **`[2026-12-01] [contextra-text → contextra-engine] (R1.3 / WP-03):** Beim Öffnen (`load_stats` / `ensure_loaded`) liefern ältere `bincode`-Sekundärindizes (`meta:stats` ohne `CTM2`, `fw:` ohne `CTF2`, `plb:` ohne `PL\x02\x00`) typisiert `ContextraError::Serialization("FormatIncompatible: ...")`; `Collection::open` löst daraufhin den deterministischen 0.1.0-Format-Cut-Index-Rebuild aus dem LSM aus (`docs/SPEC.md` §4 `R-7`).
- **`[2026-12-01] [contextra-text → contextra-engine] (R2.2 / WP-08):** `InvertedIndex` lädt beim Öffnen (`ensure_loaded`) einmalig die aktiven Tombstones (`__txt:{esc(ns)}:tbs:`), puffert Postings nach `commit(tx)` im `DeltaPostingBuffer` (Batch-Merge ab `>= 4_096` Postings) und exponiert `flush()`/`compact_terms()` für `contextra-engine/src/collection/maintenance.rs` (`docs/SPEC.md` §5, §7.4).
- **`[2026-12-01] [contextra-ports → contextra-text] (R2.1 → WP-06/WP-08):** Nach Umstellung von `StorageEngine::scan*` auf `KvPair = (Bytes, Bytes)` in `R2.1` konsumieren `InvertedIndex`, `TextErasure`, `TextScanner` und `DeltaPostingBuffer`-Flush `Bytes`-Paare direkt ohne `Vec<u8>`-Zwischenkopien.
