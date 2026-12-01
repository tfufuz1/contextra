# PLAN.md — `contextra-graph` (Disjunkte Implementierungs- & Optimierungsspezifikation)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.0, §3.2 `D-33`, §5 `D-34`, §7.4 `R-03a..c`, §9 `R0.1`/`R1.4`/`R2.4`).
> Entscheidungen `DEC-xx` → `SPEC.md` §1 · Status & Locks → `STATUS.md`.
> Standard-Gate G0: `RUSTUP_TOOLCHAIN=stable cargo fmt --check && cargo clippy -p contextra-graph --all-targets -- -D warnings && cargo test -p contextra-graph --locked`.

## 1. Schwachstellen- & Optimierungsmatrix
| ID | Komponente | IST-Schwachstelle (Beleg) | Maßnahme / Optimierung & Trade-off | Prio | MSA-Ref | WP |
|---|---|---|---|---|---|---|
| **G-01** | Release-Tests | 3 rote Release-Tests in `049_stress__graph.log` (2× `#[cfg(debug_assertions)]` in `csr/tests/basic_tests.rs`, Wanduhr-Speedup in `ppr/tests/context_tests.rs:780`) | Debug-Assertions gaten; Wanduhr-Speedup in Criterion-Bench verschieben | **P0** | §7.4 `R-03c`, `R0.1` | `WP-01` |
| **G-02** | Zero-Panic (`cow.rs`) | 3 produktive `.expect()`-Stellen in `csr/inner/cow.rs:176,183,283` (`Index`/`IndexMut`) | `Index`/`IndexMut`-Impls entfernen → `get()`/`get_mut()` nutzen (0 Panics im gesamten Workspace) | **P0** | §4 `R-1`, `R2.4` | `WP-04` |
| **G-03** | PPR-Snapshot | `ppr/snapshot.rs:95-133` baut bei jeder PPR-Query neuen `GraphInner` inkl. `compact()` ($O(N + E \log E)$) | Umstellung auf Zero-Copy-Snapshot-View analog `path_rag/snapshot.rs:21-108` | **P0** | §7.4 `R-03a`, `R2.4` | `WP-03` |
| **G-04** | `GraphInner` Base+Delta | 15 `Arc`-Collections neben `cow.rs` im Snapshot (`csr/inner/mod.rs:26-62, 176-182`); Staging im Snapshot | Staging in `WriteState` trennen; alle 15 Collections auf `CsrBase` + `Delta`-Overlay ($O(1)$ Mutation) | **P0** | §7.4 `R-03b`, `R2.4` | `WP-04` |
| **G-05** | Hyperedge-Persistenz | `load_from_storage` lädt Hyperedges/Queue nicht; Engine/Graph Key-Drift; Cascade-Queue Pop-vor-Persist | Kanonische Keys (`csr/keys.rs`) + `key_prefix`; Hyperedge-Reload; Peek→Persist→Ack | **P0** | `DEC-07`, `DEC-10` | `WP-06`, `WP-07` |
| **G-06** | Tote Module (`D-33`) | ~4.900 LOC ungenutzter Code (`apprh/`, `session_dag.rs`, `tl_hfd/`, `consistency_enforcement.rs`, `edge_reinforcement*`, `entity_extraction.rs`, `provider.rs`, `provenance.rs`, `hyperedge_suggest.rs`, `ppr_stream.rs`) + `purger.rs` (`D-34`) | Module & zugehörige Tests/Features nach `rg`-Check entfernen; `bincode` ersetzen (`R-7`) | P1 | §3.2 `D-33`, §5 `D-34`, `R2.4` | `WP-08` |
| **G-07** | Commit/Rollback/`remove_entity` | `remove_entity` committet implizit; `rollback_to_tx` ist No-op; `add_*` stagt vor `storage.put` | `remove_entity` stage-only; echte `rollback_to_tx`; Storage-Put vor Stage | P1 | `DEC-04..06` | `WP-05` |
| **G-08** | Manifest/Features/Lint | `--no-default-features` unbaubar; `docid-128` ohne Weiterleitung; ≥ 36 Indexzugriffe (`[]`) | Harte Deps `ports`/`types`; `docid-128` forwarden; `.get()` statt `[]` | P1 | `DEC-01`, `DEC-14`, `DEC-15` | `WP-01`, `WP-10` |
| **G-09** | Determinismus | Traversal-Tie-Break fehlt; `edges_for_doc` unsortiert | Totale Ordnung `(score desc, EntityId asc)`; Permutationstest | P1 | `DEC-08` | `WP-03` |
| **G-10** | Fehlermodell & Concurrency | Keine `From<GraphError> for ContextraError`; fehlende Loom-/Stress-Tests | `From`-Impl; Loom-Test für Base+Delta-Publikation | P2 | `DEC-12`, `DEC-11` | `WP-02`, `WP-09` |

