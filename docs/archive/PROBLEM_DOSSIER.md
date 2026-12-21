# CONTEXTRA – PROBLEM-DOSSIER (Historischer Snapshot 2026-12-18, Messlauf `bench-20261217T164344Z-f9e595156`, Commit `f9e595156`)

> **Fortschritt seit Erstellung (Stand `HEAD 7f780d881`, 2026-12-21):** Die Messwerte unten stammen vom 17./18.12.2026. Mehrere Befunde sind inzwischen im Code umgesetzt oder durch Archivierung obsolet; offene Arbeit steht ausschließlich in den `BACKLOG.md`-Dateien je Crate (`D-194`):
> - **P04 (Kaltstart / WAL-Replay):** `wal_checkpoint_max_frames`, `apply_batches_replay` (parallel über `ComputePool`) und `BorrowingScan` in `load_records` umgesetzt (`B-547`, `B-549`, `B-716`); Release-Kaltcache-Messung offen.
> - **P05 (HNSW Voll-Rebuild):** `ImmutableHnswSegment`, `VectorViewSnapshot` und `SegmentedHnswCell` in `contextra-vector` umgesetzt (`B-359`, `ff55f5af6`); Engine-Adoption (`B-718`) und saubere Hardware-Messung offen.
> - **P06 (SQ8-Kernel):** `RescoreReader`, `FlatIndex::new_sq8_only`, `batch_dot_u8_i8_x4` und NEON `u8`/`f32_bytes` umgesetzt (`B-350`, `B-250`, `B-252`, `B-58`); Engine-`CSG2`-Verdrahtung (`B-717`) und ARM64-Lauf offen.
> - **P09 (Cutover-Race):** `pin_view_hook`/`pin_with_view` sowie atomare Snapshots in `upsert_batch_once` und `manifest_ops_for_erase` umgesetzt (`25a7080ee`).
> - **P10 (Bulk-Ingest-Kill):** `e2e_3_kill_during_bulk_ingest` killt erst nach physisch geschriebenem `MFW5_FRAME_SYNC` (`WP-04a`).
> - **P11 (Cross-ISA-Determinismus):** `B-58` (`i32` + FMA-freies `f64`-Rescoring) umgesetzt (`474b0a63b`, `d8b926e4c`), `SPEC` Produktversprechen 4 präzisiert (`ef0f4ab21`).
> - **P13 (`O_DIRECT`):** `BlockSource::Direct` (`O_DIRECT` + `EINTR`/Kurzread-Schleife) und `write_at_dontcache` in `contextra-store` umgesetzt (`B-546`, `9a5bb4323`); Kalt-vs.-Warm-Hardware-Messung (`EXP-3`/`M5`) offen.
> - **P15 (Zero-Copy-Scan):** `BorrowingScan` umgesetzt (`B-549`, 0 Heap-Allocs im warmen 10k-Scan); `redb`-Vergleich offen.
> - **P20 (Gate-/Hygienefehler):** `cargo-fuzz = true` in `contextra-ingest/fuzz/Cargo.toml` gesetzt; `EntityId(NonZeroU64)` umgesetzt (`d010522f1`); `contextra-graph`, `contextra-adapt` und `contextra-checkpoint` wurden archiviert (`archive/graph-adapt-checkpoint-20261221`); `registration_gate` grün (114/115).

Rolle dieses Dokuments: Es ist die Detailgrundlage zum Deep-Research-Prompt. Jedes der 20 Probleme (P01–P20) enthält
Symptome mit Messwerten, den code-belegten Befund, Code-Anker (Pfad und Marker in den Kontextdateien CTX-04..CTX-09),
den Verifikationsstatus und die offenen Forschungsfragen.

**Statuslegende:** `VERIFIZIERT` = am Code oder an Rohdaten belegt. `HYPOTHESE` = plausible Ursache, nicht bewiesen.
`KORREKTUR` = die Diagnose der Benchmark-Spezifikation (`docs/BENCHMARK_SPEZIFIKATION_2026-12-17.md`, in dieser Datei weiter unten) wird durch den Code relativiert oder widerlegt.

**Messumgebung (wichtig für jede Zahl):** AMD Ryzen 5 3500U (4C/8T, Zen+, AVX2+FMA, kein AVX-512), 9 GiB RAM, ext4 auf NVMe,
`fsync`-Hardware-Probe Median 4,68 ms (Overwrite) / 5,48 ms (Append), p99 Append 30,88 ms, Governor `performance`, Swap 750 MiB belegt,
`RLIMIT_MEMLOCK` = 8 MiB, Page-Cache beim Kaltstart NICHT geleert. Zielplattformen laut SPEC: R0 (Cortex-A, 1 GB, eMMC), R2 (Jetson Orin NX, NVMe), R1 (x86_64 IPC). Die Messung stammt NICHT von einer Zielplattform (`r1_confirmed=false`).

---

## Architektur in 12 Zeilen (Ist-Kern, `STORE_FORMAT = 8`)

- Ring 0: `contextra-types`, `-ports`, `-sys` (unsafe: Syscalls), `-simd` (unsafe: AVX2/AVX-512/NEON), `-crypto`, `-vector` (HNSW/Flat/SQ8/ACORN), `-text` (BM25/WAND, DE-Analyzer). Ring 1: `-store` (LSM). Ring 3: `-engine`. Ring 4: Fassade `contextra`, CLI, MCP.
- Schreibweg: `LsmStorage::submit_commit` → ein `MFW5`-WAL-Frame je Commit (Gruppen-`fdatasync`), danach MemTable + `EngineApplier` (RAM-Sichten: Text-Index, Vektor-Flat-Tail, Sichtbarkeit).
- Persistenz heute: Inhalte liegen **doppelt** vor: SSTable V5 (`sst-*.sst`) und `CSG2`-Segmente (`txt-*.csg`, `vec-*.csg`, `vis-*.csg`), dazu `MANIFEST`, `actor_state-*.bin`, `time_index-*.bin`.
- Lesen: `QueryScope` (Pre-Scope-Bitmap, `RoaringBitmap`) → Vektor (Flat bis 20.000 Vektoren, danach HNSW per Hintergrund-Voll-Rebuild + Flat-Tail) ∥ BM25 → gewichtetes RRF → Hydrate.
- Löschen: `erase(.., Purged)` schreibt betroffene `CSG2`-Segmente komplett neu, Manifest-Wechsel, alte Dateien werden nach Freigabe gelöscht; Subject-DEK-CryptoShred als zweiter Pfad.
- Zielentwurf (nicht gebaut): Format 9 / D-207 – ein Wert-Log, Zeigertabelle, Superblock, Indizes als Cache. Entscheidung „Kern härten oder Neubau" hängt an der Abnahme (SPEC §5.8, D-207 §1.5): Neubau bei zwei strukturellen Defekten ODER (Schreibverstärkung UND Löschkosten verfehlt).
- Harte Regeln: Rust 1.89, kein `tokio` in Ring 0, `unsafe` nur in `sys`/`simd`, Zero-Panic im Produktionscode, offline (kein Egress), deterministische Ergebnisse, DSGVO-physisches Löschen, RAM-Budget `≤ 0,88·max_ram_mb`.

