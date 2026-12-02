# TASKS.md — contextra (Fassade, Ring 3)

> **Stand:** 2026-12-02 · **Basis-HEAD:** `ffd75a6b0` · **Evidenz:** `evidence/bench-20261202T011303Z-b792f7f32/` · Quelle: `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` · Normen: `docs/SPEC.md` §4/§5/§7.2/§9, `docs/ENTSCHEIDUNGEN.md` (`D-06`, `D-28`, `D-34` Rev. 6, `D-37`) · **Detail-Spezifikation:** [`PLAN.md`](PLAN.md) §5 · Leseweg: `AGENTS.md` → `TASKS.md` → `PLAN.md` → `src/`.
>
> **Pflegeregeln:** ein Paket je Zyklus · nach grünem Gate Paket entfernen + `PROGRESS.log` · Rot-vor-Grün · neue Befunde zuerst hier eintragen.

---

## §1 Verifizierter Ist-Stand
| Befund | Status | Beleg |
| --- | --- | --- |
| `test_tdel_1` Timeout | **OFFEN:** `deletion_e2e::test_tdel_1_canary_bytes_erased_after_erase_purged` läuft in beiden Durchgängen ins 60-s-`Elapsed(())` | `tests/deletion_e2e.rs:61` |
| Clippy | 4 Fehler `doc_list_item_without_indentation` | `clippy_by_crate.csv` |
| Abhängigkeit `contextra-db` | **OFFEN:** Fassade hängt noch von `contextra-db` ab (Shim 2 089 LOC) — Ablösung `D-28` | `Cargo.toml` |
| Rotfälle, die nach `contextra/tests/` migrieren | `truncation_filter_recall_test` (3×), `graph_hybrid_search`, `dimension_validation`/`test_open_dimension_mismatch_fails`, `test_drop_*`, `supersedes_cascading_tombstone_*` (3×), `test_txid_boundary_hardening`, `prop_e2e_search_bounded_by_k` (180 s TIMEOUT) — siehe `contextra-db` | `crates/contextra-db/tests/` |

## §2 Offene Arbeitspakete

- [ ] **`WP-03` (`R0.3a`) — `test_tdel_1` (60-s-Hänger) & `drop_collection`**
  - **Depends on:** `store` `WP-E0`, `engine` `WP-00b` · **Spezifikation:** Test legt Canary-Bytes ab, `erase(Document, AwaitLevel::Purged)`, prüft per `memmem` über **alle** aktiven Contextra-Dateien (WAL, `*.sst`, `.hnsw`, `plb:`-Segmente) → heute Timeout. Vorgehen: (1) Hang mit `tokio-console`/`RUST_LOG=trace` lokalisieren (welcher Layer meldet nie `Completed`); (2) Fix im verantwortlichen Layer (nicht im Test); (3) Test erhält **Zweitdokument im selben Tenant**, das lesbar bleiben muss; (4) Timeout 60 s bleibt als Hang-Detektor, erwartete Laufzeit < 5 s. Regel 8: Test behauptet nur Entfernung aus aktiven Contextra-Dateien, nichts über SSD/Swap/Backups.
  - **Gate:** `cargo test -p contextra --test deletion_e2e` (3× stabil), `stress__contextra` 0 rot.

- [ ] **`WP-05` (`R2.4`, `D-28`) — `contextra-db` ablösen** · **Depends on:** `engine` `WP-13` (Recall-Tests), `contextra-db` `WP-DB-01..03` · **Spezifikation:** `Cargo.toml`: `contextra-db` → `contextra-engine`; `BuilderOptions`/`QueryRewriter`/`agent_memory` direkt auf Engine; migrierte Tests nach `tests/` (≤ 6 Binaries, `R-9`); `BTreeSet`-Fix (P28). **Gate:** `./scripts/verify.sh --workspace`.

- [ ] **`WP-04` (`R0.3b`/`R2.4`) — interner Chunker** · **Spezifikation:** `src/chunker.rs` (≤ 300 LOC, UTF-8/Markdown/Code, deterministisch, grenzgenau an Codepoint-Rändern; Property-Test: Rekonstruktion = Original). **Gate:** Chunker-Proptest.
- [ ] **`WP-02` (`R0.2`) — Clippy 4 → 0** (`doc_list_item_without_indentation`). **Gate:** `clippy -p contextra --all-targets -- -D warnings`.

## §3 Handoffs
- **Wartet auf:** `engine`, `contextra-db`-Auflösung. **Liefert an:** `mcp`, `contextra-bench`.
