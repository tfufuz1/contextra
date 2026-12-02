> [!IMPORTANT]
> **Archiviert / Ersetzt (Stand 2026-12-02):** Dieses Dokument (Evidenzstand `5bc0253b6` vom 01.12.2026) wurde vollständig konsolidiert und durch [docs/contextra-fehlerinventar-und-implementierungsspezifikation.md](docs/contextra-fehlerinventar-und-implementierungsspezifikation.md) (Evidenzstand `b792f7f32` + `bench-20261202T011303Z-b792f7f32` vom 02.12.2026) ersetzt. Bitte ausschließlich das konsolidierte Zieldokument als maßgebliche Spezifikation verwenden.

# Contextra: Gesamtanalyse aller Benchmark-/Audit-Evidenzen & Konsolidierter Stabilisierungsplan

| Feld | Inhalt |
| --- | --- |
| **Erstellt / Überarbeitet am** | 2026-12-01 |
| **Code-HEAD** | `5bc0253b691e761fc42d762e4b3970df4320ed69` (`main`) |
| **Rolle** | Principal Rust Engineer (Systemprogrammierung, Durability, Concurrency, RAG-Speicherkerne) |
| **Ausgewertete Evidenz** | `audit-20261128T031011Z-ff2c2a41c`, `bench-20261128T032417Z-ff2c2a41c`, `bench-20261129T200542Z-bca05eadf`, `2026-11-30-baseline-store`, `2026-11-30-hd-store-nextest`, `bench-20261201T030735Z-868a64362`, `2026-12-01-store-commit-durchsatz`, `2026-12-01-wp14-distance-validation`, `2026-12-01-wp14b-contention-baseline` |
| **Berücksichtigte PRs nach `868a64362`** | PR #6118 (`eb9b4e361`), PR #6119 (`09fbbbece`, `5a0022eee`), PR #6120 (`8fd81a503`), PR #6121 (`ef9944d51`), Check-in `5bc0253b6` |
| **Normrahmen** | `AGENTS.md` (Regeln 1–10), `CLAUDE.md`, `docs/SPEC.md`, `capabilities.toml`, `docs/ENTSCHEIDUNGEN.md` (D-01…D-26) |

> **Methodik & Evidenzstrenge:** Alle Aussagen in diesem Dokument stützen sich direkt auf die im Repository abgelegten Evidenz-Artefakte (`evidence/**`), Rohlogs (`logs/*.log`), `failures.md`, `summary.md` sowie auf Quelltext-Prüfungen am Stand `5bc0253b6`. In der Prüfumgebung wurden keine neuen Cargo-Läufe gestartet; alle Laufzeit-, Build- und Messwerte stammen aus den protokollierten Evidenzläufen.

---

## 0. Executive Summary

