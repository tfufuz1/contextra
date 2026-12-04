# PLAN.md — `contextra` (Implementierungs- & Stabilisierungsplan)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Stand: 2026-12-02 · Basis-HEAD: `b792f7f32` (Detail-Analyse `7c4f50b80`) · Normbasis: `docs/SPEC.md` (MSA v3.2 – Final, inkl. Erratum `E-34`), `docs/ENTSCHEIDUNGEN.md` (Rev. 6, `D-01`…`D-37`), `capabilities.toml` · Details: `SPEC.md`, `API.md` · Live: `STATUS.md`.
> Zerlegte Befund- & Stabilisierungsquellen (Rang 5, bei Widerspruch gewinnt `docs/SPEC.md` MSA v3.2): `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` (`P-08`, `M-07`), `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md` (`P-06`, `WP-11/12`).
> Regel: Strikte Umsetzung entlang `TASKS.md` (`F0.5`–`F3.1`); ein `WP` = ein PR; bei Bugs zuerst roter Reproduktionstest; disjunkter Dateibesitz (§4).

---

### Quellen- & Befund-Traceability (`SPEC.md` · `Fehlerinventar` · `Audit-Plan`)
| Quelle & ID | Befund / Vorgabe für `contextra` | Ziel-WP | `TASKS.md` |
| --- | --- | --- | --- |
| `SPEC` §4 `R-9` | `autotests = false` (`Cargo.toml:5`, `[[test]] = 1` `integration.rs` ab `faa991a9d` umgesetzt); `common/mod.rs` & Profil-Test-Cleanup | `WP-01` | `F0.5` |
| Fehlerinventar `P-08`, `M-07` · Audit `P-06`, `WP-11/12` · `SPEC` §3.2 `D-31` | `PerformanceProfile`, `CollectionProfile`, `DeploymentTier`, `OpenFastGate`, `with_license_gate`, `uuid` entfernen; `DurabilityMode` aus `contextra_types`; `open_compliance_profile_succeeds_without_license` bereinigen | `WP-02` | `F1.1` |
| Fehlerinventar `P-08`, `M-07` · Audit `P-06` · `SPEC` §5, `D-34` Rev. 6 (`E-34`) | `ErasureProfile`/`CheckpointTaintPolicy` & `BLOCKED`-Scheintest `test_tdel_3` entfernen (`Erase*`-Kern bleibt); `test_tdel_1` (60s-Timeout `K-51`) grün machen | `WP-03` | `F1.2` |
| Fehlerinventar `M-07` · `SPEC` §3.1, §3.2 `D-32` | Schlanker interner UTF-8/Markdown/Code-Chunker `src/chunker.rs` (`≤ 300 LOC`) nach Löschung von `contextra-ingest` | `WP-04` | `F1.7`, `F3.1` |
| Fehlerinventar `P-08`, `M-07` · `SPEC` §3.1, §3.2 `D-28`, §7.1 `D-37` | `contextra-db` auflösen (direkt auf `contextra-engine`), `HashSet` → `BTreeSet` (`query_rewriter.rs`), Tests aus `contextra-db/tests/` migrieren | `WP-05` | `F3.1` |

---

## 1. Baseline & Evidenz (HEAD `b792f7f32`, Detail-Analyse `7c4f50b80`)

*(Hinweis zum Fortschritt seit `7c4f50b80`: Commit `faa991a9d` hat `Cargo.toml:5` auf `autotests = false` gestellt und `tests/integration.rs` gebündelt (`WP-01`); `WP-02`–`WP-05` bleiben offen.)*

