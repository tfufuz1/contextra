# Contextra — Offene Code-Befunde, Architekturlücken & Benchmark-Stand

**Stand:** 2026-12-21 · **Code-Referenz:** `main` (`82611d4e0`, 19 Workspace-Crates) · **Store-Format:** `STORE_FORMAT = 8` · **Verbindliche Zielarchitektur:** **`O7 — Single-Truth-8R`** ([`D-211`](entscheidungen/D-211-single-truth-8r-architekturentscheid.md), [`docs/SPEC-IMPL-8R.md`](SPEC-IMPL-8R.md))  
**Ersetzt für den Ist-Stand die veralteten Dokumente:**
- `docs/PROBLEM_DOSSIER.md` (Stand 2026-12-18)
- `docs/Contextra_Speicherkern___Tiefenanalyse__Ursachenbeweis_und_Implementierungsarchitektur_für_Physical_AI_korrigiert.md` (Stand 2026-12-18)
- `docs/Contextra_Wurzelkorrektur_von_20_Schwachstellen_eines_Physical-AI-Speicherkerns_korrigiert.md` (Stand 2026-12-18)
- `docs/BENCHMARK_SPEZIFIKATION_2026-12-17.md` (Stand 2026-12-17)

> **Geltungsbereich & Pflege (`D-194`):** Dieses Dokument enthält **ausschließlich Punkte, die im aktuellen Code (`4ae26bae6`) noch fehlerhaft, unvollständig, nicht verdrahtet oder nicht belastbar verifiziert sind**. Bereits behobene Befunde und die drei archivierten Crates (`contextra-graph`, `contextra-adapt`, `contextra-checkpoint`, Tag `archive/graph-adapt-checkpoint-20261221`) sind nicht als offene Probleme aufgeführt (kurzer Ausschlussnachweis in Abschnitt 4). Operative Arbeitspakete werden weiterhin ausschließlich in den Crate-`BACKLOG.md`-Dateien gepflegt.

### Evidenzklassen & Verifikations-Basis

| Kennzeichnung | Bedeutung |
| --- | --- |
| **Verifiziert** | Durch aktuellen Test-, Gate- oder Messlauf auf realem Code belegt (mit Datum, Commit und Randbedingungen). |
| **Statisch geprüft** | Direkt im aktuellen Quelltext (`4ae26bae6`) an exakter `Datei:Zeile` nachgewiesen, ohne Laufzeitmessung auf aktuellem Stand. |
| **Soll / Ziel** | Normative Zielvorgabe aus `docs/SPEC.md` / `D-208` / `D-210`, im Code noch nicht oder erst teilweise erfüllt. |
| **Ungeprüft** | Messung, Hardware-Lauf, Sanitizer-Vollabdeckung oder Verifikationsgate steht vollständig aus oder der letzte Lauf war ungültig (`INVALID`). |

**Aktueller Zustand der schnellen statischen Gates (`2026-12-21`, Verifiziert):**
- `python3 tools/ctx.py checks`: **6/6 PASS** (`erasure_gates`: 409 Dateien / 0 Verstöße; `no_global_faults`: 0; `bench_inventory --self-test`: ok; `docs_consistency`: 0 Befunde; `WORKSPACE_MAP.md`: synchron; `git_hygiene`: 3.177 Dateien ok).
- `python3 tools/ctx.py panics`: **0 Produktionsverstöße** über alle 15 geprüften Produkt-Crates (inkl. `contextra-infer-http`).
- `python3 tools/ctx.py unsafe`: **0 Produktions-`unsafe`** außerhalb der Inseln `contextra-sys` und `contextra-simd`; aber offene Test- und `// SAFETY:`-Befunde (siehe `F-14`).

---

## 1. Executive Summary & Prioritätenmatrix

| ID | Alt-Ref. | Backlog-IDs | Schwere | Evidenz | Kernbefund im aktuellen Code (`4ae26bae6`) |
| --- | --- | --- | --- | --- | --- |
| **F-01** | `P02` | `B-539`, `B-511`, `B-527`–`B-537` | **P0** | Statisch geprüft / Ungeprüft | Format-8-Doppelpersistenz (`SST + CSG2 + ACT7`); aktiver Engine-Bug: `load_records` prüft `derived_rebuild_needed()` nie; Store-Abnahme `B-539` (`AB-1`..`AB-6`) offen. |
| **F-02** | `P01` | `B-1060`, `B-204`, `B-529` | **P0** | Verifiziert (INVALID-Hinweis) / Statisch geprüft | WA weiter `6,01×` (unbatched) bzw. `10,03×` (30k) > Ziel `3,5×`; buffered WAL/Prezero + Doppelflush; WA-Harness misst nur `/proc/self/io` statt Block-Layer/SMART. |
| **F-04** | `P08` | `B-535`, `B-300`–`B-302`, `B-500`, `B-712` | **P0** | Statisch geprüft (30k-Messung ungültig) | Physisches Erase skaliert `O(N)`: **`137,91 s`** & **`+246 MiB` RSS** (`133 → 379 MiB`) bei 30k; keine Subject-DEKs, kein Ed25519-Proof v4, `p_cost=1`, Lock über blockierendes I/O in `seal()`. |
| **F-08** | `P05` | `B-718`, `B-359`, `B-709` | **P0** | Statisch geprüft (30k-Messung ungültig) | Produktiv-HNSW weiter single-threaded Voll-Rebuild (`109,15 s` Settle bei 30k, 10,9× über Ziel); **`Recall@10 = 0,755`** bei 30k (`FAIL`); `SegmentedHnswCell` nicht integriert. |
| **F-09** | `P06`, `P12` | `B-250`, `B-350`, `B-717` | **P0** | Statisch geprüft / Ungeprüft | SIMD-Dispatch-Lücken: `Avx512` lässt 4 SQ8-Kernels und `Neon` 3 SQ8-Kernels auf **Scalar** fallen; ARM64-Laufzeit ungetestet; `validate_vector`/`compute_distance` skalar. |
| **F-13** | `P18` | `B-542`, `B-539`, `B-528`, `B-903` | **P0** | Statisch geprüft / Ungeprüft | Store-Kernmodule unter `cfg(not(contextra_loom))` deaktiviert; Sanitizer-Vollabdeckung (13/19/15 Targets), Miri-Nachtlauf (`< 180 s`) und LazyFS/`dm-log-writes` ungeprüft. |
| **F-15** | `P19` | `B-1072`, `B-1071`, `B-34` | **P0** | Verifiziert / Ungeprüft | **Null valide Gesamt-Benchmarks** auf aktuellem Stand (20.12. 24/25 Criterion-Targets & `r1_measure` wegen Swap `INVALID`); `r0/r1/r2_confirmed = false`; `repeat=3` Default. |
| **F-03** | `P03` | `B-548`, `B-1060` | **P1** | Statisch geprüft / Ungeprüft | `lsm_concurrency_bench.rs` erstellt `LsmStorage::new` weiter in `iter_custom` + Legacy `put`/`commit`; `ctx.write_buf` schrumpft nie; Tokio-Hop; `write_all_durable` synct nicht. |
| **F-05** | `P04` | `B-43e`, `B-716`, `B-1063` | **P1** | Statisch geprüft / Ungeprüft | `Engine::open` macht bei Clean Open zwei Vollscans (Manifeste + Records); keine flachen Index-Snapshots (`≤ 50 ms`); kein `IndexCatchingUp`; Post-`B-716`-Kaltmessung fehlt. |
| **F-06** | `P13`, `P15` | `B-546`, `B-549`, `B-1064`, `B-1061` | **P1** | Statisch geprüft / Ungeprüft | `redb_comparative_bench.rs` und `engine.rs` nutzen weiter allozierendes `scan`; `get_blocks_sync_with_qd` ohne Produktiv-Caller; `EXP-3`/`M5` komplett ungemessen. |
| **F-07** | `P07` | `B-350`, `B-717`, `B-50a`, `B-1062` | **P1** | Verifiziert / Statisch geprüft | Produktion hält weiter `f32 + SQ8` doppelt im RAM (`store_raw: true`, `130–137 MiB` bei 30k); `DeploymentProfile` nicht verdrahtet; `storebench` ohne `cgroup memory.current`/`sqlite-vec`. |
| **F-11** | `P09`, `P14` | `B-50b`, `B-712`, `B-45e`–`g`, `B-950` | **P1** | Statisch geprüft / Ungeprüft | `cascade_plan` ohne `acquire_consistent_snapshot()`; `ViewSlot` nur 1 Vorgänger-Generation (`Conflict` ab 2 Cutovern); HNSW-Build noch auf Tokio; Clippy/Lock-Rank-Gates offen. |
| **F-10** | `P16` | `B-715`, `B-710`, `B-1069` | **P2** | Statisch geprüft / Ungeprüft | Starres `WeightedRrf` (`RRF_K=60`, kein `ConvexCombination`); Kalibrierung/DIBUD unverdrahtet; null reale Korpus-Evaluationen (GermanQuAD/MIRACL-de/BEIR) oder ONNX-Reranker. |
| **F-12** | `P17` | `B-202`, `B-46`, `B-47a`–`e`, `B-203`, `B-750`, `B-650`, `B-600` | **P2** | Statisch geprüft / Ungeprüft | Fehlende Physical-AI-Bausteine: `mlock`-Vault, wait-freies `try_observe`/`rtrb`/`quiesce`, `BootClock::boot_uuid`/`Origin`/`TimeIndex`, `doctor`-Hardwarecheck, `PREEMPT_RT`-Messung, Edge-Härtung. |
| **F-14** | `P20` | `B-952`, `B-102`, `B-100` | **P2** | Verifiziert / Statisch geprüft | `registration_gate.rs` steht auf `120 / 120 pub fn` (0 Spielraum, String-Matching); 16 Test-`unsafe` + 19 fehlende `// SAFETY:`; ungenutzte `types`-API; veralteter `B-100`-Backlog-Eintrag. |

