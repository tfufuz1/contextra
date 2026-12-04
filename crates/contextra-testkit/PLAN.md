# `contextra-testkit` — Implementierungs- & Optimierungsspezifikation (`PLAN.md`)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **HEAD:** `b792f7f32` (Detail-Analyse `7c4f50b80`) · **Ring / Klasse:** Tooling / `T` (`#![forbid(unsafe_code)]`)
> **Normative Rangfolge (`docs/SPEC.md` §2):**
> 1. [`docs/SPEC.md`](../../docs/SPEC.md) (MSA v3.2 – Final, Basis `7e17f1b58` inkl. Erratum `E-34`: §3.1, §3.2, §4 `R-1`/`R-3`/`R-9`, §5, §6.4 `S-05`, §8.3, §9)
> 2. [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) (Rev. 6, `D-01`..`D-37`, insb. `D-27`, `D-29`, `D-34`)
> 3. [`capabilities.toml`](../../capabilities.toml) (`may_depend_on = ['contextra-ports', 'contextra-types']`, `unsafe_island = false`, `test = "cargo test -p contextra-testkit --locked"`)
> 4. Aktueller Code in `crates/contextra-testkit/` am `HEAD b792f7f32`
> 5. **Zerlegte Befund- & Stabilisierungsquellen (Rang 5, bei Widerspruch gewinnt `docs/SPEC.md` MSA v3.2):** [`docs/contextra-fehlerinventar-und-implementierungsspezifikation.md`](../../docs/contextra-fehlerinventar-und-implementierungsspezifikation.md) (`G-02`, `M-08`), [`docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md`](../../docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md) (`G-02`, `P-08`, `WP-P0-2`, `WP-11`), [`SPEC.md`](./SPEC.md), [`API.md`](./API.md), [`STATUS.md`](./STATUS.md)

---

### Quellen- & Befund-Traceability (`SPEC.md` · `Fehlerinventar` · `Audit-Plan`)
| Quelle & ID | Befund / Vorgabe für `contextra-testkit` | Ziel-WP | `TASKS.md` |
| --- | --- | --- | --- |
| Fehlerinventar `G-02` · Audit `WP-P0-2` · `SPEC` §4 `R-3` | **5 Clippy-Fehler** (`canary.rs:250`, `fault_vfs.rs:253`, `bench_support.rs:18,48,87`) beheben, um Workspace-Clippy für `contextra-store` zu entblocken | `WP-TK-01` | `F1.1` |
| Fehlerinventar `M-08` · Audit `P-08`, `WP-11` · `SPEC` §0, §5 `E-34` | Toter Verweis `13-contextra-testkit.md` (`tests/invariant_coverage.rs`) entfernen; `CrashVfs` entkoppeln; `erasure_layer`/`erasure_mocks` auf `ResolvedScope` umstellen (Löschkern-Testmodule erhalten) | `WP-TK-02` | `F1.2` |
| `SPEC` §6.4 `S-05` | `InMemoryStorageEngine` & `conformance::storage` auf `KvPair = (Bytes, Bytes)` und `(Vec<KvPair>, Option<Bytes>)` umstellen | `WP-TK-03` | `F3.2` |
| `SPEC` §4 `R-9` | `TestMetricsSink` auf `parking_lot::Mutex`, `--no-default-features`-Build & Binary-Check (`7 ≤ 8`) | `WP-TK-04` | `F0.5`/`F3.2` |

---

## 1. Baseline & Evidenz (`HEAD b792f7f32`, Detail-Analyse `7c4f50b80`)

