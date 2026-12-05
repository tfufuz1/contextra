# PLAN.md — `contextra-engine` (Implementierungs- & Optimierungsspezifikation)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

- **Stand:** 2026-12-02
- **Basis-HEAD:** `b792f7f32` (Detail-Analyse `7c4f50b80`)
- **Normative Rangfolge (`docs/SPEC.md` §2):**
  1. `docs/SPEC.md` (MSA v3.2 – Final, inkl. Erratum `E-34`, §3.1–§3.2, §4 `R-1`–`R-9`, §5, §6.5, §7.1–§7.2, §8.3, §9, Anhang A)
  2. `docs/ENTSCHEIDUNGEN.md` (Rev. 6, `D-01`–`D-37`)
  3. `capabilities.toml` *(bekannter Drift zu `docs/SPEC.md` §3.1 — siehe §1.3 & §4)*
  4. Verifizierter Quelltext in `crates/contextra-engine/` am `HEAD b792f7f32`
  5. **Zerlegte Befund- & Stabilisierungsquellen (Rang 5, bei Widerspruch gewinnt `docs/SPEC.md` MSA v3.2):** `docs/implement/contextra-engine-implementierungsspezifikation.md`, `benchmarks/results/local_llm_contextra_bench.md`, `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` (`P-01`, `P-08`, `D-08`, `G-03`, `G-04`, `M-07`), `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md` (`P-06`, `WP-11/12`)
- **Live-Board:** [`STATUS.md`](STATUS.md) (1:1 synchron zu diesem Plan)
- **Standard-Abnahme-Gate:** `RUSTUP_TOOLCHAIN=1.89.0 ./scripts/verify.sh -p contextra-engine` *(bzw. `--workspace` bei Cross-Crate-Änderungen an `types`/`ports`/`capabilities.toml`; Fallback in Sandboxen ohne `1.89.0`: `RUSTUP_TOOLCHAIN=stable` mit Vermerk)*
- **Arbeitsregel:** Ein `WP` = ein PR; strikt disjunkter Datei-Scope (§4); bei Bugfixes zuerst roter Reproduktionstest.

---

### Quellen- & Befund-Traceability (`SPEC.md` · `Fehlerinventar` · `Audit-Plan`)
| Quelle & ID | Befund / Vorgabe für `contextra-engine` | Ziel-WP | `TASKS.md` |
| --- | --- | --- | --- |
| Fehlerinventar `M-07` · `SPEC` §3.2, §4 `R-7`/`R-9` | `autotests = false` (`Cargo.toml:8`, `[[test]] = 1` `integration.rs` ab `faa991a9d` umgesetzt); ungenutzte Deps, `experimental-diskann`, `edge-reinforcement-learning` raus | `WP-00a` | `F0.5`, `F1.1` |
| Fehlerinventar `P-08`, `M-07` · `SPEC` §3.2 #2, §5, `D-06`, `D-31`, `D-34` Rev. 6 (`E-34`) | `LicenseGate`/`OpenFastGate`, `ErasureProfile`, `CheckpointTaintPolicy` raus; `TextErasure`/`HnswErasure`/`GraphErasure` in `LayerRegistry` verdrahten; `drop_collection_with_erasure` (`Err(Erased)` bis `Completed`, `test_tenant_drop_collection_invalidates_cache_and_clears_data`); `fw:`-Tombstones & `load_index()`-Reconcile | `WP-00b` | `F1.2` |
| Fehlerinventar `G-03`, `D-08` · `SPEC` §4 `R-6`/`R-7`, §6.5 `S-07` | `bincode` raus (`F1.3`) **(erledigt 2026-12-05)**, typisierte `ContextraError::{Poisoned, DurabilityOutcomeUnknown}`; `TxAllocator` + 1-Store-Commit + `reconcile_intents` + `Contextra::restore_checkpoint` (deterministischer Index-Rebuild) | `WP-01`–`WP-05` | `F1.3`–`F1.5` |
| Fehlerinventar `P-01`, `P-08`, `G-04` · Audit `P-06`, `WP-11/12` · `SPEC` §7.1–§7.2, `D-28`, `D-37` | `contextra-db` ablösen; `TenantId::DEFAULT = TenantId(1)` + Legacy-Migration nach `t:1:`; `PinGuard`, RAM-`FilterIndex` (`RoaringBitmap`), `Vector ∥ Text`, alle Anchors (`builder_exec.rs:111`), gewichtetes RRF (`60.0 / 1.0 / 0.65 / 0.35`), 1× Hydration nach RRF, Snapshot-`supersedes` (kein `u64::MAX`), `search_filtered_at` ablösen; `AutoExtractionState` auf `Collection`, atomares `relate_*` (`RollbackGuard`, kein `dummy_doc_id`/`as u32`), fail-closed `NoopLlmGenerator`, `59` Prod-Panics → `0` | `WP-06`–`WP-14` | `F3.1/F3.3` |

---

## 1. Baseline & Evidenz (`HEAD b792f7f32`, Detail-Analyse `7c4f50b80`)

*(Hinweis zum Fortschritt seit `7c4f50b80`: Commit `faa991a9d` hat `Cargo.toml:8` auf `autotests = false` gestellt und `tests/integration.rs` gebündelt; Deps-Bereinigung (`WP-00a`) sowie `WP-00b`–`WP-14` bleiben offen.)*

### 1.1 Verifizierte Quelltext-Befunde in `crates/contextra-engine/`

| Bereich | Verifizierter IST-Befund (`Datei:Zeile`) | Norm-Abweichung / Risiko |
|---|---|---|
| **Cargo-Manifest & Features** | *(Stand vor 2026-12-05; tote Dependencies sind entfernt.)* `Cargo.toml:21,34-38` deklariert ungenutzte Deps (`blake3`, `hmac`, `sha2`, `zeroize`, `thiserror`, `bincode` — `rg` in `src/` & `tests/` = 0 Treffer); `Cargo.toml:50,55` erzwingt `experimental-diskann`; `Cargo.toml:58` führt totes `edge-reinforcement-learning = []`; `Cargo.toml:60` leitet `auto-extraction-opt-out = []` nicht an `contextra-types/auto-extraction-opt-out` weiter. | `R-7`, `D-33`, `§7.2.6` |
| **Test-Binaries** | `crates/contextra-engine/tests/` enthält **39** separate `.rs`-Integrationstests (plus 1 `.proptest-regressions`); `Cargo.toml` setzt kein `autotests = false`. | `R-9` (Soll: 4–8 Binaries) |
| **Lizenz- & Compliance-Reste** | `src/lib.rs:27,391,430` (`LicenseGate`), `src/lib.rs:250,322,357` (`ContextraConfig::deletion_proof_active`), `src/contextra_impl/lifecycle.rs:9,16-57` (`open_authorized`, `OpenFastGate`, `AuthorizedRing`, `FeatureRing`), `src/erasure/config.rs:3,15,18,31,34` (`ErasureProfile::Standard`, `CheckpointTaintPolicy::Drop`), `src/erasure/api.rs:148-152` (`rt.cfg.checkpoint_policy`). | `D-31`, `D-34` Rev. 6 (`E-34`), `F1.1`/`F1.2` |
| **Erasure-Layer & Drop (`E-34`, `D-06`)** | `src/erasure/*` und `src/background_workers/erasure_worker.rs:12-31` (`Notify`-getrieben, 0 Idle-CPU) sind implementiert, aber `lifecycle.rs:129-137` übergibt ein leeres `LayerRegistry::default()` und `collections.rs` registriert beim Open weder `TextErasure`, `HnswErasure` noch `GraphErasure`. `ScopeResolverImpl::collection` (`erasure/resolver.rs:12-53`) deckt nur `__graph:prov:{col}:` ab (nicht weitere `__graph:`/`__rel:`-Präfixe). `drop_collection_with_erasure` (`collections.rs:310-359`) entfernt Handle vor `Completed` ohne `Err(Erased)`-Sperre für Namenswiederverwendung (`test_tenant_drop_collection_invalidates_cache_and_clears_data` prüft noch sofortige Neuerstellung); `wait_completed`-Fehler (`:353`) lässt `LayerRegistry`-Eintrag still liegen. `delete_op` (`collection/crud/delete.rs:38-73`) liest nicht `fw:{doc_id}` und setzt keine Term-Tombstones; `load_index()` (`collection/mod.rs:588-617`) gleicht LSM-Deletes nicht gegen HNSW-Snapshots ab. | `§5`, `D-06`, `D-34` Rev. 6 (`E-34`), `F1.2` |
| **Commit-Pfad & Kompensation** | `DbTransaction::commit_internal` (`transaction/db_transaction_commit.rs:149-299`) führt **4** Store-Commits aus (`intent_tx`, `self.tx_id`, `stage1_tx`, `committed_tx`), `insert_hyperedge` (`:94`) läuft ohne `tx_id`/`.await`, und `compensating_actions.rs:21-382` führt nach Commitpunkt blinde Pre-Image-`put`s (`CompensateLsmAction` → Lost Update) sowie Index-Löschungen bei Updates (`CompensateHnswAction`/`Text`/`Graph`) aus. | `INV-E1..E7`, `S-01..S-04` |
| **Recovery & `TxId`-Vergabe** | 3 divergierende Recovery-Pfade (`transaction/cleanup.rs:52-131`, `lifecycle.rs:235-408`, `collection/maintenance.rs:207-310`), fail-open via `.unwrap_or(None)` (`lifecycle.rs:353`) und `Err(_) => continue` (`cleanup.rs:78`), `stages_completed` ignoriert → Delete wird fälschlich zu `Aborted`. Rohes `next_tx.fetch_add` in `cleanup.rs:31,108`, `db_transaction_commit.rs:227,288`, `collections.rs:233`, `collection/tx.rs:27`. `std::sync::Mutex` + `into_inner()` 10× in `db_transaction.rs:69-156`, 17× in `db_transaction_commit.rs:27-219`, 2× in `db_transaction_rollback.rs:71,78`. | `INV-E5`, `INV-E8`, `INV-E9` |
| **Checkpoint-Restore (`S-07`)** | `Contextra::restore_checkpoint` existiert am `HEAD` **nicht** (`crates/contextra-checkpoint/src/store.rs:760` bietet `restore_checkpoint(&self, name: &str) -> Result<CheckpointMeta>`). Es fehlt der Engine-Vertrag, nach Store-Rollback HNSW-, Text-, Graph- und `FilterIndex` vor Lesefreigabe deterministisch neu aufzubauen. | `§6.5` (`S-07`), `F1.5` |
| **Mandanten-Keyspace (`D-37`)** | Gespaltene Registries `collections: RwLock<AHashMap<String, Arc<Collection<LsmStorage>>>>` und `tenant_collections: RwLock<TenantCollectionMap>` (`lib.rs:378-395`), `collection()` (`collections.rs:130-228`) nutzt ungescopeten `LsmStorage` (`name == "default"`-Sonderzweig in `collection/mod.rs:521-543`), `scan_pending_intents` (`lifecycle.rs:411-455`) scannt keine `t:<id>:`-Tenants. In `contextra-types/src/types/domain/ids.rs:37` steht `TenantId::DEFAULT` noch auf `Self(0)` (`SYSTEM`). | `§7.1`, `D-37`, `F3.1/F3.3` |
| **Hybrid-Search-Hot-Path (`§7.2`)** | *(`search_filtered_at` entfernt 2026-12-05; Zeilenangaben historisch.)* `builder_exec.rs:51-55` holt `snapshot_seq()` ohne `PinGuard`; `filtered.rs:27-173` führt Full-/Prefix-LSM-Scans je Filter-Query aus; `query.rs:131-171` führt Vector, Text, Graph sequentiell aus und ignoriert `_on_signal_failure` (`:76`); `query.rs:228,256,278` ruft deprecated `search_filtered_at` auf; `query.rs:341-376,475` hydriert **vor** RRF und `builder_exec.rs:75` filtert danach ein zweites Mal; `builder_exec.rs:111-115` übernimmt nur `a.first()` statt aller Graph-Anchors; `fusion.rs:21` & `saos.rs:163-165` nutzen `(1/3, 1/3, 1/3)`; `query.rs:570` / `links.rs:222` liest `supersedes`-Links mit `u64::MAX`. | `§7.2`, `D-35`, `P-01`, `F3.1/F3.3` |
| **Engine-Hygiene (`§7.2.6`)** | `AUTO_EXTRACTION_REGISTRY` (`auto_extraction.rs:155-228`) ist ein unbegrenzter globaler `LazyLock<RwLock<AHashMap<usize, ...>>>` mit `Arc::as_ptr(&self.kv_locks) as usize`; `NoopLlmGenerator` (`auto_extraction.rs:67-73`) gibt stilles `Ok("[]")` zurück; `relate_bidirectional` (`relate.rs:93-97`) nutzt 2 Tx; `relate_n_ary` (`relate.rs:107-210`) ignoriert `predicate`, trunciert `role_doc_id.inner() as u32` (`:132`), ruft weder `record_keys_with_old_values` noch Rollback-Guard auf; `relate_with_provenance` (`:38,61,71`) nutzt `u64::MAX`, `dummy_doc_id` und `?` ohne Rollback; `collections.rs:111-120` & `216-225` doppelte Expiry-Worker-Logik; `collection/mod.rs:704` untracked `tokio::spawn`; **59** Nicht-Test-Stellen mit `unwrap`/`expect`/`panic!`/`unreachable!` (`rg` auf `src/`). | `§7.2.6`, `R-1`, `F3.1/F3.3` |

