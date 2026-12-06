# PLAN — `contextra-vector`

> Rev. 9 · Stand 2026-12-05 · HEAD `ad9f3cd99` · Ring 0/A
> Norm: `docs/SPEC.md` §8.3, §6.9; `D-68`, `D-69`, `D-70`, `D-72`.
> Alte Fassung (Befundregister `V-01`…`V-26`, Lock-Modell, Prüfvermerke vom 2026-12-04): `git show ad9f3cd99:crates/contextra-vector/PLAN.md`.

## Auftrag

Exakter Flat-Scan ist der Grundpfad. HNSW ist ein Beschleuniger-Cache über die Slots `[0, covered)` und wird im Hintergrund nachgeführt. Das Crate speichert Vektoren slot-geordnet in Segmenten (`f32` + SQ8, `mmap`). Es kennt keine Sichtbarkeit außer dem übergebenen `&QueryScope`.

## Soll-Struktur

```text
src/
  lib.rs, config.rs, error.rs (ein Enum VectorError), sync.rs (Loom-Shim + Rang-Wächter)
  flat/        SQ8-Scan über Slots mit f32-Rescoring max(2k, 64); prüft scope.allowed + Sichtbarkeit direkt   (V1)
  segment/     append-only Vektorsegment: f32-Spalte + SQ8-Spalte, slot-geordnet, mmap, Prüfsumme je Block lazy (V4)
  hnsw/        Graph über Slots: ein ReadView je Suche, eine Suchimplementierung, Scratch thread_local   (V1/V2)
  engine.rs    search = HNSW(covered) ∪ Flat(tail); Tail ≤ 8 192, sonst Backpressure (D-55)               (V1)
  persistence/ optionaler HNSW-Snapshot mit `covered`, beim Flush (V4); ungenutzte Teile löschen
  quantize/    SQ8 (Default an), AdcQuery
```

## Invarianten

- **VE-1** Jede Suche nimmt `&QueryScope`. Es gibt kein `search` ohne Sequenz (`ports/vector_index.rs:86-112`).
- **VE-2** Sichtbarkeit kommt aus der Sichtbarkeitstabelle der Engine (`O(1)` je Slot). `seq_log`, `deleted_nodes` und `erased_docs` existieren nicht.
- **VE-3** Kein Commit wartet auf den HNSW-Einbau. Flat ∪ HNSW liefert ohne Verlust und ohne Duplikat (T-18).
- **VE-4** Der Suchpfad schreibt nicht: keine Relink-Reparatur, kein `fetch_add` auf geteilte Zähler, kein Tracker-Write (`core_search.rs:157-162`).
- **VE-5** Locks werden genau einmal je Suche in fester Rangfolge genommen (`write_mutex` < `layout_lock` < `nodes` < Arena); der Rang-Wächter prüft das in Debug-Builds.
- **VE-6** Korrupte Daten ⇒ `Err`, nie `unwrap_or_default()` auf Nachbarlisten (`V-18`), nie `f32::MAX` als Sentinel (`V-02`).
- **VE-7** Ring 0: kein `tokio`, kein `block_on`; CPU-Arbeit synchron (ab `V5` auch der Trait).

## Arbeit

| ID | Inhalt | Gate |
| --- | --- | --- |
| `V1-VE` | `flat/` neu (SIMD-Kernel aus `contextra-simd`); `engine.rs` Flat ∪ HNSW; `quantize = true` Default (`config.rs:55`); HNSW-Einbau aus dem Commit (`vector_index_impl.rs:218-307`) in den Hintergrund | B-8 Flat 20k×384 p50 ≤ 1 ms, 1 %-Filter ≤ 150 µs; T-18 Recall 1,0 gegen Brute Force |
| `V2-VE` | Knoten = `ChunkSlot`; `seq_log.rs`, `deleted_nodes`, `erased_docs`, Löschgraph-Reparatur je Delete (`V-07`…`V-09`) entfernen; Retire nur über die Sichtbarkeitstabelle; Kantenreparatur nur in `compact()` | T-1, T-4 (Suche bei 10⁶ Retires ≤ 1,2× frisch) |
| `WP-V04` | Ein `ReadView`, eine Suchimplementierung statt drei (`V-04`, `V-11`, `V-15`), Arena mit einem Lock (`V-16`), Scratch ohne Allokation je Query, Log-Flut entfernen (`V-20`) | B-3 zählender Allocator; Loom Lock-Protokoll (`V-23`) |
| `WP-V07` | Distanz ohne doppelte Validierung (`V-12a`); SQ8-ADC vektorisiert, normierte Cosine-Vektoren (`V-12b`) | ≤ 1,2× `simd_auto` |
| `WP-V08` | Filter: Selektivität < Schwelle ⇒ Flat über `allowed`; sonst HNSW mit Overfetch und Auffüllen (`V-10`) | 1 %-Filter ≤ 150 µs, kein stiller Recall-Verlust |
| `V4-VE` | Vektorsegment; HNSW-Snapshot mit `covered`; Start antwortet flach, bevor der Graph steht; `OpenMode::Fast` (`V-14`) | B-7, T-13, T-14, Golden je Format, Crash je Flush-Schritt |
| `WP-V11` | `RebuildOutcome::Suppressed` statt `Err` bei Rate-Limit (`V-19`) | `k02` grün |
| `WP-V13` | Recall auf repräsentativen Daten, nicht auf Zufallsvektoren (`D-43`); Contention auf ≥ 8 Kernen (`D-35`) | Recall-Baseline geschützt (Regel 6) |
| `V5-VE` | `VectorIndex` synchron, `compute_pool.rs` auf festen Rechen-Pool | Arch-Gate kein `tokio` |

Erledigt (2026-12-04, belegt in der alten Fassung §9): `N9-VECTOR-1`…`3`, `WP-V02` (unlink durable, `OpenMode`, Layout-Validierung), `WP-04` (`bincode`), Rückbau `contract.rs`/`GenericHnswIndex`/Free-List.
Erledigt (2026-12-06, `WP-3` / Spez. `P-02`): `rebuild_region_sync` repariert betroffene Nachbarschaften über Tombstone-Brücken-BFS, 2-Hop-Nachbarn, Fallback-Suche, HNSW-Alg.-4-Heuristik (`keepPrunedConnections`) und symmetrische Rückkanten inkl. Entry-Point-Nachfolge; `core_search::traverse` entfernt destruktives `try_relink_pruned_neighbors` (`VE-4`). `test_partial_rebuild_node_degree_no_isolation` und Recall-Sonde 10/30/50 % grün.

## Entfällt durch Rev. 9

`WP-V05` `VisibilityMask` (ersetzt durch die Sichtbarkeitstabelle), `WP-V06` Retention-Logik, `WP-V10` f32-Sidecar (f32 liegt in der Segmentspalte), RAM/mmap-Hybrid-Backlinks (`V-17`; der Graph ist RAM, die Vektoren liegen im Segment), `WP-V03` transaktionale Insert-Publikation (der Commit läuft nicht mehr durch den Index), `partial_rebuild`-Telemetrie im Suchpfad, `docid-128`-Forwarding (Slots sind `u32`).

## Nicht-Ziele

Kein DiskANN, kein RaBitQ (`D-29`), kein Reader-Contention-Umbau ohne 8-Kern-Messung (`D-35`).