| Messgröße / Befund | Verifizierter IST-Stand am `HEAD 7c4f50b80` | Beleg (`Datei:Zeile` / Quelle) |
|---|---|---|
| **Code-Umfang** | 27 Dateien in `src/` (inkl. `src/conformance/`), 8 Integrationstests in `tests/`, 1 Bench (`benches/testkit_bench.rs`), 1 Beispiel (`examples/standalone_testkit.rs`), gesamt 11.230 LOC | `crates/contextra-testkit/` |
| **Feature-Flags** | `default = ["testkit", "erasure-conformance"]`; `pub mod crash_vfs` steht fälschlich hinter `#[cfg(feature = "erasure-conformance")]` | `Cargo.toml:15-18`, `src/lib.rs:45-46` |
| **P0 Clippy-Blocker (`G-02`)** | **5 Fehler** stoppen workspace-weites `cargo clippy` vor `contextra-store`: `manual_contains` (`canary.rs:250`), `nonminimal_bool` (`fault_vfs.rs:253`), 3× `disallowed_methods` aus `clippy.toml` (`bench_support.rs:18,48,87`) | `src/canary.rs:250`, `src/fault_vfs.rs:253`, `src/bench_support.rs:18,48,87`, `clippy.toml:21-42` |
| **P0 Test-Blocker (`E-DOC-04`)** | `tests/invariant_coverage.rs` prüft statisch eine nicht existierende Legacy-Spezifikationsdatei (`13-contextra-testkit.md`) und referenziert veraltete `PENDING`-IDs | `tests/invariant_coverage.rs:18,21-35,119-168` |
| **Löschkern vs. Altlasten (`E-34` / `D-34` Rev. 6)** | `erasure_model.rs`, `erasure_mocks.rs`, `canary.rs`, `gates.rs`, `conformance/erasure_layer.rs` und `tests/loom_erasure.rs` bleiben für den schlanken Löschkern erhalten. Noch vorhandene Compliance-Altlasten: `ScanTarget::new` / `scanner().scan(...)` in `erasure_layer.rs:278-283`, `ledger_index: None` in `erasure_mocks.rs:554,630`, Kommentar `CheckpointTaintPolicy::Drop` in `erasure_model.rs:291`, `.ledger`/Ledger-Hinweis in `canary.rs:63,110` | `src/conformance/erasure_layer.rs:275-284`, `src/erasure_mocks.rs:554,630`, `src/erasure_model.rs:291`, `src/canary.rs:63,110` |
| **`ReferenceModel::erase_key`** | Aktiv genutzt von `ErasureModel::erase` (`self.kv.erase_key(key)`) zur Modellierung physischer Bereinigung — **kein** toter Compliance-Rest | `src/reference_model.rs:245-250`, `src/erasure_model.rs:326` |
| **`StorageEngine`-Port (`S-05`)** | `InMemoryStorageEngine` und `conformance/storage.rs` nutzen noch `Vec<(Vec<u8>, Vec<u8>)>` und erben `scan_bounded` → `CapabilityUnsupported` statt `KvPair = (Bytes, Bytes)` und `(Vec<KvPair>, Option<Bytes>)` | `src/in_memory_store.rs:47,261-336`, `src/conformance/storage.rs:155-212,290-294` |
| **Lock-Hygiene** | 7 Module nutzen `parking_lot::{Mutex, RwLock}`; einzig `TestMetricsSink` nutzt `std::sync::Mutex` mit `unwrap_or_else(\|e\| e.into_inner())` | `src/mocks.rs:138-218` |
| **Test-Binary-Anzahl (`R-9`)** | 8 Dateien unter `tests/` (`canary`, `conformance_selftest`, `crash_vfs`, `erasure_model`, `in_memory_doubles`, `invariant_coverage`, `layer_conformance_selftest`, `loom_erasure`); nach Entfernung von `invariant_coverage.rs` verbleiben 7 Dateien (davon 1× `#[cfg(loom)]`, 6 aktive Default-Binaries ≤ Limit 4–8) | `crates/contextra-testkit/tests/` |
| **Workspace-Konsumenten** | `[dev-dependencies]` in `contextra`, `contextra-checkpoint`, `contextra-crypto` (`F1.1` bereinigt `mint_witness_for_tests`-Altcaller), `contextra-db` (`F3.1/F3.3` aufgelöst), `contextra-durable-fs` (`F1.1` entfernt), `contextra-engine`, `contextra-mvcc`, `contextra-store`, `contextra-sys` (`benches/sys_bench.rs` nutzt `require_real_fsync`) | Root-`Cargo.toml`, `crates/*/Cargo.toml`, `src/lib.rs:30-31` |

---

## 2. Schwachstellen- & Optimierungsmatrix

