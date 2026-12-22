# Backlog: `contextra-e2e`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-e2e --locked` (mit `--features acceptance`), danach `cargo clippy` nur für dieses Crate (`-p contextra-e2e`).
- **Änderungen wirken auf:** der Release-Freigabe.
- **Neue Kennungen:** `B-1000` bis `B-1049`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-1002` | P2 | E2E-Abnahmetests für `verify-proof` (externer Ed25519-Verifier), `LegalHold` → `EraseStage::Restricted` (Exit `10` / `ErasureException::LegalHold`), HPKE-Export/Import-Roundtrip und eindeutige CLI-Semantik (`delete` Retire vs. `erase --stage purged`) ergänzen. | `B-851` | `D-203` | Soll |
| `B-1003` | P2 | Abnahme der Löschkette: Kanarien-Bytes je Feld über Fassade, CLI und MCP, Absturz an jeder Schreib- und Entfernungsstelle, Gegenprobe rot. Ablauf: `target/reports/loeschkette/vertrag.md` §5 und `D-222`; die Matrix gehört nach `contextra-engine/tests/erase_crash.rs`. | `B-854`, `B-804` | `D-222` | Soll |

## Wissen für Änderungen

- Läuft nur mit `--features acceptance` gegen `target/release/contextra`. Ohne das Feature läuft kein Test.
- Vorher bauen: `tools/cc/iso.sh cargo build --release --locked -p contextra-cli`.
