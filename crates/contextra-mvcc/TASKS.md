# TASKS.md — contextra-mvcc (Ring 0 / `#![forbid(unsafe_code)]`)

> **Stand:** 2026-12-02 · **Basis-HEAD:** `ffd75a6b0` · **Evidenz:** `evidence/bench-20261202T011303Z-b792f7f32/` · Quelle: `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` · Normen: `docs/SPEC.md` §4/§9, `docs/ENTSCHEIDUNGEN.md` · **Detail-Spezifikation:** [`PLAN.md`](PLAN.md) §5 · Leseweg: `AGENTS.md` → `TASKS.md` → `PLAN.md` → `src/`.
>
> **Pflegeregeln:** ein Paket je Zyklus · nach grünem Gate Paket entfernen + `PROGRESS.log` · Rot-vor-Grün · neue Befunde zuerst hier eintragen.

---

## §1 Verifizierter Ist-Stand
| Befund | Status | Beleg |
| --- | --- | --- |
| `B-06` Loom-Build `E0658` | **OFFEN:** `self: &Arc<Self>`-Receiver (`SnapshotRegistry::{try_register,try_register_at,register,register_for_tenant,register_at,…}`) sind mit `contextra_sync::Arc` (= `loom::sync::Arc` unter `--cfg loom`) nicht stabil (`arbitrary_self_types`); zusätzlich 2× `E0308` ⇒ `loom__engine` & `loom__store` brechen bereits beim Kompilieren von `contextra-mvcc` | `src/snapshot.rs:266-398`, `logs/101..108_loom__*.log` |
| `B-06` `loom__mvcc` `E0432` | **OFFEN:** `--cfg loom` aktiviert **tokios eigenes** `cfg(loom)` (`unresolved import crate::sync::AtomicWaker`); Workspace setzt `check-cfg = ['cfg(loom)']` (`Cargo.toml:113`) | `Cargo.toml:27-33`, `logs/…loom__mvcc.log` |
| Clippy | **1 Fehler** `indexing_slicing` in `tests/integration` | `clippy_by_crate.csv` |
| TSan | **PASS** (129 Tests) | Inventar §1.3 |
| Panic-Fläche | 1 `unwrap` | `logs/037_panic_flaeche.log` |

## §2 Offene Arbeitspakete

- [ ] **`WP-02a` (`R1.2`) — Loom-Build reparieren (`B-06`)**
  - **Scope:** `src/snapshot.rs`, `src/**` (Importe `contextra_sync`), `Cargo.toml`, `tests/loom_snapshot_registry.rs`, Workspace-`Cargo.toml` (`check-cfg`), `crates/contextra-sync`, `tools/contextra_bench_all.py` (RUSTFLAGS)
  - **Spezifikation:**
    1. **Receiver:** `SnapshotRegistry` wird zu dünnem Handle `struct SnapshotRegistry { inner: Arc<Inner> }` (`Clone`); alle Methoden nehmen `&self`; `SnapshotGuard` hält `Arc<Inner>` (geklont aus `self.inner`). Keine `self: &Arc<Self>`-Receiver mehr. Bestehende Aufrufe auf `Arc<SnapshotRegistry>` kompilieren unverändert (Auto-Deref). Falls Workspace-Konsumenten `Arc<SnapshotRegistry>` brauchen: `Arc::new(registry)` bleibt gültig.
    2. **Loom-Cfg:** eigenes Cfg `contextra_loom` statt `loom` (`RUSTFLAGS="--cfg contextra_loom"`), damit tokio/andere Fremd-Crates nicht in ihren Loom-Modus kippen. `contextra-sync`: `#[cfg(contextra_loom)]` ↔ `loom::sync`; `[target.'cfg(contextra_loom)'.dependencies] loom`; `check-cfg` im Workspace auf `cfg(contextra_loom)` erweitern; Runner (`loom__*`-Schritte) und CI-Env anpassen. Loom-Tests setzen `LOOM_MAX_PREEMPTIONS` explizit.
    3. Die 2× `E0308` (Typ-Mismatch `std::sync::Arc` vs. `contextra_sync::Arc`) durch durchgängige `contextra_sync`-Importe beheben (`rg "std::sync::(Arc|atomic)" crates/contextra-mvcc/src` = 0).
  - **Gate:** `loom__mvcc`, `loom__engine` (mvcc-Anteil kompiliert), `loom__store` (mvcc-Anteil) bauen und laufen; `./scripts/verify.sh -p contextra-mvcc`.

- [ ] **`WP-02b` (`R1.2`) — echte Loom-Modelle**
  - **Depends on:** `WP-02a` · **Spezifikation:** Modelle für (a) `SnapshotRegistry` register/drop vs. `min_active_snapshot`-Lesen (Invariante: Min niemals > aktiver Pin), (b) `CommittedWrites`-Publish vs. SSI-Validate (kein verpasster Konflikt), (c) `SequenceLog` Allokation (lückenlos, monoton). Jedes Modell importiert **Produktionscode** (keine Kopien).
  - **Gate:** `loom__mvcc` ≥ 3 Modelle PASS.

- [ ] **`WP-04` (`R2.1`) — `ReadSet::record_prefix`-Vertrag & Clippy**
  - **Spezifikation:** `tests/integration` `indexing_slicing` beheben; `record_prefix` (`S-05`) wird von `store::scan_prefix_tracked` genutzt (Phantom-Schutz: Insert in den gelesenen Prefix nach Snapshot ⇒ SSI-Konflikt; Proptest gegen Oracle). Verbleibendes `unwrap` entfernen.
  - **Gate:** `cargo clippy -p contextra-mvcc --all-targets -- -D warnings`; TSan bleibt PASS.

- [ ] **`WP-06` (`R2.1`, `D-40`, `E-43`) — Historie-unabhängige SSI-Validierung (`P-13`)**
  - **Befund:** `ssi.rs:912` (alle Buckets je Read), `ssi.rs:947` → `seq_log.rs:463-483` (Log-Vollscan je Read), `ssi.rs:982` (alle Keys je Präfix), `ssi.rs:1041-1044`; `validate_disjoint` 10/100/1000 = 0,45/6,6/97 µs. `with_sequence_log` ohne Produktionsaufrufer.
  - **Spezifikation:** [`PLAN.md`](PLAN.md) `WP-06` (präzisiert `WP-03` C / `WP-04`).
  - **Gate:** `validate_disjoint/1000` ≤ 30 µs · `ssi_validation_by_history_len` 1M/1k ≤ 2,0× und ≤ 4 µs · `ssi_commit_throughput` ≤ 250 ns.

## §3 Handoffs
- **Liefert an:** `contextra-store` (`WP-X1`: Loom-fähiger MVCC), `contextra-engine` (`PinGuard`, `WP-05`).