| ID | Komponente (`Datei:Zeile`) | IST-Schwachstelle | Konkrete Maßnahme & Trade-off | Prio | Norm-Ref | WP |
|---|---|---|---|---|---|---|
| **TK-F01** | `src/canary.rs:250`, `src/fault_vfs.rs:253`, `src/bench_support.rs:18,48,87` | **5 Clippy-Fehler (`G-02`):** `manual_contains`, `nonminimal_bool`, 3× `disallowed_methods` (`std::env::var`, `std::env::var_os`, `Instant::now` gegen `clippy.toml`). | Idiomatisches `.contains(...)` und `!exists && !options.create && !options.create_new`; in `bench_support.rs` gezieltes `#[allow(clippy::disallowed_methods)]` mit Begründung für Host-Fsync-Hardware-Preflight (`DEC-TK-03`) ohne Abschwächung von `clippy.toml`. | **P0** | `docs/SPEC.md` §4 `R-3`, §8.3; `G-02` | `WP-TK-01` |
| **TK-F02** | `tests/invariant_coverage.rs:18`, `src/lib.rs:45-46`, `Cargo.toml:16-18` | **Test-Bruch (`E-DOC-04`) & fehlgekoppeltes Feature-Gate:** `invariant_coverage.rs` referenziert fehlende `13-contextra-testkit.md`; `pub mod crash_vfs` ist an `erasure-conformance` gekoppelt. | `tests/invariant_coverage.rs` löschen; `pub mod crash_vfs` dauerhaft ohne `#[cfg(feature = "erasure-conformance")]` exportieren; `lib.rs`-Doc-Kommentar (`contextra-db` raus) bereinigen. | **P0** | `docs/SPEC.md` §3.1, §3.2 Nr. 2 (`D-34` Rev. 6, `E-34`) | `WP-TK-02` |
| **TK-F03** | `src/conformance/erasure_layer.rs:275-284`, `src/erasure_mocks.rs:554,630`, `src/erasure_model.rs:291`, `src/canary.rs:63,110` | **Compliance-Restkopplung (`E-34`):** `erasure_layer.rs` ruft deprecated `ScanTarget::new` / `scanner().scan(...)` statt `ResolvedScope`; `erasure_mocks.rs` setzt `ledger_index: None`; Doku-Reste (`CheckpointTaintPolicy`, `.ledger`). | Synchron mit `contextra-ports`/`contextra-types` (`F1.2`) auf `ResolvedScope`-Scanner umstellen, `ledger_index` (sofern im Port entfernt) und veraltete Kommentare bereinigen. Löschkern-Testmodule (`erasure_model`, `erasure_mocks`, `canary`, `erasure_layer`, `loom_erasure`) **erhalten**; `ReferenceModel::erase_key` (`:245`) behalten. | **P0** | `docs/SPEC.md` §5, §9 `F1.2`, `D-34` Rev. 6 (`E-34`) | `WP-TK-02` |
| **TK-F04** | `src/in_memory_store.rs:47,261-336`, `src/conformance/storage.rs:155-212,286-362` | **Allokierende Scan-Signaturen (`S-05`):** `InMemoryStorageEngine` & `conformance::storage` liefern `Vec<(Vec<u8>, Vec<u8>)>` und implementieren `scan_prefix_bounded` / `scan_bounded` nicht direkt über `KvPair`. | Synchron mit `F3.2` auf `KvPair = (Bytes, Bytes)` und `(Vec<KvPair>, Option<Bytes>)` umstellen; `StoreDataMap` optional auf `(Bytes, u64)` heben für $O(1)$-Refcount-Clones; Cursor-Pagination-Checks ergänzen. | **P1** | `docs/SPEC.md` §6.5 `S-05`, §9 `F3.2` | `WP-TK-03` |
| **TK-F05** | `src/mocks.rs:138-218`, `Cargo.toml`, `tests/` | **Lock-Inkonsistenz & Hygiene:** `TestMetricsSink` nutzt `std::sync::Mutex` + `into_inner()` statt `parking_lot::Mutex`; `--no-default-features`-Kompilierbarkeit der `tests/` nach `CrashVfs`-Entkopplung absichern. | `TestMetricsSink::events` auf `parking_lot::Mutex` vereinheitlichen (API unverändert); Test-Binary-Budget (`R-9`: 7 Dateien ≤ 8) und `--no-default-features`-Build prüfen. | **P2** | `docs/SPEC.md` §4 `R-9`; `SPEC.md` §4 | `WP-TK-04` |

---

## 3. Kapselung & Invarianten

1. **Tooling-Isolation (`INV-EMBED-1`, `capabilities.toml`):**
   - `contextra-testkit` steht ausschließlich in `[dev-dependencies]` anderer Workspace-Crates, niemals in `[dependencies]`.
   - Erlaubte interne `[dependencies]`: `contextra-ports` (`features = ["testkit"]`) und `contextra-types`. Verboten sind Abhängigkeiten auf Ring 1–4 (`contextra-store`, `contextra-engine`, `contextra`, `contextra-checkpoint`, `contextra-sys`, `contextra-simd`, `contextra-crypto`).
   - `#![forbid(unsafe_code)]` (`src/lib.rs:38`) ist unverhandelbar.
2. **Zero-Panic & Determinismus (`R-1`, `R-3`, `clippy.toml`):**
   - Im Produktiv-/Bibliothekscode (`src/**`, außer `#[cfg(test)]`-Modulen und Test-Makro `assert_conformance!` in `src/conformance/macros.rs:19`) gilt striktes Verbot von `unwrap`, `expect`, `panic!`, Slice-Indexierung `[]`, `HashMap`/`HashSet`, OS-Systemzeit und ungeseedetem Zufall.
   - `CrashVfs` nutzt `XorShift` (`splitmix64`-Init), alle Doubles nutzen `BTreeMap`/`BTreeSet` und `ManualClock`.
   - **Kapselung der Host-I/O-Ausnahme (`DEC-TK-03`):** Ausschließlich `src/bench_support.rs` (`require_real_fsync`, `probe_directory`, `measure_fsync`) greift auf Host-Umgebungsvariablen (`CONTEXTRA_BENCH_ALLOW_FAST_FS`, `BENCH_DATA_DIR`) und `Instant::now()` zu, weil §8.3 reale Block-Dateisystem-Latenz prüft. Die `#[allow(clippy::disallowed_methods)]`-Attribute bleiben lokal auf diese Hilfsfunktionen beschränkt — keine Crate-weite Freigabe und keine Änderung an `clippy.toml`.