### 1.2 Benchmark- & Retrieval-Evidenz (`benchmarks/results/local_llm_contextra_bench.md`)
- **`P-01` (belegt):** Unter bisheriger ungewichteter 1:1-Fusion verdrängen schwache BM25-Treffer exakte Vektor-Rang-1-Treffer:
  - `nomic-embed-text:latest` (768d): HNSW R@1 **87,5 %** / MRR **0,938** vs. Hybrid-RRF **81,2 %** / **0,906** (`−6,3 pp`).
  - `qwen3-embedding:0.6b` (1024d): HNSW R@1 **100,0 %** / MRR **1,000** vs. Hybrid-RRF **87,5 %** / **0,938** (`−12,5 pp`).
  - Abhilfe in `F3.1/F3.3` (`WP-13`): Gewichtetes RRF mit Defaults `k_rrf = 60.0`, `w_vec = 1.0`, `w_text = 0.65`, `w_graph = 0.35`.
- **Engine-Durchsatz:** Für `contextra-engine` existiert am `HEAD` wegen des verworfenen Swap-Laufs noch keine gültige Scale-/Commit-Baseline (`WP-10` liefert `engine_commit_fsync_count` und `engine_search_hybrid` gemäß `§8.3`).

### 1.3 Abweichung `capabilities.toml` vs. `docs/SPEC.md` §3.1
- `capabilities.toml:79-90` führt für `contextra-engine` noch `contextra-crypto` und `contextra-sys` in `may_depend_on` (`:87`) sowie veralteten Text `Compute Pool und Asynchrone Storage-Execution Layer (ADR-N02)` (`:83-84`).
- Normativ (`docs/SPEC.md` §2 & §3.1) darf `contextra-engine` (Ring 3/C) **ausschließlich** abhängen von:
  `contextra-checkpoint`, `contextra-graph`, `contextra-mvcc`, `contextra-ports`, `contextra-rank`, `contextra-store`, `contextra-text`, `contextra-types`, `contextra-vector`.
- Sync von `capabilities.toml` erfolgt im Workspace-Scope `F1.1` / `F3.1/F3.3` (und Auflösung von `contextra-db` gemäß `D-28`).

---

## 2. Schwachstellen- und Optimierungsmatrix (`F0.5`–`F3.1/F3.3`)

| ID | Komponente (`Datei:Zeile`) | IST-Schwachstelle | Zielmaßnahme & Trade-off | Prio | Norm-Ref | WP |
|---|---|---|---|---|---|---|
| **E-01** | `Cargo.toml:21,34-38,50,55,58`, `tests/` | Ungenutzte Deps (`blake3`, `hmac`, `sha2`, `zeroize`, `thiserror`), `experimental-diskann`, `edge-reinforcement-learning`, 39 Test-Binaries | Deps/Features entfernen, `autotests = false` + Konsolidierung auf ≤ 8 Test-Binaries | **P0** | `R-7`, `R-9`, `D-33`, `F0.5`/`F1.1` | `WP-00a` |
| **E-02** | `lib.rs:27,250,391,430`, `lifecycle.rs:9,16-57`, `erasure/config.rs:3,15,18` | `LicenseGate`/`OpenFastGate`, `deletion_proof_active`, `ErasureProfile`, `CheckpointTaintPolicy`, leeres `LayerRegistry` (`lifecycle.rs:131`), ungescopetes `ScopeResolverImpl::collection`, fehlende `D-06`-Sperre in `drop_collection_with_erasure`, unvollständiges `delete_op` (`fw:`) | Lizenz-/Compliance-Reste raus (`E-34`), `TextErasure`/`HnswErasure`/`GraphErasure` beim Open registrieren, `D-06` (`Err(Erased)` bis `Completed`), `fw:`-Tombstones + `load_index()`-Reconcile | **P0** | `§5`, `D-06`, `D-31`, `D-34` Rev. 6, `F1.2` | `WP-00b` |
| **E-03** | `Cargo.toml:36` | `bincode` Dependency (`RUSTSEC-2025-0141`, 0 Code-Nutzer in `engine`), noch opakes Error-Mapping | `bincode` entfernen (`F1.3`) **(erledigt 2026-12-05)**, typisierte `ContextraError::{Poisoned, DurabilityOutcomeUnknown}` nutzen (`R-6`), rote Charakterisierungstests anlegen | **P0** | `R-6`, `R-7`, `F1.3` | `WP-01` |
| **E-04** | `collection/tx.rs:27`, `collections.rs:233`, `cleanup.rs:31,108`, `db_transaction_commit.rs:227,288`, `intent.rs:24` | 10× rohes `next_tx.fetch_add`, `allocate_tx` zählt über `MAX_COLLECTION_SEQUENCE`, Intent v1 ohne `ops`/`data_tx`/`format` | Zentraler `TxAllocator` (`CAS`, kein Überlauf-Increment) + `CommitRuntime` + Intent v2 (`#[serde(default)]`) + Flag `commit-v2` | **P1** | `INV-E8`, `DEC-03`, `DEC-05`, `F1.4` | `WP-02` |
| **E-05** | `cleanup.rs:52-131`, `lifecycle.rs:235-408`, `maintenance.rs:207-310`, `diagnostics.rs` | 3 divergierende Recovery-Pfade, fail-open (`unwrap_or(None)`, `Err(_)=>continue`), Delete-Fehlklassifikation; `restore_checkpoint` fehlt | Eine fail-closed `reconcile_intents` (`INV-E5`) + `Contextra::restore_checkpoint` mit deterministischem Index-Rebuild (`S-07`) | **P0** | `§6.5`, `INV-E5`, `F1.4`/`F1.5` | `WP-03` |
| **E-06** | `db_transaction.rs:15-156`, `db_transaction_commit.rs:27-219`, `db_transaction_rollback.rs:71,78` | `std::sync::Mutex` + 29× `into_inner()` bei Poison | `parking_lot::Mutex` + `record_doc_op`/`take_staging`, nie über `.await` (`INV-E9`) | **P1** | `DEC-06`, `INV-E9`, `F1.4` | `WP-04` |
| **E-07** | `db_transaction_commit.rs:149-299`, `compensating_actions.rs` | 4 Store-Commits/Tx, blinde Pre-Image-Kompensation (Lost Update), Index-Löschung bei Update, ungeschützter `insert_hyperedge` (`:94`), fehlende Cancel-Sicherheit | 1 Store-Commit (`data + Pending{v2}`), detached `finalize.rs` (Semaphore 64, 3 Retries), `DurabilityOutcomeUnknown -> Degraded`, `compensating_actions.rs` löschen | **P0** | `INV-E1..E7`, `DEC-01`, `DEC-04`, `F1.4` | `WP-05` |
| **E-08** | `lib.rs:378-395`, `collections.rs:18-297`, `lifecycle.rs:147,411-455`, `ext:contextra-db` | Gespaltene Registry, `TenantId::DEFAULT` Migration auf `TenantId(1)` fehlt, Legacy-Keys ungescopet, `contextra-db` Shim aktiv | `contextra-db` auflösen (`D-28`), eine `BTreeMap<(TenantId, String), Arc<Collection<TenantScopedStorage<Arc<LsmStorage>>>>>`-Registry, `TenantId::DEFAULT = TenantId(1)`, einmalige Migration nach `t:1:`, `reconcile_intents` über alle `t:`-Tenants | **P0** | `§7.1`, `D-28`, `D-37`, `F3.1/F3.3` | `WP-06` |
| **E-09** | `collections.rs:111-120,216-225`, `background_workers/expiry_workers.rs`, `collection/mod.rs:704` | Doppelte Expiry-Worker-Starts, untracked `tokio::spawn` in `check_and_trigger_community_detection` | Genau 1 Expiry-Worker je `(TenantId, String)` + Kind-`CancellationToken` im `TaskTracker` | **P2** | `DEC-16`, `F3.1/F3.3` | `WP-08` |
| **E-10** | `tx_alloc.rs`, `Cargo.toml`, `chunker/`, `capabilities.toml` | Übergangs-Shims, `commit-v2`-Flag, Chunker-Migration (`D-32`) | Shims entfernen, `commit-v2` als Standard, Chunker nach `contextra` abgeben, Doku/Manifest-Sync | **P1** | `D-32`, `F3.1/F3.3` | `WP-09` |
| **E-11** | `benchmarks/contextra-bench` | Fehlende gültige Engine-Commit-/Hybrid-Messung | `wp10_store_commit_count` (= 1) + `engine_commit` / `engine_search_hybrid` Benches | **P1** | `§8.3`, `F3.1/F3.3` | `WP-10` |
| **E-12** | `src/**` (59 Stellen), Tests | 59 Nicht-Test-Treffer für `unwrap`/`expect`/`panic!`/`unreachable!`; fehlende Lock-/`Send+Sync`-Nachweise | Panic-Abbau auf 0 (`R-1`) + Lock-/Loom-/`Send+Sync`-Verifikation | **P1** | `R-1`, `F3.1/F3.3` | `WP-11`, `WP-12` |
| **E-13** | `builder_exec.rs:51,75,111`, `query.rs:76,131-171,228,256,278,341-475,570`, `filtered.rs:27-173`, `fusion.rs:21`, `links.rs:222` | Kein `PinGuard` vor Signalen, LSM-Scans statt RAM-Filter, sequentielle Signale, nur 1 Graph-Anchor, `(1/3,1/3,1/3)`-RRF (`P-01`), Vor-RRF-Hydration + Post-RRF-Doppelfilter, `u64::MAX` in `supersedes`, deprecated Such-API (`search_filtered_at` entfernt 2026-12-05) | `CheckpointPinGuard`, RAM-`FilterIndex` (`roaring::RoaringBitmap`, `u32`-Slots), `tokio::join!(vector_search_at, text_search_at)`, alle Anchors, `on_signal_failure` strikt, gewichtetes RRF (`60.0 / 1.0 / 0.65 / 0.35`), **1× Hydration nach RRF**, Snapshot-`supersedes` unter `seq` | **P0** | `§7.2`, `D-35`, `P-01`, `F3.1/F3.3` | `WP-13` |
| **E-14** | `auto_extraction.rs:67-73,155-228`, `Cargo.toml:60`, `relate.rs:38,61,71,93-210` | Globale `AUTO_EXTRACTION_REGISTRY` (`Arc::as_ptr`), stilles `NoopLlmGenerator`, fehlende Feature-Weiterleitung, 2-Tx-`relate_bidirectional`, `relate_n_ary` ohne `predicate` / mit `as u32`-Truncation / ohne Rollback-Guard | `AutoExtractionState` auf `Collection`, `auto-extraction-opt-out`-Forwarding, ehrliches fail-closed `NoopLlmGenerator`, 1-Tx-`relate_bidirectional`, vollständiges `relate_n_ary` & `relate_with_provenance` | **P1** | `§7.2.6`, `F3.1/F3.3` | `WP-14` |

