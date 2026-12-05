# PLAN — `contextra-graph`

> Rev. 9 · Stand 2026-12-05 · HEAD `ad9f3cd99` · Ring 0/A · **Feature `graph`, Default aus** · blockiert 1.0 nicht
> Norm: `docs/SPEC.md` §8.7; `D-45`, `D-58`, `D-67`, `D-69`, `D-72`, `D-73`.
> Alte Fassung (Dreiteilung `CsrBase`/`GraphDelta`/`GraphWriterState` §3.2, Codec-Layouts, Bench-Gates): `git show ad9f3cd99:crates/contextra-graph/PLAN.md`.

## Auftrag

CSR-Graph, PPR und Hyperedges als optionale RAM-Sicht. Ohne Feature `graph` existiert in `engine`, `contextra` und `cli` kein Graph-Typ, kein Staging und kein Laden (`D-73`).

## Rev.-9-Einordnung

- **Schreiben:** Kanten und Hyperedges sind `KvPut`/`KvDelete`-Ops im Commit-Batch der Engine. Es gibt keinen eigenen Commit und keine `CompensateGraphAction` (`D-67`).
- **Sichtbarkeit:** Jede Delta-Kante trägt `ins_seq`/`ret_seq` als `CommitSeq`. Die Suche nimmt `&QueryScope`; `u64::MAX` kommt nicht vor.
- **Persistenz:** LSM-Keys sind die Wahrheit. Ein CSR-Snapshot (`CGE3`/`CGP3`/`CGH3`) ist optional und wird als Segment im Manifest-Eintrag des Flushs mitgeschrieben (`D-69`, `V4`). Fehlt er oder ist er unbekannt, wird der Graph aus den Keys deterministisch neu aufgebaut. `bincode` wird nie gelesen.

## Invarianten

- **GR-1** Kein `GraphInner`-Clone im Query-Pfad; `SnapshotGraphView<'_>` ist allokationsfrei.
- **GR-2** Ergebnisreihenfolge deterministisch (`BTreeMap`, sortierte `Vec`).
- **GR-3** Laden liest nur Graph-Prefixe, nie `scan_prefix(b"")` (`N9-GRAPH-1`).
- **GR-4** Fehler beim Tombstonen und Löschen werden propagiert (`N9-GRAPH-2`).

## Arbeit

| ID | Inhalt | Gate |
| --- | --- | --- |
| `N9-GRAPH-1` | Supersedes-Links unter eigenem Prefix; Laden ohne Dokument-Scan (`graph_persist.rs:212`) | Zähl-Attrappe: 10 000 Dokumente ⇒ kein leerer Prefix-Scan |
| `N9-GRAPH-2` | `let _` auf `tombstone_edges_direct`/`storage.delete` entfernen (`graph_persist.rs:229-230`, `hyperedge.rs:98`) | Fault-Storage ⇒ `Err` |
| `V3-GR` | Graph-Mutationen als Batch-Ops; Staging je Insert nur mit Feature | ohne Feature 0 Graph-Keys |
| `F3.7-1` | Zero-Panic `cow.rs`, Rest von (2) | `rg '\.expect\('` = 0 |
| `F3.7-2` | `CsrBase` + `GraphDelta` + `GraphWriterState`; direktes `add_edge` nicht O(deg²) | `hyperedge_2ary_insert` ≤ 6× (Ist 33,1×) |
| `F3.7-4` | binär ≤ 1,5 µs/Kante, Hyperedge ≤ 5 µs, Lookup ≤ 100 ns | Criterion, CV < 15 % |
| `N9-GRAPH-3` | Hyperkanten-Mutation ohne Map-Kopie: `hyperedges`, `doc_to_hyperedges`, `hyperedge_index`, `child_to_parents` als `CowShardMap`/`CowSetMap` (`csr/inner/cow_map.rs`), 64×64 Shard-Arcs mit `BTreeMap`-Shards im Stil von `cow.rs`; Satz-Werte als `Arc<BTreeSet>`. Entwurf: `InnerWriteGuard::drop` veröffentlicht je Mutation einen `GraphInner`-Klon, der die Maps per `Arc` teilt, daher kopierte jedes `Arc::make_mut` die ganze Map (O(E+N)); mit Shard-Arcs kopiert `make_mut` nur zwei 64er-Pointer-Arrays und einen Shard (O(E/4096)), Snapshot-Klon bleibt 2×64 `Arc`-Klone. `BTreeMap`/`BTreeSet` machen die Iterationsreihenfolge deterministisch (`clippy.toml`). Persistenzformat unverändert. | `benches/hyperedge_insert_scaling.rs`: (5k,15k) ≤ 2× (1k,3k); Binär ≤ +10 %; Differenz-, Isolations-, Allokationstest |
| `F3.7-3` | TSan-Befunde `cascade.rs`, `graph_index_tests` | `san__tsan__graph` 0 FAIL |
| `F3.7` | LE-Codecs als Manifest-Segment (`V4`) | Roundtrip, Korruption, Rebuild |
| `P0-G` | Panic-Fläche 587 → 0, Loom Writer↔Snapshot | `zero_panic_analyzer`, `loom__graph` |
| `V5-GR` | `GraphIndex` synchron; Feature-Kante in `engine`/`contextra`/`cli` | Build mit/ohne `graph` |

Erledigt: `F1.1` Clippy 0; Rückbau 2026-12-05 (`k_path`, `GraphIndexExt`, `RoleInterner`, Orphans; Details in der alten Fassung).
