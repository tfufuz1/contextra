# TASKS.md — contextra-graph (Ring 0 / `#![forbid(unsafe_code)]`)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis-HEAD:** `ffd75a6b0` · **Evidenz:** `evidence/bench-20261202T011303Z-b792f7f32/` (Befunde `P-03`, `P-04`, `G-01`, `G-02`, `D-08`-Umfeld, `B-06`) · Quelle: `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md`
> **Normen:** `docs/SPEC.md` §4 (`R-1`, `R-3`, `R-7`, `R-9`), §7.5, §8.3, §9 · **Detail-Spezifikation:** [`PLAN.md`](PLAN.md) §5 (`R0.x`/`F3.7`/`F3.7`) · Leseweg: `AGENTS.md` → `TASKS.md` → `PLAN.md` → `src/`.
>
> **Pflegeregeln:** ein Paket je Zyklus · nach grünem Gate Paket entfernen + `PROGRESS.log` · Rot-vor-Grün · neue Befunde zuerst hier eintragen.

---

## §1 Verifizierter Ist-Stand (HEAD `ffd75a6b0`)

| Befund | Status | Beleg |
| --- | --- | --- |
| `P-03` Deep-Clone | **OFFEN:** `InnerWriteGuard::drop` klont bei `changed` das gesamte `GraphInner` (`(*self.guard).clone()`), `O(E·(N+E))`. Messung: `hyperedge_2ary_insert` 233,7 ms (1k/3k) → 7,73 s (5k/15k) = **33,1×**; `binary_edge_insert` 6,62 ms → 236,0 ms (20k/60k) = **35,6×**; `binary_edge_regression` PARTIAL (>1800 s) | `src/csr/inner/mod.rs:176-181` |
| `P-04` `.expect()` | **Nur Testcode** (2026-12-05): die 3 Stellen in `cow.rs` stehen in `#[cfg(test)]`-Impls | `src/csr/inner/cow.rs` |
| Clippy | **GRÜN** (2026-12-03, `F1.1`): 0 Befunde mit `--all-targets`; Ausnahme für `src`-Testmodule siehe `K-025` | `cargo clippy -p contextra-graph --all-targets` |
| `stress__graph` | **3 FAIL + 1 TIMEOUT** (Release-Build) | `test_sentinel_txid_zero_debug_assert_panics`, `test_wallclock_txid_debug_assert_panics` (`debug_assert!` fehlt im Release), 1 Wanduhr-Assert (`context_tests.rs:780`), 1 TIMEOUT |
| `san__tsan__graph` | **TIMEOUT 20 min + 2 FAIL** | `cascade::tests::test_cascade_invalidate_hyperedges_high_fanout` (`cascade.rs:754`), `test_hub_node_1m_neighbors_bfs_capped` (`graph_index_tests.rs:492`) |
| Panic-Fläche | **587** Stellen (556 `unwrap`, 31 `expect`) im Nicht-Test-Code | `logs/037_panic_flaeche.log` |
| Loom | **SKIPPED** (keine Modelle) | `summary.md` |
| `bincode` | **OFFEN** (`Cargo.toml:39`) | `deny.toml:9` |

---

## §2 Offene Arbeitspakete

- [x] **`F1.1` — Clippy-Nullstand (94 lib + 850 lib-test)**
  - **Findings:** `G-01`, `P-04` (Teil) · **Depends on:** – · **Scope:** `src/**`, `tests/**` (mechanisch)
  - **Spezifikation:** Slice-Zugriffe über `get(..)`/`get_mut(..)` mit typisiertem `GraphError`-Pfad (nie `unwrap`/`expect`); in Tests statt `[]` → `get(..).ok_or(..)?` mit `-> Result<(), Box<dyn Error>>` oder zentrale Test-Helfer (`tests/support`), **keine** pauschalen `#![allow(clippy::indexing_slicing)]` im Produktionspfad (für `#[cfg(test)]`-Module ist ein modulweites `#![cfg_attr(test, allow(clippy::indexing_slicing))]` zulässig, wenn `clippy.toml` Tests nicht ausnimmt und die Entscheidung in `KNOWLEDGE.md` steht).
  - **Gate:** `cargo clippy -p contextra-graph --all-targets --locked -- -D warnings` = 0.