3. **Conformance-Vertrag (`DEC-TK-05`):**
   - Alle `conformance::run_*_suite`-Funktionen und `conformance::erasure_layer::{c1..c7, k1..k2}` liefern `ConformanceResult` (`Result<(), ConformanceFailure>`) und panicken selbst nicht; erst der Test-Caller wandelt Fehler über `assert_conformance!` / `assert_layer_conformance!` um.
4. **Lock-Ordnung & Async-Sicherheit:**
   - Alle In-Memory-Doubles (`in_memory_{store,vector,text,graph}.rs`), `FaultVfs`, `CrashVfs`, `gates.rs`, `erasure_mocks.rs` und nach `WP-TK-04` auch `TestMetricsSink` (`mocks.rs`) verwenden ausschließlich `parking_lot::{Mutex, RwLock}`.
   - `parking_lot`-Guards dürfen niemals über `.await`-Grenzen gehalten werden; in `InMemoryStorageEngine::commit` (`src/in_memory_store.rs:180-199`) bleibt die feste Reihenfolge `staged` entnehmen → `seq` atomar inkrementieren → `data` schreiben → `last_tx` aktualisieren gewahrt.
5. **Erhalt des schlanken Löschkerns (`D-34` Rev. 6, `E-34`):**
   - `erasure_model`, `erasure_mocks`, `canary`, `gates`, `conformance::erasure_layer`, `tests/loom_erasure.rs` und `ReferenceModel::erase_key` (`src/reference_model.rs:245`, genutzt von `src/erasure_model.rs:326`) bleiben erhalten.
   - `CrashVfs` ist ab `WP-TK-02` dauerhaft (unabhängig vom Feature `erasure-conformance`) verfügbar.

---

## 4. DAG & Cross-Crate-Schnittstellen

### 4.1 Azyklischer Abhängigkeitsgraph (WP-DAG)

```text
WP-TK-01 (F1.1 / G-02: 5 Clippy-Fixes: canary:250, fault_vfs:253, bench_support:18,48,87)
   ├──► WP-TK-02 (F1.2 / E-34: CrashVfs entkoppeln, -invariant_coverage.rs, ResolvedScope/Ledger-Alignment)
   │       └──► WP-TK-03 (F3.2 / S-05: InMemoryStorageEngine + conformance/storage auf KvPair = (Bytes, Bytes))
   └──► WP-TK-04 (Hygiene / R-9: TestMetricsSink -> parking_lot::Mutex, --no-default-features & Binary-Check)
```

### 4.2 Disjunkte Datei-Ownership pro WP

| WP | Globale Phase | Create | Modify | Delete | Depends on |
|---|---|---|---|---|---|
| **`WP-TK-01`** | `F1.1` (`G-02`) | – | `src/canary.rs` (`:250`), `src/fault_vfs.rs` (`:253`), `src/bench_support.rs` (`:18,48,87`) | – | – |
| **`WP-TK-02`** | `F1.2` (`E-34`) | – | `Cargo.toml`, `src/lib.rs`, `src/conformance/erasure_layer.rs`, `src/erasure_mocks.rs`, `src/erasure_model.rs`, `src/canary.rs` (`:63,110`) | `tests/invariant_coverage.rs` | `WP-TK-01`, `contextra-ports`/`types` (`F1.2`) |
| **`WP-TK-03`** | `F3.2` (`S-05`) | – | `src/in_memory_store.rs`, `src/conformance/storage.rs` | – | `WP-TK-02`, `contextra-ports` (`F3.2`) |
| **`WP-TK-04`** | Hygiene (`R-9`) | – | `src/mocks.rs` (`:138-218`), ggf. `Cargo.toml` (`[[test]]` `required-features`, falls `--no-default-features` nötig) | – | `WP-TK-01` (`WP-TK-02` falls `Cargo.toml`) |

*(Hinweis: `WP-TK-01` und `WP-TK-02` bearbeiten `src/canary.rs` strikt sequentiell; `WP-TK-03` berührt ausschließlich Storage-Dateien; `WP-TK-04` berührt `src/mocks.rs` disjunkt zu `WP-TK-03`.)*

### 4.3 Cross-Crate-Schnittstellen