---

## 2. Offene Code-Defekte & Architekturlücken

### Bereich 1 — Persistenz, Durability & Speicherformat

#### F-01 · Format-8-Doppelpersistenz, aktiver S-01-Engine-Handoff-Defekt & unentschiedene Store-Abnahme (`P02`)
- **Priorität:** P0 · **Backlog:** `B-539`, `B-511`, `B-527`–`B-537` · **Evidenz:** Statisch geprüft / Ungeprüft
- **Ist-Zustand im Code:**
  - `STORE_FORMAT = 8` (`crates/contextra-store/src/manifest/core.rs:28`, `contextra-store/src` ≈ 49.400 LoC, `tokio`-gekoppelt) persistiert Nutzdaten weiterhin doppelt: primäre SSTables (V5) **plus** abgeleitete `CSG2`-Segmente (`vec-*.csg`, `txt-*.csg`, `vis-*.csg`) **plus** `MANIFEST` und `ACT7`/`time_index`.
  - **Aktiver Code-Defekt (`B-511` / S-01-Schnittstelle):** `LsmStorage::open_full` (`crates/contextra-store/src/lsm/recovery.rs:747-792, 1265`) behandelt fehlende oder korrupte abgeleitete `CSG2`-Segmente inzwischen fail-soft, zählt sie in `OpenReport::derived_segments_degraded_total` und setzt `LsmStorage::derived_rebuild_needed() == true` (`crates/contextra-store/src/lsm/engine.rs:467`). **Die Engine fragt dieses Flag jedoch nirgends ab** (`rg derived_rebuild_needed crates/contextra-engine` liefert 0 Treffer): `load_records` (`crates/contextra-engine/src/engine.rs:575-640`) übernimmt blind `view.vis` aus dem degradierten `restore()`-Zustand. Ist ein `vis-*.csg` nach WAL-Truncation beschädigt oder fehlend, bleibt die Sichtbarkeits-Bitmap leer und Metadaten/Relationen/Text werden nicht aus den primären KV-Records rekonstruiert.
  - Die formale Store-Abnahme `B-539` (`AB-1`..`AB-6`, Entscheidung Härtung Format 8 vs. Neubau Format 9S) sowie der 100k-Durability-Soak (`AB-4`/`B-40`, Claims `C-01`, `C-04`) sind vollständig **Ungeprüft**.
- **Zielkorrektur (`D-211`, `SPEC-IMPL-8R`):**
  1. Phase 1 (`WS-1` `C1.4`): `Engine::open` / `load_records` prüft `storage.derived_rebuild_needed()` und baut `MandatorySync`-Sichten (`VisTable`, `MetadataIndex`, `RelationIndex`) synchron vor dem ersten Treffer aus einem einzelnen `BorrowingScan` neu auf (`Z-9`).
  2. Phase 3 (`WS-4`/`WS-5`): Reduktion auf **`Single-Truth-8R`** (`MFW5`-WAL + `SSTable V5` + `MANIFEST` v3 als einzige Wahrheit, `CSG2`/`ACT7`/`use_mmap` entfernt, Lethe/FADE-Compaction, `0 tokio` im Store, `<= 30.000 Prod-LoC`), danach revidierte Abnahme `B-539` (`D-207 §1.5`). Format 9S bleibt ausschließlich bedingter Fallback (`O2`).

#### F-02 · Write Amplification über R1-Ziel & fehlerhafte WA-Messmethodik (`P01`)
- **Priorität:** P0 · **Backlog:** `B-1060`, `B-204`, `B-529` · **Evidenz:** Verifiziert (Lauf mit Swap-Warnung) / Statisch geprüft
- **Aktuelle Messdaten (`2026-12-20`, `evidence/bench-live-harness`, Commit `a147a08f2`):**
  - `r1_measure` (Clean, unbatched Single-Doc, **INVALID: 12 Swap-Seiten**): WA = **`6,013×`** (Ziel `≤ 3,5×`, Pflicht `≤ 6,0×`).
  - `r1_measure_wal_rest` (**INVALID: 251 Swap-Seiten**): WA = **`4,449×`**.
  - `scale__10000` (CLEAN, `dim=128`): WA = **`10,19×`**; `scale__30000` (`dim=128`): WA = **`10,03×`**.
- **Ursachen im aktuellen Code:**
  - `write_wal_batch` (`crates/contextra-store/src/lsm/actor.rs:1576-1677`) schreibt weiterhin gepuffert (`write_at` + `sync_data`/`sync_all`), und `prezero` nutzt gepufferte 4-KiB-Writes ohne `fadvise_dontneed` und ohne `O_DIRECT | pwritev2(RWF_DSYNC)` (`B-204` wartet auf `B-539`).
  - Format-8-Doppelflush (SSTable + `CSG2`-Segmente inkl. `f32`-Vektorduplikat) verursacht weiterhin strukturelle Zusatz-WA (~`+1,56×`).
  - **Messfehler im Harness:** `benchmarks/contextra-bench/src/bin/r1_measure.rs:147` und `benchmarks/contextra-bench/src/bin/scale_100k.rs:458` berechnen `write_amplification` ausschließlich aus `/proc/self/io write_bytes` statt zusätzlich `/sys/block/<dev>/stat`, cgroup v2 `io.stat` und NVMe SMART (`data_units_written`) / eMMC `EXT_CSD` auszuwerten (`EXP-1` / `B-1060` offen).
  - Weder `r1_measure` noch `scale_100k` benchmarken den bereits existierenden `CollectionHandle::upsert_batch`-Pfad.
