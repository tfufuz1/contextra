# Contextra: Konsolidiertes Fehlerinventar und Implementierungsspezifikation

| Feld | Inhalt |
| --- | --- |
| **Erstellt / Konsolidiert am** | 2026-12-02; Code-Verifikation aller 46 IDs am 2026-12-04 (Abschnitt V) |
| **Aktueller Repo-HEAD** | `444fdb848` (`main`); die Abschnitte 0–4 beschreiben den historischen Stand `b792f7f32` |
| **Rolle** | Principal Rust Engineer (Systemprogrammierung, Durability, Concurrency, RAG-Speicherkerne) |
| **Konsolidiert & ersetzt** | `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md` (Stand `5bc0253b6`) und die Vorversion von `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` (Stand `9c751bad8`, vgl. auch früheres `stabilisierung-v3.md` / `be046583d`) |
| **Normrahmen (verbindlich)** | 1. `docs/SPEC.md` (MSA v4.0) · 2. `docs/ENTSCHEIDUNGEN.md` (Rev. 8, `D-01`…`D-64`) · 3. `capabilities.toml` · 4. Grüner Code am `HEAD` |
| **Ausgewertete Evidenz (`evidence/`)** | `audit-20261128T031011Z-ff2c2a41c`, `bench-20261128T032417Z-ff2c2a41c`, `bench-20261129T200542Z-bca05eadf`, `2026-11-30-baseline-store`, `2026-11-30-hd-store-nextest`, `bench-20261201T030735Z-868a64362`, `2026-12-01-store-commit-durchsatz`, `2026-12-01-wp14-distance-validation`, `2026-12-01-wp14b-contention-baseline`, `audit-20261202T011258Z-b792f7f32`, `audit-20261202T072829Z-b792f7f32`, `audit-20261202T072840Z-b792f7f32`, `bench-20261202T011303Z-b792f7f32` |
| **Ausgewertete Evidenz (`target/` & `benchmarks/`)** | `target/evidence/verify-audit/`, `target/evidence/verify-micro/`, `target/evidence/verify-overnight/`, `target/vector-baseline/`, `target/vector-recall/`, `target/criterion/`, `target/agent-metrics.jsonl`, `benchmarks/results/local_llm_contextra_bench.{md,json}` *(Hinweis: Im Repository heißt das Build-/Output-Verzeichnis `target/`, nicht `targets/`; alle dort abgelegten Evidenz- und Messordner wurden vollständig ausgewertet.)* |

> **Normhinweis (Erratum, 2026-12-02).** Dieses Dokument ist Rang 5 (`docs/SPEC.md` §2). Eine frühere Fassung von `R0.3a` forderte den Rückbau des *kompletten* Erasure-Apparats; das widerspricht `D-34` Rev. 6 / `E-34` (Rang 1–2), die den schlanken G1/G3-Löschkern ausdrücklich erhalten. `R0.3a` und `M-07`/`M-08` sind entsprechend korrigiert; bei jedem Restwiderspruch gilt `docs/SPEC.md`.

> **Methodik & Verifikationsgrenze:** Alle Befunde, Zahlen, Datei-/Zeilenverweise und Fehlermeldungen in diesem Dokument stammen direkt aus den protokollierten Log-, CSV-, JSON- und Markdown-Artefakten unter `evidence/`, `target/` und `benchmarks/results/` sowie den zugehörigen Quelldateien. In der Konsolidierung vom 02.12. wurden keine neuen Cargo-Läufe gestartet; die Läufe vom 04.12. stehen in Abschnitt V.

---

## V. Verifikationsstand 2026-12-04 (maßgeblich vor Abschnitten 0–4)

Wo dieser Abschnitt den Abschnitten 0–4 widerspricht, gilt dieser Abschnitt. Die Abschnitte 0–4 bleiben als Befundbeschreibung und Spezifikation erhalten; ihre Phasen `R0`–`R4` heißen seit `E-46` `F0`–`F4`. Geprüft wurde ein extern erstellter Verifikationsbericht (v2, `abe152c`) gegen den Code.

### V.1 Prüfstände

| Kürzel | Baumstand | Inhalt |
| --- | --- | --- |
| **S** | sauberer Export von `444fdb848` (ohne uncommittete Änderungen) | `fmt`, `clippy --workspace --all-targets --keep-going -D warnings`; Tests `contextra-engine`, `-db`, `-testkit`, `-mcp`; zwei Flusher-Fault-Injection-Tests; P-02-Bench |
| **L** | Live-Baum: `abe152c` plus wechselnde fremde, uncommittete Änderungen (währenddessen als `444fdb848` committet) | `cargo check --workspace --all-targets --locked` (Exit 0), Metadaten der 7 Fuzz-Manifeste, Panic-Ratchet, übrige Crate-Tests, Loom, Python-Tool-Tests (40 OK) |

Nicht ausgeführt: `./scripts/verify.sh` als Ganzes, Miri, ASan, TSan, Fuzz-Läufe, Legacy-WAL-Suite, `cargo deny`/`audit`, Benchmarks außer P-02. Der Live-Baum enthält weiterhin fremde uncommittete Änderungen; für ihn gilt keine Aussage aus **S**.

### V.2 Gate-Ergebnisse

| Prüfung | Stand | Ergebnis |
| --- | --- | --- |
| `cargo fmt --check` | S | **rot**: ein Diff, `benchmarks/contextra-bench/src/ann_benchmarks.rs:177` |
| `cargo clippy` (wie oben) | S | **rot** (Exit 101): `contextra-db` lib 5 Fehler, lib-Test 142, `contextra-engine` Test `integration` 33; abhängige Ziele ggf. ungeprüft |
| `contextra-engine` | S | 246/246 grün |
| `contextra-db` | S | **rot**: 156 gelaufen, 128 grün, 27 Fehler, 1 Timeout, 2 übersprungen |
| `contextra-mcp` | S | **rot**: 165 gelaufen, 160 grün, 5 Fehler |
| `contextra-testkit` | S | **rot**: 110/111, `erasure_model::system_matches_model` |
| `contextra` 40/40, `mvcc` 141 (1 skip), `sys` 31, `types` 198, `ports` 49, `text` 226 (1 skip), `rank` 53, `checkpoint` 124, `crypto` 93, `simd` 101, `sync` 3, `arch-tests` 8, `cli` 1, `gui` 11, `bench` 31 | L | grün |
| Loom `mvcc` 12, `store` 2, `testkit` 8 | L | grün |
| Loom `engine` (`--cfg contextra_loom`) | L | **rot**: Lib-Test kompiliert nicht (131 Fehler) |
| `contextra-graph` | L | **rot**: 244 gelaufen, 2 Timeouts (`csr_complexity_bench`) |
| `contextra-vector` | L | **rot**: 258 gelaufen, 2 Timeouts; mit `mmap` 261 gelaufen, 1 Fehler, 6 Timeouts |
| `contextra-store` | L | **rot**: 594 gelaufen, 2 Fehler (Latenzschwellen), 12 übersprungen |

Timeouts und Latenzfehler in **L** können last- oder swapbedingt sein (nicht belegt).

### V.3 Status je Befund

Legende: **behoben** · **statisch** (Code korrigiert, Laufzeitnachweis fehlt) · **teilweise** · **offen** · **entfällt** · **Umgebung**.

| ID | Status | Beleg / Rest |
| --- | --- | --- |
| B-01 | behoben | |
| B-02 | behoben | `cargo check --workspace --all-targets --locked` Exit 0 (L) |
| B-03 | behoben | |
| B-04 | statisch | 7 Fuzz-Manifeste parsen; Fuzz-Build nicht gelaufen |
| B-05 | teilweise | Feature-Gating korrekt (`store/src/wal/hmac.rs:227-228`); Legacy-Suite und Sanitizer nicht gelaufen |
| B-06 | teilweise | CI fährt Loom für `facade`, `mvcc`, `store`; `testkit/loom_erasure.rs` ist nur Protokollmodell; keine Modelle für `crypto`/`graph`; siehe V-06 |
| B-07 | teilweise | `docid_128_hnsw` hat `required-features`. `infer-ollama`/`-onnx` außerhalb des Workspace ist geplant (F0.2, `D-48`), kein neuer Befund |
| D-01 | teilweise | XXH3-64 über den ganzen Schlüssel (`memtable.rs:148`); Stressnachweis offen |
| D-02 | behoben | `LeaderCancelGuard` (`store/src/lsm/ops/write.rs`) |
| D-03 | behoben | `flusher.rs` parkt Nicht-Append in `pending_cmd`; beide Fault-Injection-Tests grün (S) |
| D-04 | behoben | Restlücke: keine Größen-Assertion `ContextraError` ≤ 24 B |
| D-05 | teilweise | `KvPair=(Bytes,Bytes)`; `range_scan` nicht neu gemessen |
| D-06 | teilweise | MFW4 und `0o600` vorhanden; kein `zeroize` für `integrity_key` in `store`/`sys` |
| D-07 | behoben | verbleibende `DirLock`-Datei ist beabsichtigt |
| D-08 | offen | `hardlink_cloner.rs`: `wal_tail_offset: None`, kopiert `.tmp`, kein `sync_all`/`sync_dir`, `remove_file`-Fehler verworfen |
| D-09 | teilweise | Miri-Ausschlüsse in `store` und `sys` uneinheitlich; Miri nicht gelaufen |
| P-01 | offen | Fusionsgewichte unverändert (`types/saos.rs:160-168`, `engine/fusion.rs:16-23`, `rank/normalized.rs:188-204`); Recall nicht neu gemessen |
| P-02 | offen | neu gemessen (S): Recall@10 = 0,604 / 0,588 / 0,498 / 0,436 bei 0/10/30/50 % gelöscht (n=10000, dim=128, seed 42), identisch zur Evidenz vom 02.12. |
| P-03 | offen | Deep-Clone in `Drop` (`graph/src/csr/inner/mod.rs:189-195`) |
| P-04 | behoben | |
| P-05 | behoben | die beiden benannten mmap-Tests; `vector` insgesamt nicht grün (V-07) |
| P-06 | offen | separater `all_finite`-Durchlauf (`simd/src/lib.rs:88`) |
| P-07 | offen | globaler Tombstone-Präfix mit `take_while(b != b'0')` (`wand.rs:294-302`), `token.len()` in Bytes (`compound_splitter.rs:316`), kein Golden-Test |
| P-08 | teilweise | `engine` grün (S), `db` rot (V-03). Offen: `NoopLlmGenerator`, statisches `AUTO_EXTRACTION_REGISTRY`, `TenantId::DEFAULT=0` (gegen `D-37`), `u64::MAX`/Dummy-DocId in `collection/relate.rs:38,61`, `u64::MAX`-Fallback `builder_exec.rs:172` |
| P-09 | offen | 4 Stdio-Tests rot (S), siehe V-04; `insert`/`upsert` weiter gemeinsam behandelt |
| P-10 | entfällt | Entfernung dokumentiert (`testkit/API.md`) |
| P-11 | offen | `types_bench` Stub; Szenario B `CapabilityUnsupported` |
| P-12 | offen | `rank/rrf.rs` weiter `AHashMap<String, …>` |
| P-13 | offen | `changes_since` je Read (`mvcc/ssi.rs:673`), Vollscan (`seq_log.rs:463`) |
| P-14 | behoben | `bloom.rs`: Format ≥ 5 XXH3-128, sonst BLAKE3 für Altformate |
| P-15 | teilweise | kein `spawn_blocking` mehr in `sstable/reader.rs`; `to_vec` bleibt; nicht gemessen |
| P-16 | offen | Schreib-Lock im Suchpfad (`core_search.rs:174-175`) |
| P-17 | offen | sequenzielle `await`s (`collection/search/hybrid/query.rs`) |
| P-18 | offen | wachsender Zustand (`checkpoint_bench.rs:162`) |
| G-01 | offen | `fmt` und `clippy` rot (V-01, V-02) |
| G-02 | behoben | 0 Produktions-Panic-Treffer; Ratchet in `scripts/verify.sh` (`gate3b_panic_ratchet`) verdrahtet |
| G-03 | teilweise | `allow`s in `simd/lib.rs`; `KernelTable` weiter `pub` |
| G-04 | offen | Miri/ASan/TSan/Fuzz ohne Nachweis |
| M-01 | behoben | `testparse.parse_nextest`; 40 Tool-Tests grün |
| M-02 | statisch | Setup außerhalb der Zeitmessung; nicht neu gebencht |
| M-03 | offen | `tools/bench_micro.py` (PASS trotz `INVALID`) |
| M-04 | offen | `bench_overnight.py` verweist bedingungslos auf Teilberichte; `bench_verify.py` ruft `deny`/`audit` ohne Offline-/Cache-Behandlung |
| M-05 | Umgebung | |
| M-06 | behoben | |
| M-07 | teilweise | `contextra-db` besteht (u. a. `volatile_vault`, gegen `D-30`); `D-28` offen. `contextra-crypto` bleibt planmäßig (`D-29`/`D-63`) |
| M-08 | teilweise | `INV-FSYNC-1` in SPEC; Verweise auf `docs/erasure/13` bleiben |

