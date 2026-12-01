# `contextra-rank` — Disjunkte Implementierungs- & Optimierungsspezifikation (`PLAN.md`)

> Normative Basis: [`docs/SPEC.md`](../../docs/SPEC.md) (MSA v3.1, §3.2, §4, §7.2, §9) · Stand: 2026-12-01

## 1. Schwachstellen- & Optimierungsmatrix

| Komponente | IST-Schwachstelle | Konkrete Maßnahme & Trade-off | Priorität |
| --- | --- | --- | --- |
| Tote Module (`D-33`) | ~2.275 LOC ungenutzter Code (`dibud/`, `explain.rs`, `metrics.rs`, `fusion/global.rs`, `calibration/{conformal,platt}.rs`, `drift.rs`, `local_types.rs`) erhöht Wartungs- und Testlast. | Komplett entfernen in `WP R0.3b`; `local_types`-Typen direkt aus `contextra-types` (oder minimal in `fusion/types.rs`) beziehen. | **P0** |
| Integrationstest-Binaries (`R-9`) | > 5 separate Test-Binaries verlangsamen Link- und CI-Zeiten. | `autotests = false` in `Cargo.toml` + Konsolidierung auf ≤ 4–8 Test-Binaries (`WP R0.1`). | **P1** |
| RRF-Default-Gewichte (`§7.2`) | Bisherige Gleichgewichtung erlaubt mittelmäßigen BM25-Treffern, exakte Vektor-Rang-1-Treffer zu verdrängen. | Verbindliche Defaults `k_rrf = 60.0, w_vec = 1.0, w_text = 0.65, w_graph = 0.35` in `contextra-rank` / `contextra-engine` verankern (`WP R2.4`). | **P1** |
| `SystemClock` & `AHashMap` (`R-3`) | `calibration::isotonic::SystemClock` verstößt gegen `R-3` (OS-Zeit); `AHashMap` in `rrf.rs` erfordert explizites Re-Sorting. | `SystemClock` entfernen; `rrf_fuse` und `fusion` auf deterministische `BTreeMap` oder garantierte End-Sortierung prüfen. | **P1** |
| Doku-Reife-Widerspruch (`E-DOC-06`) | `src/lib.rs:5` nennt „Experimentell / Aktiv“, `capabilities.toml` nennt `stable`. | `src/lib.rs`-Docstring beim Rückbau in `R0.3b` an `capabilities.toml` (`stable`) angleichen. | **P2** |
| `fusion/types.rs:39` | Nutzt `ContextraError::InvalidInput(format!(...))` statt `ContextraError::invalid_input(...)`. | In `R1.1` / `R0.3b` auf `ContextraError::invalid_input(...)` umstellen (`Box<str>`-Kompatibilität `R-6`). | **P1** |

---

## 2. Disjunkte Arbeitspakete (`WP-RK-xx`)

### `WP-RK-01`: Test-Binaries konsolidieren (`WP R0.1`)
1. **Ziel & Referenzierte `DEC-xx`:** `DEC-RK-05` (`docs/SPEC.md` §4 R-9).
2. **Exakter Scope:**
   - **Modify:** `crates/contextra-rank/Cargo.toml` (`autotests = false`, `[[test]]`-Einträge auf ≤ 4–8 Gruppen-Binaries).
   - **Create/Modify:** `crates/contextra-rank/tests/` (Bündelung bestehender Testdateien in konsolidierte Suites).
   - **Out-of-Scope:** Produktionscode in `src/`.
3. **Abhängigkeiten:** `Depends on`: – · `Unblocks`: schnellere CI in `R0.1`.
4. **Implementierungsschritte:**
   1. Bestehende `tests/*.rs`-Dateien in thematische Gruppen (`fusion_tests.rs`, `calibration_tests.rs`, `property_tests.rs`) zusammenführen.
   2. `autotests = false` und `[[test]]`-Sektionen in `Cargo.toml` eintragen.