---

## 3. Kapselung & Systeminvarianten

### 3.1 Schichtgrenzen & Ownership (Ring 3)
- **Abhängigkeitsrichtung:** `lib.rs` → `contextra_impl/*` → `collection/*` / `background_workers/*` / `erasure/*` → `transaction/*` → Ring-0/1-Ports & Indizes. **Keine Rückwärtskanten** (`transaction/*` und `collection/*` importieren niemals `contextra_impl`).
- **Kanonische Ownership:**
  - `Contextra.storage: Arc<LsmStorage>` — geteilt über `TenantScopedStorage::new(Arc::clone(&self.storage), tenant_id)` für jede Collection (`t:{tenant_id}:...`).
  - `Contextra.collections: tokio::sync::RwLock<BTreeMap<(TenantId, String), Arc<Collection<TenantScopedStorage<Arc<LsmStorage>>>>>>` — **einzige** Collection-Registry (`D-37`).
  - `Contextra.dropping_collections: parking_lot::Mutex<BTreeSet<(TenantId, String)>>` — synchroner Namensschutz ab G1 bis `Completed` (`D-06`).
  - `Contextra.tx_alloc: TxAllocator` & `Contextra.commit_rt: CommitRuntime` (`TaskTracker` + Semaphore 64) — globale, monotone Sequenz & begrenzte Finalisierungs-Queue.
  - `Contextra.erasure: ErasureRuntime` — `StoreErasureKernel` + `LayerRegistry` + `Notify`-getriebener `erasure_worker_loop` (0 Idle-CPU).
  - `Collection.filter_index: parking_lot::RwLock<FilterIndex>` & `Collection.auto_extraction_state: parking_lot::RwLock<Option<AutoExtractionState>>` — instanzgebunden, keine globalen Statiken.
  - `DbTransaction`: `!Clone`, konsumiert durch `commit(self)` oder `rollback(self)`; Drop triggert Best-Effort-Cleanup uncommitteter Staging-Daten.

### 3.2 Verbindliche Invarianten (`INV-E1`–`INV-E9`)
- **`INV-E1` (Ein durabler Commitpunkt):** Genau 1 Store-Tx (`self.tx_id`) enthält Daten-Writes + `CommitIntent::Pending { format: 2, ops, data_tx, .. }`. Davor existiert nichts Durables; danach ist der Commit endgültig.
- **`INV-E2` (Vorwärts statt Kompensation):** Nach dem Store-Commitpunkt niemals Pre-Image-`put`s und niemals Index-Löschungen im Fehlerpfad.
- **`INV-E3` (Unbekanntes Ergebnis):** Bei `ContextraError::DurabilityOutcomeUnknown` weder Rollback noch `Aborted`; Aufrufer erhält den Fehler, Collection geht in `Degraded`, `reconcile_intents` klärt beim Open.
- **`INV-E4` (Idempotenz):** Index-Operationen (`VectorIndex`, `TextIndex`, `GraphIndex`) unter `data_tx` sind idempotent bei Wiederholung.
- **`INV-E5` (Fail-Closed Recovery):** `reconcile_intents` propagiert jeden Lese-, Parse- oder Schreibfehler (`Err`), niemals `unwrap_or(None)` oder stilles `continue`.
- **`INV-E6` (Cancel-Sicherheit):** `finalize_commit` läuft detached auf `CommitRuntime::tracker`; Future-Drop des Aufrufers bricht Index-Anwendung nicht ab.
- **`INV-E7` (Keine unprotokollierten Mutationen):** Auch Hyperedges (`stage_hyperedge`) laufen über `data_tx` und werden erst in `finalize` angewendet.
- **`INV-E8` (Zentrale Id-Vergabe):** Alle `TxId`s stammen aus `TxAllocator::alloc()`; bei Erschöpfung (`> MAX_COLLECTION_SEQUENCE`) wird der Zähler per CAS **nicht** weiter erhöht.
- **`INV-E9` (Kein Lock-Poisoning, strenge Hierarchie):**
  - `L0 Contextra::collections` (`tokio::sync::RwLock`, vor Collection-Konstruktion freigeben)
  - `< L1 Collection::consolidation_guard` (`tokio::sync::Mutex`)
  - `< L2 Collection::kv_locks` (`16` Shards, `lock_many_sorted`)
  - `< L3 parking_lot`-Blätter (`dropping_collections`, `filter_index`, `auto_extraction_state`, `embedder`, `config`, `clock`, `metrics`, `DbTransaction`-Staging) — **L3 niemals über `.await`** (`clippy::await_holding_lock = deny`).

### 3.3 Commit-Zustandsmaschine (`commit-v2`) & Hybrid-Hot-Path
```text
Commit:  Staging ──(Store-Tx: Daten + Intent Pending{v2})──► Committed*
           ──(detached finalize, ≤3 Retries 50/100/150 ms)──► Applied ──(lazy)──► Intent Committed
           ──(Finalize-Err / DurabilityOutcomeUnknown)──────► Degraded (Open-Recovery holt nach)

Query:   CheckpointPinGuard(seq = last_seq_no)
           ──► FilterIndex.eval(filter, memory_type) -> Option<RoaringBitmap>
           ──► tokio::join!(vector_search_at(seq, bitmap), text_search_at(seq, bitmap))
           ──► (optional) graph_search_at(all_anchors, seq)
           ──► gewichtetes RRF (k=60.0, w_vec=1.0, w_text=0.65, w_graph=0.35)
           ──► exakt 1× Hydration Top-k / Top-rerank_k via storage.get_at_seq(doc_key, seq)
           ──► Snapshot-treues supersedes unter seq (nie u64::MAX)
```

---

## 4. Abhängigkeitsgraph (DAG) & Cross-Crate-Schnittstellen

