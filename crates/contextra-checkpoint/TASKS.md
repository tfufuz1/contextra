# TASKS.md — contextra-checkpoint (Ring 1)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis-HEAD:** `ffd75a6b0` · **Evidenz:** `evidence/bench-20261202T011303Z-b792f7f32/` · Quelle: `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` · Normen: `docs/SPEC.md` §4/§9, `docs/ENTSCHEIDUNGEN.md` · **Detail-Spezifikation:** [`PLAN.md`](PLAN.md) §5 · Leseweg: `AGENTS.md` → `TASKS.md` → `PLAN.md` → `src/`.
>
> **Pflegeregeln:** ein Paket je Zyklus · nach grünem Gate Paket entfernen + `PROGRESS.log` · Rot-vor-Grün · neue Befunde zuerst hier eintragen.

---

## §1 Verifizierter Ist-Stand
| Befund | Status | Beleg |
| --- | --- | --- |
| `D-08` Hardlink-Cloner | **OFFEN:** `HardlinkCloneResult::wal_tail_offset` immer `None` (Feld `:138`); klont `.tmp`-Dateien (Filter `ext ∈ {sst, tmp}`, `:223`); `sync_all`/`sync_dir` fehlen; `#[cfg(feature = "mvcc")]`-Blöcke (`:50-60`) toter/inkonsistenter Pfad (`SnapshotPinner for Arc<SnapshotRegistry>` ruft `register`); kein Index-Rebuild-Restore-Vertrag | `src/hardlink_cloner.rs:50-60,125-138,163-223` |
| Panic-Fläche | 79 (61 `unwrap`, 15 `expect`, 3 `panic!`) | `logs/037` |
| Stress | PASS | Inventar §1.3 |
| Test-Hygiene | Tests schreiben 9 `*_orphaned_checkpoints.json` ins **Crate-Root** statt in ein `TempDir` (git-ignoriert via `.gitignore:33`, aber CWD-abhängig/parallelitätsanfällig) | `ls crates/contextra-checkpoint/` |

## §2 Offene Arbeitspakete

- [ ] **`WP-04` (`F1.5`/`S-07`) — Hardlink-Cloner & Restore-Vertrag**
  - **Scope:** `src/hardlink_cloner.rs`, `src/{checkpoint,restore}*.rs`, `tests/` · **Depends on:** `contextra-sys` `WP-02` (`sync_dir`)
  - **Spezifikation:**
    1. **Dateiauswahl:** nur `*.sst` + `MANIFEST` (aktuelle, per Manifest referenzierte Version); `*.tmp`, `.wal`-Teile und verwaiste SSTs werden **nicht** verlinkt (Test mit Fixture-Verzeichnis voller Temp-/Waisen-Dateien).
    2. **Durability:** nach Anlegen aller Hardlinks `sync_dir(ziel)`; `MANIFEST` per `write_atomic` (Temp → `sync_all` → `rename` → `sync_dir`); Reihenfolge: SSTs zuerst, MANIFEST zuletzt (Commit-Punkt). Crash-Test (`CrashVfs`): Abbruch an jeder Stelle ⇒ Checkpoint entweder vollständig gültig oder vom Recovery als Orphan erkannt und verworfen.
    3. **`wal_tail_offset`:** Wert aus dem Manifest-/WAL-Zustand zum Pin-`seq` ermitteln (`Some(offset)`), nie dauerhaft `None`; Test: Restore + WAL-Replay ab Offset reproduziert den Zustand exakt.
    4. **Cross-Device/`EXDEV`:** Fallback auf Kopie nur explizit konfiguriert (`CloneMode::{HardlinkOnly, CopyFallback}`), nie still.
    5. **Restore-Vertrag:** `restore_checkpoint` stellt LSM-Zustand her und **baut Text-/Vektor-/Graph-Indizes deterministisch aus dem LSM neu auf** (keine Index-Dateien aus dem Checkpoint vertrauen); Engine meldet `Err` bis Rebuild beendet (fail-closed).
    6. `#[cfg(feature = "mvcc")]`: toten/doppelten Block entfernen, `SnapshotPinner` eindeutig (ein Impl, Feature-Gate dokumentiert).
  - **Gate:** `./scripts/verify.sh -p contextra-checkpoint --fault`; Checkpoint-Restore-Crash-Test grün.

- [ ] **`WP-09` (`F0.5`) — Hygiene** · **Spezifikation:** Orphan-Registry-Pfad in Tests immer aus `TempDir` ableiten (kein CWD-Pfad); lokale Altdateien löschen; Test-Binaries ≤ 8. **Gate:** `ls crates/contextra-checkpoint/*.json` nach `cargo test -p contextra-checkpoint` leer.
- [ ] **`WP-P0` — Panic-Fläche 79 → 0** · **Gate:** `zero_panic_analyzer.py --crate contextra-checkpoint --fail-on-prod` Exit 0.

- [ ] **`WP-11` (`D-38`, `D-45`, `E-43`) — Bench-Validität & Erzeugungslatenz (`P-18`)**
  - **Befund:** wachsender Zustand in `benches/checkpoint_bench.rs:143-165`; 7,8 ms (1 KB) / 195 ms (100 KB) In-Memory; `restore_checkpoint` 2,3 µs unplausibel.
  - **Spezifikation:** [`PLAN.md`](PLAN.md) `WP-11` (erst Phasen-Spans, dann Fix).
  - **Gate:** 1 KB ≤ 100 µs · 100 KB ≤ 1,5 ms · Restore ≥ 50k Docs/s.

## §3 Handoffs
- **Wartet auf:** `contextra-sys` (`sync_dir`/`write_atomic`). **Liefert an:** `contextra-engine` (`restore_checkpoint` + Rebuild-Vertrag, `engine` `WP-03`).