Zwischen dem 28.11.2026 und dem 01.12.2026 wurden vier große Audit-/Benchmark-Läufe sowie mehrere fokussierte Einzel-Evidenzen und PRs (#6109–#6121) durchgeführt. Die Gesamtschau aller Rohlogs, JSON/CSV-Ausgaben, Evidenz-READMEs und des aktuellen `HEAD` (`5bc0253b6`) zeigt eine klare Zweiteilung: **Die jüngsten gezielten Fixes im Store- und SIMD-Kern wirken nachweislich**, gleichzeitig **verhindern Build-, Gate-, Test- und Umgebungsblocker weiterhin einen gültigen Gesamt-Benchmark des Systems**.

### 0.1 Wesentliche Erfolge der letzten Implementierungen (verifiziert)

1. **Store Commit-Pfad & `fsync` (PR #6118, `evidence/2026-12-01-store-commit-durchsatz/`):**
   - Auf echtem Blockmedium (`ext4` auf `/dev/vda`) benötigt ein Einzel-Writer-Commit exakt **1,00 `fsync`** (`0 fdatasync`, keine redundanten Verzeichnis- oder Manifest-Syncs); 32 parallele Writer bündeln stabil auf **25,6 Commits/`fsync`** (5 `fsync` für 128 Commits).
   - Die früher berichtete 19,6×-/29,7×-Lücke gegen `redb` ist als `tmpfs`-Artefakt widerlegt. Auf realem Medium liegt `contextra-store` bei **1,26×** (`sequential_write`), **1,68×** (`mixed_workload`) und **0,81×** (`random_read`, schneller als `redb`). Nur `range_scan` liegt mit **3,15×** knapp über dem 3×-Ziel (Ursache: Trait-Allokationen in `contextra-ports`, siehe §2.2).
   - **D-04 (`WalFlusher`-Leerlauf-Timer):** `LsmConfig::default()` setzt `wal_flusher_window_micros: Some(0)` (`flusher_window_wait` = 0,15 µs); für Aufrufer mit `WalFlusherConfig::default()` schützt `has_more_in_flight` (per Mutationstest in `tests/commit_flusher_window_single_writer.rs` nachgewiesen: 0,01 s mit Fix vs. 2,15 s Panic ohne Fix).
2. **Vector & SIMD (PR #6119 + WP-S1, `evidence/2026-12-01-wp14-distance-validation/`):**
   - `compute_distance_trusted` (1536d Cosine) erreicht **0,89×–0,97×** von `simd_auto` (Ziel ≤ 1,2× erfüllt).
   - `euclidean_f32` (56,7–61,1 ns) und `euclidean_f32_bytes` (59,7–63,1 ns) bei 768d liegen bei **1,03×–1,05×** (Parität innerhalb ±15 %). Die frühere Angabe „2,5–3,5× Lücke“ reproduziert sich zwischen den beiden `f32`-Pfaden nicht, sondern passt zu `scalar_autovec / own_simd` (155 / 57 ≈ 2,7×).
   - `validate_vector` nutzt nun SIMD-Kernels (`all_finite` über Scalar, AVX2, AVX-512), was `compute_distance` (untrusted) von **7,9×** (1,36 µs) auf **1,44×–1,59×** (238–244 ns) gegenüber `simd_auto` senkte.
3. **Store-Härtung & Git-Hygiene (WP-1A, WP-1, WP-S6a, WP-2B Stufe 1, WP-7B):**
   - WAL-Self-Deadlock (`TruncateGuard`), instanzgebundene `WalFaults` (keine globalen `FAIL_*`-Statics in `src/`), `StoreErasureKernel::open_early` vor WAL-Listing und `Wal::next_wal_seq` (lückenlose Sequenzvergabe unter `commit_mutex`) sind umgesetzt.
   - Im Lauf `bench-20261201T030735Z-868a64362` (`logs/044_fsync_syscall_check.log`) lief `fsync_syscall_check` mit `rc=0` durch und wies **428 echte `fsync`-Syscalls** auf `ext4` (`/dev/nvme0n1p3`, Median ~4,5 ms bzw. 5347,0 µs inkl. `strace`-Overhead) nach.
   - Die ehemals im Git-Index getrackten `.wal_integrity_key`-Dateien sowie `tmp/`- und `criterion/`-Artefakte wurden entfernt.

### 0.2 Warum weiterhin KEIN gültiger Voll-Benchmark existiert

Auch der jüngste Voll-Lauf `bench-20261201T030735Z-868a64362` (Commit `868a64362`, Laufzeit 432,7 min) ist **ungültig und unvollständig**:
- Das `messumgebung`-Gate brach ab wegen **939 MiB aktivem Swap** (`RLIMIT_MEMLOCK hard=8192 KiB`, nur `22.0 GiB` frei). Alle **32 Benchmarks** (obwohl alle 32 gebaut wurden) und alle **7 Harnesses** wurden übersprungen bzw. später durch `Strg-C` abgebrochen.
- `stress__store` lief beim Release-Kompilieren der 141 Test-Binaries in den **3600s-Timeout** (`6844.4 s` User-CPU, `2302.1 MiB` RSS auf 8 CPUs / 9 GiB RAM).
- `stress__vector` scheiterte beim Kompilieren mit `error[E0308]: mismatched types` in `diskann/vector_index_impl.rs:184`.
- Alle **48 Deep-Checks** (8× Loom, 9× Miri/ASan, 5× TSan, 21× Fuzz + Tooling) wurden durch `Strg-C` abgebrochen (`103 ABGEBROCHEN`, `7 FAIL`, `42 PASS`).

### 0.3 Kritische offene Blocker am `HEAD` (`5bc0253b6`)

- **Build-Bruch (`B-01`):** `contextra-vector` kompiliert mit `--features experimental-diskann` nicht (`vector_index_impl.rs:184`).
- **CI-Gates komplett rot (`G-01`..`G-03`):** `cargo fmt` (`rc=1`), `cargo clippy` (Abbruch in `contextra-crypto` mit 34 Fehlern und `contextra-testkit` mit 5 Fehlern -> `contextra-store` ungeprüft), `cargo audit` (`RUSTSEC-2026-0620` in `curve25519-dalek 4.1.3`) und `cargo deny` (zudem 3 `unsound`-Advisories in `lru`, `tokio`, `rustix` + `scc` in `deny.toml`, 3 `unmaintained`-Crates).
- **Test-Rotfälle (`D-01`, `B-03`, `P-02`, `P-06`):**
  - `contextra-store`: 17 vorbestehend rote Tests + 1 neuer Flake (`wal_backpressure`), davon 1 echter Code-Bug (`memtable::shard_for`), 3 überschrittene/bewusst rote Guards (`io_seam.rs` 24/20), 2 kaputte Fixtures, 5 Timing-Flakes, 3 Dir-Lock-Kollisionen, 1 ungeklärter FD-Leak, 3 Root-Effekte.
  - `contextra-graph`: 3 rote Release-Tests in `049_stress__graph.log` (`debug_assert!` im Release-Build + Wanduhr-Assertion `3.18x < 50x`).
  - `contextra-vector`: 2 vorbestehend rote Mmap-Test-Binaries.
  - `contextra`: `test_tdel_3_proof_verification_fails_with_invalid_key` als `BLOCKED`-Scheintest (PR #6121), `open_compliance_profile_succeeds_without_license`, `test_tenant_drop_collection_invalidates_cache_and_clears_data`.
- **Architektur- & Performance-Altlasten:** Graph-Deep-Clone `O(E·(N+E))` (`csr/inner/mod.rs:179`), Range-Scan `3,15× redb` (`contextra-ports`), 2 533 Panic-Stellen im Produktionscode, 3 nicht-integrierte Crates (`contextra-ingest`, `contextra-infer-onnx`, `contextra-infer-ollama`), und Doku-Drift.

---

## 1. Chronologie und Delta-Analyse aller Evidenz-Läufe

### 1.1 Zeitachse der Läufe und Implementierungen

| Zeitpunkt | Commit / PR | Artefakt / Lauf | Kernergebnis, Metrik & Einordnung |
| --- | --- | --- | --- |
| 28.11.2026 | `ff2c2a41c` | `evidence/audit-20261128T031011Z-ff2c2a41c/` | Abbruch nach 1 PASS (`toolchain_preflight`), 149 Schritte `PENDING`. |
| 28.11.2026 | `ff2c2a41c` | `evidence/bench-20261128T032417Z-ff2c2a41c/` (`BENCHMARK_EVIDENCE_ANALYSE_2026-11-28_Rev4.md`) | 13h-Lauf; **ungültig/verrauscht** (dirty Worktree, ~12 GiB Swap, Load 3,55, `sys_bench` `StorageFull`, `harness_scale__100000` SIGKILL `rc=-9`, `csr_benchmark` 5,1269 ms > 1,0 ms). `harness/synthetic/results.json` enthält statische Fixture-Daten (`2026-09-03`). |
| 29.11.2026 | `bca05eadf` | `evidence/bench-20261129T200542Z-bca05eadf/` (`bench-20261129T200542Z-befunde-v4.1.md`) | 39 PASS, 7 FAIL, 106 PENDING (39,6 min). Abbruch am `messumgebung`-Gate (525 MiB Swap). Entdeckte: falscher `P0`-`fsync`-Alarm (Einheitenfehler ms/µs + deutsches `strace`-Komma), `filtered_search_selectivity_bench` (`E0277`), 513 Clippy-Fehler, `.wal_integrity_key` im Git-Index, 2 529 Panic-Stellen, 294 `unsafe`. |
| 30.11.2026 | `120e873` / `12756df` | `evidence/2026-11-30-baseline-store/`, `evidence/2026-11-30-hd-store-nextest/` | Hypothesen H-A (Self-Deadlock), H-B (Statics-Interferenz), H-C (`commit_mutex` über I/O) bestätigt; H-E profil-/lastabhängig. H-D Volllauf (141 Binaries, 584 Tests, als `root` auf Feature-Branch `wp-2/commit-order-gate`): **555 PASS, 29 FAIL, 13 SKIPPED**. |
| 30.11.–01.12. | `aa2d3fc`..`868a64362` | PR #6109–#6117, `contextra-quelle-der-wahrheit.md`, `stabilisierung-v3.md` | Umsetzung von WP-1A (`TruncateGuard`), WP-1 (`WalFaults`), WP-S6a (`open_early`), WP-2B Stufe 1 (`next_wal_seq`), WP-3B (`E-FSYNC-1`, Manifest/SSTable), WP-6B (Runner/`fsync`-Gate), WP-7B (Git-Hygiene), WP-14, WP-15, WP-S1. |
| 01.12. 03:07Z | `868a64362` | `evidence/bench-20261201T030735Z-868a64362/` | **Neuer Voll-Bench (432,7 min):** 42 PASS, 7 FAIL, 103 ABGEBROCHEN (`Strg-C` nach 3600,1s-Timeout bei `stress__store`). Alle 32 Benches gebaut (`PASS`), aber 0 ausgeführt (`messumgebung` Swap 939 MiB). `stress__mvcc` (129 Tests × 7) & `stress__simd` (96 Tests × 7) grün; `fsync_syscall_check` grün (428 `fsync`s). `unsafe=351`, `panic=2533`. |
| 01.12. 04:xx | PR #6118 (`eb9b4e361`) | `evidence/2026-12-01-store-commit-durchsatz/` | Store Commit & `redb`-Vergleich auf ext4 `/dev/vda`: 1,00 `fsync`/Commit, 25,6 Commits/`fsync` bei 32 Writern, 1,26×/1,68×/0,81×/3,15× vs. `redb`, D-04-Mutationstest, DHAT (45,7 Blöcke/7,98 KB je Commit; 1 089,8 Blöcke je 500er-Scan), **17+1 rote Tests** dokumentiert. |
| 01.12. 04:27–04:48 | PR #6119 (`09fbbbece`, `5a0022eee`) | `evidence/2026-12-01-wp14-distance-validation/` | SIMD `all_finite` für `validate_vector`; `vector_trusted` 0,89×–0,97×; `vector_public` 1,44×–1,59×; `euclidean_f32` vs. `_bytes` 1,03×–1,05×; 2 vorbestehend rote Mmap-Binaries bestätigt. |
| 01.12. 04:27 | PR #6120 (`8fd81a503`) | `evidence/2026-12-01-wp14b-contention-baseline/` | WP-14B Schritt 0 `contention_bench` (p99-Verhältnis 1,00 / 0,93 / 0,97 auf 2 vCPU; kein RCU-Umbau wegen fehlendem Engpass & `INV-VEC-ZEROIZE-1`-Konflikt). |
| 01.12. 04:48 | PR #6121 (`ef9944d51`) | `crates/contextra/tests/deletion_e2e.rs` | `test_tdel_3_proof_verification_fails_with_invalid_key` explizit als `BLOCKED`-Scheintest dokumentiert. |
| 01.12. 11:58 | `5bc0253b6` (`HEAD`) | `Shell-Commit` | Einchecken der Evidenz `bench-20261201T030735Z-868a64362` und neuer Docs. |

### 1.2 Delta der Voll-Läufe (`bca05eadf` → `868a64362`)

| Kennzahl / Schritt | `bca05eadf` (29.11.) | `868a64362` (01.12.) | Veränderung / Bewertung |
| --- | --- | --- | --- |
| **Gesamtstatus** | 39 PASS, 7 FAIL, 106 PENDING | 42 PASS, 7 FAIL, 103 ABGEBROCHEN | Weiterhin kein vollständiger Lauf; `Strg-C` nach Store-Timeout. |
| **Build (32 Benches)** | 31 PASS, 1 FAIL (`filtered_search_selectivity_bench`) | **32 PASS, 0 FAIL** | Build-Lücke in `contextra-vector` geschlossen. |
| **`fsync_syscall_check`** | FAIL („KEIN fsync-Syscall“, Runner-Bug) | **PASS** (428 `fsync`s, Median 5347 µs inkl. `strace`) | Gate-Defekt behoben; reale Persistenz auf `ext4` belegt. |
| **`messumgebung`** | FAIL (525 MiB Swap) | FAIL (939 MiB Swap, `22.0 GiB` frei) | Host-Vorbereitung weiter ungelöst; blockiert alle 32 Benches + 7 Harnesses. |
| **`stress__mvcc`** | PASS (129 × 7, 0 rot) | PASS (129 × 7, 0 rot, 203,5 s) | Stabil. |
| **`stress__simd`** | PENDING | **PASS** (96 × 7, 0 rot, 73,3 s) | Neu grün im 7×-Release-Stress. |
| **`stress__store`** | PENDING | **FAIL** (Timeout 3600,1 s beim Test-Build) | Neuer P0-Runner-/Build-Blocker. |
| **`stress__vector`** | PENDING | **FAIL** (`E0308` in `diskann/vector_index_impl.rs:184`) | Neuer P0-Compile-Blocker unter `--features experimental-diskann`. |
| **`stress__graph`** | PENDING | ABGEBROCHEN (vor Abbruch 217 PASS, **3 FAIL** in `--lib`) | 3 konkrete Release-Fehler im Log `049_stress__graph.log` sichtbar. |
| **`fmt` / `clippy` / `deny` / `audit`** | 4× FAIL | **4× FAIL** | Keine Verbesserung; `deny`/`audit` zeigen kritische CVE (`RUSTSEC-2026-0620`). |
| **`unsafe`-Inventar** | 294 (`simd=269, sys=24, store=1`) | **351** (`simd=326, sys=24, store=1`) | +57 in `simd` (AVX-512/all_finite-Kernels); `store=1` weiter ungeklärt (siehe §2.3). |
| **Panic-Oberfläche** | 2 529 (`store=1255, graph=584, ...`) | **2 533** (`store=1256, graph=587, ...`) | +4 Stellen (`+3` graph, `+1` store); Ratchet fehlt. |

### 1.3 Widerlegte bzw. korrigierte Fehlannahmen aus älteren Reports

1. *„`contextra-store` ist 19,6× / 29,7× langsamer als `redb` wegen `WalFlusher`-100-µs-Timer.“* — **Widerlegt** durch PR #6118: Die 20–30×-Lücke war ein `tmpfs`-Artefakt (ungültig nach D-03). Auf `ext4` liegt der Store bei **1,26× / 1,68×** (`random_read` **0,81×**). Außerdem setzt `LsmConfig::default()` `wal_flusher_window_micros: Some(0)`.
2. *„Kein `fsync` im `AlwaysSync`-Pfad (P0-Durability-Defekt).“* — **Widerlegt** durch WP-6B und `044_fsync_syscall_check.log`: Ursache waren ein µs/ms-Einheitenfehler in der Rust-Probe und das deutsche Dezimalkomma in `strace`.
3. *„`euclidean_f32` vs. `euclidean_f32_bytes` hat eine 2,5–3,5×-Lücke.“* — **Widerlegt** durch PR #6119: Beide Pfade liegen bei **1,03×–1,05×**; die 2,7×-Differenz besteht nur zwischen `own_simd` (57 ns) und `scalar_autovec` (155 ns).
4. *„Alle 29 H-D-Rotfälle vom 30.11. gelten unverändert für `main`.“* — **Überholt**: Der 30.11.-Lauf war auf `12756df` (`wp-2/commit-order-gate`) als `root`. Nach WP-1, WP-S6a und WP-2B Stufe 1 verbleiben auf `868a64362`/PR #6118 **17 vorbestehend rote Tests + 1 neuer Flake**.

---

## 2. Vollständiger Befund- und Schwachstellenkatalog (Stand HEAD `5bc0253b6`)

### 2.1 Blocker (P0) — Build, Testkompilierung & Laufzeitabbrüche

| ID | Bereich | Befund & technische Ursache | Beleg (`Datei:Zeile` / Log) | Status am `HEAD` |
| --- | --- | --- | --- | --- |
| **B-01** | **Vector Build** | `contextra-vector` kompiliert unter `--features experimental-diskann` nicht (`error[E0308]: mismatched types`). `self.inner.tombstones.read().len()` liefert `usize`, wird aber an `crate::casting::u64_to_usize(val: u64)` übergeben. Da `stress__vector` alle Features (`docid-128,experimental-diskann,inspect,ports-compat`) aktiviert, scheitern `lib` und `lib test`. | `crates/contextra-vector/src/diskann/vector_index_impl.rs:184`, `logs/047_stress__vector.log` | **Offen (am HEAD verifiziert)** |
| **B-02** | **Store Build-Timeout** | `stress__store` kompiliert 141 Release-Test-Binaries (`--features fault-injection,inspect,legacy-wal-key,test-hooks`) in einem einzigen `cargo test --release --no-run`-Aufruf und läuft auf 8 CPUs / 9 GiB RAM nach **3600,1 s** (`6844,4 s` User-CPU, `2302,1 MiB` RSS) in den Runner-Timeout. Dadurch wird kein einziger Store-Stresstest ausgeführt. | `logs/046_stress__store.log`, `summary.md:199` | **Offen** |
| **B-03** | **Graph Stress Rot** | 3 Fehler in `contextra-graph --lib` (Release-Profil, `217 passed, 3 failed`): (1) `csr::tests::basic_tests::test_sentinel_txid_zero_debug_assert_panics` und (2) `test_wallclock_txid_debug_assert_panics` nutzen `#[should_panic]` auf `debug_assert!`, das im Release-Profil entfernt ist; (3) `ppr::tests::context_tests::test_forward_push_performance_benchmark_vs_dense` prüft `Speedup >= 50x` per harter Wanduhr-Assertion und erreicht nur `3.18x` (1,14 ms vs. 3,61 ms bei 50k Knoten). | `logs/049_stress__graph.log:287-305`, `crates/contextra-graph/src/ppr/tests/context_tests.rs:780` | **Offen** |
| **B-04** | **Messumgebung / Runner** | `messumgebung` scheitert an **939 MiB aktivem Swap** (`sudo swapoff -a` fehlt). Zudem: `RLIMIT_MEMLOCK hard=8192 KiB` (blockiert `mlock(FailClosed)` in `sys_bench`/Compliance), nur `22.0 GiB` Plattenplatz frei (Release-Builds aller Benches benötigen 15–25 GiB). Konsequenz: Alle 32 Benches und 7 Harnesses werden übersprungen. | `logs/004_messumgebung.log`, `summary.md:19-32` | **Offen (Host/Umgebung)** |
| **B-05** | **Deep-Checks ungetestet** | Alle **48 Deep-Schritte** (8× Loom, 9× Miri/ASan inkl. 3 Seed-Replays, 5× TSan, 21× Fuzz + 2 Tooling-Checks) wurden durch `Strg-C` abgebrochen. Es existiert am `HEAD` kein Nachweis für UB-Freiheit (`simd=326`, `sys=24` `unsafe`) oder Lock-Freiheit. | `summary.md:94-141, 145-168` | **Offen** |

---

### 2.2 Durability, Store & Concurrency (P0 / P1)

#### D-01 — Die 17 vorbestehend roten Store-Tests + 1 neuer Flake (Triage am Stand `868a64362` / PR #6118)
Im 16-Minuten-Lauf `cargo test -p contextra-store --locked --no-fail-fast` (PR #6118) bestanden **498** Tests, **17** waren am `868a64362` vorbestehend rot, **12** ignoriert; nach PR #6118 kam **1 Flake** hinzu (18 rot). Im Vergleich zum H-D-Lauf vom 30.11. (29 rot) sind 12 Fehler durch WP-1, WP-S6a und WP-2B Stufe 1 verschwunden, die verbleibenden 17+1 gliedern sich präzise in 6 Klassen:

| Klasse | Anzahl | Betroffene Tests | Technische Einordnung & Maßnahme |
| --- | --- | --- | --- |
| **Echter Code-Bug** | **1** | `test_memtable_shard_for_monotonicity_and_prefix_distribution` | `shard_for` verletzt Monotonie (`__meta:0001` landet in Shard 2 vor `prev_shard` 15). Hash-/Prefix-Verteilungslogik in `memtable` korrigieren. |
| **Bewusste Guards** | **3** | `production_code_does_not_grow_direct_fs_usage`, `test_no_encryption_or_legacy_features`, `test_no_test_hooks_in_release_api` | `io_seam.rs` zählt **24** direkte FS-Aufrufe statt max. **20** (`INV-IO1` überschritten); `encryption-at-rest` noch nicht entfernt; Test-Hooks in `src/` ohne `#[cfg]`-Schutz. |
| **Kaputte Fixtures** | **2** | `test_recovery_fd_exhaustion_regression`, `test_wal_recovery_linear_throughput_no_runtime_stall` | (1) Fixture schreibt `Put` und `TxEnd` mit identischer Seq `1` -> Replay weist `Duplicate or non-monotonic sequence number 1` korrekt ab; (2) Fixture schreibt mit Null-Schlüssel, `open_read_only(None)` prüft gegen `.wal_integrity_key`. |
| **Timing-Flakes** | **4 + 1** | `test_system_pressure_wal_queue_backpressure_transition`, `test_follower_timeout_chain_integrity`, `test_observer_fail_open_timeout_and_latency_unaffected`, `test_wal_append_blocks_until_flusher_frees_capacity`, **neu:** `test_wal_try_append_backpressure_when_queue_full` (`wal_backpressure.rs:154`, 5/5 grün isoliert) | Harte Sleeps/Sampler-Intervalle (100 ms Sampler vs. 200 ms Fenster; 10 ms Follower-Timeout vs. 200 ms Leader-Fenster) versagen unter 2-vCPU-Last. Auf deterministische Latches / Barrieren umstellen. |
| **Dir-Lock-Kollision** | **3** | `differential_lsm_vs_redb`, `differential_redb_under_memory_pressure_large_values`, `prop_model_based_lsm_simulation` | Scheitern mit `Datenverzeichnis bereits in Benutzung` (geteilte/kollidierende Pfade bei parallelen/Proptest-Läufen). Eindeutige `TempDir::new()` je Proptest-Case erzwingen. |
| **Ungeklärt (FD-Leak)** | **1** | `test_file_descriptor_leak_on_repeated_open_close` | Meldet `23 -> 11` (Richtung unklar, vermutlich Messung prozessweiter `/proc/self/fd` während paralleler Tests). Mit `--test-threads=1` bzw. prozessisolierter FD-Zählung prüfen. |
| **Root-Umgebung** | **3** | `test_wal_rotate_and_seal_readonly_guarantee`, `test_chaos_dropped_write_error_propagation_and_recovery`, `test_flush_durability_on_failure` | Root umgeht POSIX-`chmod` (`0444`); als `nobody` (`setpriv`) grün. Tests sollten bei `geteuid() == 0` sauber mit Hinweis überspringen oder Capabilities droppen. |

#### Weitere Store-/Durability-Befunde (D-02 bis D-06)

| ID | Schwere | Befund & technische Einordnung | Beleg | Status am `HEAD` |
| --- | --- | --- | --- | --- |
| **D-02** | **Hoch** | **WP-2B Stufe 2 (`CommitOrderGate`) & D-26 blockiert + Normverstoß in `commit_tests.rs:391`:** D-26 (Leader hält `commit_mutex` über I/O) trägt weiterhin den Status „vorgeschlagen, Freigabe durch zweite Person steht aus“. Zudem heißt der Test in `commit_tests.rs:391` `test_group_commit_leader_releases_commit_mutex_during_disk_io` und kommentiert `try_lock() MUST succeed`, asserted aber das Gegenteil (`try_lock_res.is_err()`, Verstoß gegen Regel 9). **Quantitative Bewertung (PR #6118):** `fsync` macht 71,5–73,0 % der Einzel-Commit-Zeit (~295 µs) aus, der Software-Anteil liegt bei ~3 %. Option A (`CommitOrderGate`) bringt bei Einzel-Writern kaum Nutzen, kann aber bei Multi-Writer-Pipelines (überlappende Batch-Vorbereitung während `fsync`) helfen; erfordert vorab `ssi.forget_range` (`contextra-mvcc` WP-M2) und ein Loom-Modell. | `docs/ENTSCHEIDUNGEN.md` D-26, `crates/contextra-store/src/lsm/tests/commit_tests.rs:391-440`, `evidence/2026-12-01-store-commit-durchsatz/README.md` §8 | **Offen (Freigabe + Loom)** |
| **D-03** | **Mittel** | **Flusher-Codehygiene (`wal/flusher.rs`):** `has_more_in_flight` liefert bei `guards_len == 0` pauschal `true` (Zeile 396–400), was die D-04-Leerlaufkürzung für ungeschützte Appends aushebelt; zudem ist die `rx.try_recv()`-Drain-Schleife mehrfach dupliziert (Zeilen 368–388 und 421–441). | `crates/contextra-store/src/wal/flusher.rs:368-446` | **Offen** |
| **D-04** | **Mittel** | **Poison-Fehler verlieren Typsicherheit:** `wal/flusher.rs` serialisiert `PoisonCause` in `ContextraError::Storage(String)`. Aufrufer können `Poisoned` nicht typsicher von `DurabilityOutcomeUnknown` unterscheiden (Handoff H-1 / DEC-12). | `crates/contextra-store/src/wal/flusher.rs` | **Offen** |
| **D-05** | **Mittel** | **Range-Scan-Allokationslücke (3,15× `redb`):** DHAT zeigt `242 623 B` / `1 089,8` Blöcke je 500er-Scan (`read.rs:347`), wovon `1 000` Blöcke aus doppeltem `to_vec()` stammen. Ursache ist die Trait-Signatur `StorageEngine::scan -> BoxFuture<'a, Result<Vec<(Vec<u8>, Vec<u8>)>>>` in `contextra-ports` (H-4). Zusätzlich kostet `BoxFuture` bei `put`/`commit` `2 232 B` je Commit (H-5, von insgesamt `7,98 KB` / `45,7` Blöcken). | `crates/contextra-ports/src/storage.rs:242-257`, `evidence/2026-12-01-store-commit-durchsatz/README.md` §2.2, §2.3, §7 | **Offen (H-4 / H-5)** |
| **D-06** | **Mittel** | **WAL-Integritätsschlüssel (WP-5):** `0600`-Dateirechte, `Zeroizing<[u8; 32]>` im RAM und `KeyManager` als Standardpfad (statt Dateifallback `.wal_integrity_key`) stehen noch aus. | `docs/contextra-stabilisierung-implementierungsspezifikation.md` §12.1 | **Offen** |

---

### 2.3 Statische Gates, Supply Chain, `unsafe` & Panic-Oberfläche (P1)

| ID | Schwere | Befund & technische Ursache | Beleg | Status am `HEAD` |
| --- | --- | --- | --- | --- |
| **G-01** | **Hoch** | **`cargo fmt --all --check` rot (`rc=1`):** 2 023 Zeilen Formatierungs-Diff (u. a. in `contextra-text`, `contextra-types`, `contextra-simd`, `contextra-vector`). | `logs/039_fmt.log`, `failures.md:17-222` | **Offen** |
| **G-02** | **Hoch** | **`cargo clippy` bricht vor `contextra-store` ab:** `contextra-crypto` erzeugt **34 Fehler** (u. a. `ContextraError::GraphRepairFailed` deprecated in `deletion_proof/creation.rs:398`, `clippy::indexing_slicing` in `kdf.rs:224,228` u. a., `cast_possible_truncation` in `wal_crypto.rs:442,444,449`, `doc_lazy_continuation` in `wal_crypto.rs:490`); `contextra-testkit` erzeugt **5 Fehler** (`manual_contains` in `canary.rs:250`, `nonminimal_bool` in `fault_vfs.rs:253`, verbotene `std::env::var`/`var_os`/`Instant::now` in `bench_support.rs:18,48,87`). Ohne `--keep-going` und Behebung in Ring 0 wird `contextra-store` nie gelintet (H-6). | `logs/040_clippy.log:350-459` | **Offen** |
| **G-03** | **Hoch** | **Supply Chain (`cargo audit` & `cargo deny` rot):**<br>• **Vulnerability (FAIL):** `RUSTSEC-2026-0620` (`curve25519-dalek 4.1.3` via `ed25519-dalek 2.2.0` in `contextra-crypto` — AVX-512 Scalar Multiplication Arithmetic Bug, Fix `>= 5.1.0`).<br>• **Unsound (4 Advisories):** `RUSTSEC-2026-0253` (`lru 0.16.4`, UAF in `LruCache::pop()`), `RUSTSEC-2026-0386` (`tokio 1.53.1`, `AsyncFd::new` I/O-Safety), `RUSTSEC-2026-0486` (`rustix 1.1.4`, uninitialized `xattr` buffer), `RUSTSEC-2026-0205` (`scc 2.4.0`, in `deny.toml` ignoriert).<br>• **Unmaintained (3 Advisories):** `RUSTSEC-2025-0141` (`bincode 1.3.3`), `RUSTSEC-2025-0057` (`fxhash 0.2.1`), `RUSTSEC-2024-0384` (`instant 0.1.13`).<br>• **`deny.toml`-Altlasten:** `RUSTSEC-2024-0384` falsch als `# number_prefix` kommentiert (ist `instant`), tote `ignore`-Einträge (`RUSTSEC-2024-0436` `paste`, `RUSTSEC-2026-0285` `rustls`), fehlende Ablaufdaten, doppeltes `cpufeatures` (`0.2.17` + `0.3.1`), ungenutzte Lizenz-Einträge (`ISC`, `CDLA-Permissive-2.0`, `MPL-2.0`). | `logs/042_deny.log`, `logs/043_audit.log`, `deny.toml:7-29` | **Offen** |
| **G-04** | **Hoch** | **Panic-Oberfläche wächst weiter (2 533 Stellen):** Im Nicht-Test-Code wurden `2 533` Stellen gezählt (zuvor `2 529`): `store=1256` (489 `unwrap`, 753 `expect`, 14 `panic!`), `graph=587` (556 `unwrap`, 31 `expect`), `engine=445` (428 `unwrap`, 4 `expect`, 11 `panic!`, 2 `unreachable!`), `checkpoint=79` (61/15/3), `vector=79` (19/56/4), `types=68` (59/9), `mcp=10` (10 `unwrap`), `text=7` (6 `expect`, 1 `panic!`), `crypto=1`, `mvcc=1`. Es fehlt ein `.panic-baseline.json`-Ratchet im CI. | `logs/038_panic_flaeche.log` | **Offen** |
| **G-05** | **Mittel** | **`unsafe`-Inventar (`store=1`) & irreführende Runner-Meldung:** `037_unsafe_inventar.log` meldet `simd=326`, `sys=24`, `store=1`. `contextra-store/src/lib.rs:30` erzwingt jedoch `#![forbid(unsafe_code)]` — der Scanner zählt vermutlich ein Kommentar-/String-Vorkommen in `store`, muss aber verifiziert werden. Zudem druckt `summary.md:265` „(alle erhalten Miri/ASan)“, obwohl alle Miri/ASan-Schritte abgebrochen wurden. | `logs/037_unsafe_inventar.log`, `summary.md:265`, `crates/contextra-store/src/lib.rs:30` | **Offen** |

---

### 2.4 Performance, Architektur & Korrektheit der RAG-Speicherkerne (P1 / P2)

| ID | Crate / Bereich | Schwere | Befund & technische Einordnung | Beleg | Status am `HEAD` |
| --- | --- | --- | --- | --- | --- |
| **P-01** | `contextra-graph` | **Hoch** | **Deep-Clone bei jeder Kantenmutation (`O(E·(N+E))`):** `InnerWriteGuard::drop` klont bei `self.changed == true` weiterhin das komplette `GraphInner` für `arc_swap.store(Arc::new((*self.guard).clone()))`. Jede Schleife über `E` Kanten skaliert quadratisch. | `crates/contextra-graph/src/csr/inner/mod.rs:176-181` | **Offen (am HEAD verifiziert)** |
| **P-02** | `contextra-vector` | **Mittel** | **2 vorbestehend rote Mmap-Tests:** `mmap_malformed_data_test::test_mmap_connection_len_overflow_returns_err` (`Format(DocIdWidth)`) und `mmap_neighbor_validation::corrupt_neighbor_id_is_skipped` (`Corrupt { section: Trailer, kind: Checksum }`). Im Stash-Lauf von PR #6119 auf unverändertem `HEAD` bestätigt. | `evidence/2026-12-01-wp14-distance-validation/README.md:98-103` | **Offen** |
| **P-03** | `contextra-vector` / `simd` | **Mittel** | **Distance-Restlücken & ungetestete Targets:** (1) `compute_distance` (untrusted, 1536d) liegt bei **1,44×–1,59×** (Median ~1,55×) gegenüber `simd_auto` — verfehlt das `≤ 1,5×`-Ziel knapp wegen des separaten 85–90-ns-Prüfdurchlaufs; integrierte NaN/Inf-Prüfung im Kernel (mit exaktem Fallback bei Overflow) wäre nötig. (2) Legacy-Wrapper `euclidean_distance_sq_u8`/`dot_product_u8` fallen bei ungleichen Längen still auf `zip`-Abschneiden im Skalarkern zurück; `map_simd_err` verliert Fehlertypen. (3) `all_finite_neon` (`aarch64`) unkompiliert; AVX-512-VNNI-Pfad auf Hardware ungetestet; `KernelTable` noch `pub` (`dispatch.rs:97`). | `evidence/2026-12-01-wp14-distance-validation/README.md:39-55`, `crates/contextra-vector/src/distance.rs:550-687`, `crates/contextra-simd/src/dispatch.rs:97` | **Offen** |
| **P-04** | `contextra-vector` (WP-14B) | **Mittel** | **RCU vs. `INV-VEC-ZEROIZE-1`:** `contention_bench` auf 2 vCPU zeigte kein Lock-Problem (p99-Verhältnis `1,00 / 0,93 / 0,97` bei 1/4/8 Writern; Scheduler-Rauschen dominiert). Re-Messung auf `≥ 8` dedizierten Kernen nötig; erst bei echtem Engpass folgt die Produktentscheidung zu Epoch-Drain (Option a). | `evidence/2026-12-01-wp14b-contention-baseline/README.md` | **Stop-Point** |
| **P-05** | `contextra-text` | **Mittel** | **Analyzer-Testlücke & Semantikdefekt:** (1) Nach dem Flat-Trie-/Stack-DP-Umbau fehlen Differential-/Golden-Tests (`≥ 500` Komposita) und ein 0-Allokations-Nachweis (`compound_splitter.rs` hat 0 `#[test]`). (2) `min_component_len` prüft in `compound_splitter.rs:234` nur die Gesamtlänge (`n <= self.min_component_len`), nicht die Länge der Teilkomponenten. (3) `text_bench.rs:50-67` testet die englische Pipeline auf deutschem Text. | `crates/contextra-text/src/morphology/compound_splitter.rs:232-236`, `crates/contextra-text/benches/text_bench.rs:44-68` | **Offen** |
| **P-06** | `contextra` / `engine` / `checkpoint` | **Hoch** | **Facade/Engine/Checkpoint-Defekte:**<br>(1) `test_tdel_3_proof_verification_fails_with_invalid_key` ist ein `BLOCKED`-Scheintest (PR #6121, `contextra-crypto` fehlt als Dev-Dep).<br>(2) `open_compliance_profile_succeeds_without_license` (Sovereign-Lizenz-Gate vs. Testannahme; Produktentscheidung offen).<br>(3) `test_tenant_drop_collection_invalidates_cache_and_clears_data` (Migration auf `drop_collection_with_erasure` + D-06 `Err(Erased)` vor `Completed`).<br>(4) `AUTO_EXTRACTION_REGISTRY` (`auto_extraction.rs:155-227`) nutzt prozessweites `LazyLock` mit `Arc::as_ptr(&self.kv_locks) as usize` ohne Eviction -> unbegrenztes Wachstum + Adresswiederverwendung.<br>(5) `relate_with_provenance` (`relate.rs:49-82`) ruft nach `storage.put` auf `?`-Fehlerpfaden (`DocId::from_key` Zeile 61/71) kein `db_tx.rollback()` auf und nutzt `dummy_doc_id`.<br>(6) `NoopLlmGenerator` liefert stilles `Ok("[]")`.<br>(7) `HardlinkCloneResult::wal_tail_offset` ist immer `None` (`hardlink_cloner.rs:138`). | `crates/contextra/tests/deletion_e2e.rs:139-164`, `crates/contextra-engine/src/collection/crud/auto_extraction.rs:155-227`, `crates/contextra-engine/src/collection/relate.rs:49-82`, `crates/contextra-checkpoint/src/hardlink_cloner.rs:132-138` | **Offen** |
| **P-07** | Workspace / `bench` | **Hoch** | **Verwaiste Crates & Harness-Stub:** `crates/contextra-ingest` (140 Dateien, ~30k LoC), `crates/contextra-infer-onnx` und `crates/contextra-infer-ollama` existieren im Repo, sind aber weder in `Cargo.toml` (`members`) noch in `capabilities.toml` registriert und laufen in keinem Gate. `run_scenario_b` (`benchmarks/contextra-bench/src/main.rs:712-720`) gibt unbedingt `CapabilityUnsupported` zurück. | `Cargo.toml:3-24`, `capabilities.toml`, `benchmarks/contextra-bench/src/main.rs:712-720` | **Offen (am HEAD verifiziert)** |
| **P-08** | `docs/` | **Mittel** | **Dokumentations-Drift & Redundanz:** Konkurrierende Master-Pläne (`contextra-stabilisierung-implementierungsspezifikation.md` vs. `contextra-quelle-der-wahrheit.md`), fehlendes `docs/erasure/13-contextra-testkit.md` (`invariant_coverage`-Test rot), `INV-FSYNC-1` fehlt in `docs/SPEC.md` (0 Treffer), tote Verweise (`SPEC §7.7`), `CLAUDE.md` §3/§5 veraltet. | `CLAUDE.md:69-79`, `docs/` | **Offen** |

---

## 3. Konsolidierter Maßnahmen- und Stabilisierungsplan

Die Reihenfolge ist strikt nach **Blocker-Abbau (P0) → CI-Gates & Store-Stabilität (P0/P1) → Architektur- & Performance-Hebel (P1) → Hygiene, Doku & Validierter Gesamtnachweis (P2–P4)** gegliedert. Jedes Arbeitspaket folgt `AGENTS.md` Regel 10 (**ein Paket pro PR**, Rot-vor-Grün).

### Phase 1: P0 — Build, Testbarkeit & CI-Gates sofort wiederherstellen

#### WP-P0-1: `contextra-vector` Build-Bruch & Mmap-Rotfälle beheben
- **Scope:** `crates/contextra-vector` (`B-01`, `P-02`).
- **Maßnahmen:**
  1. In `crates/contextra-vector/src/diskann/vector_index_impl.rs:184` den fehlerhaften Aufruf `crate::casting::u64_to_usize(self.inner.tombstones.read().len())?` entfernen und `self.inner.tombstones.read().len()` direkt verwenden (Rückgabetyp ist bereits `usize`).
  2. Die zwei vorbestehend roten Mmap-Tests (`mmap_malformed_data_test::test_mmap_connection_len_overflow_returns_err` und `mmap_neighbor_validation::corrupt_neighbor_id_is_skipped`) gegen Header-v4-/Trailer-Prüfungen triagieren und fixen (ohne Test-Assertions abzuschwächen).
- **Abnahme:** `cargo test -p contextra-vector --locked --all-features --no-fail-fast` komplett grün (`0 failed`).

#### WP-P0-2: CI-Gates entblocken (`fmt`, `clippy`, `deny`, `audit`)
- **Scope:** Workspace-weit (`G-01`, `G-02`, `G-03`).
- **Maßnahmen:**
  1. **Formatierung:** Separater, reiner `cargo fmt --all`-Commit (Commit-Hash in `.git-blame-ignore-revs` eintragen).
  2. **Clippy-Blocker in Ring 0:**
     - `crates/contextra-crypto`: alle 34 Fehler beheben (`GraphRepairFailed` ersetzen, `indexing_slicing` durch `.get(...)` ersetzen, `u32::try_from` in `wal_crypto.rs:442-449`, Doc-Einrückung `:490`).
     - `crates/contextra-testkit`: alle 5 Fehler beheben (`canary.rs:250`, `fault_vfs.rs:253`, `bench_support.rs:18,48,87` auf `Clock`-Port bzw. saubere Runner-Konfiguration umstellen).
     - Danach `cargo clippy --workspace --all-targets --keep-going -- -D warnings` ausführen, um auch `contextra-store` vollständig zu prüfen.
  3. **Supply Chain:**
     - `curve25519-dalek` auf `>= 5.1.0` heben (`RUSTSEC-2026-0620`; Kompatibilität mit `ed25519-dalek` prüfen, ggf. Major-Upgrade).
     - `lru`, `tokio`, `rustix` (und `cpufeatures`-Duplikat) per `cargo update` auf gepatchte Versionen aktualisieren.
     - `bincode` (1.3.3), `fxhash` (0.2.1), `instant` (0.1.13), `scc` (2.4.0) bewerten: entweder ersetzen (z. B. `ahash` statt `fxhash`) oder befristete `ignore`-Einträge mit korrektem Kommentar und Ablaufdatum in `deny.toml` pflegen; tote Einträge (`paste`, `rustls`, ungenutzte Lizenzen) entfernen.
- **Abnahme:** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo deny check` und `cargo audit` liefern jeweils `rc=0`.

#### WP-P0-3: Store-Rotfälle & `stress__store`-Timeout abbauen
- **Scope:** `crates/contextra-store`, `tools/contextra_bench_all.py` (`B-02`, `D-01`).
- **Maßnahmen:**
  1. **Echter Code-Bug:** `test_memtable_shard_for_monotonicity_and_prefix_distribution` — Monotonie-Fehler in `memtable::shard_for` beheben.
  2. **Direct-FS-Guard (`INV-IO1`):** `io_seam.rs` von 24 auf `≤ 20` direkte FS-Aufrufe reduzieren (`production_code_does_not_grow_direct_fs_usage` grün); `test_no_test_hooks_in_release_api` und `test_no_encryption_or_legacy_features` bereinigen.
  3. **Kaputte Fixtures:** `test_recovery_fd_exhaustion_regression` (monotone Seq statt doppelte Seq `1`) und `test_wal_recovery_linear_throughput_no_runtime_stall` (konsistenter Integrity-Key) korrigieren.
  4. **Determinismus & Isolation:** Timing-Flakes (`wal_backpressure`, `system_pressure`, `follower_timeout`, `observer`, `wal_append_blocks`) auf Latches/Barrieren statt fester `sleep`-Annahmen umstellen; Dir-Lock-Kollisionen (`differential_*`, `prop_model_based_*`) durch eindeutige `TempDir::new()` pro Run isolieren; `test_file_descriptor_leak_on_repeated_open_close` isoliert prüfen; Root-Checks (`test_wal_rotate_and_seal_readonly_guarantee` etc.) bei `geteuid() == 0` sauber behandeln.
  5. **Runner-Build (`B-02`):** In `tools/contextra_bench_all.py` Build-Step (`--no-run`) und Execution-Step trennen, `CARGO_BUILD_JOBS` am verfügbaren RAM deckeln (max. 2–4 Jobs bei 9 GiB RAM) und `cargo nextest` nutzen (wie im H-D-Lauf: 492 s statt > 3600 s).
- **Abnahme:** `cargo nextest run -p contextra-store --locked --features fault-injection,inspect,legacy-wal-key,test-hooks` komplett grün (`0 failed`).

#### WP-P0-4: `contextra-graph` Release-Testfehler beheben
- **Scope:** `crates/contextra-graph` (`B-03`).
- **Maßnahmen:**
  1. `test_sentinel_txid_zero_debug_assert_panics` (`basic_tests.rs:605`) und `test_wallclock_txid_debug_assert_panics` (`basic_tests.rs:586`) mit `#[cfg(debug_assertions)]` versehen.
  2. `test_forward_push_performance_benchmark_vs_dense` (`ppr/tests/context_tests.rs:780`): harte Wanduhr-Speedup-Assertion (`>= 50x`) aus dem Unit-Test entfernen und in einen Criterion-Benchmark überführen; im Unit-Test nur numerische Äquivalenz prüfen.
- **Abnahme:** `cargo test --release -p contextra-graph --locked --lib` (`220 passed, 0 failed`).

---

### Phase 2: P1 — Architektur-, Concurrency- & Performance-Hebel

#### WP-13: `contextra-graph` Base + Delta (`O(E·(N+E))` → amortisiert `O(1)`)
- **Scope:** `crates/contextra-graph/src/csr/` (`P-01`).
- **Zielarchitektur:** Trennung in unveränderlichen `CsrBase` + leichtgewichtigen `GraphDelta` (inkrementelle Adjazenz-Overlays) + separaten `GraphWriterState` (Staging-Maps aus dem RCU-Snapshot entfernen), sodass `InnerWriteGuard::drop` (`csr/inner/mod.rs:178`) keinen tiefen Klon des gesamten Graphen mehr auslöst.
- **Abnahme:** `proptest` gegen Referenzmodell grün; `5k/15k` zu `1k/3k` ≤ 6×; `harness_scale__100000` läuft ohne SIGKILL/OOM (`≤ 4 GiB` RSS).

#### WP-2B Stufe 2 & WP-3B Rest: Store-Concurrency, Flusher-Hygiene & Zero-Copy-Scan
- **Scope:** `contextra-store`, `contextra-mvcc`, `contextra-ports` (`D-02`..`D-05`).
- **Maßnahmen:**
  1. **D-26 & `CommitOrderGate`:** Zweite-Person-Freigabe für D-26 einholen. Normverstoß in `commit_tests.rs:391` auflösen. Falls Multi-Writer-Pipelining per Benchmark auf echtem Medium belegt wird: `ssi.forget_range` (`contextra-mvcc` WP-M2) + `CommitOrderGate` (`Ticket`/`Turn`/`quiesce`) hinter Feature-Flag `commit_order_gate` inkl. Loom-Modell und Crash-Test („Kill zwischen Append und Apply“) umsetzen.
  2. **Flusher & Poison (`D-03`, `D-04`):** `guards_len == 0`-Sonderzweig in `wal/flusher.rs:397` aus dem Produktionspfad entfernen, Drain-Schleife deduplizieren und `DurabilityOutcomeUnknown` / `Poisoned` typsicher bis in `ContextraError` (Ring 0) durchreichen.
  3. **Range-Scan & `BoxFuture` (`D-05`, H-4/H-5):** `StorageEngine::scan` / `scan_bounded` in `contextra-ports/src/storage.rs:242` auf `Bytes`-Paare oder Streaming-Callback umstellen, um die 1 000 `to_vec()`-Kopien je 500er-Scan zu eliminieren und unter `≤ 3× redb` (Ziel `~1,0–1,5×`) zu kommen.
- **Abnahme:** `redb_comparative_bench` (`range_scan` ≤ 3× `redb`), `lsm_commit_probe` und Loom-Tests grün.

#### WP-11 / WP-12: Facade, Engine, Checkpoint & Verwaiste Crates
- **Scope:** `contextra`, `contextra-engine`, `contextra-checkpoint`, `Cargo.toml`, `capabilities.toml` (`P-06`, `P-07`).
- **Maßnahmen:**
  1. Produkt-/Architekturentscheidungen einholen für:
     - `contextra-crypto` als Dev-Dependency in `contextra` (für echten `DeletionProof`-Test `test_tdel_3_...`).
     - Lizenz-Gate bei `PerformanceProfile::Compliance` (`open_compliance_profile_succeeds_without_license`).
     - Verbleib von `contextra-ingest`, `contextra-infer-onnx`, `contextra-infer-ollama` (entweder sauber in `Cargo.toml` + `capabilities.toml` + CI-Gates aufnehmen oder entfernen) sowie `run_scenario_b` in `contextra-bench`.
  2. `AUTO_EXTRACTION_REGISTRY` (`auto_extraction.rs:155`) aus dem globalen `LazyLock` in den `Collection`-Zustand verschieben (kein Memory-Leak, keine Pointer-Wiederverwendung).
  3. `relate_with_provenance` (`relate.rs:49-82`) mit Drop-Rollback-Guard absichern und `dummy_doc_id` bereinigen; `NoopLlmGenerator` fail-closed machen oder explizit als Test-Stub kennzeichnen; `HardlinkCloneResult::wal_tail_offset` mit dem WAL-Manager verdrahten oder Schnittstelle bereinigen.
  4. `test_tenant_drop_collection_invalidates_cache_and_clears_data` auf `drop_collection_with_erasure` + D-06 (`Err(Erased)` vor `Completed`) umstellen.

#### WP-14 / WP-15 Rest: Vector, SIMD & Text
- **Scope:** `contextra-vector`, `contextra-simd`, `contextra-text` (`P-03`, `P-04`, `P-05`).
- **Maßnahmen:**
  1. `contextra-simd` / `vector`: `KernelTable` auf `pub(crate)` einschränken; Legacy-`u8`-Wrapper mit stillem `zip`-Abschneiden als `#[deprecated]` markieren; `all_finite_neon` auf `aarch64` in CI bauen; VNNI-Test auf Zielhardware nachholen; optional NaN/Inf-Erkennung direkt in die Distanz-Kernels integrieren, um `compute_distance` (untrusted) von `1,55×` auf `≤ 1,2×` zu drücken.
  2. `WP-14B` (`contention_bench`): Messung auf Maschine mit `≥ 8` dedizierten Kernen wiederholen; nur bei nachgewiesenem Reader-p99-Anstieg Epoch-Drain (Option a) entscheiden und umsetzen.
  3. `contextra-text`: Golden-/Differential-Test (`≥ 500` Komposita) und 0-Allokations-Test für `decompose` ergänzen; `min_component_len` auf Teilkomponenten anwenden; `text_bench` korrigieren (englischer Text für englische Pipeline).

---

### Phase 3: P2/P3 — Sicherheit, Panic-Ratchet & Dokumentations-Konsolidierung

#### WP-5 & WP-8: WAL-Key-Härtung, `unsafe`-Verifikation & Panic-Ratchet
- **Scope:** `contextra-store`, `tools/zero_panic_analyzer.py`, CI (`D-06`, `G-04`, `G-05`).
- **Maßnahmen:**
  1. `.wal_integrity_key` mit `0600`-Rechten, `Zeroizing<[u8; 32]>` im RAM und `KeyManager` als Standardpfad härten.
  2. `unsafe`-Inventar-Scanner prüfen, warum `store=1` trotz `#![forbid(unsafe_code)]` gemeldet wird, und Runner-Ausgabe in `summary.md` korrigieren (Miri/ASan-Status nur bei tatsächlichem Lauf als geprüft melden).
  3. `.panic-baseline.json` pro Crate mit aktuellem Stand (`2 533`) als CI-Ratchet verankern (keine neuen `unwrap`/`expect`/`panic!` im Produktionscode) und kritische Store-Durability-Pfade (`1 256` Stellen) priorisiert abbauen.

#### WP-11: Dokumentations-Konsolidierung
- **Scope:** `docs/`, `CLAUDE.md` (`P-08`).
- **Maßnahmen:**
  1. Dieses Dokument zusammen mit `docs/contextra-quelle-der-wahrheit.md` und `docs/ENTSCHEIDUNGEN.md` als maßgeblichen Stabilisierungsstand führen; überholte Pläne (`contextra-stabilisierung-implementierungsspezifikation.md`, alte Rev4/v4.1-Stände) klar als archiviert markieren.
  2. `docs/erasure/13-contextra-testkit.md` anlegen (entblockt `invariant_coverage::every_invariant_test_id_exists_or_is_pending`).
  3. `INV-FSYNC-1` in `docs/SPEC.md` verankern, tote Verweise (`§7.7`) bereinigen und `CLAUDE.md` §3/§5 auf aktuellen `HEAD` bringen.

---

### Phase 4: Validierter Gesamtnachweis auf sauberem Zielhost

Voraussetzung für den Abschluss der Stabilisierung ist ein **vollständiger, nicht abgebrochener Lauf** von `tools/contextra_bench_all.py` auf einem dedizierten Messhost:

1. **Host-Vorbereitung (Gate-Anforderungen):**
   - `sudo swapoff -a` (`Swap = 0`).
   - `ulimit -Hl unlimited` (`RLIMIT_MEMLOCK` für `sys_bench` / `mlock(FailClosed)`).
   - `> 30 GiB` freier Speicher auf dediziertem `ext4`-/`xfs`-Blockgerät (`findmnt -T` protokolliert, Median-`fsync` ≥ 20 µs).
   - Mindestens 8 dedizierte CPU-Kerne, `≥ 16 GiB` RAM, Idle-Last `< 1.0`.
2. **Abnahmekriterien für den Gesamtlauf:**
   - **0 `FAIL`**, **0 `PENDING`**, **0 `ABGEBROCHEN`** über alle Phasen (`setup`, `build`, `check`, `stress`, `bench`, `harness`).
   - Alle 32 Benchmarks mit Median-CV `< 15 %`, inklusive `redb_comparative_bench` (`range_scan ≤ 3×`), `distance_bench` und `contention_bench` (`≥ 8` Kerne).
   - Alle 48 Deep-Checks (**Loom, Miri, ASan, TSan, Fuzz**) im Nightly-Profil vollständig ausgeführt und grün.
