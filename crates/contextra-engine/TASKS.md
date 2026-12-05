# TASKS.md — contextra-engine (Ring 2)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis-HEAD:** `ffd75a6b0` · **Evidenz:** `evidence/bench-20261202T011303Z-b792f7f32/` · Quelle: `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` · Normen: `docs/SPEC.md` §4/§5/§7.2/§9, `docs/ENTSCHEIDUNGEN.md` (`D-06`, `D-28`, `D-34` Rev. 6, `D-37`) · **Detail-Spezifikation:** [`PLAN.md`](PLAN.md) §5 · Leseweg: `AGENTS.md` → `TASKS.md` → `PLAN.md` → `src/`.
>
> **Pflegeregeln:** ein Paket je Zyklus · nach grünem Gate Paket entfernen + `PROGRESS.log` · Rot-vor-Grün · neue Befunde zuerst hier eintragen.

---

## §1 Verifizierter Ist-Stand
| Befund | Status | Beleg |
| --- | --- | --- |
| `P-08` `test_tenant_drop_collection_invalidates_cache_and_clears_data` rot (`stress__engine`, `san__tsan__engine`, 1/245) | **OFFEN:** Test öffnet mit `coalesce_window = 150 ms`/`recheck_interval = 50 ms`, legt Doc an, `drop_collection`; Ursache per Repro klären (Hypothesen: Namenswiederverwendung vor `ErasureState::Completed` ⇒ `Err(Erased)` (SPEC §5 Abs. 3), Cache-Invalidierung vor Layer-Deregistrierung, `AwaitLevel::Gated` statt `Purged`) | `tests/tenant_index_persistence_reload.rs:82` |
| `test_tdel_3` | am HEAD nicht mehr auffindbar (`rg` = 0) — Scheintest entfernt; Ersatz-Test für „Zweitdokument im selben Tenant bleibt lesbar“ in `deletion_e2e` prüfen | – |
| Erasure-Modul | **BLEIBT** (SPEC §5): `src/erasure/{adapters,api,budget,caches,config,driver,registry,resolver,text_tx,types,mod}.rs` = G1/G3-Treiber + `LayerRegistry`; nur Verdrahtung/Härtung | `ls src/erasure` |
| `P-01` RRF-Defaults | **OFFEN:** Default `1/3,1/3,1/3` (`fusion.rs:16-23`); Hydration-Konstante `60.0` (`hydrate.rs:44`) | siehe `contextra-rank` `WP-RK-04` |
| `FilterIndex` (`RoaringBitmap`) | **FEHLT** (`rg roaring` = 0) | `Cargo.toml` |
| Vector ∥ Text | **sequenziell** (`rg "tokio::join!"` in `collection/search` = 0) | `collection/search/hybrid/query.rs:227-259` |
| Hydration | mehrere Aufrufstellen (`query.rs:341,369,475`) — Soll **genau 1×** nach RRF | `hybrid/query.rs` |
| `search_filtered_at` | **ERLEDIGT** 2026-12-05 (entfernt) | `rg search_filtered_at src tests` = 0 |
| `AUTO_EXTRACTION_REGISTRY` | **OFFEN:** `static LazyLock` (prozessglobal ⇒ Memory-Leak + Pointer-Reuse über Collection-Lebenszeiten) | `collection/crud/auto_extraction.rs:155,196,212` |
| `relate.rs` | **OFFEN:** `dummy_doc_id = DocId::from_key(from)?` für `record_keys_with_old_values`; `role_doc_id.inner() as u32` (Truncation); kein Rollback | `collection/relate.rs:61-62,132` |
| `export.rs` | `TxId::new(u64::MAX)` im Export — prüfen, dass kein Query-/Snapshot-Pfad `u64::MAX` als `seq` nutzt (P3) | `export.rs:151` |
| `bincode` | **ERLEDIGT** 2026-12-05 (aus `Cargo.toml` entfernt) | `rg bincode Cargo.toml src` = 0 |
| Clippy | 47 Fehler laut Inventar (blockiert durch `store`/`graph`/`text`-Fehler, am HEAD nicht isoliert messbar) | – |
| Panic-Fläche | **445** (428 `unwrap`, 4 `expect`, 11 `panic!`, 2 `unreachable!`) | `logs/037` |
| Loom | `loom__engine` bricht an `mvcc` (`B-06`) | siehe `mvcc` `WP-02a` |

## §2 Offene Arbeitspakete

