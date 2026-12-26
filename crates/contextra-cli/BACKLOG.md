# Backlog: `contextra-cli`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-cli --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-cli`).
- **Änderungen wirken auf:** Endnutzer, `e2e`.
- **Neue Kennungen:** `B-850` bis `B-899`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-851` | P2 | Rest von CLI-Löschbefehl und Nachweis (`SPEC §9.3`): `export`/`import` (HPKE, 1.0). Erledigt (`AP5`/`AP7`): `verify-proof <datei> --pubkey <pfad-oder-hex> --store-id <hex> [--json]` (`EXIT_PROOF_INVALID = 8`), `--proof-out` bei `verify-erased`, `store_id`/`proof_verifying_key` in `doctor`, `delete` = logisches Retire (`Retired`), `--stage crypto-erased` (+ `crypto_erased`), `erase_exit` = `EXIT_POLICY` (`10`) bei `Restricted`, globales `--profile` / `CONTEXTRA_PROFILE`. | `B-301`, `B-302` | `D-203` | Soll |
| `B-852` | P2 | `contextra doctor` um Linux-Hardware-Prüfungen (`/proc/mounts` `barrier=1`/`data=ordered`, `/sys/block/<dev>/queue/fua`, NVMe-VWC, `fsync`-Latenzprobe `< 20 µs`, RTC-/NTS-Prüfung in `Regulated`) erweitern. | `B-203` | `D-201`, `D-203` | Soll |
| `B-857` | P3 | Schlüssel auf unverschlüsseltem Bestand meldet der Store als `UnsupportedStoreVersion` „verschlüsselter Store ohne keys.hdr“ (`contextra-store/src/lsm/recovery.rs:preflight`), was in die Irre führt. CLI/MCP ergänzen nur einen Hinweis (`contextra-mcp/src/key_source.rs:explain_open_error`). | `store` | Audit F4 | Statisch geprüft |
| `B-39c` | P4 | Unterkommando `wal repair`. | — | `D-171` | Soll |
| `B-32` | P4 | Unterkommando `reembed`. | `B-26` | `D-171` | Soll |

## Spezifikationen

### `B-851`: Eindeutige CLI-Semantik & Exit-Codes (`SPEC §9.3`)

- **Zieldateien:** `src/lib.rs`, `src/commands.rs`, `src/error.rs`.
- **Verbindliche Exit-Codes:** Tabelle in `SPEC §9.3` und `README.md` (`D-230`, `B-861` erledigt 2026-12-24; `EXIT_PROOF_INVALID = 8`, `verify-proof`, `--proof-out`, `Restricted` → `EXIT_POLICY = 10` erledigt in `AP5`/`AP7`); offen ist `export`/`import`.
- **Erledigt (`AP7`):** `delete` löscht nur noch logisch (`Retired`), `--stage` akzeptiert `crypto-erased` und `crypto_erased`, globales `--profile micro|edge|standard|regulated` + `CONTEXTRA_PROFILE` steuert `builder.with_profile`, `enforce_deadline`, `doctor_exit` (24 h in `Regulated`) und `McpServer::with_purge_deadline`.

### `B-39c`: `wal repair`

- Gilt für das `MFW5`-WAL in `Single-Truth-8R` (`D-211`) und entfällt nur dann ersatzlos, wenn der bedingte Fallback `O2` (`Format 9S` ohne `WalTailPolicy`) greift. Priorität P4 bleibt unverändert.

## Wissen für Änderungen

- Keine Fachlogik: Das Crate übersetzt Argumente in Aufrufe der Fassade `contextra`.
- Kein Bench-Ziel: Das Crate hat keinen eigenen heißen Pfad (Formatierung höchstens `-k` Treffer); gemessen wird in Fassade und Engine.
- Kein `println!`/`eprintln!`: Ausgabe über `emit`/`complain` in `main.rs`.
- Exit-Codes sind Vertrag (`D-110`, `D-230`, `tests/e2e/README.md`); Befehle, Codes und Variablen stehen in `README.md` und ändern sich mit dem Code.
- Feature `ingest-office` (Default an): `contextra` und `contextra-mcp` werden mit `default-features = false` eingebunden, sonst bliebe die Abwahl wirkungslos.
- Löschberichte (`--report`) nennen Quellen nur nach Position, ohne Klartext und Hash (`D-222` Nr. 8).

### Löschbefehle (Befunde L-01 bis L-14, Stand 2026-12-22)

- **L-02:** `erase --resume` setzt angenommene Löschungen fort; `doctor` nennt den Rückstand und endet mit Exit 7, solange etwas offen oder Zurückgezogenes überfällig ist (`D-230`).
- **L-04:** `verify-erased <QUELLE> [--collection]`: Exit 0 nur mit Beleg, 3 unbekannt, 7 vorhanden oder offen. `verify-erased --bytes <FOLGE>` sucht nur Bytes. Exit 3 heißt sonst Konfigurationsfehler (`D-110`), das gehört in die README aus `B-850`.
- **L-06:** Im Bericht ist `stage` `null`, sobald eine Quelle scheitert.
- **L-07, L-10:** `erase --reason`, `--cascade`, `--keep-derived`; Ausnahmen aus dem Siegel stehen im Bericht.
- **Prozessabbruch:** `tests/erase_batch.rs::kill_waehrend_des_loeschens_wird_fortgesetzt` beendet das Binary ohne Testfeatures mit SIGKILL und prüft nach `erase --resume`, dass keine Quelle halb gelöscht ist. **Stand 2026-12-24 (`65995cb71`):** `erase_batch` 6/7 grün (inkl. `rest_meldet_nie_purged_und_bericht_ohne_quelle`, jetzt mit Rest unter `keys/.subjects.kdb.0.0.tmp` wegen `B-583`); `kill_waehrend_des_loeschens_wird_fortgesetzt` in Runde 5 rot wegen `B-585` (`Katalogzeilen weichen von ACT8 ab`, siehe Store-Backlog).
- Übrige L-Punkte: `contextra-engine` und `contextra-store`.

## Abgebrochene Prüfwelle 2026-12-26 (in Arbeitsbaum übernommen, Prüflauf offen)

Code aus `wt/prod-cli` (`fa03af04f`, `B-863`..`B-870`) und der Signal-Patch `prod-cli-run_stdio_until.patch` (`B-873`: `McpServer::run_stdio_until` + `shutdown_background` + `tests/mcp_signal.rs`) wurden in den Hauptarbeitsbaum übernommen und mit `AP5`/`AP6`/`AP7`/`B-765` zusammengeführt (`emit_with_code` auch auf `DropCollection`/`EraseTenant`, `held_stage` auch auf `drop_collection`/`erase_tenant`, `--confirm-keep-derived` auch in `erase --resume`-Sperre). Noch nicht übersetzt oder getestet; zentraler Build-, Test-, Clippy- und Zero-Panic-Lauf durch Orchestrator ausstehend.

Befunde aus dieser Welle (Prüflauf offen):

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-863` | P0 | `commands.rs:verify_erased`: `--proof-out` behält Prüfbericht und Exit-Code (`settle`), exportiert nur bei belegter Löschung und eindeutigem Beleg (`export_proof`). | Prüflauf | `SPEC §9.2.1`, `§9.3` | Ungeprüft |
| `B-864` | P0 | `commands.rs:{erase,delete}`: `--report`/`--proof-out` vorab gegen Datenverzeichnis und Schlüsseldatei geprüft (`check_output_path`), atomar + `sync_all` (`write_durably`), Ausgabe/Exit-Code bleiben bei Schreibfehler erhalten (`settle`). | Prüflauf | `SPEC §9.2.1`, `§9.3` | Ungeprüft |
| `B-865` | P0 | `lib.rs:parse_erase`: `erase --resume` weist `--report`, `--stage`, `--reason`, `--cascade`, `--keep-derived`, `--confirm-keep-derived`, `--collection` ab (`new_job_only`). | Prüflauf | `SPEC §9.2.1`, `§9.3` | Ungeprüft |
| `B-866` | P1 | `commands.rs`/`main.rs`: `erase`/`delete`/`verify-erased --bytes` legen kein Datenverzeichnis an (`require_data_dir`, `resolve_existing_data_dir`); `--bytes` prüft `files_scanned > 0` und leere `hardlinked_files`. | Prüflauf | `SPEC §9.2.1`, `§9.3` | Ungeprüft |
| `B-867` | P1 | `commands.rs:{erase,drop_collection,erase_tenant,purge,verify_erased}`: `LegalHold`/`Restricted` liefert Exit `10` (`held_stage`, `legal_hold`). | Prüflauf | `SPEC §9.2.1`, `§9.3` | Ungeprüft |
| `B-868` | P1 | `main.rs`: alle `println!`/`print!`/`eprintln!` durch `emit`/`emit_with_code`/`complain`/`print_info` ersetzt (`SPEC §4 R-1`). | Prüflauf | `SPEC §9.2.1`, `§9.3` | Ungeprüft |
| `B-869` | P2 | `commands.rs:{verify_proof,load_pubkey}`: Fremddateien begrenzt gelesen (`read_bounded`, 64 KiB / 1 KiB). | Prüflauf | `SPEC §9.2.1`, `§9.3` | Ungeprüft |
| `B-870` | P2 | `output.rs`: `verify-proof` meldet `stage=restricted` bei `LegalHold`-Flag; `doctor` bindet `healthy` an `code == 0` (`format_doctor_checked`); Steuerzeichen maskiert (`printable`). | Prüflauf | `SPEC §9.2.1`, `§9.3` | Ungeprüft |
| `B-871` | P2 | `main.rs`: `doctor`, `ingest`, `search` auf einem vertippten `--data-dir` legen einen leeren Store an; `doctor` meldet ihn `healthy=true`. `e2e` erwartet für `doctor` auf nicht anlegbarem Pfad Exit 1, die Änderung braucht eine Vertragsentscheidung. | Entscheidung | `SPEC §9.3` | Statisch geprüft |
| `B-872` | P2 | `verify-proof` bindet den Beleg nicht an Quelle oder Löschauftrag (`subject_hash` braucht den Installationsschlüssel); `verify-erased` meldet bei `LegalHold` in den Ausnahmen weiter `stage=purged` (CLI setzt nur Exit 10). Beides braucht die Fassade bzw. Engine. | `engine` | `L-7`, `L-8` | Statisch geprüft |
| `B-873` | P2 | `contextra mcp` beendet bei `SIGTERM`/`SIGINT` geordnet über `McpServer::run_stdio_until` samt `shutdown_background` (`src/mcp.rs`, `src/main.rs`, `tests/mcp_signal.rs`, `README.md`). | Prüflauf | `INV-MCP-1` | Ungeprüft |
