# AGENTS.md — `contextra-mvcc`

> Crate-spezifische Anweisungen. Ergänzen `/AGENTS.md` und `/CLAUDE.md`. Bei Widerspruch gilt die Rangfolge aus `docs/SPEC.md` §2: Norm → `capabilities.toml` → Code am HEAD → Detaildokumente.

| Merkmal | Wert |
| --- | --- |
| Pfad | `crates/contextra-mvcc` |
| Ring / Klasse | Ring 0 / B |
| Reife (Manifest) | stable |
| Unsafe | nein (Workspace-Lint `unsafe_code = deny`) |
| Interne Abhängigkeiten (Obergrenze, Manifest) | `contextra-ports`, `contextra-sync`, `contextra-types` |
| Features (`Cargo.toml`) | – |
| Detailspezifikation | `docs/contextra-mvcc — Ist-Analyse und Soll-Spezifikation.md` |
| Testbefehl | `cargo test -p contextra-mvcc --locked` |

## Zweck und Module
`seq_log`, `snapshot`, `tx_buffer`, `ssi` (Validator mit Coarsening), `lib`.

## Fachliche Schwerpunkte
Write-Skew- und Phantom-Erkennung, Snapshot-Garbage-Collection, Lock-Ordnung, Loom-Modelle für Interleavings, Property-Tests mit proptest.

## Harte Regeln
- Kein Tokio und keine Async-Abhängigkeit. Die Crate bleibt synchron nutzbar.
- Die SSI-Entscheidung ist deterministisch (Test `ssi_determinism_proptest`). Keine Abhängigkeit von Hash-Reihenfolge oder Systemzeit.
- Jede Änderung an Lock-Reihenfolge oder Snapshot-Registrierung braucht einen Loom-Test (Muster `tests/loom_snapshot_registry.rs`).
- Das Byte-Budget des `TxBuffer` ist eine Sicherheitsgrenze. Verletzungen werden typisiert abgelehnt.
- `tests/history_anomaly_checker.rs` ist die Referenz für Anomaliefreiheit. Neue Pfade werden dagegen geprüft.

## Verifikation
- `cargo test -p contextra-mvcc --locked`
- `RUSTFLAGS="--cfg loom" cargo test -p contextra-mvcc --test loom_snapshot_registry --locked`
- `cargo bench -p contextra-mvcc`

## Optimierungsfokus
Reduktion der Lock-Haltezeiten; Coarsening nur mit messbarem Nutzen; keine Allokationen im Commit-Pfad.

## Bekannte Befunde
- Keine am HEAD offen.
