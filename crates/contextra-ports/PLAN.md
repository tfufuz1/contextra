# PLAN.md — `contextra-ports`: Disjunkte Implementierungs- & Optimierungsspezifikation

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **HEAD:** `b792f7f32` · **Normative Basis:** `docs/SPEC.md` (MSA v3.2, Erratum `E-34`), `docs/ENTSCHEIDUNGEN.md` (Rev. 6, `D-01`–`D-37`), `TASKS.md`
> **Zerlegte Befund- & Stabilisierungsquellen (Rang 5, bei Widerspruch gewinnt `docs/SPEC.md` MSA v3.2):** `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md`, `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md`
> **Ring / Klasse:** `0/B` · **Unsafe-Status:** `#![forbid(unsafe_code)]` (`src/lib.rs:6`, `src/scanner/{mod,layer,session,witness}.rs:6`)
> **Interne Deps IST:** `['contextra-types']` (`Cargo.toml:23`) · **SOLL:** `['contextra-types']` (`capabilities.toml:131-142`, `docs/SPEC.md` §3.1)
> **`TASKS.md`-Phasen:** `F0.5`, `F1.1`, `F1.2`, `F1.3`, `F3.2`
> **Verwandte Crate-Doku:** `SPEC.md` (`DEC-01`–`DEC-05`), `API.md`, `STATUS.md`, `AGENTS.md`

---

### Quellen- & Befund-Traceability (`SPEC.md` · `Fehlerinventar` · `Audit-Plan`)
| Quelle & ID | Befund / Vorgabe für `contextra-ports` | Ziel-WP | `TASKS.md` |
| --- | --- | --- | --- |
| Fehlerinventar `G-01` · `SPEC` §4 `R-3`, §8.1 | `cargo fmt` grün; `graph_index.rs` Default-Impls auf deterministische `BTreeMap` umstellen | `WP-01` | `F0.5` |
| Fehlerinventar `M-07` · Audit `WP-11` · `SPEC` §3.2 #3, `D-31` | Tote `license.rs`, `plugin.rs`, `PerformanceProfile`, `OpenFastGate` entfernen (`VectorDeleteMode` nach `vector_index.rs` verschieben) | `WP-02` | `F1.1` |
| Fehlerinventar `M-07` · `SPEC` §3.2 #2, §5, `D-34` Rev. 6 (`E-34`) | `ledger.rs`, `SealReceipt.ledger_index`, `Purger`/`PurgeStats`/`ScanTarget` entfernen; `ErasureKernel`, `ErasureLayer`, `ReadGate`, `LayerScanner` (`&ResolvedScope`) fertig verdrahten | `WP-03` | `F1.2` |
| Fehlerinventar `D-07` · `SPEC` §4 `R-4`, `D-10` | `Vfs::sync_dir` auf `DirSyncUnavailable` (Windows Tier 2) & `write_atomic` Temp-Schema schärfen | `WP-04` | `F1.3` |
| Fehlerinventar `D-05` · Audit `D-05` (`H-4`/`H-5`), `WP-2B` · `SPEC` §6.4 `S-05` | `StorageEngine` auf `pub type KvPair = (Bytes, Bytes);` umstellen (`1 000` `to_vec()`-Allokationen & `3,15× redb` abbauen) | `WP-05` | `F3.2` |

---

## §1 Verifizierte Ist-Baseline & Evidenz (HEAD `b792f7f32`, Basis-Analyse `7c4f50b80`)