| Bereich | Verifizierter IST-Zustand (`HEAD 7c4f50b80`) | Normative Soll-Abweichung |
|---|---|---|
| **Public Surface (`D-17`)** | `src/lib.rs` (206 LOC) exportiert **3** Top-Level-`pub fn` (`builder` `:90`, `open` `:132`, `open_with_config` `:164`). `#![forbid(unsafe_code)]` (`:37`) aktiv. | Invariante `<= 20 pub fn` eingehalten und dauerhaft geschützt (`D-17`). |
| **Crate-Abhängigkeiten (`D-28`)** | `Cargo.toml:15, 18` hängt an `contextra-db` und führt ungenutztes `uuid = { version = "1", features = ["v4"] }` (0 Treffer in `src/`). `capabilities.toml:21` listet `['contextra-db', 'contextra-ports', 'contextra-types']`. | `docs/SPEC.md` §3.1 Soll: `['engine', 'ports', 'types']` nach Auflösung von `crates/contextra-db/` (`F3.1`, `D-28`); `uuid` entfernen. |
| **Profile & Lizenz-Altlasten (`D-31`)** | `src/collection_profile.rs` (205 LOC) und `src/performance_profile.rs` (326 LOC) existieren mit `PerformanceProfile`, `CollectionProfile`, `DeploymentTier`, `KvDeleteMode`, `LsmTuning`, eigenem `DurabilityMode` und `LicenseGate`/`FeatureRing::Sovereign`. `src/builder.rs:33-35, 102, 271-287, 350-393` nutzt `OpenFastGate`, `with_license_gate`, `with_performance_profile`, `deletion_proof_active` und `Contextra::open_authorized`. | Alles Genannte entfällt in `F1.1`/`F1.2` (`D-31`); `DurabilityMode` (`{Synced, Buffered, MemoryOnly}`) kommt ausschließlich aus `contextra_types::DurabilityMode`; `Builder::build` ruft direkt `Contextra::open_with_config`. |
| **Erasure-Fassade & Tests (`E-34` / `D-34` Rev. 6)** | `src/lib.rs:58-62` re-exportiert neben dem schlanken Löschkern (`EraseHandle`, `EraseOptions`, `ErasePlanSummary`, `ErasureConfig`, `AwaitLevel`, `EraseTarget`, `ErasureId`, `ErasureState`, `Guarantee`, `ReinsertPolicy`) auch `ErasureProfile` & `CheckpointTaintPolicy`; `src/builder.rs:177` bietet `erasure_profile(...)`. In `tests/deletion_e2e.rs` läuft `test_tdel_1_canary_bytes_erased_after_erase_purged` (`:62-105`) in einen **60s-Timeout** (`K-51`, `docs/SPEC.md` §0: 2/3 PASS), und `test_tdel_3_proof_verification_fails_with_invalid_key` (`:138-164`) ist ein `BLOCKED`-Scheintest. | `Erase*`-Kern-APIs (`erase`, `erase_status`, `erase_dry_run`, `drop_collection`, `compact`, `erasure_config`) **bleiben** (`E-34`); nur `ErasureProfile`, `CheckpointTaintPolicy`, `builder.rs::erasure_profile` und `test_tdel_3` entfallen (`F1.2`). `test_tdel_1` (inkl. Zweitdokument im selben Tenant) und `contextra-engine::test_tenant_drop_collection_invalidates_cache_and_clears_data` (`D-06`) müssen grün werden. |
| **Test-Altlasten (`P-08`, `R-9`)** | **13** Integrations-Testdateien in `crates/contextra/tests/` (`> 5`-Schwelle nach `R-9`), kein `autotests = false` in `Cargo.toml`. Darunter: `collection_profile_matrix.rs`, `deployment_tier_presets_valid.rs`, `regulated_auto_extraction_default.rs` sowie `wiring_matrix.rs:77-114` (`open_compliance_profile_succeeds_without_license`, `profile_durability_reaches_lsm_config`) und `tests/common/mod.rs:13,28`. | Test-Binaries via `autotests = false` auf ≤ 6 konsolidieren (`F0.5`, `R-9`); tote Profil-/Lizenztests bereinigen (`F1.1`). |
| **Chunker (`D-32`)** | `crates/contextra-ingest/` (21.039 LOC, kompiliert nicht) wird in `F1.7` gelöscht. Aktuell re-exportiert `src/lib.rs:50` `contextra_db::chunker` (→ `contextra-engine/src/chunker/`, 8 Dateien / 1.533 LOC), genutzt von `contextra-mcp/src/server_tools.rs:238`. | Schlanker interner UTF-8/Markdown/Code-Chunker in `src/chunker.rs` (≤ 300 LOC, 0 Panics/Slicing) direkt in `contextra` (`D-32`). |
| **Determinismus & Hygiene (`R-3`)** | `src/query_rewriter.rs:31-32, 234, 248` umgeht `clippy::disallowed_types` per `#[allow]` für `std::collections::HashSet` und importiert `contextra_db::QueryRewriter` (`:27`, Trait liegt bereits in `contextra_ports::QueryRewriter`). `src/boot.rs:16, 31, 33, 100` erwähnt noch Tier/Profil/Saga/Lizenz. | `BTreeSet` ohne `#[allow]` (`R-3`), `use contextra_ports::QueryRewriter`, `boot.rs`-Phasen auf `D-31`/`D-34` Rev. 6 bereinigen. |
| **Migration aus `contextra-db/tests/`** | `crates/contextra-db/tests/` enthält **44** Testdateien (inkl. obsoletem `diskann_collection_fallback.rs`, `pid_pool_production_caller.rs` sowie 22 Tests mit direkten Ring-0/1-Imports). | Bei Auflösung von `contextra-db` (`F3.1`, `D-28`) erhaltenswerte Fassaden-Integrationstests konsolidiert nach `crates/contextra/tests/` migrieren (Ring-0/1-Tests nach `contextra-engine/tests/`). |

