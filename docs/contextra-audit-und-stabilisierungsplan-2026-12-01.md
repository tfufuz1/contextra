# Contextra: Gesamtanalyse aller Benchmark-/Audit-Evidenzen & Konsolidierter Stabilisierungsplan

| Feld | Inhalt |
| --- | --- |
| **Erstellt am** | 2026-12-01 |
| **Code-HEAD** | `5bc0253b691e761fc42d762e4b3970df4320ed69` (`main`) |
| **Rolle** | Principal Rust Engineer (Systemprogrammierung, Durability, Concurrency, RAG-Speicherkerne) |
| **Ausgewertete Evidenz** | `audit-20261128T031011Z-ff2c2a41c`, `bench-20261128T032417Z-ff2c2a41c`, `bench-20261129T200542Z-bca05eadf`, `2026-11-30-baseline-store`, `2026-11-30-hd-store-nextest`, `bench-20261201T030735Z-868a64362`, `2026-12-01-store-commit-durchsatz`, `2026-12-01-wp14-distance-validation`, `2026-12-01-wp14b-contention-baseline` |
| **Berücksichtigte PRs nach dem 01.12.-Voll-Bench** | PR #6118 (`eb9b4e361`), PR #6119 (`09fbbbece`, `5a0022eee`), PR #6120 (`8fd81a503`), PR #6121 (`ef9944d51`), Commit `5bc0253b6` |
| **Normrahmen** | `AGENTS.md` (Regeln 1–10), `CLAUDE.md`, `docs/SPEC.md`, `capabilities.toml`, `docs/ENTSCHEIDUNGEN.md` (D-01…D-26) |

---

## 0. Executive Summary