| Partner-Crate | Kopplungspunkt | Koordination / Phase |
|---|---|---|
| **`contextra-ports`** | `StorageEngine` (`KvPair = (Bytes, Bytes)`, `scan_prefix_bounded`, `scan_bounded`, `put_batch`), `LayerScanner` (`ResolvedScope` statt `ScanTarget`), `SealReceipt` (`ledger_index` entfernt), `Clock`, `Rng`, `Vfs`, `VectorIndex`, `TextIndex`, `GraphIndex`, `EmbeddingProvider`, `MetricsSink` | `F1.2` (`WP-TK-02`), `F3.2` (`WP-TK-03`) |
| **`contextra-types`** | `ErasureStatus` (`ledger_index` entfernt), `ErasureProfile`/`CheckpointTaintPolicy` entfernt (`D-34` Rev. 6), `ContextraError`, `DocId`, `TxId`, `TenantId`, `Cursor` | `F1.2` (`WP-TK-02`) |
| **`contextra-crypto`** | Nutzt `mint_witness_for_tests` noch in 3 Compliance-Tests (`audit_chain_tests.rs:225`, `campaign_j26_hypotheses.rs:826`, `deletion_proof_signature_version_serde.rs:155`), die in `F1.1` (`D-29`) entfallen | `F1.1` (in `contextra-crypto`) |
| **`contextra-store` / `contextra-checkpoint` / `contextra-engine` / `contextra`** | Konsumieren `CrashVfs`, `FaultVfs`, `ManualClock`, `InMemoryStorageEngine`, `conformance::*`, `canary::*`, `erasure_mocks::*`; `benches/{sys_bench,lsm_commit_probe_bench,redb_comparative_bench}.rs` rufen `bench_support::require_real_fsync()` auf | `F1.2`, `F1.4`, `F3.2` |

---

## 5. Detail-Arbeitspakete (`WP-TK-01` .. `WP-TK-04`)

### `WP-TK-01` — 5 Clippy-Fehler beheben (`F1.1` / `G-02`)

1. **Ziel:** Wiederherstellung einer warnungsfreien `cargo clippy`-Kompilierung von `contextra-testkit`, sodass das workspace-weite Clippy-Gate in `F1.1` nicht mehr vor `contextra-store` abbricht (`G-02`).
2. **Exakter Scope:**
   - **Modify:**
     - `crates/contextra-testkit/src/canary.rs:250` (`canary_scan`)
     - `crates/contextra-testkit/src/fault_vfs.rs:253` (`impl Vfs for FaultVfs::open`)
     - `crates/contextra-testkit/src/bench_support.rs:18,48,87` (`require_real_fsync`, `probe_directory`, `measure_fsync`)
   - **Out-of-Scope:** Öffentliche API-Signaturen, `clippy.toml`, `CrashVfs`-Feature-Gate (`WP-TK-02`), `InMemoryStorageEngine` (`WP-TK-03`).
3. **Abhängigkeiten:** `Depends on: –` · `Unblocks: WP-TK-02, WP-TK-04, F1.1 Workspace-Clippy`.
4. **Implementierungsschritte (exakte Stellen):**
   1. `src/canary.rs:250`: `.filter(|encoded| !originals.iter().any(|needle| *needle == encoded.as_slice()))` ersetzen durch `.filter(|encoded| !originals.contains(&encoded.as_slice()))` (`clippy::manual_contains`).
   2. `src/fault_vfs.rs:253`: `if !exists && !(options.create || options.create_new)` ersetzen durch `if !exists && !options.create && !options.create_new` (`clippy::nonminimal_bool`).
   3. `src/bench_support.rs:18,48,87`: Die drei Host-I/O-Preflight-Stellen (`std::env::var("CONTEXTRA_BENCH_ALLOW_FAST_FS")`, `std::env::var_os("BENCH_DATA_DIR")`, `Instant::now()`) lokal mit `#[allow(clippy::disallowed_methods)]` + kurzem `// JUSTIFICATION:`-Kommentar (`DEC-TK-03`, `docs/SPEC.md` §10.2: reale Host-Fsync-Latenz-/Dateisystem-Prüfung vor Durability-Benchmarks) versehen.
5. **Tests & Verifikations-Gate:**
   - Bestehende Unit- & Integrationstests: `canary` (`tests/canary.rs`), `fault_vfs` (`src/fault_vfs.rs:429+`), `bench_support::tests` (`src/bench_support.rs:101-117`).
   - Gate:
     - `cargo fmt --all --check`
     - `cargo clippy -p contextra-testkit --all-targets -- -D warnings` (Exit 0, 0 Warnungen)
     - `cargo test -p contextra-testkit --lib --locked`

---

### `WP-TK-02` — `CrashVfs` entkoppeln, `invariant_coverage.rs` entfernen & Löschkern-Doubles angleichen (`F1.2` / `E-34`)