| Mess- / Prüfbereich | IST-Befund am HEAD `7c4f50b80` | Verifizierter Beleg (`Datei:Zeile` / Quelle) | Zielzustand (SOLL) |
| --- | --- | --- | --- |
| **`StorageEngine` Scan- & Batch-Allokationen (`S-05`)** | `scan_prefix`, `scan_prefix_tracked`, `scan_prefix_at`, `scan` liefern `Vec<(Vec<u8>, Vec<u8>)>`, `scan_prefix_bounded`/`scan_bounded` liefern `(Vec<(Vec<u8>, Vec<u8>)>, Option<Vec<u8>>)`, `put_batch` nimmt `&'a [(Vec<u8>, Vec<u8>)]`. DHAT misst **`1 089,8 Blöcke/500er-Scan`** (`242 623 B`), davon **`1 000` Blöcke** durch doppeltes `to_vec()`; `range_scan` liegt bei **3,15× `redb`**. | `src/storage.rs:76-82,115-126,145-155,186-264`; `evidence/2026-12-01-store-commit-durchsatz/README.md` §2.2–§2.3; Inventar `D-05` | `pub type KvPair = (Bytes, Bytes);`, Cursor `Option<Bytes>`, `put_batch(&'a [KvPair])` → `range_scan` ≤ **1,5× `redb`** |
| **Lizenz- & Plugin-Altlasten (`D-31`)** | `src/license.rs` (`FeatureRing::Sovereign`, `AuthorizedRing`, `LicenseGate`, `OpenFastGate`, `VectorDeleteMode`) und `src/plugin.rs` (`PluginRegistry`, `PluginManifest`) sind aktiv; 0 produktive Plugins (`McpServer.plugin_registry` immer `None`), `OpenFastGate` blockiert Compliance-Pfade. | `src/license.rs:1-121`, `src/plugin.rs:1-464`, `src/policy.rs:3-5,30-34`, `src/lib.rs:55,63,99,103,144,213`, `src/conformance.rs:19,127-131`, `tests/plugin_registry_dependency_cycle.rs` | `license.rs` & `plugin.rs` entfernt; `VectorDeleteMode` nach `src/vector_index.rs` verschoben (`SPEC.md` `DEC-01`) |
| **Erasure- & Ledger-Ports (`E-34`)** | Kern-Ports (`ErasureKernel`, `ErasureLayer`, `ReadGate`, `LayerScanner`) vorhanden; Altlasten noch im Code: `src/ledger.rs` (`LedgerSink`, `LedgerAnchor`), `SealReceipt.ledger_index: Option<u64>`, deprecated `Purger`/`PurgeStats`/`ScanTarget`, sowie `LayerScanner::scan` & `ScanSession` auf `ScanTarget` statt `ResolvedScope`. | `src/ledger.rs:1-125`, `src/erasure.rs:622`, `src/scanner/layer.rs:97-136`, `src/scanner/mod.rs:70-80`, `src/scanner/session.rs:17,27,89`, `src/lib.rs:26,28,107-110,148,152-153,178-180,235,247-249`, `src/conformance.rs:25,168-171,213-224`, `src/contract_tests.rs:16,327-367`, `tests/erasure_ports.rs:417,482,648` | `ErasureKernel`, `ErasureLayer`, `ReadGate`, `LayerScanner` (`ResolvedScope`) bleiben; `ledger.rs`, `SealReceipt.ledger_index` & `Purger`/`PurgeStats`/`ScanTarget` entfallen (`D-34` Rev. 6, `D-19`) |
| **`Vfs::sync_dir` & `write_atomic` (`R-4`)** | `Vfs::sync_dir` dokumentiert nur `ContextraError::Io` ohne `DirSyncUnavailable` für Windows Tier 2; `write_atomic`-Vertrag spezifiziert noch nicht das kanonische Temp-Namensschema `.{ziel}.{pid}.{counter}.tmp`. | `src/vfs.rs:10-20,232-243,353-360`; `docs/SPEC.md` §4 `R-4`; `D-10` | Vertrag & Contract-Tests auf `ContextraError::DirSyncUnavailable` und atomares Temp-Schema ausgerichtet |
| **`CheckpointCoordinator` Docstring** | `drop_named_checkpoint` dokumentiert `ContextraError::NotFound` bei fehlendem Checkpoint statt idempotentes `Ok(())` (`DEC-15` in `contextra-checkpoint`). | `src/checkpoint.rs:46-52` | Docstring auf idempotentes `Ok(())` bei fehlendem Checkpoint korrigiert |
| **Panic-Oberfläche & `tokio` (Ring 0)** | **0** produktive Panics in `src/` (alle `.unwrap()`/`.expect()`/`panic!()` liegen in `#[cfg(test)]` bzw. feature-gegatetem `contract_tests.rs`). `tokio` steht nur in `[dev-dependencies]`, nicht in `[dependencies]`. | `Cargo.toml:22-34`; `rg` über `crates/contextra-ports/src/` | 0 produktive Panics & Ring-0-`tokio`-Freiheit strikt erhalten |
| **Format, Test-Binaries & `R-3`** | `cargo fmt -p contextra-ports -- --check` ist rot (`src/scanner/layer.rs:141`). `tests/` enthält nur **2** Testdateien (`erasure_ports.rs`, `plugin_registry_dependency_cycle.rs` → nach `F1.1` nur 1 Datei, `R-9` erfüllt). `src/graph_index.rs:10,102,127` nutzt `AHashMap` in Default-Impls. | `cargo fmt -p contextra-ports -- --check`; `tests/*.rs`; `src/graph_index.rs:10,102,127` | `cargo fmt` grün; Determinismus in Default-Impls via `BTreeMap` abgesichert |

---

## §2 Schwachstellen-, Defekt- & Optimierungsmatrix