## 2. Abhängigkeitsgraph (DAG) & Disjunkte Datei-Ownership
```
WP-01 (R0.1 Release-Tests + Manifest/Features)
  ├──► WP-02 (Fehlermodell)
  ├──► WP-03 (R-03a Zero-Copy-PPR + Determinismus)
  └──► WP-04 (R-03b Base+Delta + R-1 cow.rs .expect() weg + Keys)
         ├──► WP-05 (Commit/Rollback/remove_entity)
         ├──► WP-06 (Loader/Keyspace/Recovery)
         └──► WP-07 (Hyperedge/Cascade-Durability + Atomic IDs)
                └──► WP-08 (D-33/D-34 Rückbau ~4,9k LOC + bincode-Codec)
                       └──► WP-09 (Loom/Stress) ──► WP-10 (Indexing-Lint + Doku-Sync)
```

| WP | Exklusive Dateien (Create / Modify / Delete) |
|---|---|
| `WP-01` | M `Cargo.toml`, `capabilities.fragment.toml`, `src/lib.rs`, `src/test_doubles.rs`, `src/csr/tests/basic_tests.rs`, `src/ppr/tests/context_tests.rs`; D `src/contract.rs`, `src/storage.rs`; C `tests/module_reachability.rs`, `benches/graph_mutation_bench.rs` |
| `WP-02` | M `src/error.rs`; C `tests/error_mapping.rs` |
| `WP-03` | M `src/ppr/**` (insb. `snapshot.rs`), `src/csr/graph_index/traversal.rs`, `src/csr/graph_read/{pagerank,communities,path_rag}.rs`, `src/csr/path_graph.rs`, `src/path_rag/**`, `src/community.rs`, `src/percolation.rs`; C `tests/determinism_permutation.rs` |
| `WP-04` | M `src/csr/inner/**` (inkl. `cow.rs` `.expect()` weg), `src/csr/types.rs`, `src/csr/graph_write/{mod,entity,edge_mutation}.rs`, `src/csr.rs`; C `src/csr/graph_write/collection_mutation.rs`, `src/csr/keys.rs`, `tests/snapshot_publication.rs` |
| `WP-05` | M `src/csr/graph_index/{mod,mutations}.rs`, `src/csr/graph_read/mod.rs`, `src/csr/tests/*`; C `tests/rollback_semantics.rs` |
| `WP-06` | M `src/csr/graph_persist.rs`, `src/csr/tests/persistence_tests.rs`, `fuzz/**`; C `tests/load_roundtrip_property.rs` |
| `WP-07` | M `src/hyperedge.rs`, `src/cascade.rs`, `src/csr/graph_write/{hyperedge,tombstone,collection_mutation}.rs`; C `tests/cascade_queue_ack.rs` |
| `WP-08` | M `Cargo.toml` (Features/bincode), `src/lib.rs`; D `src/apprh/**`, `src/session_dag.rs`, `src/tl_hfd/**`, `src/consistency_enforcement.rs`, `src/edge_reinforcement*.rs`, `src/entity_extraction.rs`, `src/provider.rs`, `src/provenance.rs`, `src/hyperedge_suggest.rs`, `src/ppr_stream.rs`, `src/purger.rs` (+ zugehörige Tests) |
| `WP-09` | C `tests/loom_snapshot_commit.rs`, `tests/lock_order_stress.rs` |
| `WP-10` | M `src/csr/visibility.rs`, `src/arc_slice.rs`, `AGENTS.md`/`API.md`/`SPEC.md`/`PLAN.md`/`STATUS.md` |

## 3. Disjunkte Arbeitspakete (`WP-xx`)