### 4.1 Interner WP-DAG (`contextra-engine`)
```text
WP-00a (F0.5/F1.1: autotests + Deps/License)
  ├──► WP-00b (F1.2: Erasure-Entschlackung, LayerRegistry, D-06, delete fw:)
  │      └──► WP-02 (F1.4: TxAllocator, CommitRuntime, Intent v2)
  │             ├──► WP-03 (F1.4/F1.5: reconcile_intents + restore_checkpoint S-07)
  │             └──► WP-04 (F1.4: parking_lot Staging)
  │                    └──► WP-05 (F1.4: commit-v2 + finalize.rs, comp_actions del)
  └──► WP-01 (F1.3/F1.4: bincode raus [erledigt] + rote Charakterisierungstests)
         ├──► WP-03, WP-05
         └──► WP-12 (F3.1/F3.3: Lock-Hierarchie, Loom, Send+Sync)

WP-03 ──► WP-06 (F3.1/F3.3: D-37 TenantId(1)-Keyspace & Migration, D-28 contextra-db) ──► WP-08 (F3.1/F3.3: Worker-Lifecycle)
{WP-05, WP-06} ──► WP-13 (F3.1/F3.3: §7.2 FilterIndex, PinGuard, Vector||Text, RRF, 1× Hydration) ──► WP-14 (F3.1/F3.3: AutoExtractionState, relate_*)
{WP-05, WP-08} ──► WP-09 (F3.1/F3.3: Shim-/Flag-Cleanup, chunker-Übergabe, Doku-Sync)
WP-05 ──► WP-10 (F3.1/F3.3: Store-Commit-Count & Benchmarks)
{WP-09, WP-10} ──► WP-11 (F3.1/F3.3: Zero-Panic Ratchet 59 -> 0)
```
*(Hinweis: Das frühere `WP-07` Erasure-Journal entfällt, da `StoreErasureKernel` + `erasure_worker` aus `E-34` in `WP-00b` fertig verdrahtet werden.)*

### 4.2 Disjunkte Datei-Ownership (Pfade relativ zu `crates/contextra-engine/`, außer `ext:`)

| WP | Global-Phase | Create | Modify | Delete |
|---|---|---|---|---|
| **WP-00a** | `F0.5` / `F1.1` | `tests/engine_suite.rs` *(konsolidierte Test-Einstiege, ≤ 8 Binaries)* | `Cargo.toml`, `src/lib.rs`, `src/contextra_impl/lifecycle.rs` | 31–35 überzählige `tests/*.rs`-Binaries (als Module in ≤ 8 Binaries überführt) |
| **WP-00b** | `F1.2` | `src/erasure/text_tx.rs` *(Adapter `TextTxSource`)* | `src/erasure/{config,api,resolver,mod}.rs`, `src/contextra_impl/{lifecycle,collections}.rs`, `src/collection/{mod,maintenance}.rs`, `src/collection/crud/delete.rs`, `src/lib.rs` (`ContextraConfig`) | `CheckpointTaintPolicy`/`ErasureProfile`-/`deletion_proof_active`-Felder |
| **WP-01** | `F1.3` / `F1.4` | `tests/recovery_and_commit_suite.rs` *(rote Repros)* | `Cargo.toml` (`bincode` raus) **(erledigt 2026-12-05)** | – |
| **WP-02** | `F1.4` | `src/tx_alloc.rs`, `tests/fixtures/intent_v1_pending.json` | `src/lib.rs`, `src/collection/tx.rs`, `src/transaction/{intent,mod}.rs` | – |
| **WP-03** | `F1.4` / `F1.5` | `src/transaction/recovery.rs` | `src/transaction/{cleanup,mod}.rs`, `src/contextra_impl/{lifecycle,diagnostics}.rs`, `src/collection/maintenance.rs` | – |
| **WP-04** | `F1.4` | – | `src/transaction/{db_transaction,db_transaction_rollback}.rs` | – |
| **WP-05** | `F1.4` | `src/transaction/finalize.rs` | `src/transaction/{db_transaction_commit,mod}.rs`, `src/collection/crud/{insert,update,delete}.rs` | `src/transaction/compensating_actions.rs` |
| **WP-06** | `F3.1/F3.3` | `tests/tenant_keyspace_suite.rs` | `src/contextra_impl/{lifecycle,collections,crud,diagnostics}.rs`, `src/transaction/recovery.rs`, `src/erasure/api.rs`, `src/collection/mod.rs`, `src/lib.rs` | `TenantCollectionMap`, `ext:crates/contextra-db/` *(koordinierter Workspace-PR)* |
| **WP-08** | `F3.1/F3.3` | – | `src/contextra_impl/collections.rs`, `src/background_workers/{expiry_workers,mod}.rs`, `src/collection/mod.rs` | – |
| **WP-09** | `F3.1/F3.3` | – | `Cargo.toml`, `src/lib.rs`, `src/tx_alloc.rs`, `src/transaction/mod.rs`, `AGENTS.md`, `API.md`, `SPEC.md`, `ext:capabilities.toml` | `src/chunker/` *(nach Übergabe an `contextra`, `D-32`)* |
| **WP-10** | `F3.1/F3.3` | `ext:benchmarks/contextra-bench/benches/engine_commit.rs` | `tests/recovery_and_commit_suite.rs` | – |
| **WP-11** | `F3.1/F3.3` | – | `src/transaction/*`, `src/contextra_impl/*`, `src/collection/*`, `src/erasure/*` | – |
| **WP-12** | `F3.1/F3.3` | `tests/concurrency_suite.rs` | – | – |
| **WP-13** | `F3.1/F3.3` | `src/filter_index.rs` | `Cargo.toml` (`roaring`), `src/collection/mod.rs`, `src/collection/crud/{insert,update,delete}.rs`, `src/collection/search/{basic,checkpoint,filtered,hydrate}.rs`, `src/collection/search/hybrid/{mod,query}.rs`, `src/collection/query_builder/{builder_exec,weights}.rs`, `src/fusion.rs` | – |
| **WP-14** | `F3.1/F3.3` | – | `Cargo.toml` (`auto-extraction-opt-out`), `src/collection/crud/auto_extraction.rs`, `src/collection/relate.rs`, `src/collection/mod.rs` | `AUTO_EXTRACTION_REGISTRY` |

### 4.3 Cross-Crate-Vorbedingungen & -Schnittstellen

| Partner-Crate | Benötigte Änderung / Vertrag | Blockiert Engine-WP |
|---|---|---|
| `contextra-types` | `ErasureProfile`/`CheckpointTaintPolicy` entfernen (`F1.2`); `size_of::<ContextraError>() <= 24`, `bincode` raus, `Poisoned`/`DurabilityOutcomeUnknown` (`F1.3`); `TenantId::DEFAULT = TenantId(1)` (`F3.1/F3.3`); `FusionWeights::default()` auf `(1.0, 0.65, 0.35)` normiert bzw. Engine-Override (`§7.2`); `HybridQuery::graph_anchors: Vec<EntityId>` (`builder_exec.rs:111`). | `WP-00b`, `WP-01`/`WP-05`, `WP-06`, `WP-13` |
| `contextra-ports` | `license.rs`/`plugin.rs`/`ledger.rs` entfernen (`F1.1`/`F1.2`); `Index`-Ports (`VectorIndex`, `TextIndex`, `GraphIndex`) unter gleicher `data_tx` idempotent (`DEC-15`); `StorageEngine` auf `KvPair = (Bytes, Bytes)` (`S-05`, `F3.2`) + `get_at_seq`/`pin_checkpoint`. | `WP-00a`, `WP-05`, `WP-13` |
| `contextra-store` | `StoreErasureKernel` (`K-51`, lazy Journal ≤ 64 KiB, dynamische `expected_layers` — `F1.2`); `DurabilityOutcomeUnknown` + `Poisoned` (`F1.4`); `TenantScopedStorage` (`t:1:`) + `(Bytes, Bytes)` (`F3.2`). | `WP-00b`, `WP-05`, `WP-06` |
| `contextra-graph` | Schlankes `GraphErasure: ErasureLayer` (`F1.2`); `bincode` raus (`F1.5`); `CsrBase + GraphDelta` & Zero-Copy-PPR (`F3.7`). | `WP-00b`, `WP-13` |
| `contextra-text` | `TextErasure` (`F1.2`); `CTM2`/`CTF2` Codec (`F1.5`); In-RAM-Tombstones & `DeltaPostingBuffer` & `64-MiB-SIEVE` (`F3.5`). | `WP-00b`, `WP-13` |
| `contextra-vector` | `HnswErasure` Leak-Fix + on-disk Persist/Unlink (`F1.2`); `bincode` raus (`F1.3`); `experimental-diskann` raus (`F1.7`); Read-only Search + `filtered_search_at` mit Bitmap/Predicate (`F3.4`). | `WP-00a`, `WP-00b`, `WP-13` |
| `contextra-rank` | Gewichtete RRF-Defaults `k_rrf = 60.0`, `w_vec = 1.0`, `w_text = 0.65`, `w_graph = 0.35` (`§7.2`, `P-01`). | `WP-13` |
| `contextra-checkpoint` | `HardlinkCloner` `.tmp`-Fix + `PersistentCheckpointStore::restore_checkpoint(&self, name: &str) -> Result<CheckpointMeta>` (`S-07`, `F1.5`). | `WP-03` |
| `contextra`, `contextra-bench`, `capabilities.toml` | Auflösung `contextra-db` (`D-28`): Direktabhängigkeit auf `contextra-engine`; `capabilities.toml` auf `docs/SPEC.md` §3.1 angleichen (`contextra-crypto`/`contextra-sys` aus `engine` streichen); `chunker/`-Umzug nach `contextra` (`D-32`). | `WP-00a`, `WP-06`, `WP-09` |

---

## 5. Detail-Spezifikation der Arbeitspakete (`WP-00a`–`WP-14`)

### `WP-00a` — Test-Konsolidierung & Dep-/License-Rückbau (`F0.5`, `F1.1`)
- **Ziel & Norm:** `docs/SPEC.md` §3.1, §3.2 #3, §4 `R-9`, `D-31`, `D-33`.
- **Scope:** `Cargo.toml`, `tests/` (39 `.rs`-Binaries → max. 6–8 thematische Binaries mit `autotests = false`), `src/lib.rs`, `src/contextra_impl/lifecycle.rs`. Out-of-Scope: `src/erasure/*`, `bincode` (`WP-01`), `capabilities.toml` (Workspace-`F1.1`).
- **Umsetzung:**
  1. In `Cargo.toml`: entfernen von `blake3` (`:21`), `zeroize` (`:34`), `thiserror` (`:35`), `hmac` (`:37`), `sha2` (`:38`), `dev-dependencies.contextra-vector.features = ["experimental-diskann"]` (`:50`), `experimental-diskann` (`:55`) und `edge-reinforcement-learning` (`:58`).
  2. `autotests = false` in `[package]` setzen und die 39 `tests/*.rs`-Dateien in ≤ 8 `[[test]]`-Binaries bündeln (z. B. `recovery_and_commit`, `hybrid_search`, `tenant_isolation`, `auto_extraction`, `chunker_and_export`, `concurrency_and_locks`, `crud_and_oracle`, `metrics_and_decay`).
  3. Lizenz-Reste entfernen: `LicenseGate`, `AuthorizedRing`, `FeatureRing`, `OpenFastGate` aus `src/lib.rs:27,391,430` und `src/contextra_impl/lifecycle.rs:9,16-57` streichen; `Contextra::open(path)` und `Contextra::open_with_config(path, config)` direkt ausführen (ohne `open_authorized`).