### V.4 Zusätzliche Befunde (Ursachen nicht analysiert, soweit nicht genannt)

| ID | Befund | Bezug |
| --- | --- | --- |
| V-01 | Clippy rot in `contextra-db` und `contextra-engine/tests` (vor allem `expect()` und Indexierung in Testcode, dazu `Instant::now`, `HashSet`) | G-01 |
| V-02 | Format-Diff `ann_benchmarks.rs:177` | G-01 |
| V-03 | `contextra-db` (S), Gruppen: `multistep_*`/`pid_pool_production_caller` (`search: Io NotFound`); `split_brain_vector_orphan`; `supersedes_cascading_tombstone`; `truncation_filter_recall` (Staging-Limit 10000 Ops); `sprint2_acid` `drop_collection`; `test_drop_removes_all_data` (`re-create: Erased`); `test_stats_live_data_and_weak_reference_lifecycle`; `test_txid_boundary_hardening`; `test_open_dimension_mismatch_fails`; `test_hybrid_search_with_pathrag_strategy`; Timeout `prop_e2e_search_bounded_by_k` | P-08, P3/P4 |
| V-04 | `contextra-mcp`: 4 Stdio-Tests ohne Antwortzeile. Der Server beendet sich ohne Embedding-Provider mit `InvalidInput`; die Tests setzen `CONTEXTRA_EMBEDDING_PROVIDER` nicht. Sehr wahrscheinliche Ursache, nicht durch Gegenprobe belegt. Fünfter Fehler: Zeitschwelle in `prompt_injection` (1,5 s) | P-09 |
| V-05 | `erasure_model::system_matches_model`: Checkpoint `cp2` fehlt im System gegenüber dem Modell (`erasure_model.rs:389`) | P3/P4 |
| V-06 | Engine-Loom-Build bricht: Importe aus `contextra_store` fehlen unter `contextra_loom` (nur L, damals mit fremden Engine-Änderungen; auf S nachzuprüfen) | B-06 |
| V-07 | Nur L: Timeouts in `graph`/`vector`, Latenzfehler in `store`, Quelltext-Prüftest `proof_deleted_nodes_lock_hoisted_before_loop` rot; auf sauberem Stand und ohne Last nachzuprüfen | P-16, G-01 |
| V-08 | `AGENTS.md` §2 verweist auf das nicht vorhandene `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md` (laut Kopf durch dieses Dokument ersetzt) | M-08 |

### V.5 Korrekturen am geprüften Bericht (v2)

D-03, D-07 und P-14 sind behoben (nicht teilweise bzw. offen). M-02 ist statisch behoben. `contextra-crypto` als Workspace-Mitglied (dort N-02) ist kein Fehler. Die fehlende Workspace-Mitgliedschaft der Infer-Crates (N-01) ist ein bekannter Planpunkt; N-03 gehört zu M-07, N-07 dupliziert M-03.

---

## 0. Executive Summary, Delta (01.12. → 02.12.) & Abgleich mit Produktzielen (P1–P5)

Die Zusammenführung aller historischen Läufe (`ff2c2a41c` bis `9c751bad8`) mit dem jüngsten 6,2-Stunden-Gesamtlauf `evidence/bench-20261202T011303Z-b792f7f32/` (`b792f7f32` + Worktree, **372,3 min**, 147 geplante Schritte: **101 PASS, 31 FAIL, 1 TIMEOUT, 2 PARTIAL, 8 SKIPPED, 4 INFO**) sowie den drei abgebrochenen `audit-20261202*`-Läufen zeigt deutliche Fortschritte bei Hygiene und Deep-Check-Sichtbarkeit, aber weiterhin keinen gültigen Gesamtnachweis.

### 0.1 Verifizierte Fortschritte (01.12. → 02.12.2026)

1. **Statische & Supply-Chain-Gates teilweise entblockt:**
   - `fmt`, `cargo deny` und `cargo audit` (inkl. Auflösung von `RUSTSEC-2026-0620` durch den laufenden R0.2-Rückbau von `contextra-crypto` und `contextra-durable-fs`) sind in `bench-20261202T011303Z-b792f7f32` jetzt **PASS**.
   - `clippy` ist vom Totalabbruch in Ring 0 auf **11/20 Crates PASS** verbessert (`arch-tests`, `checkpoint`, `crypto`, `ports`, `rank`, `simd`, `sync`, `sys`, `testkit`, `types`, `vector` = 0 Fehler).