### `WP-01` — Build-/Release-Tests entblocken & Manifest-Basis (`R0.1`)
1. **Ziel & DEC:** `DEC-01`, `DEC-02`, `DEC-13`, `DEC-14`, `DEC-18` (`R-03c`).
2. **Scope:** Siehe Ownership-Tabelle. Out-of-Scope: `ppr/snapshot.rs` (`WP-03`), `cow.rs` (`WP-04`).
3. **Abhängigkeiten:** – · Unblocks `WP-02`, `WP-03`, `WP-04`.
4. **Implementierungsschritte:**
   - 2 `#[cfg(debug_assertions)]`-Tests in `csr/tests/basic_tests.rs` sauber gaten; Wanduhr-Speedup aus `ppr/tests/context_tests.rs:780` in Criterion-Bench verschieben (`R-03c`).
   - `contextra-types`/`contextra-ports` in `Cargo.toml` als harte Deps; `docid-128 = ["contextra-types/docid-128"]`; `test-utils = []` für `test_doubles`.
   - `contract.rs` und `storage.rs` löschen; `tests/module_reachability.rs` hinzufügen.
5. **Verifikations-Gate:** `cargo test -p contextra-graph --release --locked`, `cargo check -p contextra-graph --no-default-features`, `--features docid-128`, `cargo clippy -p contextra-graph --all-targets -- -D warnings`.

### `WP-02` — Fehlermodell (`R-6`)
1. **Ziel & DEC:** `DEC-12`. `impl From<GraphError> for ContextraError` in `src/error.rs`.
2. **Scope:** `src/error.rs`, `tests/error_mapping.rs`. Out-of-Scope: Aufrufer-Umbau.
3. **Abhängigkeiten:** Depends on `WP-01`.
4. **Implementierungsschritte:** Varianten-Mapping ohne String-Reparsierung; Tests für jede `GraphError`-Variante.
5. **Verifikations-Gate:** G0 + `tests/error_mapping.rs`.

### `WP-03` — Zero-Copy-Snapshot-PPR & Determinismus (`R-03a` / `R2.4`)
1. **Ziel & DEC:** `DEC-08`, `DEC-16` (`R-03a`).
2. **Scope:** Siehe Ownership-Tabelle. Out-of-Scope: `GraphInner` Base+Delta (`WP-04`).
3. **Abhängigkeiten:** Depends on `WP-01` · Unblocks `WP-10`.
4. **Implementierungsschritte:**
   - `ppr/snapshot.rs:95-133` (`compute_ppr_at`) von `GraphInner::new()` + `compact()` ($O(N + E \log E)$) auf Zero-Copy-Snapshot-View analog `path_rag/snapshot.rs:21-108` umstellen.
   - `traverse*`, `ppr/*`, `community.rs`, `percolation.rs` auf totale Ordnung `(score desc, EntityId asc)` umstellen; BFS-`HashMap` durch wiederverwendbaren `Vec<f32>` + Generationszähler ersetzen.
5. **Verifikations-Gate:** G0 + `tests/determinism_permutation.rs` + `ppr_reference_validation` + `csr_traversal_bench` ohne Regression.

### `WP-04` — Base + Delta-Architektur, Keys & Zero-Panic `cow.rs` (`R-03b` / `R-1` / `R2.4`)
1. **Ziel & DEC:** `DEC-03`, `DEC-07` (Keys), `DEC-13` (Felder), `DEC-15` (`R-1`).
2. **Scope:** Siehe Ownership-Tabelle. Out-of-Scope: Commit/Rollback (`WP-05`), Loader (`WP-06`).
3. **Abhängigkeiten:** Depends on `WP-01` · Unblocks `WP-05`, `WP-06`, `WP-07`.
4. **Implementierungsschritte:**
   - Die 3 letzten `.expect()`-Stellen des Workspace in `src/csr/inner/cow.rs:176,183,283` (`Index`/`IndexMut` auf `CowVec`/`CowIdMap`) entfernen; Aufrufer auf `.get()`/`.get_mut()` umstellen (`R-1`).
   - `StagingArea` hinter `write_state`-Mutex vom Snapshot trennen; alle 15 verbleibenden `Arc`-Collections in `GraphInner` (`csr/inner/mod.rs:26-62, 176-182`) in unveränderliche `CsrBase` + leichtgewichtiges `Delta`-Overlay umbauen (amortisiert $O(1)$ je Mutation).
   - `csr/keys.rs` + `CsrGraphConfig.key_prefix` anlegen; `CsrGraph`-Felder `pub(crate)`.
5. **Verifikations-Gate:** G0 + `tests/snapshot_publication.rs` + `benches/graph_mutation_bench.rs` (flach in $N$; `5k/15k` zu `1k/3k` ≤ 6×, `100k` ≤ 4 GiB RSS).

