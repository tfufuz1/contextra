# STATUS.md — `contextra-checkpoint`

> Live-Board. Inhalte der Pakete: `PLAN.md`. Hier nur Status, Locks, Handoffs.

## Gesamtstand
- **Phase:** Spezifikation abgeschlossen & mit `docs/SPEC.md` (MSA v3.1, 2026-12-01) abgeglichen; Implementierung nicht begonnen. Kein Produktions- oder Testcode geändert.
- **Verifiziert:** HEAD `a46206512`, 2026-11-30, stable 1.97.0 — Crate-Tests grün; Clippy `--no-deps -D warnings` grün; Bench baut; 3 `contextra-db`-Checkpoint-Testziele grün. Nicht geprüft: MSRV 1.89, nextest, Bench-Lauf, Loom, `cargo deny`, Workspace-Gesamttest.
- **Grün heißt nicht sicher:** P0-Befunde sind von der Suite nicht abgedeckt (`SPEC.md` §2).
- **Aktive Warnung:** Restore/Rollback/Recovery nicht auf persistenten LSM-Daten ausführen (`API.md` §0). Cloner nie mit überlappenden Verzeichnissen aufrufen.
- **Blocker:** kein Blocker für WP-Start. Für Time-Travel: `EXT-01`; `EXT-02` (Erasure) entfallen (`D-34`). Master-Zuordnung: `WP-04` = `R1.3` (`S-07`).

## Board
| WP-ID | Titel | Status | Owner/Lock | Berührte Dateien | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|
| WP-01 | Basis-Schnittstellen | TODO | – | `src/{lib,store,orphan,keys,barrier,index,tx_alloc,recovery}.rs` | – | Move-only beginnen |
| WP-02 | Guards | TODO | – | `src/guard.rs`, `tests/guard_{exit_paths,proptest}.rs` | WP-01 | wartet |
| WP-03 | Orphan-Persistenz | TODO | – | `src/orphan.rs`, `tests/orphan_persistence.rs` | WP-01 | wartet |
| WP-04 | Cloner (P0) | TODO | – | `src/hardlink_cloner.rs`, `tests/hardlink_cloner_tests.rs` | – | EV-05 als roter Test |
| WP-05 | Index/CRUD/Restore/Recovery-Barriere (P0) | TODO | – | `src/{store,index,recovery}.rs`, `src/store/tests.rs`, 7 Testdateien (`PLAN.md`) | WP-01 | wartet |
| WP-06 | TxId + Schlüssel (P0) | TODO | – | `src/{tx_alloc,keys,store,lib}.rs`, Tests, Fixture | WP-05 | wartet |
| WP-07 | Open/Pin-Recovery (P1) | TODO | – | `src/{recovery,store}.rs`, Crash-Tests | WP-06 | wartet |
| WP-08 | Manifest | TODO | – | `src/{manifest,store,recovery}.rs`, `tests/manifest_fault_injection.rs` | WP-07 | wartet |
| WP-09 | Hygiene | TODO | – | tote Testdateien, `src/lib.rs`, `README.md`, Beispiel, Bench, ggf. `src/orphan.rs` | WP-02, WP-03, WP-04, WP-08, WP-10 | wartet |
| WP-10 | LSM-Integrationstest (P0) | TODO | – | `crates/contextra-db/tests/checkpoint_lsm_restore.rs` | – | rote Fälle schreiben |

## Handoffs / Risiken
- [2026-11-30] [Claude/Audit] [WP-10]: EV-03 reproduziert ohne dieses Crate (`LsmStorage`: Flush + System-TxIds + `rollback_to_tx` ⇒ `WalTruncationDetected`). Aktion: `EXT-01` an Store-Owner melden. Ursache dort noch nicht analysiert.
- [2026-11-30] [Claude/Audit] [WP-07]: `EXT-03` Pin-Handles/-Klassen im Port (Erasure-`reap_expired`-Teil entfallen durch `D-34`).
- [2026-12-01] [Principal/Sync] [WP-04/05/09/10]: Abgleich mit `docs/SPEC.md` MSA v3.1 (`D-28` `contextra-db`-Auflösung, `D-34` `ReadGate`-Entfall, `S-07` `.sst`+`MANIFEST`-Cloner & Index-Rebuild-Vertrag, `R-9` Test-Konsolidierung).
- [2026-11-30] [Claude/Audit] [WP-09]: `EXT-06` nötig vor Entfernen der Globals. `capabilities.toml`-Reife `stable` widerspricht den P0-Befunden; Entscheidung beim Repo-Owner.

## Pflege
Vor Arbeitsbeginn `Owner/Lock` + `IN_PROGRESS` setzen. Beim Abschluss: Zeile auf `DONE`, zugehörige Handoffs auf höchstens eine Zeile verdichten oder löschen. Maximal 10 offene Handoffs; Datei < 80 Zeilen.