| ID | Komponente (`Datei:Zeile`) | IST-Befund & Evidenz | Zielmaßnahme & Trade-off | Prio | MSA- / DEC- / Inventar-Ref | WP | `TASKS.md` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **P-01** | `src/scanner/layer.rs:141`, `src/graph_index.rs:10,102,127` | `cargo fmt` rot (`G-01`); Default-Impls in `graph_index.rs` nutzen `AHashMap` statt deterministischer `BTreeMap` (`R-3`). | `cargo fmt --all`; `AHashMap` in `graph_index.rs` auf `BTreeMap` prüfen/umstellen (Trade-off: deterministische Iterationsordnung, O(log N) in Fallback-Pfad). | P1 | `docs/SPEC.md` §4 `R-3`, §8.1; Inventar `G-01` | `WP-01` | `F0.5` |
| **P-02** | `src/license.rs`, `src/plugin.rs`, `src/policy.rs:3-5,30-34`, `src/lib.rs:55,63,99,103,144,213`, `src/conformance.rs:19,127-131`, `tests/plugin_registry_dependency_cycle.rs` | Tote `LicenseGate`/`FeatureRing`/`OpenFastGate`/`PluginRegistry` blockieren Compliance-Pfade und erzeugen falsche Abhängigkeit in `engine`/`contextra`/`mcp`. | `license.rs`, `plugin.rs` & Test löschen; `VectorDeleteMode` nach `src/vector_index.rs` retten; `policy.rs`, `lib.rs`, `conformance.rs` bereinigen (`DEC-01`). | P0 | `docs/SPEC.md` §3.2 #3; `D-31`; `SPEC.md` `DEC-01` | `WP-02` | `F1.1` |
| **P-03** | `src/ledger.rs`, `src/erasure.rs:622`, `src/scanner/{layer.rs:97-136, mod.rs:70-80, session.rs:17-89}`, `src/lib.rs`, `src/conformance.rs`, `src/contract_tests.rs:327-367`, `tests/erasure_ports.rs` | `LedgerSink`/`LedgerAnchor`, `SealReceipt.ledger_index` und deprecated `Purger`/`PurgeStats`/`ScanTarget` trotz `D-34` Rev. 6 / `D-19`; `LayerScanner::scan` arbeitet noch mit `ScanTarget` statt `ResolvedScope`. | `ledger.rs`, `SealReceipt.ledger_index` & `Purger`/`PurgeStats`/`ScanTarget` entfernen; `LayerScanner::scan` & `ScanSession` auf `&ResolvedScope` umstellen (`ErasureKernel`, `ErasureLayer`, `ReadGate`, `LayerScanner` bleiben). | P1 | `docs/SPEC.md` §3.2 #2, §5; `D-19`, `D-34` Rev. 6 (`E-34`); `SPEC.md` `DEC-04` | `WP-03` | `F1.2` |
| **P-04** | `src/vfs.rs:10-20,232-243,353-360`, `src/contract_tests.rs:85-164` | `Vfs::sync_dir` & `write_atomic` dokumentieren `ContextraError::DirSyncUnavailable` (Windows Tier 2) und das `.{ziel}.{pid}.{counter}.tmp`-Schema nicht; kein Contract-Test für `DirSyncUnavailable`. | Fehlervertrag in `vfs.rs` auf `DirSyncUnavailable` & `R-4` schärfen; Contract-Test-Helper für `DirSyncUnavailable`-Propagation ergänzen (`DEC-03`). | P1 | `docs/SPEC.md` §4 `R-4`; `D-10`; `SPEC.md` `DEC-03` | `WP-04` | `F1.3` |
| **P-05** | `src/storage.rs:76-82,115-126,145-155,186-264`, `src/conformance.rs:147-166`, `src/contract_tests.rs:177-244` | `StorageEngine`-Scans und `put_batch` allozieren `Vec<(Vec<u8>, Vec<u8>)>` → `1 089,8` DHAT-Blöcke/500er-Scan (`1 000` aus `to_vec()`), `range_scan` `3,15× redb`. | `pub type KvPair = (Bytes, Bytes);` einführen; alle `scan*`- & `put_batch`-Signaturen auf `KvPair` und Cursor `Option<Bytes>` umstellen (`DEC-02`). Trade-off: Breaking Change für alle Implementierer (`store`, `engine`, `testkit`). | P0 | `docs/SPEC.md` §6.5 `S-05`; `D-35`; Inventar `D-05`; `SPEC.md` `DEC-02` | `WP-05` | `F3.2` |
| **P-06** | `src/checkpoint.rs:46-52` | Docstring von `drop_named_checkpoint` nennt `ContextraError::NotFound` statt idempotentes `Ok(())`. | Docstring auf idempotentes `Ok(())` bei fehlendem Checkpoint angleichen. | P2 | `crates/contextra-checkpoint/SPEC.md` (`DEC-15`) | `WP-05` | `F3.2` |

---

## §3 Crate-Kapselung, Architektur- & Invariantenvertrag