---

## 2. Schwachstellen- & Optimierungsmatrix

| ID | Komponente (`Datei:Zeile`) | IST-Schwachstelle (verifiziert) | SOLL-Maßnahme & Trade-off | Prio | Norm-Ref | WP |
|---|---|---|---|---|---|---|
| **S-01** | `Cargo.toml`, `tests/*.rs` (13 Dateien) | 13 einzelne Integrations-Testbinäre (`> 5`), fehlendes `autotests = false` | Test-Konsolidierung per `autotests = false` auf ≤ 6 Binaries (`R-9`) | **P1** | §4 `R-9` (`F0.5`) | `WP-01` |
| **S-02** | `src/{collection_profile,performance_profile}.rs`, `src/builder.rs:33-35,102,271-287,350-393`, `src/lib.rs:42-43,48,56`, `src/boot.rs:16,31,33,100`, `tests/{wiring_matrix,collection_profile_matrix,deployment_tier_presets_valid,regulated_auto_extraction_default,common/mod}.rs` | `PerformanceProfile`, `CollectionProfile`, `DeploymentTier`, `with_license_gate`, `OpenFastGate`, `deletion_proof_active`, doppelter `DurabilityMode` und `open_compliance_profile_succeeds_without_license`-Altlast (`P-08`) | Module & Compliance-/Lizenz-Methoden vollständig entfernen; `DurabilityMode` aus `contextra_types`; `Builder::build` direkt auf `open_with_config`; Profil-Tests bereinigen & `wiring_matrix` auf `contextra_types::DurabilityMode` umstellen | **P0** | §3.2, §4 `R-6`, `D-31` (`F1.1`) | `WP-02` |
| **S-03** | `src/lib.rs:59-62`, `src/builder.rs:177-180`, `tests/deletion_e2e.rs:62-164` | `ErasureProfile`, `CheckpointTaintPolicy` & `BLOCKED`-Scheintest `test_tdel_3`; `test_tdel_1` scheitert am 60s-Timeout (`K-51`) | `ErasureProfile`, `CheckpointTaintPolicy`, `builder.rs::erasure_profile` und `test_tdel_3` entfernen (`Erase*`-Kern-APIs bleiben); `test_tdel_1` (inkl. Zweitdokument im selben Tenant) nach Store-/Engine-Fix (`K-51`, `LayerRegistry`) grün machen | **P0** | §5, `D-34` Rev. 6, `E-34` (`F1.2`) | `WP-03` |
| **S-04** | `src/lib.rs:50`, `crates/contextra-ingest/` | `contextra-ingest` wird gelöscht (`F1.7`); `src/lib.rs` re-exportiert 1.533-LOC-Chunker aus `contextra-db`/`contextra-engine` | Schlanker interner UTF-8/Markdown/Code-Chunker in `src/chunker.rs` (≤ 300 LOC, API-kompatibel für `MarkdownChunker`/`ChunkerConfig`/`chunk_text`) | **P1** | §3.1, §3.2, `D-32` (`F1.7`/`F3.1`) | `WP-04` |
| **S-05** | `Cargo.toml:15,18`, `src/lib.rs:49-58`, `src/builder.rs:32,68-86,171`, `src/agent_memory.rs:31`, `src/query_rewriter.rs:27,31-32,234,248`, `ext:crates/contextra-db/tests/` | Indirektion über `contextra-db` (`D-28`); ungenutztes `uuid`; `#[allow(clippy::disallowed_types)] HashSet` in `query_rewriter.rs`; 44 Tests in `contextra-db/tests/` | Direkte Abhängigkeit `contextra → contextra-engine` (`D-28`), `uuid` raus, `HashSet` → `BTreeSet` (`R-3`), `QueryRewriter` aus `contextra_ports`, erhaltenswerte Fassaden-Tests konsolidiert migrieren | **P1** | §3.1, §3.2, §4 `R-3`/`R-9`, `D-28` (`F3.1`) | `WP-05` |

---

## 3. Kapselung & Verbindliche Invarianten