1. **Ziel:** Umsetzung von `D-34` Rev. 6 / Erratum `E-34` (`DEC-TK-02`): `CrashVfs` dauerhaft ohne `erasure-conformance`-Feature-Gate bereitstellen, den gebrochenen Compliance-Dummy-Test `tests/invariant_coverage.rs` (`E-DOC-04`) entfernen und die erhaltenen Löschkern-Testmodule (`erasure_model`, `erasure_mocks`, `canary`, `conformance::erasure_layer`, `loom_erasure`) an die entschlackten `ResolvedScope`-Ports anpassen.
2. **Exakter Scope:**
   - **Modify:**
     - `crates/contextra-testkit/Cargo.toml:16-18` (Feature `erasure-conformance` bleibt für Löschkern-Testmodule; `crash_vfs` nicht mehr daran gekoppelt)
     - `crates/contextra-testkit/src/lib.rs:25-31,44-46,151-166`:
       - `#[cfg(feature = "erasure-conformance")]` über `pub mod crash_vfs;` (`:45-46`) entfernen.
       - Modul-Doc (`:25-31`) aktualisieren (`crash_vfs` aus der `erasure-conformance`-Zeile herausnehmen; gelöschte Crates `contextra-db` / `contextra-durable-fs` nicht mehr als Konsumenten aufführen).
       - `mint_witness_for_tests` (`:151-166`) behalten, solange `tests/layer_conformance_selftest.rs:94,158` ihn verwendet (bzw. an aktualisierte `LayerWitness`-Signatur anpassen).
     - `crates/contextra-testkit/src/conformance/erasure_layer.rs:275-284`: `Harness::witness` von deprecated `ScanTarget::new` + `scanner().scan(...)` auf die in `contextra-ports` (`F1.2`) bereinigte `LayerScanner`-Schnittstelle (`ResolvedScope` / `scan_scope`) umstellen; `#[allow(deprecated)]` (`:278`) entfernen.
     - `crates/contextra-testkit/src/erasure_mocks.rs:554,630`: `ledger_index: None` aus `SealReceipt` (`:554`) und `ErasureStatus` (`:630`) entfernen, sobald `contextra-ports`/`contextra-types` `ledger_index` in `F1.2` streichen; `LayerScanner`-Impl (`:904-933`) an Port-Signatur anpassen.
     - `crates/contextra-testkit/src/erasure_model.rs:291`: Veralteten Doc-Verweis auf `CheckpointTaintPolicy::Drop` bereinigen (Logik bleibt identisch).
     - `crates/contextra-testkit/src/canary.rs:63,110`: Kommentar `nur externe Ledger-Anker` (`:63`) und `|| name.ends_with(".ledger")` (`:110`) prüfen/bereinigen (`StoreLedger` entfällt in `F1.2`).
   - **Keep:** `src/erasure_model.rs`, `src/erasure_mocks.rs`, `src/canary.rs`, `src/gates.rs`, `src/conformance/erasure_layer.rs`, `src/reference_model.rs:245` (`erase_key`, aktiv genutzt in `src/erasure_model.rs:326`), `tests/loom_erasure.rs`, `tests/layer_conformance_selftest.rs`.
   - **Delete:** `crates/contextra-testkit/tests/invariant_coverage.rs` (`E-DOC-04` an `:18`).
   - **Out-of-Scope:** `CrashVfs`-Semantik (`src/crash_vfs.rs`), `InMemoryStorageEngine` (`WP-TK-03`), `TestMetricsSink` (`WP-TK-04`).
3. **Abhängigkeiten:** `Depends on: WP-TK-01`, `contextra-ports`/`contextra-types` (`F1.2`-Port-Entschlackung) · `Unblocks: WP-TK-03, F1.2 Workspace-Testlauf`.
4. **Implementierungsschritte:**
   1. `tests/invariant_coverage.rs` entfernen (`git rm`).
   2. `#[cfg(feature = "erasure-conformance")]` von `pub mod crash_vfs;` in `src/lib.rs:45` entfernen und Crate-Doc (`:25-31`) aktualisieren.
   3. `erasure_layer.rs:275-284`, `erasure_mocks.rs:554,630,904-933`, `erasure_model.rs:291` und `canary.rs:63,110` an die bereinigten `contextra-ports`/`contextra-types`-Typen anpassen.
   4. `API.md` / `SPEC.md` (falls im Code-PR Signaturen angepasst wurden) synchron prüfen.
5. **Tests & Verifikations-Gate:**
   - Tests: `tests/crash_vfs.rs`, `tests/layer_conformance_selftest.rs`, `tests/erasure_model.rs`, `tests/canary.rs`, `tests/conformance_selftest.rs`, `tests/in_memory_doubles.rs` sowie Loom-Check `RUSTFLAGS="--cfg loom" cargo test -p contextra-testkit --test loom_erasure --release`.
   - Gate:
     - `./scripts/verify.sh -p contextra-testkit --nextest`
     - `cargo test -p contextra-testkit --no-default-features --lib --locked` (`CrashVfs` kompilierbar ohne `erasure-conformance`)
     - `cargo clippy -p contextra-testkit --all-targets -- -D warnings`

