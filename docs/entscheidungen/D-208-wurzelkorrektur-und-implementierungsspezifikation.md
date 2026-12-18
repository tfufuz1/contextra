# D-208 — Wurzelkorrektur und Implementierungsspezifikation (P01–P20)

**Status:** Angenommen 2026-12-18 · **Code-Basis:** `HEAD f8a57a739` · **Ergänzt / Präzisiert:** `D-184`, `D-185`, `D-196`, `D-197`, `D-198`, `D-201`, `D-202`, `D-203`, `D-204`, `D-207` · **SPEC:** §2.5, §4, §5, §6, §8, §9, §10, Anhang A

**Kurzfassung.** Der 8,5-Stunden-End-to-End-Lauf vom 17.12.2026 (`BENCHMARK_SPEZIFIKATION_2026-12-17.md`, 286 Schritte, 233 grün) sowie die anschließenden Tiefenanalysen (`PROBLEM_DOSSIER.md` und die beiden Deep-Research-Berichte unter `docs/`) belegen das harte Durability- und Löschfundament des Speicherkerns (5/5 erschöpfende Power-Loss-P6-Tests, 11.244 echte `fsync`/`fdatasync`-Syscalls, 50 `SIGKILL`-Zyklen mit 4.788 quittierten Writes und 0 Verlusten, 0 Byte-Treffer nach Löschung gegenüber 2 Residuen bei SQLite). Zugleich trennen die Analysen **fünf Mess- und Test-Artefakte** sauber von **realen Produkt-, Korrektheits- und Architekturdefekten**. Dieses Dokument legt die verbindliche Implementierungsspezifikation über alle betroffenen Crates in drei Wellen fest, harmonisiert das Stage-Gate zwischen Format 8 und Format 9 (`D-207` Abschnitt 1.5) und verknüpft jeden Befund `P01`–`P20` mit eindeutigen Backlog-Kennungen.

---

## 1. Kontext und Evidenz-Bereinigung

### 1.1 Fünf entlarvte Mess- und Test-Artefakte (kein falscher Umbau)

| Alarm aus Baseline 17.12. | Verifizierte Wurzelursache | Verbindliche Konsequenz |
| --- | --- | --- |
| **Write Amplification 38,8× / 116×** | `WAL_ZERO_BUF_BYTES = 64 KiB` (`crates/contextra-store/src/lsm/actor.rs:1331`) triggert unter Linux 7.3.3 (`ext4` Large Folios ab Linux 6.16) `folio_account_dirtied`, sodass `/proc/self/io write_bytes` je 2,1-KiB-Commit volle 64 KiB verbucht (~16× Verzerrung; real am Blockgerät ~2,96× im WAL-Mikrotest, ~6,0–6,1× real in Format 8 bei `grp = 1` durch Prezero + Doppelflush `SST` + `CSG2`). | Prezero auf 4 KiB senken, Pre-Warming asynchron auslagern, `upsert_batch` und `O_DIRECT\|RWF_DSYNC` nutzen; WA künftig ausschließlich über `/sys/block/*/stat`, cgroup v2 `io.stat` und SMART/EXT_CSD messen. |
| **Single-Commit 7,34 ms (`wal_bench`)** | `iter_custom` legt je Sample einen frischen Store an und amortisiert `prezero + sync_all + sync_dir` über zu wenige Iterationen. Stationär liegen `engine_core_bench` (2,34 ms) und `lsm_commit_probe_bench` (2,43 ms) bei ~1,1× Roh-`fdatasync`. | `wal_bench` auf stationäre Messung umstellen; kein Umbau der Krypto-Schicht. |
| **SIMD `dot n = 385` Proptest rot** | Kein AVX2-Tail-Bug (AVX2 ist 3,5× genauer als Scalar), sondern ein numerisch unzulässiges Testorakel (`1e-4` absolut ohne Konditionszahl $\sum |a_i b_i|$ bei Auslöschung). | Orakel in `crates/contextra-simd/tests/kernel_ulp_randlaengen.rs` auf exaktes `f64` mit Higham-Schranke umstellen + 0-ULP-Tail-Test für `n - 1`. |
| **ASan-RSS-Spike (+83,2 MiB)** | ASans 256-MiB-Standard-Quarantäne und Shadow-Memory machen `/proc/self/statm`-RSS-Assertions unter ASan methodisch ungültig. | RSS-Assertions mit `#[cfg(not(sanitize = "address"))]` absichern; `ASAN_OPTIONS=quarantine_size_mb=16:detect_leaks=1` setzen; in `ps_speicher` deterministisches `CountingAlloc` / `dhat` nutzen. |
| **Public-API NaN-Overhead (7–13×)** | Produktive Such- und Indexpfade nutzen bereits `compute_distance_trusted`; der Benchmark misst eine unbenutzte Referenzfunktion. | Branchlose SIMD-Bitmasken-Finite-Prüfung (`0x7F80_0000`) ergänzen; produktiven Hotpath nicht mit doppelter Validierung belasten. |