- **Zielkorrektur:** `EXP-1` mehrschichtig messen (Prozess + Block-Layer + NVMe/eMMC-Firmware), `upsert_batch` in `r1_measure`/`scale_100k` als eigenes Szenario aufnehmen, Prezero nach Abschließen mit `fadvise_dontneed` freigeben und `O_DIRECT | RWF_DSYNC`-WAL-Pfad gemäß `B-539`/`B-204` entscheiden.

#### F-03 · Commit-Latenz: kaputter Concurrency-Benchmark, `write_buf`-Retention, Tokio-Hop & irreführender `sys_bench` (`P03`)
- **Priorität:** P1 · **Backlog:** `B-548`, `B-1060` · **Evidenz:** Statisch geprüft / Ungeprüft
- **Ist-Zustand im Code:**
  - **Fehlerhafter Benchmark:** `crates/contextra-store/benches/lsm_concurrency_bench.rs:73-86, 117, 150-170` erzeugt weiterhin `LsmStorage::new(config)` **innerhalb `iter_custom`** (mischt kaltes Prezero + `fsync` + `sync_dir` in den Steady-State-Durchsatz) und verwendet die alte API `engine.put(tx, ...)` + `engine.commit(tx)` statt `submit_commit`.
  - **Speicher-Retention:** `ctx.write_buf` (`crates/contextra-store/src/lsm/actor.rs:392, 777, 2015, 2155`) ruft nach großen Batches nirgends `shrink_to` auf und hält die historische Spitzenallokation dauerhaft im Heap.
  - **Latenz-Overhead:** Jeder Format-8-Commit zahlt weiter einen `tokio::task::spawn_blocking`-Hop; `EXP-2` (FUA vs. `fdatasync` + 4-KiB-RMW auf realer NVMe/eMMC) ist **Ungeprüft**.
  - **Irreführender `sys_bench`-Wert (`BENCHMARK_SPEZIFIKATION` 2026-12-17: `25,2 µs`, CV `37,07 %`):** `write_all_durable` (`crates/contextra-sys/src/durability.rs:231-249`) ist eine reine `EINTR`-feste `file.write`-Schleife **ohne `fsync`/`sync_data`**, wird in `crates/contextra-sys/benches/sys_bench.rs:96-98` aber unter der Gruppe `durability/write_all_durable_4k` gemessen.
- **Zielkorrektur:** `LsmStorage::new` in `lsm_concurrency_bench.rs` vor `iter_custom` ziehen und auf `submit_commit` umstellen; `ctx.write_buf` nach Spitzen-Batches begrenzen (`shrink_to`); `sys_bench::durability` sauber von reinem gepuffertem `write_all` trennen; `EXP-2` auf realem Blockgerät messen.

> **Gültigkeit der 30k-Werte (Nachprüfung 2026-12-22):** Der Lauf `evidence/bench-live-harness` (`harness_scale__30000`, n = 1) ist laut eigener Zusammenfassung **INVALID** (Swap). `137,91 s`, `379 MiB`, `109,15 s` und `Recall@10 = 0,755` belegen nur die Größenordnung und sind nicht **Verifiziert**. Gültig ist der 10k-Lauf derselben Serie (100 Erases in `56,3 s`, n = 1). `M-C2` und `F-04` brauchen eine Neumessung mit n ≥ 5 ohne Swap.

#### F-04 · Physisches Erase (`O(N)`-Rewrite `137,9 s`, `+246 MiB` RSS), fehlende Subject-DEKs & `B-55c`-Code-Reste (`P08`)
- **Priorität:** P0 · **Backlog:** `B-535`, `B-300`, `B-301`, `B-302`, `B-500`, `B-712`, `B-R2-2` · **Evidenz:** Verifiziert / Statisch geprüft
- **Aktuelle Messdaten (`2026-12-20`, `evidence/bench-live-harness/logs/010..012`, Commit `a147a08f2`):**  
  Nach Behebung des `ENAMETOOLONG`-Absturzes ist das echte `O(N)`-Skalierungsproblem voll sichtbar:

| Skala (`dim=128`) | Erases | Gesamtdauer | `p50` je Erase | `p99` je Erase | RSS vor → nach Erase | Bewertung vs. Ziel (`≤ 5 s`) |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `scale__2000` (CLEAN) | 20 | `6,05 s` | `257 ms` | — | `14 → 28 MiB` | bereits über Ziel |
| `scale__10000` (CLEAN) | 100 | `56,25 s` | `575 ms` | — | `38 → 100 MiB` | **11,3× über Ziel** |
| `scale__30000` | 100 | **`137,91 s`** | **`1.377 ms`** | **`1.642 ms`** | **`133 → 379 MiB` (+246 MiB, bleibt hoch!)** | **27,6× über Ziel** |

- **Ursachen & offene Defekte im Code:**
  1. **Monolithischer `O(N)`-Rewrite + Vollkopie:** `crates/contextra-store/src/erasure/purge_segments.rs:171-196` (`plan()`) lädt alle Nicht-Vis-Segmente vollständig in den Heap, klont den Puffer (`bytes.clone()`, Zeile 185) und schreibt komplette monolithische `CSG2`-Segmente für jedes einzelne Erase neu. Es gibt weder `erase_batch` noch kleine FADE-Segmente (`≤ 4 MiB`).
  2. **Fehlende Krypto-Löschung & Compliance-Bausteine:**
     - Kein `keys/subjects.kdb` / `SubjectKeyRegistry` (`B-300`); kein Ed25519-`DeletionProof` v4 (`B-301`).
     - `KdfParams::DEFAULT` (`crates/contextra-crypto/src/crypto.rs:110`) nutzt `p_cost: 4` (Stand: behoben, `B-302`); nur `KdfParams::MICRO` (`crates/contextra-crypto/src/crypto.rs:80`) hat `p_cost: 1`.
     - `EraseStage::Restricted` ist als Typ vorhanden, wird aber nie emittiert (`LegalHold` / `Hold-DEK` fehlt).
     - Klartext-`DocKey` bleibt in Format-8-`ACT7`-Katalog-Snapshots und `erasure/journal.rs` stehen (`B-500`).
  3. **Konkrete `B-55c` / `B-R2-2`-Code-Reste im Store:**
     - **Blocking I/O unter `parking_lot`-Lock in `async fn`:** `StoreErasureKernel::seal` (`crates/contextra-store/src/erasure/mod.rs:1468-1476`) hält `let clk = self.clock.read()` über das blockierende Verzeichnis-I/O `scan_and_prune_quarantine(...)`.
     - **Wall-Clock statt monotoner Zeit (`D-188`):** `quarantine_first_seen` (`crates/contextra-store/src/erasure/mod.rs:299, 1946-1955`) verwendet `clock.now_unix_nanos()` statt monotoner `BootClock`-Zeit (anfällig für NTP-/RTC-Zeitsprünge).
     - **Permit-Verlustrisiko beim Stop-Signal:** `PendingDelete::retry_until_drained(&self, stop: &Notify)` (`crates/contextra-store/src/erasure/pending.rs:258`) nutzt `tokio::sync::Notify` statt `watch::Receiver<bool>` / `CancellationToken`.
     - **Tote Fehlererkennung:** `is_replaced_sync_open` (`crates/contextra-store/src/io_seam.rs:64`) hat **0 Produktionsaufrufer** (nur in Tests aufgerufen).
     - **Fehlender Test-Hook (`B-R2-2`):** `LsmStorage` besitzt keinen `fault-injection`/`CrashVfs`-Hook für die Engine-`sync_dir`-Fehlerpfad-Tests (`B-55d`).