### `WP-05` — Commit, Rollback & `remove_entity`
1. **Ziel & DEC:** `DEC-04`, `DEC-05`, `DEC-06`.
2. **Scope:** `csr/graph_index/{mod,mutations}.rs`, `csr/graph_read/mod.rs`, `tests/rollback_semantics.rs`.
3. **Abhängigkeiten:** Depends on `WP-04` · Unblocks `WP-08`, `WP-09`.
4. **Implementierungsschritte:** `add_*` stagt erst nach `storage.put`; `remove_entity` stage-only; echte `rollback_to_tx(t)`-Semantik; `last_tx_id` erst nach `published.store` erhöhen.
5. **Verifikations-Gate:** G0 + `tests/rollback_semantics.rs` + `cargo test -p contextra-engine --locked`.

### `WP-06` — Persistenz-Loader, Keyspace & Recovery
1. **Ziel & DEC:** `DEC-07`. `load_core` + `load_from_storage_with_config` (Hyperedges + Cascade-Queue + `key_prefix`), Fehler-Propagation.
2. **Scope:** `csr/graph_persist.rs`, `fuzz/**`, `tests/load_roundtrip_property.rs`.
3. **Abhängigkeiten:** Depends on `WP-04` · Unblocks `WP-08`.
4. **Verifikations-Gate:** G0 + `tests/load_roundtrip_property.rs` + Crash-Test.

### `WP-07` — Hyperedge-/Cascade-Durability & Atomare IDs
1. **Ziel & DEC:** `DEC-10`, `DEC-11`. Peek→Persist→Ack in `process_cascade_queue`; `AtomicU64 next_hyperedge_id`; Modulzyklus über `csr/keys.rs` brechen.
2. **Scope:** `hyperedge.rs`, `cascade.rs`, `csr/graph_write/{hyperedge,tombstone,collection_mutation}.rs`, `tests/cascade_queue_ack.rs`.
3. **Abhängigkeiten:** Depends on `WP-04` · Unblocks `WP-08`, `WP-09`.
4. **Verifikations-Gate:** G0 + `tests/cascade_queue_ack.rs` + `hyperedge_cascade_crash_recovery`.

### `WP-08` — Rückbau toter Module (`D-33` / `D-34`) & `bincode`-Ablösung (`R-7`)
1. **Ziel & DEC:** `DEC-09`, `DEC-17`, `DEC-18` (`D-33`, `D-34`, `R2.4`).
2. **Scope:** Entfernung von `apprh/`, `session_dag.rs`, `tl_hfd/`, `consistency_enforcement.rs`, `edge_reinforcement*.rs`, `entity_extraction.rs`, `provider.rs`, `provenance.rs`, `hyperedge_suggest.rs`, `ppr_stream.rs`, `purger.rs` (~4,9k LOC) + `bincode` durch expliziten Binär-Codec ersetzen.
3. **Abhängigkeiten:** Depends on `WP-05`, `WP-06`, `WP-07` · Unblocks `WP-09`, `WP-10`.
4. **Implementierungsschritte:** Workspace-`rg` auf 0 Aufrufer bestätigen → Module/Tests/tote Features entfernen → `PersistedEdgePayload` & `Entity` auf expliziten Binär-Codec mit Golden-Fixture-Kompatibilität umstellen.
5. **Verifikations-Gate:** G0 + `cargo check --workspace --locked` + Golden-Binary-Roundtrip.

### `WP-09` — Concurrency-Verifikation (Loom & Stress)
1. **Ziel & DEC:** `DEC-03`, `DEC-11`. `tests/loom_snapshot_commit.rs` + `tests/lock_order_stress.rs`.
2. **Abhängigkeiten:** Depends on `WP-05`, `WP-07`, `WP-08` · Unblocks `WP-10`.
3. **Verifikations-Gate:** Loom + 10× Stress-Test grün.

### `WP-10` — Indexing-Lint & Abschluss-Sync
1. **Ziel & DEC:** `DEC-15`. Verbleibende `[]`-Indexzugriffe → `.get()`, 5 Markdown-Dateien final synchronisieren.
2. **Abhängigkeiten:** Depends on alle.
3. **Verifikations-Gate:** G0 + `cargo clippy -p contextra-graph --all-targets -- -D warnings` + `cargo check --workspace --locked`.