1. **Ring-0 / Klasse-B-Grenzen (`docs/SPEC.md` §3.1, `capabilities.toml:131-142`):**
   - **Einzige interne Abhängigkeit:** `contextra-types` (`may_depend_on = ['contextra-types']`). Keine Kanten auf `contextra-sys`, `contextra-store` oder höhere Ringe.
   - **Keine `tokio`-Runtime in `[dependencies]`** (Ring 0 bleibt laufzeit-agnostisch; `tokio` ausschließlich in `[dev-dependencies]` für Tests).
   - **`#![forbid(unsafe_code)]`** im gesamten Crate (`src/lib.rs:6`, `src/scanner/*.rs:6`, `R-2`).
   - **Zero-Panic (`R-1`) & Determinismus (`R-3`):** Keine `.unwrap()`/`.expect()`/`panic!`/`[]` in Produktionspfaden; Zeit, Zufall und IDs ausschließlich abstrahiert über `Clock`, `Rng` und `IdGen`.
2. **Trait- & Dyn-Safety-Vertrag (`src/lib.rs:131-231`):**
   - Alle zentralen Port-Traits (`StorageEngine`, `Vfs`, `VfsFile`, `VectorIndex`, `TextIndex`, `GraphIndex`, `GraphCollectionMutation`, `ErasureKernel`, `ErasureLayer`, `ReadGate`, `LayerScanner`, `PrivilegedRead`, `IoBudget`, `ProgressSink`, `Cancel`, `ErasureObserver`, `Clock`, `Rng`, `IdGen`, `MetricsSink`, `EmbeddingProvider`, `TextEmbeddingEngine`, `Reranker`, `QueryRewriter`, `EgressPolicy`) müssen `Send + Sync` und via `BoxFuture`/`BoxStream` **`dyn`-kompatibel** bleiben (ausgenommen `CheckpointCoordinator` mit `type Meta`, wie in `src/checkpoint.rs:19-22` dokumentiert).
   - **`ReadGate` (`src/gate.rs:50-134`):** Fail-closed (`G-6`) — absichtlich **keine Default-Methoden**, jeder Implementierer muss alle 8 Methoden explizit implementieren (abgesichert durch `compile_fail`-Doctest `TST-PORTS-01`); `Open`-Fast-Path allokationsfrei.
   - **`INV-WITNESS-MINT-1` (`src/scanner/{session,witness}.rs`):** `LayerWitness` kann ausschließlich über `ScanSession::finish(clock)` erzeugt werden (`scanned > 0`, `control_matches > 0` außer `FeatureDisabled`/`NotMeasured`).
   - **Optionaler `stage2`-/`report_signer`-Status:** `src/seal.rs` bleibt hinter `#[cfg(feature = "stage2")]`; `src/report_signer.rs` bleibt bis zur endgültigen Nutzung unberührt (nicht Teil des `F1.2`-Pflichtrückbaus).

---

## §4 Abhängigkeitsgraph (DAG), Cross-Crate-Schnittstellen & Datei-Disjunktheit

### 4.1 Interner WP-DAG
```text
WP-01 (F0.5: fmt + graph_index BTreeMap)
  │
  ▼
WP-02 (F1.1: license.rs & plugin.rs raus, VectorDeleteMode -> vector_index.rs)
  │
  ▼
WP-03 (F1.2: ledger.rs & Purger/ScanTarget raus, LayerScanner -> ResolvedScope)
  │
  ▼
WP-04 (F1.3: Vfs::sync_dir DirSyncUnavailable-Vertrag & Contract-Test)
  │
  ▼
WP-05 (F3.2: StorageEngine KvPair = (Bytes, Bytes) + checkpoint.rs Docstring)
```

### 4.2 Datei-Disjunktheit & Cross-Crate-Eskalation (`AGENTS.md` §5)
- `src/lib.rs`, `src/conformance.rs` und `src/contract_tests.rs` werden strikt sequentiell entlang `WP-02 → WP-03 → WP-04 → WP-05` geändert.
- **Pflicht-Eskalation (`./scripts/verify.sh --workspace`):** Da `contextra-ports` alle Implementierer- und Konsumenten-Crates (`store`, `vector`, `text`, `graph`, `rank`, `checkpoint`, `engine`, `contextra`, `mcp`, `infer-*`, `testkit`, `bench`) entkoppelt, erfordert jede Trait-/Export-Änderung (`WP-02`, `WP-03`, `WP-05`) einen vollständigen Workspace-Gate-Lauf (`./scripts/verify.sh --workspace`).
- **Koordinierte Cross-Crate-Übergänge:**
  - `WP-02` (`F1.1`) ↔ `contextra-engine` (`lifecycle.rs`, `lib.rs`), `contextra` (`performance_profile.rs`, `collection_profile.rs`, `builder.rs`), `contextra-mcp` (`server.rs`), `contextra-store` (`lsm/config.rs`).
  - `WP-03` (`F1.2`) ↔ `contextra-types` (`WP-02`), `contextra-store` (`WP-E0`: `erasure/ledger.rs`, `scanner/` raus), `contextra-engine` (`erasure/driver.rs:263` von `ScanTarget` auf `&ResolvedScope`), `contextra-text`/`vector`/`graph` (Alt-Purger raus), `contextra-testkit` (`erasure_mocks.rs`, `conformance/erasure_layer.rs`).
  - `WP-04` (`F1.3`) ↔ `contextra-sys` (`sync_dir` liefert `DirSyncUnavailable` auf Windows), `contextra-store` (`io_seam`), `contextra-testkit` (`CrashVfs`/`FaultVfs`).
  - `WP-05` (`F3.2`) ↔ `contextra-store` (`WP-R2`: `LsmStorage` Zero-Copy-Scans mit `limit`-Pushdown & `check_accumulator = true`), `contextra-engine` (Scan-Aufrufer), `contextra-testkit` (Mocks).