---

## P01 – Write Amplification 38,8× (R1-Pflicht ≤ 6×, Ziel ≤ 3,5×): Messgröße und echte Ursache  `[KORREKTUR]`

**Messwerte** (`r1_measure`, 10.000 Chunks, dim 384, 17,84 MiB Nutzlast, 10.002 durable Commits, je Dokument ein Commit):
`physical_write_bytes` (`/proc/self/io write_bytes`) = 725.647.360 B → **38,78×**; `syscall_write_bytes` (`wchar`) = 71.603.765 B → **3,83×**.
Variante „WAL-Rest" (kein `close()`, nur `wal_000001.wal`, 22.020.096 B vorab genullt): `write_bytes` = 696.385.536 B (37,2×), `wchar` = 42.370.733 B (2,26×). Skalierung (`dim 128`): 110–117× konstant über 2k/10k/30k Dokumente.
**Befund:** Die Anwendung schreibt ~4,2 KB je Commit (ein 4-KiB-Frame), die Kernel-Zählung meldet ~69,6 KB je Commit. Selbst im reinen WAL-Fall (nur eine vorab genullte Datei, kein SSTable, keine Segmente, kein Compaction) ist die Differenz ~16×. Die Ursache liegt also NICHT in Compaction oder doppelter Persistenz, sondern im Zusammenspiel von Schreibmuster, `fdatasync` je Commit, Page-Cache-Dirty-Accounting und Dateisystem-Journal. `write_bytes` ist keine Gerätegröße (zählt u. a. wiederholtes Dirty-Setzen derselben Seite, Truncate-Abbruch-Gutschriften sind abgezogen); echte Flash-WAF muss am Gerät (NVMe-SMART „host written" vs. NAND, `/sys/block/*/stat`, blktrace/bpftrace) gemessen werden.
**Code-Anker:** `lsm/actor.rs` (Prezero-Logik `prefill_target`, `WAL_PREZERO_CHUNK_BYTES = 1 MiB`, Schreibkontrolle ~Z. 1040–1420), `io_seam/append_file.rs` (`append_durable`: `write_at` + `sync_data`, Z. 40–82), `benchmarks/contextra-bench/src/bin/r1_measure.rs` (`build`), `scale_100k.rs` (WA-Berechnung).
**Offen:** (a) Was genau erzeugt 16× Differenz zwischen `wchar` und `write_bytes` bei sequenziellem In-Place-Overwrite einer vorab genullten Datei auf ext4 (`data=ordered`)? (b) Welche Schreibstrategie minimiert die echte Geräte-WAF bei 1 Dokument/Commit und ≤ 1 `fdatasync`: `O_DIRECT|O_DSYNC` auf vorallokierte Datei, `pwritev2(RWF_DSYNC)`, 4-KiB-vs-512-B-Sektorframes, FUA-fähige Geräte, `fallocate` ohne Zeroing, XFS/F2FS/ext4-`nojournal`, io_uring? (c) Wie erreicht man ≤ 3,5× bei Dokumentlast ohne Verlust von `INV-LOG-1`, `INV-COMMIT-1`? (d) Gültige Messmethodik für WA auf eMMC/NVMe/Jetson.
**Akzeptanz:** WA auf Geräteebene ≤ 3,5× (Edge/Standard) bei Einzeldokument-Commits mit Gruppenbildung; Messverfahren reproduzierbar dokumentiert.

## P02 – Doppelte Persistenz (SSTable V5 + CSG2 + WAL) und die Entscheidung Härten vs. Neubau (D-207)  `[VERIFIZIERT]`

Nach dem Build (10.000 Chunks) liegen auf der Platte: `sst-*.sst` 5,88 MB, `txt-*.csg` 3,14 MB, `vec-*.csg` 19,37 MB, `vis-*.csg` 0,20 MB, `actor_state` 0,49 MB, `time_index` 0,16 MB = 29,2 MB bei 18,7 MB Nutzlast (Space-Amp 1,56×). Zusätzlich im Betrieb WAL (22 MB vorab genullt). SPEC §5.1: „Inhalte liegen doppelt vor, als SSTable V5 und als CSG2-Segment; das Manifest verweist auf beide". Bekannte Schwäche: Manifest kann auf fehlende Datei zeigen (D-207 §2.4), Segmente nach Absturz nur nutzbar, wenn auf letztem Stand. 40.644 Zeilen Rust im Store vs. 363 Zeilen SQLite-Adapter (112× Wartungslast).
**Anker:** `crates/contextra-store/src/lsm/flush.rs`, `csg2.rs`, `sstable/builder.rs`, `manifest/*`, `docs/entscheidungen/D-207-store-kern.md`.
**Offen:** Welche bewährte Architektur erfüllt gleichzeitig: crash-sicher, 1 Wahrheit, ≤ 3,5× WA, physisches Löschen in O(betroffene Bytes), Indizes als ableitbarer Cache, kein `tokio`, ≤ 128 MiB RAM (Micro)? Kandidaten zu prüfen: WiscKey/Bitcask-artiges Wert-Log + Index, LMDB/redb (CoW-B-Baum), Fjall/SlateDB/TidesDB, FASTER, Lucene-/Tantivy-Segmentmodell, SQLite+WAL+FTS5+sqlite-vec, TigerBeetle-Log-Design. Konkrete Entscheidungsmatrix: härten (Format 8) vs. Neubau (Format 9) vs. Hybrid (redb als Schlüssel-Index unter eigenem Log).
**Akzeptanz:** Begründete Empfehlung mit Aufwand in Personenwochen, Migrationspfad, Risiko.

## P03 – Commit-Latenz: 7,3 ms je Einzel-Commit vs. 2,2 ms rohes `fdatasync`; Group-Commit-Kurve  `[VERIFIZIERT, Ursache HYPOTHESE]`

`wal_bench`: `MFW5_Commit_Throughput/concurrent_commits/1` = 7,34 ms (136 Commits/s); `/8` = 10,1 ms (795/s); `/32` = 11,3 ms (2.840/s). `lsm_concurrency_bench`: 1 Writer 7,87 ms, 4 Writer 9,45 ms, 16 Writer 9,88 ms, 32 Writer 10,0 ms. Roh-Baseline `MFW5_VfsFile_Sync_Baseline`: `prezeroed_write_at_sync_data` 2,21 ms, `growing_write_at_sync_all` 5,71 ms (2,58× langsamer). `engine_end_to_end/insert_durable_fsync_per_commit` = 2,34 ms. `sys_bench`: `durable_flush_file_no_meta` 2,28 ms, `..._with_meta` 5,02 ms, `durable_file_sync_data` 5,75 ms (CV 9,9 %), `write_all_durable_4k` 25,2 µs (CV 37 %, nicht belastbar).
**Befund:** Der Single-Writer-Commit im WAL-Pfad kostet ~3,3× den Roh-`fdatasync` einer vorab genullten Datei; der Engine-Commit (2,34 ms) liegt aber auf Roh-Niveau – die Benchmarks widersprechen sich und messen vermutlich unterschiedliche Pfade (Prezero-Wachstum, zusätzliche Syncs, Verzeichnis-Sync, Tokio-Aktor-Hop). Ursache nicht isoliert.
**Anker:** `lsm/actor.rs` (Gruppenbildung, Prezero), `wal/mfw5.rs` (`encode_frame`), `benchmarks` `wal_bench.rs`, `lsm_concurrency_bench.rs`.
**Offen:** Mindestlatenz eines durablen Appends auf Consumer-NVMe/eMMC/Orin; adaptive Gruppenbildung (Commit-Delay à la PostgreSQL `commit_siblings`), Einzel-Sync-Garantie (`fdatasync` vs `O_DSYNC` vs FUA), Latenz-Obergrenze für P0 (Physical AI).
**Akzeptanz:** Einzel-Commit ≤ 1,2× Roh-`fdatasync`; Gruppen-Kurve ohne Latenzstufe; p99/p50 ≤ 3 (fsync-Hardware-Probe zeigt p99 30,9 ms Append).

## P04 – Kaltstart: WAL-Replay 2,76 s (10.002 Frames), Open 301–490 ms vs. SQLite 10 ms; RSS 101 MiB vs. 9,4 MiB  `[VERIFIZIERT]`

`r1_measure`: sauber geschlossen `open_ms` 301,2 (3 Segmente geladen, 0 Frames); mit 21 MiB WAL-Rest `open_ms` 2.758 ms, `open_frames_replayed` 10.002 (≈ 245 µs/Frame; R1-Ziel ≤ 1,5 s verfehlt, Pflicht ≤ 5 s erfüllt). `storebench` (10k, dim 384): Kaltstart gesamt 490,6 ms vs. 10,17 ms; `open` 485,5 ms vs. 0,88 ms; RSS 101,1 vs. 9,4 MiB. `engine_open/reopen_2k_chunks` 15,5 ms. `Engine::open` ruft `LsmStorage::open_with_applier` (Replay jedes WAL-Frames synchron durch den `EngineApplier`: Tokenisierung, Index-Insert) und danach `reload_manifests`.
**Befund:** Replay ist O(Frames) mit voller Anwendung (inkl. Text-Indexierung) pro Frame; es gibt keinen Checkpoint, der die WAL-Länge begrenzt (Prezero-WAL 22 MB bleibt bis `close`). Beim sauberen Öffnen werden RAM-Sichten (Text-, Vektor-, Vis-Index) aus Segmenten komplett in den Heap geladen statt per mmap/lazy genutzt.
**Anker:** `crates/contextra-engine/src/engine.rs` (`Engine::open`), `crates/contextra-store/src/lsm/recovery.rs` (`open_full`), `engine/src/apply/mod.rs`, `store/src/wal/mfw5.rs` (`replay_segment_streaming`).
**Offen:** Parallelisiertes/pipelined Replay (Decode ∥ Apply), periodischer WAL-Checkpoint nach N Frames/MB, direkt mmap-fähige Index-Formate (FST/Tantivy, usearch `view()`, DiskANN-Layout), „instant restart" (Aerospike/RocksDB Recovery), Lazy Hydration von Index-Teilen.
**Akzeptanz:** Open nach Crash mit 10k Frames ≤ 500 ms (Standard), ≤ 1,5 s (R0); Open 10k clean ≤ 50 ms; RSS nach Open ≤ 1,5× SQLite-RSS+Vektorgröße.

## P05 – HNSW: Voll-Rebuild aus Snapshot, Settle 60 s/106 s, Latenzklippe 20k→30k  `[VERIFIZIERT]`

`scale-100k` (dim 128): `search_p50` 188 µs (1k), 303 µs (2k), 537 µs (4k), 672 µs (6k), 800 µs (8k), 935 µs (10k), 1,70 ms (20k), **6,15 ms (30k)**; `settle_secs` 0,002 (10k), **60,2 (20k)**, **105,9 (30k)**; RSS 38,7 → 83,8 → 131,4 MiB. `hnsw_bench` (20k × 384): `hnsw_ef64_k10` 901 µs, `filtered_1pct_k10` 462 µs, `flat_20k_384_scratch` 1,61 ms. `harness_ann_synthetisch` (Zufallsvektoren): Recall@10 ef=10 0,324, 50 → 0,54, 100 → 0,72, 200 → 0,87, 400 → 0,95 (416 QPS).
**Code:** `engine/src/apply/views.rs`: `HNSW_MIN_VECTORS = 20_000`, `HNSW_MIN_TAIL = 8_192`; „Der Applier schreibt nur in den Flat-Tail; ein Hintergrundjob baut den HNSW aus einem Snapshot des Tails und veröffentlicht ihn atomar; HNSW([0,covered)) ∪ Flat([covered,next))". Jeder Rebuild baut den Graphen neu (nicht inkrementell) → Aufbauzeit wächst superlinear; während des Aufbaus wächst der exakt gescannte Tail → Latenzklippe. ~3,5 ms/Insert (dim 128) ist ein Vielfaches von usearch/hnswlib-Größenordnungen.
**Anker:** `engine/src/apply/views.rs`, `vector/src/hnsw/{core_insert,core_rebuild,core_search,batch,view}.rs`, `vector/src/index.rs` (`DEFAULT_FLAT_BUDGET_BYTES`), `vector/src/flat.rs`.
**Offen:** Inkrementelles, nebenläufiges Einfügen (lock-arm), Parallel-Build mit n Kernen, `Fresh-DiskANN`/Vamana-Streaming, LSM-artiges Segment-Merging von Graphen (Qdrant/Milvus/Weaviate), IVF-/RaBitQ-/PQ-Alternativen bei 20k–500k, ACORN-1 vs. -γ, Build-Zeit-Budget je Profil (Micro: 1 ComputePool-Thread), Recall auf realen Embeddings statt Zufallsvektoren.
**Akzeptanz:** Insert-getriebene Indexpflege ohne Voll-Rebuild; Settle(30k, dim 384) ≤ 10 s auf 4C; Search p50 monoton ≤ 1,5 ms bis 100k bei Recall@10 ≥ 0,95 (reale Embeddings).

## P06 – Linearer Flat-Scan und nicht beschleunigte SQ8-Kernel  `[VERIFIZIERT]`

Unter 20.000 Vektoren sucht die Engine linear: 188 µs (1k) → 935 µs (10k), Hybrid 2,32 ms (10k). `hnsw_bench`: `flat_sq8_k10` 1,62 ms ≈ `flat_20k_384_scratch` (f32) 1,61 ms → SQ8 bringt **keinen** Vorteil. `sq8_bench` (dim 1536): `asymmetric_dist_cosine` **2,82 µs**, `symmetric_dist_cosine` 5,33 µs, `quantize` 21,8 µs, `dequantize` 4,5 µs; zum Vergleich `cosine_f32_own_simd` bei 1024 d 219 ns, `dot_product_u8_own_simd` bei 1024 d 97 ns. SPEC verlangt „exakter SQ8-SIMD-Scan bis 5.000 Slots (`EXACT_SQ8_SCAN_THRESHOLD`) + f32-Nachbewertung Top-3k".
**Code:** `vector/src/quantize/mod.rs::asymmetric_dist` ist eine skalare Schleife (`f32::from(qu8)*inv_s + min_v`, drei Akkumulatoren) ohne `contextra-simd`-Kernel; `euclidean_distance_sq_f32_u8` existiert im SIMD-Crate, Cosine/Dot nicht genutzt.
**Offen:** Optimales SQ8-Schema für schnelle Integer-Dot-Produkte (Query ebenfalls quantisieren, VNNI/`vpdpbusd`/NEON `sdot`, ARM `i8mm`), Per-Dimension-Skalen vs. globale Skala (Genauigkeit/Speed), Scan-Layout (Blocking, SoA/„FastScan"-Stil mit PQ4/PQ-Shuffle, RaBitQ 1-Bit + Reranking), Speicherbandbreitengrenze (20k×384×4 B = 30,7 MB in 1,61 ms ≈ 19 GB/s = RAM-limitiert), Normalisierte Vektoren + reines Dot.
**Akzeptanz:** SQ8-Scan ≥ 4× schneller als f32-Flat bei Recall@10 ≥ 0,99 nach Rescoring; 10k×384 Flat ≤ 150 µs.

## P07 – RAM-Footprint, ASan-Spike und Speicherflake  `[VERIFIZIERT, Ursache HYPOTHESE]`

`r1_measure` (10k × 384): RSS nach Open 62,8 MiB, Spitze 65,6 MiB (Nutzlast 17,84 MiB, Vektoren f32 14,6 MiB). `scale-100k` (30k × 128, 14,6 MiB Vektoren): RSS 131,4 MiB / PSS-anon 125 MiB (≈ 9× Vektorgröße). SPEC §5.7 verlangt nur SQ8-Codes + Topologie im RAM (36,6 MiB bei 100k×384). `storebench`: 101,1 MiB vs. SQLite 9,4 MiB. ASan-Fehlschlag `differential_redb_under_memory_pressure_large_values`: RSS +83,22 MiB (87.261.184 B) bei Op-Index 20 trotz nur 1,40 MiB Payload (Schwelle 71.505.364 B). Flake `contextra::ps_speicher::f01_updates_lassen_den_speicher_nicht_wachsen`: +46.336 KiB (1 von 3 Läufen, nur parallel).
**Befund:** (a) Der ASan-Lauf setzt nur `ASAN_OPTIONS=detect_stack_use_after_return=1`; ASan hält freigegebenen Speicher standardmäßig bis 256 MiB in Quarantäne und zählt Shadow-Memory/Redzones im RSS → ein RSS-basierter Schwellwert ist unter ASan methodisch ungültig (HYPOTHESE). (b) `erase`-Pfad klont ganze Segmente (`bytes.clone()` in `purge_segments::plan`). (c) glibc-Arenen/Fragmentierung unter Parallellast erklären `f01` plausibel. (d) In RAM liegen f32-Vektoren (Flat-Tail/HNSW) statt SQ8.
**Anker:** `store/tests/differential/redb_operation_sequence.rs` (Z. ~866–904), `crates/contextra/tests/ps_speicher.rs`, `store/src/budget.rs`, `engine/src/apply/views.rs`, `store/src/erasure/purge_segments.rs`.
**Offen:** Zuverlässige Speicherbudget-Durchsetzung (zählender `GlobalAlloc`/jemalloc-stats statt RSS), Allocator-Wahl (mimalloc/jemalloc `dirty_decay_ms`, glibc `M_ARENA_MAX`, `malloc_trim`), Arena-/Bump-Allokation für Index-Bau, Zero-Copy-Lesen (mmap read-only Segmente, `madvise`), ASan-konfigurierte Speichertests (`quarantine_size_mb`, `ASAN_OPTIONS`).
**Akzeptanz:** RSS(100k×384, Standard) ≤ 0,70·(SQLite+sqlite-vec) oder ≤ 512 MiB; Speicherbudget wird per Allokationszähler durchgesetzt; kein RSS-Test unter ASan.

## P08 – Erase: O(N)-Segment-Rewrite, verlorener Fehlerkontext, Abbruch im Scale-Harness  `[VERIFIZIERT, Auslöser HYPOTHESE]`

`scale-100k` bricht bei 2.000/10.000/30.000 Dokumenten in der Erase-Phase mit `Error: Storage("erasure io error")` ab (`reopen = null`, `erase = null`). **Code:** `erasure/purge_segments.rs::plan()` liest für jeden `erase` ALLE Nicht-`Vis`-Segmente vollständig (`read_checked_segment`) und klont sie (`bytes.clone()`); `erase_segments_inner` schreibt betroffene Segmente neu, `append_batch` ins Manifest, dann `pending.remove_after_commit(&obsolete)`; danach `if pending.any_outstanding(&obsolete) → Err(ErasureError::Io("segment cleanup: old segments still pending deletion"))`. In `contextra-types/src/erasure.rs:733` wird `ErasureError::Io(_)` zu `ContextraError::Storage("erasure io error")` abgebildet – der eigentliche Grund (String) geht verloren. Kosten: Löschen EINES Dokuments schreibt ~Segmentgröße (vec-Segment 19,4 MB bei 10k×384) neu; bei 100 Erases = 100 Segment-Rewrites.
**HYPOTHESE:** Die alten Segmente werden noch von Lesern/Leases (Suchsnapshots, Hintergrund-Indexbau, `file_lease.rs`) gehalten → `any_outstanding` bleibt wahr → wiederholbarer Fehler, der im Harness nicht wiederholt wird. Unter Linux wäre `unlink` trotz offener Handles möglich; ein Aufschub verlängert aber die Existenz der Rohdaten auf der Platte (DSGVO-Garantiegrenze).
**Anker:** `store/src/erasure/{purge_segments,purge_lsm,gate,journal,pending}.rs`, `store/src/file_lease.rs`, `types/src/erasure.rs`, `benchmarks/.../scale_100k.rs` (Erase-Phase Z. ~515–560), `engine/src/collection/purge.rs`.
**Offen:** Delete-aware LSM (Lethe/FADE, Persistenz-Latenz-Schranke), kleinere Segmente/Partitionierung, per-Record-Verschlüsselung + Crypto-Shredding statt Rewrite, Löschlisten + verzögerter Batch-Rewrite mit Nachweis, Hole-Punching (`fallocate(PUNCH_HOLE)`), Garantiegrenze auf SSD (Wear-Leveling, TRIM), Fehlerprojektion (`source()`-Kette ohne PII), Fortsetzbarkeit.
**Akzeptanz:** Erase-Kosten ∝ betroffene Bytes (nicht Segmentgröße); 100 Erases auf 30k-Bestand ≤ 5 s gesamt; Fehlertext enthält Ursache; Löschnachweis (0 Byte-Treffer) bleibt.

## P09 – Cutover-Race: Pin (CommitSeq) und View (Generation) sind nicht atomar  `[KORREKTUR + VERIFIZIERT]`

Test `collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht` scheitert in 6/6 Läufen und unter TSan (`GenerationId(0) != GenerationId(1)`, Z. 231). **Code-Befund:** `pin_view_hook::fire()` steht nur in `explain()` (collection/mod.rs ~Z. 465), NICHT in `build_scope()` (Z. 820–839). Der Test installiert den Hook, ruft aber `build_scope` → Hook feuert nie → `compact_now()` läuft nie → `gen` bleibt 0. Ursache des Rotlaufs: Test-/Implementierungs-Mismatch (Commit „physical-ai stabilisierung"). **Echte Gefahr:** In `build_scope` und `explain` wird erst `storage.pin_current()` (Snapshot-`CommitSeq`) und danach `scope_view()` (aktuelle Generations-Sicht) gelesen. Läuft dazwischen ein Compaction-Cutover (neue `GenerationId`, neu nummerierte Slots), kombiniert der Scope eine alte Seq mit einer neuen Slot-Nummerierung → leerer/falscher Scope (Verletzung `INV-SEARCH-1`).
**Anker:** `engine/src/collection/mod.rs` (`build_scope`, `explain`, `pin_view_hook`, `scope_view`), `collection/search_slots_tests.rs` (Z. ~205–235), `engine/src/apply/{mod,views}.rs`, `apply/cutover_tests.rs`, `search/scope.rs`.
**Offen:** Welches Verfahren gibt einen atomar konsistenten `(CommitSeq, GenerationId, View)`-Snapshot ohne globale Sperre: ein einzelner atomar publizierter `Arc<Versioned>`, Seqlock-/Retry-Validierung, Epoch-basierte Reklamation (`crossbeam-epoch`), RCU/„left-right", MVCC-Snapshots (LMDB/redb). Loom-/Shuttle-Modell gegen Produktionscode.
**Akzeptanz:** Test feuert Hook in beiden Pfaden und ist deterministisch grün; Loom-Test über echte Typen; keine Wartezeit auf Cutover im Lesepfad.

## P10 – Bulk-Ingest-Kill: `collection not found: default`; Katalog-Durability und Resume  `[KORREKTUR / HYPOTHESE]`

`e2e_3_kill_during_bulk_ingest` (3/3 rot): Nach `SIGKILL` 400 ms nach Prozessstart liefert `contextra search kopfaaaa --json` Exit 3 `collection not found: default`. Die Benchmark-Spezifikation empfiehlt „Katalog-Erstellung vor dem Bulk-Ingest durabel syncen". **Code:** `Contextra::ingest_path` legt die Collection bei Bedarf über `create_collection` an (zwei `submit_commit`: `CreateCollection`, dann `BindFingerprint`), beides durable Commits. Ein Kill vor Abschluss der Open-Phase (`Engine::open` ~300 ms+) oder vor dem ersten Commit erklärt den Befund ohne Durability-Fehler (**HYPOTHESE: Test-Race, kein Produktdefekt**). Weitere Lücke: `create_collection` und `BindFingerprint` sind zwei Commits – ein Kill dazwischen hinterlässt eine Collection ohne Bindung (Dimension 0).
**Offen/Experiment:** Diskriminierung: Kill nach Collection-Commit vs. davor (Poll auf Katalog); atomarer Doppelcommit; `search` auf nie angelegter Collection → leeres Ergebnis vs. NotFound (Semantik, SQLite-`IF NOT EXISTS`-Analogie); Crash-Konsistenz-Testmethodik (ALICE, CrashMonkey, LazyFS, Antithesis/Deterministic Simulation), idempotentes Wiederaufnehmen von Bulk-Ingest.
**Anker:** `tests/e2e/tests/e2e.rs` (Z. ~214–270), `crates/contextra/src/lib.rs` (Z. ~130–200), `engine/src/engine.rs` (`create_collection`, `collection`), `crates/contextra-cli/src`.

## P11 – SIMD-Numerik: flakiger `dot`-Test (n=385) und ISA-übergreifende Determinismus-Zusage  `[HYPOTHESE / OFFEN]`

`kernel_ulp_randlaengen::kernels_stimmen_mit_skalar_auf_randlaengen` scheitert in 5/6 Läufen und unter ASan („dot n=385"), ab Proptest-Fall 120 von 128 (`successes: 119`); Toleranz `|a−b| ≤ 1e-4·max(|a|,|b|,1)`; Eingaben `U(−10,10)`, n ∈ {1,15,16,17,383,384,385}. Zwei alte Regression-Seeds liegen in `kernel_ulp_randlaengen.proptest-regressions`. **Code-Review** `kernels/avx2.rs::dot_product_avx2`: 4×8-Lane-FMA-Hauptschleife (32 Elemente), 8er-Schleife, horizontale Summe, skalarer Rest, Rückgabe `-dot` – Rest-Handling für 385 = 12·32 + 1 korrekt. **Eigene Emulation** (f32-FMA-Lanes, 400 Fälle/n): 0 Fehlschläge; Fehler vs. f64 bis 2,5e-4 bei n=385 (Auslöschung) – die einfache „Testorakel-zu-eng"-Hypothese erklärt die beobachtete Rate NICHT vollständig; die vollen Fehl-Vektoren fehlen in der Evidence (`failures.md` behält nur 200 Zeilen).
**Struktureller Widerspruch:** SPEC verspricht „gleiche Eingabe + Zustand + Seed liefern bytegleiche Ergebnisse" (Produktversprechen 4); Kernel-Dispatch (AVX-512 / AVX2+FMA / NEON / skalar) nutzt je ISA unterschiedliche Reduktionsbäume → unterschiedliche f32-Summen → andere Tie-Breaks im Top-k zwischen Geräten.
**Anker:** `simd/src/kernels/{avx2,avx512,neon,scalar}.rs`, `simd/src/dispatch.rs`, `simd/tests/kernel_ulp_randlaengen.rs`.
**Offen:** Korrektes Fehlermodell (`γ_n·Σ|aᵢbᵢ|`), Referenz mit Neumaier-/f64-Summation, bitreproduzierbare Reduktion (feste Baumstruktur über ISAs, integerbasiertes SQ8 als exakter Pfad, ReproBLAS/ExBLAS-Ansätze) und deren Kosten, Verhalten von `-C target-cpu`/FMA-Kontraktion, Miri/ASan-Grenzen für Intrinsics, Differentialtests mit `proptest`-Shrinking auf bedingungszahlbasierten Schwellen.

## P12 – NaN/Inf-Validierung (7–13×) und Normalisierung  `[KORREKTUR]`

`distance_bench`: `vector_public_cosine` 806 ns vs. `vector_trusted_cosine` 112 ns (dim 384), 1,53 µs vs. 179 ns (768), 2,99 µs vs. 318 ns (1536); `distance_nan_impact`: trusted 204 ns vs. validated 1,55 µs. **Code:** `compute_distance` (mit `validate_vector(a)`, `validate_vector(b)`) wird produktiv nicht benutzt – nur in `acorn/naive_reference.rs`; Index-Pfade validieren einmal an der Grenze (`validate_for_metric`, `validate_index_vector`, Query in `validate_request`) und rechnen mit `compute_distance_trusted`. Der 7–13×-„Overhead" ist daher überwiegend ein Benchmark-Artefakt. Real bleibt: `validate_vector` nutzt `iter().all(is_finite)` (frühes Ende, nicht vektorisiert, ~0,9 ns/Element); Query-/Insert-Grenze kostet bei 384 d ~350 ns, bei Massen-Ingest vernachlässigbar. Zusätzlich: Cosine (174 ns bei 768) vs. Dot (103 ns) → vorab normalisierte Vektoren sparen ~40 %.
**Anker:** `vector/src/distance.rs` (Z. 20–135), `vector/benches/distance_bench.rs`, `distance_nan_impact_bench.rs`, `simd/src/dispatch.rs`.
**Offen:** Branchlose SIMD-Finite-Prüfung (Exponentenmaske), typisierte `FiniteVec`/`Normalized`-Newtypes (Beweis durch Konstruktion), Normalisierung beim Insert, Metrik-Wahl, Kopplung an `API-Budget` (126 > 120 `pub fn`).

## P13 – I/O-Strategie: O_DIRECT + S3-FIFO (SPEC) vs. Messung; Kaltcache-Lücke; mmap-Verbot  `[VERIFIZIERT, Folge offen]`

`sys_bench`: `buffered_fadvise_point_read_4k` 1,03 µs vs. `o_direct_point_read_4k` 103 µs (100×); `buffered_fadvise_rerank_30x4k` 30,9 µs vs. `o_direct_rerank_30x4k` 3,11 ms (100,6×). `sstable_bench`: `point_lookup_with_cache` 890 ns vs. `without_cache` 3,42 µs (3,84×); Bloom-Miss 18,2 ns; Sequential Scan 1,11 GiB/s. `block_cache_bench`: 8 Threads 54,2 µs, 16 Threads 84,5 µs, 32 Threads 152 µs (CV 11,6 %). SPEC §5.7: `O_DIRECT` für versiegelte Dateien über S3-FIFO-Cache, „`mmap` gibt es nicht", kein `io_uring`; Rerank der Top-3k aus dem Log-Record (3 ms bei O_DIRECT-Kaltpfad passt nicht ins P-Budget). Alle Messungen laufen mit **warmem** Page-Cache (`page_cache_dropped=false`) – die Buffered-Zahl ist Cache-Hit, die O_DIRECT-Zahl ist rohe Gerätelatenz (~100 µs QD1). Echte Kaltlesezahlen fehlen.
**Anker:** `sys/src/*` (Direct-I/O, `mmap`, Durability), `store/src/sstable/{io,block_cache,reader}.rs`, `store/src/io_seam/real_fs.rs`, `store/src/io_budget.rs`, D-196, `sys/benches/sys_bench.rs`.
**Offen:** Ist O_DIRECT + eigener Cache auf Edge-Geräten (eMMC, Orin-NVMe, kleine RAM-Budgets) besser als Page-Cache + `fadvise`/`madvise` für unveränderliche Segmente? (CIDR'22 „Are you sure you want to use MMAP…", LeanStore/Umbra Pointer-Swizzling-Argumente, RocksDB-/Scylla-/TigerBeetle-Erfahrungen), Linux 6.x `RWF_DONTCACHE`/uncached buffered I/O, `io_uring` registered buffers, SQPOLL-Kosten, Rerank-Batching (30 Records parallel mit `preadv2`/io_uring), Prefetch (`readahead`), cgroup-v2-Speicherbegrenzung statt Cache-Eigenbau, Doku zu Page-Cache-Löschgarantien (DSGVO: Pages nach `unlink`).
**Akzeptanz:** Kalt-/Warm-Messmatrix; Entscheidung begründet mit Latenz-p50/p99 und RAM-Budget pro Profil.

## P14 – Concurrency-Skalierung und Lock-Contention  `[VERIFIZIERT; Defektgrad GERING-MITTEL]`

`engine_core_bench`: `search_hybrid_top10_1_callers` 720 µs; `..._16_callers` 3,40 ms je Aufruf (≈ 3,4× Durchsatz auf 4C/8T – nahe an dem, was die Hardware hergibt). `storebench`: Suche 1T p50 3,22 ms, 8T p50 11,9 ms (p99 18,6 ms). `block_cache_bench` 32 Threads 152 µs (Streuung, Swap-gestört). `memtable_bench`: BLAKE3-Voll-Key-Sharding 2,16 ms vs. altes First-Byte-Sharding 15,8 ms (7,3×). Aufbau: Tokio-Runtime + `search_slots`-Semaphor (`available_parallelism`) + `rayon::join(Vector, Text)` + `ComputePool` – Suche ist laut D-198 „nicht auf dem Executor".
**Offen:** Interferenz rayon-in-tokio (`spawn_blocking`), Work-Stealing vs. feste Pools auf 1–2 Kernen (Micro: `ComputePool=1`), Cache-Line-/False-Sharing-Analyse, lock-freie Leserpfade, NUMA/Big.LITTLE (Orin, Cortex-A), Tail-Latenz unter Last (p99.9 7,0 ms bei Writes parallel).
**Anker:** `engine/src/collection/mod.rs` (`search`), `engine/src/search/*`, `store/src/sstable/block_cache.rs`, `store/src/memtable.rs`, `store/src/lsm/lock_order.rs`, `store/src/sync.rs`.

## P15 – Range-Scan/Zero-Copy und Lesepfad gegen redb  `[VERIFIZIERT (DEGRADED), INVALID für competitive_kv]`

`redb_comparative_bench`: `range_scan` 119 µs (Contextra) vs. 80 µs (redb zero-copy) vs. 162 µs (redb copied); Sequential Write 437 ms vs. 587 ms (Contextra besser); Random Read 1,28 µs vs. 1,71 µs; Mixed 41,3 vs. 41,8 ms. `competitive_kv` (INVALID, 8.589 Swap-Seiten): Scan 10k 6,09 ms vs. 1,68 ms (redb borrowed); Random Read 100k 295 ms vs. 180 ms; sequential write 1M 7,42 s vs. 6,80 s; Recovery clean 4,53 ms, unclean 43,7 ms (1M). Hinweis: Wiederholung unter Swap-freien Bedingungen nötig.
**Offen:** Leihende Cursor ohne Allokation (SPEC §5.7 verlangt sie), Block-Prefetch, Prefix-Kompression/Restart-Punkte, Index-Block-Layout; Stand der Technik bei Fjall/redb/LMDB/Turso-Limbo.
**Anker:** `store/src/sstable/{cursor,reader,block_search}.rs`, `store/src/lsm/scan.rs`, `store/benches/redb_comparative_bench.rs`, `bench/benches/competitive_kv.rs`.

## P16 – Hybrid-Retrieval-Qualität ungemessen: Fusion, echte Embeddings, Reranking  `[VERIFIZIERT als Messlücke]`

Alle Vektoren in R1/Scale sind Zufallsvektoren; Recall@10 = 1,000 (trivial, Flat). Synthetisches Szenario B (Cross-Encoder) „NICHT AUSGEFÜHRT (`Capability unsupported: onnx-reranker`)". BM25-DE-Mini gesättigt (NDCG@10 = 1,0 bei 200 Dokumenten). `storebench`: Recall@10 0,9719 vs. SQLite 0,9688 (+0,003 < Schwelle +0,02), MRR 0,8788. Fusion: gewichtetes RRF (`RRF_K=60`), Ist-Gewichte Vektor 1,0 / Text 0,65 / drittes Signal 0,35; Soll-Kandidat Text 0,65 / Vektor 0,35 (D-206/B-102 – Umstellung erst nach Messung). SPEC verlangt Kalibrierung (`ECE ≤ 0,05`, `AUROC ≥ 0,80`) auf Rohsignal-Features.
**Offen:** Geeignete deutsche/multilinguale Embedding-Modelle für Edge (Größe/Latenz: multilingual-e5-small, bge-m3, jina-v3, Nomic …) und Quantisierungsrobustheit (SQ8, RaBitQ), Lernfreie Fusion vs. Convex-Combination vs. gelerntes Re-Ranking, Late Interaction (ColBERT/PLAID) im Speicherbudget, Evaluationssätze (GermanQuAD, GermanDPR, MTEB-de, BEIR-Subsets, MIRACL), Kalibrierungsmethodik, Abstention.
**Anker:** `engine/src/search/{fusion,signals,hydrate,calibration/*,dibud}.rs`, `benchmarks/contextra-bench/src/*`, `docs/research/*`.

## P17 – Physical-AI-Echtzeit: Tail-Latenz, Jitter, Speichersperre, Schreibpfad P0  `[VERIFIZIERT als Messlage]`

Messlage: `fsync` Append p99 30,88 ms (Median 5,48 ms); `write_all_durable_4k` CV 37 %; Search p99.9 unter Schreiblast 7,02 ms; Thermik-Spitze 94,2 °C; `RLIMIT_MEMLOCK` 8 MiB → `mlock(FailClosed)` im Compliance-Profil blockiert. SPEC §8: Viersäulen-Thread-Topologie, `try_observe` P0–P3 mit Coalescing, `DeadlineGuard` alle 64 Schritte, `Anytime`-Pfade (z. B. `find_paths_stoppable_deadline_stride` 22 µs vs. 399 µs), monotone Zeit `CLOCK_BOOTTIME`, `INV-ROB-1` (nie im Regelkreis).
**Offen:** Stand der Technik für In-Process-Gedächtnis in Robotik (ROS 2/`rclcpp`-Echtzeitmuster, `PREEMPT_RT`, `SCHED_DEADLINE`/`SCHED_FIFO`, `isolcpus`, `mlockall`, HugeTLB), wait-/lock-freie Beobachtungs-Ingest-Warteschlangen (Disruptor/MPSC-Ring, `crossbeam`, `rtrb`), Allokationsfreier Heißpfad nach Init (Arena/Pool), Jitter-Messung (`cyclictest`, `rtla`, `perf sched`), Verhalten von `fdatasync` im RT-Kontext (Prioritätsinversion, Writeback-Kontrolle `sync_file_range`, Journal-Commit-Intervall), Jetson-Besonderheiten (Unified Memory, eMMC/NVMe), p99.9-Zielwerte.
**Anker:** `engine/src/maintenance/*`, `store/src/lsm/actor.rs`, `store/src/system_pressure.rs`, `store/src/io_budget.rs`, `sys/src/*`, SPEC §8.1–8.2, D-186/D-187/D-198/D-204.

## P18 – Verifikationsarchitektur: Loom-Attrappen, Miri-Timeout, TSan-Fehler, deterministische Simulation  `[VERIFIZIERT]`

`loom__store` (15 Tests) und `loom__testkit` (8 Tests) laufen grün, importieren aber keinen Produktionscode (lokale Mock-Modelle) → als „Attrappe" gewertet. Echte Produktions-Loom-Tests: `engine` (3), `vector` (3). `miri__store__sb` TIMEOUT (20 min, 0 ok/19 ausgelassen), `miri__store__tb` PARTIAL (5 ok); Abbruch: `fsync is only supported on file-backed file descriptors` in `contextra_sys::durability::raw_os_sync_file` (`sys/src/durability.rs:89`). `san__tsan__store`: `chaos_power_cut` scheitert beim Bauen des `chaos_writer`-Examples (`profile b01ac59838ebdade is not defined`, -Zbuild-std). Alle 8 `contextra-ingest`-Fuzzer starten nicht (`[package.metadata] cargo-fuzz = true` fehlt in `ingest/fuzz/Cargo.toml`). `contextra-adapt`: 0 Tests. Stark: Power-Loss P6 5/5 (Crash-Prefix-Enumeration), 753 Store-Tests × 6 Läufe grün, 11.244 echte Sync-Syscalls per strace, SIGKILL 4.788 Acks ohne Verlust.
**Offen:** Wie testet man Lock-/Epoch-/Publish-Protokolle gegen Produktionscode mit Loom/Shuttle (`cfg(loom)`-Shims für `sync`-Typen), deterministische Simulation à la FoundationDB/TigerBeetle-VOPR/`madsim`/`turmoil`/Antithesis mit simulierter VFS und Zeitsteuerung, Miri-taugliche VFS-Abstraktion, Kani/Verus/Prusti für Frame-Parser und Superblock-Zustandsmaschine, Crash-Emulation (LazyFS, dm-log-writes, CrashMonkey), Mutationstests (`cargo-mutants`).
**Anker:** `store/src/{loom_api,sync}.rs`, `store/tests/loom_gate.rs`, `testkit/*`, `store/tests/chaos_power_cut*`, `sys/src/durability.rs`, `ingest/fuzz/Cargo.toml`, `mutants-guarantees.toml`.

## P19 – Messmethodik und Referenzhardware  `[VERIFIZIERT]`

Befunde: `competitive_kv` 12 Messungen INVALID (8.589 Swap-Seiten, 447 Major Faults); 8 Targets DEGRADED (1–4 Swap-Seiten); `harness_storebench` 3 statt ≥ 5 Wiederholungen, Thermik 94,2 °C ≥ 88; 1 Messpunkt CV 37 %; `RLIMIT_MEMLOCK` 8 MiB; Build ohne `-C target-cpu=native` (portabel) – gut für Portabilität, aber ohne Aussage über ARM64/NEON/Jetson; keine echten Embeddings; kein Kaltcache; `r1_confirmed=false`; Gesamtlauf 515,7 min, 286 Schritte (233 PASS, 50 FAIL, 1 TIMEOUT, 1 PARTIAL).
**Offen:** Methodik für belastbare Mikro-/Makro-Benchmarks auf Laptops/Edge (CPU-Pinning/`cset`, Frequenz-/Thermik-Kontrolle, `perf stat`, Kritische-Wert-Statistik/„changepoint"-Gates), Referenz-Benchmarks (ann-benchmarks, big-ann-benchmarks, VectorDBBench, BEIR, MTEB), ARM64-Messung (CI auf Graviton/Ampere, Raspberry Pi 5, Jetson Orin), Cloud-/Self-hosted-Runner mit stabilen NVMe, Messung von Flash-Verschleiß (SMART).
**Anker:** `tools/bench/*.py`, `benchmarks/*`, `docs/BENCHMARK_SPEZIFIKATION_2026-12-17.md` §2, §5.1.

## P20 – Gate-/Hygienefehler (sechs triviale Befunde) und API-Budget-Governance  `[VERIFIZIERT]`

1. `contextra-text/src/memory_index.rs:219:52` `DocIdRaw::try_from(key.0).ok()` verletzt Clippy-Regel D-93 (kein stilles Verwerfen).
2. `contextra-vector` `registration_gate::pub_fn_and_file_budget`: 126 `pub fn` > 120 (6/6 + ASan + TSan) – das Zählen von `pub fn` ist ein Goodhart-Maß; Alternativen: `cargo-public-api`, `pub(crate)`-Disziplin, Facade-Module.
3. `contextra-ingest/fuzz/Cargo.toml` ohne `[package.metadata] cargo-fuzz = true` (8 Fuzzer).
4. `benchmarks/contextra-bench/tests/r1_measure_smoke.rs:28` erwartet 15 Metriken, Bericht liefert 16.
5. `contextra-graph/benches/csr_traversal_bench.rs:57:18` nutzt `EntityId 0` (reserviert) → Panic – Typ sollte `NonZeroU64` sein (Illegal state unrepresentable).
6. `contextra-adapt` hat 0 Tests (`--lib`), gewertet als FAIL.
Dazu: `contextra::ps_speicher::f01…` flaky (siehe P07), `contextra-e2e` Fehler (siehe P10).
**Offen:** Idiomatische Wurzelkorrekturen (statt Schwellen anheben) und Prozessregeln gegen Zähl-Gates.

---

# ANHANG: Benchmark-Spezifikation 2026-12-17 (vollständiger Text folgt unten in dieser Datei)
