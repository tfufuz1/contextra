# TASKS.md — contextra-db (Shim, wird aufgelöst — `D-28`)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis-HEAD:** `ffd75a6b0` · **Evidenz:** `evidence/bench-20261202T011303Z-b792f7f32/` · Quelle: `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` · Normen: `docs/SPEC.md` §3/§4/§7.6/§9, `docs/ENTSCHEIDUNGEN.md` · **Detail-Spezifikation:** [`PLAN.md`](PLAN.md) §4/§5 · Leseweg: `AGENTS.md` → `TASKS.md` → `PLAN.md` → `src/`.
>
> **Pflegeregeln:** ein Paket je Zyklus · nach grünem Gate Paket entfernen + `PROGRESS.log` · Rot-vor-Grün · neue Befunde zuerst hier eintragen.

---

## §1 Verifizierter Ist-Stand
- `src/` = 2 089 LOC (`homeostat`, `multistep`, `pid_latency_controller`, `volatile_vault` mit `vault_*.inc`, `lib.rs`) — Shim + tote Module; **45 Testdateien** (`tests/`), `autotests = false`, 2 `[[test]]`.
- **Rote Tests (Lauf 1: 14 FAIL + 1 TIMEOUT; Lauf 2: 13 FAIL + 1 TIMEOUT / 156):** `test_drop_removes_all_data`, `test_insert_backpressure_when_pressure_critical` (nur Lauf 1), `test_open_dimension_mismatch_fails`, `test_hybrid_search_with_pathrag_strategy`, `test_vector_deleted_process_killed_before_document_tombstone`, `test_drop_collection_frees_storage`, `test_drop_collection_removes_all_data`, `supersedes_cascading_tombstone_test` (3×: `ignores_superseded_edges`, `retained_after_db_reopen`, `triggers_edge_tombstone`), `truncation_filter_recall_test` (3×: `hybrid_search_with_query_recall_10k_selective`, `search_with_filter_expr_recall_10k_selective`, `unselective_filter_performance_regression`), `test_txid_boundary_hardening`, TIMEOUT `prop_e2e_search_bounded_by_k` (180 s).
- **Build-Brüche `B-03`** (`diskann_collection_fallback.rs`) am HEAD **behoben** (`cargo check --workspace --all-targets` grün, DiskANN entfernt).
- Clippy 6 Fehler (`Instant::now` 3×, `HashSet`, Cast).

## §2 Offene Arbeitspakete

- [ ] **`WP-DB-01` (`F3.1`) — Test-Triage, Migration, Rotfälle**
  - **Depends on:** `engine` `WP-00b`/`WP-13` · **Scope:** `tests/**` → `crates/contextra/tests/` (≤ 6 Binaries)
  - **Spezifikation:** Jeder Test wird in genau eine Kategorie eingeordnet und im PR-Text tabelliert: (a) **migrieren** (gegen `contextra`/`engine`-API), (b) **löschen** (testet entfernte Shim-/Vault-/PID-Funktion; Löschung nur mit Begründung, Abdeckung bleibt in anderem Test), (c) **Bug** (rot wegen Produktfehler ⇒ Fix im Besitzer-Crate). Zuordnung der roten Tests: `test_drop_*` → `engine` `WP-00b`; `supersedes_cascading_tombstone_*` + `truncation_filter_recall_test` + `graph_hybrid_search` → `engine` `WP-13` (Snapshot-treues supersedes, `FilterIndex`, Anchors); `test_open_dimension_mismatch_fails` → Dimension beim Open gegen Manifest prüfen (`Err(DimensionMismatch)`); `test_vector_deleted_process_killed_before_document_tombstone` → Reconcile beim Open (SPEC §5 Abs. 1); `test_txid_boundary_hardening` → `TxId`-Grenzen (0, `u64::MAX`) typisierte Fehler; `prop_e2e_search_bounded_by_k` → Laufzeit durch kleinere Case-Zahl/Datenmenge bändigen **und** Eigenschaft `|results| ≤ k` erhalten.
  - **Gate:** alle migrierten Tests grün unter `contextra`.

- [ ] **`WP-DB-02` (`F3.1`) — Konsumenten umhängen** · **Spezifikation:** `contextra`, `contextra-bench`, `contextra-mcp` auf `contextra-engine`/`contextra`; `QueryRewriter` direkt. **Gate:** `cargo check --workspace --all-targets`.

- [ ] **`WP-DB-03` (`F3.1`) — Crate entfernen** · **Spezifikation:** `crates/contextra-db/` löschen, Workspace-`members`, `capabilities.toml:270`, `docs/SPEC.md` §3.1 + Anhang A (Regel 2, drei synchrone Änderungen), `tests/arch` `RING_TABLE`. Tote Module (`volatile_vault`, `homeostat`, `multistep*`, `pid_*`): vor Löschung `rg`-Nutzungsnachweis; genutzte Logik (`multistep`/Query-Rewriter) nach `engine` verschieben. **Gate:** `./scripts/verify.sh --workspace`; `tests/arch` grün.

## §3 Handoffs
- **Wartet auf:** `engine` `WP-13`/`WP-00b`. **Liefert an:** `contextra`.
