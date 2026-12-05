# PLAN — `tests/arch` (`contextra-arch-tests`)

> Rev. 9 · Stand 2026-12-05 · HEAD `ad9f3cd99` · Tooling
> Norm: `docs/SPEC.md` §3.1, §4 `R-2`; `capabilities.toml`; `D-66`, `D-72`, `D-73`, `D-77`. Alte Fassung: `git show ad9f3cd99:tests/arch/PLAN.md`.

## Auftrag

Statische Gates über den Workspace: Ringe, erlaubte Kanten, Unsafe-Inseln und die Rev.-9-Verbote. Paketname `contextra-arch-tests`.

## Gates

| ID | Prüfung | Seit |
| --- | --- | --- |
| AR-1 | Kanten nur laut `capabilities.toml` `may_depend_on`, keine Zyklen, Tooling-Crates nie als normale Abhängigkeit | bestehend |
| AR-2 | `unsafe` nur in `contextra-sys`/`contextra-simd`; sonst `#![forbid(unsafe_code)]`; jeder Block mit `// SAFETY:` | bestehend |
| AR-3 | Ring 0 ohne `tokio` und ohne `futures::executor::block_on` | `V5` |
| AR-4 | Kein `u64::MAX` als Sequenz im Query-Pfad (`engine/src/search`, `vector`, `text`, `graph`) | `V1` |
| AR-5 | Keine Umwandlung `TxId` ↔ `CommitSeq` | `V1` |
| AR-6 | `contextra-graph` ist in `engine`/`contextra`/`cli` `optional = true` | `V5` |
| AR-7 | Aufgelöste Crates (`db`, `mvcc`, `sync`, `rank`, `checkpoint`) sind weder Member noch Kante, sobald ihr Paket fertig ist | `F3.1`, `V1`, `V3`, `V4` |

## Arbeit

| ID | Inhalt | Gate |
| --- | --- | --- |
| `WP-ARCH-01` | Veralteten Kopfkommentar ersetzen; AR-1 prüft Kanten, nicht nur Ringzahlen; AR-2 prüft echte Header; `tests/arch` fest in CI und `verify.sh` | `cargo test -p contextra-arch-tests --locked` |
| `WP-ARCH-02` | `RING_TABLE`/`ALLOWLIST` je Rückbau-PR synchron (u. a. `("contextra-text", "tokio")` raus); Ring 2: `contextra-ingest`, `contextra-infer-http` aufnehmen (`contextra-infer-onnx` entfernt, `E-52`) | 0 Verstöße |
| `F4-07` | Loader erfasst alle Abhängigkeitsarten (dev/build/target) und `benchmarks/*`; Selbstbezüge keine Kante; Ausnahmeliste mit Begründung und Ablauf (`2027-04-30`), abgelaufene Ausnahmen rot. Befunde: 12 Ring-Kanten, 7 Capability-Kanten, siehe `ALLOWLIST` | `cargo test -p contextra-arch-tests --locked`; Rot-Proben: Dev-Kante in `contextra-types` und entfernte Dev-Tabelle im Loader |
| `V1-AR`, `V5-AR` | AR-3…AR-7 einführen, jedes Gate einmal absichtlich brechen (`R-12`) | roter Lauf im PR-Bericht |