- **Zielkorrektur:** `B-300` (Subject-DEK-Kryptolöschung als Sofortpfad `O(1)` mit asynchroner physischer Bereinigung/Kompaktion gemäß `D-101`-Grenzen), `erase_batch` + kleine Segmente (`B-535`), `KdfParams::DEFAULT.p_cost = 4` (`B-302`), Ed25519-Beleg (`B-301`), `DocKey`-Hashing (`B-500`) sowie Bereinigung aller fünf `B-55c`/`B-R2-2`-Stellen.

---

### Bereich 2 — Kaltstart, Lesepfad & Speicherverbrauch

#### F-05 · Clean-Open-Doppelscan & fehlende flache Index-Snapshots (`P04`)
- **Priorität:** P1 · **Backlog:** `B-43e`, `B-716`, `B-1063`, `B-547` · **Evidenz:** Statisch geprüft / Ungeprüft
- **Ist-Zustand im Code:**
  - `Engine::open` führt bei jedem sauberen Öffnen zwei volle Store-Scans aus: `reload_manifests` (`crates/contextra-engine/src/engine.rs:548`, materialisiert alle Manifeste via `scan_prefix_tracked` in einen `Vec`) und `load_records` (`engine.rs:575`, dekodiert jeden `ChunkRecord` zur Rekonstruktion von `tainted`, `MetadataIndex`, `RelationIndex` und ggf. Text).
  - Flache binäre Index-Snapshots (`B-43e`, Ziel Clean Open `≤ 50 ms`) existieren nicht.
  - `INSTANT_REPLAY_FRAME_LIMIT = 2_000` (`crates/contextra-store/src/wal/mfw5.rs:39`) ist als Konstante definiert, aber es existiert kein asynchroner `IndexCatchingUp`-Instant-Open-Pfad.
- **Messstand:** Letzte Zahlen stammen vom 20.12. **vor** dem parallelen Replay (`B-716`, Commit `ef5dba60b`): `r1_measure` Clean Open `322,3 ms` (`INVALID: 12 Swap-Seiten`), WAL-Rest `2.821,4 ms` (`INVALID: 251 Swap-Seiten`), `scale__30000` Reopen `431,0 ms`. Post-`B-716`-Release-Kaltmessung (Ziel Crash-Open `≤ 500 ms`) und vollständige `M7`-Phasen-Aufschlüsselung (`B-1063`) sind **Ungeprüft**.
- **Zielkorrektur:** `M7`-Span-Aufschlüsselung auf aktuellem Stand kalt und swap-frei messen; `reload_manifests` auf `BorrowingScan` umstellen; flache Index-Snapshots (`B-43e`) für `< 50 ms` Clean Open implementieren.

#### F-06 · Lesepfad (`O_DIRECT`, `RWF_DONTCACHE`, Zero-Copy-Scan): unvollständige Übernahme & ungemessene I/O-Matrix (`P13`, `P15`)
- **Priorität:** P1 · **Backlog:** `B-546`, `B-549`, `B-1064`, `B-1061` · **Evidenz:** Statisch geprüft / Ungeprüft
- **Ist-Zustand im Code:**
  - `BorrowingScan` (`crates/contextra-store/src/lsm/scan.rs`) ist implementiert, wird aber an entscheidenden Stellen noch nicht genutzt:
    - `crates/contextra-store/benches/redb_comparative_bench.rs:422` ruft weiterhin das allozierende `.scan(...)` statt `open_range_cursor` auf; ein valider Vergleich gegen `redb` (`≤ 80 µs`) existiert nicht.
    - `Engine::collections` (`crates/contextra-engine/src/engine.rs:418`) und `reload_manifests` (`engine.rs:548`) nutzen weiter `scan_prefix_tracked`.
  - `SstableReader::get_blocks_sync_with_qd` (`crates/contextra-store/src/sstable/reader.rs:1035`) hat noch keinen Produktiv-Aufrufer im Vektor-Rerank-Pfad (wartet auf `B-717` / `RescoreReader`).
  - `EXP-3` / `M5` (6-Modi-Kalt-vs.-Warm-I/O-Matrix inkl. `RWF_DONTCACHE`, `O_DIRECT` QD1/QD4, `/proc/meminfo Cached` und Cache-Policy S3-FIFO vs. SIEVE vs. CLOCK auf NVMe/eMMC/Jetson) ist vollständig **Ungeprüft** (`B-1064`).
- **Zielkorrektur:** `redb_comparative_bench.rs` und die verbliebenen Engine-Scans auf `BorrowingScan` umstellen, `get_blocks_sync_with_qd` über `B-717` im Rerank-Pfad nutzen und `EXP-3`/`M5` auf sauberem System ausführen.

#### F-07 · RAM-Footprint: doppelte `f32 + SQ8`-Haltung in Produktion, fehlendes `DeploymentProfile`-Wiring & unfaire `storebench`-Methodik (`P07`)
- **Priorität:** P1 · **Backlog:** `B-350`, `B-717`, `B-50a`, `B-1062`, `B-1071` · **Evidenz:** Verifiziert / Statisch geprüft
- **Ist-Zustand im Code & Messungen:**
  - `FlatIndex::new` (`crates/contextra-vector/src/flat.rs:303-317`) setzt weiterhin `store_raw: true`. Die Produktion (`crates/contextra-engine/src/apply/views.rs:51` über `VectorWriter`) hält damit **sowohl `raw: Vec<f32>` als auch `codes: Vec<u8>` gleichzeitig im RAM** (`FlatIndex::new_sq8_only` in `flat.rs:322` ist erst `pub(crate)`-Vorbereitung; `B-717` `RescoreReader` über `CSG2`/Store ist nicht implementiert).
  - Gemessener Speicherbedarf (`2026-12-20`, `scale__30000`, `dim=128`, 14,6 MiB Rohvektoren): **`130–137 MiB` RSS** (`124 MiB` PSS-anon) vor Erase und **`379 MiB` RSS** nach Erase (vgl. `F-04`).
  - `DeploymentProfile` (`B-50a`, inkl. profilabhängiger `erase_reserve_bytes`) ist noch nicht in `ContextraBuilder` verdrahtet.
  - `tools/storebench` unterstützt inzwischen `--repeat 5` und `--cold-cache` (`fadvise_dontneed`), misst aber **weiterhin Prozess-RSS statt `cgroup memory.current`** (verzerrter Vergleich gegen SQLite Page-Cache), verwendet pures `rusqlite`-BLOB-`f32` ohne `sqlite-vec` und besitzt keinen validen 100k-Lauf (`B-1062`, `C-05`; `storebench_build` brach am 20.12. mit 101.025 Swap-Seiten ab).
- **Zielkorrektur:** `B-717` (`FlatIndex::new_sq8_only` + `RescoreReader` über `CSG2`/SST) produktiv verdrahten (~72–75 % Vektor-RAM-Reduktion), `DeploymentProfile` (`B-50a`) durchverdrahten und `storebench` auf `cgroup memory.current` + `sqlite-vec` + validen 100k-Lauf umstellen.

