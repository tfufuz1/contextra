# Backlog: `contextra-e2e`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-e2e --locked` (mit `--features acceptance`), danach `cargo clippy` nur für dieses Crate (`-p contextra-e2e`).
- **Änderungen wirken auf:** der Release-Freigabe.
- **Neue Kennungen:** `B-1000` bis `B-1049`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-1002` | P2 | E2E-Abnahmetests für `verify-proof` (externer Ed25519-Verifier), `LegalHold` → `EraseStage::Restricted` (Exit `10` / `ErasureException::LegalHold`), HPKE-Export/Import-Roundtrip und eindeutige CLI-Semantik (`delete` Retire vs. `erase --stage purged`) ergänzen. | `B-851` | `D-203` | Soll |
| `B-1003` | P2 | Abnahme der Löschkette (Teilstand: Testcode fertig, noch nicht grün und uncommittet): `tests/erasure.rs` (CLI und MCP, je ungestört und mit `SIGKILL`) ist geschrieben. Offen: nach `B-758` gegen ein neu gebautes Release-Binary grün laufen lassen und Datei samt `src/lib.rs`, `Cargo.toml`, `README.md` committen. Danach bleibt die Matrix an jeder Schreib- und Entfernungsstelle (`contextra-engine/tests/erase_crash.rs`) und der Weg über die Fassade. | `B-758` | `D-222` | Statisch geprüft |

## Wissen für Änderungen

- Läuft nur mit `--features acceptance` gegen `target/release/contextra`. Ohne das Feature läuft kein Test.
- Vorher bauen: `tools/cc/iso.sh cargo build --release --locked -p contextra-cli`.
- `tests/erasure.rs` läuft lange (jedes Ingest des Füllkorpus von 12 MiB dauert im Release-Binary rund eine Minute, je Abbruchpunkt zwei); mit `--test-threads=1` im Hintergrund starten.
- Gesucht wird mit `str::contains`: Eine eigene Fensterschleife kostete im Debug-Testlauf über 30 CPU-Minuten.
- Befund beim Aufbau (`B-758`, Engine): Nach `contextra_compact` und Neustart lieferte die Suche nichts mehr. Er hält `b1003_cli_erase_leaves_no_canary` rot; ein Löschrest war bis dahin nicht gefunden (nur dieser Test lief bis zur Prüfung nach der Löschung).