- [ ] **`WP-00b` (`F1.2`) — `drop_collection`/`erase`-Verdrahtung & Rotfall `test_tenant_drop_…`**
  - **Depends on:** `store` `WP-E0`, `vector` `WP-02`, `text` `WP-02`, `graph` (GraphErasure) · **Scope:** `src/erasure/**`, `src/contextra_impl/collections.rs:368-400`, `src/collection/maintenance.rs:858`, `tests/{tenant_index_persistence_reload,…}.rs`
  - **Spezifikation:**
    1. **Rot-Analyse zuerst:** Test unter `RUST_LOG=trace` + `TSan` laufen lassen, Ursache in `KNOWLEDGE.md` (1 Absatz) — erst dann fixen.
    2. `Collection`-Öffnen registriert **`TextErasure`, `HnswErasure`, `GraphErasure`** (+ Store-Layer) in `LayerRegistry`; `StoreErasureKernel::accept` bekommt `expected_layers` dynamisch aus der Registry.
    3. `drop_collection_with_erasure`: `erase(Collection)` mit `AwaitLevel::Gated` → Handle nach G1 aus der Registry entfernen → Layer nach `Completed` deregistrieren (+ `hnsw_{tenant}_{col}.idx` und `__col_idx:\x00{col}` entfernen, `sync_dir`) → Namenswiederverwendung erst nach `Completed`, davor deterministisch `Err(ContextraError::Erased)`. Crash-Test (`CrashVfs`): Kill nach G1, vor G3 ⇒ Neustart setzt `drop` fort (`dropping_collections`-Marker, Batches ≤ 5 000 Keys).
    4. Atomares `delete(doc_id)` (SPEC §5 Abs. 1): eine Transaktion (`fw:{doc_id}` lesen, Doc-Tombstone, Text-Tombstones je Term, `fw:` löschen, `FilterIndex`-Entfernung, Graph-Kanten-Tombstone) → nach Commit HNSW `deleted_nodes` + `zeroize`; Reconcile beim Öffnen gegen `hnsw.last_tx_id()`; Hydration überspringt zum `seq` nicht mehr existierende Treffer (kein `OrphanedVectorReference` für reguläre Deletes).
  - **Gate:** `stress__engine` 0 rot, `san__tsan__engine` 0 rot; `cargo test -p contextra --test deletion_e2e` (Canary-Test `test_tdel_1`).

- [ ] **`WP-01..05` (`F1.3`/`F1.4`) — `bincode` raus, Commit-Pfad, Recovery**
  - **Spezifikation:** `bincode`-Dependency entfernt (war ungenutzt); offen: handgeschriebene LE-/`serde_json`-Codecs **mit Migrationsnachweis** für persistierte Intent-Formate (`tests/fixtures/intent_v1_pending.json`, Regel 3); `TxAllocator`/`CommitRuntime`/`CommitIntent` v2 (`WP-02`), fail-closed `reconcile_intents`/`restore_checkpoint` inkl. Index-Rebuild (`WP-03`, braucht `checkpoint` `WP-04`), Staging ohne Lock-Poisoning (`parking_lot`, `WP-04`), ein Commitpunkt (`commit-v2`) ohne Kompensationslogik (`WP-05`). Rote Charakterisierungstests zuerst (`recovery_and_commit_suite`).
  - **Gate:** `./scripts/verify.sh -p contextra-engine --fault --nextest`.

- [ ] **`WP-06` (`F3.1/F3.3`, `D-37`) — Einheitlicher Keyspace `TenantId::DEFAULT = TenantId(1)`**
  - **Depends on:** `types` `WP-05` · **Spezifikation:** alle Schlüssel `t:{tenant_id}:…`; Legacy-Daten unter `t:0:…` (bisheriger Default) beim ersten Öffnen **einmalig und crash-sicher** nach `t:1:…` migrieren (Manifest-Marker `keyspace_version = 2`, idempotent, resumierbar; Rollback = Marker nicht gesetzt). Migrationsnachweis (Regel 3): Fixture-DB v1 → Öffnen → alle Docs/Vektoren/Text/Graph lesbar; Crash mitten in der Migration ⇒ Neustart vollendet. `SYSTEM = 0` bleibt unberührt.
  - **Gate:** `tests/tenant_keyspace_suite.rs` + Crash-Test.