---

### Bereich 3 — Vektorindex, SIMD & Retrieval-Qualität

#### F-08 · Produktiv-HNSW weiter single-threaded Voll-Rebuild (`109,1 s` Settle) & `Recall@10 = 0,755` bei 30k (`P05`)
- **Priorität:** P0 · **Backlog:** `B-718`, `B-359`, `B-709` · **Evidenz:** Verifiziert / Statisch geprüft
- **Aktuelle Messdaten (`2026-12-20`, `evidence/bench-live-harness/raw/scale__harness_scale__30000.json`, Commit `a147a08f2`):**
  - `settle_secs`: `61,57 s` bei 20k und **`109,15 s`** bei 30k (**10,9× über Ziel `≤ 10 s`**).
  - `search_p50`: steigt von `1,70 ms` (20k) auf `2,50 ms` (30k).
  - **`recall_at_10` fällt bei 30k auf `0,755`** (auf 128d-Zufallsvektoren; `harness_scale__30000` schlägt dadurch mit `FAIL` fehl).
- **Ursachen im aktuellen Code:**
  - `SegmentedHnswCell` und `VectorViewSnapshot` existieren zwar in `crates/contextra-vector/src/segmented_hnsw.rs`, sind aber **nicht in der Engine verdrahtet** (`B-718` offen).
  - `crates/contextra-engine/src/apply/views.rs:20-23, 150-185` nutzt weiter `HNSW_MIN_VECTORS = 20_000`, `HNSW_MIN_TAIL = 8_192`, `BuildJob::run` (single-threaded Voll-Rebuild auf `f32` mit `RwLock`-Zugriffen in `contextra-vector/src/index.rs`) und plant den Bau auf `tokio::runtime::Handle::spawn_blocking` statt auf dem `ComputePool`.
  - `B-709` (Pre-Scope-Injektion von `exact_sq8_bitmap_scan` für `|allowed| ≤ 5_000` sowie ACORN-1 in `crates/contextra-engine/src/search/signals.rs`) ist nicht verdrahtet.
  - Recall-Abfall: naheliegende Ursache ist die auf 128 gesenkte ef-Untergrenze (`c04fc47a4`, `D-208`; `evidence/2026-12-12-hnsw-recall/`), der Beleg durch einen gültigen Lauf fehlt.
  - Die Ursachenanalyse des Recall-Abfalls auf `0,755` bei 30k (HNSW-Parameter / Kalibrierung / Zufallsvektor-Fluch der Dimensionalität vs. `ef_search`) sowie die saubere Hardware-Messung `M-C2` (`B-359`) stehen aus.
- **Zielkorrektur:** `SegmentedHnswCell` (`B-718`) in `views.rs` auf `ComputePool` verdrahten (inkrementelle Segmente statt Voll-Rebuild), `B-709` in `signals.rs` integrieren, Recall-Drop bei 30k wurzelanalysieren und `settle_30k_unter_10s` + `Recall@10 ≥ 0,95` swap-frei verifizieren (`B-359`).

#### F-09 · SIMD-Dispatch-Lücken auf AVX-512 & ARM64 NEON, ungetestetes ARM64 & skalare Vektorvalidierung (`P06`, `P12`)
- **Priorität:** P0 · **Backlog:** `B-250`, `B-350`, `B-717` · **Evidenz:** Statisch geprüft / Ungeprüft
- **Konkrete Bugs in `crates/contextra-simd/src/dispatch.rs:185-247`:**
  1. **`SimdTarget::Avx512` (Zeilen 185–218):** Verdrahtet **keinen** der vier neuen SQ8-Kernels `batch_dot_u8_u8_x4`, `euclidean_sq_f32_u8`, `cosine_parts_f32_u8_scaled` und `cosine_parts_u8_u8_scaled` — auf AVX-512-CPUs fallen alle vier still auf **Scalar** zurück (statt zumindest auf die vorhandenen `avx2::*`-Kernels!). Fehlt zusätzlich `avx512vnni`, fällt auch `batch_dot_u8_i8_x4` auf **Scalar** statt `avx2::batch_dot_u8_i8_x4_avx2`.
  2. **`SimdTarget::Neon` (`aarch64`, Zeilen 220–247):** Verdrahtet weder `batch_dot_u8_u8_x4` noch `cosine_parts_f32_u8_scaled` noch `cosine_parts_u8_u8_scaled` — die neuen `V-04`-SQ8-Distanzpfade aus Commit `4ae26bae6` laufen auf **ARM64 (`R0` / `R2` Jetson Orin NX) vollständig skalar**.
- **Weitere offene Punkte:**
  - **ARM64-Laufzeit ungetestet (`B-250`, `EXP-4`):** Bisher lief nur `cargo clippy --target aarch64-unknown-linux-gnu --lib`. Weder `qemu-aarch64` noch reale ARM64-Hardware haben Tests oder Benchmarks ausgeführt.
  - **Skalare Validierung im Hot-Path (`crates/contextra-vector/src/distance.rs:32, 51, 99`):** `validate_vector`, `validate_index_vector` und `compute_distance` iterieren weiter skalar mit `vec.iter().all(|x| x.is_finite())` statt `contextra_simd::validate_and_norm_sq` zu verwenden. `ValidatedVec` / `validate_and_norm_sq_checked` wird nur im `!store_raw`-Zweig (`flat.rs:388`) genutzt und ist in Produktion bis `B-717` inaktiv.
  - Seit Commit `4ae26bae6` liegt kein swap-freier `hnsw_bench`-/ `sq8_bench`-/`distance_bench`-Lauf vor.
- **Zielkorrektur:** `Avx512`-Dispatch auf AVX2-Fallback (bzw. AVX-512-Kernels) ergänzen; fehlende 3 NEON-Kernels implementieren und verdrahten; `validate_vector`/`validate_index_vector` auf `contextra_simd::validate_and_norm_sq` umstellen; ARM64-Tests unter `qemu-aarch64` und realer Hardware (`EXP-4`) plus swap-freie Benchmarks ausführen.

#### F-10 · Retrieval-Qualität, Fusion & Kalibrierung: starres RRF, unverdrahtete Kalibrierung, null reale Korpora (`P16`)
- **Priorität:** P2 · **Backlog:** `B-715`, `B-710`, `B-1069`, `B-102` · **Evidenz:** Statisch geprüft / Ungeprüft
- **Ist-Zustand im Code:**
  - `crates/contextra-engine/src/search/fusion.rs:12-23` implementiert ausschließlich festes `WeightedRrf` (`RRF_K = 60.0`, `DEFAULT_VECTOR_WEIGHT = 1.0`, `DEFAULT_TEXT_WEIGHT = 0.65`, `DEFAULT_TERTIARY_WEIGHT = 0.35`). `FusionMode::ConvexCombination` existiert nicht.
  - Die vorhandenen Module `calibration/{platt,isotonic,conformal}.rs` und `dibud.rs` sind nicht in den Suchpfad verdrahtet (`RetrievalConfidenceFeatures` fehlt).
  - Sämtliche skalierten Benchmarks nutzen synthetische Zufallsvektoren; es gibt **keine** Messung auf realen deutschen oder mehrsprachigen Korpora (GermanQuAD, MIRACL-de, GerDaLIR, BEIR; `EXP-6` / `B-1069`) und keinen ONNX-Reranker-Nachweis.
