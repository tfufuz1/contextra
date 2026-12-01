# STATUS.md — `contextra-graph` (Live-Board)

- **Stand:** 2026-12-01
- **Basis-HEAD:** `7c4f50b80`
- **Normative Basis:** `docs/SPEC.md` (MSA v3.2 – Final, inkl. Erratum `E-34`), `docs/ENTSCHEIDUNGEN.md` (Rev. 6), `capabilities.toml` (Ring `0`, Klasse `A`, `may_depend_on = ['contextra-ports', 'contextra-types']`)
- **Pflegeregeln:** `AGENTS.md` §2 · Implementierungsspezifikation: `PLAN.md`

---

## 1. Gesamtstand
- **Phase:** Implementierungsspezifikation (`PLAN.md`) und Live-Board (`STATUS.md`) auf `HEAD 7c4f50b80` & `docs/SPEC.md` (MSA v3.2, `E-34`) synchronisiert; **0/6 WPs** umgesetzt.
- **Letzter verifizierter Build-/Test-Stand (`evidence/bench-20261201T030735Z-868a64362/logs/049_stress__graph.log` & statische Verifikation am `HEAD 7c4f50b80`):**
  - `cargo test --release -p contextra-graph --locked` (`--lib`): **217 passed, 3 failed** (`test_wallclock_txid_debug_assert_panics`, `test_sentinel_txid_zero_debug_assert_panics` in `src/csr/tests/basic_tests.rs:584-617`; `test_forward_push_performance_benchmark_vs_dense` in `src/ppr/tests/context_tests.rs:780` mit `3.18x < 50.0x`).
  - **54** Test-Binaries unter `tests/` (`9m 40s` Release-Kompilierzeit, `R-9`); **2** unkompilierte Orphans (`src/contract.rs`, `src/storage.rs`).
  - **3** letzte Produktions-`.expect()` im Workspace in `src/csr/inner/cow.rs:176,183,283` (`R-1` / P5).
  - Quadratischer Deep-Clone in `InnerWriteGuard::drop` (`src/csr/inner/mod.rs:176-181`: `369,5 ms` 1k/3k → `17,82 s` 5k/15k = **48×**, `harness_scale__100000` `SIGKILL`), Snapshot-PPR-Rebuild in `src/ppr/snapshot.rs:95-133`, Supply-Chain-Altlasten `scc` (`RUSTSEC-2026-0205`) & `bincode` (`RUSTSEC-2025-0141`), Legacy-`purger.rs` (117 LOC) & **4.999 LOC** tote Module (`D-33`).
- **Aktive Blocker nach Phase:**
  - `R0.1`: Test-Binary-Konsolidierung (`autotests = false` → ≤ 8 Binaries), Orphans löschen, harte `types`/`ports`-Deps & `docid-128`.
  - `R0.2`: `scc` (`RUSTSEC-2026-0205`) in `src/hyperedge.rs` durch `BTreeMap` ersetzen.
  - `R0.3a`: `src/purger.rs` entfernen (`E-34`); schlankes `GraphErasure` (`CsrGraph::tombstone` + `compact` + `ErasureLayer`) bereitstellen.
  - `R0.3b`: 11 tote Module (~4,9k LOC, `D-33`) entfernen.
  - `R1.3`: Versionierte LE-Binär-Codecs (`b"CGE3"`, `b"CGP3"`, `b"CGH3"`) + Fixtures + `FormatIncompatible` (0.1.0-Cut); `bincode` komplett entfernen (`R-7`).
  - `R2.3a`: `CsrBase` + `GraphDelta` + `GraphWriterState` (`R-03b`), allokationsfreies `SnapshotGraphView<'_>` (`R-03a`), 0 `.expect()` in `cow.rs` (`R-1`), 3 Release-Tests fixen (`R-03c`), Commit/Rollback/Persist/Loom.

---

## 2. Work-Package-Board (1:1 synchron zu `PLAN.md` & `TASKS.md`)