---

### `WP-TK-03` — `InMemoryStorageEngine` & `conformance::storage` auf `KvPair = (Bytes, Bytes)` migrieren (`F3.2` / `S-05`)

1. **Ziel:** Synchronisierung des Referenz-Doubles und der Vertragssuite mit der Zero-Copy-`StorageEngine`-Schnittstelle (`docs/SPEC.md` §6.5 `S-05`, `DEC-TK-04`).
2. **Exakter Scope:**
   - **Modify:**
     - `crates/contextra-testkit/src/in_memory_store.rs`:
       - `StoreDataMap` (`:47`) und `StagedOp::Put` (`:41`) optional auf `Bytes` umstellen (`BTreeMap<Vec<u8>, (Bytes, u64)>` bzw. `Put(Bytes)`), sodass `get` (`:97`), `get_at_seq` (`:107`) und alle `scan*`-Methoden per $O(1)$-`Bytes::clone()` arbeiten.
       - `scan_prefix` (`:261-277`), `scan_prefix_at` (`:280-299`), `scan` (`:302-336`) auf `BoxFuture<'a, Result<Vec<KvPair>>>` umstellen.
       - `scan_prefix_tracked` und `put_batch` (`entries: &'a [KvPair]`) überschreiben/anpassen (inkl. `Put`-Staging).
       - `scan_prefix_bounded` und `scan_bounded` explizit implementieren mit Rückgabe `BoxFuture<'a, Result<(Vec<KvPair>, Option<Bytes>)>>` (aktuell fällt `scan_bounded` auf `CapabilityUnsupported` im Port zurück).
       - Unit-Tests (`:346-408`) anpassen und um `scan_prefix_bounded` / `scan_bounded` + `put_batch` erweitern.
     - `crates/contextra-testkit/src/conformance/storage.rs`:
       - `Test 3` (`:172-177`), `Test 4` (`:205-206`), `Test 7` (`:290-294`) auf `KvPair = (Bytes, Bytes)` umstellen (`Bytes::from_static(...)`, `.as_ref()`).
       - **Neuer Testfall (Test 9):** Cursor-Pagination & `limit`-Vertrag für `scan_prefix_bounded` (und dokumentierter Support-/Pagination-Check für `scan_bounded` inkl. `limit == 0` / leerem Rest-Cursor `None`).
   - **Out-of-Scope:** `in_memory_{vector,text,graph}.rs`, `FaultVfs`, `CrashVfs`, `ReferenceModel`.
3. **Abhängigkeiten:** `Depends on: WP-TK-02`, Port-Signatur-Update in `contextra-ports` (`F3.2`) · `Unblocks: contextra-store` / `contextra-mvcc` `F3.2`-Tests.
4. **Implementierungsschritte:**
   1. `contextra_ports::KvPair` in `in_memory_store.rs` und `conformance/storage.rs` importieren.
   2. `scan`, `scan_prefix`, `scan_prefix_at`, `scan_prefix_tracked`, `scan_prefix_bounded`, `scan_bounded`, `put_batch` in `InMemoryStorageEngine` implementieren.
   3. `conformance::storage::run_storage_engine_suite` anpassen und Bounded-Pagination-Vertrag prüfen (`tests/conformance_selftest.rs` Mutant-Check grün halten!).
5. **Tests & Verifikations-Gate:**
   - Tests: `in_memory_store::tests`, `tests/in_memory_doubles.rs`, `tests/conformance_selftest.rs`.
   - Gate:
     - `./scripts/verify.sh -p contextra-testkit --nextest`
     - `cargo test -p contextra-testkit --test conformance_selftest --locked`
     - `cargo clippy -p contextra-testkit --all-targets -- -D warnings`

---

### `WP-TK-04` — Lock- & Test-Binary-Hygiene (`mocks.rs`, `R-9`)

1. **Ziel:** Einheitliche Nutzung von `parking_lot::Mutex` im gesamten Crate und Absicherung des schlanken Test-Binary-/Feature-Layouts (`R-9`).
2. **Exakter Scope:**
   - **Modify:**
     - `crates/contextra-testkit/src/mocks.rs:138-218`: `std::sync::Mutex` in `TestMetricsSink::events` durch `parking_lot::Mutex` ersetzen; die 5 `.unwrap_or_else(|e| e.into_inner())`-Aufrufe (`:155,164,179,195,211`) und den Poison-Kommentar (`:151`) entfernen.
     - `crates/contextra-testkit/Cargo.toml` (nur falls erforderlich): Sicherstellen, dass `tests/canary.rs`, `tests/erasure_model.rs` und `tests/layer_conformance_selftest.rs` sauber via `required-features = ["erasure-conformance"]` deklariert sind, falls `--no-default-features --all-targets` in CI geprüft wird.
   - **Out-of-Scope:** Öffentliche Signaturen von `TestMetricsSink` und `MockEmbedder`.