- **Tests & Gate:** `cargo clippy -p contextra-engine --all-targets -- -D warnings && cargo test -p contextra-engine --locked` (Verifikation: ≤ 8 Test-Binaries unter `target/debug/deps/`).

### `WP-00b` — Erasure-Entschlackung, Layer-Verdrahtung & atomares `delete` (`F1.2`, `D-34` Rev. 6, `D-06`)
- **Ziel & Norm:** `docs/SPEC.md` §5, Anhang A (`E-34`), `D-06`, `D-34` Rev. 6. **Zwingend:** `src/erasure/*` und `src/background_workers/erasure_worker.rs` bleiben als schlanker Löschkern erhalten!
- **Scope:** `src/erasure/{config,api,resolver,mod}.rs`, `src/erasure/text_tx.rs` (neu), `src/contextra_impl/{lifecycle,collections}.rs`, `src/collection/{mod,maintenance}.rs`, `src/collection/crud/delete.rs`, `src/lib.rs`.
- **Konkrete Typen & Signaturen:**
  - `ContextraConfig` (`src/lib.rs:227-273`): `deletion_proof_active` entfernen.
  - `ErasureConfig` (`src/erasure/config.rs:8-20`): `checkpoint_policy: CheckpointTaintPolicy` (`:15`) und `profile: ErasureProfile` (`:18`) entfernen; `EraseOptions.policy` auf schlankes `EraseOptions { reason, await_level }` kürzen; `erasure/api.rs:148-152` anpassen.
  - `Collection<S, V>` (`src/collection/mod.rs:280`): `text_index: Arc<InvertedIndex<S>>` (statt By-Value) für gemeinsame Ownership mit `TextErasure`; neuer Adapter `pub(crate) struct EngineTextTxSource` (`impl TextTxSource`) in `src/erasure/text_tx.rs`.
  - Verdrahtung in `collections.rs` (`collection_with_language_and_tenant` & `collection_with_language`): beim Laden jeder Collection registriert `Contextra`:
    - `LayerOrder::Text` → `Arc::new(TextErasure::new(Arc::clone(&col.text_index), text_tx_src, TextErasureConfig::default(), store_gate.clone()))`
    - `LayerOrder::Graph` → `Arc::new(GraphErasure::new(Arc::clone(&col.graph_index), ...))` *(aus `contextra-graph` `F1.2`)*
    - `LayerOrder::Vector` → `Arc::new(HnswErasure::new(Arc::clone(&col.index)))`
    über `self.register_erasure_layer(...)` in `LayerRegistry`.
  - `ScopeResolverImpl::collection` (`src/erasure/resolver.rs:12-53`): zusätzlich zu `__col:{col}:\0`, `__txt:{col}:`, `__graph:prov:{col}:`, `__col_idx:\0{col}` auch `__rel:{col}:` sowie alle `__graph:*:{col}:`-Präfixe aufnehmen; `erasure_extra_document_keys` (`maintenance.rs:870-886`) mit `ResolvedScope` abgleichen.
  - `drop_collection_with_erasure` (`collections.rs:310-359`, `D-06`):
    1. `(tenant_id, name)` in `self.dropping_collections` eintragen.
    2. `erase(EraseTarget::Collection { tenant: tenant_id, collection: name.into() }, EraseOptions { await_level: AwaitLevel::Gated, .. })` starten.
    3. Unmittelbar nach `Gated` Collection-Handle aus Registry entfernen.
    4. Bis `ErasureState::Completed` liefert `collection_for_tenant` / `collection_with_language_and_tenant` deterministisch `Err(ContextraError::Erased)`.
    5. Nach `wait_completed(id).await`: bei `Ok(())` `LayerRegistry::remove_collection(&reg_key)`, `hnsw_{tenant}_{col}.idx` entfernen + `sync_dir` und Namen aus `dropping_collections` freigeben; bei `Err` fail-closed (`tracing::error!`, Diagnose/Health `Degraded`, Name bleibt gesperrt).
  - Atomares `delete(doc_id)` (`src/collection/crud/delete.rs:38-73`): innerhalb `delete_op` `fw:{doc_id}` lesen, Doc-Tombstone + Term-Tombstones für jeden Term setzen, `fw:{doc_id}` löschen, Graph-Kanten tombstonen, nach Store-Commit `HnswIndex::delete` (`deleted_nodes` + `zeroize` RAM-Slot); `Collection::load_index()` (`collection/mod.rs:588-617`) gleicht LSM-Deletes gegen geladenen HNSW-Snapshot ab; `hydrate.rs:58-60` überspringt zum Snapshot `seq` gelöschte Docs ohne `OrphanedVectorReference`.
  - Alt-`<data_dir>/erasure/ledger.log`: beim `open` einmalig per `tracing::info!` protokollieren und ignorieren (`docs/SPEC.md` §5.5).
- **Tests & Gate:** `test_tenant_drop_collection_invalidates_cache_and_clears_data` auf `D-06` (`Err(ContextraError::Erased)` vor `Completed`, frisches leeres Handle nach `Completed`) umstellen; `delete_retire` + `erase(Purged)` + `compact()` + `layer_registry_wired` Tests grün; `./scripts/verify.sh -p contextra-engine`.

### `WP-01` — `bincode`-Entfernung & rote Charakterisierungstests (`F1.3`, `F1.4`) — Dependency-Teil erledigt 2026-12-05, Charakterisierungstests offen
- **Ziel & Norm:** `docs/SPEC.md` §4 `R-6`, `R-7`, §9 `F1.3`.
- **Scope:** `Cargo.toml:36` (`bincode` entfernen), `tests/recovery_and_commit_suite.rs` (rote Charakterisierungstests).
- **Umsetzung:**
  1. `bincode = { workspace = true }` aus `crates/contextra-engine/Cargo.toml:36` entfernen und verifizieren (`rg 'bincode' crates/contextra-engine/` = 0 Treffer).
  2. Rote Reproduktionstests anlegen (`#[ignore = "char-test-until-WP-05"]` bzw. dokumentiert rot bis Fix):
     - Delete-Intent `Pending` mit committeter Daten-Tx wird beim Open auf `Aborted` statt `Committed` gesetzt.
     - Fail-Open `storage.get` liefert `Err` in `repair_on_open` (`lifecycle.rs:353` `.unwrap_or(None)`), Recovery ignoriert Fehler.
     - `CompensateLsmAction` überschreibt parallelen zweiten Commit (Lost Update).
     - `CompensateHnswAction`/`Text`/`Graph` löscht bestehendes Dokument bei Update-Fehler.
- **Tests & Gate:** `cargo clippy -p contextra-engine --all-targets -- -D warnings` & `cargo test -p contextra-engine --locked` grün (`bincode` nicht mehr im `cargo tree -p contextra-engine`).

### `WP-02` — `TxAllocator`, `CommitRuntime` & `CommitIntent` v2 (`F1.4`)
- **Ziel & Norm:** `DEC-03`, `DEC-05`, `INV-E8`.
- **Scope:** Create `src/tx_alloc.rs`, `tests/fixtures/intent_v1_pending.json`; Modify `src/lib.rs`, `src/collection/tx.rs`, `src/transaction/{intent,mod}.rs`, `Cargo.toml` (temporäres Feature `commit-v2 = []`).
- **Konkrete Typen & Signaturen:**
  - `src/tx_alloc.rs`:
    - `pub(crate) struct TxAllocator(Arc<AtomicU64>);` mit `pub(crate) fn new(start: u64) -> Self` und `pub(crate) fn alloc(&self) -> Result<TxId>` (CAS-Loop: prüft `cur > TxId::MAX_COLLECTION_SEQUENCE` **vor** Inkrement, kein Counter-Überlauf).
    - `pub(crate) struct CommitRuntime { tracker: TaskTracker, sem: Arc<tokio::sync::Semaphore> }` (Semaphore Default `64`).
  - `src/transaction/intent.rs`:
    ```rust
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    pub enum DocOp { Insert, Update, Delete }

    pub enum CommitIntent {
        Pending {
            doc_ids: Arc<Vec<DocId>>,
            #[serde(default)] ops: Vec<(DocId, DocOp)>,
            #[serde(default)] data_tx: Option<TxId>,
            #[serde(default)] has_text: bool,
            #[serde(default)] has_graph: bool,
            #[serde(default)] stages_completed: u8,
            #[serde(default)] format: u8, // 0 = Legacy, 2 = v2
        },
        Committed,
        Aborted,
        Consolidation { source_docs: Vec<(DocId, TxId)>, target_id: DocId, base_tx: TxId },
        Failed { reason: String },
    }
    ```
- **Tests & Gate:** `TxAllocator`-Erschöpfungs-Test (Counter bleibt nach Fehler unverändert), Deserialisierungs-Golden-Test für `intent_v1_pending.json` (ohne `ops`/`data_tx`/`format`) und v2-Roundtrip.

