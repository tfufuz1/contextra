# Backlog: `contextra-mcp`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-mcp --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-mcp`).
- **Änderungen wirken auf:** `cli`.
- **Neue Kennungen:** `B-800` bis `B-849`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-36` | P1 | Nachholen nach Ausfall des Embedders (`src/degraded.rs::backfill_pending`): `Unavailable` heißt später erneut versuchen (kein Busy-Loop gegen offenen Breaker, Reset nach 30 s, Uhr über `Clock`), `ComputationFailed` ist endgültig. Referenz: `crates/contextra-infer-http/tests/recovery.rs`. Roter Test fehlt. (Aus `contextra-engine` hierher verschoben, da `backfill_pending` hier liegt.) | — | `D-178` | Statisch geprüft |
| `B-45g` | P3 | Zeitlimit der Werkzeuge an die Frist der Fassade binden. Heute gibt das Zeitlimit nur den Aufrufer frei, die Suche läuft weiter. | `B-45f` | `D-186` | Statisch geprüft |
| `B-37c` | P4 | Parameter `force` für `contextra_compact`. | `B-37b` | `D-95` | Soll |
| `B-800` | P4 | `tools/list` ist neben `TOOL_REGISTRY` von Hand gepflegt: aus dem Register erzeugen. | — | `D-179` | Statisch geprüft |
| `B-53j` | P4 | `API.md` ist veraltet: aus dem Code neu schreiben oder entfernen und auf Rustdoc verweisen. | — | `D-119` | Statisch geprüft |

## Wissen für Änderungen

- `sandbox.rs` `TOOL_REGISTRY` (Kategorie `DatabaseRead|Write|Erase`), das handgeschriebene `tools/list` in `server_dispatch.rs`, der Match in `server_tools.rs::call_tool` und die Direktmethoden-Liste in `server_dispatch.rs`. `tools/list` ist **nicht** aus dem Register generiert (doppelte Pflege).
- Zähler/Erwartungslisten: `src/tests.rs` (`tools.len()`, `EXPECTED_TOOLS`), `tests/dispatch_direct_tests.rs`, `tests/tool_registry_classification.rs`.
- `contextra_recall` (`tools_recall.rs`): die `install.key`-Rahmung erzeugt ausschließlich `CollectionHandle::recall`; mcp rahmt nichts selbst. Der Kontext läuft als Feld `text` durch `injection_guard.process_result` (Strict redigiert den **ganzen** Kontext) und trägt `content_provenance = retrieved_untrusted_data`. Fehler enthalten keinen Klartext. `contextra_compact` ist `DatabaseWrite` (nur mit `--allow-write`).
- `idle_does_not_terminate` (`tests.rs`) ist grün und aussagekräftig (120 s pausierte Uhr, danach `ping`, EOF über `shutdown`). Bei scheinbarem Hänger zuerst Cargo-Lock und `/tmp`-Platz prüfen, nicht den Server.

**`RESERVE` und WAL-`ENOSPC` (`D-98`, `D-176`, umgesetzt in `713d3ad6c`)** — Invarianten, die bei Änderungen an `crates/contextra-store/src/lsm/{actor,reserve,flush,recovery}.rs` erhalten bleiben müssen:

- `LsmConfig::erase_reserve_bytes` ist Default `0` (aus). Nur `ContextraBuilder::with_erase_reserve(true)` schaltet 128 MiB ein; die CLI (`commands.rs`, `mcp.rs`) tut das. Neue Einstiegspunkte des Produkt-Binarys müssen es ebenfalls aufrufen. Tests setzen kleine Werte (`wal_reserve.rs`: 4 KiB).
- Der Writer-Aktor sichert den Platz **vor** `admit_request` (`ensure_wal_space`): So gibt es bei ENOSPC nichts zurückzurollen und die Absage `Rejected(ReadOnlyDegraded)` ist wahr. Nicht hinter die Zulassung verschieben.
- `prepare_segment_rotation` behält ein vorgefülltes Segment ohne Header bei. Sonst bliebe ein unbeschriebenes, nicht letztes Segment zurück, das die Recovery als Korruption wertet.
- `RESERVE` wird über `AppendFile` geschrieben (`D-109`: kein `sync_all` außerhalb `contextra-sys`). Flush-/Compaction-ENOSPC und WAL-ENOSPC geben sie frei; `run_space_recovery` legt sie vor dem Aufheben von `ReadOnlyDegraded` neu an.
- Bekannte Grenze: ENOSPC beim Überschreiben bereits belegter Blöcke (Copy-on-Write-Dateisysteme) vergiftet weiter (`Poisoned`, ehrlich dokumentiert).
- **Ungeprüft:** echte volle Platte (Tests simulieren über `CrashVfs` und einen Wrapper), Windows/macOS, `E2E-0`…`E2E-3` mit eingeschalteter Reserve (gehört zu `B-33`).
