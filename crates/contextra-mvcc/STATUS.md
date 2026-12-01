# STATUS.md — `contextra-mvcc`

> Kompaktes Live-Board. Lesen nach `AGENTS.md`. Details: `PLAN.md` (WP), `SPEC.md` (DEC), `API.md` (extern).

## 1. Gesamtstand
| Feld | Wert |
|---|---|
| Phase | **R0/R1 Ready** — Synchronisations- & Spec-Abgleich auf MSA v3.0/v3.1 (`docs/SPEC.md` §6) |
| Basis-HEAD | `9c751bad8` |
| Letzter verifizierter Build/Test | Keiner in dieser Doku-Aktualisierung (`docs/SPEC.md` §0) |
| Aktive Blocker | Keine innerhalb `contextra-mvcc`; `WP-01`–`WP-03` unabhängig parallelisierbar |

## 2. Work-Package-Board
| WP | Titel | Status | Owner/Lock | Berührte Dateien | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|
| WP-01 | `TxBuffer` KV-Staging-Atomizität & `Bytes`-Support | TODO | – | `src/tx_buffer.rs`, `tests/tx_buffer_byte_budget.rs`, `tests/campaign_cov_tx_buffer_reap.rs` | – | `StagedOpSize` für `Bytes` & `stage_kv`-Reihenfolge umsetzen |
| WP-02 | `SnapshotRegistry` Capacity-Audit & Loom-Erweiterung | TODO | – | `src/snapshot.rs`, `tests/loom_snapshot_registry.rs` | – | Loom-Modell für `revoke_covering_report` ergänzen |
| WP-03 | SSI `ReadSet::record_prefix` & Determinismus-Benchmark | TODO | – | `src/ssi.rs`, `benches/mvcc_bench.rs`, `tests/ssi_determinism_proptest.rs` | – | Proptest + Criterion-Bench für Prefix-SSI erweitern |

## 3. Offene Übergaben / Handoff-Notizen
- `[2026-12-01] [Principal Rust Engineer] [MSA v3.0]:` `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md` und `AGENTS.md` gemäß `docs/SPEC.md` (§6, §8.1) neu strukturiert.
- `[2026-12-01] [Principal Rust Engineer] [WP-01/S-03]:` `contextra-store` (`R1.3`) erwartet Zero-Copy-`Bytes`-Staging und aktiven Aufruf von `ReadSet::record_prefix` in `scan_prefix_tracked` (`S-05`).