1. **Fassaden- & Ring-4-Invariante (`D-17`, `docs/SPEC.md` §3.1):**
   - `src/lib.rs` exportiert **maximal `20 pub fn`** (IST: `3`, auch nach Konsolidierung und `chunker`-Integration streng prüfen).
   - **Keine direkten Ring-0/1-Abhängigkeiten** (`store`, `mvcc`, `sys`, `crypto`, `vector`, `text`, `graph`, `checkpoint`) in `Cargo.toml` oder `src/` — ab `WP-05` (`D-28`) ausschließlich `['contextra-engine', 'contextra-ports', 'contextra-types']` (+ `capabilities.toml` synchron).
   - `contextra` hält selbst **keine Geschäftslogik** und **keine Locks** (`Mutex`/`RwLock`), außer dem rein atomaren `FALLBACK_ID_COUNTER` (`AtomicU64`, `Ordering::Relaxed`) in `src/agent_memory.rs:42`.
2. **Safety, Zero-Panic & Determinismus (`R-1`, `R-2`, `R-3`):**
   - `#![forbid(unsafe_code)]` (`src/lib.rs:37`).
   - `0` produktive `unwrap`/`expect`/`panic!` oder Slice-Indexierungen `[]`; kein `Uuid::new_v4()`; kein `std::collections::HashSet`/`HashMap` (auch in `query_rewriter.rs` ab `WP-05` durch `BTreeSet` ersetzt).
   - `EncryptionMode::Passphrase` kapselt Geheimnisse in `zeroize::Zeroizing<String>` mit `[REDACTED]` im `Debug`-Formatter; leere/Whitespace-Passphrasen und `dimension == 0` scheitern fail-closed beim `build()` (`execute_boot_sequence`).
3. **Ehrliche Löschsemantik & `DurabilityMode` (`D-31`, `D-34` Rev. 6 / `E-34`):**
   - `DurabilityMode` (`{Synced, Buffered, MemoryOnly}`) wird ab `WP-02` ausschließlich aus `contextra_types` re-exportiert.
   - `EraseHandle`, `EraseOptions`, `ErasePlanSummary`, `ErasureConfig`, `AwaitLevel`, `EraseTarget`, `ErasureException`, `ErasureId`, `ErasurePolicy`, `ErasureReason`, `ErasureState`, `ErasureStatus`, `Guarantee`, `ReinsertPolicy`, `Builder::erasure_config` und `ContextraConfigExt::{erasure_config, set_erasure_config}` **bleiben** erhalten.
   - Entfernt bleiben: `PerformanceProfile`, `CollectionProfile`, `DeploymentTier`, `with_license_gate`, `OpenFastGate`, `ErasureProfile`, `CheckpointTaintPolicy`, `deletion_proof_active`.
   - `AgentMemory::forget` delegiert an `Contextra::delete` (Retire-Semantik nach `D-01`).
4. **Chunker-Grenze (`D-32`):**
   - `src/chunker.rs` bleibt `<= 300 LOC`, frei von schweren Parser-Dependencies (`lopdf`/`html5ever`) und frei von Panics/Slice-Indexierung.

---

## 4. Abhängigkeitsgraph (DAG), Datei-Ownership & Cross-Crate-Schnittstellen

### 4.1 Datei-Ownership-Matrix (Disjunktheit je `WP`)

Pfade relativ zu `crates/contextra/`, außer `ext:`.

| WP | Globale Phase (`TASKS.md`) | Create | Modify | Delete | Out-of-Scope | Depends on |
|---|---|---|---|---|---|---|
| **WP-01** | `F0.5` (`R-9`) | konsolidierte Test-Binaries unter `tests/` (≤ 6) | `Cargo.toml` (`autotests = false`, `[[test]]`) | überzählige Einzel-Testdateien nach Bündelung | `src/*`, `deletion_e2e.rs` | – |
| **WP-02** | `F1.1` (`D-31`, `P-08`) | – | `Cargo.toml` (`uuid` raus), `src/lib.rs`, `src/builder.rs`, `src/boot.rs`, `tests/wiring_matrix.rs` (bzw. konsolidiertes Binary), `tests/common/mod.rs` | `src/collection_profile.rs`, `src/performance_profile.rs`, `tests/collection_profile_matrix.rs`, `tests/deployment_tier_presets_valid.rs`, `tests/regulated_auto_extraction_default.rs` | `src/query_rewriter.rs`, `tests/deletion_e2e.rs`, `src/chunker.rs` | `WP-01`, `contextra-types`/`ports` `F1.1` |
| **WP-03** | `F1.2` (`D-34` Rev. 6) | – | `src/lib.rs` (`ErasureProfile`/`CheckpointTaintPolicy` raus), `src/builder.rs` (`erasure_profile` raus), `tests/deletion_e2e.rs` (`test_tdel_3` raus, `test_tdel_1` härten) | – | `src/query_rewriter.rs`, `src/agent_memory.rs`, `src/chunker.rs` | `WP-02`, `store`/`engine`/`types` `F1.2` (`K-51`, `LayerRegistry`) |
| **WP-04** | `F1.7` / `F3.1` (`D-32`) | `src/chunker.rs` (≤ 300 LOC) | `src/lib.rs` (`pub mod chunker;`) | – | `Cargo.toml` (`contextra-db`→`engine`), `tests/` | `WP-03`, `F1.7` (`contextra-ingest` löschen) |
| **WP-05** | `F3.1` (`D-28`, `R-3`) | – | `Cargo.toml` (`contextra-db` → `contextra-engine`), `src/lib.rs`, `src/builder.rs`, `src/agent_memory.rs`, `src/query_rewriter.rs` (`BTreeSet`, `contextra_ports::QueryRewriter`), `tests/*` (Migration aus `ext:crates/contextra-db/tests/`), `ext:capabilities.toml` | `ext:crates/contextra-db/` (koordiniert) | `src/boot.rs`, `src/chunker.rs` | `WP-04`, `F3.2`–`F3.1` (`engine`, `types` `TenantId::DEFAULT = 1`) |

