# STATUS.md — `contextra-ports`

> **Stand:** 2026-12-01 · **HEAD:** `7c4f50b80` · Live-Board, 1:1 synchron zu `PLAN.md` und `TASKS.md`.

## Gesamtstand
- **Phase:** Spezifikation auf `docs/SPEC.md` (MSA v3.2, `E-34`), `docs/ENTSCHEIDUNGEN.md` (Rev. 6) und `HEAD 7c4f50b80` aktualisiert; Umsetzung über `R0.1`, `R0.2`, `R0.3a`, `R1.1`, `R2.1`.
- **Verifiziert am HEAD `7c4f50b80`:** `cargo fmt -p contextra-ports -- --check` rot (`src/scanner/layer.rs:141`); `StorageEngine` nutzt noch `Vec<(Vec<u8>, Vec<u8>)>` (`1 089,8` DHAT-Blöcke/500er-Scan, `3,15× redb`); `license.rs`, `plugin.rs`, `ledger.rs`, `SealReceipt.ledger_index` und `Purger`/`PurgeStats`/`ScanTarget` noch im Code; `src/graph_index.rs` nutzt `AHashMap` in Default-Impls.
- **Aktive Blocker / Warnungen:** `Vec<(Vec<u8>, Vec<u8>)>`-Allokationsengpass (`S-05`), `LicenseGate`/`PluginRegistry` (`D-31`), `LedgerSink`/`Purger` (`D-34` Rev. 6).

## Work-Package-Board
| WP-ID | `TASKS`-Ref | Titel | Status | Owner/Lock | Berührte Dateien | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|---|
| `WP-01` | `R0.1` | `fmt` & Determinismus (`BTreeMap` in `graph_index`) | TODO | – | `src/scanner/layer.rs`, `src/graph_index.rs` | – | Mit `R0.1` starten |
| `WP-02` | `R0.2` | `license.rs` & `plugin.rs` raus (`VectorDeleteMode` → `vector_index`) | TODO | – | `src/{license,plugin,policy,vector_index,lib,conformance}.rs`, `tests/plugin_registry_dependency_cycle.rs` | `WP-01` | Mit `R0.2` ausrollen |
| `WP-03` | `R0.3a` | `ledger.rs` & `Purger`/`ScanTarget` raus (`LayerScanner` → `ResolvedScope`) | TODO | – | `src/{ledger,erasure,scanner/*,lib,conformance,contract_tests}.rs`, `tests/erasure_ports.rs` | `WP-02` | `ErasureKernel`/`ErasureLayer`/`ReadGate`/`LayerScanner` behalten |
| `WP-04` | `R1.1` | `Vfs::sync_dir` `DirSyncUnavailable` & Temp-Schema | TODO | – | `src/{vfs,contract_tests}.rs` | `WP-03` | Nach `contextra-types` `WP-03` (`R1.1`) |
| `WP-05` | `R2.1` | `StorageEngine` `KvPair = (Bytes, Bytes)` & `checkpoint.rs` | TODO | – | `src/{storage,checkpoint,conformance,contract_tests}.rs` | `WP-04` | Koordiniert mit `store` in `R2.1` (`S-05`) |

## Offene Übergaben / Handoff-Notizen
- `[2026-12-01] [Spec/HEAD 7c4f50b80] [WP-02]`: `VectorDeleteMode` (`src/license.rs:6`) vor Löschen von `license.rs` zwingend nach `src/vector_index.rs` verschieben (`contextra-vector`/`contextra-engine` Abhängigkeit).
- `[2026-12-01] [Spec/HEAD 7c4f50b80] [WP-03]`: Entfernung von `ScanTarget` und Umstellung von `LayerScanner::scan` auf `&ResolvedScope` muss koordiniert mit `contextra-engine/src/erasure/driver.rs:263` und `contextra-testkit` in `R0.3a` erfolgen.
- `[2026-12-01] [Spec/HEAD 7c4f50b80] [WP-05]`: Umstellung auf `KvPair = (Bytes, Bytes)` bricht alle `StorageEngine`-Impls (`contextra-store`, `contextra-testkit`, Mocks in `checkpoint`/`text`/`engine`) — im selben `R2.1`-PR mit `./scripts/verify.sh --workspace` landen (`AGENTS.md` §5).