### 1.2 Explizite Anti-Liste (wo keine Zeit investiert wird)

1. **Kein Rewrite des AVX2-`dot`-Tail-Kernels** (Kernel ist korrekt).
2. **Kein Downgrade von AES-256-GCM-SIV auf AES-GCM** (Krypto kostet < 0,15 % der Commit-Latenz; Nonce-Misuse-Resistenz bleibt sicherheitskritisch).
3. **Kein Wechsel von `XxHash3_64` auf `foldhash` im MemTable-Sharding** (`memtable.rs` nutzt bereits `XxHash3_64`; `foldhash` bricht Determinismus, `D-185`).
4. **Kein `io_uring` als Pflicht-WAL-Pfad** (< 0,1 % Latenzgewinn bei Millisekunden-`fdatasync`, blockiert durch Docker-Seccomp und `RLIMIT_MEMLOCK = 8 MiB`).
5. **Kein `mmap` als Lesepfad** (`D-196`: `SIGBUS`, unkontrollierte Page-Cache-Verdrängung auf Jetson UMA, fehlende DRAM-Nullung).
6. **Kein Wechsel auf SQLite oder `redb` als alleinigen Primärkern** (SQLite verliert unter Parallellast, schreibt 2,9× langsamer durabel und hinterlässt 2 Byte-Residuen; `redb` erzeugt hohe CoW-Update-WA und nullt die Freelist nicht sofort).

### 1.3 Bereits am `HEAD f8a57a739` behobene Befunde (Verifiziert / Statisch geprüft)

Um Doppelarbeit zu vermeiden, sind folgende Teilpunkte aus der Baseline 17.12. am `HEAD f8a57a739` bereits geschlossen:

- `ac0346e3b`: Clippy `.ok()` in `crates/contextra-text/src/memory_index.rs` beseitigt; `[package.metadata] cargo-fuzz = true` in `crates/contextra-ingest/fuzz/Cargo.toml` ergänzt; `EntityId` ab `1` in `crates/contextra-graph/benches/csr_traversal_bench.rs`.
- `bc555b32c`: `Collection::pin_with_view` mit Retry-Schleife und verdrahtetem `pin_view_hook` in `build_scope` (`crates/contextra-engine/src/collection/mod.rs`). *Offen bleibt:* `ViewSlot { current, previous }` für echte Snapshot-Isolation ohne Pin-Verschiebung + Abdeckung von `get()` + Produktions-Loom-Test (`B-714`).
- `4f5755268`: `e2e_3_kill_during_bulk_ingest` pollt auf WAL-Segment statt starrem 400-ms-Sleep (`tests/e2e/tests/e2e.rs`). *Offen bleibt:* `EraseReserve::fill()` auf `fallocate(0)` (< 5 ms statt ~500 ms Nullung, `B-540`) und atomare `CreateCollection` + `BindFingerprint` (`B-55`).
- `1bc76992e`: `erase_replacement_name` begrenzt Dateinamenlänge gegen `ENAMETOOLONG` (`crates/contextra-store/src/erasure/purge_lsm.rs`) und reicht die IO-Ursache in `crates/contextra-types/src/erasure.rs` durch. *Offen bleibt:* PII-freies strukturiertes `ErasureIoStage` + `errno`, Synchronisation von `erase_segments_cost`/`erase_segments_inner` unter `flush_mutex` gegen `segment_merge` und saubere Trennung von `LeaseCheck::PendingBackupLease` (`B-56`).

---

## 2. Welle 0 / 1 — Sofort-Wurzelkorrekturen (Korrektheit, Hygiene, Messbasis)

**Ziel:** Alle realen Korrektheitslücken schließen, alle 50 roten CI-/Sanitizer-/Stress-Schritte beseitigen und unverzerrte Hardware-Messdaten (`E1`, `E2`) auf NVMe/eMMC erheben.

### 2.1 Atomare Collection-Anlage (`B-55`: `types` / `ports` → `store` → `engine`)

- **Ursache:** `CreateCollection` und `BindFingerprint` laufen heute in zwei getrennten Commits. Ein Absturz dazwischen hinterlässt eine Collection mit `expected_dim = 0` ohne Modellfingerabdruck.
- **Vertrag:** `CommitRequest::CreateCollection` trägt optional `expected_dim: Option<u32>` und `fingerprint_bytes: Option<Vec<u8>>` direkt in einem atomaren `MFW5`-Frame (Format 9: ein Log-Frame). Bestehende Aufrufer ohne Fingerabdruck übergeben `None`.
- **Abnahme:** Crash-Test nach `CreateCollection` mit `FaultFs` beweist, dass nach Neustart niemals eine Collection ohne ihren gebundenen Fingerabdruck sichtbar ist.

