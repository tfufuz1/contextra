# STATUS.md — `contextra-mvcc` (Live-Board)

> **Stand:** 2026-12-03 · **Basis-HEAD:** `abd2b820e` (+ `WP-01`) · **Ring / Klasse / Reife:** Ring 0 / Klasse B / `stable`
> **Normative Basis:** `docs/SPEC.md` (MSA v3.2 – Final, inkl. `E-34`: §3.1, §4 `R-5`/`R-9`, §6.3–§6.4, §7.2, §8.1, §9), `docs/implement/contextra-mvcc-implementierungsspezifikation.md`. Details: [`PLAN.md`](PLAN.md).

## 1. Gesamtstand
- **Phase:** `WP-01` abgeschlossen; `WP-02a` (Loom-Build) und `WP-02b` (6 neue Loom-Modelle, 8 gesamt PASS) erledigt; Rest von `WP-02`–`WP-05` offen. Gate am 2026-12-03: `./scripts/verify.sh -p contextra-mvcc --nextest` Exit 0 (129/129 nextest, 1 Doctest), `cargo clippy --all-targets -D warnings` Exit 0.
- **Hinweis:** Die folgenden Evidenz- und Befundzeilen stammen vom `HEAD 7c4f50b80` und wurden in diesem Zyklus nicht neu verifiziert.
- **Evidenz (`evidence/bench-20261201T030735Z-868a64362/`):**
  - `stress__mvcc`: **`PASS`** (`summary.md:174`, `results.csv:47`, `045_stress__mvcc.log`) — **129 Tests × 7 Läufe**, `0` rot, `0` flaky, `0` Hang/Timeout/Crash (`203,5 s`).
  - `build__mvcc__mvcc_bench`: **`PASS`** (`56,3 s`, `results.csv:14`).
  - `bench__mvcc__mvcc_bench`, `loom__mvcc`, `san__tsan__mvcc`: **`ABGEBROCHEN`** (Benutzer-Abbruch / Swap-Gate `939 MiB`).
  - `unsafe = 0` (`037_unsafe_inventar.log:11`, `#![forbid(unsafe_code)]` in `src/lib.rs:77`).
  - `panic_flaeche` (`G-04`): der damalige einzige Treffer (Doctest `src/lib.rs`) ist behoben; der Scanner wurde nicht erneut ausgeführt.
  - Test-Targets: `autotests = false`, 2 `[[test]]`-Binaries (`integration`, `loom_snapshot_registry`).
- **Offene Verifikations- & Code-Befunde am `HEAD 7c4f50b80`:**
  - `M-1`–`M-12` (`ssi.rs`, `seq_log.rs`, `snapshot.rs`) sowie `B-1`–`B-5` (`benches/mvcc_bench.rs`) aus `docs/implement/contextra-mvcc-implementierungsspezifikation.md` sind am `HEAD 7c4f50b80` weiterhin offen (insbesondere Soundness-Lücke `M-2` in `merge_adjacent_buckets`+`remove_from_seq` und Sentinel-Pruning `M-1`).
  - `tx_buffer.rs`: `StagedOpSize` für `Bytes`/`(Bytes, Bytes)` fehlt, `stage_kv` trägt vor `stage` in `key_shards` ein (`:778-805`), `reap_orphans_kv` fehlt, `tx_buffer.rs:42-45` & `ssi.rs:36-40` nutzen `parking_lot`/`std::sync` direkt statt `contextra-sync`.
- **Aktive Blocker:** keine. Loom-Build läuft (`--cfg contextra_loom`, 2 Registry-Modelle PASS, 2026-12-03); `bench`/`tsan` stehen für `R4.1` aus.