### 4.2 DAG
```
WP-01 (F0.5: autotests = false, ≤ 6 Test-Binaries)
  │
  ▼ (benötigt F1.1: types/ports/engine Profile & License raus)
WP-02 (F1.1: Profile/License/uuid raus, DurabilityMode aus types, P-08 fix)
  │
  ▼ (benötigt F1.2: store K-51, engine LayerRegistry, test_tenant_drop_collection)
WP-03 (F1.2: ErasureProfile/CheckpointTaintPolicy/test_tdel_3 raus, test_tdel_1 grün)
  │
  ▼ (koordiniert mit F1.7: contextra-ingest löschen)
WP-04 (F1.7/F3.1: interner Chunker src/chunker.rs ≤ 300 LOC)
  │
  ▼ (benötigt F3.1: engine + TenantId::DEFAULT = 1 + contextra-db-Auflösung)
WP-05 (F3.1: contextra → contextra-engine, HashSet→BTreeSet, Tests aus contextra-db migrieren)
```

### 4.3 Cross-Crate-Schnittstellen & Blocker
- **Zu `contextra-engine` (`F1.1`, `F1.2`, `F3.1`):**
  - `WP-02`: `Contextra::open_with_config(&path, config)` ersetzt `Contextra::open_authorized(..., &token, gate)` (`builder.rs:387`).
  - `WP-03`: `store` (`K-51`, `Journal::open`) + `engine` (`LayerRegistry` mit `Text`/`Hnsw`/`GraphErasure`, `test_tenant_drop_collection_invalidates_cache_and_clears_data` in `crates/contextra-engine/tests/tenant_index_persistence_reload.rs:82`) entsperren `deletion_e2e::test_tdel_1`.
  - `WP-05`: Auflösung von `contextra-db` (`D-28`) erfordert, dass alle von `contextra/src/lib.rs:49-58` benötigten Typen direkt von `contextra-engine` (`Contextra`, `ContextraConfig`, `Collection`, `CollectionConfig`, `ContextraStats`, `Document`, `EmbeddingBackend`, `SearchResult`, `ProvenanceRecord`, `EraseHandle`, `EraseOptions`, `ErasePlanSummary`, `ErasureConfig`) sowie `contextra-ports` (`DriftStatusProvider`, `TextEmbeddingEngine`, `QueryRewriter`) exportiert werden.
- **Zu `contextra-types` (`F1.1`, `F1.2`, `F1.3`, `F3.1`):** `DurabilityMode::{Synced, Buffered, MemoryOnly}` (`WP-02`), bereinigtes `erasure.rs` (`WP-03`), `ContextraError` ≤ 24 B (`F1.3`, `builder.rs:325, 357` auf `invalid_input` / `PolicyViolation(Box<str>)` prüfen), `TenantId::DEFAULT = TenantId(1)` (`WP-05`, `D-37`).
- **Zu `contextra-mcp` (`WP-02`, `WP-04`):** `contextra-mcp/src/tools_crud.rs:35` konsumiert `contextra::collection_profile::DeploymentTier` (muss in `F1.1` synchron abgebaut werden). `contextra-mcp/src/server_tools.rs:238` konsumiert `contextra::chunker::{MarkdownChunker, ChunkerConfig}` (Signatur in `WP-04` wahren oder mit `mcp` `WP-03` abstimmen).
- **Zu `contextra-dev` (Dogfooding, `F0.2/F0.4`):** Nutzt nach `F3.1`/`F0.2/F0.4` ausschließlich `contextra::*` inkl. `contextra::chunker` (`docs/SPEC.md` §8.8).