| WP-ID | Titel | Status | Owner/Lock | Berührte Dateien (Kurz) | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|
| **`R0.1`** | Test-Konsolidierung (`autotests = false`), Orphans & Manifest-Basis (`R-9`) | **TODO** | – | `Cargo.toml`, `lib.rs`, `test_doubles.rs`, `tests/*` (≤ 8 Binaries), −`contract.rs`, −`storage.rs` | – | `autotests = false` setzen, Orphans löschen, harte Deps & `docid-128` |
| **`R0.2`** | `scc` durch `BTreeMap` ersetzen (`RUSTSEC-2026-0205`, `R-7`) | **TODO** | – | `Cargo.toml`, `src/hyperedge.rs` (`RoleInterner`) | `R0.1` | `RoleInterner` auf `RwLock<BTreeMap + Vec>` umbauen, `scc` raus |
| **`R0.3a`** | `purger.rs` raus (`E-34`) & schlankes `GraphErasure` (`ErasureLayer`) | **TODO** | – | −`src/purger.rs`, +`src/erasure.rs`, `src/lib.rs`, `src/csr/graph_write/mod.rs` | `R0.2` | `GraphErasure` (`tombstone` + `compact` + `GraphScanner`) implementieren & testen |
| **`R0.3b`** | Rückbau ~4,9k LOC tote Module (`D-33`) | **TODO** | – | −11 tote Module (`apprh/`, `session_dag.rs`, `tl_hfd/`, …), `Cargo.toml`, `lib.rs`, `csr/*`, `ppr/*`, tote `tests/*` | `R0.2` | Workspace-`rg` (0 Aufrufer) verifizieren und Module/Features löschen |
| **`R1.3`** | Versionierte LE-Binär-Codecs (`CGE3`/`CGP3`/`CGH3`) & `bincode` raus (`R-7`) | **TODO** | – | `Cargo.toml`, +`src/csr/codecs.rs`, `graph_persist.rs`, `hyperedge.rs`, `tests/fixtures/*` | `R0.3a`, `R0.3b` | `CGE3`/`CGP3`/`CGH3`-Codecs + Korruptions-Fixtures bauen, `bincode` raus |
| **`R2.3a`** | `CsrBase`+`GraphDelta`+`GraphWriterState` (`R-03b`), `SnapshotGraphView` (`R-03a`), 0 `.expect()` (`R-1`), 3 Release-Tests (`R-03c`) & Commit/Rollback/Loom | **TODO** | – | `csr/inner/*` (`cow.rs`, `base.rs`, `delta.rs`), `ppr/*` (`snapshot.rs`), `csr/keys.rs`, `error.rs`, `csr/graph_{write,index,persist}/*`, `benches/*`, `tests/*` | `R1.3` | `R2.3a.1`–`R2.3a.4` abarbeiten; Gates: `5k/15k` vs `1k/3k` ≤ 6×, `100k` ≤ 4 GiB RSS, 0 PPR-Graph-Kopien |

---

## 3. Offene Übergaben / Handoff-Notizen
- **`[2026-12-01] [MSA-v3.2 / E-34 Sync]`:** `PLAN.md` und `STATUS.md` vollständig auf `HEAD 7c4f50b80`, `docs/SPEC.md` (MSA v3.2 inkl. Erratum `E-34`), `docs/ENTSCHEIDUNGEN.md` (Rev. 6) und `TASKS.md` (`R0.1` → `R0.2` → `R0.3a`/`R0.3b` → `R1.3` → `R2.3a`) umgestellt; verifizierte `Datei:Zeile`-Belege am `HEAD 7c4f50b80` hinterlegt.
- **`[2026-12-01] [R0.3a → contextra-engine]`:** Nach Umsetzung von `R0.3a` muss `contextra-engine/src/contextra_impl/lifecycle.rs:131` / `collections.rs` `GraphErasure` in `LayerRegistry` registrieren (`LayerOrder`: `TextErasure → GraphErasure → HnswErasure → StoreErasureKernel`).
- **`[2026-12-01] [R1.3 → contextra-engine]`:** Mit dem 0.1.0-Format-Cut (`CGE3`/`CGP3`/`CGH3` ohne `bincode`-Fallback) löst `FormatIncompatible` bei fehlendem Magic-Header in `Collection::open` einen einmaligen deterministischen Graph-Rebuild aus dem LSM-Primärspeicher aus (`docs/SPEC.md` §4 `R-7`).
- **`[2026-12-01] [R2.3a → contextra-engine]`:** Nach `R2.3a` müssen `contextra-engine/src/collection/relate.rs:148,178`, `contextra_impl/collections.rs:72,182` und `collection/crud/links.rs:90` auf `key_prefix` (`load_from_storage_with_config`), atomare Hyperedge-IDs (`next_hyperedge_id`) und explizites `commit` nach `remove_entity` (`DEC-05`) abgestimmt werden.
