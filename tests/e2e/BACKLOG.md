# Backlog: `contextra-e2e`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-e2e --locked` (mit `--features acceptance`), danach `cargo clippy` nur für dieses Crate (`-p contextra-e2e`).
- **Änderungen wirken auf:** der Release-Freigabe.
- **Neue Kennungen:** `B-1000` bis `B-1049`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-1002` | P2 | E2E-Abnahmetests für `verify-proof` (externer Ed25519-Verifier), `LegalHold` → `EraseStage::Restricted` (Exit `10` / `ErasureException::LegalHold`), HPKE-Export/Import-Roundtrip und eindeutige CLI-Semantik (`delete` Retire vs. `erase --stage purged`) ergänzen. | `B-851` | `D-203` | Soll |
| `B-1003` | P2 | Abnahme der Löschkette, Rest: `tests/erasure.rs` ist grün (2026-12-24, fünf Tests, `D-226`). Offen: Matrix an jeder Schreib- und Entfernungsstelle (`contextra-engine/tests/erase_crash.rs`), Weg über die Fassade, verschlüsselt über MCP, Vektoren und Ableitungen. | — | `D-222`, `D-226` | Verifiziert |

## Wissen für Änderungen

- Läuft nur mit `--features acceptance` gegen `target/release/contextra`. Ohne das Feature läuft kein Test.
- Vorher bauen: `tools/cc/iso.sh cargo build --release --locked -p contextra-cli`.
- `tests/erasure.rs` läuft lange (jedes Ingest des Füllkorpus von 12 MiB dauert im Release-Binary rund eine Minute, je Abbruchpunkt zwei); mit `--test-threads=1` im Hintergrund starten.
- Gesucht wird mit `str::contains`: Eine eigene Fensterschleife kostete im Debug-Testlauf über 30 CPU-Minuten.
- Verschlüsselt ist eine Bytesuche ohne Aussage; dort prüft der Test Beleg, `basis` und Suche (`D-226`).