- **Zielkorrektur:** `EXP-6` auf realen Korpora (BM25 vs. Dense vs. RRF vs. `ConvexCombination` + optionalem Reranker) messen, darauf aufbauend `B-715` (Fusion) und `B-710` (Kalibrierung) entscheiden und verdrahten.

---

### Bereich 4 — Nebenläufigkeit, Physical-AI-Echtzeit & Härtung

#### F-11 · Concurrency, Cutover & Budget-Reste (`P09`, `P14`)
- **Priorität:** P1 · **Backlog:** `B-50b`, `B-712`, `B-45e`, `B-45f`, `B-45g`, `B-950` · **Evidenz:** Statisch geprüft / Ungeprüft
- **Ist-Zustand im Code:**
  - **Inkonsistente Cutover-Lesestelle:** `cascade_plan` (`crates/contextra-engine/src/collection/relations.rs:130-136`) liest weiterhin `self.scope_view()` + `self.applier.applied_seq()` **ohne** `acquire_consistent_snapshot()`.
  - **1-Generation-Limit bei überlappenden Cutovern:** `ViewSlot` speichert nur eine `previous`-Generation (`crates/contextra-engine/src/apply/view_slot.rs:38`); bei `≥ 2` überlappenden Cutovern liefert `acquire_consistent_snapshot` nach `MAX_CUTOVER_RETRIES = 64` weiterhin `Err(ContextraError::Conflict)`.
  - **Executor-Trennung unvollständig:** `maybe_spawn_hnsw_build` (`crates/contextra-engine/src/apply/views.rs:170`) nutzt noch `tokio::runtime::Handle::spawn_blocking` statt des `ComputePool`.
  - **Admission-Control & kooperative Deadlines:** L1/L2-Concurrency-Permits und kooperative `SearchBudget`-Deadlines (`B-45e`, `B-45f`, `B-45g`) sind noch nicht verdrahtet.
  - **Statische Concurrency-Gates offen:** Workspace-weite Clippy-Forbid-Gates für `await_holding_lock`, `await_holding_refcell_ref`, `string_slice` sowie ein Compile-Time-Lock-Rangfolge-Gate (`RankedMutex`/`LockScope`, `B-950`) fehlen.
  - Das Single-Caller-Regressionsgate (`≤ 5 %`, `B-50b`) wartet auf eine valide Baseline (`B-712`).
- **Zielkorrektur:** `cascade_plan` auf `acquire_consistent_snapshot()` umstellen, HNSW-Bau in `ComputePool` verlagern, Clippy-Forbid- & Lock-Rank-Gates (`B-950`) aktivieren und L1/L2-Permits/`SearchBudget` (`B-45e..g`) umsetzen.

#### F-12 · Fehlende Physical-AI-Echtzeit-Bausteine & Edge-Härtung (`P17`)
- **Priorität:** P2 · **Backlog:** `B-202`, `B-46`, `B-47a`–`B-47e`, `B-151`, `B-203`, `B-852`, `B-750`, `B-1070`, `B-650`, `B-600` · **Evidenz:** Statisch geprüft / Ungeprüft
- **Im Code fehlend oder ungeprüft:**
  - **`mlock`-Vault (`B-202`):** `crates/contextra-sys/src/vault.rs` existiert nicht (blockiert u. a. durch fehlende `sys → types`-Kante in `capabilities.toml`; auf dem Entwicklungs-Host liegt `RLIMIT_MEMLOCK` bei `8 MiB`).
  - **Wait-freier Echtzeit-Ingest & Shutdown (`B-46`, `B-750`):** Kein wait-freies `try_observe`, kein `rtrb`-Ringbuffer, kein P0-Coalescing, kein `ObserveRejectReason::P0Overflow`, kein `prepare_shutdown` und kein `Contextra::quiesce`.
  - **Beobachtungs-Herkunft & Zeitindex (`B-151`, `B-47a`–`B-47e`):** Kein `BootClock::boot_uuid()`, keine Pflicht-Typen `Origin`/`Observation`, keine `_ctx.*`-Beobachtungskonstanten und kein `TimeIndex`.
  - **Storage-Diagnose (`B-203`, `B-852`):** Kein Linux-Storage-Hardware-Check in `doctor` (`O_DIRECT`, Write-Cache, `EXT_CSD`, Trim/Discard, `RLIMIT_MEMLOCK`).
  - **Echtzeit-Nachweis (`EXP-7` / `B-1070`):** Keine `PREEMPT_RT`-Messung (`cyclictest`/`rtla timerlat` unter Memory-/Compaction-Last).
  - **Edge-Security-Härtung:** `contextra-infer-http` erzwingt noch keine strikte Offline-/Localhost-Egress-Policy (`B-650`); `contextra-ingest` PDF-RAM-Limit-Audit (`B-600`) ist offen.

---

### Bereich 5 — Verifikation, Gates & Benchmark-Methodik

#### F-13 · Verifikationsarchitektur: Loom-Ausschluss im Store, fehlende Sanitizer-/Miri-/Fault-Nachweise (`P18`)
- **Priorität:** P0 · **Backlog:** `B-542`, `B-539`, `B-528`, `B-903`, `B-40` · **Evidenz:** Statisch geprüft / Ungeprüft
- **Ist-Zustand im Code & in der Verifikation:**
  - **Store-Loom-Ausschluss:** `crates/contextra-store/src/lib.rs:62-140` schließt `lsm`, `manifest`, `compaction`, `erasure`, `memtable` und `sstable` weiterhin komplett unter `#[cfg(not(contextra_loom))]` aus (nur 5 Store-Loom-Tests sind aktiv; die Kernmodule nutzen `parking_lot`/`tokio` direkt, die 3-Backend-Fassade `std`/`loom`/`shuttle` `B-903` fehlt). Zusätzlich existieren 2 `unused_imports`-Warnungen unter `cfg(contextra_loom)` in `crates/contextra-store/src/io_seam.rs:12-13`.
  - **Sanitizer-Vollabdeckung (`AB-2` / `WP-04b`) ungeprüft:** Alle 13 Store-, 19 Engine- und 15 Vector-Targets ohne vorzeitigen Abbruch unter ASan+LSan und TSan laufen zu lassen steht aus (der Lauf vom 17.12. brach bei 3/13 ASan-Store, 4/13 TSan-Store, 0/19 TSan-Engine ab; `WP-04b` lief ins 9-Min-Zeitlimit).
  - **Miri-Nachtlauf (`B-542`) ungeprüft:** Vollständiger Nachweis unter Stacked Borrows und Tree Borrows (`< 180 s`, 0 Fehler, `≥ 50` aktive Tests nach Ausklammerung der OS-`fsync`-Tests) steht aus.
  - **Filesystem-Fault-Injection (`B-528`) ungeprüft:** `lazyfs` und `replay-log` (`dm-log-writes`) sind auf dem Entwicklungs-Host nicht installiert; reale Power-Cut-Replay-Läufe existieren nicht.
  - **Weitere offene Verifikationsstufen:** Kani-Proofs für Header-/CRC-/Bit-Parsing, `cargo-mutants` auf Kern-Invarianten, 1.000 physische Hardware-Power-Cuts (`B-40`) sowie 5/5-Lastwiederholung + Diskriminator-Test für `e2e_3_kill_during_bulk_ingest` (`EXP-5`; bisher 1/1).

