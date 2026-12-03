# TASKS.md — contextra-testkit (Ring 0 / Test-Infrastruktur)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis-HEAD:** `ffd75a6b0` · **Evidenz:** `evidence/bench-20261202T011303Z-b792f7f32/` · Quelle: `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` · Normen: `docs/SPEC.md` §4/§9, `docs/ENTSCHEIDUNGEN.md` · **Detail-Spezifikation:** [`PLAN.md`](PLAN.md) §5 · Leseweg: `AGENTS.md` → `TASKS.md` → `PLAN.md` → `src/`.
>
> **Pflegeregeln:** ein Paket je Zyklus · nach grünem Gate Paket entfernen + `PROGRESS.log` · Rot-vor-Grün · neue Befunde zuerst hier eintragen.

---

## §1 Verifizierter Ist-Stand
| Befund | Status | Beleg |
| --- | --- | --- |
| `B-06` `loom__testkit` **Attrappe** | **BESTÄTIGT:** `tests/loom_erasure.rs` modelliert nur Protokollregeln mit eigenen `loom`-Typen (`#![cfg(loom)]`, Kopf-Kommentar: „bilden die Regeln ab, **nicht** den Store-Code“) und importiert kein Produktions-Crate; läuft grün, beweist aber nichts über Produktionscode. Lint-Unterdrückung `allow(unwrap_used, expect_used, panic, indexing_slicing)` | `tests/loom_erasure.rs:1-20` |
| `P-10` `invariant_coverage` | **am HEAD nicht mehr vorhanden** (`rg every_invariant_test_id_exists_or_is_pending` = 0; kein `tests/invariant_coverage.rs`). Stress-Lauf neu messen: offen bleibt, ob `stress__testkit` weiterhin 1/113 rot ist | `ls tests/` |
| `M-08` Doku-Drift | `docs/erasure/13-contextra-testkit.md` fehlt (Verweis in `loom_erasure.rs:1` „13 §8“) | `ls docs/` |
| Miri-taugliche VFS | **FEHLT** (Voraussetzung für `store`/`sys` Miri `D-09`) | `src/crash_vfs.rs` ist Prozess-intern, aber ungeprüft unter Miri |
| `P-11`/`S-05` | `InMemoryStorageEngine` + `conformance::storage` müssen auf `KvPair` migrieren | `src/in_memory_store.rs` |

## §2 Offene Arbeitspakete

- [ ] **`WP-TK-02` (`F1.2`) — Attrappen-Abbau & Doku-Sync**
  - **Spezifikation:** (1) `loom_erasure.rs` entweder **umbenennen/kennzeichnen** als „Protokollmodell (kein Produktionscode)“ und aus der Loom-Abdeckungsmatrix herausnehmen, **oder** durch Modelle ersetzen, die `contextra-sync`-Primitive des Produktionscodes (`StoreGate`-Publish, `commit_mutex`-Ordnung) verwenden — Runner-Regel: ein Loom-Crate ohne Import eines Produktionssymbols zählt als `ATTRAPPE`, nie als PASS (siehe `contextra-sync` `WP-02`). (2) `docs/erasure/13-contextra-testkit.md` entweder anlegen (kurz: Modelle, Invarianten `INV-*`) oder alle Verweise darauf entfernen; `INV-FSYNC-1` in `docs/SPEC.md` ergänzen (Erratum `E-xx`, `Datei:Zeile`, Regel 1). (3) Stress-Lauf `stress__testkit` neu messen; Restfehler als eigenes Paket erfassen. (4) Loom-Cfg auf `contextra_loom` (`contextra-sync` `WP-01a`).
  - **Gate:** `./scripts/verify.sh -p contextra-testkit`.

- [ ] **`WP-TK-03` (`F3.2`) — `KvPair` & Conformance**
  - **Depends on:** `contextra-ports` `WP-05` · **Spezifikation:** `InMemoryStorageEngine` liefert `Vec<(Bytes, Bytes)>`; `conformance::storage` prüft `limit`-Pushdown (Engine darf nicht mehr als `limit` materialisieren: Zähl-Double) und `scan_prefix_tracked`-`record_prefix`. **Gate:** `conformance_selftest` grün; `store`-Conformance grün.

- [ ] **`NEU-TK-1` (`F1.4`) — Miri-taugliche Test-VFS** · **Findings:** `D-09` · **Spezifikation:** `CrashVfs`/`InMemoryVfs` (Port `Vfs`) so bereitstellen, dass `store`-Tests (`test_chain_linkage_tier_grouping`) unter Miri ohne echten `fsync` laufen (reine In-Memory-Dateien, `sync_*` = Zustandsmarker). Dokumentierter Unterschied zu echtem FS. **Gate:** Beispiel-Test in `store` unter `cargo miri test` grün.

- [ ] **`WP-TK-01/04` (`F1.1`/`F0.5`)** — Clippy 0 halten; `mocks.rs` Lock-/Test-Binary-Hygiene (≤ 8). **Gate:** `clippy -p contextra-testkit --all-targets -- -D warnings`.

## §3 Handoffs
- **Liefert an:** `store` (Miri-VFS, Conformance), alle Loom-Crates (Attrappen-Regel).