### 2.2 Snapshot-Isolation beim Cutover (`B-714`: `contextra-engine`)

- **Ursache:** Der Retry-Fix (`bc555b32c`) verhindert leere Scopes, verschiebt aber bei einem Cutover einen bereits gezogenen Pin auf eine neuere Sequenz. Zudem fehlt die Abdeckung für `get()` und ein Produktions-Loom-Test.
- **Vertrag:** `ViewSlot` hält `{ current: Arc<CollectionView>, previous: Option<Arc<CollectionView>> }` solange aktive Pins `< current.created_seq()` existieren. `acquire_consistent_snapshot()` für `build_scope()`, `explain()` und `get()` wählt bei `pin.commit_seq() < current.created_seq()` deterministisch `previous` (0 Retries bei 1 Cutover) und fällt nur bei ≥ 2 überlappenden Cutovern auf die Retry-Schleife zurück (`INV-SEARCH-1`).
- **Abnahme:** Produktions-Loom-Test unter `RUSTFLAGS="--cfg loom"` beweist 0 leere Scopes und 0 Sequenz-Sprünge.

### 2.3 Erase-Fehlertransparenz & Race-Freiheit (`B-56`: `types` → `store`)

- **Ursache:** Unstrukturierte Fehlertexte erschweren maschinelle Diagnose und riskieren Pfad-Leaks; `erase_segments_cost` und `erase_segments_inner` laufen ohne gemeinsame `flush_mutex`-Sperre gegen `segment_merge`; `LeaseCheck::PendingBackupLease` wird nicht sauber von echten I/O-Fehlern getrennt.
- **Vertrag:**
  1. `contextra-types/src/erasure.rs`: PII-freies `ErasureIoStage` (`Scan`, `Rewrite`, `Sync`, `Swap`, `Unlink`, `Reserve`) + `os_errno: Option<i32>` an `ErasureError::Io` (ohne Dateipfade oder Nutzdaten in Fehlermeldungen, `R-6`).
  2. `contextra-store`: `erase_segments_cost` und `erase_segments_inner` unter `flush_mutex` gegen `segment_merge` synchronisieren; `LeaseCheck::PendingBackupLease` liefert strukturiert `ErasureError::Busy` statt I/O-Fehler.
- **Abnahme:** 20× nebenläufiger `erase` + `segment_merge`-Stresstest grün; Unit-Test prüft PII-Freiheit und exakten `ErasureIoStage`.

### 2.4 Startzeit-Blocker `EraseReserve::fill()` (`B-540`: `contextra-sys` → `contextra-store`)

- **Ursache:** `open_db()` führt synchron `EraseReserve::fill()` aus (128 MiB echte Nullen mit 32× `fdatasync` ≈ 450–650 ms), was jeden CLI-Aufruf um ~0,5 s verzögert.
- **Vertrag:** `EraseReserve::fill()` nutzt `fallocate(0)` (physische Blockallokation ohne Daten-Zeroing, da `RESERVE` nie gelesen wird) + `fsync` + `sync_dir` (< 5 ms). Bei Dateisystemen ohne `fallocate`-Unterstützung erfolgt ein dokumentierter Rückfall auf genulltes Schreiben.
- **Abnahme:** `open_db()` mit 128-MiB-Reserve < 15 ms auf `ext4`; `stat`/`st_blocks` bestätigt physisch allokierte Blöcke ≥ `erase_reserve_bytes`.

### 2.5 Typ-Sicherheit `EntityId(NonZeroU64)` (`B-57`: `types` → `graph`)

- **Ursache:** `pub struct EntityId(pub u64)` (`crates/contextra-types/src/types/domain/ids.rs:258`) erlaubt den illegalen Wert `0` zur Laufzeit (führte zu Panic in `csr_traversal_bench`).
- **Vertrag:** Umstellung auf `pub struct EntityId(NonZeroU64)` mit `EntityId::new(raw: u64) -> Option<Self>` und `get(self) -> u64` (*Illegal State Unrepresentable*). Alle Aufrufer in `contextra-graph` und Benchmarks umstellen.
- **Abnahme:** Compile-Time-Garantie + Unit-Test für `EntityId::new(0).is_none()`.

### 2.6 Verifikations-, Sanitizer- und Gate-Blocker