#### F-14 · Gate-, Budget- & Hygiene-Reste (`P20`)
- **Priorität:** P2 · **Backlog:** `B-952`, `B-102`, `B-100` · **Evidenz:** Verifiziert / Statisch geprüft
- **Konkrete Restbefunde:**
  1. **API-Gate ohne Spielraum & fragil (`B-952`):** `crates/contextra-vector/tests/registration_gate.rs:76-133` zählt öffentliche Funktionen weiter per naivem Zeilen-Prefix (`trimmed.starts_with("pub fn ")` inkl. privater Module) und steht aktuell exakt am Limit **`120 / 120 pub fn`** (0 Spielraum). Ziel ist Umstellung auf `syn`-AST + `cargo-public-api` + `cargo-semver-checks`.
  2. **`tools/ctx.py unsafe`-Befunde (Verifiziert `2026-12-21`):** Zwar `0` Produktions-`unsafe` außerhalb `sys`/`simd`, aber:
     - **16 Test-`unsafe`** außerhalb der Inseln (`crates/contextra-text/tests/alloc_profiler.rs`, `crates/contextra-vector/tests/{flat_alloc,hnsw_alloc,registration_gate}.rs`).
     - **19 fehlende `// SAFETY:`-Kommentare** (17 auf `unsafe fn`-Funktionszeigertypen in `crates/contextra-simd/src/dispatch.rs:95-115, 1482-1484` + 2 in `crates/contextra-vector/tests/`).
  3. **Ungenutzte öffentliche Typen (`B-102`):** In `contextra-types` (Pub-Budget 150) stehen ungenutzte Typen zur Entfernung oder Begründung aus (`HybridQuery(Builder)`, `FusionStrategy`, `TlHfdParams`, `MemoryLink`, `CacheDirective`, `HnswDeletionError`, `ManifestSchemaVersion`).
  4. **Veralteter Backlog-Eintrag (`B-100`):** `crates/contextra-types/BACKLOG.md` führt noch die Konstanten-Doppeldefinitionen `RECALL_EF_FLOOR` und `DEFAULT_ERASE_RESERVE_BYTES` als offen, obwohl beide im Code bereits auf `contextra_types` delegieren (`crates/contextra-vector/src/index.rs:565` bzw. `crates/contextra-store/src/segments.rs:13`) — Backlog-Eintrag kann nach Prüfung geschlossen werden.

#### F-15 · Benchmark-Methodik, ungültige Live-Läufe & fehlende Zielhardware-Evidenz (`P19`)
- **Priorität:** P0 · **Backlog:** `B-1072`, `B-1071`, `B-34` · **Evidenz:** Verifiziert / Ungeprüft
- **Warum aktuell kein valider Gesamt-Benchmark-Stand existiert:**
  - **Lauf `2026-12-17` (`f9e595156`):** > 30 Commits veraltet, `n=3`, warmer Page-Cache, `r1_confirmed = false`, teils fehlerhafte Benchmarks (`wal_bench`, `hnsw_bench`, `lsm_concurrency_bench`).
  - **Lauf `2026-12-20` `bench-live-bench` (`65e486de6`):** **24 von 25 Criterion-Targets `INVALID`** wegen Swap-I/O (1 bis 6.676 Swap-Seiten bei `vm.swappiness=100`, zram + Desktop-Last, Gate `SWAP_MAX_PAGES=0`).
  - **Lauf `2026-12-20` `bench-live-harness` (`a147a08f2`):** `r1_measure` (`12` Swap-Seiten), `r1_measure_wal_rest` (`251` Swap-Seiten) und `harness_ann_synthetisch` (`1` Swap-Seite) **`INVALID`**; `storebench_build` **`ABGEBROCHEN`** (`101.025` Swap-Seiten). Ein weiterer Lauf (`bench-20261220T131559Z-f503794eb`) brach nach `0,6 min` in `clippy` ab (`25.359` Swap-Seiten).
- **Methodische Lücken im Benchmark-Tooling:**
  - `tools/bench/bench_micro.py:73-77` setzt in den Profilen `laptop`, `eco` und `standard` weiterhin standardmäßig `repeat = 3` (nur `max` nutzt `repeat = 5`, und adaptives Hochschalten greift nur bei erkanntem Rauschen) — Zielgate ist festes `n ≥ 5`.
  - Hardware-Bestätigungsflags stehen alle auf **`false`**: `r0_confirmed = false`, `r1_confirmed = false`, `r2_confirmed = false`.
  - Kein ARM64-CI-Runner, keine isolierte Benchmark-Umgebung ohne Swap-Druck (`swapoff` / dedizierte Node), keine statistische Change-Point-Erkennung (Apache Otava, `B-1071`).

---

## 3. Konsolidierter Experiment-, Gate- & Benchmark-Nachweisplan (nur offene Posten)

| Gate / Exp. | Ziel / Prüfkriterium (`Soll`) | Aktueller Stand (`2026-12-21`) | Blocker / Voraussetzung |
| --- | --- | --- | --- |
| **`B-539` (`AB-1`..`AB-6`)** | Formale Store-Abnahme: 0 Fehler in Loom/Miri/Sanitizern, 100k-Soak, Ziel-WA/Latenz → Format 8 vs. 9S | **Ungeprüft** | `F-01`, `F-02`, `F-04`, `F-13`, `F-15` |
| **`EXP-1` (`B-1060`)** | Mehrschichtige WA (`/proc/self/io` + `/sys/block/*/stat` + `io.stat` + NVMe SMART / eMMC `EXT_CSD`), inkl. `upsert_batch` | **Ungeprüft** (nur `/proc/self/io`, `6,01×`/`10,03×`) | Harness-Erweiterung + swap-freie Umgebung |
| **`EXP-2` (`B-1060`)** | Commit-Latenz NVMe/eMMC: `fdatasync` vs. `O_DIRECT \| RWF_DSYNC` + 4-KiB-RMW | **Ungeprüft** | `F-03` (`lsm_concurrency_bench.rs` fixen) + Blockgerät |
| **`EXP-3` / `M5` (`B-1064`)** | 6-Modi-Kalt/Warm-Lesematrix (`RWF_DONTCACHE`, `O_DIRECT` QD1/QD4, `Cached`, S3-FIFO/SIEVE/CLOCK) | **Ungeprüft** | Dedizierte Messung auf realer SSD/eMMC |
| **`EXP-4` (`B-250`)** | ARM64-Korrektheit + Performance (QEMU + Jetson/RPi, inkl. NEON `dotprod` & SQ8) | **Ungeprüft** (nur `clippy --lib`) | `F-09` (3 fehlende NEON-Kernels verdrahten) |
| **`EXP-5` (`WP-04a`)** | `e2e_3_kill_during_bulk_ingest` 5/5 unter Last + `e2e_kill_discriminator` | **Teilweise** (1/1 bestanden) | Last-Wiederholung + Diskriminator-Test |
| **`EXP-6` (`B-1069`)** | Retrieval-Qualität auf GermanQuAD / MIRACL-de / GerDaLIR / BEIR (BM25, Dense, RRF, Convex, Rerank) | **Ungeprüft** | Korpus-Harness + `F-10` |
| **`EXP-7` (`B-1070`)** | `PREEMPT_RT` `cyclictest`/`rtla timerlat` unter Ingest-/Compaction-Last (`max < 1 ms`) | **Ungeprüft** | `PREEMPT_RT`-Target + `F-12` |
| **`M-C2` (`B-359`)** | `settle_30k ≤ 10 s`, `Recall@10 ≥ 0,95`, Erase 30k `≤ 5 s` auf sauberem System | **FAIL** (`109,15 s`, `0,755`, `137,91 s`) | `F-08` (`B-718`) & `F-04` (`B-300`/`B-535`) |
| **`B-1062` (`C-05`)** | Fairer 100k-`storebench` gegen SQLite + `sqlite-vec` via `cgroup memory.current`, kalt, `n=5` | **Ungeprüft** (`ABGEBROCHEN` wegen Swap) | `F-07`, `F-15` |
| **`B-542` & `AB-2`** | Miri SB+TB `< 180 s` (0 Fehler) + vollständige ASan/LSan & TSan über 13/19/15 Targets | **Ungeprüft** | Isolierte RAM-starke Umgebung (`≥ 16 GiB` frei) |
| **`B-528` & `B-40`** | `lazyfs` + `dm-log-writes` Crash-Replays + 1.000 physische Power-Cuts | **Ungeprüft** | Tool-Installation + dedizierte Hardware |