### `WP-03` — Fail-Closed Recovery `reconcile_intents` & `restore_checkpoint` (`F1.4`, `F1.5`, `S-07`)
- **Ziel & Norm:** `docs/SPEC.md` §6.7 (`S-07`), `INV-E5`, `DEC-02`, `DEC-03`, `DEC-11`.
- **Scope:** Create `src/transaction/recovery.rs`; Modify `src/transaction/{cleanup,mod}.rs`, `src/contextra_impl/{lifecycle,diagnostics}.rs`, `src/collection/maintenance.rs`.
- **Konkrete Signaturen & Ablauf:**
  1. `pub(crate) async fn reconcile_intents(db: &Contextra) -> Result<usize>` in `src/transaction/recovery.rs`:
     - Ersetzt/vereinheitlicht `cleanup::recover_pending_intents`, `lifecycle::repair_on_open_internal` und `maintenance::recover_pending_transaction_intents` (alle Alt-Aufrufer delegieren).
     - `format == 2`: Intent und Daten liegen in derselben Store-Tx → für jedes `(doc_id, op)` Indizes idempotent nachziehen (`Collection::repair_ops`), **erst danach** Marker auf `Committed` setzen.
     - `format == 0 && stages_completed == 0`: konservativ `CommitIntent::Failed { reason: "legacy-ambiguous".into() }` + vollständiger `Collection::repair` aus KV-Wahrheit.
     - `format == 0 && stages_completed >= 1`: vollständiger `Collection::repair`.
     - Jeder `storage.get`/`scan_prefix`/`serde_json::from_slice`/`put`/`commit`-Fehler propagiert `Err` (0 `unwrap_or(None)`, 0 `Err(_) => continue`).
  2. Open-Reihenfolge (`lifecycle.rs`): `LsmStorage::new` → `TxAllocator::new(last_tx + 1)` → Legacy-Checks (`erasure/ledger.log`-Info, Migration ab `WP-06`) → Collections laden → `reconcile_intents` → Worker starten.
  3. **`Contextra::restore_checkpoint(&self, name: &str) -> Result<contextra_checkpoint::CheckpointMeta>`** (`S-07`, `docs/SPEC.md` §6.7):
     - Akquiriert `consolidation_guard` aller geladenen Collections (bzw. sperrt Lesepfade über Write-Lock), delegiert Storage-Rollback an `PersistentCheckpointStore::restore_checkpoint(name)` (`meta.tx_id`).
     - Setzt `TxAllocator` konsistent nach `storage.last_tx_id()`, baut für alle Collections **deterministisch** HNSW (`load_index` / Rebuild aus KV), Text (`InvertedIndex`), Graph (`CsrGraph::load_from_storage`) und `FilterIndex` (`WP-13`) aus dem wiederhergestellten LSM-Stand neu auf, bevor Lesefreigabe erfolgt.
- **Tests & Gate:** FaultVFS lässt `get`/`put`/`commit` in Recovery einzeln fehlschlagen → Open liefert `Err`; Proptest-Crash-Matrix über `Insert`/`Update`/`Delete` grün; `restore_checkpoint`-Test verifiziert identische Vektor-, Text-, Graph- und KV-Ergebnisse nach Rollback.

### `WP-04` — Staging-Härtung ohne Lock-Poisoning (`F1.4`)
- **Ziel & Norm:** `INV-E9`, `DEC-06`.
- **Scope:** `src/transaction/{db_transaction,db_transaction_rollback}.rs`.
- **Umsetzung:** Alle 10 `std::sync::Mutex`-Felder in `DbTransaction` (`db_transaction.rs:21-30`) auf `parking_lot::Mutex` umstellen; alle 29 `into_inner()`-Aufrufe in `src/transaction/` entfernen; `record_doc_op(&self, doc_id: DocId, op: DocOp)` und `pub(super) fn take_staging(&self) -> StagedBatch` einführen; kein `parking_lot`-Guard über `.await`.
- **Tests & Gate:** `rg 'into_inner|std::sync::Mutex' crates/contextra-engine/src/transaction/` = 0; Panic-im-Staging-Closure-Test hinterlässt keine Teil-Mutationen.

### `WP-05` — Ein Commitpunkt (`commit-v2`), `finalize.rs` & Entfernung der Kompensation (`F1.4`)
- **Ziel & Norm:** `INV-E1`–`INV-E4`, `INV-E6`, `INV-E7`, `DEC-01`, `DEC-04`, `DEC-07`.
- **Scope:** Create `src/transaction/finalize.rs`; Modify `src/transaction/{db_transaction_commit,mod}.rs`, `src/collection/crud/{insert,update,delete}.rs`; Delete `src/transaction/compensating_actions.rs`.
- **Ablauf (`#[cfg(feature = "commit-v2")]`):**
  1. Vorbereitung vor Commitpunkt (Staging von KV, Text, Graph inkl. `HyperEdge`, HNSW-Precheck). Fehler vor Commitpunkt → `RollbackStaged` (kein WAL-Touch).
  2. **Genau 1 Store-Commit (`self.tx_id`):** Daten-Writes + `CommitIntent::Pending { format: 2, ops, data_tx: Some(self.tx_id), .. }` in derselben `StorageEngine`-Tx.
  3. Typisierte Fehlerbehandlung: `Err(ContextraError::DurabilityOutcomeUnknown { .. })` → Collection-Health `Degraded`, **kein** Abort, **keine** Kompensation, Fehler an Aufrufer (`INV-E3`).
  4. Nach Store-Commit: `CommitRuntime::spawn(finalize_commit(ctx))` mit `Semaphore(64)` und max. 3 Retries (`50/100/150 ms`) über idempotente Index-Commits (`Text`, `Graph` inkl. `HyperEdge` mit `data_tx`, `HNSW`). Aufrufer `await`et `JoinHandle`; bei Future-Cancel läuft `finalize_commit` im `TaskTracker` weiter (`INV-E6`). Bei endgültigem Retry-Fehler → `Degraded`, Intent bleibt `Pending` für Open-Recovery.
  5. `Intent::Committed`-Marker wird lazy asynchron nachgezogen (nicht auf kritischem Commit-Pfad).
- **Tests & Gate:** FaultVFS-Zähler liefert **exakt 1** `storage.commit` je `insert`/`update`/`delete`; `tokio::select!`-Cancel direkt nach Store-Commit hinterlässt konsistente Indizes; `DurabilityOutcomeUnknown`-Injection löst keine Kompensation aus; `compensating_actions.rs` gelöscht.

### `WP-06` — Einheitlicher `TenantId(1)`-Keyspace, Legacy-Migration & `contextra-db`-Auflösung (`F3.1/F3.3`, `D-37`, `D-28`)
- **Ziel & Norm:** `docs/SPEC.md` §3.2 #1 (`D-28`), §7.1 (`D-37` / `M-01`).
- **Scope:** `src/lib.rs`, `src/contextra_impl/{lifecycle,collections,crud,diagnostics}.rs`, `src/transaction/recovery.rs`, `src/erasure/api.rs`, `src/collection/mod.rs`, `tests/tenant_keyspace_suite.rs`, sowie Workspace-Koordination (`crates/contextra-db/` löschen, `crates/contextra` & `crates/contextra-bench` direkt auf `contextra-engine`).
- **Umsetzung:**
  1. **Kanonischer Default-Tenant (`D-37`):** `TenantId::DEFAULT == TenantId(1)` (`TenantId(0)` bleibt strikt `TenantId::SYSTEM`, `INV-TENANT-1`). `Contextra::collection(&self, name)` delegiert exakt an `self.collection_for_tenant(name, TenantId::DEFAULT)` (wenn `TenantPolicy::Required` → `Err(ContextraError::InvalidInput)`).
  2. **Eine konsolidierte Registry:** `Contextra.collections` und `Contextra.tenant_collections` + `TenantCollectionMap` (`lib.rs:378-395`) zusammenführen in:
     `collections: tokio::sync::RwLock<BTreeMap<(TenantId, String), Arc<Collection<TenantScopedStorage<Arc<LsmStorage>>>>>>`
     *(Lock-Ordnung `L0`: vor Collection-Konstruktion freigeben)*. `with_embedder` / `set_embedder` aktualisieren auch die `(TenantId::DEFAULT, "default")`-Collection und alle geladenen Collections. `erasure/api.rs:104` liest dieselbe `self.collections`-Registry.
  3. **Einmalige crash-sichere Legacy-Migration nach `t:1:`:** Beim Open scannt `Contextra` auf nicht-`t:`-Präfixe (ungescopete `__col_idx:`, `__docid:`, `__rel:`, `__tx_intent:`, `__txt:`, `__graph:`, sowie User-Dokumente der früheren `"default"`-Collection) und schreibt diese idempotent unter `t:1:` (`TenantScopedStorage::new(..., TenantId::DEFAULT)`) inkl. Marker `__meta:tenant_migrated_v1`; bei Crash zwischen Schreibschritten setzt Reopen deterministisch fort, bevor alte Schlüssel entfernt werden.
  4. **Tenant-übergreifende Startup-Recovery:** `initialize_collections` und `reconcile_intents` scannen alle `t:<id>:`-Namespaces (`TenantKeyCodec::decode_tenant_id`).
  5. **`contextra-db` auflösen (`D-28`):** Wertvolle Integrationstests aus `crates/contextra-db/tests/` (`checkpoint_layer_bounds`, `checkpoint_stress`, `instance_orphan_registry_test`) nach `crates/contextra/tests/` bzw. `crates/contextra-engine/tests/` übernehmen; `crates/contextra-db/` im selben Workspace-PR entfernen.
- **Tests & Gate:** Legacy-DB-Fixture ohne `t:`-Präfix mit injiziertem Mid-Migration-Crash → Reopen migriert vollständig nach `t:1:`; `TenantId(1)` vs `TenantId(2)` Isolation; `./scripts/verify.sh --workspace --nextest`.

### `WP-08` — Worker-Lebenszyklus (`F3.1/F3.3`, `DEC-16`)
- **Ziel & Norm:** `DEC-16` (genau 1 Expiry-Worker je Collection, keine unverwalteten `tokio::spawn`s).
- **Scope:** `src/contextra_impl/collections.rs`, `src/background_workers/{expiry_workers,mod}.rs`, `src/collection/mod.rs`.
- **Umsetzung:** Konsolidieren der doppelten Worker-Starts (`collections.rs:111-120` vs `:216-225`); pro `(TenantId, String)` ein dediziertes Kind-`CancellationToken` (`self.cancel_token.child_token()`) im `TaskTracker`, sauberer Abbruch bei `drop_collection_with_erasure` / `shutdown`; Community-Detection-Auto-Trigger (`collection/mod.rs:704`) an ein Collection-`CancellationToken` / `TaskTracker` binden.
- **Tests & Gate:** Expiry-Worker-Startzähler pro `(TenantId, Name)` == 1; Shutdown & Drop hinterlassen 0 aktive Tasks; Feature-Matrix (`--no-default-features`, `--all-features`) grün.