- **SIMD-Proptest (`B-251`, `contextra-simd`):** `tests/kernel_ulp_randlaengen.rs` auf exaktes `f64`-Orakel mit Higham-/Higham-Mary-Schranke ($\propto \sqrt{n} \cdot u \cdot \sum |a_i b_i|$) sowie expliziten 0-ULP-Tail-Test für `n - 1` umstellen.
- **TSan `chaos_power_cut` (`B-541`, `contextra-store`):** `get_chaos_writer_bin()` (`tests/stress/chaos_power_cut.rs:25`) von `cargo build --profile <dir>` auf `std::env::current_exe()` mit Env-Flag (`CHAOS_CHILD=1`) umstellen, sodass der Kindprozess exakt dieselbe TSan-Instrumentierung nutzt.
- **Miri-Partitionierung (`B-542`, `contextra-store`):** Reine Codec-/MemTable-/Bloom-/SSTable-Tests gegen `InMemoryVfs` mit `cfg!(miri)`-skalierten Iterationen (< 3 min); `RealFs`-Tests mit `#[cfg_attr(miri, ignore = "requires OS fsync")]` markieren. **Verboten:** Fake-`fsync` in `contextra-sys`.
- **ASan & `ps_speicher` (`B-543`, `contextra-store`):** RSS-Assertions unter ASan mit `#[cfg(not(sanitize = "address"))]` ausklammern; `ASAN_OPTIONS=quarantine_size_mb=16:detect_leaks=1` im Runner; `ps_speicher` auf deterministisches `CountingAlloc` / `dhat` umstellen.
- **Loom-Hygiene (`B-902`, `contextra-testkit` & `tools/bench/bench_all.py`):** Attrappe `crates/contextra-testkit/tests/loom_erasure.rs` entfernen; Regex in `tools/bench/bench_all.py` korrigieren, damit `loom__store` nicht wegen `struct FsModel` als Attrappe fehlklassifiziert wird.
- **Drei schnelle CI-Gates:**
  - `B-1067` (`contextra-bench`): `tests/r1_measure_smoke.rs` auf das exakte 16-Metriken-Pflichtset (inkl. `pss_anon_nach_oeffnen` und `oeffnen_engine_ms`) aktualisieren.
  - `B-1152` (`contextra-adapt`): Basis-Unit-Tests ergänzen und im Test-Runner `--all-features` übergeben, sodass keine 0-Test-Warnung entsteht.
  - `B-357` (`contextra-vector`) & `B-952` (`tests/arch`): Interne `pub fn` in `contextra-vector` auf `pub(crate)` konsolidieren (`126 → ≤ 120`), anschließend das naive String-Zähl-Gate durch `cargo-public-api` + `cargo-semver-checks` ersetzen.

### 2.7 WAL-Prezero, Pre-Warming & ehrliche Block-WA-Messung (`B-544`, `B-1060`)

- **Umsetzung (`crates/contextra-store/src/lsm/actor.rs`):**
  1. `WAL_ZERO_BUF_BYTES` von `64 * 1024` auf `4 * 1024` senken (vermeidet Large-Folio-Verzerrung auf Linux ≥ 6.16).
  2. Segment-Pre-Warming für das nächste Segment komplett in den Hintergrund-Thread auslagern (eliminiert 1-MiB-`sync_all`-Stalls im Commit-Hotpath).
  3. `wal_bench` auf stationären Store ohne Sample-Neuanlage korrigieren (`B-1068`).
  4. Hardware-Experimente `E1` (Block-WA über `/sys/block/*/stat`, cgroup v2 `io.stat`, SMART/EXT_CSD bei `grp = 1` vs. `grp = 16`, 4-KiB-Prezero vs. `fallocate` vs. `O_DIRECT|RWF_DSYNC`) und `E2` (NVMe + eMMC) im Rahmen von `B-1060` ausführen.

---

## 3. Stage-Gate: Format 8 vs. Format 9 (harmonisiert mit `D-207`)

Rund 85 % der heutigen Messfehler und Leistungsengpässe (Large-Folio, HNSW, SQ8/ARM64, `FlatIndex`-Duplikat, Cutover, `RESERVE`, `BlockCache`, `load_records`) liegen oberhalb oder unabhängig von Format 8. Gleichzeitig trägt Format 8 strukturelle Altlasten (~41k LoC, doppelte Persistenz `SSTable` + `CSG2`, `B-511`, O(N)-Erase, `tokio` mitten im Store).

**Verbindliches zweistufiges Stage-Gate:**

