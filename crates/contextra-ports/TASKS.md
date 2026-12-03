# TASKS.md — contextra-ports (Ring 0 / reine Verträge)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis-HEAD:** `ffd75a6b0` · **Evidenz:** `evidence/bench-20261202T011303Z-b792f7f32/` · Quelle: `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` · Normen: `docs/SPEC.md` §4/§9, `docs/ENTSCHEIDUNGEN.md` · **Detail-Spezifikation:** [`PLAN.md`](PLAN.md) §5 · Leseweg: `AGENTS.md` → `TASKS.md` → `PLAN.md` → `src/`.
>
> **Pflegeregeln:** ein Paket je Zyklus · nach grünem Gate Paket entfernen + `PROGRESS.log` · Rot-vor-Grün · neue Befunde zuerst hier eintragen.

---

## §1 Verifizierter Ist-Stand
| Befund | Status | Beleg |
| --- | --- | --- |
| `D-05` Scan-Typ | **OFFEN:** `StorageEngine::scan`/`scan_bounded` liefern `Vec<(Vec<u8>, Vec<u8>)>` (Doppel-`to_vec()` im Store: ~1 000 Blöcke je 500er-Scan) | `src/storage.rs:236-257` |
| Erasure-Ports | **WEITGEHEND ERLEDIGT:** `ledger.rs`, `Purger`, `ScanTarget` entfernt; `erasure.rs` (`ErasureLayer`, `ErasureKernel`, `ResolvedScope`, `PrivilegedRead`) und `gate.rs` (`ReadGate`) sind der SPEC-§5-Kern und **bleiben** | `rg` = 0 Treffer |
| `D-07` `Vfs::sync_dir` | **OFFEN:** Vertrag für `DirSyncUnavailable` + Temp-Schema | `src/vfs.rs:14-16,236-261` |
| `license.rs`/`plugin.rs` | bereits entfernt | `ls src/` |

## §2 Offene Arbeitspakete

- [ ] **`WP-03` (`F1.2`) — Restaudit Erasure-Ports** · **Spezifikation:** `ErasureLayer`/`ErasureKernel`/`ReadGate`/`ResolvedScope` bleiben; ungenutzte Items (`ProgressSink`, `Cancel`, `IoBudget`, `PressureHint` — jeweils per `rg` auf Konsumenten prüfen) nur entfernen, wenn **0** Nutzer außerhalb von Tests; `KeyPattern`/`DocScope` für `KernelStoreScanner` (`K-51`, siehe `store` `WP-E0`) behalten. **Gate:** `./scripts/verify.sh --workspace`.
- [ ] **`WP-04` (`F1.3`) — `Vfs::sync_dir`-Vertrag** · **Spezifikation:** Trait-Doku + Conformance-Test (`conformance.rs`): `sync_dir` propagiert Fehler; `DirSyncUnavailable` darf nur von dokumentiert capability-armen Backends kommen; Temp-Schema `.{ziel}.{pid}.{zähler}.tmp`. **Gate:** `contextra-testkit` Conformance grün.
- [ ] **`WP-05` (`F3.2`) — Zero-Copy `KvPair`**
  - **Spezifikation:** `pub type KvPair = (bytes::Bytes, bytes::Bytes);` `scan`/`scan_bounded`/`scan_prefix*` liefern `Vec<KvPair>` bzw. Stream; `limit`-Pushdown ist Teil des Vertrags (Implementierung darf **nicht** mehr als `limit` materialisieren); `scan_prefix_tracked` dokumentiert `ReadSet::record_prefix`-Pflicht. Alle Implementierungen (`store`, `testkit::InMemoryStorageEngine`, Mocks) in **einem** Workspace-PR; `BoxFuture`-Overhead prüfen (Entscheidung per Benchmark, nicht per Vermutung).
  - **Gate:** `./scripts/verify.sh --workspace`; `conformance::storage` auf `KvPair` migriert.

- [ ] **`WP-06` (`F3.2`, `D-42`, `D-44`, `E-43`) — `StorageEngine::multi_get_at` (additiv)**
  - **Spezifikation:** [`PLAN.md`](PLAN.md) `WP-06`. **Liefert an:** `store` `WP-P2`, `engine` `WP-15`.
  - **Gate:** Konformitätstest Default vs. LSM; `./scripts/verify.sh --workspace`.

## §3 Handoffs
- **Liefert an:** `store` (`WP-R2`), `testkit` (`WP-TK-03`), `mvcc`.