### `WP-09` — Manifest-, Chunker- & Doku-Hygiene (`F3.1/F3.3`)
- **Ziel & Norm:** `D-28`, `D-32`, `DEC-13`.
- **Scope:** `Cargo.toml`, `src/lib.rs`, `src/tx_alloc.rs`, `src/transaction/mod.rs`, `src/chunker/` (Übergabe an `crates/contextra/`), `AGENTS.md`, `API.md`, `SPEC.md`, `ext:capabilities.toml`.
- **Umsetzung:** Entfernen aller `next_tx.fetch_add`-Übergangs-Shims (`rg 'next_tx\.fetch_add' src` = 0); `commit-v2` als Standard aktivieren und Alt-Commitpfad entfernen; `chunker/`-Übergabe gemäß `D-32` abschließen; `API.md`, `SPEC.md`, `AGENTS.md` und `capabilities.toml` 1:1 auf `docs/SPEC.md` MSA v3.2 (`TenantId::DEFAULT = TenantId(1)`, `restore_checkpoint(&str)`, schlanke Erasure-Schichten, ohne `crypto`/`sys` in `engine`) abgleichen.
- **Tests & Gate:** `./scripts/verify.sh --workspace --nextest` grün.

### `WP-10` — Store-Commit-Zähler & Engine-Benchmarks (`F3.1/F3.3`, `§8.3`)
- **Ziel & Norm:** `docs/SPEC.md` §10.2, `docs/implement/contextra-engine-implementierungsspezifikation.md` `WP-E7`.
- **Scope:** `tests/recovery_and_commit_suite.rs` (Commit-Zähler), `ext:benchmarks/contextra-bench/benches/engine_commit.rs`.
- **Umsetzung:** FaultVFS-Zähler-Test (`storage.commit` == 1 je `insert`/`update`/`delete`); Criterion-Benches `engine_insert_single`, `engine_insert_many` (1/16/256/1024), `engine_commit_fsync_count`, `engine_search_hybrid` (10k/100k, Setup außerhalb Messschleife).
- **Tests & Gate:** Bench-Smoke kompiliert & läuft ohne Swap-Fehler auf Zielhost (`p50 < 10 ms` für Hybrid-Query als Zielschwelle nach `WP-13`).

### `WP-11` — Zero-Panic-Ratchet (`F3.1/F3.3`, `R-1`)
- **Ziel & Norm:** `docs/SPEC.md` §4 `R-1` (0 Panics im Produktionspfad).
- **Scope:** Alle 59 verbliebenen Nicht-Test-Treffer von `unwrap`/`expect`/`panic!`/`unreachable!` in `src/transaction/`, `src/contextra_impl/`, `src/collection/`, `src/erasure/`.
- **Umsetzung:** Sequentieller Abbau auf **0** unter Workspace-Lints (`unwrap_used`, `expect_used`, `panic`, `unreachable`, `indexing_slicing = deny`).
- **Tests & Gate:** `cargo clippy -p contextra-engine --all-targets -- -D warnings` mit 0 Treffern; `rg` auf Nicht-Test-`src/` = 0.

### `WP-12` — Concurrency-, Lock-Hierarchie-, Loom- & `Send+Sync`-Verifikation (`F3.1/F3.3`)
- **Ziel & Norm:** `DEC-14`, `R-5`, `INV-E9`.
- **Scope:** `tests/concurrency_suite.rs`.
- **Umsetzung:** Statische `const _: fn() = ...` `Send + Sync`-Asserts für `Contextra`, `Collection`, `DbTransaction`, `FilterIndex`; Timeout-Deadlock-Test (`consolidation_guard` ↔ `kv_locks` in sortierter Shard-Reihenfolge); `#[cfg(loom)]`-Test für `TxAllocator` + Staging.
- **Tests & Gate:** `cargo test -p contextra-engine --locked` & `RUSTFLAGS="--cfg loom" cargo test -p contextra-engine --lib` grün.

### `WP-13` — Hybrid-Search-Hot-Path & RAM-`FilterIndex` (`F3.1/F3.3`, `docs/SPEC.md` §8.2, `P-01`)
- **Ziel & Norm:** `docs/SPEC.md` §8.2 (`R-01a/b/c/d`), `D-35`, `P-01` (`benchmarks/results/local_llm_contextra_bench.md`).
- **Scope:** Create `src/filter_index.rs`; Modify `Cargo.toml` (`roaring = { workspace = true }`), `src/collection/mod.rs`, `src/collection/crud/{insert,update,delete}.rs`, `src/collection/search/{basic,checkpoint,filtered,hydrate}.rs`, `src/collection/search/hybrid/{mod,query}.rs`, `src/collection/query_builder/{builder_exec,weights}.rs`, `src/fusion.rs`.
- **Konkrete Typen, Signaturen & Pipeline:**
  1. **`CheckpointPinGuard` (`src/collection/search/checkpoint.rs`):** `builder_exec.rs:51-55` und `query.rs:51,99` vereinheitlichen: vor Signal- und Filter-Auswertung genau ein `CheckpointPinGuard::new_at_latest(self.storage.as_ref())` (bzw. `new(..., seq)`), sodass `seq` über die gesamte Query inkl. Hydration gepinnt bleibt (0 TOCTOU).
  2. **RAM-`FilterIndex` (`src/filter_index.rs`):**
     ```rust
     pub(crate) struct FilterIndex {
         slot_to_doc: Vec<DocId>,
         doc_to_slot: BTreeMap<DocId, u32>,
         fields: BTreeMap<(Box<str>, ScalarValue), roaring::RoaringBitmap>,
         memory_types: BTreeMap<MemoryType, roaring::RoaringBitmap>,
         all_active: roaring::RoaringBitmap,
     }
     ```
     - Beim Open (`load_index` / `restore_checkpoint`) einmalig gefüllt; bei Insert/Update/Delete (innerhalb `kv_locks`-Schutz nach Store-Commit) synchron gepflegt.
     - `FilterIndex::eval(&self, filter: Option<&FilterExpr>, memory_types: Option<&[MemoryType]>) -> Option<roaring::RoaringBitmap>` liefert sofort das erlaubte `u32`-Slot-/DocId-Bitmap — **ersetzt** `get_matching_doc_ids_at`, `get_matching_doc_ids_for_query_at` und `estimate_filter_selectivity` (`filtered.rs:27-173`, **0 Full-Collection-LSM-Scans**).
     - `apply_post_rrf_filters` (`builder_exec.rs:75`) entfernt bzw. auf reine Bi-Temporal-/Custom-`filter_fn`-Prädikate reduziert (keine doppelte `FilterExpr`/`MemoryType`-Auswertung!).
  3. **Parallele Signalerfassung (`query.rs:131-171`):**
     - `tokio::join!(self.vector_search_at(vector, seq, allowed.as_ref(), ...), self.text_search_at(text, seq, allowed.as_ref(), ...))`.
     - Alle Graph-Anchors (`&[EntityId]`) aus `HybridQueryBuilder::anchor_entities` vollständig übergeben (Fix `builder_exec.rs:111-115`: statt `.first()` alle Anchors weiterreichen).
     - `query.on_signal_failure` strikt respektieren (Fix `_on_signal_failure` in `query.rs:76`).
     - Frühere `search_filtered_at`-Pfade (Funktion entfernt) in `query.rs:228,256,278` (und `basic.rs`, `hybrid/mod.rs`) ablösen durch direkte unhydrierte `vector_index.search_*`-Pfade mit Bitmap-/Predicate-Pre-Filter.
  4. **Gewichtetes RRF (`src/fusion.rs:16-23`, `weights.rs`, `P-01`):**
     - Verbindliche Defaults: `k_rrf = 60.0`, `w_vec = 1.0`, `w_text = 0.65`, `w_graph = 0.35` (normiert bzw. direkt an `weighted_reciprocal_rank_fusion_*` übergeben; per Query überschreibbar). Behebt `P-01`-Regression auf `nomic-embed-text` und `qwen3-embedding:0.6b`.
  5. **Exakt 1× Hydration nach RRF & Snapshot-`supersedes`:**
     - Vector-, Text- und Graph-Signale liefern ausschließlich `(DocId, f32)`-Kandidatenlisten (0 Vor-RRF-`hydrate_from_tuples_at` / `hydrate_from_scored_at` in `query.rs:341-376,475` und `filtered.rs:224`).
     - RRF fusioniert `DocId`-Listen; erst für die Top-`k` (bzw. Top-`rerank_k`, Default `20` bei aktivem Cross-Encoder) erfolgt **einmalig** `storage.get_at_seq(doc_key, seq)`.
     - `supersedes`-Prüfung (`query.rs:566-587`) wertet die bereits geladenen Link-Metadaten (oder `get_links_at(doc_id, seq)`) strikt unter `seq` aus — **niemals `u64::MAX`** (`links.rs:222` zusätzlich um `get_links_at(doc_id, seq)` ergänzen).
- **Tests & Gate:**
  - Fault-/Mock-Storage-Zähler beweist: `storage.scan_prefix* == 0` während gefilterter Hybrid-Query und `storage.get_at_seq`-Aufrufe ≤ `top_k` (exakt 1× Hydration je Top-Treffer).
  - Test belegt, dass `supersedes` unter historischem `seq` spätere Überschreibungen ignoriert (kein `u64::MAX`-Leak).
  - Test mit > 1 Graph-Anchor verifiziert Weitergabe aller Anchors an `GraphIndex`.
  - Retrieval-Qualitäts-Gate: Hybrid-MRR & R@1/R@5 ≥ bester Einzel-Retriever (`P-01` behoben).