1. **Welle 0/1 sofort auf Format 8 abschließen** (alle Punkte aus Abschnitt 2 inkl. `E1`/`E2` und Abnahme `AB-1`..`AB-6` in `B-539`).
2. **Go/No-Go-Entscheidung nach `B-539` (gemäß `D-207` Abschnitt 1.5):**
   - **Pfad A (Format-8-Härtung für Release 1.0):** Wenn `AB-1`..`AB-4` grün sind und höchstens eine von `AB-5`/`AB-6` verfehlt wird (oder harter 1.0-Termindruck besteht). Spur A (Abschnitt 4.1–4.4) liefert den vollen Vektor-, SIMD-, Kaltstart- und Concurrency-Gewinn unabhängig vom Store-Format.
   - **Pfad B (Format-9-Kern `kern9` in Welle 2):** Wenn zwei strukturelle Defekte in `AB-1`..`AB-4` auftreten **oder** `AB-5` (reale Geräte-WA `< 6×` ohne Sammeln) **und** `AB-6` (Erase-Schreibkosten) verfehlt werden. Ziel: ~12,4k neue LoC statt 41,4k LoC Altcode, vollständig synchron ohne `tokio`, `O_DIRECT|RWF_DSYNC`, Ping-Pong-Superblock, `Subject-DEK` + FADE.
   - **Fallback F2 (`redb`-Hybrid):** Nur wenn Pfad B am Stop-Loss in Welle 1 scheitert (`D-207` Abschnitt 1.5); Format-9-Wert-Log bleibt, `redb` speichert ausschließlich PII-freie 48-Byte-Hash-Zeiger.

---

## 4. Welle 2 — Leistung, Vektor-Kern, Concurrency und I/O (Spur A + Spur B)

### 4.1 ARM64-NEON, AVX2/VNNI-Batching & Cross-ISA-Determinismus (`B-250`, `B-252`, `B-58`)

- **Befund:** Auf `aarch64` fehlen `dot_product_u8_neon`, `euclidean_distance_sq_u8_neon` und `cosine_similarity_parts_u8_neon` komplett (stiller Skalar-Fallback auf R0 und R2); `euclidean_distance_sq_f32_u8` existiert nur skalar; `hnsw_bench` verglich zweimal denselben SQ8-`FlatIndex` (~5 GB/s statt 19 GB/s).
- **Implementierungsspezifikation (`contextra-simd`):**
  1. **ARM64-NEON (`B-250`):** `sdot`/`udot` (`vdotq_u32`) für ARMv8.2+ (R2 Jetson Orin NX, Laufzeit-Check `is_aarch64_feature_detected!("dotprod")`) und `vmull_u8` + `vpadalq_u16` für ARMv8.0-Baseline (R0 Cortex-A53).
  2. **4-Vektor-Batch-Kerne (`B-252`):** `u8 × i8`-Batch-Kerne für AVX2 (`vpmaddubsw`), AVX-512-VNNI (`vpdpbusd`) und NEON (`sdot`/`vmull`), plus vektorisiertes `euclidean_distance_sq_f32_u8` und branchlose SIMD-Finite-Prüfung per Bitmaske (`0x7F80_0000`).
  3. **L2-Normalisierung beim Insert (`B-350`):** Normierte Vektoren bei `DistanceMetric::Cosine` sparen ~40 % Rechenzeit (kein `sqrt()` im Such-Hotpath).
  4. **Cross-ISA-Determinismus (`B-58`):** Da `f32`-SIMD-Reduktionen über Lane-Breiten (AVX-512 vs. AVX2 vs. NEON vs. Scalar) nicht bitgleich sind, erfolgt der SQ8-Bulk-Scan mit **bit-exakter `i32`-Ganzzahl-Akkumulation** und das Top-`3·k`-`f32`-Rescoring mit **fester, FMA-freier `f64`-Reduktion** (< 12 µs Overhead → 100 % bit-identische Rankings und SHA-256-Ergebnis-Digests über x86_64 und ARM64).

### 4.2 Vektor-RAM-Korrektur & segmentiertes HNSW (`B-350`, `B-358`, `B-359`)

- **SPEC-Korrektur (§5.7):** 100.000 × 384 d SQ8 (38,1 MiB) plus HNSW-Topologie (`m = 16`, ~18,4 MiB) benötigen real **56,5 MiB** (nicht 36,6 MiB). Dies passt weiterhin komfortabel in die `Edge`-Vektor-Kappe (`≤ 72 MiB`).
- **Sofort-Fix HNSW-Klippe 20k → 30k (`B-358`, `contextra-vector`):**
  1. Off-by-One in `crates/contextra-vector/src/index.rs:495`: `self.len() > flat_threshold` auf `>=` angleichen (konsistent zu Zeile 662).
  2. `VectorState::finish_build` ruft deterministisch `calibrate_ef()` auf; Notfall-Untergrenze `RECALL_EF_FLOOR` (`index.rs:261`) von `800` auf `128` senken (beseitigt den Latenzsprung 1,70 → 6,15 ms ab 30k).
