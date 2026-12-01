# `contextra-testkit` — Disjunkte Implementierungs- & Optimierungsspezifikation (`PLAN.md`)

> Normative Basis: [`docs/SPEC.md`](../../docs/SPEC.md) (MSA v3.1, §3.2, §6.4, §9) · Stand: 2026-12-01

## 1. Schwachstellen- & Optimierungsmatrix

| Komponente | IST-Schwachstelle | Konkrete Maßnahme & Trade-off | Priorität |
| --- | --- | --- | --- |
| `tests/invariant_coverage.rs` & Erasure-Module | **Build-/Testbruch:** `invariant_coverage.rs` referenziert nicht existierende `docs/erasure/13-contextra-testkit.md` (`E-DOC-04`); 5 Erasure-Module + `erasure-conformance` widersprechen `D-34`. | Erasure-Module, `erasure-conformance` und `invariant_coverage.rs` gemäß `R0.3a` entfernen; `CrashVfs` behalten. Trade-off: Verlust alter Erasure-Harness-Tests (gewollt per `D-34`). | **P0** |
| `crash_vfs.rs` Feature-Gating | `crash_vfs` liegt hinter `#[cfg(feature = "erasure-conformance")]`, wird aber für Store/Checkpoint-Crash-Tests dauerhaft benötigt (`SPEC.md` §3.1). | `#[cfg(feature = "erasure-conformance")]` auf `pub mod crash_vfs` entfernen, bevor `erasure-conformance` gelöscht wird. | **P0** |
| `in_memory_store.rs` & `conformance/storage.rs` | Noch nicht auf `KvPair = (Bytes, Bytes)` und `(Vec<KvPair>, Option<Bytes>)` aus `SPEC.md` §6.4 (`S-05`) umgestellt. | Synchron mit `WP R2.1` (`ports`, `store`) auf `Bytes`-basierte `StorageEngine`-Signatur migrieren. | **P1** |
| `reference_model.rs` | `erase_key()` bleibt als Altlast aus der Erasure-Spezifikation im öffentlichen API. | In `R0.3a` prüfen: falls nur von entfernten Erasure-Tests genutzt, entfernen; sonst als `compact_remove_key` dokumentieren. | **P2** |
| `mocks.rs` (`TestMetricsSink`) | Nutzt `std::sync::Mutex` mit `unwrap_or_else(|e| e.into_inner())` statt `parking_lot::Mutex` (wie der Rest des Crates). | Optional auf `parking_lot::Mutex` umstellen (keine Poisoning-Sonderbehandlung nötig). | **P2** |

---

## 2. Disjunkte Arbeitspakete (`WP-TK-xx`)

### `WP-TK-01`: `CrashVfs` entkoppeln & Erasure-Altlasten zurückbauen (`WP R0.3a`)
1. **Ziel & Referenzierte `DEC-xx`:** Umsetzung von `D-34` (`DEC-TK-02`) — `contextra-testkit` von der entfernten Erasure-Saga bereinigen und `CrashVfs` als allgemeines Crash-Simulations-VFS erhalten.
2. **Exakter Scope:**
   - **Modify:** `crates/contextra-testkit/Cargo.toml` (`erasure-conformance` aus `[features]` und `default` entfernen), `crates/contextra-testkit/src/lib.rs` (`crash_vfs` ohne Feature-Gate; `gates`, `erasure_mocks`, `canary`, `erasure_model`, `mint_witness_for_tests` entfernen), `crates/contextra-testkit/src/conformance/mod.rs` (`erasure_layer` entfernen).
   - **Delete:** `crates/contextra-testkit/src/gates.rs`, `src/erasure_mocks.rs`, `src/canary.rs`, `src/erasure_model.rs`, `src/conformance/erasure_layer.rs`, `crates/contextra-testkit/tests/invariant_coverage.rs` (sowie ggf. `tests/loom_erasure.rs` falls rein erasure-bezogen).
   - **Out-of-Scope:** Änderungen an `CrashVfs`-Semantik, `FaultVfs`, `ManualClock` oder `InMemory*`.
3. **Abhängigkeiten:**
   - `Depends on`: Rückbau der `erasure`-Ports in `contextra-ports` (Teil von `WP R0.3a`).
   - `Unblocks`: `WP-TK-02`, grünes `cargo test -p contextra-testkit --locked` in CI.
4. **Implementierungsschritte:**
   1. Alle Workspace-Aufrufer von `erasure-conformance`, `erasure_mocks`, `gates`, `canary`, `erasure_model`, `mint_witness_for_tests` im Zuge von `R0.3a` entfernen.
   2. Feature-Gate auf `pub mod crash_vfs;` in `src/lib.rs` entfernen.
   3. Erasure-Dateien und `Cargo.toml`-Feature löschen.
   4. `ReferenceModel::erase_key` auf verbleibende Aufrufer prüfen; bei 0 Aufrufern entfernen.
5. **Verifikations-Gate:**
   - `cargo clippy -p contextra-testkit --all-targets -- -D warnings`
   - `cargo test -p contextra-testkit --locked` (0 Fehler, inkl. `conformance_selftest`).

### `WP-TK-02`: `StorageEngine`-Adapter & Conformance-Suite auf `KvPair = (Bytes, Bytes)` migrieren (`WP R2.1`)
1. **Ziel & Referenzierte `DEC-xx`:** `DEC-TK-04` (`docs/SPEC.md` §6.4 `S-05`).
2. **Exakter Scope:**
   - **Modify:** `crates/contextra-testkit/src/in_memory_store.rs`, `crates/contextra-testkit/src/conformance/storage.rs`.
   - **Out-of-Scope:** Alle anderen `in_memory_*`-Doubles und `FaultVfs`/`CrashVfs`.
3. **Abhängigkeiten:**
   - `Depends on`: `WP-TK-01`, Port-Signatur-Update in `contextra-ports` (`WP R2.1`).
   - `Unblocks`: `contextra-store` Zero-Copy-Scan-Tests (`WP R2.1`).
4. **Implementierungsschritte:**
   1. `InMemoryStorageEngine` (`scan`, `scan_prefix`, `scan_prefix_at`, `scan_prefix_tracked`, `scan_bounded`, `scan_prefix_bounded`, `put_batch`) auf `KvPair = (Bytes, Bytes)` umstellen.
   2. `conformance::storage` auf `KvPair` anpassen und Cursor-Pagination-Checks ergänzen.
5. **Verifikations-Gate:**
   - `cargo test -p contextra-testkit --locked`
   - `cargo test -p contextra-testkit --test conformance_selftest --locked`

### `WP-TK-03`: Hygiene — `TestMetricsSink` auf `parking_lot::Mutex` vereinheitlichen
1. **Ziel & Referenzierte `DEC-xx`:** Konsistentes Lock-Modell im Crate (`parking_lot` überall).
2. **Exakter Scope:**
   - **Modify:** `crates/contextra-testkit/src/mocks.rs` (`TestMetricsSink::events` auf `parking_lot::Mutex`).
   - **Out-of-Scope:** Öffentliche Signatur von `TestMetricsSink` und `MockEmbedder`.
3. **Abhängigkeiten:** `Depends on`: – · `Unblocks`: –
4. **Implementierungsschritte:** `std::sync::Mutex` durch `parking_lot::Mutex` ersetzen; `.unwrap_or_else(|e| e.into_inner())` entfernen.
5. **Verifikations-Gate:** `cargo test -p contextra-testkit --locked` & `cargo clippy -p contextra-testkit --all-targets -- -D warnings`.