5. **Verifikations-Gate:** `cargo test -p contextra-rank --locked` (alle Tests grün, ≤ 8 Binaries).

### `WP-RK-02`: Rückbau toter Ranking-Module (`WP R0.3b`)
1. **Ziel & Referenzierte `DEC-xx`:** `DEC-RK-01`, `DEC-RK-03` (`D-33`).
2. **Exakter Scope:**
   - **Delete:** `src/dibud/`, `src/explain.rs`, `src/metrics.rs`, `src/fusion/global.rs`, `src/calibration/conformal.rs`, `src/calibration/platt.rs`, `src/drift.rs`, `src/local_types.rs` (sowie zugehörige Tests).
   - **Modify:** `crates/contextra-rank/Cargo.toml` (`dibud`-Feature entfernen), `src/lib.rs` (Modul- und Re-Export-Bereinigung, Docstring-Reifegrad auf `stable`), `src/fusion/mod.rs`, `src/calibration/mod.rs` (`Calibrator::Conformal`/`Platt` entfernen oder bereinigen), `src/calibration/isotonic.rs` (`SystemClock` entfernen), `src/fusion/types.rs` (`DocId`/`SignalFailurePolicy` aus `contextra_types` bzw. minimaler Typ).
   - **Out-of-Scope:** Änderungen an `rrf_fuse`-Formel oder `BoundedTopK`-Logik.
3. **Abhängigkeiten:**
   - `Depends on`: `WP-RK-01`.
   - `Unblocks`: `WP-RK-03`, `WP R2.4` (`contextra-engine` / `contextra-mcp` Konsolidierung).
4. **Implementierungsschritte:**
   1. Aufrufer von `dibud`, `explain`, `metrics`, `drift`, `global`, `conformal`, `platt`, `local_types` im Workspace (`engine`, `mcp`, `bench`) bereinigen.
   2. Module und `dibud`-Feature entfernen; `types-compat`-Typen sauber verdrahten.
   3. `SystemClock` aus `isotonic.rs` entfernen.
   4. `src/lib.rs`-Header auf `Ring 0 / Klasse A / stable` aktualisieren.
5. **Verifikations-Gate:**
   - `cargo clippy -p contextra-rank --all-targets -- -D warnings`
   - `cargo test -p contextra-rank --locked`

### `WP-RK-03`: Gewichtete RRF-Defaults & `ContextraError`-Kompatibilität (`WP R2.4`)
1. **Ziel & Referenzierte `DEC-xx`:** `DEC-RK-02` (`docs/SPEC.md` §7.2), `R-6`.
2. **Exakter Scope:**
   - **Modify:** `crates/contextra-rank/src/fusion/rrf.rs` (Default-Konstanten `DEFAULT_RRF_K = 60.0`, `DEFAULT_W_VEC = 1.0`, `DEFAULT_W_TEXT = 0.65`, `DEFAULT_W_GRAPH = 0.35` bzw. `FusionWeights::default()`), `crates/contextra-rank/src/fusion/types.rs` (`ContextraError::invalid_input`).
   - **Out-of-Scope:** `contextra-engine`-Pipeline (eigenes Paket in `R2.4`).
3. **Abhängigkeiten:** `Depends on`: `WP-RK-02`, `R1.1` (`ContextraError`). `Unblocks`: `contextra-engine` Hybrid-Search in `R2.4`.
4. **Implementierungsschritte:**
   1. Normative RRF-Gewichts-Konstanten definieren und mit handverifizierten Zahlen-Unit-Tests absichern (Rang-1-Vektor-Treffer schlägt mittelmäßigen BM25-Treffer).
   2. `ContextraError::InvalidInput(...)` in `types.rs:39` auf `ContextraError::invalid_input(...)` umstellen.
5. **Verifikations-Gate:**
   - `cargo test -p contextra-rank --locked`
   - `cargo bench -p contextra-rank --no-run`