- **SQ8-Only-RAM (`B-350`):** `raw: Vec<f32>` aus `FlatIndex::Page` entfernen (-65 bis -72 % Vektor-RAM); Top-`3·k`-`f32`-Nachbewertung über `RescoreReader` von Disk (`O_DIRECT` + S3-FIFO; auf eMMC im L1-Pfad abschaltbar).
- **Segmentiertes HNSW & Lock-freier Parallel-Build (`B-359`):**
  1. Voll-Rebuild ab Slot 0 (60–106 s Settle-Klippe durch `RwLock`-Churn in `core_insert.rs`) durch **segmentiertes HNSW** ersetzen: unveränderliche Base-/Delta-Segmente (Tiered 4k–32k) + kleiner Flat-Tail (`≤ 4.096`).
  2. Deterministischer, Lock-freier Batch-Parallel-Build nach ParlayANN-Muster (Batch-Weise Nachbarschafts-Verknüpfung ohne globalen `RwLock` im Hotpath), Software-Prefetch (`_mm_prefetch` / `prfm`), `Patience`-Early-Stop und ACORN-1 (`B-351`).

### 4.3 Concurrency, Cache & echtes `O_DIRECT` (`B-545`, `B-50b`, `B-201`)

- **`BlockCache`-False-Sharing (`B-545`, `contextra-store`):** Globale `hits: AtomicU64` und `misses: AtomicU64` (`crates/contextra-store/src/sstable/block_cache.rs:374-375`) liegen auf derselben Cache-Line und verursachen den 2,8×-Einbruch bei 32 Threads (152 µs). Verschiebung in **128-Byte-`CachePadded`-Shards** (schützt sowohl x86-L2-Prefetch-Paare als auch ARM-big.LITTLE-Cache-Lines) mit lokalen Shard-Zählern, die bei `hits()`/`misses()` summiert werden. Gleiches 128-B-Padding für Hot-Counter in `BudgetLedger`.
- **`SstableReader` `O_DIRECT` & `RWF_DONTCACHE` (`B-546`, `B-201`):** `crates/contextra-store/src/sstable/reader.rs` nutzt heute noch kein `O_DIRECT` (`B-501`, Double Buffering). Anbindung an `AlignedBuffer` + `open_direct_readonly` (versiegelte Dateien) sowie Linux-6.14-`RWF_DONTCACHE` für Streaming/Compaction und QD4-Batch-Prefetch für Top-`3·k`-Rerank.
- **`ComputePool` statt `rayon`-in-`tokio` (`B-50b`, `contextra-engine`):** Dedizierter Thread-Pool mit getrennten `L1_PERMITS` / `L2_PERMITS` und `tokio::sync::oneshot`-Übergabe; kein blockierendes `rayon` auf Tokio-Workern.
- **Zero-Copy-`ScanCursor` (`B-530`):** Leihender Cursor ohne `Vec<(Bytes, Bytes)>`-Materialisierung (`≤ 80 µs` Range-Scan bei 0 Allokationen).

### 4.4 Kaltstart & Pipelined WAL-Replay (`B-43e`, `B-547`)

- **Clean Open (`≤ 50 ms` Kaltcache):** Redundanten `load_records`-SSTable-Vollscan beim `Engine::open` durch flache binäre Index-Snapshots (`IndexCache`: Metadaten, FST, SQ8-Codes, `VisTable` mit `covered_seq` + `fingerprint`) ersetzen.
- **Crash Open (`≤ 500 ms` bei 10k Frames):** Auto-Checkpoint-Cap (z. B. 2.000 WAL-Frames) begrenzt die maximale Replay-Länge; WAL-Replay nutzt eine parallele `rayon`-Batch-Pipeline für Analyse/Morphologie/SQ8-Quantisierung bei strikt sequenzieller `CommitSeq`-Apply-Reihenfolge.

### 4.5 Format-9-Schreibpfad & zweistufiges DSGVO-Löschen (`B-529`, `B-535`, `B-204`)

- **`O_DIRECT | RWF_DSYNC` mit Sektor-Padding:** Auf `512e`- und `4Kn`-Medien unterstützt der Log-Schreiber dynamisches Sektor-Padding (`512 B` / `4 KiB`) via `pwritev2(RWF_DSYNC)` (entschieden durch `E1`/`E2`).
- **Zweistufiges DSGVO-Löschen (FADE):** Sofortiger `Subject-DEK`-Widerruf auf getrenntem Schlüsselmedium (`keys/subjects.kdb`, `B-300`) + fristgebundene FADE-Segment-Relocation kleiner Segmente (`≤ MAX_FILE_BYTES`) mit Doppel-Checkpoint vor `unlink` und expliziter Garantiegrenze im `DeletionProof` (`SPEC §9.2`).

---

## 5. Welle 3 — Physical AI, deutsches Retrieval, Lizenz-Policy & Formale Härtung

