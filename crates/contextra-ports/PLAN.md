# PLAN.md — `contextra-ports`: Disjunkte Implementierungs- & Optimierungsspezifikation

> Stand: 2026-12-01 (abgeglichen mit `docs/SPEC.md` MSA v3.1, Basis `a4dfa1e79`). Entscheidungen `DEC-xx`: `SPEC.md` §1.

## 1. Schwachstellen- & Optimierungsmatrix

| ID | Komponente | IST-Schwachstelle | Maßnahme & Trade-off | Priorität | WP |
|---|---|---|---|---|---|
| F-01 | `src/license.rs`, `src/plugin.rs`, `src/policy.rs` | Tote `LicenseGate` & `PluginRegistry`-Traits ohne produktive Nutzung (`D-31`) | Entfernen (`R0.2`) → entkoppelt `engine`/`mcp` von totem Lizenz-/Plugin-Ballast | `P1` | `WP-01` |
| F-02 | `src/scanner.rs`, `src/lib.rs` | Erasure-Traits (`LayerScanner`, `Purger`, `ReadGate`, `ErasureKernel`, `LedgerSink`, `Cancel`, etc.) ohne Produktzweck (`D-34`) | Entfernen (`R0.3a`) → reduziert Port-Oberfläche drastisch | `P1` | `WP-02` |
| F-03 | `src/vfs.rs` | `sync_dir` auf Windows ohne explizite Fehlersemantik (`R-4`) | Vertrag + Contract-Test für `ContextraError::DirSyncUnavailable` (`DEC-02`, `R1.1`) | `P1` | `WP-03` |
| F-04 | `src/storage.rs` | Scans/Batches allozieren `Vec<(Vec<u8>, Vec<u8>)>` statt Zero-Copy `Bytes` (`S-05`) | Umstellung auf `KvPair = (Bytes, Bytes)` (`DEC-01`, `R2.1`) → Breaking Change für alle `StorageEngine`-Impls | `P0` | `WP-04` |
| F-05 | `src/checkpoint.rs` | `drop_named_checkpoint`-Docstring widerspricht `DEC-15` (`EXT-04`) | Docstring auf idempotentes `Ok(())` angleichen (`DEC-04`) | `P2` | `WP-04` |

---

## 2. Disjunkte Arbeitspakete (`WP-xx`)

### DAG (Azyklischer Abhängigkeitsgraph)
```
WP-01 (License/Plugin raus, R0.2) ──> WP-02 (Scanner/Erasure raus, R0.3a) ──> WP-03 (Vfs DirSyncUnavailable, R1.1) ──> WP-04 (StorageEngine KvPair S-05, R2.1)
```

### `WP-01` — `license` & `plugin` entfernen (`R0.2` / `DEC-03`)
1. **Ziel & Referenz:** Entfernung von `LicenseGate` und `PluginRegistry` gemäß `docs/SPEC.md` §3.2 #3 (`D-31`).
2. **Scope:**
   - **Delete:** `src/license.rs`, `src/plugin.rs`
   - **Modify:** `src/lib.rs` (Module, Re-Exports, `_assert_dyn_license_gate`), `src/policy.rs` (`LicenseGate`-Re-Export entfernen).
   - **Out-of-Scope:** `src/scanner.rs`, `src/storage.rs`, `src/vfs.rs`.
3. **Depends on:** – · **Unblocks:** `WP-02`.
4. **Verifikations-Gate:** `cargo test -p contextra-ports --locked`, `cargo test -p contextra-ports --features contract-tests --locked`, `cargo check --workspace --locked` (nach Entfernung der Aufrufer in `R0.2`).

### `WP-02` — `scanner` & Erasure-Traits entfernen (`R0.3a` / `DEC-03`)
1. **Ziel & Referenz:** Entfernung aller Erasure-Saga-Traits gemäß `docs/SPEC.md` §3.2 #2 (`D-34`).
2. **Scope:**
   - **Delete:** `src/scanner.rs` (sowie ggf. `erasure.rs` / `gate.rs`, falls vorhanden).
   - **Modify:** `src/lib.rs` (Re-Exports, `dyn_safety`-Assertions für `LayerScanner`, `Purger`, `ReadGate`, `ErasureLayer`, `ErasureKernel`, `LedgerSink`, `LedgerAnchor`, `IoBudget`, `ProgressSink`, `Cancel`, `PrivilegedRead`, `ErasureObserver`, und `test_ports_reexport_type_id_equality`), `src/contract_tests.rs` (falls Erasure-Tests enthalten).
   - **Out-of-Scope:** `src/storage.rs`, `src/vfs.rs`.
3. **Depends on:** `WP-01` · **Unblocks:** `WP-03`.
4. **Verifikations-Gate:** `cargo test -p contextra-ports --locked`, `cargo test -p contextra-ports --features contract-tests --locked`.

### `WP-03` — `Vfs::sync_dir`-Vertrag für `DirSyncUnavailable` (`R1.1` / `DEC-02`)
1. **Ziel & Referenz:** Verbindliche Fehlersemantik für `sync_dir` auf Plattformen ohne Directory-Sync (`docs/SPEC.md` §4 `R-4`, `DEC-02`).
2. **Scope:**
   - **Modify:** `src/vfs.rs` (Docstring & Fehlervertrag für `DirSyncUnavailable`), `src/contract_tests.rs` (Contract-Test-Erweiterung).
   - **Out-of-Scope:** `src/storage.rs`.
3. **Depends on:** `WP-02` · **Unblocks:** `WP-04`.
4. **Verifikations-Gate:** `cargo test -p contextra-ports --features contract-tests --locked`.

### `WP-04` — `StorageEngine` Zero-Copy `KvPair = (Bytes, Bytes)` (`R2.1` / `DEC-01`, `DEC-04`)
1. **Ziel & Referenz:** Zero-Copy-Scans und -Batches gemäß `docs/SPEC.md` §6.4 (`S-05`) sowie Docstring-Fix `CheckpointCoordinator::drop_named_checkpoint` (`DEC-04`).
2. **Scope:**
   - **Modify:** `src/storage.rs` (`pub type KvPair = (Bytes, Bytes);`, Rückgabetypen von `scan_prefix`, `scan_prefix_tracked`, `scan_prefix_at`, `scan`, `scan_prefix_bounded`, `scan_bounded`, `put_batch`), `src/checkpoint.rs` (`drop_named_checkpoint` Docstring), `src/contract_tests.rs` (Anpassung auf `KvPair`).
   - **Out-of-Scope:** Konkrete Implementierungen in `contextra-store` / `contextra-testkit` (erfolgen im selben `R2.1`-PR).
3. **Depends on:** `WP-03` · **Unblocks:** `R2.1` (`contextra-store` Zero-Copy-Scans).
4. **Implementierungsschritte:**
   - `pub type KvPair = (Bytes, Bytes);` in `src/storage.rs` definieren.
   - `scan_prefix`, `scan_prefix_tracked`, `scan_prefix_at`, `scan` auf `BoxFuture<'a, Result<Vec<KvPair>>>` umstellen.
   - `scan_prefix_bounded` und `scan_bounded` auf `BoxFuture<'a, Result<(Vec<KvPair>, Option<Bytes>)>>` umstellen.
   - `put_batch` auf `&'a [KvPair]` umstellen; Default-Impls in `storage.rs` anpassen.
   - `drop_named_checkpoint` Docstring in `src/checkpoint.rs` an `Ok(())`-Idempotenz anpassen.
5. **Verifikations-Gate:** `./scripts/verify.sh --workspace` (da `StorageEngine` ein zentraler Port ist).
