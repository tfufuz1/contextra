# `contextra-checkpoint` — Live-Status & Board (`STATUS.md`)

> **Stand:** 2026-12-01 · **Basis:** `HEAD 7c4f50b80`
> **Normative Basis:** [`docs/SPEC.md`](../../docs/SPEC.md) (MSA v3.2 inkl. Erratum `E-34`), [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) (Rev. 6), [`capabilities.toml`](../../capabilities.toml), [`TASKS.md`](../../TASKS.md).
> **1:1-Spiegel zu:** [`PLAN.md`](PLAN.md) · **Schnittstellen:** [`SPEC.md`](SPEC.md), [`API.md`](API.md).

---

## §1 Aktueller Gesamtstand & Baseline-Evidenz

- **Phase:** Spezifikations-Synchronisation auf MSA v3.2 (`E-34`, `D-28`, `D-34` Rev. 6, `S-07`, `R-9`) abgeschlossen; **0/10 WPs** umgesetzt.
- **Verifizierte Build-/Audit-Evidenz am `HEAD 7c4f50b80`:**
  - **Tests / Clippy (`SPEC.md` `EV-16`):** Crate-Tests gegen Mocks, `clippy --no-deps --all-targets -- -D warnings` und `bench --no-run` sind grün, **verdecken aber `F-01`..`F-15`**, da kein Test `LsmStorage` nutzt (`EV-01`..`EV-03`).
  - **Panic-Oberfläche (`G-04` — `logs/038_panic_flaeche.log`):** Alter Scanner meldete `79` Stellen im „Nicht-Test-Code“. Verifiziert am `HEAD 7c4f50b80`: **0** `.unwrap()`/`.expect()`/`panic!()` im Produktionspfad; alle 79 Stellen stammen aus Inline-`#[cfg(test)]`-Blöcken (`meta.rs:118+`, `manifest.rs:103+`, `guard.rs:503+`, `orphan.rs:656+`) und `src/{guard,meta,orphan,store}/tests.rs` (Bereinigung in `WP-09` + Scanner-Fix in `R1.2`).
  - **Cloner (`D-08` / `S-07`):** `src/hardlink_cloner.rs:221-228` klont `*.tmp`, ignoriert `MANIFEST`, fehlt `sync_all`/`sync_dir`, setzt `wal_tail_offset` immer auf `None` (`:138,271`), hat toten `#[cfg(feature = "mvcc")]`-Block (`:50-55, 58-59`) und `#![allow(unexpected_cfgs)]` (`:22`).
  - **Build-/Manifest-Hygiene (`R-9`):** `Cargo.toml:22,27` deklariert `serde_json` doppelt; `tests/` hat 14 Testdateien ohne `autotests = false`.
- **Aktive Warnung & Blocker:**
  - Bis `WP-02` + `WP-05` umgesetzt sind, `restore_checkpoint` / `Checkpoint::restore` / `recover_orphaned_checkpoints` **nicht** auf persistenten `LsmStorage`-Daten ausführen (`rollback_to_tx` in `store.rs:791,901,1022` & `guard.rs:397,462`).
  - `EXT-01` (`contextra-store`: `LsmStorage::rollback_to_tx` / `WalTruncationDetected`) blockiert echtes Time-Travel (`WP-05`/`S-07` macht das Crate datensicher ohne destruktives `rollback_to_tx`); `EXT-02` ist durch `D-34` Rev. 6 **entfallen** (`OutOfScopeExternalCopies`).

---

## §2 Work-Package-Board (1:1 zu `PLAN.md`)