### `WP-14` — Engine-Hygiene (`F3.1/F3.3`, `docs/SPEC.md` §8.2.6)
- **Ziel & Norm:** `docs/SPEC.md` §8.2.6 (`R-01e`), `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md` `P-06`.
- **Scope:** `Cargo.toml:60`, `src/collection/mod.rs`, `src/collection/crud/auto_extraction.rs`, `src/collection/relate.rs`.
- **Konkrete Änderungen:**
  1. **`AutoExtractionState` direkt auf `Collection` (`auto_extraction.rs:155-228`):**
     - `AUTO_EXTRACTION_REGISTRY` (`LazyLock<RwLock<AHashMap<usize, ...>>>` mit `Arc::as_ptr`) ersatzlos löschen.
     - Feld `pub(super) auto_extraction_state: parking_lot::RwLock<Option<AutoExtractionState>>` direkt auf `Collection<S, V>` (`collection/mod.rs`), initialisiert mit `None`, kopiert/geteilt via `Arc` oder `RwLock` im `Clone`.
  2. **Feature-Weiterleitung (`Cargo.toml:60`):**
     `auto-extraction-opt-out = ["contextra-types/auto-extraction-opt-out"]`.
  3. **Ehrliches `NoopLlmGenerator`-Verhalten (`auto_extraction.rs:67-73`):**
     - Kein stilles `Ok("[]")` im `OpenIe`-Pfad: `NoopLlmGenerator::generate` liefert `Err(ContextraError::capability_unsupported("llm_text_generator", "No LLM generator configured for OpenIE auto-extraction"))` bzw. wird im `ExtractorMode::RuleBased` nicht als LLM-Generator aufgerufen (expliziter RuleBased-Zweig ohne Dummy-LLM; Test-Stubs nur unter `#[cfg(test)]`).
  4. **Atomares `relate_bidirectional` (`relate.rs:93-97`):**
     - Beide gerichteten Kanten + KV-Einträge (`from:label:to` und `to:label:from`) in **einer** `DbTransaction` unter `lock_keys_sorted([from, to])` stagen und mit einem Commit persistieren.
  5. **`relate_n_ary` & `relate_with_provenance` (`relate.rs:16-83,107-210`):**
     - `relate_n_ary` persistiert `predicate` im `HyperEdge` bzw. den `EdgeType`/Relation-Metadaten, entfernt `role_doc_id.inner() as u32` Truncation (`:132`, stattdessen fallibles `u32::try_from` / Hash-freies `RoleId`-Mapping ohne stillen Überlauf), ruft `db_tx.record_keys_with_old_values(...)` auf und sichert alle `?`-Fehlerpfade zwischen `storage.put` und `db_tx.commit()` mit explizitem Rollback / Drop-Guard ab.
     - `relate_with_provenance` ersetzt `u64::MAX` (`:38`) durch `snapshot_seq` (oder aktuelle `tx`-Sicht), vermeidet `dummy_doc_id` (`:61`) bei Nicht-Doc-Relationen und sichert `:61,71` `?`-Pfade mit Rollback vor Return ab.
- **Tests & Gate:** Unit-Tests für `AutoExtractionState` ohne Global-Leak (parallele Collections + Drop), `auto-extraction-opt-out` Feature-Test, `NoopLlmGenerator` fail-closed Test, Crash-/Fault-Tests für `relate_bidirectional` (nie halbseitige Relation) und `relate_n_ary` (`predicate` nach Reload vorhanden, > `u32::MAX` `RoleId` nicht still trunciert, Rollback bei Fehler).

---

### `WP-15` — Latenzbudget, Kandidatenpools & `hybrid_query_bench` (`F3.1/F3.3`, `D-44`, `D-38`, Erratum `E-43`)
- **Depends on:** `WP-13` (Pipeline-Struktur), `rank` `WP-RK-05`, `vector` `WP-06`, `text` `WP-09`, `store` `WP-P2` + `ports` `WP-06` (`multi_get_at`).
- **Befund (verifiziert, `HEAD ffd75a6b0`):** Signale werden nacheinander erwartet (`src/collection/search/hybrid/query.rs:143,158,171`); `self.len().await` je Query (`query.rs:103`); Metadatenfilter vor RRF auf bereits hydrierten Treffern (`query.rs:105-124`, `K-004`); **kein** Benchmark für den P1-Pfad (Hybrid-Query-Latenz).
- **Verbindliche Ergänzungen zu `WP-13`:**
  1. **Kandidatenpool je Signal:** `pool = max(4·k, 50)`; mit Cross-Encoder `max(rerank_k, 4·k)`; Graph-Signal nur bei gesetzten Anchors.
  2. **`O(1)`-Dokumentzähler:** `Collection::doc_count: AtomicU64`, gepflegt bei Insert/Delete nach Commit; `len()` liest nur den Zähler.
  3. **Fusion** ausschließlich über `contextra_rank::fuse_weighted` mit `FusionScratch` pro Collection-Worker (`D-39`).
  4. **Hydration genau 1×** über `storage.multi_get_at(&top_keys, seq)` (`D-42`), danach `supersedes` unter `seq`.
  5. **Bench `benches/hybrid_query_bench.rs`:** 10k/100k Docs, 384 d (geclusterte Embeddings, `D-38`), deutscher+englischer Text, `k = 10`, mit/ohne Filter (1 %, 20 %), Ausgabe p50/p95/p99 + Allokationen je Query (`dhat`) + Phasen-Spans (`vector`, `text`, `fuse`, `hydrate`).
- **Latenzbudget (R1, 100k × 384, exkl. Embedding):** Vektor ≤ 0,4 ms · BM25 ≤ 1,0 ms (parallel) · Fusion ≤ 0,05 ms · Hydration (k=10) ≤ 0,3 ms.
- **Gate:** `hybrid_query_bench` p50 ≤ **2 ms**, p99 ≤ **8 ms**, ≤ **256 KiB** Heap je Query; gefilterte Query (1 %) p50 ≤ **2 ms**; Qualitätsgate aus `WP-13` (Hybrid ≥ bester Einzel-Retriever) unverändert.

## 6. Definition of Done (Crate-Ebene)

1. Alle `WP-00a`–`WP-14` stehen in `STATUS.md` auf `DONE`; keine offenen `BLOCKED`-Einträge.
2. **Rückbau & Hygiene:** 0 `bincode`-/`blake3`-/`hmac`-/`sha2`-/`zeroize`-/`thiserror`-/`experimental-diskann`-/`LicenseGate`-/`ErasureProfile::Regulated`-/`CheckpointTaintPolicy`-/`AUTO_EXTRACTION_REGISTRY`-Reste; ≤ 8 Test-Binaries (`autotests = false`); 0 Produktions-Panics (`unwrap`/`expect`/`panic!`/`unreachable!` = 0).
3. **Korrektheit & Durability:** 1 Store-Commit pro User-Tx (`commit-v2`), 1 fail-closed `reconcile_intents`, `restore_checkpoint` mit deterministischem Index-Rebuild (`S-07`), `TextErasure`/`HnswErasure`/`GraphErasure` in `LayerRegistry` verdrahtet (`E-34`), `drop_collection_with_erasure` (`D-06`), einheitlicher `TenantId::DEFAULT = TenantId(1)`-Keyspace (`t:1:`, `D-37`), `contextra-db` aufgelöst (`D-28`).
4. **Hybrid-Search & Qualität:** `CheckpointPinGuard`, RAM-`FilterIndex` (`RoaringBitmap`), `Vector ∥ Text`, alle Graph-Anchors, gewichtetes RRF (`60.0 / 1.0 / 0.65 / 0.35`, `P-01` behoben), exakt **1× Hydration nach RRF**, Snapshot-treues `supersedes` unter `seq`.
5. **Verifikation:** `cargo fmt --all --check`, `cargo clippy -p contextra-engine --all-targets -- -D warnings`, `./scripts/verify.sh -p contextra-engine --nextest` (und `--workspace` nach `WP-06`/`WP-09`) mit Exit-Code `0`; `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md`, `AGENTS.md` und `capabilities.toml` 1:1 synchronisiert.

---

## Nachtrag Rev. 9 (2026-12-03) — Ist-Abgleich und neue Befunde

> Basis: HEAD 7cf9fa82f + uncommitteter Arbeitsbaum. Messwerte aus `evidence/bench-20261202T011303Z-b792f7f32` stammen vom älteren HEAD `b792f7f32` und sind vor einer Optimierung neu zu messen. Befunde unten sind **aus dem Code gelesen**, nicht per Test belegt; jeder beginnt mit dem roten Test. Bei Widerspruch zu den Abschnitten oben gilt für den Ist-Stand dieser Nachtrag, für Normen `docs/SPEC.md`.

### Messlage

- `loom__engine` kompilierte im Evidenzlauf nicht (inzwischen laut `PROGRESS.log` `WP-02a` behoben, hier nicht nachgemessen); `san__tsan__engine`: 1 Testziel rot (244 ok).
- Umfang: ≈13 637 Zeilen; 18× `u64::MAX`, 17× `let _ =`, 11 `tokio::spawn`-Stellen in Engine/Tests.
- Clippy 1.89.0 (2026-12-03, `--all-targets -D warnings`): **rot**: 45 Fehler in lib, 61 inkl. lib-Tests (v. a. `cast_possible_truncation` 27, `cast_sign_loss` 8).
- Tests und Zeilenabdeckung am aktuellen Stand: **offen** (Messlauf bei Redaktionsschluss nicht beendet).

### Neue Befunde und Pakete

#### `N9-ENGINE-1` (P1) `EmbeddingBackend::Onnx` wird still ignoriert

- **Ort:** `src/contextra_impl/lifecycle.rs:161-176`
- **Defekt:** Wer ONNX konfiguriert, bekommt nur eine `debug`-Meldung; die Datenbank öffnet ohne Embedding.
- **Korrektur:** Variante entfernen oder `capability_unsupported` zurückgeben; mit `F0.2` (Provider-Fabrik) abstimmen.
- **Roter Test zuerst:** Öffnen mit `Onnx` liefert typisierten Fehler.
- **Gate:** `./scripts/verify.sh -p contextra-engine`

#### `N9-ENGINE-2` (P2) Reparatur-Fehlermarkierung geht verloren

- **Ort:** `src/contextra_impl/lifecycle.rs:262-285`
- **Defekt:** `serde_json::to_vec(..).unwrap_or_default()` schreibt bei Fehler leere Bytes; `put`/`commit` werden mit `let _` verworfen. Der `CommitIntent::Failed`-Zustand kann fehlen, ohne Meldung.
- **Korrektur:** In die fail-closed `reconcile_intents` aus `WP-03` aufnehmen; Fehler in `repair_errors` anhängen.
- **Roter Test zuerst:** Fault-Storage: `commit` schlägt fehl → Fehler erscheint im Reparaturbericht.
- **Gate:** `./scripts/verify.sh -p contextra-engine`

### Struktur und Altlasten

- Lint-Fixes `F1.1` zuerst (siehe Clippy-Stand); `collection/maintenance.rs` (930 Zeilen) entlang `WP-03` aufteilen.

### Testergebnisse 2026-12-03 (Nachtrag)

- Lauf 2026-12-03: 5 rot, alle Crash-Fenster-Tests (`commit_crash_consistency`, `engine_recovery_crash_windows`). Abdeckung Zeilen 74,9 %. Diese Tests sind genau die Commit-Pfad-Tests aus `WP-03`/`WP-05`.