## 2. Work-Package-Board
| WP-ID | Titel | Status | Owner/Lock | Berührte Dateien (Kurz) | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|
| `WP-01` | Test-Binary-Konsolidierung (`R0.1`, `R-9`, `G-04`) | **DONE** | – | `Cargo.toml`, `src/lib.rs` (Doctest, Doku), `src/snapshot.rs` (Doku) | – | – |
| `WP-02` | `TxBuffer` `Bytes`/`(Bytes, Bytes)`, atomares `stage_kv`, `reap_orphans_kv` & `contextra-sync` + Loom (`R1.2`) | **TODO** | – | `src/tx_buffer.rs`, `src/ssi.rs` (`contextra_sync`), `tests/loom_*`, `tests/tx_buffer_*` | `WP-01` | `StagedOpSize` für `Bytes`/`(Bytes, Bytes)`, `stage` vor `track_key_stage`, `reap_orphans_kv`, `TxBuffer`-Loom |
| `WP-03` | SSI Soundness (`M-1`–`M-3`), `forget_range`/`Registration` (`M-4`,`M-9`), `CommittedWrites` v2 (`M-5`–`M-12`) & `R1.1`-Sync | **TODO** | – | `src/ssi.rs`, `src/seq_log.rs`, `src/snapshot.rs`, `tests/` (`WP-M0`, Loom) | `WP-02`, `R1.1` (`types`) | Phase A (`WP-M0` + `seq_lo..=seq_hi`) zuerst, danach `forget_range`/`Registration`, dann v2 + Loom |
| `WP-04` | `ReadSet::record_prefix` (`S-05`), Oracle-Proptest & 6 stationäre Benches (`R2.1`, `B-1`–`B-5`) | **TODO** | – | `src/ssi.rs`, `benches/mvcc_bench.rs`, `tests/ssi_determinism_proptest` | `WP-03` | `validate_range_reads` auf `by_seq`, 100k-Oracle-Proptest, `mvcc_bench.rs` ersetzen |
| `WP-05` | `SnapshotRegistry::try_register`-Audit & `PinGuard`-Vertrag (`R2.4`, `§7.2`) | **TODO** | – | `src/snapshot.rs`, `tests/loom_snapshot_registry.rs`, `tests/snapshot_*` | `WP-02` | Audit `register`/`pin` in `checkpoint`/`store`/`engine`, `PinGuard`-Vertrag & Loom erweitern |

## 3. Offene Übergaben / Handoff-Notizen
- `[2026-12-01] [Implementer] [HEAD 7c4f50b80]:` `PLAN.md` und `STATUS.md` mit Evidenz aus `bench-20261201T030735Z-868a64362` (`stress__mvcc` 129×7 PASS, `038_panic_flaeche` `unwrap=1` in `lib.rs:70`, `unsafe=0`, `20 Ziele`), `docs/SPEC.md` (MSA v3.2 + `E-34`) und `docs/implement/contextra-mvcc-implementierungsspezifikation.md` (`M-1`–`M-13`, `B-1`–`B-5`) synchronisiert.
- `[2026-12-01] [Handoff → contextra-store (`R1.2`/`R2.1`)]:`
  - **`M-1` (`compaction.rs:266-273`):** `min_for_compaction(visible_seq)` statt `u64::MAX`-Sentinel übergeben.
  - **`M-9` (`write.rs:783`):** Commit-Pfad von 7× `forget_from` auf `validate_and_register` + RAII-`Registration` (`WP-03`) und `TxBuffer<(Bytes, Bytes)>` (`WP-02`) umstellen.
  - **`S-05` (`scan_prefix_tracked`):** `ReadSet::record_prefix` aktiv aufrufen (`WP-04`).
- `[2026-12-01] [Handoff → contextra-checkpoint / contextra-engine (`R2.4`, `§7.2`)]:`
  - `crates/contextra-checkpoint/src/hardlink_cloner.rs:51-53` nutzt noch unbegrenztes `SnapshotRegistry::register(seq_no)` statt `try_register`.
  - `crates/contextra-engine/src/collection/search/checkpoint.rs:22-106` (`CheckpointPinGuard`) ↔ `crates/contextra-store/src/lsm/ops/maintenance.rs:20-28` (`pin_checkpoint(seq)`/`unpin_checkpoint(seq)`) beim `PinGuard`-Audit (`WP-05`) gegen `SnapshotRegistry::pin`/`unpin`-Limits & Leak-Schutz prüfen.
- `[2026-12-01] [Handoff → Repo-Hygiene (`M-13`)]:` `crates/contextra-mvcc/AGENTS.md` (außerhalb dieses Edit-Scopes) bei nächster Berührung an den neuen `PLAN.md`-Zuschnitt (`WP-01`–`WP-05`, `M-1`–`M-12`, Verweis auf `docs/implement/contextra-mvcc-implementierungsspezifikation.md`) angleichen.