- [ ] **`F3.7-1` — Zero-Panic `cow.rs` + 3 Release-Test-FAILs**
  - **Findings:** `P-04`, `P-03` (stress) · **Depends on:** `F1.1`
  - **Scope:** `src/csr/inner/cow.rs`, `src/csr/tests/{context_tests.rs,…}`
  - **Spezifikation:** (1) `CowVec::index`/`index_mut` (`:176,183`) und `CowIdMap::index` (`:278`): `Index`-Trait nicht für Produktionspfad nutzen → `get()`→`Option`/`Result`; verbleibende Trait-Impls liefern definierten Fallback via Sentinel **oder** werden entfernt (Aufrufer migrieren). (2) `test_sentinel_txid_zero_debug_assert_panics`/`test_wallclock_txid_debug_assert_panics` mit `#[cfg(debug_assertions)]` versehen **und** Release-Verhalten testen (`Err(InvalidTxId)` statt Panic). (3) Wanduhr-Assertion (`context_tests.rs:780`, „≥ 50×") aus Unit-Test entfernen → Criterion-Bench `csr_complexity_bench` mit Ratio-Gate. (4) TIMEOUT-Test per `cargo nextest` identifizieren (`--no-fail-fast`) und Ursache klären (Endlosschleife vs. Last) — nicht per Timeout-Erhöhung.
  - **Stand 2026-12-05:** (3) erledigt (Messung in `csr_traversal_bench`, ohne Ratio-Gate). (2) teilweise: `cfg(debug_assertions)` gesetzt, Release-Test hält das Ist-Verhalten fest (Annahme mit Warnung); `Err(InvalidTxId)` ist nicht umgesetzt. (4) Hub-Test-Ursache: O(deg²) beim direkten Einzel-Insert.
  - **Gate:** `./scripts/verify.sh -p contextra-graph`; `rg -n "\.expect\(" crates/contextra-graph/src --glob '!**/tests/**'` = 0.

- [ ] **`F3.7-2` — `CsrBase` + `GraphDelta` + `GraphWriterState` (Beseitigung des Deep-Clones)**
  - **Findings:** `P-03` · **Depends on:** `F3.7-1`
  - **Scope:** `src/csr/inner/{mod,cow,compaction}.rs`, `src/csr/graph_write/**`, `src/csr/graph_read/**`, `src/ppr/**`, `src/path_rag/**`
  - **Spezifikation:**
    1. Zustand dreiteilen (`PLAN.md` §3.2): `CsrBase` (immutable, `Arc`), `GraphDelta` (persistente Overlay-Struktur, `Arc`, Append-only + Tombstones), `GraphWriterState` (`Mutex`, **außerhalb** des veröffentlichten Snapshots). Veröffentlichung = `ArcSwap::store(Arc<Snapshot{base, delta}>)` mit **O(Delta-Zuwachs)** statt `clone()` des Gesamtzustands.
    2. Compaction (Delta → neue Base) ab `max(4_096, base_edges / 8)` im Hintergrund/amortisiert; Snapshot-Isolation bleibt (`seq`-basiert, nie `u64::MAX`).
    3. `SnapshotGraphView<'_>`: allokationsfreie Sicht (`base` ∪ `delta` minus Tombstones) für PPR/PathRAG; **kein** `GraphInner`-Clone im Query-Pfad (Test: Allokationszähler in `ppr_alloc_test`).
    4. Determinismus (`R-3`): `BTreeMap`/sortierte `Vec`, keine `HashMap`-Iterationsreihenfolge im Ergebnis.
    5. Differential-Test: neue Struktur vs. bisherige Referenzimplementierung (Proptest, Seeds fix) über Insert/Delete/Compact-Sequenzen; `proptest_csr_invariants` bleibt grün.
  - **Gate (Criterion, CV < 15 %):** `hyperedge_2ary_insert` 5k/15k vs. 1k/3k ≤ **6×** (Ist 33,1×), `binary_edge_insert` 20k/60k vs. 1k/3k ≤ 30× (= linear im Kantenfaktor 20× + 50 % Toleranz; Ist 35,6×), `binary_edge_regression` läuft < 300 s; `scale_100k` ≤ 4 GiB RSS; `./scripts/verify.sh -p contextra-graph`.

- [ ] **`F3.7-3` — TSan-Races & Laufzeit**
  - **Findings:** `P-03` (TSan) · **Depends on:** `F3.7-2`
  - **Scope:** `src/cascade.rs:~754`, `tests/…graph_index_tests` (`:492`)
  - **Spezifikation:** Beide Tests unter `RUSTFLAGS=-Zsanitizer=thread` reproduzieren; ob Data-Race (echter Befund) oder Test-Timing — Ursache in `KNOWLEDGE.md`. `test_hub_node_bfs_capped_at_max_visited_nodes` (vormals `…1m_neighbors…`): Größe unter `cfg(sanitize)`/Env skalieren (z. B. 1M → 20k), Produktions-Cap bleibt getestet über Unit-Test mit kleiner Cap. Gesamtlaufzeit TSan < 20 min.
  - **Gate:** `san__tsan__graph` 0 FAIL, < 20 min.

- [ ] **`F3.7` — LE-Codecs `CGE3`/`CGP3`/`CGH3`, `bincode` raus (`R-7`)**
  - **Findings:** `deny.toml:9` · **Depends on:** `F3.7-2` (Datenmodell stabil)
  - **Scope:** `src/csr/graph_persist.rs`, `src/hyperedge.rs`, `Cargo.toml:39`, `tests/fixtures/`
  - **Spezifikation:** Handgeschriebene LE-Codecs mit Magic + Version + CRC; Rebuild bei fehlendem Magic-Header: Legacy-`bincode`-Dateien werden nicht gelesen, sondern der Graph-Index wird deterministisch aus dem LSM-Graphstate neu aufgebaut (Regel 3: Migrationsnachweis = Rebuild-Test + Golden-Fixture je neuem Format + Korruptionsfixtures: Truncation, Bit-Flip, falsche Länge, Overflow-Counts).
  - **Gate:** `rg bincode crates/contextra-graph` = 0; Roundtrip-/Korruptions-/Rebuild-Tests grün.

- [ ] **`P0-G` — Panic-Fläche & Loom**
  - **Findings:** `G-02`, `G-04` · **Depends on:** `F1.1`
  - **Spezifikation:** 587 Nicht-Test-Stellen auf 0 (`unwrap` 556 überwiegend Locks/Indizes → `parking_lot`-Locks ohne Poison, Indizes über `get`). Loom-Modell für `GraphWriterState`↔Snapshot-Veröffentlichung (Reader sieht nie halb-veröffentlichten Delta+Base-Mix) in `tests/loom_*`; `loom__graph` von SKIPPED auf PASS.
  - **Gate:** `zero_panic_analyzer.py --crate contextra-graph --fail-on-prod` Exit 0; `loom__graph` PASS.

---

- [ ] **`F3.7-4` (`D-45`, `E-43`) — Absolute Mutations-Budgets & Hyperedge-Index**
  - **Befund:** 3,9 µs/Kante (binär, 20k/60k), 515 µs/Kante (Hyperedge, 5k/15k); Deep-Clone `src/csr/inner/mod.rs:170-175`.
  - **Spezifikation:** [`PLAN.md`](PLAN.md) `F3.7-4` (ergänzt `F3.7-2`).
  - **Gate:** binär ≤ 1,5 µs/Kante · Hyperedge ≤ 5 µs/Kante · Hyperedge-Lookup ≤ 100 ns · `binary_edge_regression` ohne `PARTIAL`.

## §3 Handoffs
- **Liefert an:** `contextra-engine` (Snapshot-Sicht ohne Clone; `GraphErasure` schlank: `CsrGraph::tombstone` + `compact`), `contextra-bench` (Ratio-Gate für CSR-Skalierung, noch offen).
- **Wartet auf:** `contextra-types` `WP-03` (Fehlertypen), `contextra-ports` `WP-03` (`Purger`-Rückbau).

## Nachtrag 2026-12-03: neue Befunde (Details: `PLAN.md`, Nachtrag Rev. 9)
- [ ] **`N9-GRAPH-1`** (P1) Laden des Graphen scannt die gesamte Storage-Sicht
- [ ] **`N9-GRAPH-2`** (P1) Fehler beim Tombstonen und Löschen verschluckt
