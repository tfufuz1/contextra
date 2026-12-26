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