---

## 4. Ausschlussnachweis (warum Altbefunde hier nicht mehr aufgeführt sind)

Die folgenden Befunde aus den vier veralteten Dokumenten (`2026-12-17`/`18`) wurden am aktuellen Code (`4ae26bae6`) verifiziert als **behoben** oder **obsolet** und deshalb entfernt:

| Alt-ID | Thema | Status | Code-/Commit-Beleg |
| --- | --- | --- | --- |
| Workspace | `contextra-graph` (`csr_traversal_bench`-Panic), `contextra-adapt` (0 Tests), `contextra-checkpoint` | **Obsolet (archiviert)** | `444e9f3de` (`WP-F`), Tag `archive/graph-adapt-checkpoint-20261221`; Workspace hat 19 Crates |
| `P01` (Teil) | 64-KiB-Prezero Large-Folio-Bug (`38,78×`/`116×` WA), fehlendes `upsert_batch` | **Behoben** | `WAL_ZERO_BUF_BYTES = 4 KiB` (`actor.rs:1557`), `maybe_spawn_bg_prezero`, `AdaptiveBatchPolicy`, `CollectionHandle::upsert_batch` (`collection/mod.rs:232`) |
| `P03` (Teil) | `wal_bench` `LsmStorage::new` in `iter_custom`; falsches `memtable_bench`-Label | **Behoben** | `wal_bench.rs:94-105`, `memtable_bench.rs:122` (`new_full_key_xxh3_sharding`) |
| `P04` (Teil) | Unbegrenzter WAL ohne Checkpoint; serieller Replay; allozierender `load_records`-Scan | **Behoben** | `wal_checkpoint_max_frames`, `REPLAY_BATCH_FRAMES = 256`, `apply_batches_replay` via `ComputePool` (`ef5dba60b`), `BorrowingScan` in `load_records` (`d814be080`) |
| `P05` (Teil) | Off-by-one `>` bei `flat_threshold`; `ef=128`-Kalibrierung unter Schreibsperre | **Behoben** | `>=` (`vector/src/index.rs:513`), `RECALL_EF_FLOOR = 128`, `with_ef_calibration(64, …)` im Job (`views.rs:163`); `SegmentedHnswCell` existiert (Integration → `F-08`) |
| `P06` (Teil) | `hnsw_bench` f32/SQ8-Label-Verwechslung; fehlende AVX2-/NEON-SQ8-Kernfunktionen & 0-Alloc-SQ8 | **Behoben** | Getrennte Labels `flat_sq8_k10`/`flat_f32_raw_k10`; AVX2-SQ8-Kernels (`4ae26bae6`); NEON `dot_u8`/`dotprod`/`batch_dot_u8_i8_x4`/`euc_f32_u8`; 0-Alloc `asymmetric_dist` (Dispatch-Lücken → `F-09`) |
| `P07` (Teil) | Fehlender `CountingAlloc`; ASan-OOM in `redb_operation_sequence` | **Behoben** | `contextra-sys/src/counting_alloc.rs`, `ps_speicher_alloc.rs`, ASan-Guard (`redb_operation_sequence.rs:354`), `quarantine_size_mb=16` (`bench_all.py:2922`) |
| `P08` (Teil) | `ENAMETOOLONG`-Absturz, PII in Erase-Fehlern, fehlender `PendingDeleteWorker`, fehlender `flush_mutex` | **Behoben** | `erase_replacement_name`, `ErasureIoStage` (`types/src/erasure.rs:647`), `flush_mutex` (`purge_segments.rs:206`), `PendingDeleteWorker` in `Engine::open` (`engine.rs:278`) |
| `P09` (Hauptteil) | Cutover-Race in `build_scope`, `explain`, `get`, `upsert_batch_once`, `manifest_ops_for_erase`, `relations_of` | **Behoben** | `ViewSlot`/`ViewSlotCell` + `acquire_consistent_snapshot` (`collection/mod.rs:1082`), `pin_view_hook`, `loom_cutover_snapshot.rs` (Rest → `F-11`) |
| `P10` | `e2e_3_kill` Race auf 4-KiB-Datei; nicht-atomares `CreateCollection`; `EraseReserve` ohne `fallocate` | **Behoben** | Poll auf physischen `MFW5_FRAME_SYNC` (`e2e.rs:271-296`); atomares WAL-Frame (`engine.rs:376`); `fallocate_reserve` (`real_fs.rs:372`) |
| `P11` | `kernel_ulp_randlaengen`-Referenzfehler; fehlender kanonischer `B-58`-Rescore | **Behoben** | `f64`-Higham-Schranke + 0-ULP-Tail-Test (`372ff672c`); kanonisches `i32` + FMA-freies `canonical_distance_f64` & SPEC-Versprechen 4 (`ef0f4ab21`) |
| `P13` (Teil) | Fehlender `O_DIRECT`-SstableReader & `RWF_DONTCACHE`-Builder | **Behoben** | `BlockSource::Direct` + `pread_aligned_exact` (`sstable/reader.rs:240-275`), `write_at_dontcache` (`sstable/builder.rs:347`) |
| `P14` (Teil) | False Sharing in `BlockCache`/`Budget`; globale `rayon::`-Aufrufe in Engine | **Behoben** | 128-B `PaddedShard` + bedingtes `freq < 3` (`block_cache.rs:202, 370`), `PaddedAtomicU64` (`budget.rs:16`), `ComputePool` (`compute_pool.rs`) |
| `P15` (Teil) | Fehlendes Zero-Copy-`BorrowingScan` | **Behoben** | `BorrowingScan` (`lsm/scan.rs:239`), 0 Heap-Allokationen in `scan_alloc.rs` (Rest-Caller → `F-06`) |
| `P18` (Teil) | Mock-`loom_erasure`; `chaos_power_cut` ohne `current_exe()`; unmarkierte Miri-FS-Tests | **Behoben** | `loom_erasure` entfernt (`fe6f36292`); `current_exe()`-Self-Dispatch (`chaos_power_cut.rs:25`); ~107 Miri-FS-Tests mit `cfg_attr(miri, ignore)` markiert |
| `P20` (Hauptteil) | 29 Prod-Panics in `infer-http`; `.ok()` in `memory_index.rs`; `ingest/fuzz` ohne `cargo-fuzz`; `r1_measure_smoke` 11 vs. 16 Metriken; `EntityId(String)`; Konstanten-Duplikate | **Behoben** | `tools/ctx.py panics` = 0 Verstöße; `memory_index.rs:220` bereinigt; `cargo-fuzz = true`; `r1_measure_smoke.rs:28` = 16; `EntityId(NonZeroU64)`; `RECALL_EF_FLOOR`/`DEFAULT_ERASE_RESERVE_BYTES` delegieren auf `contextra_types` |