---

## §5 Ausführbare Arbeitspakete (`WP-xx`)

### `WP-01` — Formatierung (`G-01`) & Determinismus-Check (`TASKS.md: F0.5`)
- **Ziel & Referenz:** `cargo fmt` grün (`G-01`); Fallback-Aggregation in `src/graph_index.rs` deterministisch über `BTreeMap` statt `AHashMap` (`docs/SPEC.md` §4 `R-3`).
- **Abhängigkeiten:** Depends on: `–` · Unblocks: `WP-02`.
- **Datei-Scope:**
  - Modify: `crates/contextra-ports/src/scanner/layer.rs` (`fmt`), `crates/contextra-ports/src/graph_index.rs:10,102,127` (`AHashMap` → `BTreeMap` in Default-Impls, da `EntityId: Ord`).
  - Out-of-Scope: Trait-Signaturen.
- **Anti-Patterns:** Unnötige `autotests = false`-Änderungen (nur 2 Testdateien in `tests/` → bereits `≤ 5` gemäß `R-9`).
- **Abnahme-Gate:** `cargo fmt -p contextra-ports -- --check`, `cargo clippy -p contextra-ports --all-targets -- -D warnings`, `cargo test -p contextra-ports --locked`.

### `WP-02` — `license.rs` & `plugin.rs` entfernen (`TASKS.md: F1.1`, `D-31`, `DEC-01`)
- **Ziel & Referenz:** Entfernung von `LicenseGate`, `FeatureRing`, `AuthorizedRing`, `OpenFastGate`, `PluginRegistry` und `PluginManifest` (`docs/SPEC.md` §3.2 #3, `D-31`, `SPEC.md` `DEC-01`) bei Erhalt von `VectorDeleteMode`.
- **Abhängigkeiten:** Depends on: `WP-01` · Unblocks: `WP-03`.
- **Datei-Scope & exakte Änderungen:**
  - **Delete:** `src/license.rs`, `src/plugin.rs`, `tests/plugin_registry_dependency_cycle.rs`.
  - **Modify:**
    - `src/vector_index.rs`: `VectorDeleteMode` (`SynchronousRepair`, `BackgroundRepair` Default) hierher verschieben und öffentlich exportieren.
    - `src/policy.rs`: `license`-Re-Exports (`AuthorizedRing`, `FeatureRing`, `LicenseError`, `LicenseGate`, `OpenFastGate`, `VectorDeleteMode`) entfernen; `EgressDecision` und `EgressPolicy` behalten.
    - `src/lib.rs`: `pub mod license;`, `pub mod plugin;`, `pub use license::*;`, `pub use plugin::*;`, `_assert_dyn_license_gate` (`:144,213`) sowie veralteten `LicenseGate`-Kommentar (`:89`) entfernen (`VectorDeleteMode` kommt nun über `pub use vector_index::*`).
    - `src/conformance.rs:19,127-131`: `assert_license_contract` entfernen.
- **Edge-Cases:** `VectorDeleteMode` wird von `contextra-vector` und `contextra-engine` benötigt — darf beim Löschen von `license.rs` nicht verloren gehen!
- **Anti-Patterns:** Entfernen von `EgressPolicy` (wird weiter in `policy.rs` gehalten).
- **Abnahme-Gate:** `./scripts/verify.sh --workspace` (koordiniert mit `F1.1`-Entfernung der Aufrufer in `engine`/`contextra`/`mcp`/`store`), `cargo test -p contextra-ports --features contract-tests --locked`.

### `WP-03` — `ledger.rs` & deprecated `Purger`/`ScanTarget` entfernen (`TASKS.md: F1.2`, `D-34` Rev. 6 / `E-34`, `D-19`)
- **Ziel & Referenz:** Entschlackung der Erasure- und Scanner-Ports (`docs/SPEC.md` §3.2 #2, §5; `D-19`, `D-34` Rev. 6; `SPEC.md` `DEC-04`).
- **Abhängigkeiten:** Depends on: `WP-02` (und `contextra-types` `WP-02`) · Unblocks: `WP-04`.
- **Datei-Scope & exakte Typ-Signaturen:**
  - **Delete:** `src/ledger.rs`.
  - **Modify:**
    - `src/erasure.rs:622`: Feld `pub ledger_index: Option<u64>` aus `SealReceipt` entfernen.
    - `src/scanner/layer.rs:97-136`: Deprecated `ScanTarget`, `PurgeStats` und `Purger` entfernen; `WitnessLayer`, `LAYER_TEXT`, `LAYER_CHECKPOINTS`, `ScanTechnique` behalten.
    - `src/scanner/session.rs:8-27,89`: `target: ScanTarget` auf `plan_hash: [u8; 32]` (aus `&ResolvedScope`) umstellen: `pub(crate) fn begin(layer: WitnessLayer, scope: &ResolvedScope, technique: ScanTechnique) -> Self`, in `finish` `hasher.update(&self.plan_hash)` nutzen.
    - `src/scanner/mod.rs:70-80`:
      ```rust
      fn scan(
          &self,
          ctx: &contextra_types::RequestContext,
          scope: &crate::erasure::ResolvedScope,
          technique: ScanTechnique,
          clock: &dyn Clock,
      ) -> Result<LayerWitness> {
          let mut session = ScanSession::begin(self.layer(), scope, technique);
          self.scan_units(&mut session, ctx)?;
          session.finish(clock)
      }
      ```
    - `src/lib.rs`: `pub mod ledger;`, `pub use ledger::{...};`, `_assert_dyn_purger`, `_assert_dyn_ledger_sink`, `_assert_dyn_ledger_anchor`, `crate::ledger::Timestamp` (`:178-180`), `GateId`/`OperatorRef`/`SubjectRef` (`:26,28`), sowie `PurgeStats`/`Purger`/`ScanTarget` aus `pub use scanner::{...}` entfernen. **Unverändert behalten:** `ErasureKernel`, `ErasureLayer`, `ReadGate`, `LayerScanner`, `ResolvedScope`, `LayerWitness`, `ScanSession`.
    - `src/conformance.rs:25,168-171,213-224`: `assert_purger_contract` und `assert_ledger_contract` entfernen; `assert_erasure_contract` und `assert_read_gate_contract` behalten.
    - `src/contract_tests.rs:16,324-367`: `verify_purger_contract` entfernen; `verify_layer_scanner_contract` auf `&ResolvedScope` umstellen.
    - `tests/erasure_ports.rs:14,417,482,648`: `ledger_index`-Felder und `ScanTarget` auf `ResolvedScope` umstellen.
- **Edge-Cases:** `LayerWitness`-Minting-Invariante (`INV-WITNESS-MINT-1`) und `compile_fail`-Doctests in `src/scanner/mod.rs:27-51` & `src/gate.rs:61-65` müssen intakt bleiben.
- **Anti-Patterns:** Entfernen von `ErasureKernel`, `ErasureLayer`, `ReadGate`, `LayerScanner` oder `ResolvedScope`; Hinzufügen von Default-Methoden zu `ReadGate` (`G-6`).
- **Abnahme-Gate:** `./scripts/verify.sh --workspace` (koordiniert im `F1.2`-PR mit `store`/`engine`/`text`/`vector`/`graph`/`testkit`), `cargo test -p contextra-ports --features contract-tests --locked`.

### `WP-04` — `Vfs::sync_dir` `DirSyncUnavailable`-Vertrag & Temp-Schema (`TASKS.md: F1.3`, `R-4`, `D-10`)
- **Ziel & Referenz:** Verbindliche Fehlersemantik für `Vfs::sync_dir` auf Plattformen ohne Verzeichnis-Sync (Windows Tier 2) sowie Festschreibung des atomaren Temp-Namensschemas (`docs/SPEC.md` §4 `R-4`, `D-10`, `SPEC.md` `DEC-03`).
- **Abhängigkeiten:** Depends on: `WP-03` (und `contextra-types` `WP-03` wegen `ContextraError::DirSyncUnavailable`) · Unblocks: `WP-05`.
- **Datei-Scope & exakte Änderungen:**
  - `src/vfs.rs:10-20,232-243,353-360`:
    - `write_atomic`-Vertrag um kanonisches Temp-Schema `.{zieldatei}.{pid}.{atomic_counter}.tmp` (`create_new`) und `INV-FSYNC-1` (Vergiftung bei Sync-Fehler nach `rename`) präzisieren.
    - `sync_dir`-Docstring: liefert typisiert `Err(ContextraError::DirSyncUnavailable { path })` auf Plattformen ohne Verzeichnis-Sync (Windows Tier 2) — niemals ein stilles `Ok(())`.
  - `src/contract_tests.rs:85-164`: `verify_vfs_contract` um Prüfung ergänzen, dass `sync_dir` auf Tier-1-VFS `Ok(())` und bei fehlendem Dir-Sync deterministisch `DirSyncUnavailable { .. }` liefert (inkl. Unit-Test mit Mock-VFS für den Windows-/Fault-Pfad).
- **Edge-Cases:** `ContextraError::DirSyncUnavailable { path }` wird erst in `contextra-types` `WP-03` (`F1.3`) ergänzt; daher strikte Abhängigkeit auf `types` `WP-03`.
- **Anti-Patterns:** Stilles Verschlucken von `sync_dir`-Fehlern oder Rückfall auf `Ok(())`.
- **Abnahme-Gate:** `cargo test -p contextra-ports --features contract-tests --locked`, `cargo clippy -p contextra-ports --all-targets -- -D warnings`, koordiniert mit `contextra-sys` in `F1.3`.

### `WP-05` — `StorageEngine` Zero-Copy `KvPair = (Bytes, Bytes)` & `checkpoint.rs` (`TASKS.md: F3.2`, `S-05`, `D-05`)
- **Ziel & Referenz:** Eliminierung der `1 000` `to_vec()`-Allokationen pro 500er-Scan (`1 089,8` Blöcke / `242 623 B`, `3,15× redb`) durch Umstellung von `StorageEngine` auf `KvPair = (Bytes, Bytes)` gemäß `docs/SPEC.md` §6.5 (`S-05`, `SPEC.md` `DEC-02`) sowie Docstring-Fix in `src/checkpoint.rs`.
- **Abhängigkeiten:** Depends on: `WP-04` (und `F1.4`) · Unblocks: `F3.2` (`contextra-store` `range_scan` ≤ 1,5× `redb`).
- **Datei-Scope & exakte Typ-Signaturen:**
  - `src/storage.rs`:
    ```rust
    /// Zero-copy key-value pair returned by storage scans and passed to batch writes (`S-05`).
    pub type KvPair = (Bytes, Bytes);
    ```
    Geänderte Trait-Signaturen in `StorageEngine`:
    - `fn scan_prefix_tracked<'a>(&'a self, _tx_id: TxId, prefix: &'a [u8]) -> BoxFuture<'a, Result<Vec<KvPair>>>`
    - `fn put_batch<'a>(&'a self, tx_id: TxId, entries: &'a [KvPair]) -> BoxFuture<'a, Result<()>>` (Default-Impl ruft `self.put(tx_id, key.as_ref(), value.as_ref()).await?`)
    - `fn delete_prefix<'a>(&'a self, tx_id: TxId, prefix: &'a [u8]) -> BoxFuture<'a, Result<u64>>` (Default-Impl nutzt `.into_iter().map(|(k, _)| k.to_vec()).collect()`, bis `delete_many` / `LsmStorage` optimiert)
    - `fn scan_prefix<'a>(&'a self, prefix: &'a [u8]) -> BoxFuture<'a, Result<Vec<KvPair>>>`
    - `fn scan_prefix_bounded<'a>(&'a self, prefix: &'a [u8], limit: usize, cursor: Option<&'a [u8]>) -> BoxFuture<'a, Result<(Vec<KvPair>, Option<Bytes>)>>` (Default-Impl vergleicht `k.as_ref() <= cur_bytes`, `next_cursor = results.last().map(|(k, _)| k.clone())` als `O(1)` `Bytes`-Refcount-Klon!)
    - `fn scan_prefix_at<'a>(&'a self, _prefix: &'a [u8], _seq_no: u64) -> BoxFuture<'a, Result<Vec<KvPair>>>`
    - `fn scan<'a>(&'a self, start: std::ops::Bound<&'a [u8]>, end: std::ops::Bound<&'a [u8]>, limit: Option<usize>) -> BoxFuture<'a, Result<Vec<KvPair>>>`
    - `fn scan_bounded<'a>(&'a self, _start: std::ops::Bound<&'a [u8]>, _end: std::ops::Bound<&'a [u8]>, _limit: usize, _cursor: Option<&'a [u8]>) -> BoxFuture<'a, Result<(Vec<KvPair>, Option<Bytes>)>>`
    - `prelude` re-exportiert `KvPair`, `StorageEngine`, `StorageStats`, `MAX_SCAN_MERGE_ACCUMULATOR`.
  - `src/checkpoint.rs:46-52`: Docstring von `CheckpointCoordinator::drop_named_checkpoint` auf idempotentes `Ok(())` bei nicht vorhandenem Checkpoint korrigieren.
  - `src/conformance.rs:158`: `put_batch` auf `&[(Bytes::copy_from_slice(key), Bytes::copy_from_slice(val))]` anpassen.
  - `src/contract_tests.rs:201-206`: `batch` in `verify_storage_engine_contract` auf `Bytes::from_static(...)`-`KvPair`s umstellen.
- **Edge-Cases:** Alle `BoxFuture`-Lifetimes (`'a`) bleiben exakt erhalten (`dyn`-Safety in `mod dyn_safety` unverändert). `#[allow(clippy::type_complexity)]` kann für `Vec<KvPair>` entfallen oder sauber beibehalten werden.
- **Anti-Patterns:** Verstecktes `.to_vec()` in Default-Impls von `scan_prefix_bounded` (`next_cursor` klont `Bytes` per Refcount, nicht via `Vec`).
- **Abnahme-Gate:** `./scripts/verify.sh --workspace` (koordiniert im selben `F3.2`-PR mit `contextra-store`, `contextra-mvcc`, `contextra-engine`, `contextra-testkit`).

---

### `WP-06` — `StorageEngine::multi_get_at` (additiv) (`F3.2`, `D-42`, `D-44`, Erratum `E-43`)
- **Zweck:** Genau-1×-Hydration der Top-k in **einem** Storage-Aufruf statt k Async-Hops.
- **Signatur (additiv, mit Default-Implementierung — kein Bruch für bestehende Implementierer):**
  ```rust
  fn multi_get_at<'a>(&'a self, keys: &'a [&'a [u8]], seq: u64)
      -> BoxFuture<'a, Result<Vec<Option<Bytes>>>>; // Default: sequenziell über get_at_seq
  ```
  Ergebnis in **Eingabereihenfolge**; Duplikate erlaubt; `seq`-Semantik identisch zu `get_at_seq` (nie `u64::MAX` im Query-Pfad).
- **Gate:** Konformitätstest in `contextra-testkit` (Default- vs. optimierte Implementierung liefern identische Ergebnisse unter Mutation); `./scripts/verify.sh --workspace` (Ring-0-Port).

## §6 Crate-Abnahmekriterien (DoD)

- [ ] `cargo fmt -p contextra-ports -- --check` und `cargo clippy -p contextra-ports --all-targets -- -D warnings` grün (`0` Warnungen, `0` produktive Panics).
- [ ] `cargo test -p contextra-ports --locked` und `cargo test -p contextra-ports --features contract-tests --locked` sowie `--features stage2` vollständig grün.
- [ ] Keine `tokio`-Abhängigkeit in `[dependencies]` (Ring 0), `#![forbid(unsafe_code)]` aktiv, `mod dyn_safety` grün.
- [ ] `license.rs`, `plugin.rs`, `ledger.rs` sowie deprecated `Purger`/`PurgeStats`/`ScanTarget` und `SealReceipt.ledger_index` entfernt; `ErasureKernel`, `ErasureLayer`, `ReadGate`, `LayerScanner` (`ResolvedScope`) und `VectorDeleteMode` erhalten (`D-31`, `D-34` Rev. 6).
- [ ] `StorageEngine` nutzt `KvPair = (Bytes, Bytes)` und `Option<Bytes>`-Cursor (`S-05`); `Vfs::sync_dir` spezifiziert `DirSyncUnavailable` (`R-4`).
- [ ] `./scripts/verify.sh --workspace` nach jedem Cross-Crate-Breaking-WP (`WP-02`, `WP-03`, `WP-05`) grün (`AGENTS.md` §5).
- [ ] `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md` synchron (`crates/contextra-ports/AGENTS.md` §3).

---

## Nachtrag Rev. 9 (2026-12-03) — Ist-Abgleich und neue Befunde

> Basis: HEAD 7cf9fa82f + uncommitteter Arbeitsbaum. Messwerte aus `evidence/bench-20261202T011303Z-b792f7f32` stammen vom älteren HEAD `b792f7f32` und sind vor einer Optimierung neu zu messen. Befunde unten sind **aus dem Code gelesen**, nicht per Test belegt; jeder beginnt mit dem roten Test. Bei Widerspruch zu den Abschnitten oben gilt für den Ist-Stand dieser Nachtrag, für Normen `docs/SPEC.md`.

### Messlage

- Kein eigener Bench; Miri/Loom nicht anwendbar.
- Umfang: ≈3 151 Zeilen; eine Testdatei.
- Clippy 1.89.0 (2026-12-03, `--all-targets -D warnings`): keine Fehler gemeldet.
- Tests und Zeilenabdeckung am aktuellen Stand: **offen** (Messlauf bei Redaktionsschluss nicht beendet).

### Neue Befunde

- Stichprobe per Muster-Suche ergab keinen neuen Befund. Das ist kein Fehlerfreiheitsnachweis; es fand kein vollständiges Code-Review statt.

### Testabdeckung

- Konformitätssuite gegen jede Implementierung je Capability, inklusive `capability_unsupported`-Defaults.

### Testergebnisse 2026-12-03 (Nachtrag)

- Lauf 2026-12-03: ohne Befund. Abdeckung Zeilen 69,1 %.