- [ ] **`WP-13` (`F3.1/F3.3`, `P-01`) — Hybrid-Hot-Path**
  - **Depends on:** `rank` `WP-RK-04`, `mvcc` `WP-05` · **Scope:** `src/collection/search/**`, `src/collection/query_builder/builder_exec.rs`, `src/filter.rs`, `src/fusion.rs`
  - **Spezifikation:**
    1. `PinGuard` (`last_seq_no` registrieren) **vor** Start der Signale; alle Signale lesen denselben `seq` (nie `u64::MAX`; `export.rs:151` prüfen).
    2. `tokio::join!(vector_search, text_search)` (Graph abhängig von Anchors, danach); keine Sync-Locks über `.await`.
    3. RAM-`FilterIndex` mit `RoaringBitmap` je Collection (Aufbau beim Open aus LSM, Pflege in Commit/Delete); Pre-Filter-Selektivität → ACORN/Over-fetch-Entscheidung (Tests `truncation_filter_recall_test` in `crates/contextra/tests/`).
    4. Gewichtetes RRF `k=60, 1.0/0.65/0.35` über **eine** Konstante (`rank`); **genau 1× Hydration nach RRF** (Zähler-Test: ein `get`-Batch je Query; `hydrate.rs:44` ohne eigene `60.0`-Konstante).
    5. Snapshot-treues `supersedes`: Filter unter dem Query-`seq` (nicht „latest“); Tests `supersedes_cascading_tombstone_*` (3×).
    6. Alle Anchors aus `HybridQuery` verwenden (`builder_exec.rs:111` nutzt heute nur `.first()` ⇒ weitere Anchors ignoriert); `search_filtered_at` ist entfernt; verbleibende deprecated Such-Aufrufer auf `Collection::query()`.
  - **Gate:** Eval (≥ 60 Queries, 100 %-Korpus): Hybrid R@1/R@5/MRR ≥ bester Einzel-Retriever, p50 < 10 ms; `./scripts/verify.sh -p contextra-engine --nextest`.

- [ ] **`WP-08`/`WP-14` (`F3.1/F3.3`) — Auto-Extraktion, `relate_*`, Worker**
  - **Spezifikation:** `AutoExtractionState` als Feld von `Collection` (statt `static LazyLock`; Lebensdauer = Collection; kein Pointer-Key); `relate_*` atomar in **einer** Transaktion mit Rollback-Guard (Drop ⇒ Rollback), echte `doc_id` statt `dummy_doc_id`, `RoleId` per `try_from` (Fehler statt Truncation `as u32`); Worker-Lebenszyklus (Start/Stop-Join, kein Task-Leak beim Drop, `DEC-16`).
  - **Gate:** `relate`-Crash-Test (Kill zwischen Kanten ⇒ alles oder nichts); `loom_relate_n_ary` (nach Migration) PASS.

- [ ] **`WP-11` (`F3.1/F3.3`, `R-1`) — Panic-Ratchet & Clippy** · **Spezifikation:** 445 Stellen → 0 im Nicht-Test-Code; Clippy-Nullstand (Truncation, deprecated Such-API); `.panic-baseline.json`-Ratchet (siehe `store` `WP-P0`). **Gate:** `clippy -p contextra-engine --all-targets -- -D warnings`; Analyzer Exit 0.

- [ ] **`WP-12` (`F3.1/F3.3`) — Concurrency/Loom** · **Depends on:** `mvcc` `WP-02a` · **Spezifikation:** Lock-Hierarchie-Test, `Send+Sync`-Assertions, Loom-Modell Commit ↔ `PinGuard`. **Gate:** `loom__engine` PASS.

- [ ] **`WP-15` (`F3.1/F3.3`, `D-44`, `D-38`, `E-43`) — Latenzbudget, Kandidatenpools & `hybrid_query_bench` (`P-17`)**
  - **Befund:** sequenzielle Signale (`hybrid/query.rs:143,158,171`), `len().await` je Query (`:103`), Vor-RRF-Filter auf hydrierten Treffern (`:105-124`); kein P1-Latenz-Bench.
  - **Depends on:** `WP-13`, `rank` `WP-RK-05`, `vector` `WP-06`, `text` `WP-09`, `store` `WP-P2`, `ports` `WP-06`.
  - **Gate:** p50 ≤ 2 ms · p99 ≤ 8 ms · ≤ 256 KiB/Query (R1, 100k × 384) · Qualitätsgate unverändert.

## §3 Handoffs
- **Wartet auf:** `store`, `vector`, `text`, `graph`, `rank`, `mvcc`, `checkpoint`, `types`. **Liefert an:** `contextra` (Fassade), `mcp`.

## Nachtrag 2026-12-03: neue Befunde (Details: `PLAN.md`, Nachtrag Rev. 9)
- [ ] **`N9-ENGINE-1`** (P1) `EmbeddingBackend::Onnx` wird still ignoriert
- [ ] **`N9-ENGINE-2`** (P2) Reparatur-Fehlermarkierung geht verloren