---

## 5. Detail-Arbeitspakete (`WP-xx`)

### `WP-01` — Test-Binary-Konsolidierung (`F0.5`, `R-9`)
- **Ziel & Norm-Ref:** Senkt die 13 Integrations-Testbinäre in `crates/contextra/tests/` auf ≤ 6 Binaries (`docs/SPEC.md` §4 `R-9`).
- **Betroffene Stellen (`Datei:Zeile`):**
  - `Cargo.toml`: `autotests = false` im `[package]`-Abschnitt, explizite `[[test]]`-Einträge für `deletion_e2e`, `facade_wiring_suite`, `agent_memory_suite`, `tenant_isolation_suite`.
  - `tests/*.rs`: Zusammenführung von `agent_memory_{facade,hyperedges,idgen_test}.rs`, `encryption_builder_test.rs`, `llm_query_rewriter.rs`, `type_identity_test.rs`, `vertical_path_ssi_under_write_load.rs`, `wiring_matrix.rs` und `tenant_isolation_facade.rs` unter Beibehaltung von `tests/common/mod.rs` und `tests/deletion_e2e.rs`.
- **Gate:** `./scripts/verify.sh -p contextra --nextest`.

### `WP-02` — Rückbau `PerformanceProfile`, `CollectionProfile`, `DeploymentTier`, `LicenseGate` & `P-08` (`F1.1`)
- **Ziel & Norm-Ref:** Entfernt alle Lizenz-, Profil- und Tier-Relikte (`D-31`) sowie die ungenutzte `uuid`-Dependency und stellt auf `contextra_types::DurabilityMode` um.
- **Betroffene Stellen (`Datei:Zeile`):**
  - `Cargo.toml:18` (`uuid` entfernen)
  - Delete: `src/collection_profile.rs` (205 LOC), `src/performance_profile.rs` (326 LOC), `tests/collection_profile_matrix.rs`, `tests/deployment_tier_presets_valid.rs`, `tests/regulated_auto_extraction_default.rs`
  - `src/lib.rs:23, 42-43, 48, 56, 75, 97, 145` (Module, Re-Exports & Doc-Kommentare bereinigen; `DurabilityMode` aus `contextra_types` re-exportieren)
  - `src/builder.rs:33-35, 102, 116, 130, 156, 271-287, 350-393` (`LicenseGate`/`OpenFastGate`/`FeatureRing`, `with_license_gate`, `with_performance_profile`, `deletion_proof_active`-Abgleich entfernen; `Contextra::open_with_config(&self.storage_path, config_for_open)` aufrufen)
  - `src/boot.rs:16, 31, 33, 100` (Kommentare/Varianten-Doku auf lizenz- und sagafreie Prüfung anpassen)
  - `tests/wiring_matrix.rs:14-15, 77-114` & `tests/common/mod.rs:13, 28` (`open_compliance_profile_succeeds_without_license` entfernen (`P-08`); `profile_durability_reaches_lsm_config` & `create_test_db` auf `ContextraConfig { durability_mode: DurabilityMode::MemoryOnly, .. }` mit `contextra_types::DurabilityMode` umstellen).
- **Tests (Test-first):**
  1. `ContextraBuilder::build` mit `ContextraConfig { durability_mode: DurabilityMode::MemoryOnly, .. }` reicht `DurabilityMode::MemoryOnly` verifiziert bis an `db.config()` durch.
  2. `test_empty_passphrase_rejected` & `test_explicit_unencrypted_mode` (`src/builder.rs:470-510`) bleiben grün ohne `OpenFastGate`.
  3. `rg 'PerformanceProfile|CollectionProfile|DeploymentTier|with_license_gate|OpenFastGate|deletion_proof_active' crates/contextra/` = 0 Treffer.
- **Gate:** `./scripts/verify.sh -p contextra --nextest` + `cargo clippy -p contextra --all-targets -- -D warnings`.