| WP-ID | Master-WP (`TASKS.md`) | Titel | Status | Owner / Lock | Berührte Dateien (Kurz) | Abhängigkeiten | Nächster Schritt |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `WP-01` | – | Basis-Schnittstellen (verhaltensneutral) | **TODO** | – | `src/{lib,store,orphan,keys,barrier,index,tx_alloc,recovery}.rs` | – | Move-only-Split beginnen |
| `WP-02` | – | Guards (`DEC-01/09/10`) | **TODO** | – | `src/guard.rs`, `tests/guard_{exit_paths,proptest}.rs` | `WP-01` | Wartet auf `WP-01` |
| `WP-03` | – | Orphan-Persistenz (`DEC-08`, `R-4`) | **TODO** | – | `src/orphan.rs`, `tests/orphan_persistence.rs` | `WP-01` | Wartet auf `WP-01` |
| `WP-04` | `R1.3` (`S-07`) | Hardlink-Cloner: `.sst`+`MANIFEST`, `sync`, `wal_tail_offset`, kein `mvcc` | **TODO** | – | `src/hardlink_cloner.rs`, `tests/hardlink_cloner_tests.rs` | – | `EV-05`/`EV-06` als rote Tests |
| `WP-05` | `R1.3` (`S-07`) | Index/CRUD/Restore (`S-07` Rebuild-Vertrag)/Recovery-Barriere | **TODO** | – | `src/{store,index,recovery}.rs`, `src/store/tests.rs`, 7 Testdateien | `WP-01` | Wartet auf `WP-01` |
| `WP-06` | – | `CheckpointTxAllocator` & `keys.rs` | **TODO** | – | `src/{tx_alloc,keys,store,lib}.rs`, Tests, Fixture | `WP-05` | Wartet auf `WP-05` |
| `WP-07` | – | Open, `repin_all` & Pin-Recovery | **TODO** | – | `src/{recovery,store}.rs`, Crash-Tests | `WP-06` | Wartet auf `WP-06` |
| `WP-08` | – | Manifest fail-closed (`decode_entry`) | **TODO** | – | `src/{manifest,store,recovery}.rs`, `tests/manifest_fault_injection.rs` | `WP-07` | Wartet auf `WP-07` |
| `WP-09` | `R0.1` (`R-9`, `G-04`) | Hygiene: doppeltes `serde_json` raus, `autotests = false`, tote `tests.rs` | **TODO** | – | `Cargo.toml`, `src/lib.rs`, −`src/{guard,meta,orphan}/tests.rs`, `README.md`, Bench | `WP-02,03,04,08,10` | Wartet auf `WP-02..08,10` |
| `WP-10` | `R2.4` (`D-28`) | LSM-Integrationstest (`contextra-db` → `crates/contextra/tests/`) | **TODO** | – | `crates/contextra-db/tests/checkpoint_lsm_restore.rs` → `crates/contextra/tests/` | – | Rote Fälle `(a, c)` schreiben |

---

## §3 Offene Übergaben / Cross-Crate-Handoffs

- **`[2026-12-01] [WP-04/WP-05 → contextra-engine]` (`R1.3` / `S-07`):** `Contextra::restore_checkpoint` (`engine/src/contextra_impl/lifecycle.rs`) muss `LsmStorage` auf `meta.tx_id` zurücksetzen und HNSW-, Text- und Graph-Indizes deterministisch neu aufbauen, bevor Lesepfade freigegeben werden.
- **`[2026-12-01] [WP-04/WP-05 → D-34 Rev. 6]`:** Keine `CheckpointErasure`-Schicht implementieren; `API.md`/`SPEC.md` führen Checkpoints/Klone als `OutOfScopeExternalCopies`.
- **`[2026-12-01] [WP-10 → contextra / contextra-db]` (`R2.4` / `D-28`):** Bei Auflösung von `crates/contextra-db/` in `R2.4` wandert `checkpoint_lsm_restore.rs` (zusammen mit `instance_orphan_registry_test`, `checkpoint_layer_bounds`, `checkpoint_stress`) nach `crates/contextra/tests/`.
- **`[2026-12-01] [WP-05/WP-10 → contextra-store]` (`EXT-01`):** `LsmStorage`: Flush + System-TxIds + `rollback_to_tx` erzeugt `WalTruncationDetected` (`EV-03`); Ursache in `contextra-store` vor jeglicher Time-Travel-Freigabe klären.
- **`[2026-12-01] [WP-07 → contextra-engine / contextra-ports]` (`EXT-03`–`EXT-05`):** Pin-Handles (`EXT-03`), `drop_named_checkpoint`-Idempotenzdoku (`EXT-04`), Exklusivität `INTERNAL_BASE` (`EXT-05`); `EXT-06` vor Globals-Löschung in `WP-09`.
- **`[2026-12-01] [WP-09 → capabilities.toml]`:** `capabilities.toml:29` führt `maturity = 'stable'` entgegen den offenen P0-Befunden (`EV-01`..`EV-14`); Angleichung oder Abschluss der P0-WPs vor Release durch Repo-Eigner prüfen.

---

## §4 Pflege-Regeln

- Vor Arbeitsbeginn genau **ein** WP auf `IN_PROGRESS` setzen und `Owner / Lock` eintragen (`src/store.rs` streng sequentiell `WP-01 → WP-05 → WP-06 → WP-07 → WP-08`).
- Abschluss ausschließlich nach grünem `./scripts/verify.sh -p contextra-checkpoint` (bzw. `--workspace` bei `R0.1`/`R1.3`/`R2.4`) und 1:1-Sync mit `PLAN.md`.