3. **Abhängigkeiten:** `Depends on: WP-TK-01` (und `WP-TK-02`, sofern `Cargo.toml` berührt wird) · `Unblocks: –`.
4. **Implementierungsschritte:**
   1. `use parking_lot::Mutex;` in `src/mocks.rs` ergänzen, `events: std::sync::Arc<Mutex<Vec<MetricEvent>>>` umstellen und Guard-Zugriffe vereinfachen.
   2. Test-Binary-Anzahl unter `tests/` gegen `R-9` prüfen (nach `WP-TK-02`: 7 Dateien inkl. `loom_erasure.rs`, 6 aktive Default-Binaries ≤ 8).
   3. Kompilierung mit `--no-default-features --all-targets` sowie `--all-features --all-targets` verifizieren.
5. **Tests & Verifikations-Gate:**
   - Tests: `mocks::tests::test_test_metrics_sink`, `tests/conformance_selftest.rs`.
   - Gate:
     - `cargo clippy -p contextra-testkit --all-targets -- -D warnings`
     - `cargo test -p contextra-testkit --no-default-features --all-targets --locked`
     - `./scripts/verify.sh -p contextra-testkit --nextest`

---

## 6. Definition of Done (DoD)

Ein Arbeitspaket an `crates/contextra-testkit` gilt erst als abgeschlossen, wenn alle folgenden Punkte nachweislich erfüllt sind:
1. `cargo fmt --all --check` liefert Exit-Code `0`.
2. `cargo clippy -p contextra-testkit --all-targets -- -D warnings` liefert Exit-Code `0` (0 Warnungen, 0 neue `#[allow(clippy::...)]` außerhalb der dokumentierten Ausnahme `bench_support.rs` und Test-Code).
3. `./scripts/verify.sh -p contextra-testkit --nextest` (inkl. `conformance_selftest`, `layer_conformance_selftest`, `crash_vfs`, `canary`, `erasure_model`, `in_memory_doubles`) sowie bei Port-Änderungen (`WP-TK-02`, `WP-TK-03`) die gekoppelten Crates im Workspace bestehen vollständig.
4. `cargo test -p contextra-testkit --no-default-features --lib --locked` belegt, dass `CrashVfs` unabhängig von `erasure-conformance` kompiliert und funktioniert.
5. `#![forbid(unsafe_code)]` und `INV-EMBED-1` (`contextra-testkit` nur in `[dev-dependencies]`, keine neuen Dependencies in `Cargo.toml`) bleiben gewahrt.
6. Bei Abschluss eines WP sind `crates/contextra-testkit/STATUS.md` (1:1 synchron), ggf. `API.md`/`SPEC.md` (Trigger-Matrix in `AGENTS.md` §3) sowie `TASKS.md` / `PROGRESS.log` aktualisiert.

---

## Nachtrag Rev. 9 (2026-12-03) — Ist-Abgleich und neue Befunde

> Basis: HEAD 7cf9fa82f + uncommitteter Arbeitsbaum. Messwerte aus `evidence/bench-20261202T011303Z-b792f7f32` stammen vom älteren HEAD `b792f7f32` und sind vor einer Optimierung neu zu messen. Befunde unten sind **aus dem Code gelesen**, nicht per Test belegt; jeder beginnt mit dem roten Test. Bei Widerspruch zu den Abschnitten oben gilt für den Ist-Stand dieser Nachtrag, für Normen `docs/SPEC.md`.

### Messlage

- `stress__testkit` ohne Testzählung; `loom__testkit` ist eine **Attrappe** (8 grüne Modelle ohne Produktionscode).
- Umfang: ≈6 447 Zeilen; `crash_vfs.rs` 1139, `erasure_mocks.rs` 1062; 62× `let _ =`.
- Clippy 1.89.0 (2026-12-03, `--all-targets -D warnings`): keine Fehler gemeldet.
- Tests und Zeilenabdeckung am aktuellen Stand: **offen** (Messlauf bei Redaktionsschluss nicht beendet).

### Neue Befunde

- Stichprobe per Muster-Suche ergab keinen neuen Befund. Das ist kein Fehlerfreiheitsnachweis; es fand kein vollständiges Code-Review statt.

### Testabdeckung

- Attrappen-Loom-Tests löschen oder an Produktionscode binden.

### Struktur und Altlasten

- `erasure_mocks.rs` mit `F1.2` verkleinern.

### Testergebnisse 2026-12-03 (Nachtrag)

- Lauf 2026-12-03: 1 rot (`erasure_model::system_matches_model`). Abdeckung Zeilen 78,0 %. Das rote Modell ist die Vergleichsbasis für den Löschkern; es ist daher vorrangig.