### `WP-03` — Erasure-Entschlackung & `test_tdel_1` / `drop_collection` grün (`F1.2`, `E-34`)
- **Ziel & Norm-Ref:** Setzt `D-34` Rev. 6 / `E-34` in der Fassade um: `Erase*`-Kern bleibt, Compliance-Reste & `test_tdel_3` entfallen, `test_tdel_1` läuft deterministisch ohne 60s-Timeout grün.
- **Betroffene Stellen (`Datei:Zeile`):**
  - `src/lib.rs:58-62` (`CheckpointTaintPolicy`, `ErasureProfile` aus `pub use contextra_types::...` entfernen; `EraseHandle`, `EraseOptions`, `ErasePlanSummary`, `ErasureConfig`, `AwaitLevel`, `EraseTarget`, `ErasureId`, `ErasureState`, `ErasureStatus`, `Guarantee`, `ReinsertPolicy` behalten)
  - `src/builder.rs:177-180` (`erasure_profile` entfernen; `erasure_config` `:171` & `ContextraConfigExt` `:64-87` behalten)
  - `tests/deletion_e2e.rs:138-164` (`test_tdel_3_proof_verification_fails_with_invalid_key` entfernen) und `:62-105` (`test_tdel_1_canary_bytes_erased_after_erase_purged` um Gegenprobe mit einem zweiten Dokument im selben Tenant erweitern — siehe `TASKS.md` `F1.2`: `K-51`-Verifikation).
- **Tests (Test-first):**
  1. `test_tdel_1_canary_bytes_erased_after_erase_purged`: zweites Dokument `doc_keep_2` mit eigenem Canary im selben Tenant & derselben Collection anlegen; nach `erase(Document("doc_canary_1"), Purged)` müssen `doc_canary_1`-Canary-Bytes vollständig entfernt (`hits.is_empty()`), `doc_keep_2` aber weiterhin lesbar sein (`K-51`-Nachweis).
  2. `test_delete_is_retire_not_purge` (`tests/deletion_e2e.rs:112-136`) bleibt grün.
  3. Cross-Check in `contextra-engine`: `test_tenant_drop_collection_invalidates_cache_and_clears_data` (`D-06`) grün.
- **Gate:** `./scripts/verify.sh -p contextra --nextest` (insb. `cargo test -p contextra --test deletion_e2e --locked`) und `python3 tools/erasure_gates.py`.

### `WP-04` — Interner UTF-8/Markdown/Code-Chunker (`F1.7` / `F3.1`, `D-32`)
- **Ziel & Norm-Ref:** Ersetzt nach Löschung von `crates/contextra-ingest/` (`F1.7`) den Re-Export des 1.533-LOC-Engine-Chunkers durch einen schlanken, deterministischen Chunker direkt in `crates/contextra/src/chunker.rs` (`≤ 300 LOC`, `D-32`).
- **Betroffene Stellen (`Datei:Zeile`):**
  - Create: `src/chunker.rs` (`≤ 300 LOC`, 0 Panics/Slice-Indexierung `R-1`; stellt `ChunkerConfig`, `MarkdownChunker`, `chunk_text`, `chunk_text_with_overlap`, `estimate_tokens` bereit)
  - `src/lib.rs:50` (`pub mod chunker;` statt `pub use contextra_db::chunker;`; prüfen, dass Top-Level-`pub fn`-Anzahl in `src/lib.rs` ≤ 20 bleibt).
- **Tests (Test-first):**
  1. UTF-8-Mehrbyte-Test (Umlaute, CJK, Emojis an Chunk-Grenzen ohne Panik oder Split innerhalb eines Codepoints).
  2. Markdown-Überschriften (`#`/`##`/`###`) & Code-Fences (` ```rust ... ``` `) bleiben als strukturelle Blöcke intakt.
  3. Zeilenbudget-Check: `wc -l crates/contextra/src/chunker.rs <= 300`.
- **Gate:** `./scripts/verify.sh -p contextra` und `cargo check -p contextra-mcp --locked`.

### `WP-05` — Auflösung `contextra-db`, `BTreeSet`-Fix & Test-Migration (`F3.1`, `D-28`)
- **Ziel & Norm-Ref:** Stellt `contextra` direkt auf `contextra-engine` um (`D-28`), beseitigt das letzte `HashSet` (`R-3`) und übernimmt erhaltenswerte Tests aus `crates/contextra-db/tests/` konsolidiert nach `crates/contextra/tests/`.
- **Betroffene Stellen (`Datei:Zeile`):**
  - `Cargo.toml:15` (`contextra-db` → `contextra-engine = { workspace = true }`)
  - `src/lib.rs:17, 49-58`, `src/builder.rs:13, 32, 68-70, 80, 84, 171`, `src/agent_memory.rs:31` (`contextra_db::` → `contextra_engine::`)
  - `src/query_rewriter.rs:27, 31-32, 234, 248` (`contextra_db::QueryRewriter` → `contextra_ports::QueryRewriter`; `#[allow(clippy::disallowed_types)] HashSet` → `std::collections::BTreeSet`)
  - `tests/` + `Cargo.toml`: Erhaltenswerte Fassaden-Tests aus `crates/contextra-db/tests/` (z. B. `atomic_commit`, `collection_contract`, `cross_signal_isolation_test`, `dimension_validation`, `filter_tests`, `full_stack_e2e`, `fusion_edge_cases_test`, `graph_hybrid_search`, `semantic_recall`, `snapshot_recovery`, `transaction_isolation`, `zettelkasten_links_test`) konsolidiert in die bestehenden ≤ 6 Test-Binaries aufnehmen (obsolete `diskann_*`/`pid_pool_*` löschen; Tests mit Ring-0/1-Imports nach `contextra-engine/tests/`)
  - `ext:capabilities.toml:21` (`may_depend_on = ['contextra-engine', 'contextra-ports', 'contextra-types']`).