### 5.1 Retrieval-Qualität, `FusionMode::Convex` & Embedding-Lizenz-Policy (`B-715`, `B-1069`)

- **Lizenz-Policy (verbindlich für B2B-Produkte):** Nicht-kommerzielle Modelle mit CC-BY-NC-Lizenz (insbesondere `jina-embeddings-v3` und `jina-embeddings-v5`) sind in Produkt-Defaults, Evaluierungs-Presets und Empfehlungen **ausgeschlossen**. Verbindliche MIT-/Apache-2.0-Profilmatrix:
  - **R0 (`Micro`):** `multilingual-e5-small` oder `nomic-embed-text-v2` (MIT/Apache-2.0).
  - **R2 (`Edge`) / R1 (`Standard`/`Regulated`):** `Qwen3-Embedding-0.6B` oder `BGE-M3` (Apache-2.0 / MIT).
  - Voll-PLAID im Edge-RAM (~389 MiB) ist explizit verworfen.
- **Fusion & Kalibrierung (`B-715`):** `FusionMode::Convex` (min-max-/z-score-normalisierte Rohscores) neben RRF verdrahten; Platt-/PAVA- und Split-Conformal-Kalibrierung rechnen zwingend auf Rohsignal-Features, niemals auf RRF-Rangscores (`SPEC §6.1`).
- **Echte deutsche Korpora (`B-1069`):** Offline-Evaluation auf GermanQuAD, MIRACL-de, GerDaLIR und BEIR statt reiner Zufallsvektoren. Gate: `ΔnDCG@10 ≥ +0,03`, `ECE ≤ 0,05`, `AUROC ≥ 0,80`.

### 5.2 Physical AI, `mlock`-Vault & `PREEMPT_RT` (`B-202`, `B-46`, `B-1070`)

- **`mlock`-Vault (`B-202`):** Selektives Pinning ausschließlich von Schlüsselmaterial und Krypto-Scratchpads (`≤ 512 KiB`, passt sicher in `RLIMIT_MEMLOCK = 8 MiB`); niemals `mlockall` auf den gesamten Prozess.
- **Wait-freier L0→L1-Übergang (`B-46`):** Vorallokierter, lock- und allokationsfreier Ringpuffer (`rtrb`-SPSC-Stripes + P0-Coalescing-Tabelle) zwischen isolierten L0-`PREEMPT_RT`-Kernen (`isolcpus`/`nohz_full`) und Contextra-Housekeeping-Kernen. Ziel: `try_observe` `p99,9 ≤ 50 µs` (0 Allokationen).
- **`PREEMPT_RT`-Jitter-Abnahme (`B-1070`):** `cyclictest` / `rtla` unter paralleler Contextra-Ingest- und Compaction-Last: Max-Jitter `≤ 150 µs` auf R2 (Jetson Orin NX) und `≤ 250 µs` auf R0 (Cortex-A).

### 5.3 Formale Härtung & verbindliche Messhygiene (`B-903`, `B-1071`)

- **Formale & Fehler-Verifikation (`B-903`):** 3-Backend-Concurrency-Facade (`std` / `loom` / `shuttle`) für `memtable`, `block_cache`, `actor` und `ViewSlot`; Shuttle-PCT-Läufe; Kani-Proofs für Codecs/Frame-Parser; VOPR-DST; LazyFS + `dm-log-writes` + 1.000 harte Stromtrennungen; ARM64-CI + Apache-Otava-Regressionsdetektion.
- **Verbindliche Messhygiene (`B-1071`, alle Benchmark-Skripte):**
  1. `MemorySwapMax=0` (0 Swap-Seiten zwingend; Läufe mit Swap sind ungültig).
  2. `no_turbo=1` und Thermik-Gate (`< 85 °C`).
  3. `n ≥ 5` Wiederholungen mit `POSIX_FADV_DONTNEED`-Kaltcache vor jedem Kaltstart-Sample.
  4. `HdrHistogram` mit Coordinated-Omission-Korrektur für alle Latenz-Benchmarks.
  5. `cgroup memory.current` statt bloßem `VmRSS` für faire Vergleiche gegen SQLite/Page-Cache-Systeme.

---

## 6. Verbindliche Exit-Gates und Rückverfolgung (P01–P20)

### 6.1 Exit-Gates je Welle