Zwischen dem 28.11.2026 und dem 01.12.2026 wurden vier große Audit-/Benchmark-Läufe sowie mehrere fokussierte Einzel-Evidenzen und PRs (#6109–#6121) durchgeführt. Die Analyse aller Rohlogs, CSV/JSON-Daten, Evidenz-READMEs und des aktuellen `HEAD` (`5bc0253b6`) ergibt ein klares, aber gemischtes Bild:

1. **Wesentliche Erfolge der letzten Implementierungen:**
   - **Store Commit & `fsync` (PR #6118):** Auf echtem Blockmedium (`ext4` auf `/dev/vda`) benötigt ein Einzel-Writer-Commit exakt **1,00 `fsync`** (`0 fdatasync`, keine redundanten Dir-/Manifest-Syncs); 32 Writer bündeln auf **25,6 Commits/`fsync`**. Die früher gemessene 19,6×/29,7×-Lücke gegen `redb` war ein `tmpfs`-Artefakt — auf realem Medium liegt `contextra-store` bei **1,26×** (`sequential_write`) bzw. **1,68×** (`mixed_workload`) und **0,81×** (`random_read`, schneller als `redb`). D-04 (`WalFlusher`-Leerlauf-Timer) ist per Mutationstest verifiziert.
   - **Vector & SIMD (PR #6119 + WP-S1):** `compute_distance_trusted` erreicht **0,89×–0,97×** von `simd_auto` (Ziel ≤ 1,2× erfüllt). `euclidean_f32` und `euclidean_f32_bytes` liegen bei **1,03×–1,05×** (Parität innerhalb ±15 %). `validate_vector` wurde auf SIMD (`all_finite`) umgestellt (`compute_distance` untrusted: **1,44×–1,59×**).
   - **Store-Sicherheit & Git-Hygiene (WP-2B Stufe 1, WP-3B, WP-7B):** WAL-Seq-Lücken werden über `Wal::next_wal_seq` vermieden; zentrale Poison-Barrieren (`INV-FSYNC-1` / `E-FSYNC-1`) und Manifest-Resurrection-Schutz sind umgesetzt; `.wal_integrity_key`-Dateien und `tmp/`/`criterion/`-Reste sind vollständig aus dem Git-Index entfernt (`git ls-files` liefert 0 Treffer).
   - **Fsync-Gate-Fix (WP-6B):** Im Lauf `bench-20261201T030735Z-868a64362` (`044_fsync_syscall_check.log`) lief `fs_bench` mit `rc=0` durch und zeigte 428 echte `fsync`-Syscalls auf `ext4` (`/dev/nvme0n1p3`, Median ~4,5 ms bzw. 5347 µs inkl. `strace`-Overhead).

2. **Warum weiterhin KEIN gültiger Voll-Benchmark existiert:**
   - Auch der jüngste Voll-Lauf `bench-20261201T030735Z-868a64362` (Commit `868a64362`, 432,7 min) brach am `messumgebung`-Gate ab (**939 MiB Swap aktiv**, `RLIMIT_MEMLOCK hard=8192 KiB`, nur 22 GiB frei). Alle 32 Benchmarks, 7 Harnesses und 48 Deep-Checks (Miri/ASan/TSan/Loom/Fuzz) wurden übersprungen bzw. per Strg-C abgebrochen (103 Schritte `ABGEBROCHEN`, 7 `FAIL`, 42 `PASS`).

3. **Kritische offene Blocker am `HEAD` (`5bc0253b6`):**
   - **Build-Bruch in `contextra-vector`:** `crates/contextra-vector/src/diskann/vector_index_impl.rs:184` kompiliert mit `--features experimental-diskann` nicht (`E0308`: `tombstones.read().len()` liefert `usize`, erwartet wird `u64`).
   - **CI-Gates komplett rot:** `cargo fmt` (`rc=1`), `cargo clippy` (Abbruch in `contextra-crypto` mit 34 Fehlern und `contextra-testkit` mit 5 Fehlern, wodurch `contextra-store` ungeprüft bleibt), `cargo audit` (1 Vulnerability `RUSTSEC-2026-0620` in `curve25519-dalek`) und `cargo deny` (zudem 3 `unsound`-Advisories in `lru`, `tokio`, `rustix` sowie 3 `unmaintained`-Crates).
   - **Test-Rotfälle am `HEAD`:**
     - `contextra-store`: 17 vorbestehend rote Tests + 1 flaky Test (`test_wal_try_append_backpressure_when_queue_full`), davon 1 echter Code-Befund (`test_memtable_shard_for_monotonicity_and_prefix_distribution`), 3 überschrittene/bewusst rote Guards (`io_seam.rs` 24 statt max. 20 direkte FS-Aufrufe), 2 kaputte Fixtures, 5 Timing-Flakes, 3 Dir-Lock-Kollisionen, 3 Root-Effekte; zusätzlich Timeout (3600 s) beim Release-Testbuild im Voll-Runner.
     - `contextra-vector`: 2 vorbestehend rote Test-Binaries (`mmap_malformed_data_test`, `mmap_neighbor_validation`).
     - `contextra-graph`: 3 rote Release-Tests in `049_stress__graph.log` (`test_sentinel_txid_zero_debug_assert_panics`, `test_wallclock_txid_debug_assert_panics` wegen fehlender `debug_assertions` im Release-Build, sowie `test_forward_push_performance_benchmark_vs_dense` an Zeile `context_tests.rs:780`).
     - `contextra` Facade: `test_tdel_3_proof_verification_fails_with_invalid_key` ist ein `BLOCKED`-Scheintest; `open_compliance_profile_succeeds_without_license` und `test_tenant_drop_collection_invalidates_cache_and_clears_data` offen.
   - **Architektur- & Performance-Altlasten:** Graph-Deep-Clone (`O(E·(N+E))` in `csr/inner/mod.rs:179`), Range-Scan 3,15× langsamer als `redb` (wegen `Vec<(Vec<u8>, Vec<u8>)>` in `contextra-ports`), 2 533 Panic-Stellen im Produktionscode (steigende Tendenz gegenüber 2 529), 3 nicht-integrierte Crates (`contextra-ingest`, `contextra-infer-onnx`, `contextra-infer-ollama`), sowie konkurrierende Spezifikationsdokumente in `docs/`.

---

## 1. Chronologie der Evidenz-Läufe und Implementierungen

| Zeitpunkt | Commit / PR | Artefakt / Lauf | Kernergebnis & Status |
| --- | --- | --- | --- |
| 28.11.2026 | `ff2c2a41c` | `evidence/audit-20261128T031011Z-ff2c2a41c/` | Abbruch nach 1 PASS (`toolchain_preflight`), 149 Schritte `PENDING`. |
| 28.11.2026 | `ff2c2a41c` | `evidence/bench-20261128T032417Z-ff2c2a41c/` (`BENCHMARK_EVIDENCE_ANALYSE_2026-11-28_Rev4.md`) | 13h-Lauf; ungültig/verrauscht (dirty Worktree, ~12 GiB Swap, Load 3,55, `sys_bench` `StorageFull`, `harness_scale__100000` SIGKILL, `csr_benchmark` 5,13 ms > 1 ms). |
| 29.11.2026 | `bca05eadf` | `evidence/bench-20261129T200542Z-bca05eadf/` (`bench-20261129T200542Z-befunde-v4.1.md`) | 39 PASS, 7 FAIL, 106 PENDING. Abbruch wegen 525 MiB Swap. Entdeckte falsche P0-fsync-Meldung (Einheitenfehler ms vs. µs in `bench_support.rs` + deutsches `strace`-Komma), 513 Clippy-Fehler, `.wal_integrity_key` im Git-Index. |
| 30.11.2026 | `120e873` / `12756df` | `evidence/2026-11-30-baseline-store/`, `evidence/2026-11-30-hd-store-nextest/` | H-A (Self-Deadlock), H-B (Statics-Interferenz), H-C (`commit_mutex` über I/O) bestätigt; H-D Volllauf (141 Binaries, 584 Tests) als `root` auf Branch: 29 Rotfälle. |
| 30.11.–01.12. | `aa2d3fc`..`868a64362` | `docs/contextra-stabilisierung-implementierungsspezifikation.md` (v3) + `docs/contextra-quelle-der-wahrheit.md` | Umsetzung von WP-1A, WP-1, WP-S6a, WP-2B Stufe 1 (`next_wal_seq`), WP-3B (`E-FSYNC-1`, Manifest/SSTable), WP-6B (Runner/Fsync-Gate), WP-7B (Git-Hygiene), WP-14, WP-15, WP-S1. |
| 01.12. 03:07Z | `868a64362` | `evidence/bench-20261201T030735Z-868a64362/` | **Neuer Voll-Bench (432,7 min):** 42 PASS, 7 FAIL, 103 ABGEBROCHEN (Strg-C nach 3600s-Timeout bei `stress__store`). Swap 939 MiB blockierte alle Benches/Harnesses. `stress__mvcc` (129/903) und `stress__simd` (96) 7× grün; `fsync_syscall_check` grün. |
| 01.12. 04:27–04:48 | PR #6119 (`09fbbbece`, `5a0022eee`) | `evidence/2026-12-01-wp14-distance-validation/` | SIMD `all_finite` für `validate_vector`; `vector_trusted` 0,89×–0,97×; `vector_public` 1,44×–1,59×; `euclidean_f32` vs. `_bytes` Parität (1,03–1,05×). |
| 01.12. 04:27 | PR #6120 (`8fd81a503`) | `evidence/2026-12-01-wp14b-contention-baseline/` | WP-14B Schritt 0 `contention_bench` (p99-Verhältnis 1,00/0,93/0,97 auf 2 vCPU; kein RCU-Umbau). |
| 01.12. 04:xx | PR #6118 (`eb9b4e361`) | `evidence/2026-12-01-store-commit-durchsatz/` | Store Commit & `redb`-Vergleich auf ext4 `/dev/vda`: 1,00 fsync/Commit, 1,26×/1,68×/0,81×/3,15× vs. `redb`, D-04-Mutationstest, DHAT-Analyse, 17+1 rote Tests dokumentiert. |
| 01.12. 04:48 | PR #6121 (`ef9944d51`) | `crates/contextra/tests/deletion_e2e.rs` | `test_tdel_3_proof_verification_fails_with_invalid_key` als `BLOCKED`-Scheintest markiert. |
| 01.12. 11:58 | `5bc0253b6` (`HEAD`) | Shell-Commit | Check-in der `bench-20261201T030735Z-868a64362`-Evidenz und neuer Docs. |

---

## 2. Vollständiger Befund- und Schwachstellenkatalog (Stand HEAD `5bc0253b6`)

### 2.1 Blocker (P0) — Build, Testkompilierung & Laufzeitabbrüche

| ID | Bereich | Befund & genaue Ursache | Beleg (`Datei:Zeile` / Log) | Status am `HEAD` |
| --- | --- | --- | --- | --- |
| **B-01** | **Vector Build** | `contextra-vector` kompiliert unter `--features experimental-diskann` nicht (`error[E0308]: mismatched types`). `self.inner.tombstones.read().len()` liefert `usize`, wird aber an `crate::casting::u64_to_usize(val: u64)` übergeben. | `crates/contextra-vector/src/diskann/vector_index_impl.rs:184`, `047_stress__vector.log` | **Offen (am HEAD verifiziert)** |
| **B-02** | **Store Build-Timeout** | `stress__store` läuft beim Kompilieren der 141 Release-Testbinaries (`--features fault-injection,inspect,legacy-wal-key,test-hooks`) in den 3600s-Timeout (6844 s User-CPU, 2,3 GiB RSS auf 2 vCPU / 9 GiB). | `046_stress__store.log`, `bench-20261201T030735Z-868a64362/summary.md` | **Offen** |
| **B-03** | **Graph Stress Rot** | 3 Fehler in `contextra-graph --lib` (Release-Profil): (1) `test_sentinel_txid_zero_debug_assert_panics` und `test_wallclock_txid_debug_assert_panics` erwarten `#[should_panic]` auf `debug_assert!`, was im Release-Profil nicht feuert; (2) `test_forward_push_performance_benchmark_vs_dense` scheitert an harter Wanduhr-Assertion. | `049_stress__graph.log`, `crates/contextra-graph/src/ppr/tests/context_tests.rs:780` | **Offen** |
| **B-04** | **Messumgebung / Runner** | Voll-Benchmark `bench-20261201T030735Z-868a64362` wegen **939 MiB Swap** abgebrochen (`messumgebung` FAIL); alle 32 Benches & 7 Harnesses übersprungen. Zudem `RLIMIT_MEMLOCK hard=8192 KiB` (blockiert Compliance/`mlock`) und nur 22 GiB frei. | `logs/004_messumgebung.log`, `summary.md` | **Offen (Host/Umgebung)** |
| **B-05** | **Deep-Checks ungetestet** | Alle 48 Deep-Schritte (8× Loom, 9× Miri/ASan, 5× TSan, 21× Fuzz) wurden durch Strg-C abgebrochen. Kein Nachweis für Speichersicherheit (`simd=326`, `sys=24` `unsafe`) oder Lock-Freiheit. | `bench-20261201T030735Z-868a64362/summary.md:94-141` | **Offen** |

---

### 2.2 Durability, Store & Concurrency (P0 / P1)

| ID | Schwere | Befund & technische Einordnung | Beleg | Status am `HEAD` |
| --- | --- | --- | --- | --- |
| **D-01** | **Hoch** | **17 vorbestehend rote Store-Tests + 1 neuer Flake:** Auf `868a64362` (`cargo test -p contextra-store --locked`) sind 498 Tests grün, 17 rot, 12 ignoriert; nach PR #6118 kam 1 Flake hinzu (`test_wal_try_append_backpressure_when_queue_full`, rot im Suite-Lauf, 5/5 grün isoliert). Aufgliederung der 17 Rotfälle: **1 echter Code-Bug** (`test_memtable_shard_for_monotonicity_and_prefix_distribution`: `__meta:0001` in Shard 2 vor `prev_shard` 15), **3 bewusste Guard-Rotfälle** (`production_code_does_not_grow_direct_fs_usage` mit 24 statt max. 20 in `io_seam.rs`, `test_no_encryption_or_legacy_features`, `test_no_test_hooks_in_release_api`), **2 kaputte Fixtures** (`test_recovery_fd_exhaustion_regression` doppelte Seq 1, `test_wal_recovery_linear_throughput_no_runtime_stall` Null-Schlüssel), **4 Timing-Flakes**, **3 Dir-Lock-Kollisionen** (`Datenverzeichnis bereits in Benutzung`), **1 ungeklärter FD-Leak** (`23 -> 11`), **3 Root-Effekte** (grün als `nobody`). | `evidence/2026-12-01-store-commit-durchsatz/README.md` §5 | **Offen** |
| **D-02** | **Hoch** | **WP-2B Stufe 2 (`CommitOrderGate`) & D-26:** Stufe 1 (`Wal::next_wal_seq`) ist grün. D-26 (Leader hält `commit_mutex` über I/O) ist weiterhin nur „vorgeschlagen, Freigabe durch zweite Person ausstehend“. Zudem widerspricht der Testname `test_group_commit_leader_releases_commit_mutex_during_disk_io` seiner invertierten Assertion (`try_lock_res.is_err()`). Da `fsync` 71–73 % der Einzel-Commit-Zeit ausmacht und der Software-Anteil ~3 % beträgt, ist Pipelining (Option A) nur für Multi-Writer relevant, erfordert aber vorher `ssi.forget_range` (`contextra-mvcc` WP-M2) und ein Loom-Modell. | `docs/ENTSCHEIDUNGEN.md` D-26, `evidence/2026-12-01-store-commit-durchsatz/README.md` §8, `commit_tests.rs:391` | **Offen (Entscheidung + Loom)** |
| **D-03** | **Mittel** | **Flusher-Codehygiene (`wal/flusher.rs`):** `has_more_in_flight` gibt bei `guards_len == 0` immer `true` zurück (hebelt Leerlaufkürzung für ungeschützte Appends aus); Drain-Schleife mehrfach kopiert. | `crates/contextra-store/src/wal/flusher.rs:298-358` | **Offen** |
| **D-04** | **Mittel** | **Poison-Fehler stringbasiert:** `wal/flusher.rs` verpackt typisierte `PoisonCause` in `ContextraError::Storage(String)`. Aufrufer können `Poisoned` nicht typsicher von `DurabilityOutcomeUnknown` unterscheiden (Handoff H-1 / DEC-12). | `crates/contextra-store/src/wal/flusher.rs:246-252` | **Offen** |
| **D-05** | **Mittel** | **Range-Scan-Allokationslücke (3,15× `redb`):** `scan`/`scan_bounded` (`read.rs`) kopieren jeden Eintrag 2× via `to_vec()` (~1 000 Blöcke je 500 Einträge), erzwungen durch `StorageEngine::scan -> Vec<(Vec<u8>, Vec<u8>)>` in `contextra-ports` (H-4). Vorreservierung sparte 9,4 % Bytes, löst aber die Trait-Grenze nicht. | `crates/contextra-ports/src/storage.rs:242`, `evidence/2026-12-01-store-commit-durchsatz/README.md` §2.3, §7 | **Offen (H-4)** |
| **D-06** | **Mittel** | **WAL-Integritätsschlüssel (WP-5):** `0600`-Dateirechte, `Zeroizing<[u8; 32]>` im RAM und `KeyManager` als Standardpfad (statt Dateifallback) stehen noch aus. | `docs/contextra-stabilisierung-implementierungsspezifikation.md` §12.1 | **Offen** |

---

### 2.3 Statische Gates, Supply Chain & Panic-Oberfläche (P1)

| ID | Schwere | Befund & genaue Ursache | Beleg | Status am `HEAD` |
| --- | --- | --- | --- | --- |
| **G-01** | **Hoch** | **`cargo fmt --all --check` rot (`rc=1`):** 2 023 Zeilen Formatierungs-Diff quer über `contextra-text`, `contextra-types`, `contextra-simd`, `contextra-vector`, etc. | `039_fmt.log`, `failures.md:17-222` | **Offen** |
| **G-02** | **Hoch** | **`cargo clippy` bricht vor `contextra-store` ab:** `contextra-crypto` wirft **34 Fehler** (u. a. `ContextraError::GraphRepairFailed` deprecated, `indexing_slicing`, `casting`, `doc_list_item`), `contextra-testkit` wirft **5 Fehler** (`std::env::var`, `Instant::now`, etc.). Ohne `--keep-going` und Behebung in Ring 0 wird `contextra-store` nie gelintet (H-6). | `040_clippy.log` | **Offen** |
| **G-03** | **Hoch** | **Supply Chain (`cargo audit` & `cargo deny` rot):** 1 Vulnerability (`RUSTSEC-2026-0620`: `curve25519-dalek 4.1.3` AVX-512-Bug, Fix `>= 5.1.0`), 3× `unsound` (`RUSTSEC-2026-0253` `lru 0.16.4`, `RUSTSEC-2026-0386` `tokio 1.53.1`, `RUSTSEC-2026-0486` `rustix 1.1.4`, plus `scc 2.4.0` in `deny.toml` ignoriert), 3× `unmaintained` (`bincode 1.3.3`, `fxhash 0.2.1`, `instant 0.1.13`). `deny.toml` enthält zudem falsche Kommentare (`instant` als `# number_prefix`), tote `ignore`-Einträge (`paste`, `rustls`) und fehlende Ablaufdaten. | `042_deny.log`, `043_audit.log`, `deny.toml:8-13` | **Offen** |
| **G-04** | **Hoch** | **Panic-Oberfläche wächst leicht (2 533 Stellen):** Im Nicht-Test-Code wurden 2 533 `unwrap`/`expect`/`panic!`/`unreachable!` gezählt (vorher 2 529): `store=1256` (489 `unwrap`, 753 `expect`, 14 `panic!`), `graph=587`, `engine=445` (inkl. 2 `unreachable!`), `checkpoint=79`, `vector=79`, `types=68`, `mcp=10`, `text=7`, `crypto=1`, `mvcc=1`. Ratchet (`.panic-baseline.json`) fehlt. | `038_panic_flaeche.log` | **Offen** |
| **G-05** | **Mittel** | **Irreführende `unsafe`-Meldung im Runner:** `summary.md` druckt „351 unsafe in 3 Crates (alle erhalten Miri/ASan): simd=326, sys=24, store=1“, obwohl alle Miri/ASan-Schritte abgebrochen wurden. | `037_unsafe_inventar.log`, `summary.md:265` | **Offen** |

---

### 2.4 Performance & Architektur der Einzel-Crates (P1 / P2)

| ID | Crate / Bereich | Schwere | Befund & Beleg | Status am `HEAD` |
| --- | --- | --- | --- | --- |
| **P-01** | `contextra-graph` | **Hoch** | **Deep-Clone bei jeder Mutation (`O(E·(N+E))`):** `InnerWriteGuard::drop` (`crates/contextra-graph/src/csr/inner/mod.rs:177-180`) klont weiterhin das gesamte `GraphInner` inkl. `staged_*`-Maps bei `changed == true`. | **Offen (am HEAD verifiziert)** |
| **P-02** | `contextra-vector` | **Mittel** | **2 vorbestehend rote Mmap-Tests:** `mmap_malformed_data_test::test_mmap_connection_len_overflow_returns_err` (`Format(DocIdWidth)`) und `mmap_neighbor_validation::corrupt_neighbor_id_is_skipped` (`Corrupt { Trailer, Checksum }`). | **Offen** |
| **P-03** | `contextra-vector` / `simd` | **Mittel** | **Distance-Restlücken & ungetestete Targets:** (1) `compute_distance` (untrusted) liegt bei 1,44×–1,59× von `simd_auto` (knapp über 1,5×-Ziel; integrierte NaN/Inf-Prüfung im Kernel wäre nötig für ≤ 1,2×). (2) `euclidean_distance_sq_u8`/`dot_product_u8` Legacy-Wrapper schneiden bei Längenungleichheit im Skalar-Fallback still ab. (3) `all_finite_neon` (aarch64) unkompiliert; AVX-512-VNNI-Pfad auf Zielhardware ungetestet; `KernelTable` noch `pub` (`dispatch.rs`). | **Offen** |
| **P-04** | `contextra-vector` (WP-14B) | **Mittel** | **RCU vs. `INV-VEC-ZEROIZE-1`:** `contention_bench` auf 2 vCPU zeigte kein RCU-Problem (Scheduler-Rauschen dominiert). Re-Messung auf ≥ 8 dedizierten Kernen nötig; falls Engpass bestätigt, Produktentscheidung zu Epoch-Drain (Option a) erforderlich. | **Stop-Point** |
| **P-05** | `contextra-text` | **Mittel** | **Analyzer-Testlücke & Semantik:** (1) Kein Differential-/Golden-Test (≥ 500 Komposita) und kein 0-Allokations-Nachweis nach dem Flat-Trie-Umbau; (2) `min_component_len` prüft nur Token-Gesamtlänge statt Teilkomponenten; (3) `text_bench` vergleicht EN-Pipeline auf deutschem Text. | **Offen** |
| **P-06** | `contextra` / `engine` / `checkpoint` | **Hoch** | **Facade/Engine-Defekte:** (1) `test_tdel_3_proof_verification_fails_with_invalid_key` ist `BLOCKED` (Dev-Abhängigkeit `contextra-crypto` fehlt); (2) `open_compliance_profile_succeeds_without_license` (Produktentscheidung Sovereign-Gate offen); (3) `test_tenant_drop_collection_invalidates_cache_and_clears_data` (D-06); (4) `AUTO_EXTRACTION_REGISTRY` speichert per `Arc::as_ptr` ohne Eviction (Adresswiederverwendung/Leak); (5) `relate_with_provenance` ohne `rollback()` auf `?`-Pfaden + `dummy_doc_id`; (6) `NoopLlmGenerator` liefert stilles `Ok("[]")`; (7) `HardlinkCloneResult::wal_tail_offset` ist immer `None`. | **Offen** |
| **P-07** | Workspace / `bench` | **Hoch** | **Verwaiste Crates & Harness-Stub:** `crates/contextra-ingest` (30k+ LoC), `crates/contextra-infer-onnx` und `crates/contextra-infer-ollama` existieren im Repo, sind aber weder in `Cargo.toml` (`members`) noch in `capabilities.toml` gelistet und laufen in keinem Gate. `run_scenario_b` in `contextra-bench` ist ein Stub (`CapabilityUnsupported`). | **Offen (am HEAD verifiziert)** |
| **P-08** | `docs/` | **Mittel** | **Dokumentations-Drift & Redundanz:** Konkurrierende Master-Pläne (`contextra-stabilisierung-implementierungsspezifikation.md` vs. `contextra-quelle-der-wahrheit.md`), fehlendes `docs/erasure/13-contextra-testkit.md` (`invariant_coverage`-Test rot), tote SPEC-Verweise (`§7.7`, `§12.1`, `§18.4`), `CLAUDE.md` §3/§5 veraltet. | **Offen** |

---

## 3. Konsolidierter Maßnahmen- und Stabilisierungsplan

Die Reihenfolge ist strikt nach **Blocker-Abbau → Gates/Hygiene → Architektur/Performance → Gesamtnachweis** gegliedert.

### Phase 1: P0 — Build, Testbarkeit & CI-Gates sofort wiederherstellen

1. **WP-P0-1: `contextra-vector` Kompilierfehler beheben**
   - `crates/contextra-vector/src/diskann/vector_index_impl.rs:184`: `self.inner.tombstones.read().len()` direkt verwenden (Typ ist bereits `usize`), unnötiges `u64_to_usize` entfernen.
   - Gleichzeitig die 2 vorbestehend roten Mmap-Tests (`mmap_malformed_data_test`, `mmap_neighbor_validation`) auf `HEAD` triagieren und fixen.
2. **WP-P0-2: CI-Gates entblocken (`fmt`, `clippy`, `deny`, `audit`)**
   - Reiner `cargo fmt --all`-Commit (in `.git-blame-ignore-revs` eintragen).
   - `contextra-crypto` (34 Clippy-Fehler, u. a. `GraphRepairFailed`, `indexing_slicing`) und `contextra-testkit` (5 Clippy-Fehler) bereinigen, damit `cargo clippy --workspace --all-targets --keep-going -- -D warnings` auch `contextra-store` erreicht.
   - `Cargo.lock` / `Cargo.toml` aktualisieren: `curve25519-dalek >= 5.1.0` (via `ed25519-dalek` / Lockfile-Prüfung), `lru`, `tokio`, `rustix` auf gepatchte Versionen heben; `deny.toml` bereinigen (tote `paste`/`rustls`-Einträge raus, `instant`-Kommentar korrigieren, Ablaufdaten setzen).
3. **WP-P0-3: Store-Rotfälle & `stress__store`-Timeout abbauen**
   - `test_memtable_shard_for_monotonicity_and_prefix_distribution` (echter Code-Bug) als erstes beheben.
   - `io_seam.rs` Direct-FS-Aufrufe von 24 auf ≤ 20 senken (Guard `production_code_does_not_grow_direct_fs_usage` grün).
   - Kaputte Fixtures (`test_recovery_fd_exhaustion_regression`, `test_wal_recovery_linear_throughput_no_runtime_stall`) reparieren; Timing-Flakes (`wal_backpressure`, `system_pressure`, `follower_timeout`, `observer`) auf deterministische Latches umstellen; Dir-Lock-Kollisionen in Differential-/Proptest-Tests über eindeutige TempDirs pro Testlauf isolieren.
   - Runner-Build für `stress__store` (3600s-Timeout): In `tools/contextra_bench_all.py` Build-Jobs (`CARGO_BUILD_JOBS`) nach verfügbarem RAM deckeln und `cargo nextest` mit sauberem Build-Step trennen.
4. **WP-P0-4: Graph Release-Testfehler beheben**
   - `test_sentinel_txid_zero_debug_assert_panics` und `test_wallclock_txid_debug_assert_panics` mit `#[cfg(debug_assertions)]` versehen (da `debug_assert!` im Release-Profil per Definition entfernt wird).
   - `test_forward_push_performance_benchmark_vs_dense` (`context_tests.rs:780`): Wanduhr-Gate aus dem Unit-Test in einen Criterion-Benchmark verschieben.

### Phase 2: P1 — Architektur-, Concurrency- & Performance-Hebel

5. **WP-13: `contextra-graph` Base + Delta (O(E·(N+E)) → amortisiert O(1))**
   - `CsrBase` + `GraphDelta` + `GraphWriterState` (Staging-Maps aus dem Snapshot entfernen) gemäß Spezifikation umsetzen.
   - Abnahme: `5k/15k` zu `1k/3k` ≤ 6×, `proptest` gegen Referenzmodell, `harness_scale__100000` ohne OOM-Kill (≤ 4 GiB RSS).
6. **WP-2B Stufe 2 & WP-3B Rest (`contextra-store` / `contextra-mvcc` / `contextra-ports`)**
   - Zweite-Person-Freigabe für D-26 einholen; `ssi.forget_range` (`contextra-mvcc` WP-M2) + `CommitOrderGate` (hinter Feature-Flag + Loom-Modell) umsetzen; Testnamen/Assertion-Widerspruch in `commit_tests.rs:391` auflösen.
   - `guards_len == 0`-Zweig in `wal/flusher.rs` aus dem Produktionspfad entfernen (F-07); `DurabilityOutcomeUnknown` / `Poisoned` typsicher nach Ring 0 heben.
   - **H-4 (`contextra-ports`):** `StorageEngine::scan` auf `Bytes`/Callback umstellen, um die 1 000 `to_vec()`-Allokationen und die 3,15×-`redb`-Lücke zu schließen.
7. **WP-11 / WP-12: Facade, Engine, Checkpoint & Verwaiste Crates**
   - Entscheidung zu `contextra-crypto` Dev-Dependency für `test_tdel_3_...` und zum Compliance-Lizenz-Gate (`open_compliance_profile_succeeds_without_license`).
   - `AUTO_EXTRACTION_REGISTRY` in den Collection-Zustand verschieben; `relate_with_provenance` mit Drop-Rollback-Guard und echter `DocId` absichern; `NoopLlmGenerator` und `wal_tail_offset` bereinigen.
   - Entscheidung & Integration (oder Entfernung) für `contextra-ingest`, `contextra-infer-onnx`, `contextra-infer-ollama` in `Cargo.toml` und `capabilities.toml`.
8. **WP-14 / WP-15 Rest (Vector, SIMD, Text)**
   - Optional: NaN/Inf-Prüfung in Distanzkernel integrieren (`compute_distance` ≤ 1,2× `simd_auto`), `KernelTable` auf `pub(crate)`, Legacy-`u8`-Wrapper `#[deprecated]`, VNNI-Lauf auf AVX-512-VNNI-Hardware + NEON-Build in CI.
   - `contextra-text`: Golden-/Differential-Test (≥ 500 Komposita) + Allokationstest ergänzen; `min_component_len` und `text_bench` (EN auf EN-Text) korrigieren.

### Phase 3: P2/P3 — Hygiene, Panic-Abbau, Doku & Validierte Gesamtmessung

9. **WP-5 & WP-8: Sicherheit & Panic-Ratchet**
   - `.wal_integrity_key` `0600`-Rechte & `Zeroizing<[u8; 32]>`.
   - `.panic-baseline.json` pro Crate via `tools/zero_panic_analyzer.py` als CI-Ratchet einführen (aktuell 2 533 Stellen schrittweise im Store-Durability-Pfad abbauen).
10. **WP-11: Dokumentations-Konsolidierung**
    - Dieses Dokument + `docs/contextra-quelle-der-wahrheit.md` als alleinige aktuelle Referenz führen; ältere Pläne (`contextra-stabilisierung-implementierungsspezifikation.md`, veraltete Rev4/v4.1-Stände) archivieren.
    - `docs/erasure/13-contextra-testkit.md` anlegen (entblockt `invariant_coverage`), `INV-FSYNC-1` in `docs/SPEC.md` verankern, `CLAUDE.md` §3/§5 aktualisieren.
11. **Phase 4: Gültiger Gesamtnachweis auf sauberem Host**
    - Host vorbereiten: `sudo swapoff -a` (`Swap = 0`), `ulimit -Hl unlimited` (`RLIMIT_MEMLOCK`), > 30 GiB freier Speicher auf `ext4`/`xfs`-Blockgerät.
    - Vollständiger Lauf `tools/contextra_bench_all.py` (0 `FAIL`, 0 `PENDING`, 0 `ABGEBROCHEN`, CV < 15 %) + Nightly-Lauf für **Loom, Miri, ASan, TSan und Fuzz**.