- **Tests (Test-first):**
  1. `rg 'contextra_db|contextra-db' crates/contextra/` = 0 Treffer; `rg 'HashSet|HashMap' crates/contextra/src/` = 0 Treffer.
  2. `tests/arch` Layering-Gate bestätigt `contextra` → `['contextra-engine', 'contextra-ports', 'contextra-types']` ohne direkte Ring-0/1-Edges.
  3. Alle migrierten Integrations- und `TenantId::DEFAULT = TenantId(1)`-Tests (`D-37`) laufen unter `autotests = false` (≤ 6 Binaries) grün.
- **Gate:** `./scripts/verify.sh -p contextra --nextest` und `./scripts/verify.sh --workspace --nextest`.

---

## 6. Definition of Done (DoD — Crate-Ebene)

1. Alle Pakete `WP-01`…`WP-05` stehen in `STATUS.md` auf `DONE` ohne offene `BLOCKED`-Einträge.
2. Invariante `<= 20 pub fn` (`D-17`) in `src/lib.rs` erfüllt; `src/chunker.rs <= 300 LOC` (`D-32`); `#![forbid(unsafe_code)]`; 0 direkte Ring-0/1-Abhängigkeiten (`Cargo.toml` & `capabilities.toml` synchron zu `['engine', 'ports', 'types']`).
3. `PerformanceProfile`, `CollectionProfile`, `DeploymentTier`, `with_license_gate`, `OpenFastGate`, `ErasureProfile`, `CheckpointTaintPolicy`, `deletion_proof_active`, `open_compliance_profile_succeeds_without_license`, `test_tdel_3`, `contextra-db` und `uuid` vollständig entfernt; `DurabilityMode` ausschließlich aus `contextra_types`; `Erase*`-Kern-APIs erhalten; `deletion_e2e::test_tdel_1` grün (`E-34`).
4. `src/query_rewriter.rs` nutzt `BTreeSet` (0 `#[allow(clippy::disallowed_types)]`, 0 `HashSet`/`HashMap` in `src/`, 0 Produktions-Panics `R-1`).
5. `crates/contextra/tests/` über `autotests = false` auf ≤ 6 Test-Binaries konsolidiert (`R-9`) inkl. migrierter `contextra-db`-Fassadentests.
6. Gates grün: `cargo fmt --all --check`, `cargo clippy -p contextra --all-targets -- -D warnings`, `./scripts/verify.sh -p contextra --nextest`, `cargo doc -p contextra --no-deps`, `python3 tools/erasure_gates.py`, sowie 1:1 synchronisierte `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md`.

---

## Nachtrag Rev. 9 (2026-12-03) — Ist-Abgleich und neue Befunde

> Basis: HEAD 7cf9fa82f + uncommitteter Arbeitsbaum. Messwerte aus `evidence/bench-20261202T011303Z-b792f7f32` stammen vom älteren HEAD `b792f7f32` und sind vor einer Optimierung neu zu messen. Befunde unten sind **aus dem Code gelesen**, nicht per Test belegt; jeder beginnt mit dem roten Test. Bei Widerspruch zu den Abschnitten oben gilt für den Ist-Stand dieser Nachtrag, für Normen `docs/SPEC.md`.

### Messlage

- `stress__contextra` ohne Testzählung; `clippy` damals rot (4).
- Umfang: ≈737 Zeilen.
- Clippy 1.89.0 (2026-12-03, `--all-targets -D warnings`): nicht geprüft (hängt am roten `contextra-engine`).
- Tests und Zeilenabdeckung am aktuellen Stand: **offen** (Messlauf bei Redaktionsschluss nicht beendet).

### Neue Befunde

- Stichprobe per Muster-Suche ergab keinen neuen Befund. Das ist kein Fehlerfreiheitsnachweis; es fand kein vollständiges Code-Review statt.

### Testergebnisse 2026-12-03 (Nachtrag)

- Lauf 2026-12-03: ohne Befund. Abdeckung Zeilen 82,3 % (611 Zeilen).