| Welle | Verbindliches Exit-Gate |
| --- | --- |
| **Welle 0 / 1** | 18/18 `check`-Gates grün, 0 rote Stress-/Sanitizer-Tests (TSan, ASan+LSan, Miri-Partition), 27/27 Fuzzer startbar, `scale-100k` Erase läuft durch, `E1`/`E2`-Daten von echter NVMe/eMMC-Hardware liegen vor, `B-539` entschieden. |
| **Welle 2** | Geräte-WA `≤ 3,5×` (R1/R2), Clean Open `≤ 50 ms` (Kaltcache), Crash-Open (10k) `≤ 500 ms`, Settle(30k) `≤ 10 s`, Search p50 `≤ 1,5 ms` bis 100k, RSS @100k×384d `≤ 220 MiB` (Vektor-RAM `≤ 60 MiB`), 100 Erases `≤ 5 s` (0 Byte-Treffer), Range-Scan `≤ 80 µs` (0 Allokationen). |
| **Welle 3** | `ΔnDCG@10 ≥ +0,03` (GermanQuAD/MIRACL-de/GerDaLIR), `ECE ≤ 0,05`, `AUROC ≥ 0,80`, Cross-ISA SHA-256 bitgleich (`x86_64 == aarch64`), `try_observe` `p99,9 ≤ 50 µs` (0 Allocs), `cyclictest` Max `≤ 150 µs` (R2) / `≤ 250 µs` (R0), `r0/r1/r2_confirmed = true`. |

### 6.2 Rückverfolgungstabelle P01–P20 → Backlog

| Dossier | Kernbefund | Status am `HEAD f8a57a739` | Backlog-Kennungen |
| --- | --- | --- | --- |
| P01 | WA 38,8× (Large-Folio-Artefakt + Format-8-Rest-WA ~6×) | Offen | `B-544`, `B-1060`, `B-529`, `B-204` |
| P02 | `wal_bench` 7,34 ms Artefakt & Pre-Warming-Stall | Offen | `B-544`, `B-1068` |
| P03 | HNSW-Klippe 20k→30k (`>` statt `>=`, fehlendes `calibrate_ef`, `RwLock`-Churn) | Offen | `B-358`, `B-359` |
| P04 | SIMD `dot n = 385` Proptest-Orakel | Offen | `B-251` |
| P05 | Public-API NaN-Overhead & SIMD-Finite-Prüfung | Offen | `B-252` |
| P06 | ARM64-NEON-`u8` fehlt, `hnsw_bench` SQ8-Verwechslung, Batching, Cross-ISA | Offen | `B-250`, `B-252`, `B-58` |
| P07 | `FlatIndex` Dual-RAM (`f32`+SQ8) & SPEC-§5.7-Rechenfehler (56,5 MiB) | Offen (SPEC korrigiert) | `B-350`, `B-1062` |
| P08 | Kaltstart (Clean Open `load_records`, Crash-Open Replay) | Offen | `B-43e`, `B-547`, `B-1063` |
| P09 | Cutover-Race in `contextra-engine` | Teilbehoben (`bc555b32c`) | `B-714` |
| P10 | `e2e_3` (`RESERVE`-Nullung ~500 ms + Zwei-Commit-Lücke `CreateCollection`) | Teilbehoben (`4f5755268`) | `B-540`, `B-55` |
| P11 | Erase-Fehlermaskierung, `segment_merge`-Race, O(N)-Erase | Teilbehoben (`1bc76992e`) | `B-56`, `B-535` |
| P12 | TSan `chaos_power_cut`, Miri-Partition, ASan-RSS-Spike | Offen | `B-541`, `B-542`, `B-543` |
| P13 | `SstableReader` ohne `O_DIRECT` (`B-501`), `RWF_DONTCACHE`, QD4 | Offen | `B-546`, `B-201`, `B-1064` |
| P14 | 6 Gate-Blocker (`clippy`, `EntityId`, `ingest/fuzz`, `r1_measure_smoke`, `adapt`, `pub fn`) | 3 behoben (`ac0346e3b`) | `B-57`, `B-1067`, `B-1152`, `B-357`, `B-952` |
| P15 | `BlockCache`-False-Sharing (`hits`/`misses`), `rayon`-in-`tokio`, `ScanCursor` | Offen | `B-545`, `B-50b`, `B-530` |
| P16 | Retrieval-Qualität (DE-Korpora), `FusionMode::Convex`, Embedding-Lizenzen | Offen | `B-715`, `B-1069` |
| P17 | Physical AI (`mlock`-Vault ≤ 512 KiB, `rtrb` `try_observe`, `PREEMPT_RT`) | Offen | `B-202`, `B-46`, `B-1070` |
| P18 | `loom__store` Regex-False-Positive, `loom_erasure`-Attrappe, 3-Backend-Facade | Offen | `B-902`, `B-903` |
| P19 | Messhygiene (`MemorySwapMax=0`, Thermik, `HdrHistogram`, `memory.current`) | Offen | `B-1071` |
| P20 | Format 8 vs. Format 9 Stage-Gate (`AB-1`..`AB-6` + `E1`/`E2`) | Offen | `B-539`, `B-527`..`B-537` |