2. **Store-Durchsatz auf NVMe-`ext4` (CV 1,2–4,7 %, 3 Läufe):**
   - `sequential_write`: `620,8 ms` (`contextra-store`) vs. `639,3 ms` (`redb`) → **0,97×** (schneller als `redb`).
   - `random_read`: `909,4 ns` (`contextra-store`) vs. `980,2 ns` (`redb`) → **0,93×** (schneller als `redb`).
   - `mixed_workload`: `88,1 ms` vs. `48,2 ms` → **1,83×** `redb`.
   - Store Commit & `fsync` (PR #6118 auf `/dev/vda`): **1,00 `fsync`/Commit** bei Einzel-Writer, **25,6 Commits/`fsync`** bei 32 parallelen Writern.
3. **SIMD & Vector-Distanz (Trusted-Pfad):**
   - `vector_trusted` (1536d, CV 0,9–4,7 %): Cosine `231,8 ns` vs. `simd_auto` `225,1 ns` (**1,03×**), Dot `143,6 ns` vs. `148,9 ns` (**0,96×**), Euclidean `150,9 ns` vs. `155,0 ns` (**0,97×**). Bei 768d liegen alle drei Operationen bei **0,96×–0,99×** von `simd_auto`.
4. **Erstmalige Ausführung von 28/31 Criterion-Benches & 46 Deep-Checks:**
   - **248 Criterion-Benchmarks** wurden erstmals tatsächlich gemessen (28 Bench-Binaries PASS, 2 PARTIAL, 1 FAIL).
   - **Miri (SB+TB) & ASan** sind **PASS** auf `contextra-simd` (18 Miri / 101 ASan) und `contextra-arch-tests` (5 Miri / 8 ASan); **ASan** **PASS** auf `contextra-sys` (29); **TSan** **PASS** auf `contextra-mvcc` (129); **Loom** **PASS** auf `contextra-sync` (1); **12/19 Fuzz-Targets PASS** (darunter alle **10/10** in `contextra-store` mit >14 Mio. Execs und 0 Crashes, `fuzz_tenant_codec` allein 7,87 Mio. Execs).

### 0.2 Warum weiterhin KEIN gültiger Gesamt-Nachweis existiert (P1–P5 Status)

Der Lauf `bench-20261202T011303Z-b792f7f32` ist mit `reproduzierbar: NEIN` markiert (Dirty Worktree, `1238 MiB` Swap, `RLIMIT_MEMLOCK hard=8192 KiB`, **45/248 Benches `NICHT BELASTBAR`** mit CV > 30 % bzw. Einzellauf). Alle 5 Produktziele aus `docs/SPEC.md` §1 sind aktuell verletzt:

- **P1 (Retrieval-Qualität & Latenz):** Im realen Local-LLM-Benchmark (`benchmarks/results/local_llm_contextra_bench.md`) verschlechtert ungewichtetes **Hybrid-RRF (`rrf_fuse`)** `Recall@1` und `MRR` gegenüber reinem HNSW-Vektor-Retrieval bei beiden Modellen (`nomic-embed-text`: 81,2 % vs. 87,5 % R@1; `qwen3-embedding`: 87,5 % vs. 100,0 % R@1); Szenario A verliert **−25,0 pp** R@1 (100 % → 75 %, 63,9 s für 4 Chunks). In `bench-20261202` fällt `Partial_Rebuild_Recall_Regression_Curve` bei 50 % Löschung auf `recall_at_10 = 0,436` (schlechter als `HNSW_Delete_Search` ohne Rebuild `0,522`). `contextra-db` hat **4 rote Recall-/Hybrid-Tests** (`truncation_filter_recall_test`, `graph_hybrid_search`).
- **P2 (Ressourcenschonung):** `contextra-graph` klont bei Kantenmutation weiterhin quadratisch (`hyperedge_2ary_insert` 5k/15k `7,73 s` vs. 1k/3k `233,7 ms` = **33,1×**; `binary_edge_insert` 20k/60k `236,0 ms` vs. 1k/3k `6,62 ms` = **35,6×** bei 20× Kanten; `binary_edge_regression` PARTIAL >1800s); `range_scan` liegt bei **3,83× `redb`** (`189,3 µs` vs. `49,4 µs`, `242 623 B` / `1 089,8` Allokationsblöcke je 500er-Scan); `stress__store` (Lauf 2) stirbt an **OOM (4,5 GiB RSS überschritten)** durch einen 17,69-Mio.-Zeilen-Proptest-Dump nach DirLock-Kollision; `harness_scale__100000` starb zuvor per `SIGKILL` (`rc=-9`).
- **P3 (Crash-Sicherheit & Nebenläufigkeit):** `stress__store` hat in Lauf 1 **19 FAIL + 6 TIMEOUT** (aus 599 Tests); `stress__db` hat **14 FAIL + 1 TIMEOUT** (Lauf 1) bzw. **13 FAIL + 1 TIMEOUT** (Lauf 2); **Loom** bricht in `engine`/`store`/`mvcc`/`vector` beim Kompilieren ab und ist in `testkit` eine **Attrappe**; **TSan** scheitert in `engine` (1 FAIL), `graph` (20-min-Timeout + 2 FAIL), `store`/`vector` (Compile-Bruch); **Miri** scheitert in `sys`/`store` an direktem `fsync`.
- **P4 (Ehrliche Löschsemantik `D-34`):** `stress__contextra` scheitert in beiden Läufen an `test_tdel_1_canary_bytes_erased_after_erase_purged` (60,3 s Timeout `Elapsed(())`), `stress__engine` & `san__tsan__engine` an `test_tenant_drop_collection_invalidates_cache_and_clears_data`, `test_tdel_3` ist ein `BLOCKED`-Scheintest, `contextra-db` scheitert an `test_drop_removes_all_data`, `sprint2_acid_tests::test_drop_*` und `supersedes_cascading_tombstone_test` (3×). Der veraltete Erasure-Saga-Apparat ist noch nicht zurückgebaut.
- **P5 (Produktionsreife & Wartbarkeit):** **488 Clippy-Fehler in 9 Crates**, **2 532 Panic-Stellen** im Nicht-Test-Code, **3 Build-Brüche** (`experimental-diskann` in `vector`/`db`, `ann_benchmarks.rs:160` Harness-Build-Bruch → 6 Harnesses `SKIPPED`), **7 kaputte Fuzz-Manifeste** (`workspace.lints`), **4 rote MCP-Stdio-Tests** (`BrokenPipe`), **Runner-Parser-Bug** (`contextra_bench_all.py` meldet `0 Tests, 0 rot` trotz realer Testfehler) und `bench_micro.py` meldet `PASS` bei `INVALID` (103,2 °C, 21 873 Swap-Seiten).

### 0.3 Widerlegte Fehlannahmen aus älteren Reports

| Frühere Behauptung | Tatsächlicher Befund (verifiziert) | Beleg |
| --- | --- | --- |
| „`contextra-store` ist 19,6×/29,7× langsamer als `redb` wegen 100-µs-Timer.“ | **Widerlegt:** War ein `tmpfs`-Artefakt (ungültig nach D-03). Auf NVMe-`ext4` liegt der Store in `bench-20261202` bei **0,97×** (`sequential_write`), **0,93×** (`random_read`) und **1,83×** (`mixed_workload`). `LsmConfig::default()` setzt `wal_flusher_window_micros: Some(0)`. | `evidence/2026-12-01-store-commit-durchsatz/README.md`, `bench-20261202/bench_results.csv` |
| „Kein `fsync` im `AlwaysSync`-Pfad (P0-Durability-Defekt).“ | **Widerlegt:** War ein µs/ms-Einheitenfehler in der Rust-Probe plus deutsches `strace`-Dezimalkomma. | `bench-20261201/.../044_fsync_syscall_check.log` (428 `fsync`s, `rc=0`) |
| „`euclidean_f32` vs. `_bytes` hat eine 2,5–3,5×-Lücke.“ | **Widerlegt:** Beide liegen bei **1,03×–1,05×** (57–63 ns); die ~2,7×-Differenz besteht nur zwischen `own_simd` und `scalar_autovec`. | `evidence/2026-12-01-wp14-distance-validation/README.md` |
| „Alle 29 H-D-Rotfälle vom 30.11. gelten auf `main`.“ | **Überholt:** H-D lief auf Feature-Branch `12756df` als `root` ohne WP-1/WP-S6a/WP-2B. Auf `b792f7f32` verbleiben im Release-Stress **19 FAIL + 6 TIMEOUT** (Lauf 1) bzw. OOM bei 4,5 GiB (Lauf 2). | `evidence/2026-11-30-hd-store-nextest/` vs. `bench-20261202/logs/044_stress__store.log` |
| „351/369 `unsafe`-Blöcke inkl. `store=1`, alle erhalten Miri/ASan.“ | **Scanner-/Runner-Fehler:** `store` erzwingt `#![forbid(unsafe_code)]`; Miri/ASan zeigten am 02.12. erstmals reale Ergebnisse (und konkrete Lücken in `store`/`sys`). | `bench-20261202/logs/036_unsafe_inventar.log`, `summary.md` |

---

## 1. Chronologie, Delta & Abdeckungsmatrix aller ausgewerteten Läufe

### 1.1 Chronologie aller Evidenz-Läufe (28.11. → 02.12.2026)

| Lauf / Artefakt | Commit | Ergebnis | Kernbefund & Validität |
| --- | --- | --- | --- |
| `evidence/audit-20261128T031011Z-ff2c2a41c/` | `ff2c2a41c` | 1 PASS, 149 PENDING (0,0 min) | Abbruch direkt nach `toolchain_preflight`; dirty Worktree. |
| `evidence/bench-20261128T032417Z-ff2c2a41c/` | `ff2c2a41c` | 66 PASS, 8 FAIL, 1 TIMEOUT, 12 PENDING (791,9 min) | **UNGÜLTIG:** `/tmp` auf `tmpfs` (`sys_bench` `StorageFull`, 212-ns-`fsync`-Artefakt), 12 GiB Swap, Load 3,55, `harness_scale__100000` SIGKILL (`rc=-9`), `competitive_kv` Timeout (> 10 800 s). |
| `evidence/bench-20261129T200542Z-bca05eadf/` | `bca05eadf` | 39 PASS, 7 FAIL, 106 PENDING (39,6 min) | Abbruch am `messumgebung`-Gate (525 MiB Swap). 513 Clippy-Fehler, `filtered_search_selectivity_bench` (`E0277`), `.wal_integrity_key` im Git-Index. |
| `evidence/2026-11-30-baseline-store/` | `120e873` | Baseline H-A..H-E | H-A Self-Deadlock (`truncate_lock`), H-B Statics-Interferenz, H-C `commit_mutex` über I/O bestätigt. |
| `evidence/2026-11-30-hd-store-nextest/` | `12756df` | 555 PASS, 29 FAIL, 13 SKIPPED (492 s) | 141 Store-Binaries als `root`; `crash_kill_durability` 7/12× rot, `chaos_task_massacre`, `fsync_timeout`, Manifest/SSTable-Rotfälle. |
| `benchmarks/results/local_llm_contextra_bench.*` | `ae531a7ba` | Lokal Vulkan GPU | Hybrid-RRF schlechter als HNSW-Vektor allein; Szenario A −25 pp R@1; Thermik 91,4 °C (10 Pausen). |
| `target/vector-baseline/` & `target/vector-recall/` | – | Teil-Baseline | `clippy-default` 239+27 Fehler, `clippy-exp` 325+43 Fehler; `docid_128_hnsw` kompiliert nicht ohne `--features docid-128`; `partial_rebuild` Recall fällt auf 0,436 (50 % gelöscht). |
| `evidence/bench-20261201T030735Z-868a64362/` | `868a64362` | 42 PASS, 7 FAIL, 103 ABGEBROCHEN (432,7 min) | 32/32 Benches gebaut, 0 ausgeführt (939 MiB Swap); `stress__mvcc` & `stress__simd` grün; `stress__store` 3600s-Timeout; `stress__vector` `E0308`; `stress__graph` 3 FAIL; `fmt`/`clippy`/`deny`/`audit` rot; 48 Deep-Checks abgebrochen. |
| `evidence/2026-12-01-store-commit-durchsatz/` | `868a64362` + PR #6118 | Focused `ext4` | 1,00 `fsync`/Commit, 25,6 Commits/`fsync` (32 Writer), `redb` 1,26×/1,68×/0,81×/3,15×, DHAT 45,7 Blöcke/Commit & 1 089,8 Blöcke/500er-Scan, 17+1 rote Tests. |
| `evidence/2026-12-01-wp14-distance-validation/` | `868a64362` + PR #6119 | Focused SIMD/Vec | `vector_trusted` 0,89×–0,97×, `vector_public` 1,44×–1,59×, `f32` vs `_bytes` 1,03×–1,05×; 2 rote Mmap-Binaries. |
| `evidence/2026-12-01-wp14b-contention-baseline/` | `868a64362` + PR #6120 | Focused Contention | 2 vCPU (12 Threads): p99-Ratio 1,00/0,93/0,97 (Scheduler-dominiert, nicht aussagekräftig für ≥ 8 Kerne). |
| `target/evidence/verify-audit/` | `a4dfa1e79` | 6 PASS, 4 FAIL (2,59 min) | `fmt`, `deny` (`db.lock` read-only), `audit` (Lock-Fehler), `clippy__rank` (4 Fehler) rot; `fsync_syscall_check` grün (483 Syncs, 4880 µs). |
| `target/evidence/verify-micro/` | `a4dfa1e79` | 1 PASS (`INVALID`), 4,13 min | `bench__rank__rank_bench`: **21 873 Swap-Seiten**, **103,2 °C Thermik**, 9/15 Benches `NICHT BELASTBAR` (CV bis 122,5 %), trotzdem `PASS` gemeldet. |
| `target/evidence/verify-overnight/` | `a4dfa1e79` | 1 PASS (`preflight`), 0,05 min | Brach nach 2,7 s `preflight` ab (88,6 °C, 19,47 GiB frei); `REPORT.md` verweist auf nicht existente Unterberichte. |
| `evidence/audit-20261202T{011258,072829,072840}Z-b792f7f32/` | `b792f7f32` (dirty) | je 1 PASS, 154 PENDING (0,0 min) | Alle 3 Audit-Läufe brachen unmittelbar nach `toolchain_preflight` ab. |
| **`evidence/bench-20261202T011303Z-b792f7f32/`** | **`b792f7f32` (dirty)** | **101 PASS, 31 FAIL, 1 TIMEOUT, 2 PARTIAL, 8 SKIPPED, 4 INFO (372,3 min)** | **Erster kompletter Lauf inkl. 28/31 Criterion-Benches & Deep-Checks.** `fmt`/`deny`/`audit` PASS; 11/20 Clippy PASS; 12/20 Stress PASS; Miri/ASan/TSan/Loom/Fuzz erstmals ausgeführt, aber **31 FAIL + 1 TIMEOUT + 6 Harness SKIPPED**; `reproduzierbar: NEIN` (worktree.patch, 1238 MiB Swap, 45/248 Benches nicht belastbar). |

### 1.2 Delta der Voll-Läufe (`868a64362` am 01.12. → `b792f7f32`+Worktree am 02.12.)

| Schrittgruppe | `868a64362` (01.12.) | `b792f7f32` + Worktree (02.12.) | Bewertung |
| --- | --- | --- | --- |
| **Static (`fmt`, `deny`, `audit`)** | 3× FAIL | **3× PASS** | Bereinigt durch R0.2-Worktree (`durable-fs`/`crypto`-Rückbau). |
| **`clippy`** | Abbruch in Ring 0 (`crypto`=34, `testkit`=5) | **11/20 Crates PASS**, 9 Crates FAIL (**488 Fehler**) | `crypto`, `testkit`, `rank`, `vector` jetzt grün; `store`/`graph`/`text`/`engine` nun sichtbar. |
| **Criterion Benches** | 32 gebaut, **0 ausgeführt** | **28 PASS, 2 PARTIAL, 1 FAIL, 3 INFO** (248 Benches) | `sequential_write` 0,97× & `random_read` 0,93× `redb`; 45/248 CV > 30 % bzw. Einzellauf. |
| **Stress-Suite (20 Crates)** | 2 PASS (`mvcc`, `simd`), Store Timeout | **12 PASS, 8 FAIL** (davon `store` OOM in Lauf 2, `vector` Compile-Bruch) | Runner meldet fälschlich `0 Tests, 0 rot`, Logs zeigen konkrete FAILs in 7+1 Crates. |
| **Harnesses (7 Schritte)** | 0 ausgeführt (`ABGEBROCHEN`) | **1 FAIL (`harness_build`), 6 SKIPPED** | `ann_benchmarks.rs:160:30` `E0308` blockiert alle 6 Harness-Messungen. |
| **Deep-Checks (Loom/Miri/ASan/TSan/Fuzz)** | 48× `ABGEBROCHEN` | **23 PASS, 21 FAIL, 1 TIMEOUT, 2 SKIPPED** | Erstmals gelaufen: `simd`/`arch-tests`/`mvcc`/`sync`/12× Fuzz grün; Rest rot/broken. |

### 1.3 Abdeckungsmatrix aus `bench-20261202T011303Z-b792f7f32` (schlechtester Status je Crate)

| Crate | `stress` | `loom` | `miri` | `asan` | `tsan` | `fuzz` |
| --- | --- | --- | --- | --- | --- | --- |
| `arch-tests` | **PASS** | – | **PASS** (5×2) | **PASS** (8) | – | – |
| `bench` | **PASS** | – | – | – | – | – |
| `checkpoint` | **PASS** | – | – | – | – | – |
| `contextra` | **FAIL** (1/41) | – | – | – | – | – |
| `crypto` | **PASS** | SKIPPED | – | – | – | **FAIL** (Manifest) |
| `db` | **FAIL** (14+1 / 13+1) | – | – | – | – | **PASS** (1 target) |
| `engine` | **FAIL** (1/245) | **FAIL** (`E0658`) | – | – | **FAIL** (1/245) | – |
| `graph` | **FAIL** (3/358 + 1 TO) | SKIPPED | – | – | **TIMEOUT** (20m, 2 FAIL) | **PASS** (1 target) |
| `mcp` | **FAIL** (4/142) | – | – | – | – | **FAIL** (2× Manifest) |
| `mvcc` | **PASS** | **FAIL** (`E0432`) | – | – | **PASS** (129) | – |
| `ports` | **PASS** | – | – | – | – | – |
| `rank` | **PASS** | – | – | – | – | – |
| `simd` | **PASS** | – | **PASS** (18×2) | **PASS** (101) | – | – |
| `store` | **FAIL** (19+6 / OOM) | **FAIL** (`E0658`) | **FAIL** (`fsync`) | **FAIL** (`E0599`) | **FAIL** (`E0599`) | **PASS** (10/10 targets) |
| `sync` | **PASS** | **PASS** (1) | – | – | – | – |
| `sys` | **PASS** | – | **FAIL** (`fsync`) | **PASS** (29) | – | – |
| `testkit` | **FAIL** (1/113) | **FAIL** (ATTRAPPE) | – | – | – | – |
| `text` | **PASS** | – | – | – | – | **FAIL** (2× Manifest) |
| `types` | **PASS** | – | – | – | – | – |
| `vector` | **FAIL** (`E0308`) | **FAIL** (`E0308`) | – | – | **FAIL** (`E0308`) | **FAIL** (2× Manifest) |

---

## 2. Vollständiges Fehlerinventar (Schwachstellen, Bugs, Inkonsistenzen, Blinde Flecken, Dead Code)

### 2.1 Build-, Feature-, Manifest- & Compile-Blocker (`B-01` … `B-07`)

| ID | Schwere | Befund & technische Ursache | Evidenz / Ort |
| --- | --- | --- | --- |
| **B-01** | **P0** | **`contextra-vector` Build-Bruch (`experimental-diskann`):** `self.inner.tombstones.read().len()` liefert `usize`, wird aber an `crate::casting::u64_to_usize(val: u64)` übergeben → `error[E0308]: mismatched types`. Im Fallback ohne `--features experimental-diskann` scheitert `diskann_corruption_fallback_test` an `requires the features: experimental-diskann`. Bricht **`stress__vector`**, **`loom__vector`** und **`san__tsan__vector`**. | `crates/contextra-vector/src/diskann/vector_index_impl.rs:184`, `bench-20261202/logs/{045,108,126}_*.log` |
| **B-02** | **P0** | **`contextra-bench` Harness-Build-Bruch:** `harness_build` scheitert mit `error[E0308]: mismatched types` (`expected contextra_vector::DistanceMetric, found contextra_types::DistanceMetric`). Blockiert alle **6 Harness-Messungen** (`harness_cli_probe`, `harness_synthetisch`, `harness_ann_synthetisch`, `harness_scale__{2000,10000,25000}` = `SKIPPED`). | `benchmarks/contextra-bench/src/ann_benchmarks.rs:160:30`, `bench-20261202/logs/094_harness_build.log` |
| **B-03** | **P0** | **`contextra-db` Test-Build-Bruch (`experimental-diskann`):** `diskann_collection_fallback.rs` scheitert mit **2× `error[E0308]`** (`contextra_db::DistanceMetric` vs. `contextra_vector::DistanceMetric` an `:33`, `&Vec<contextra_db::DocId>` vs. `&[contextra_vector::DocId]` an `:42`). | `crates/contextra-db/tests/diskann_collection_fallback.rs:33,42`, `bench-20261202/logs/049_stress__db.log:61-96` |
| **B-04** | **P0** | **7 Fuzz-Targets scheitern am Manifest-Parser:** `crates/{crypto,mcp,text,vector}/fuzz/Cargo.toml` nutzen `[lints] workspace = true`, ohne dass der eigenständige Fuzz-Workspace `[workspace.lints]` definiert (`error: failed to parse manifest ... workspace.lints was not defined`). Bricht `wal_hmac_chain_verify_fuzz`, `fuzz_jsonrpc_parsing`, `fuzz_prompt_injection_guard`, `fuzz_bm25_tokenize`, `fuzz_tokenizer_smoke`, `fuzz_hnsw_persistence`, `hnsw_insert_search`. | `crates/{crypto,mcp,text,vector}/fuzz/Cargo.toml`, `bench-20261202/logs/{128,131,132,143,144,145,146}_*.log` |
| **B-05** | **P0** | **`contextra-store` ASan & TSan Compile-Bruch:** `san__asan__store` und `san__tsan__store` brechen mit `error[E0599]: no associated function or constant named legacy_integrity_key_for_test` bzw. `no method named allow_legacy_fallback_for_test found for struct Wal` ab (aufgerufen ohne `--features legacy-wal-key,test-hooks`). | `bench-20261202/logs/{118_san__asan__store,125_san__tsan__store}.log` |
| **B-06** | **P0** | **Loom-Compile-Brüche, Attrappe & Lücken:**<br>• `loom__engine` & `loom__store`: **`contextra-mvcc` kompiliert mit `--cfg loom` nicht** (`11 errors`: `E0658` `&contextra_sync::Arc<SnapshotRegistry>` als `self` ohne `arbitrary_self_types` + 2× `E0308`).<br>• `loom__mvcc`: `tokio` scheitert unter `--cfg loom` (`E0432: unresolved import crate::sync::AtomicWaker`).<br>• `loom__testkit`: **ATTRAPPE** — 8 Loom-Tests sind grün, importieren aber keinen Produktionscode (`contextra_testkit`).<br>• `loom__crypto` & `loom__graph`: **SKIPPED** (keine Loom-Modelle vorhanden). | `bench-20261202/logs/{101..108}_loom__*.log`, `summary.md:40-44,69-70` |
| **B-07** | **P1** | **Feature-Gating `docid_128_hnsw` & verwaiste Crates:** `docid_128_hnsw.rs` kompiliert nicht ohne `--features docid-128` (`required-features` fehlt). Zudem sind `contextra-ingest` (~21k–30k LOC, 12 fehlende Parser-Deps), `contextra-infer-ollama` (fehlende `futures-util`-Dep) und `contextra-infer-onnx` (`ort` mit `download-binaries` statt `load-dynamic`) nicht in `Cargo.toml` (`members`) / `capabilities.toml` integriert. | `target/vector-baseline/test-default.log`, `Cargo.toml`, `capabilities.toml`, `docs/SPEC.md` §3.1–§3.2 |

### 2.2 Store-, Durability-, Sanitizer- & Concurrency-Defekte (`D-01` … `D-09`)

| ID | Schwere | Befund & Ursache | Evidenz / Ort |
| --- | --- | --- | --- |
| **D-01** | **P0** | **`stress__store` (Lauf 1: 19 FAIL + 6 TIMEOUT / 599 Tests; Lauf 2: OOM bei 4,5 GiB RSS):**<br>1. **Lauf 2 OOM-Ursache:** `differential_redb_under_memory_pressure_large_values` panickt an `Datenverzeichnis bereits in Benutzung` (DirLock-Kollision in Proptest) und dumpt danach den mehr-MB großen `Vec<u8>`-Input (`17 691 300` Logzeilen) bis zum **4,5-GiB-RSS-Kill**.<br>2. **19 FAILs in Lauf 1:** `test_system_pressure_wal_queue_backpressure_transition`, `test_blocking_util_increases_under_pool_load`, `test_commit_cancel_safety_future_dropped_leaves_chain_or_state_corrupt`, `compaction_output_names_survive_restart`, `test_orphan_transaction_isolation_and_no_leak_on_reuse`, `test_follower_timeout_chain_integrity`, `test_group_commit_latency_benchmark_zero_wait`, `test_sleeping_observer_does_not_delay_commits`, `test_temp_file_naming_collision_retry`, `test_out_of_order_append_hmac_chain_ordering`, `test_observer_fail_open_timeout_and_latency_unaffected`, `proof_concurrent_flush_and_truncate_no_panic`, `test_group_commit_fault_injection_all_participants_fail`, `test_group_commit_mid_batch_fsync_failure_atomicity`, `test_group_commit_follower_timeout_and_queue_recovery`, `test_group_commit_follower_timeout_preserves_other_followers`, `test_concurrent_commit_during_wal_rollback_preserves_hmac_chain`, `test_chaos_dropped_write_error_propagation_and_recovery`, `test_chaos_power_cut_sigkill_recovery`.<br>3. **6 TIMEOUTs (180 s) in Lauf 1:** `test_compaction_stress_and_gc`, `prop_model_based_mvcc_flush_simulation`, `test_sstable_bitflip_all_byte_positions`, `test_sstable_truncation_all_byte_positions`, `prop_model_based_lsm_simulation`, `differential_lsm_vs_redb`.<br>4. **Vorbestehende Code-/Guard-Rotfälle (PR #6118):** `memtable::shard_for` Monotonie-Bug (`t:...` → Shard 7, `__meta:0001` → Shard 2); `io_seam.rs` zählt **24** statt max. **20** direkte FS-Aufrufe (`INV-IO1`); `test_no_encryption_or_legacy_features`; `test_no_test_hooks_in_release_api`; kaputte Replay-/Throughput-Fixtures (`test_recovery_fd_exhaustion_regression`, `test_wal_recovery_linear_throughput_no_runtime_stall`); FD-Leak `23 -> 11` (`test_file_descriptor_leak_on_repeated_open_close`); Root-`chmod`-Umgehung. | `bench-20261202/logs/044_stress__store.log:1363-1389,6005-6035`, `evidence/2026-12-01-store-commit-durchsatz/README.md` |
| **D-02** | **P1** | **Normverstoß `commit_tests.rs:391` & Cancel-Safety:** Test heißt `test_group_commit_leader_releases_commit_mutex_during_disk_io` und kommentiert `try_lock() MUST succeed`, asserted aber `try_lock_res.is_err()` (Verstoß gegen `AGENTS.md` Regel 9). Zudem nutzt `LeaderCancelGuard::drop` (`write.rs:768-780`) `tokio::sync::Mutex::try_lock()` auf `pending_commit_queue`, was bei Contention still scheitern kann; `D-26` wartet auf Zweitfreigabe (`CommitOrderGate` + `ssi.forget_range`). | `crates/contextra-store/src/lsm/tests/commit_tests.rs:391-440`, `write.rs:768-780`, `docs/ENTSCHEIDUNGEN.md` `D-26` |
| **D-03** | **P1** | **`wal/flusher.rs` Hygiene & Poison-Drain:** `has_more_in_flight` liefert bei `guards_len == 0` pauschal `true` (`:396-400`); `rx.try_recv()`-Drain ist dupliziert (`:368-388`, `:421-441`); beim Poison-Drain werden Nicht-`Append`-Befehle (`Truncate`, `Scan`, `Rewrite`) verworfen statt erhalten. | `crates/contextra-store/src/wal/flusher.rs:348-446` |
| **D-04** | **P1** | **Typsicherheit bei Poison-Fehlern:** `wal/flusher.rs` serialisiert `PoisonCause` in `ContextraError::Storage(String)` — Aufrufer können `Poisoned` nicht typsicher von `DurabilityOutcomeUnknown` unterscheiden. | `crates/contextra-store/src/wal/flusher.rs`, `crates/contextra-types/src/error.rs` |
| **D-05** | **P1** | **Range-Scan- & Commit-Allokationen (`3,83×` `redb` in `bench-20261202`):** `range_scan/contextra_store_range_scan` liegt am 02.12. bei `189,3 µs` vs. `redb` `49,4 µs` (**3,83×**). DHAT misst `242 623 B` / `1 089,8` Blöcke pro 500er-Scan (`read.rs:347`), davon `1 000` Blöcke durch doppeltes `to_vec()` wegen `StorageEngine::scan -> Vec<(Vec<u8>, Vec<u8>)>` (`contextra-ports/src/storage.rs:242`). `BoxFuture` kostet `2 232 B`/Commit; `write.rs:947` klont `all_wal_entries` auch bei 0 Observern. | `bench-20261202/bench_results.csv`, `evidence/2026-12-01-store-commit-durchsatz/README.md`, `crates/contextra-ports/src/storage.rs:242-257` |
| **D-06** | **P2** | **WAL-Integritätsschlüssel-Härtung (WP-5) & `MFW4`:** `.wal_integrity_key` ohne erzwungene `0600`-Rechte, nicht durchgehend `Zeroizing<[u8; 32]>`, `KeyManager` noch nicht alleiniger Standard; unverschlüsseltes `WAL_V4_HEADER` (`MFW4`, CRC-32 IEEE) spart 64 B/Eintrag gegenüber `MFW3`. | `docs/SPEC.md` §6.2, `docs/ENTSCHEIDUNGEN.md` `D-31` |
| **D-07** | **P1** | **`contextra-sys` `DirLock` & `sync_dir`:** `DirLock` löscht Lock-File beim Drop (Race-Condition-Risiko) bzw. Duplikate außerhalb `contextra-sys`; `persistence/atomic.rs:40` verschluckt `sync_dir`-Fehler (`let _ = dir.sync_all()`). `DirSyncUnavailable` fehlt in `ContextraError`. | `docs/ENTSCHEIDUNGEN.md` `D-10`, `D-12`, `D-27` |
| **D-08** | **P1** | **`contextra-checkpoint` Hardlink-Cloner:** `HardlinkCloneResult::wal_tail_offset` ist immer `None` (`hardlink_cloner.rs:138`), klont ggf. `.tmp`-Dateien, fehlendes `sync_all`/`sync_dir`, toter `#[cfg(feature = "mvcc")]`-Block (`:50-55`), kein verbindlicher Index-Rebuild-Restore-Vertrag. | `crates/contextra-checkpoint/src/hardlink_cloner.rs:50-55,132-138,223` |
| **D-09** | **P1** | **Miri-`fsync`-Blocker in `contextra-sys` & `contextra-store`:** `miri__sys__{sb,tb}` scheitert an `durability::tests::test_durable_flush_dir` (`unsupported operation: fsync is only supported on file-backed file descriptors`), `miri__store__{sb,tb}` an `compaction::tests::advanced::test_chain_linkage_tier_grouping` (selber `fsync`-Fehler). Dadurch bleiben alle nachfolgenden Tests in `sys`/`store` ohne Miri-Prüfung. | `bench-20261202/logs/{116,117,119,120}_miri__*.log` |

### 2.3 RAG-Speicherkerne, Retrieval-Qualität, Tests & Performance (`P-01` … `P-11`)

| ID | Bereich | Schwere | Befund & Ursache | Evidenz / Ort |
| --- | --- | --- | --- | --- |
| **P-01** | `rank` / `engine` | **P0 (P1-Ziel)** | **Hybrid-RRF schlechter als HNSW allein & Kontext-Präfix-Regression:**<br>• `nomic-embed-text:latest` (768d): HNSW R@1 **87,5 %** / MRR **0,938** vs. Hybrid-RRF **81,2 %** / **0,906**.<br>• `qwen3-embedding:0.6b` (1024d): HNSW R@1 **100,0 %** / MRR **1,000** vs. Hybrid-RRF **87,5 %** / **0,938**.<br>• Ursache: Ungewichtetes RRF (`1:1`) lässt schwache BM25-Treffer exakte semantische Rang-1-Treffer verdrängen (`SPEC` §7.2 fordert `w_vec=1.0, w_text=0.65, w_graph=0.35`).<br>• Szenario A (`contextra-fast`): LLM-Kontext-Präfix senkt R@1 von **100,0 % → 75,0 %** (−25,0 pp) bei **63 857 ms** für 4 Chunks. | `benchmarks/results/local_llm_contextra_bench.md` §2–§3 |
| **P-02** | `vector` | **P1** | **Recall-Abfall bei `partial_rebuild` bestätigt:** In `bench-20261202` fällt `Partial_Rebuild_Recall_Regression_Curve` (`n=10000, dim=128`) von `0,604` (0 % gelöscht) über `0,588` (10 %) und `0,498` (30 %) auf **`0,436`** (50 %) — deutlich schlechter als `HNSW_Delete_Search` ohne Rebuild (`0,596 → 0,522`). | `bench-20261202/criterion/bench__vector__*/run1/recall_*.json` |
| **P-03** | `graph` | **P0** | **Quadratischer Deep-Clone (`O(E·(N+E))`), 3 Stress-FAILs & TSan-Timeout/Races:**<br>• `InnerWriteGuard::drop` klont bei `changed == true` das komplette `GraphInner`: `hyperedge_2ary_insert` steigt von `233,7 ms` (`n=1k, e=3k`) auf **`7,73 s`** (`n=5k, e=15k`, **33,1×** bei 5× Kanten); `binary_edge_insert` steigt von `6,62 ms` (`1k/3k`) auf `48,9 ms` (`5k/15k`, **7,39×**) und `236,0 ms` (`20k/60k`, **35,6×**). `binary_edge_regression` bricht als `PARTIAL` (>1800s) ab.<br>• `stress__graph` (358 Tests): **3 FAIL + 1 TIMEOUT**: 2× `debug_assert!` im Release-Build (`test_sentinel_txid_zero_debug_assert_panics`, `test_wallclock_txid_debug_assert_panics`) und 1× harte Wanduhr-Assertion (`context_tests.rs:780`).<br>• `san__tsan__graph`: **20-min-TIMEOUT** + 2 FAIL (`cascade::tests::test_cascade_invalidate_hyperedges_high_fanout` an `cascade.rs:754`, `test_hub_node_1m_neighbors_bfs_capped` an `graph_index_tests.rs:492`). | `crates/contextra-graph/src/csr/inner/mod.rs:176-181`, `bench-20261202/bench_results.csv`, `logs/047_stress__graph.log`, `logs/123_san__tsan__graph.log` |
| **P-04** | `graph` | **P1** | **Letzte 3 Produktions-`.expect()`:** In `crates/contextra-graph/src/csr/inner/cow.rs:176,183,283` stehen 3 `.expect()` im Produktionspfad (auch von `clippy` als `used expect() on an Option value` gemeldet; verletzt P5). | `bench-20261202/logs/039_clippy.log`, `docs/SPEC.md` §1 (P5) |
| **P-05** | `vector` | **P1** | **2 vorbestehend rote Mmap-Tests:** `mmap_malformed_data_test::test_mmap_connection_len_overflow_returns_err` (`Format(DocIdWidth)`) und `mmap_neighbor_validation::corrupt_neighbor_id_is_skipped` (`Corrupt { section: Trailer, kind: Checksum }`). | `evidence/2026-12-01-wp14-distance-validation/README.md:98-103`, `target/vector-baseline/test-exp-docid128.log` |
| **P-06** | `vector` / `simd` | **P1** | **Untrusted Distance weiterhin `1,68×–2,14×` & ungetestete Targets:** In `bench-20261202` liegt `vector_public` (`compute_distance`) vs. `simd_auto` bei **1,83× / 2,14× / 2,10×** (1536d) bzw. **1,68× / 2,03× / 2,02×** (768d) — Ziel `≤ 1,2×` verfehlt wegen separatem `all_finite`-Pass (muss in Distanz-Loops fusioniert werden). Legacy-`u8`-Wrapper fallen bei ungleichen Längen still auf `zip`-Abschneiden zurück; `KernelTable` noch `pub` (`dispatch.rs:97`); `all_finite_neon` unkompiliert; AVX-512-VNNI ungetestet; `WP-14B` Contention-Baseline auf 2 vCPU unverwertbar (≥ 8 Kerne nötig). | `bench-20261202/bench_results.csv`, `evidence/2026-12-01-wp14-distance-validation/README.md`, `wp14b-contention-baseline/README.md` |
| **P-07** | `text` | **P1** | **Analyzer-Semantikbug, `'0'`-Prefix-Bug & Posting-Skalierung:** (1) `compound_splitter.rs:234` prüft `min_component_len` nur auf Gesamtlänge, nicht je Teilkomponente; 0 `#[test]` / keine 500-Komposita-Golden-Tests; `text_bench.rs:50-67` misst EN-Pipeline auf DE-Text. (2) `wand.rs` scannt Tombstones pro Query (`take_while(\|&b\| b != b'0')`-Bug) und klont das Set. (3) `upsert_document` schreibt ganze Posting-Listen statt $O(1)$-Delta-Buffer; `resident_index.clear()` bei Rollback; `posting_list.rs:219` `as u64`-Truncation unter `docid-128`. | `docs/SPEC.md` §7.4, `crates/contextra-text/src/morphology/compound_splitter.rs:232-236` |
| **P-08** | `engine` / `contextra` / `db` | **P0** | **Engine-/Facade-/DB-Rotfälle & Hot-Path-Schulden:**<br>• `stress__engine` & `san__tsan__engine` (1/245 FAIL): `tenant_index_persistence_reload::test_tenant_drop_collection_invalidates_cache_and_clears_data` rot (übrige 244 Tests TSan-sauber).<br>• `stress__contextra` (1/41 FAIL): `deletion_e2e::test_tdel_1_canary_bytes_erased_after_erase_purged` läuft in beiden Durchgängen ins 60-s-Timeout (`Elapsed(())`).<br>• `stress__db` (**14 FAIL + 1 TIMEOUT** in Lauf 1 / **13 FAIL + 1 TIMEOUT** in Lauf 2 aus 156 Tests): `test_drop_removes_all_data`, `test_insert_backpressure_when_pressure_critical` (Lauf 1), `test_open_dimension_mismatch_fails`, `test_hybrid_search_with_pathrag_strategy`, `test_vector_deleted_process_killed_before_document_tombstone`, `test_drop_collection_frees_storage`, `test_drop_collection_removes_all_data`, `supersedes_cascading_tombstone_test` (3×: `ignores_superseded_edges`, `retained_after_db_reopen`, `triggers_edge_tombstone`), `truncation_filter_recall_test` (3×: `hybrid_search_with_query_recall_10k_selective`, `search_with_filter_expr_recall_10k_selective`, `unselective_filter_performance_regression`), `test_txid_boundary_hardening` und `TIMEOUT` (`180 s`) in `prop_e2e_search_bounded_by_k`.<br>• Hot-Path-/Architektur-Schulden: `AUTO_EXTRACTION_REGISTRY` (`LazyLock` Memory-Leak + Pointer-Reuse); `relate.rs` (fehlender Rollback, `dummy_doc_id`, `as u32`); `query.rs` (`search_filtered_at` deprecated, `u64::MAX` in `supersedes`, fehlender `PinGuard`, fehlender `FilterIndex`, doppelte Post-RRF-Filterung); `builder_exec.rs:111`; `TenantId::DEFAULT` nicht kanonisch `TenantId(1)`; `test_tdel_3` (`BLOCKED`); `NoopLlmGenerator` still `Ok("[]")`. | `bench-20261202/logs/{049_stress__db,050_stress__engine,054_stress__contextra,122_san__tsan__engine}.log`, `docs/SPEC.md` §7.1–§7.2 |
| **P-09** | `mcp` | **P1** | **4 rote Stdio-Stress-Tests & fehlende Tool-Verdrahtung:**<br>• `stress__mcp` (4/142 FAIL in beiden Läufen): `test_e2e_stdio_demo_flow` (`EOF while parsing a value`), `test_max_rpc_bytes_overflow_and_line_draining_stdio` (`Broken pipe` an `mcp_test.rs:1101`), `test_slowloris_stdio_attack_simulation` (`Broken pipe` an `:1178`), `test_stdio_transport_stability` (`response line present` an `:932`).<br>• Funktionale Lücken: `contextra_upsert` ruft nicht `col.upsert()`, `contextra_explain` ohne echten `ProvenanceRecord`, `plugin_registry` immer `None`, `ollama`/`onnx` nicht angebunden, `TenantId`-Inkonsistenz. | `bench-20261202/logs/056_stress__mcp.log`, `docs/SPEC.md` §7.6 |
| **P-10** | `testkit` | **P1** | **`invariant_coverage`-Test rot:** `stress__testkit` (1/113 FAIL in beiden Läufen) scheitert an `every_invariant_test_id_exists_or_is_pending` (`invariant_coverage.rs:121`). | `bench-20261202/logs/060_stress__testkit.log` |
| **P-11** | `bench` / `types` | **P2** | **Bench-Lücken & Timeouts:** `competitive_kv` bricht nach `1800,2 s` als `PARTIAL` ab (`1M seq write`: `11,72 s` vs. `redb` `7,77 s` = **1,51×**; `100k rand read`: `178,3 ms` vs. `119,1 ms` = **1,50×**); `bench__types__types_bench` ist **FAIL** (nur Stub `let _ = black_box(42);` ohne `c.bench_function`, daher keine Criterion-`estimates.json`); `run_scenario_b` (`benchmarks/contextra-bench/src/main.rs:712-720`) gibt unbedingt `CapabilityUnsupported` zurück. | `bench-20261202/logs/{063,081}_*.log`, `crates/contextra-types/benches/types_bench.rs:1-8`, `bench_results.csv` |

### 2.4 Statische Gates, `unsafe` & Panic-Oberfläche (`G-01` … `G-04`)

| ID | Schwere | Befund & Ursache | Evidenz / Ort |
| --- | --- | --- | --- |
| **G-01** | **P0** | **`clippy` rot in 9/20 Crates (488 Fehler):** Nachdem `fmt`, `deny`, `audit` sowie 11/20 Crates (inkl. `crypto`, `testkit`, `rank`, `vector`) grün sind, blockieren nun **488 Clippy-Fehler**: `store` (**143**: `indexing/slicing may panic` 66×, `cast_possible_truncation` 15×+, `HashSet`/`HashMap` 14×, deprecated `ScanTarget`/`TenantId::new`), `graph` (**121**: `indexing/slicing may panic` 108×, `expect()` 3×), `text` (**120**: `indexing/slicing may panic` 62×, `HashSet`/`HashMap` 25×, Truncation 17×+, `duplicated attribute`), `engine` (**47**: Truncation, deprecated `search_filtered_at`), `mcp` (**23**: `std::env::var` 10×, `HashMap` 3×, `rand::thread_rng` 2×), `bench` (**22**: `HashMap`/`HashSet` 6×, `indexing`, Casts), `db` (**6**: `Instant::now` 3×, `HashSet`, Cast), `contextra` (**4**: `doc_list_item_without_indentation`), `mvcc` (**2**: `indexing may panic` in `integration`). | `bench-20261202/clippy_by_crate.csv`, `logs/039_clippy.log` |
| **G-02** | **P1** | **Panic-Oberfläche (2 532 Stellen im Nicht-Test-Code):** `store=1256` (489 `unwrap`, 753 `expect`, 14 `panic!`), `graph=587` (556 `unwrap`, 31 `expect`), `engine=445` (428 `unwrap`, 4 `expect`, 11 `panic!`, 2 `unreachable!`), `checkpoint=79` (61/15/3), `vector=79` (19/56/4), `types=68` (59/9), `mcp=10` (`unwrap`), `text=7` (6 `expect`, 1 `panic!`), `mvcc=1` (`unwrap`). Kein `.panic-baseline.json`-Ratchet im CI. | `bench-20261202/logs/037_panic_flaeche.log` |
| **G-03** | **P1** | **`unsafe`-Inventar (369 Stellen) & Safety-Doc-Unterdrückung:** `simd=335`, `sys=18`, `arch-tests=15`, `store=1` (Scanner-False-Positive trotz `#![forbid(unsafe_code)]` in `contextra-store`). `contextra-simd/src/lib.rs:28-29` unterdrückt `#![allow(clippy::missing_safety_doc, unused_unsafe)]`. | `bench-20261202/logs/036_unsafe_inventar.log`, `docs/SPEC.md` §4 (R-2) |
| **G-04** | **P0** | **Deep-Check-Abdeckungslücken:** Nur `simd`, `arch-tests`, `mvcc` (TSan), `sync` (Loom), `sys` (ASan) und 12 Fuzz-Targets haben grüne Läufe; **21 FAIL + 1 TIMEOUT + 2 SKIPPED** bei Loom/Miri/ASan/TSan/Fuzz (siehe §1.3 & `B-04`..`B-06`, `D-09`, `P-03`, `P-08`). | `bench-20261202/summary.md:72-97` |

### 2.5 Messfehler, Runner-Defekte, Dead Code & Doku-Drift (`M-01` … `M-08`)

| ID | Schwere | Befund & Ursache | Evidenz / Ort |
| --- | --- | --- | --- |
| **M-01** | **P0** | **KRITISCHER Runner-Parser-Bug in `contextra_bench_all.py`:** Die Stress-Tabelle in `summary.md:147-169` meldet für **alle 20 Crates `0 Tests, 0 rot, 0 flaky`** (und nur bei `store` `1 Hang`), obwohl `nextest` hunderte Tests ausgeführt hat und die Rohlogs konkrete FAILs/Timeouts in `store` (19+6), `db` (14+1), `graph` (3+1), `mcp` (4), `engine` (1), `contextra` (1) und `testkit` (1) ausweisen! | `bench-20261202/summary.md:145-169` vs. `logs/{044,047,049,050,054,056,060}_stress__*.log` |
| **M-02** | **P1** | **Messfehler-Verdacht (`SETUP_DOMINIERT` in `LSM_Concurrent_Commits` & `wal_bench.rs`):** In `bench-20261202` skaliert `LSM_Concurrent_Commits/commit_tps_writers/{1,4,16,32}` bei 32× Arbeit nur um Zeitfaktor **1,13** (`5,51 ms → 6,23 ms`, ~88 % Fixanteil Open/Close). In `wal_bench.rs:25-33,74-83` (`D-08`) laufen `TempDir::new`, `KeyManager::try_new` und `Wal::open` in jeder `iter()`-Iteration. | `bench-20261202/summary.md:136-144`, `crates/contextra-store/benches/wal_bench.rs` |
| **M-03** | **P0** | **`bench_micro.py` meldet `PASS` bei `INVALID`-Messung:** `bench__rank__rank_bench` lief mit **21 873 Swap-Pages** und **103,2 °C Thermik-Spitze** (≥ 88 °C); 9/15 Benchmarks sind `NICHT BELASTBAR` (CV bis **122,5 %**), dennoch steht Status `PASS` im Report. | `target/evidence/verify-micro/summary.md:10-30` |
| **M-04** | **P1** | **`bench_overnight.py` & `bench_verify.py` Defekte:** `bench_overnight.py` bricht nach 2,7 s `preflight` ab (88,6 °C), aber `REPORT.md` verweist auf nicht existierende `01_static/summary.md` … `04_stress/summary.md`. `bench_verify.py` scheitert bei `deny`/`audit` am Read-Only-Lock `<HOME>/.cargo/advisory-dbs/db.lock`. | `target/evidence/verify-overnight/REPORT.md`, `target/evidence/verify-audit/summary.md` |
| **M-05** | **P1** | **Messumgebung & Varianz (`bench-20261202`):** **45/248 Benchmarks `NICHT BELASTBAR`** (42 mit CV > 10 %, davon mehrere > 120 % wie `vector_public_euclidean` 125,6 %, `rrf_fuse/8lists_1000docs` 131,8 %, `HNSW_Delete_Search/30pct` 129,4 %, plus 9 Einzelläufe in `competitive_kv` / `binary_edge_regression`). Host lief mit `1238 MiB` Swap, `RLIMIT_MEMLOCK hard=8192 KiB` und dirty Worktree (`worktree.patch`). | `bench-20261202/summary.md:3-24,99-135`, `bench_results.csv` |
| **M-06** | **P1** | **Harness- & Bench-Altlasten:** `harness/synthetic/results.json` enthält statische Fixture-Daten (`2026-09-03`, 5 Queries, Szenario B = 0 Queries); `differential/redb_operation_sequence.rs` enthält ungenutzten `dead_code`. | `evidence/bench-20261128T032417Z-ff2c2a41c/summary.md` |
| **M-07** | **P1** | **Verbleibender Dead-Code-Rückbau (`D-32`–`D-34`, > 38 000 LOC offen):** Während `contextra-durable-fs` und tote `contextra-crypto`-Module im R0.2-Worktree bereits weitgehend entfernt sind, stehen noch aus: `contextra-ingest` (~21–30k LOC, kompiliert nicht), `contextra-db` (2 089 LOC Shim + tote Module), Compliance-/Alt-Purger-Mantel der Löschkette (`ledger`, `FlushPurgeFence`, `*/purge.rs`, `graph/purger.rs`; der schlanke Löschkern bleibt nach `E-34`), `contextra-sys/{vault,mlock}` (603 LOC), `contextra-vector/{diskann,quantize_rabitq}` (~4 725 LOC), tote `graph`- (~4 900 LOC) und `rank`-Module (~2 275 LOC). | `docs/SPEC.md` §3.2, `docs/ENTSCHEIDUNGEN.md` `D-27`–`D-34`, `git status -s` |
| **M-08** | **P2** | **Doku- & Test-Drift:** `invariant_coverage` (`P-10`) verweist auf Testbezeichner/Dokumente, die nicht existieren (`docs/erasure/00–14` sind laut `docs/SPEC.md` §0 gestrichen; Test anpassen, Datei nicht anlegen), `INV-FSYNC-1` fehlt in `docs/SPEC.md`, `CLAUDE.md` nennt veralteten `HEAD` (`d5fa77f`), `target/agent-metrics.jsonl` dokumentiert laufende Refaktoren. | `CLAUDE.md`, `target/agent-metrics.jsonl`, `docs/` |

---

### 2.6 Performance-Blindstellen aus `bench-20261202` (`P-12` … `P-18`, Rev. 7 / Erratum `E-43`)

Ergänzt am 2026-12-02 (Basis `HEAD ffd75a6b0`, statische Code-Lesung + `bench_results.csv`; kein `cargo`-Lauf). Normativ entschieden in `docs/ENTSCHEIDUNGEN.md` §1c (`D-38`…`D-45`); Gates gelten für Referenzhost R1 (Ryzen 5 3500U).

| ID | Bereich | Schwere | Befund & Ursache | Evidenz / Ort | Paket |
| --- | --- | --- | --- | --- | --- |
| **P-12** | `rank` | **P1** | **Fusionskern skaliert schlecht:** `rrf_fuse` nutzt 3× `AHashMap<String,_>`, klont IDs als `String`, hält `Vec<usize>` je Dokument und sortiert alle fusionierten Dokumente: 2×100 = 50,9 µs, 2×10k = 11,46 ms, 8×10k = 22,6 ms. | `crates/contextra-rank/src/fusion/rrf.rs:41-107` | `rank` `WP-RK-05` (`D-39`) |
| **P-13** | `mvcc` | **P1** | **SSI-Validierung `O(Reads × Historie)`:** alle `seq_index`-Buckets je Read, `SequenceLog::changes_since` als Vollscan je Read, alle Commit-Keys je Präfix, Sortier-Allokation je Validierung; 10/100/1000 Reads = 0,45/6,6/97 µs. `with_sequence_log` ohne Produktionsaufrufer. | `crates/contextra-mvcc/src/ssi.rs:613,912,947,982,1041-1044`, `seq_log.rs:463-483` | `mvcc` `WP-06` (`D-40`) |
| **P-14** | `store` | **P2** | **Kryptographischer Hash im Hot Path:** Bloom-Probe/-Insert mit BLAKE3; MemTable-Hashwahl in SPEC §6.1 offen (FNV-1a seriell, `ahash` nicht persistenzstabil). | `crates/contextra-store/src/sstable/bloom.rs:90-91`, `benches/memtable_bench.rs` | `store` `WP-P1` (`D-41`) |
| **P-15** | `store` / `sys` / `ports` | **P1** | **Thread-Hop je Blockread & langsames Öffnen:** `spawn_blocking` + `Vec`-Kopie je ungecachtem Block (9,4 µs vs. 0,74 µs gecacht); Random-Read 100k 1,50× `redb`; `lsm_open_close` 50,5 ms; SST-Build 24,4 MiB/s; Top-k-Hydration in k Einzelaufrufen. | `crates/contextra-store/src/sstable/reader.rs:789-799,881-896` | `store` `WP-P2/P3`, `sys` `WP-04`, `ports` `WP-06` (`D-42`) |
| **P-16** | `vector` | **P0 (P1-Ziel)** | **Suchpfad nicht lesend & Recall falsch gemessen:** Write-Lock auf `TraversalTracker` + `Vec` je Query (Default aktiv), `HashSet` je Query, kein SQ8-Rescoring, gefilterte Suche bei 1 % langsamer (809 µs) als bei 50 % (450 µs); Recall nur auf gleichverteilten Zufallsvektoren mit unnormiertem `DotProduct` (Basis 0,604 bei 0 % Löschung) — das bisherige `0,514`-Gate misst keine Embedding-Qualität. | `crates/contextra-vector/src/hnsw/core_search.rs:79-84,121,173-176`, `src/partial_rebuild.rs:54`, `benches/hnsw_delete_search_bench.rs:29-36,105` | `vector` `WP-06` (`D-43`) |
| **P-17** | `engine` / `mcp` | **P1** | **P1-Pfad ungemessen & sequenziell:** Vektor/Text/Graph nacheinander erwartet, `len().await` je Query, Metadatenfilter vor RRF auf hydrierten Treffern; kein Hybrid-Latenz-Benchmark, kein MCP-Overhead-Budget. | `crates/contextra-engine/src/collection/search/hybrid/query.rs:103,105-124,143,158,171` | `engine` `WP-15`, `mcp` `WP-05` (`D-44`) |
| **P-18** | `checkpoint` | **P2** | **Ungültiger Bench & unerklärte Erzeugungslatenz:** wachsender Zustand (`cp_{counter}`) über Iterationen; 7,8 ms (1 KB) / 195 ms (100 KB) gegen In-Memory-Storage; `restore_checkpoint` 2,3 µs unplausibel. | `crates/contextra-checkpoint/benches/checkpoint_bench.rs:143-165`, `src/store.rs:524-564` | `checkpoint` `WP-11` (`D-38`, `D-45`) |

**Querschnitt (`D-38`, erweitert `M-02`):** Benchmarks mit `SETUP_DOMINIERT`, wachsendem Zustand, Einzelläufen oder ohne `throughput` gelten als `INVALID ⇒ FAIL` (`bench` `WP-B-06`).

## 3. Konsolidierte Implementierungsspezifikation (`R0`–`R4`)

Die Umsetzung erfolgt streng disjunktiv in **genau einem Arbeitspaket pro PR** (`AGENTS.md` Regel 10) nach dem Prinzip **Rot-vor-Grün**, ohne unmigrierte Änderungen an persistierten WAL- (`MFW2`/`MFW3`), SSTable- oder Manifest-v2-Byteformaten (`AGENTS.md` Regel 3). Die einzige additive Erweiterung ist **`WAL_V4_HEADER` (`MFW4`)** für unverschlüsselte WALs (`D-31`).

### 3.1 Phase R0: Workspace-Hygiene, CI-Gates & Rückbau

| WP | Scope & adressierte IDs | Verbindliche Maßnahmen & Spezifikation | Abnahme (DoD) |
| --- | --- | --- | --- |
| **R0.1** | Workspace, CI, Profile, Fuzz-Manifeste (`B-04`, `G-01`, `M-01`) | 1. `[profile.release]` auf `lto = "thin"`, `[profile.bench]` (`overflow-checks = false`), `[profile.release-dist]` (`lto = "fat"`, `codegen-units = 1`, `panic = "abort"`).<br>2. **Fuzz-Manifeste (`B-04`):** In `crates/{crypto,mcp,text,vector}/fuzz/Cargo.toml` entweder `[workspace]` mit `[workspace.lints]` ergänzen oder `[lints] workspace = true` auflösen, sodass `cargo fuzz build` für alle 19 Targets parst.<br>3. Test-Binaries per `autotests = false` auf ≤ 8 je Crate konsolidieren; `.github/workflows/ci.yml` + `tests/arch` gegen `capabilities.toml` aktivieren.<br>4. **`contextra_bench_all.py` (`M-01`):** `nextest`-Ausgabe (`Summary [...] N tests run: X passed, Y failed, Z skipped`) und `TIMEOUT` korrekt parsen statt `0 Tests, 0 rot` zu melden. | `fmt --check`, `tests/arch`, alle 19 Fuzz-Manifeste parsebar; Runner-Parser-Unit-Test grün. |
| **R0.2** | Rückbau Welle 1 & Clippy-Hygiene (`D-27`, `D-29`–`D-31`, `G-01`, `G-03`) | 1. Laufenden Worktree-Rückbau (`contextra-durable-fs/`, tote `contextra-crypto`-Module) sauber abschließen und committen.<br>2. `contextra-sys/src/{vault.rs, mlock.rs}`, `ports/{license.rs, plugin.rs}`, `PerformanceProfile`, `OpenFastGate`, `LruCacheBackend`, `scc`, `sled` entfernen.<br>3. **Verbleibende 488 Clippy-Fehler in 9 Crates (`G-01`)** disjunktiv bereinigen (`contextra` 4, `mvcc` 2, `db` 6, `bench` 22, `mcp` 23, `engine` 47, `text` 120, `graph` 121, `store` 143) und `deny.toml` auf `bincode` (befristet bis `R1.3`) minimieren. | `clippy --workspace --all-targets -- -D warnings`, `cargo audit` und `cargo deny check` grün (`0` Fehler). |
| **R0.3a** | Erasure-Entschlackung & Fertigstellung Löschkern (`D-34` Rev. 6 / `E-34`, §5, `P-08`, `P-10`, `M-07`, `M-08`) | 1. **Nur den Compliance-/Alt-Mantel entfernen:** `FlushPurgeFence`, `StoreLedger`/`ports/ledger.rs`, `store/src/scanner/`, `text/inverted/purge.rs`, `vector/compat/purge.rs`, `graph/purger.rs`, `ErasureProfile::Regulated`, `CheckpointTaintPolicy`, Scheintest `test_tdel_3`. **Behalten und fertig verdrahten (nicht löschen, `docs/SPEC.md` §3.2/§5, Erratum `E-34`):** `store/src/erasure/*`, `engine/src/erasure/*`, `erasure_worker.rs`, `ports/{erasure,gate}.rs`, `types/erasure.rs`, `text/{erasure.rs,inverted/scanner.rs}`, `vector/compat/{erasure,scanner}.rs`, `mcp/tools_erase.rs`, `tools/erasure_gates.py`.<br>2. Löschkern fertigstellen: `KernelStoreScanner` (`K-51`, `ResolvedScope`), lazy `Journal::open` (≤ 64 KiB), dynamische `expected_layers`; `TextErasure`/`HnswErasure`/schlankes `GraphErasure` in `LayerRegistry`; §5-Lebenszyklus (`delete` Retire/Tombstone, `erase(Purged)` G1/G3, `drop_collection` batched + Crash-Resume, `compact()`).<br>3. **`test_tdel_1` (`P-08`):** 60s-Hänger in `deletion_e2e::test_tdel_1_canary_bytes_erased_after_erase_purged` beheben (inkl. Zweitdokument im selben Tenant); `INV-FSYNC-1` in `docs/SPEC.md` ergänzen; `invariant_coverage` (`P-10`) gegen existierende Testbezeichner statt gegen das gestrichene `docs/erasure/13-…` ausrichten. | Alt-Mantel-Reste = 0; Löschkern-Tests (`store` erasure 26/26) bleiben grün; `delete`, `erase`, `drop_collection` (Crash-Resume), `compact`, `test_tdel_1` & `testkit::invariant_coverage` grün. |
| **R0.3b** | Rückbau Welle 2b & Build-Blocker (`D-32`, `D-33`, `B-01`–`B-03`, `B-07`, `M-07`) | 1. `contextra-ingest/` (`B-07`), `vector/{diskann,quantize_rabitq}` (löst **`B-01`** und **`B-03`** `diskann_collection_fallback` sowie `experimental-diskann`-Build-Brüche), tote `graph`- (~4,9k LOC) und `rank`-Module (~2,275k LOC) entfernen.<br>2. **`harness_build` (`B-02`):** `benchmarks/contextra-bench/src/ann_benchmarks.rs:160:30` auf einheitliches `DistanceMetric` umstellen; `docid_128_hnsw` in `Cargo.toml` mit `required-features = ["docid-128"]` gaten (`B-07`). | `B-01`, `B-02`, `B-03`, `B-07` beseitigt; `cargo check --workspace --all-targets` und `harness_build` grün. |

### 3.2 Phase R1: Fundament, Store-Korrektheit, WAL v4, Sanitizers & Loom

| WP | Scope & adressierte IDs | Verbindliche Maßnahmen & Spezifikation | Abnahme (DoD) |
| --- | --- | --- | --- |
| **R1.1** | `sys`, `types`, `store` (`D-04`, `D-07`, `D-09`) | 1. `ContextraError`: `Box<str>` + geboxte Detail-Structs, Compile-Time-Assert `size_of::<ContextraError>() <= 24`, neue Varianten `Poisoned`, `DurabilityOutcomeUnknown`, `DirSyncUnavailable` (`D-04`, `D-07`).<br>2. `contextra-sys`: zentrales `DirLock` (`File::try_lock()` auf `.dirlock` ohne Unlink-on-Drop), `write_atomic`, `sync_dir` (`DirSyncUnavailable` auf Windows), `PlatformCaps`.<br>3. **Miri-Isolation (`D-09`):** `test_durable_flush_dir` (`sys`) und `test_chain_linkage_tier_grouping` (`store`) mit `#[cfg_attr(miri, ignore = "requires OS fsync")]` bzw. In-Memory-VFS für Miri trennen, damit alle übrigen `sys`/`store`-Tests unter Miri (`sb` & `tb`) laufen. | Static Assert grün; `DirLock`-Tests grün; `miri__sys` & `miri__store` (`sb`/`tb`) grün. |
| **R1.2** | `store`, `mvcc`, `ports`, Runner (`B-05`, `B-06`, `D-01`–`D-06`, `G-03`, `M-02`–`M-05`) | 1. **`MemTable` (`D-01`):** 64-Bit-Hash-Sharding über gesamten Key auf 16 Shards + 16-Wege-`BinaryHeap`-Merge mit synchronen `256`-Key-Batches.<br>2. **`WAL_V4_HEADER` (`MFW4`, `D-06`):** CRC-32 IEEE Default (`MFW3` bei Encryption), Replay `MFW2`/`MFW3`/`MFW4`, `DurabilityMode::{Synced, Buffered, MemoryOnly}`; `.wal_integrity_key` `0600` + `Zeroizing` + `KeyManager`.<br>3. **Group-Commit, Flusher & Loom (`D-02`–`D-04`, `B-06`):** `pending_commit_queue` auf `parking_lot::Mutex` (`RANK 250`), Debug-Lock-Order-Checker, `flusher.rs` Poison-Drain erhält Nicht-`Append`-Cmds & bereinigt `guards_len == 0`, `commit_tests.rs:391` korrigieren; **Loom (`B-06`):** `SnapshotRegistry`-`self`-Receiver unter `--cfg loom` auf kompatibles `&Self` umstellen (`engine`/`store`), `tokio`-`loom`-Feature in `mvcc` fixen, `loom__testkit`-Attrappe durch echte Produktionscode-Modelle ersetzen und Loom-Modelle für `crypto`/`graph` ergänzen.<br>4. **Alle 19 FAIL + 6 TIMEOUT + ASan/TSan (`B-05`, `D-01`):** `legacy_integrity_key_for_test`-Tests korrekt mit `#[cfg(feature = "legacy-wal-key")]` gaten (`B-05`), DirLock-Isolation je Proptest-Case (verhindert auch den 17,69M-Zeilen-OOM-Dump), Latches statt Sleeps, 180s-Timeout-Tests (`test_sstable_bitflip_all_byte_positions` etc.) striden/parametrisieren, `io_seam` ≤ 20.<br>5. **Runner & Benches (`M-02`–`M-05`, `G-03`):** `LSM_Concurrent_Commits` & `wal_bench.rs` auf `iter_custom` / Setup außerhalb Schleife (`M-02`); `bench_micro.py` `INVALID → FAIL` (`M-03`); `bench_overnight.py` & `bench_verify.py` (`--offline`/beschreibbares Cache-Dir, `M-04`); `unsafe`-Scanner AST-sicher ohne False-Positive `store=1` (`G-03`). | `stress__store` (3× nextest), `san__asan__store`, `san__tsan__store`, `loom__{engine,mvcc,store,testkit}` **0 failed**. |
| **R1.3** | `text`, `graph`, `checkpoint` (`D-08`) | 1. Handgeschriebene LE-Codecs (`CTM2`/`CTF2` in `text`; `CGE3`/`CGP3`/`CGH3` in `graph`) mit goldenen Roundtrip-/Korruptions-Fixtures.<br>2. `bincode` komplett entfernt → `deny.toml` auf **`advisories.ignore = []`** (0 Ausnahmen).<br>3. `checkpoint/hardlink_cloner.rs` (`D-08`): nur `.sst`+`MANIFEST`, `sync_all`/`sync_dir`, `wal_tail_offset` verdrahten, `restore_checkpoint` baut Indizes deterministisch neu auf. | `cargo deny check` (`ignore = []`) grün; Checkpoint-Restore-Crash-Test grün. |

### 3.3 Phase R2: Performance-Hebel & Hot-Path-Sanierung (P1/P2)

| WP | Scope & adressierte IDs | Verbindliche Maßnahmen & Spezifikation | Abnahme (DoD) |
| --- | --- | --- | --- |
| **R2.1** | `ports`, `store` (`D-05`, `P-11`) | `StorageEngine` auf `pub type KvPair = (Bytes, Bytes)` umstellen; lazy k-Way-Merge mit `limit`-Pushdown, `check_accumulator = true` auf ungeboundeten Scans, `ReadSet::record_prefix` in `scan_prefix_tracked`; `Bytes`-Zero-Copy im Write-Pfad (`write.rs:947` nur bei `has_observers()`); `competitive_kv` Laufzeit/Iterationen so konfigurieren, dass es innerhalb des Zeitlimits mehrfach läuft (`P-11`). | `redb_comparative_bench`: `sequential_write` ≤ 1,5×, `mixed_workload` ≤ 2,0×, `random_read` ≤ 1,0×, **`range_scan` ≤ 1,5×** `redb`. |
| **R2.2** | `text` (`P-07`) | 1. In-RAM `RwLock<BTreeSet<DocId>>` für Tombstones (`__txt:{col}:tbs:`, `0` LSM-Scans in `wand.rs`, kein `'0'`-Bug).<br>2. `DeltaPostingBuffer` ($O(1)$ Insert, Flush ab `4_096` Postings) + 64-MiB-SIEVE-Posting-Cache + Transaktions-Staging-Buffer ($O(1)$ Rollback).<br>3. `docid-128` 128-Bit-Varint/LE16 (`posting_list.rs:219`); `compound_splitter.rs:234` `min_component_len` je Komponente + ≥ 500-Komposita-Golden-Test + 0-Alloc-Nachweis; `text_bench` EN/DE trennen. | `10k` vs `1k` Insert ≤ 12×; `0` LSM-Scans in `wand.rs`; 500-Komposita-Test grün. |
| **R2.3a** | `graph` (`P-03`, `P-04`) | 1. `CsrBase` (`Arc`) + `GraphDelta` (`Arc`, Compact ab `max(4_096, base_edges / 8)`) + `GraphWriterState` (`Mutex`, außerhalb Snapshot); allokationsfreie `SnapshotGraphView<'_>` für PPR (beseitigt **33,1×/35,6×** Clone-Skalierung und `binary_edge_regression` PARTIAL).<br>2. **0 `.expect()`** in `cow.rs` (`P-04`); `#[cfg(debug_assertions)]` auf Debug-Assert-Tests; Wanduhr-Assertion `>= 50x` aus Unit-Test nach Criterion.<br>3. **TSan (`P-03`):** `cascade.rs:754` & `graph_index_tests.rs:492` Data-Races/Timeouts beheben und TSan-Laufzeit unter 20 min drücken. | `5k/15k` vs `1k/3k` ≤ 6×; `scale_100k` ≤ 4 GiB RSS; `stress__graph` & `san__tsan__graph` **0 rot**. |
| **R2.3b** | `vector`, `simd` (`P-02`, `P-05`, `P-06`, `G-03`) | 1. HNSW-Search rein lesend mit Thread-/Query-Scratch-Buffer; **2 Mmap-Tests (`P-05`)** beheben; **`partial_rebuild` Recall-Abfall (`0,436` bei 50 % Löschung, `P-02`)** analysieren & fixen (mind. ≥ No-Rebuild-Recall).<br>2. `contextra-simd` (`P-06`, `G-03`): `all_finite` direkt in Distanz-Loops (Scalar, AVX2, AVX-512, NEON) fusionieren, sodass `vector_public` von `1,68×–2,14×` auf **≤ 1,2×** `simd_auto` fällt; `KernelTable` `pub(crate)`; `#![allow(missing_safety_doc)]` entfernen; Legacy-`u8`-Wrapper ablösen.<br>3. `WP-14B` `contention_bench` auf ≥ 8 dedizierten Kernen wiederholen. | `compute_distance` (untrusted) ≤ **1,2×** `simd_auto`; `partial_rebuild` ≥ Baseline; `contextra-vector` 0 rot. |
| **R2.4** | `engine`, `rank`, `contextra`, `db`, `types` (`P-01`, `P-08`, `P-11`, `G-02`) | 1. **`contextra-db` auflösen (`D-28`)** und die **14/13 roten Tests** (`test_drop_*`, `dimension_validation`, `graph_hybrid_search`, `split_brain`, `supersedes_cascading_tombstone_test`, `truncation_filter_recall_test`, `zettelkasten_links_test`, `prop_e2e_search_bounded_by_k`) nach Migration auf `crates/contextra/tests/` bereinigen.<br>2. Kanonischer Keyspace `TenantId::DEFAULT = TenantId(1)` + Legacy-Migration; `tenant_index_persistence_reload::test_tenant_drop_collection_invalidates_cache_and_clears_data` (`stress__engine` & `san__tsan__engine`) und `test_tdel_3` fixen.<br>3. `PinGuard` (`last_seq_no`) vor Signalstart; RAM-`FilterIndex` (`RoaringBitmap`); `tokio::join!(vector, text)`; **gewichtetes RRF (`k_rrf=60.0, w_vec=1.0, w_text=0.65, w_graph=0.35`)** (behebt **P-01**!); **exakt 1× Hydration nach RRF**; Snapshot-treues `supersedes` unter `seq` (nie `u64::MAX`); alle Anchors in `builder_exec.rs:111`; `search_filtered_at` ablösen.<br>4. `AutoExtractionState` auf `Collection`; atomares `relate_*` + Rollback-Guard; **`types_bench.rs` (`P-11`)** mit echten `c.bench_function`-Messungen füllen; `.panic-baseline.json`-Ratchet (`G-02`) aktivieren. | Hybrid-R@1 & MRR ≥ bester Einzel-Retriever; `stress__contextra`, `stress__engine`, `san__tsan__engine` & `types_bench` **0 rot**. |

### 3.4 Phase R3 & R4: Inferenz, MCP, Dogfooding & Validierter Gesamtnachweis

| WP | Scope & adressierte IDs | Verbindliche Maßnahmen & Spezifikation | Abnahme (DoD) |
| --- | --- | --- | --- |
| **R3.1** | `infer-ollama`, `infer-onnx`, `mcp`, `contextra-dev`, `bench` (`B-07`, `P-09`, `P-11`, `M-06`) | 1. `infer-ollama` (`futures-util`-Fix) und `infer-onnx` (`default = []`, `load-dynamic`) in Workspace & `capabilities.toml`.<br>2. **`contextra-mcp` (`P-09`):** Alle **4 roten Stdio-Tests** (`test_e2e_stdio_demo_flow`, `test_max_rpc_bytes_overflow_and_line_draining_stdio`, `test_slowloris_stdio_attack_simulation`, `test_stdio_transport_stability` — `BrokenPipe` / fehlendes Response-Line-Flushing) fixen; `contextra_upsert`, echter `ProvenanceRecord`, `ollama`/`onnx` und einheitlichen Tenant verdrahten.<br>3. `contextra-dev` über `contextra`-Fassade; `contextra-bench` Szenario A/B (`run_scenario_b`, `P-11`) real anbinden und `harness/synthetic/results.json`-Fixture (`M-06`) durch echte Läufe ersetzen. | `stress__mcp` **0 rot**; ≥ 60-Query-Eval über 100 % Repo-Korpus: Hybrid ≥ bestes Einzelsignal, p50 < 10 ms. |
| **R4.1** | Gesamtsystem (`G-04`, `M-05`, `M-06`) | Vollständiger Lauf auf sauberem Zielhost (`ext4`/`xfs`, **Swap = 0**, `RLIMIT_MEMLOCK` gesetzt, ≥ 8 Kerne, Thermik < 88 °C, sauberer Git-Worktree, CV < 15 %) + vollständige Deep-Checks (Loom, Miri, ASan, TSan, alle 19 Fuzz-Targets). | **0 FAIL, 0 TIMEOUT, 0 PARTIAL, 0 SKIPPED, 0 INVALID**, alle Schwellen aus `docs/SPEC.md` §8.3 erfüllt. |

### 3.5 Rückverfolgbarkeitsmatrix (Befund-ID → Arbeitspaket)

| Kategorie | Befund-ID → Ziel-WP |
| --- | --- |
| **Build / Feature (`B-*`)** | `B-01` → `R0.3b` · `B-02` → `R0.3b` · `B-03` → `R0.3b` · `B-04` → `R0.1` · `B-05` → `R1.2` · `B-06` → `R1.2` · `B-07` → `R0.3b` / `R3.1` |
| **Store / Durability (`D-*`)** | `D-01` → `R1.2` · `D-02` → `R1.2` · `D-03` → `R1.2` · `D-04` → `R1.1` / `R1.2` · `D-05` → `R2.1` · `D-06` → `R1.2` · `D-07` → `R1.1` · `D-08` → `R1.3` · `D-09` → `R1.1` |
| **RAG / Perf / Tests (`P-*`)** | `P-01` → `R2.4` · `P-02` → `R2.3b` · `P-03` → `R2.3a` · `P-04` → `R2.3a` · `P-05` → `R2.3b` · `P-06` → `R2.3b` · `P-07` → `R2.2` · `P-08` → `R0.3a` / `R2.4` · `P-09` → `R3.1` · `P-10` → `R0.3a` · `P-11` → `R2.1` / `R2.4` / `R3.1` |
| **Statische Gates (`G-*`)** | `G-01` → `R0.2` · `G-02` → `R2.4` · `G-03` → `R1.2` / `R2.3b` · `G-04` → `R4.1` (über `R0.1`, `R1.1`, `R1.2`, `R2.3a`, `R2.4`) |
| **Messung / Runner / Doku (`M-*`)** | `M-01` → `R0.1` · `M-02` → `R1.2` · `M-03` → `R1.2` · `M-04` → `R1.2` · `M-05` → `R4.1` · `M-06` → `R3.1` / `R4.1` · `M-07` → `R0.3a` / `R0.3b` · `M-08` → `R0.3a` |

---

## 4. Gesamtabnahme (Definition of Done)

Der Stabilisierungszyklus ist erst abgeschlossen (`<promise>COMPLETE</promise>`), wenn **alle** Kriterien gleichzeitig auf einem sauberen Commit (`reproduzierbar: JA`) erfüllt sind:
1. **CI-Gates:** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --locked` (inkl. `tests/arch`), `cargo deny check` (`ignore = []`), `cargo audit` und `tools/check_release_without_fault_code.sh` liefern Exit-Code `0`.
2. **Store, Harnesses & Deep-Checks:** Alle 20 Stress-Crates (inkl. `contextra-store` 3× Nextest), alle 6 Harnesses (`harness_build` + CLI/Synthetic/Scale) und alle Deep-Checks (Loom für alle Concurrency-Crates ohne Attrappen, Miri `sb`+`tb`, ASan, TSan, alle 19 Fuzz-Targets) sind vollständig ausgeführt und grün.
3. **Performance & Skalierung (CV < 15 %, Swap = 0, gültiges Blockgerät):**
   - Store vs. `redb`: `sequential_write` ≤ 1,5×, `mixed_workload` ≤ 2,0×, `random_read` ≤ 1,0×, `range_scan` ≤ 1,5×.
   - SIMD / Vector: `vector_trusted` ≤ 1,2× `simd_auto`, `vector_public` (`compute_distance` untrusted) ≤ 1,2× `simd_auto`, `partial_rebuild` Recall ≥ No-Rebuild-Baseline.
   - Text: `10k` vs `1k` Insert ≤ 12×, 0 LSM-Scans in `wand.rs`, RAM ≤ `max_bytes`.
   - Graph: `5k/15k` vs `1k/3k` ≤ 6×, `scale_100k` ≤ 4 GiB RSS, 0 Graph-Kopien im Snapshot-PPR.
4. **Retrieval-Qualität (P1):** Über ≥ 60 Queries auf 100 % Repo-Korpus schlägt Hybrid-RRF (`1.0 / 0.65 / 0.35`) den besten Einzel-Retriever bei R@1, R@5 und MRR, mit p50-Latenz < 10 ms (exkl. Embedding-Inferenz).
5. **Code-Qualität (P5):** 0 produktive Panics in `cow.rs` (und `.panic-baseline.json`-Ratchet aktiv), `unsafe` ausschließlich in `contextra-sys` und `contextra-simd`, > 38 000 LOC verbleibender toter Altlasten (`D-32`–`D-34`) zurückgebaut.
