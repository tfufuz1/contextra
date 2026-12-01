# STATUS.md — `contextra-graph` (Live-Board)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.0, HEAD `a4dfa1e79`).
> Pflege-Regeln → `AGENTS.md` §3. Erledigte Details werden zu einer Zeile verdichtet.

## 1. Gesamtstand
- **Phase:** MSA v3.0 Abgleich abgeschlossen; **0/10 WPs** umgesetzt.
- **Letzter verifizierter Build-/Test-Stand:** `049_stress__graph.log` zeigte 3 rote Release-Tests (`R-03c`); statischer Audit identifizierte 3 produktive `.expect()`-Stellen in `src/csr/inner/cow.rs:176,183,283` (`R-1`).
- **Aktive Blocker:** 3 rote Release-Tests (`WP-01` / `R0.1`); P0-Performance/Correctness: `ppr/snapshot.rs` Rebuild (`R-03a`), 15 `Arc`-Collections in `GraphInner` (`R-03b`), 3 `.expect()` in `cow.rs` (`R-1`), Hyperedge-Reload (`WP-06`/`WP-07`).

## 2. Work-Package-Board
| WP-ID | Titel | Status | Owner/Lock | Berührte Dateien (Kurz) | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|
| `WP-01` | Release-Tests (`R-03c`), Manifest, Orphans (`R0.1`) | **TODO** | – | `Cargo.toml`, `lib.rs`, `basic_tests.rs`, `context_tests.rs`, −`contract.rs`, −`storage.rs` | – | 3 Release-Tests fixen, harte Deps |
| `WP-02` | Fehlermodell (`From<GraphError>`) | **TODO** | – | `error.rs`, `tests/error_mapping.rs` | `WP-01` | `From`-Impl schreiben |
| `WP-03` | Zero-Copy-PPR (`R-03a`) & Determinismus (`R2.4`) | **TODO** | – | `ppr/**` (`snapshot.rs`), `traversal.rs`, `community.rs`, `percolation.rs` | `WP-01` | `compute_ppr_at` auf Zero-Copy-View |
| `WP-04` | Base+Delta (`R-03b`), `cow.rs` 0-Panic (`R-1`), Keys | **TODO** | – | `csr/inner/**` (`cow.rs`, `mod.rs`), `csr/keys.rs`, `csr/graph_write/*` | `WP-01` | 3 `.expect()` raus, Staging trennen |
| `WP-05` | Commit, Rollback, `remove_entity` | **TODO** | – | `csr/graph_index/*`, `csr/graph_read/mod.rs` | `WP-04` | Wartet auf `WP-04` |
| `WP-06` | Loader, Keyspace (`key_prefix`), Recovery | **TODO** | – | `csr/graph_persist.rs`, `fuzz/**` | `WP-04` | Wartet auf `WP-04` |
| `WP-07` | Hyperedge-/Cascade-Durability & Atomic IDs | **TODO** | – | `hyperedge.rs`, `cascade.rs`, `csr/graph_write/{hyperedge,tombstone}.rs` | `WP-04` | Wartet auf `WP-04` |
| `WP-08` | Rückbau ~4,9k LOC (`D-33`/`D-34`) & `bincode` (`R-7`) | **TODO** | – | `Cargo.toml`, `lib.rs`, −11 tote Module (`D-33`) + −`purger.rs` | `WP-05,06,07` | Wartet auf `WP-05..07` |
| `WP-09` | Loom & Lock-Order-Stress | **TODO** | – | `tests/loom_snapshot_commit.rs`, `tests/lock_order_stress.rs` | `WP-05,07,08` | Wartet auf `WP-08` |
| `WP-10` | Indexing-Lint (`[]` → `.get()`) & Doku-Sync | **TODO** | – | Restdateien, `*.md` | alle | Abschluss-Sweep |

## 3. Offene Übergaben / Handoff-Notizen
- `[2026-12-01] [principal-eng] [MSA-v3.0]`: `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md` und `AGENTS.md` auf `docs/SPEC.md` (MSA v3.0) aktualisiert. `GraphErasure` (`X-05`) entfällt durch `D-34`; ~4,9k LOC tote Module (`D-33`) in `WP-08` zum Rückbau eingeplant; `R-03a..c` (`ppr/snapshot.rs`, 15 `Arc`-Collections, 3 Release-Tests + 3 `.expect()` in `cow.rs`) in `WP-01`/`WP-03`/`WP-04` verankert.
- `[2026-12-01] [principal-eng] [WP-04/06/07 → contextra-engine]`: Nach `WP-04/06/07` muss `contextra-engine` (`collection/relate.rs:177`, `contextra_impl/collections.rs`, `maintenance.rs`) auf kanonischen Hyperedge-Key, `key_prefix` und `load_core` adaptiert werden.
