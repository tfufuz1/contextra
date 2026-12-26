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

## Abgebrochene Prüfwelle 2026-12-26

Arbeit auf Wunsch des Besitzers abgebrochen. Zweig `wt/prod-cli` (`fa03af04f`, Worktree `../contextra-wt/prod-cli`), **nicht in `main`**. Mitten in der Arbeit abgebrochen. Kann halbfertig sein. Die run_stdio_until-Anbindung braucht wt/prod-mcp.

Nächster Schritt: Zweig auf `main` rebasen, Tests, beide Clippy-Läufe, Zero-Panic-Lauf und Rot-Proben ausführen, erst dann integrieren.

Befunde aus dieser Welle, für `main` offen:

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-863` | P0 | `commands.rs:verify_erased`: `--proof-out` verschluckt den Prüfbericht; fehlender Beleg macht aus Exit 7 (Quelle aktiv) Exit 3 (unbekannt); Beleg einer früheren Löschung wird auch für eine nicht belegte Quelle exportiert; bei mehreren Collections wird still der erste Beleg gewählt. | Prüflauf | `SPEC §9.2.1`, `§9.3` | Ungeprüft |
| `B-864` | P0 | `commands.rs:{erase,delete}`: Scheitert `--report` nach der Löschung, fehlt die Ausgabe auf stdout und Exit 1 verdeckt 7/10. `--report`/`--proof-out` dürfen ins Datenverzeichnis (verhindert das Siegel, kann `MANIFEST` überschreiben) und auf die Schlüsseldatei zeigen (zerstört den Store). Dateien ohne `fsync`. | Prüflauf | `SPEC §9.2.1`, `§9.3` | Ungeprüft |
| `B-865` | P0 | `lib.rs:parse_erase`: `erase --resume` nimmt `--report`, `--stage`, `--reason`, `--cascade`, `--collection` an und ignoriert sie (Exit 0 ohne verlangten Bericht). | Prüflauf | `SPEC §9.2.1`, `§9.3` | Ungeprüft |
| `B-866` | P1 | `commands.rs`: `erase`/`delete` auf falschem `--data-dir` legen einen Store an (`erase --resume` meldet Exit 0); `verify-erased --bytes` meldet Exit 0 für ein fehlendes oder leeres Verzeichnis und bei Hardlinks (`SPEC §9.3`: 7). | Prüflauf | `SPEC §9.2.1`, `§9.3` | Ungeprüft |
| `B-867` | P1 | `commands.rs:{purge,verify_erased}`: `Restricted`/`LegalHold` ergibt 7 bzw. 0 statt 10 (`L-8`). | Prüflauf | `SPEC §9.2.1`, `§9.3` | Ungeprüft |
| `B-868` | P1 | `main.rs`: `println!` paniert bei geschlossenem oder vollem stdout (`SPEC §4 R-1`). | Prüflauf | `SPEC §9.2.1`, `§9.3` | Ungeprüft |
| `B-869` | P2 | `commands.rs:{verify_proof,load_pubkey}`: unbegrenztes `std::fs::read` auf Fremdpfade. | Prüflauf | `SPEC §9.2.1`, `§9.3` | Ungeprüft |
| `B-870` | P2 | `output.rs`: `verify-proof` nennt `LegalHold`-Belege nicht als `restricted`; `doctor` meldet `healthy=true` bei Exit 7; Treffertext und Pfade gehen mit Steuerzeichen ans Terminal. | Prüflauf | `SPEC §9.2.1`, `§9.3` | Ungeprüft |
| `B-871` | P2 | `main.rs`: `doctor`, `ingest`, `search` auf einem vertippten `--data-dir` legen einen leeren Store an; `doctor` meldet ihn `healthy=true`. `e2e` erwartet für `doctor` auf nicht anlegbarem Pfad Exit 1, die Änderung braucht eine Vertragsentscheidung. | Entscheidung | `SPEC §9.3` | Statisch geprüft |
| `B-872` | P2 | `verify-proof` bindet den Beleg nicht an Quelle oder Löschauftrag (`subject_hash` braucht den Installationsschlüssel); `verify-erased` meldet bei `LegalHold` in den Ausnahmen weiter `stage=purged` (CLI setzt nur Exit 10). Beides braucht die Fassade bzw. Engine. | `engine` | `L-7`, `L-8` | Statisch geprüft |
| `B-873` | P2 | `contextra mcp` endet bei `SIGTERM`/`SIGINT` ohne `close()`. Umstellung auf `McpServer::run_stdio_until` samt `shutdown_background` liegt als Patch `contextra-wt/prod-cli-run_stdio_until.patch`; README nennt dann auch `CONTEXTRA_MCP_AUDIT_KEY_FILE`. | Merge `wt/prod-mcp` | `INV-MCP-1` | Ungeprüft |
