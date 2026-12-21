# Contextra — Benchmark-Auswertung, Systemanalyse & Aktuelle Spezifikation (Stand 2026-12-17)

> **Status:** Eigenständige Gesamtspezifikation und verifizierte Evidenz-Baseline (ersetzt bisherige Einzeldokumente).  
> **Messlauf:** Commit `f9e595156` (`main`, sauberer Worktree, `Cargo.lock` SHA-256 `ed03967644cda99cc24d57bfedb1ae28a3e7dc0aba8894fddb6b419b004f4512`), Start `2026-12-17T16:43:44Z`, Ende `2026-12-18T01:19:28Z`, Gesamtdauer **515,7 min** (~8 h 36 min), Profil `laptop`, Exit-Code `1`.  
> **Rolle & Fokus:** Systemprogrammierung, Durability, Concurrency, SIMD/Vektor-Kerne und RAG-Speicher-Engine.

---

## 1. Executive Summary & Gesamtbewertung

Dieser Lauf ist der erste vollständige End-to-End-Benchmark (Setup, Build, Statische Gates, Stress-Tests, Criterion-Mikrobenchmarks, E2E-Harnesses, Loom, Miri, ASan, TSan, Fuzzing, Power-Loss P6, E2E-Acceptance) seit über 10 Tagen. Alle 286 geplanten Schritte wurden ausgeführt (**0 `SKIPPED`**, keine stillen Lücken).

| Kategorie | Anzahl | Anteil | Bewertung |
|---|---:|---:|---|
| **PASS** | 233 | 81,5 % | Kern-Durability (`store` Stress 753 Tests x 6 Läufe, Power-Loss P6 5/5, `fsync`-Syscall-Nachweis), Krypto, Text, Graph-TSan, `sys`-Miri/ASan grün |
| **FAIL** | 50 | 17,5 % | 6 reproduzierbare Test-/Gate-Fehler (über 6 Läufe vervielfacht), 8 fehlende `cargo-fuzz`-Metadaten in `ingest`, 2 Loom-Attrappen, 1 invalider Bench (Swap-Thrashing), 1 Bench-Panic, 3 Scale-Harness-Abbrüche beim Erase, 4 Sanitizer-Fehlschläge, 1 Clippy-Fehler |
| **TIMEOUT** | 1 | 0,3 % | `miri__store__sb` nach 20 min Zeitlimit (0 ok, 19 ausgelassen) |
| **PARTIAL** | 1 | 0,3 % | `miri__store__tb` nach 20 min Zeitlimit (5 ok, 2 ausgelassen inkl. `fsync` unter Miri) |
| **INFO** | 1 | 0,3 % | Messumgebungs-Gate (`RLIMIT_MEMLOCK = 8192 KiB`, ruhender Swap 750 MiB) |
| **SKIPPED** | 0 | 0,0 % | Vollständige Evidenzerfassung ohne Auslassungen |

### Kernergebnisse auf einen Blick (Principal-Engineering-Bewertung)

1. **Durability & Crash-Sicherheit (Stark):**
   - Alle 5 erschöpfenden **Power-Loss-P6-Tests** (`p6_full_single_op`, `p6_full_batch`, `p6_full_segment_rollover`, `p6_full_group_commit`, `p6_full_aead`) bestanden.
   - `fsync_syscall_check` via `strace` wies **11.244 echte Sync-Syscalls** auf `ext4` (`/dev/nvme0n1p3`) nach (Median `1.998 ms` inkl. strace-Overhead; Roh-Hardware-Probe: Overwrite-Median `4,68 ms`, Append-Median `5,48 ms`).
   - Im `storebench`-SIGKILL-Crash-Test (50 Zyklen) gingen bei **4.788 quittierten Writes** exakt **0 Writes** verloren (`lost = 0`, `partial = 0`, `open_failures = 0`), bei **0 Byte-Treffern** nach Löschung (vs. 2 Residuen bei SQLite).
   - **Kritische Einschränkung:** Der E2E-Crash-Test `e2e_3_kill_during_bulk_ingest` schlägt fehl, weil nach einem `SIGKILL` während des Bulk-Ingests die Collection `default` beim anschließenden `search` nicht gefunden wird (`exit status 3: collection not found: default`). Katalog-/Collection-Erzeugung vor oder während Bulk-Ingest ist nicht crash-konsistent.

2. **Write Amplification & Kaltstart (Haupt-Engpass):**
   - In `r1_measure` (10.000 Chunks, `dim = 384`, Payload `17,84 MiB`) liegt die **Write Amplification bei `38,78x`** (clean) bzw. **`37,22x`** (WAL-Rest) — das verfehlt sowohl das R1-Ziel (`<= 3,5x`) als auch die R1-Pflichtgrenze (`<= 6,0x`) um mehr als das **6-Fache**.
   - Im `scale-100k`-Harness (`dim = 128`) steigt die Write Amplification auf **`110,4x` bis `116,96x`**.
   - Der Kaltstart bei 10.000 Chunks benötigt **`301,2 ms`** (clean) bzw. **`2.758,1 ms`** (bei `21,0 MiB` unbereinigtem WAL-Rest / `10.002` Frames Replay). Im `storebench`-Vergleich (10.000 Chunks, `dim = 384`) öffnet `contextra` in **`490,6 ms`** bei **`101,1 MiB` RSS**, während SQLite in **`10,17 ms`** bei **`9,4 MiB` RSS** öffnet. Dafür ist `contextra` bei der 1-Thread-Suche **7,7x schneller** (`3,22 ms` vs. `24,87 ms`) und beim durablen Schreiben **2,9x schneller** (`352,5` vs. `121,1 Docs/s`).

3. **Concurrency, SIMD & Korrektheit (Konkrete Bugs gefunden):**
   - **SIMD-ULP-Bug (`contextra-simd`):** `kernels_stimmen_mit_skalar_auf_randlaengen` scheitert reproduzierbar (5/6 Stress-Läufe + ASan) bei `dot` mit Vektorlänge `n = 385` (Rest-Handling nach AVX2-Blöcken).
   - **Engine-Cutover-Race (`contextra-engine`):** `collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht` scheitert in allen 6 Stress-Läufen und unter TSan (`GenerationId(0) != GenerationId(1)`).
   - **Public-API-Overhead (`contextra-vector`):** `vector_public_*` ist **7,2x bis 13,6x langsamer** als `vector_trusted_*` / `simd_auto_*` (`806 ns` vs. `112 ns` bei `dim=384` Cosine; `1,55 µs` vs. `204 ns` im `distance_nan_impact_bench`) wegen NaN/Inf-Validierung auf jedem Aufruf.
   - **ASan Memory-Spike (`contextra-store`):** `differential_redb_under_memory_pressure_large_values` erkennt bei Op-Index 20 einen RSS-Anstieg um **`83,22 MiB`** (`87.261.184 Bytes` bei Schwelle `71.505.364 Bytes`, geschriebene Payload nur `1,40 MiB`).
   - **Loom-Attrappen:** `loom__store` (15 Tests) und `loom__testkit` (8 Tests) testen lokale Mock-Modelle statt Produktionscode; echte Produktions-Loom-Tests existieren nur in `engine` (3 ok) und `vector` (3 ok).

4. **Build-, Gate- & Harness-Blocker (Schnell behebbar):**
   - `clippy` rot in `contextra-text/src/memory_index.rs:219` (`Result::ok()` verstößt gegen Zero-Panic-/Fehlerbehandlungs-Gate).
   - `contextra-vector` reißt das API-Budget (`126 pub fn > 120` in `src/`).
   - `contextra-ingest/fuzz/Cargo.toml` fehlt `[package.metadata] cargo-fuzz = true` (alle 8 Fuzzer starten nicht).
   - `csr_traversal_bench` (`contextra-graph`) panikt sofort mit `InvalidInput("EntityId 0 is reserved and cannot be used")`.
   - `scale-100k` (`2000`, `10000`, `30000`) bricht am Ende nach Erreichen aller Insert-/Such-Intervalle beim Erase mit `Storage("erasure io error")` ab (Reopen-/Erase-Messung fehlt).
   - `r1_measure_smoke` erwartet 15 Metriken, der Bericht liefert inzwischen 16 (`16 != 15`).

---

## 2. Messumgebung, Hardware, Toolchain & `target/`-Artefakte

Alle Informationen aus der Laufzeitumgebung und dem Build-Verzeichnis `target/` sind hier vollständig erfasst, sodass nachgelagerte Analysen ohne direkten Zugriff auf `target/` oder `evidence/` auskommen.

### 2.1 Host, Hardware & Messbedingungen

| Parameter | Gemessener Wert | Bewertung / Auswirkung |
|---|---|---|
| **CPU** | AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx (8 logische Kerne) | Mobile Zen+-APU; AVX2 vorhanden (kein AVX-512) |
| **RAM** | 9 GiB (`10.120.436 KiB` / `9.883 MiB` gesamt) | Engpass bei parallelen Link-/Sanitizer-/Fuzz-Läufen |
| **Kernel / OS** | `Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41` (`#1 ZEN SMP PREEMPT`) | Liquorix-Kernel |
| **CPU-Governor** | `performance` | Stabil; keine Energiespar-Skalierung |
| **Last vor Start** | `last1_je_cpu = 0.03` | Saubere Baseline (< 0,25 Grenzwert) |
| **Dateisystem** | `ext4` auf `/dev/nvme0n1p3` (`rw,noatime`), `eatmydata = false` | Echtes Blockgerät; `durability_valid = True` |
| **fsync-Hardware-Probe** | Overwrite: `min 4,30 ms` / `median 4,68 ms` / `p99 7,76 ms`; Append: `min 3,22 ms` / `median 5,48 ms` / `p99 30,88 ms` | Echte NVMe-Persistierung ohne Cache-Täuschung |
| **Swap-Status** | `750 MiB` initial belegt (ruhend, `1026,6 MiB` am Ende) | `competitive_kv` durch **8.589 Swap-Seiten** `INVALID`; 8 weitere Benches durch 1–4 Swap-Seiten `DEGRADED` |
| **RLIMIT_MEMLOCK** | `soft = 8.388.608`, `hard = 8.388.608` (8 MiB) | `mlock(FailClosed)` in `sys_bench`/Compliance-Profil durch OS-Limit begrenzt |
| **Limits (`laptop`-Profil)** | `mem_limit_mb = 6144.0`, `min_mem_avail_mb = 768.0`, `swap_thrash_limit = 3000`, `thermal_pause_c = 88.0`, `thermal_abort_c = 98.5` | 1 Thermik-Pause bei `stress__vector__par_1`; Thermik-Spitze `94,2 °C` bei `harness_storebench` |
| **Build-Flags** | `native = False`, Overflow-Checks an (`False` für Aus-Flag), `RUSTFLAGS = ""` | Portabler `x86_64` Release-Build ohne `-C target-cpu=native` |

### 2.2 Compiler-, Toolchain- & `target/`-Metadaten

Aus `target/.rustc_info.json`, `target/criterion/backend.json` und dem `target/`-Artefaktbaum ergeben sich folgende exakte Build- und Target-Informationen:

- **Aktive Stable-Toolchain (`rust-toolchain.toml`):** `rustc 1.89.0 (29483883e 2025-08-04)`, `cargo 1.89.0 (c24e10642 2025-06-23)`, LLVM `20.1.7`, Host `x86_64-unknown-linux-gnu`.
- **Nightly-Toolchain (für `deep`: Loom, Miri, ASan, TSan, Fuzz):** `nightly` (mit `miri`, `rust-src` Sysroot und `cargo-fuzz` bereit).
- **Target-Features & Architektur-Konfiguration (`rustc --print cfg`):**
  - `target_arch = "x86_64"`, `target_endian = "little"`, `target_env = "gnu"`, `target_os = "linux"`, `target_pointer_width = "64"`
  - Basis-Features: `fxsr`, `sse`, `sse2`, Atomics: `8, 16, 32, 64, ptr`
  - Loom-Profile kompiliert mit `--cfg contextra_loom` und `--cfg loom` (beide mit `panic = "unwind"`, `debug_assertions`).
- **SIMD-Backend (`target/criterion/backend.json`):**
  - `simd_auto_backend`: **`"Avx2"`** (Laufzeit-Dispatch auf Ryzen 5 3500U)
  - `vector_public_backend`: **`"contextra-simd"`**
  - Geprüfte Benchmark-Dimensionen: `[128, 384, 768, 1536]`
  - `rustflags`: `""`

### 2.3 `target/`-Verzeichnisstruktur & Kompilierte Artefakte (~11,5 GiB gesamt)

| Verzeichnis / Datei | Größe | Inhalt & Relevanz |
|---|---:|---|
| `target/debug/` | 3,6 GiB | Dev-/Clippy-/Test-Artefakte (inkl. `arch-tests` und `e2e` Debug-Binaries) |
| `target/release/` | 3,1 GiB | Optimierte Release-Binaries, Criterion-Bench-Deps und Test-Binaries |
| `target/stress-fast/` | 2,5 GiB | Isoliertes Target-Dir für Nextest-Stress-Läufe (`[nextest +fast-build]`) |
| `target/x86_64-unknown-linux-gnu/` | 2,3 GiB | `release/`-Verzeichnis der 19 kompilierten `libFuzzer` (`cargo-fuzz`) Binaries (je 23 MiB – 80 MiB) |
| `target/criterion/` | 56 KiB | Lokaler Criterion-Cache (`backend.json` + `lsm_commit_probe/single_writer_1put_per_commit`) |
| `target/storebench-tmp/`, `target/tmp/` | je 4 KiB | Leere temporäre Arbeitsverzeichnisse |

**Release-Binaries in `target/release/`:**

| Binary | Größe | Funktion |
|---|---:|---|
| `contextra` | 13 MiB | Haupt-CLI-Binary (Ring 4) |
| `storebench` | 11 MiB | Vergleichs-Harness `contextra-store` vs. `SQLite` (inkl. SIGKILL-Crash-Test) |
| `scale-100k` | 5,2 MiB | Skalierungs-Harness (Insert, Search, Hybrid, RSS/PSS-Anon, Settle, Reopen, Erase) |
| `contextra-bench` | 4,8 MiB | Synthetischer Retrieval-Accuracy- & ANN-Benchmark |
| `r1-measure` | 4,7 MiB | R1-Spezifikations-Messharness (Clean Open & WAL-Rest, `smaps`-PSS, WA/SA) |
| `compare-baseline` | 481 KiB | Regressions-Vergleichstool für Benchmark-JSONs |

---

## 3. Workspace-Topologie & Statische Architektur-Gates (`check`)

### 3.1 Workspace-Mitglieder (22 Crates)

| Crate | Ring | Reife | Default-Member | Pfad | Interne `[dependencies]` | Cargo-Features |
|---|---|---|---|---|---|---|
| `contextra-crypto` | Ring 0 | beta | ja | `crates/contextra-crypto` | `contextra-ports`, `contextra-types` | `test-utils` |
| `contextra-graph` | Ring 0 | deferred | nein | `crates/contextra-graph` | `contextra-ports`, `contextra-types` | `edge-reinforcement`, `hyperedges`, `percolation`, `ports-compat`, `session-dag`, `test-utils`, `types-compat` |
| `contextra-ports` | Ring 0 | stable | ja | `crates/contextra-ports` | `contextra-types` | – |
| `contextra-simd` | Ring 0 | beta | ja | `crates/contextra-simd` | – | `simd-avx512`, `std` (Default: `std`) |
| `contextra-sys` | Ring 0 | beta | ja | `crates/contextra-sys` | – | – |
| `contextra-text` | Ring 0 | beta | ja | `crates/contextra-text` | `contextra-ports` (opt), `contextra-types` | `bm25f`, `domain-vocabs`, `inspect`, `std`, `types-compat` (Default: `std`, `types-compat`, `domain-vocabs`) |
| `contextra-types` | Ring 0 | beta | ja | `crates/contextra-types` | – | – |
| `contextra-vector` | Ring 0 | beta | ja | `crates/contextra-vector` | `contextra-ports`, `contextra-simd`, `contextra-sys`, `contextra-types` | `mmap`, `rabitq` |
| `contextra-checkpoint` | Ring 1 | alpha | nein | `crates/contextra-checkpoint` | `contextra-ports`, `contextra-types` | `fault-injection` |
| `contextra-store` | Ring 1 | beta | ja | `crates/contextra-store` | `contextra-crypto`, `contextra-ports`, `contextra-sys`, `contextra-types` | `fault-injection`, `memory-only-storage`, `test-hooks` |
| `contextra-infer-http` | Ring 2 | alpha | nein | `crates/contextra-infer-http` | `contextra-ports`, `contextra-types` (opt) | `client`, `http`, `ports-compat`, `types-compat` (Default: `client`, `ports-compat`) |
| `contextra-ingest` | Ring 2 | alpha | ja | `crates/contextra-ingest` | `contextra-types` | `all-formats`, `fmt-docx`, `fmt-email`, `fmt-pdf`, `fmt-text`, `xml`, `zip-container` (Default: `fmt-text`) |
| `contextra-adapt` | Ring 3 | alpha | nein | `crates/contextra-adapt` | – | `bandit`, `drift`, `flow-thompson`, `lyapunov`, `offpolicy`, `pid`, `rie-greedy`, `shadow-mode` |
| `contextra-engine` | Ring 3 | beta | ja | `crates/contextra-engine` | `contextra-crypto`, `contextra-ports`, `contextra-store`, `contextra-text`, `contextra-types`, `contextra-vector` | `calibration`, `decay-controller`, `dibud`, `test-utils` |
| `contextra` | Ring 4 | beta | ja | `crates/contextra` | `contextra-engine`, `contextra-infer-http` (opt), `contextra-ingest`, `contextra-ports`, `contextra-store`, `contextra-types` | `http-embeddings` (Default: `http-embeddings`) |
| `contextra-cli` | Ring 4 | alpha | ja | `crates/contextra-cli` | `contextra-mcp`, `contextra` | – |
| `contextra-mcp` | Ring 4 | beta | ja | `crates/contextra-mcp` | `contextra-ports`, `contextra-types`, `contextra` | `test-utils` |
| `contextra-arch-tests` | Tooling | – | ja | `tests/arch` | – | – |
| `contextra-bench` | Tooling | alpha | nein | `benchmarks/contextra-bench` | `contextra-engine`, `contextra-store`, `contextra-types`, `contextra-vector` | `external-benchmarks` |
| `contextra-e2e` | Tooling | alpha | nein | `tests/e2e` | – | `acceptance` |
| `contextra-testkit` | Tooling | beta | ja | `crates/contextra-testkit` | `contextra-ports`, `contextra-types` | `erasure-conformance`, `testkit` (Default: `testkit`, `erasure-conformance`) |
| `storebench` | Tooling | – | nein | `tools/storebench` | `contextra-text`, `contextra-types`, `contextra` | – |

*Hinweis zu `autotests = false`:* `contextra-crypto` hat 3 deklarierte `[[test]]`-Ziele und 1 nicht über Cargo eingebundene Top-Level-Testdatei (`aad_seal_open.rs`).

### 3.2 Ergebnisse der 18 `check`-Gates (17 PASS, 1 FAIL)

| Schritt | Status | Dauer | Ergebnis / Messwert |
|---|---|---:|---|
| `unsafe_inventar` | **PASS** | 2,2 s | **364 `unsafe`** strikt isoliert in 2 Inseln: `contextra-simd = 320`, `contextra-sys = 44`; alle übrigen 20 Crates = `0` |
| `panic_flaeche` | **PASS** | 0,8 s | **29** `unwrap`/`expect`/`panic!`/`todo` im Produktionscode, alle in `contextra-infer-http` (`24 unwrap`, `5 panic`); alle anderen 21 Crates = `0` |
| `fmt` | **PASS** | 4,8 s | `cargo fmt --check` sauber |
| `clippy` | **FAIL** | 511,2 s | **21/22 Crates grün**; rot in `contextra-text` (3 Fehler): `crates/contextra-text/src/memory_index.rs:219:52` nutzt `DocIdRaw::try_from(key.0).ok()` (`clippy::disallowed-methods`: kein stilles Verwerfen von Fehlern mit `.ok()`) |
| `check_tooling` | **PASS** | 0,2 s | `cargo-deny` und `cargo-audit` vorhanden |
| `deny` | **PASS** | 1,8 s | Lizenz-/Abhängigkeits-Policy sauber |
| `audit` | **PASS** | 1,7 s | Keine bekannten Security-Advisories |
| `zero_panic_clippy` | **PASS** | 161,8 s | Zero-Panic-Gate für alle 22 Crates grün |
| `arch_gate` | **PASS** | 14,0 s | Ring-Regeln, Capabilities, Fassaden-Limit (`<= 20 pub fn` in `contextra`), kein `tokio` in Ring 0, kein `sync_all` außerhalb `sys`, kein `bincode`/`arc-swap` in `graph` (1 bekannter `ignored` V1-Marker `v0_red_d94_kein_u64_max_in_seq_pfad` in `arch.rs`) |
| `gate_erasure_gates` | **PASS** | 1,8 s | Erasure-Compliance-Gates sauber |
| `gate_no_global_faults` | **PASS** | 1,3 s | Keine globalen Fault-Injection-Zustände |
| `gate_bench_inventory` | **PASS** | 0,2 s | Benchmark-Inventar konsistent |
| `gate_docs_consistency` | **PASS** | 2,4 s | Dokumentations-Konsistenz sauber |
| `gate_workspace_map` | **PASS** | 0,4 s | Workspace-Map aktuell |
| `gate_git_hygiene` | **PASS** | 0,3 s | Git-Hygiene sauber |
| `gate_release_ohne_fault` | **PASS** | 229,1 s | Release-Build kompiliert ohne `fault-injection`-Feature |
| `store_fault_injection` | **PASS** | 76,3 s | `cargo test -p contextra-store --features fault-injection --test fault` grün |
| `fsync_syscall_check` | **PASS** | 34,3 s | `strace` auf `lsm_commit_probe_bench`: **11.244 Sync-Syscalls**, `fsync`/`fdatasync`-Median **`1.998,0 µs`** (inkl. strace-Overhead) |

---

## 4. Stress- & Integrationstests (`stress`, Release-Modus)

Im `laptop`-Profil wurden Kern-Crates **6-mal** (`par#1`, `t1#2`, `t2n#3`, `par#4`, `t1#5`, `t2n#6` mit `stress_max_threads = 4`, `[nextest +fast-build]`) und periphere Crates **3-mal** (`par#1`, `t1#2`, `t2n#3`) getestet. Von 143 geplanten Schritten waren **116 PASS** und **27 FAIL**. Alle Doctests über alle 22 Crates bestanden (`0` Fehler).

### 4.1 Test-Matrix je Crate

| Crate | Tests / Lauf | Läufe | Aktivierte Features | Status | Fehler / Flakes |
|---|---:|---:|---|---|---|
| `store` | 753 | 6 | `fault-injection`, `test-hooks` | **PASS** | 0 rot, 0 flaky, 0 Hang/Crash |
| `engine` | 146 | 6 | `test-utils` | **FAIL** | **1 rot (6/6 Läufe)**: `cutover_zwischen_pin_und_sicht_leert_scope_nicht` |
| `vector` | 188 | 6 | – | **FAIL** | **1 rot (6/6 Läufe)**: `registration_gate::pub_fn_and_file_budget` (`126 > 120`) |
| `simd` | 94 | 6 | – | **FAIL** | **1 flaky (5/6 rot, par#1 ok)**: `kernels_stimmen_mit_skalar_auf_randlaengen` (`dot n=385`) |
| `sys` | 66 | 6 | – | **PASS** | 0 rot |
| `text` | 277 | 6 | `inspect` | **PASS** | 0 rot |
| `types` | 234 | 6 | – | **PASS** | 0 rot |
| `ports` | 51 | 6 | – | **PASS** | 0 rot |
| `crypto` | 88 | 6 | – | **PASS** | 0 rot |
| `ingest` | 95 | 6 | – | **PASS** | 0 rot |
| `mcp` | 174 | 6 | – | **PASS** | 0 rot |
| `graph` | 153 | 3 | – | **PASS** | 0 rot |
| `cli` | 28 | 3 | – | **PASS** | 0 rot |
| `testkit` | 116 | 3 | – | **PASS** | 0 rot |
| `infer-http` | 96 | 3 | – | **PASS** | 0 rot |
| `contextra` | 45 | 3 | – | **FAIL** | **1 flaky (par#1 rot, t1/t2n ok)**: `f01_updates_lassen_den_speicher_nicht_wachsen` (`+46.336 KiB`) |
| `adapt` | 0 | 3 | – | **FAIL** | `0 Tests` in `--lib` (als Testlücke gewertet) |
| `arch-tests` | 61 | 3 | – | **PASS** | 0 rot |
| `bench` | 41 | 3 | – | **FAIL** | **1 rot (3/3 Läufe)**: `bericht_vollstaendig_und_ohne_r1_ungeprueft` (`16 != 15`) |
| `checkpoint` | 24 | 3 | `fault-injection` | **PASS** | 0 rot |
| `e2e` | 7 | 3 | `acceptance` | **FAIL** | **1 rot (3/3 Läufe)**: `e2e_3_kill_during_bulk_ingest` |
| `storebench` | 21 | 3 | – | **PASS** | 0 rot |

### 4.2 Detailanalyse der 6 fehlgeschlagenen / flaky Stress-Tests

1. **`contextra-engine::collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht`** (`crates/contextra-engine/src/collection/search_slots_tests.rs:231:5`) — **Deterministisch rot (6/6 + TSan):**  
   `assertion left == right failed: left: GenerationId(0), right: GenerationId(1)`. Bei einem Cutover zwischen Pin und Sichtbarkeit verbleibt der Scope auf Generation 0 statt auf Generation 1 umzuschalten.
2. **`contextra-vector::integration::registration_gate::pub_fn_and_file_budget`** (`crates/contextra-vector/tests/registration_gate.rs:99:5`) — **Deterministisch rot (6/6 + ASan + TSan):**  
   `src/ hat 126 pub fn (> 120)`. Architekturelles Sichtbarkeits-Budget um 6 Funktionen überschritten.
3. **`contextra-simd::kernel_ulp_randlaengen::kernels_stimmen_mit_skalar_auf_randlaengen`** (`crates/contextra-simd/tests/kernel_ulp_randlaengen.rs:37`) — **Flaky / echter Kernel-Bug (5/6 rot + ASan):**  
   Proptest scheitert für `dot` bei Vektorlänge **`n = 385`** (1. Element nach einem 384er/8er-AVX2-Block; minimaler Fehler-Input bei `idx = 6` im reproduzierten Fehlerslice).
4. **`contextra::ps_speicher::f01_updates_lassen_den_speicher_nicht_wachsen`** (`crates/contextra/tests/ps_speicher.rs:81:5`) — **Flaky (1/3 rot):**  
   `Zunahme 46336 KiB` (~45,25 MiB) bei `par#1` unter paralleler Last; `t1#2` und `t2n#3` bestanden. Hinweis auf verzögerte Speicherfreigabe oder Arena-/Cache-Retainment unter Nebenläufigkeit.
5. **`contextra-bench::r1_measure_smoke::bericht_vollstaendig_und_ohne_r1_ungeprueft`** (`benchmarks/contextra-bench/tests/r1_measure_smoke.rs:28:5`) — **Deterministisch rot (3/3):**  
   `assertion left == right failed: left: 16, right: 15`. Der Test erwartet 15 Metriken im R1-Bericht, aber `r1-measure` liefert seit der Aufteilung von `oeffnen_ms` / `oeffnen_engine_ms` **16 Metriken**.
6. **`contextra-e2e::e2e::e2e_3_kill_during_bulk_ingest`** — **Deterministisch rot (3/3 + `e2e_acceptance`):**  
   Nach `SIGKILL` während Bulk-Ingest liefert `contextra ["search", "kopfaaaa", "--json"]` Exit-Code `3` mit `Not found: collection not found: default`.
7. *Sonderfall `contextra-adapt`:* `--lib` enthält **0 Tests**; daher als `FAIL` markiert.

---

## 5. Criterion-Mikrobenchmarks (240 Messungen in 24 Targets + 1 Crash)

### 5.1 Messqualität & Statistische Einordnung

Jeder Benchmark wurde im `laptop`-Profil mindestens **3-mal** wiederholt (`--warm-up-time 0.5 --measurement-time 1.5 --sample-size 25`; `sys_bench` 5-mal; `competitive_kv` mit `--warm-up-time 1 --measurement-time 2 --sample-size 10`). Kennzahl ist der Median der Lauf-Mediane.

- **CLEAN (16 Criterion-Targets):** `engine_core_bench`, `crypto_benchmarks`, `ollama_bench`, `bm_ingest`, `lsm_commit_probe_bench`, `memtable_bench`, `sstable_bench`, `txn_bench`, `wal_bench`, `sys_bench`, `testkit_bench`, `text_bench`, `types_bench`, `acorn_vs_post_filter`, `distance_nan_impact_bench`, `hnsw_bench`, `sq8_bench`.
- **DEGRADED (6 Criterion-Targets, insgesamt 133 Benchmarks):** Alle wegen **leichtem Swap-Paging** (1–4 Seiten während der Messung):
  - `binary_edge_regression` (2 Seiten)
  - `simd_bench` (2 Seiten)
  - `block_cache_bench` (1 Seite)
  - `lsm_concurrency_bench` (1 Seite)
  - `redb_comparative_bench` (3 Seiten)
  - `distance_bench` (4 Seiten)
- **INVALID (1 Target, 12 Benchmarks):** `competitive_kv` — **8.589 Swap-Seiten** während der Messung (aktives Swap-Thrashing, `447` Major Faults). Alle 12 Zahlen sind für Spezifikations- oder Regressionsvergleiche **ungültig**.
- **CRASH / FAIL (1 Target, 0 Benchmarks):** `csr_traversal_bench` (`contextra-graph`) — `rc=101`, Panic in `crates/contextra-graph/benches/csr_traversal_bench.rs:57:18`: `InvalidInput("EntityId 0 is reserved and cannot be used")`.
- **Hohe Streuung (CV > 10 %):** 9 Benchmarks insgesamt, davon **1 NICHT BELASTBAR** (`sys::durability/write_all_durable_4k`, Median `25,2 µs`, Min..Max `20,6..48,5 µs`, **CV = 37,07 %**).

### 5.2 Architekturelle Kernbefunde aus den Mikrobenchmarks

1. **SIMD-Kerne (`simd_bench` & `distance_bench`):**
   - Eigene AVX2-Kerne schlagen sowohl `simsimd` als auch `scalar_autovec` deutlich:
     - `dot_product_f32` (`dim=768`): Eigenbau **`103 ns`** vs. `simsimd` **`220 ns`** (**2,14x schneller**) vs. `scalar_autovec` **`279 ns`** (**2,71x schneller**).
     - `cosine_f32` (`dim=768`): Eigenbau **`174 ns`** vs. `simsimd` **`258 ns`** (**1,48x schneller**) vs. `scalar_autovec` **`834 ns`** (**4,79x schneller**).
     - `dot_product_u8` (`dim=1024`): **`97,1 ns`** (**10,6 Mrd. Elem/s**).
   - **Kritischer Flaschenhals in `contextra-vector`:** `vector_public_*` kostet bei `dim=768` **`1,46 µs`** (Dot) bzw. **`1,53 µs`** (Cosine) gegenüber **`107 ns`** bzw. **`179 ns`** bei `vector_trusted_*` (**8,5x bis 13,6x Overhead**). `distance_nan_impact_bench` bestätigt dies isoliert: `compute_distance_trusted_no_nan_scan` = **`204 ns`** vs. `compute_distance_validated_nan_scan` = **`1,55 µs`** (**7,6x** durch NaN/Inf-Scan).
2. **Speicherkern (`store`):**
   - **MemTable-Sharding:** `new_full_key_blake3_sharding` (**`2,16 ms`**) ist **7,31x schneller** als `old_first_byte_sharding` (**`15,8 ms`**).
   - **Group-Commit-Skalierung (`LSM_Concurrent_Commits`):** Durchsatz skaliert von **127 Elem/s** (1 Writer, `7,87 ms`) über **424 Elem/s** (4 Writer, `9,45 ms`) und **1.620 Elem/s** (16 Writer, `9,88 ms`) auf **3.200 Elem/s** (32 Writer, `10,0 ms`) — **25,2x Durchsatzsteigerung** bei nur +27 % Latenz. Analog in `wal_bench` (`MFW5_Commit_Throughput`: 136 -> 2.840 Elem/s).
   - **Prezeroed WAL vs. Growing WAL:** `prezeroed_write_at_sync_data` (**`2,21 ms`**) ist **2,58x schneller** als `growing_write_at_sync_all` (**`5,71 ms`**).
   - **SSTable & Block-Cache:** `point_lookup_with_cache` **`890 ns`** vs. `without_cache` **`3,42 µs`** (**3,84x**); Bloom-Miss **`18,2 ns`**; Sequential Scan **`1,11 GiB/s`**.
   - **Vergleich mit `redb` (`redb_comparative_bench`, DEGRADED):** `contextra_store` ist schneller bei `sequential_write` (`437 ms` vs. `587 ms`) und `random_read` (`1,28 µs` vs. `1,71 µs`), gleichauf bei `mixed_workload` (`41,3 ms` vs. `41,8 ms`) und langsamer als Zero-Copy `redb_range_scan` (`119 µs` vs. `80 µs`, aber schneller als `redb_range_scan_copied` mit `162 µs`).
3. **System-I/O (`sys_bench`):**
   - `buffered_fadvise_point_read_4k` (**`1,03 µs`**) ist **100x schneller** als `o_direct_point_read_4k` (**`103 µs`**); `buffered_fadvise_rerank_30x4k` (**`30,9 µs`**) ist **100,6x schneller** als `o_direct_rerank_30x4k` (**`3,11 ms`**).
4. **Engine & Graph (`engine_core_bench`):**
   - `insert_durable_fsync_per_commit`: **`2,34 ms`**
   - `search_hybrid_top10_1_callers`: **`720 µs`**; `search_hybrid_top10_16_callers`: **`3,40 ms`**
   - `engine_open/reopen_2k_chunks`: **`15,5 ms`**
   - `find_paths_stoppable_deadline_stride`: **`22,0 µs`** (vs. `399 µs` für `find_paths_2hop_full`, **18,1x** Anytime-Gewinn).
5. **Krypto (`crypto_benchmarks`):**
   - `aes_256_gcm_siv` erreicht **`670–671 MiB/s`** bei 64 KiB – 1 MiB (`93,1 µs` / `1,49 ms`), **`637–641 MiB/s`** bei 16 MiB (`25,1 ms`). `argon2id` (`64 MiB, t=3, p=1`): **`297 ms`**.

---

## 6. End-to-End-Harnesses (`harness`) & R1-Spezifikationsabgleich

### 6.1 R1-Messung (`r1-measure`: Clean Open vs. WAL-Rest)

Gemessen auf synthetischem deutschem Korpus (`10.000` Chunks, `dim = 384`, `seed = 42`, `60` Fragen, `500` Abfragen, `logical_payload_bytes = 18.711.399 B` = `17,84 MiB`, `ext4`, `page_cache_dropped = false`, `r1_confirmed = false` wegen Hardware-Klasse).

| Metrik | R1-Pflicht | R1-Ziel | Clean Open (`wal_rest = 0 B`) | WAL-Rest (`wal_rest = 22.020.096 B`) | Bewertung gegen R1-Soll |
|---|---:|---:|---:|---:|---|
| `rss_nach_oeffnen` | <= 1024 MiB | <= 512 MiB | **62,75 MiB** | **64,50 MiB** | **Erfüllt** (ca. 8x unter Ziel) |
| `pss_anon_nach_oeffnen` | <= 512 MiB | <= 400 MiB | **56,63 MiB** | **58,41 MiB** | **Erfüllt** |
| `rss_nach_ingest` | <= 1024 MiB | <= 512 MiB | 50,09 MiB | 49,79 MiB | Beobachtung (im Rahmen) |
| `rss_nach_abfragen` | <= 1024 MiB | <= 512 MiB | 63,90 MiB | 65,08 MiB | Beobachtung (im Rahmen) |
| `rss_spitze_vmhwm` | <= 1024 MiB | <= 512 MiB | **65,60 MiB** | **66,17 MiB** | **Erfüllt** |
| `kaltstart_bis_erste_suche` | <= 5,0 s | <= 2,0 s | **0,307 s** | **2,763 s** | Clean: Ziel erfüllt; WAL-Rest: Ziel verfehlt, Pflicht erfüllt |
| `oeffnen_ms` | <= 5000 ms | <= 1500 ms | **301,20 ms** | **2.758,12 ms** | WAL-Replay von `10.002` Frames dominiert (`2,76 s`) |
| `oeffnen_engine_ms` | <= 5000 ms | <= 1500 ms | 301,17 ms | 2.758,11 ms | `open_collection_ms` vernachlässigbar (`0,024 ms` / `0,014 ms`) |
| `erste_suche_ms` | <= 100 ms | <= 20 ms | **3,91 ms** | **2,49 ms** | **Erfüllt** |
| `write_amplification` | **<= 6,0x** | **<= 3,5x** | **38,78x** (`725,6 MB` phys.) | **37,22x** (`696,4 MB` phys.) | **VERFEHLT (6,5x über Pflicht!)** |
| `space_amplification` | <= 4,0x | <= 2,5x | **1,56x** (`29,2 MB` Disk) | **1,18x** (`22,0 MB` Disk) | **Erfüllt** |
| `bm25_p50` | <= 10 ms | <= 10 ms | **0,416 ms** | **0,411 ms** | **Erfüllt** |
| `bm25_p95` | <= 30 ms | <= 30 ms | **3,587 ms** | **2,071 ms** | **Erfüllt** |
| `top1_nutzlast_median` | <= 2048 B | <= 2048 B | **398,0 B** | **398,0 B** | **Erfüllt** |
| `top1_trefferquote` | >= 0,95 | >= 0,95 | **1,000** | **1,000** | **Erfüllt** |
| `recall_at_10` | >= 0,95 | >= 0,95 | **1,000** | **1,000** | **Erfüllt** |

### 6.2 Skalierungskurve (`scale-100k`, `dim = 128`, `seed = 42`)

Alle drei Stufen (`2000`, `10000`, `30000` Chunks) erreichten ihre Zieldokumentenzahl, brachen jedoch vor Reopen und Erase mit **`Error: Storage("erasure io error")`** ab (`Status: FAIL`, `reopen = null`, `erase = null`). `harness_scale__10000` war zusätzlich `DEGRADED` (1 Swap-Seite).

| Lauf | Dokumente | Insert Docs/s | Search p50 | Search p95 | Search p99 | Hybrid p50 | Hybrid p99 | RSS MiB | PSS-Anon MiB | Settle s | Write Amp | Recall@10 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `scale__2000` | 1.000 | 450,7 | 188 µs | 209 µs | 322 µs | 353 µs | 445 µs | 10,7 | – | ~0 | – | 1,0 |
| `scale__2000` | 2.000 | 428,6 | 302 µs | 324 µs | 336 µs | 648 µs | 831 µs | 13,9 | 7,5 | 0,0005 | 116,96x | 1,0 |
| `scale__10000` | 2.000 | 331,3 | 303 µs | 341 µs | 371 µs | 643 µs | 830 µs | 13,7 | – | ~0 | – | 1,0 |
| `scale__10000` | 4.000 | 317,5 | 537 µs | 575 µs | 606 µs | 1,23 ms | 1,57 ms | 20,0 | – | ~0 | – | 1,0 |
| `scale__10000` | 6.000 | 421,4 | 672 µs | 759 µs | 787 µs | 1,32 ms | 1,61 ms | 26,3 | – | ~0 | – | 1,0 |
| `scale__10000` | 8.000 | 330,6 | 800 µs | 873 µs | 911 µs | 1,66 ms | 2,01 ms | 32,5 | – | ~0 | – | 1,0 |
| `scale__10000` | 10.000 | 437,3 | 935 µs | 1,00 ms | 1,01 ms | 2,32 ms | 2,42 ms | 38,7 | 32,2 | 0,0012 | 110,36x | 1,0 |
| `scale__30000` | 10.000 | 373,5 | 948 µs | 989 µs | 1,03 ms | 2,02 ms | 2,46 ms | 37,5 | – | 0,0020 | 116,47x | 1,0 |
| `scale__30000` | 20.000 | 416,0 | 1,70 ms | 1,81 ms | 1,87 ms | 4,20 ms | 4,67 ms | 83,8 | 77,3 | 60,23 | 116,04x | 1,0 |
| `scale__30000` | 30.000 | 434,3 | **6,15 ms** | **6,43 ms** | **6,88 ms** | 6,01 ms | 6,41 ms | 131,4 | 125,0 | **105,86** | 115,90x | 1,0 |

**Beobachtung:** Zwischen 20k und 30k Dokumenten springt `search_p50` um Faktor **3,6x** (`1,70 ms -> 6,15 ms`) und `settle_secs` steigt auf **105,86 s** (Hintergrund-Indexierung/HNSW-Aufbau). Die Write Amplification verharrt durchgängig bei **110x–117x**.

### 6.3 Eigenbau-Store vs. SQLite (`storebench`, 10.000 Abschnitte, `dim = 384`)

`harness_storebench` lief als `PASS`, ist aber telemetrisch **`DEGRADED`** (34 Swap-Seiten, Thermik-Spitze `94,2 °C >= 88,0 °C`) und **nicht entscheidungsfähig**, weil nur 3 statt >= 5 Wiederholungen vorlagen.

**Festgeschriebene Entscheidungsregel:** Eigenbau (`contextra-store`) bleibt nur bei `lost == 0, partial == 0, open_failures == 0` UND Gewinn von mindestens 2 der 4 Kriterien: (a) `RSS@100k <= 512 MiB` & `<= 0,70 * SQLite`, (b) Kaltstart `>= 2x` schneller, (c) Löschnachweis `hits == 0` vs. SQLite `> 0`, (d) `Recall@10 >= SQLite + 0,02` bei `p95 <= 2,0 * SQLite_p95`.

| Kennzahl (Median, Min..Max) | `contextra` (Eigenbau) | `sqlite` (`rusqlite` bundled) | Regel-Bewertung |
|---|---:|---:|---|
| **RSS / HWM @ 10k** | **101,1 MiB** (98,8..102,0) | **9,4 MiB** (9,3..9,7) | 10,7x höherer RAM-Bedarf |
| **RSS / HWM @ 50k & 100k** | nicht gemessen (`< 50k/100k`) | nicht gemessen (`< 50k/100k`) | Kriterium (a) nicht auswertbar |
| **Kaltstart gesamt @ 10k** | **490,64 ms** (477,9..723,9) | **10,17 ms** (9,97..10,27) | Kriterium (b) **verloren** (48,2x langsamer) |
| **Kaltstart open @ 10k** | 485,54 ms (474,3..719,8) | 0,88 ms (0,86..0,90) | 551x langsamer |
| **Suche 1T (p50 / p95 / p99)** | **3,22 / 4,48 / 4,75 ms** | 24,87 / 29,64 / 30,78 ms | `contextra` **7,7x schneller** (SQLite ohne SIMD-`sqlite-vec`) |
| **Suche 8T (p50 / p95 / p99)** | **11,90 / 16,62 / 18,56 ms** | 37,88 / 45,26 / 48,06 ms | `contextra` **3,2x schneller** |
| **Suche unter Last (`load_p99.9`)** | **7,022 ms** (`0` über 30 ms, `25,0 Docs/s`) | – | Stabil unter Concurrent Write Load |
| **Schreibdurchsatz (durabel)** | **352,5 Docs/s** (331,3..357,6) | 121,1 Docs/s (112,2..131,4) | `contextra` **2,9x schneller** |
| **Recall@10 / MRR (320 Paraphrasen)** | **0,9719 / 0,8788** | 0,9688 / 0,8714 | Kriterium (d) nicht gewonnen (`+0,0031 < +0,02`) |
| **Löschnachweis Byte-Treffer** | **0 Treffer** | **2 Treffer** | Kriterium (c) **gewonnen** |
| **Crash-Test (SIGKILL, 50 Zyklen)** | **4.788 quittiert, 0 verloren, 0 partial, 0 open_fail** | 4.740 quittiert, 0 verloren, 0 partial, 0 open_fail | Beide crash-fest |
| **Wartungslast (Rust-Zeilen)** | **40.644 Zeilen** (262+ Unit-Tests) | **363 Zeilen** Adapter | ~112x höhere lokale Code-Last |

### 6.4 Synthetische Retrieval- & ANN-Harnesses (`contextra-bench`)

- **`harness_synthetisch` (PASS, Diagnose):** 50 Chunks, 205 Queries. Szenario A (Kontext-Präfix): Baseline und Feature beide `Recall@1/3/5 = 1,0` (`[0,9816..1,0]`, MRR `1,0`, Delta `0,0 %`). Szenario B (Cross-Encoder-Reranking): **NICHT AUSGEFÜHRT** (`Capability unsupported: onnx-reranker`).
- **`harness_bm25_de_mini` (PASS, gesättigt):** 200 Docs, 50 Queries, nur BM25: `NDCG@10 = 1,0`, `Recall@10 = 1,0`, `MAP@100 = 1,0`, `p50 = 0,13 ms`, `p99 = 1,20 ms`.
- **`harness_ann_synthetisch` (PASS):** HNSW-ef-Sweep auf synthetischen Vektoren (`p50 = 0,754 ms`, `p99 = 2,445 ms`):
  - `ef=10`: Recall@10 = `0,324`, QPS = `4.795,3`
  - `ef=50`: Recall@10 = `0,5395`, QPS = `2.325,9`
  - `ef=100`: Recall@10 = `0,721`, QPS = `1.315,0`
  - `ef=200`: Recall@10 = `0,8745`, QPS = `722,6`
  - `ef=400`: Recall@10 = **`0,9515`**, QPS = **`416,7`**

**Explizite Messlücken (aus diesem Lauf nicht ableitbar):**
- Hybrid-Retrieval-Qualität gegen bestes Einzelsignal (kein Korpus mit echten Embeddings).
- Hybrid-Recall auf echten Embeddings (alle Scale-/R1-Vektoren sind Zufallsvektoren).
- Cross-Encoder-Reranking (keine ONNX-Inferenz im Workspace).

---

## 7. Tiefenprüfung (`deep`: Loom, Miri, ASan, TSan, Fuzz, Power-Loss P6, E2E)

### 7.1 Abdeckungsmatrix über alle 22 Crates

*(Legende: `-` = kein Schritt geplant / Evidenzlücke)*

| Crate | stress | loom | miri | asan | tsan | fuzz |
|---|---|---|---|---|---|---|
| `adapt` | FAIL | - | - | - | - | - |
| `arch-tests` | PASS | - | - | - | - | - |
| `bench` | FAIL | - | - | - | - | - |
| `checkpoint` | PASS | - | - | - | - | - |
| `cli` | PASS | - | - | - | - | - |
| `contextra` | FAIL | - | - | - | - | - |
| `crypto` | PASS | - | - | - | - | PASS |
| `e2e` | FAIL | - | - | - | - | - |
| `engine` | FAIL | PASS | - | - | FAIL | - |
| `graph` | PASS | - | - | - | PASS | PASS |
| `infer-http` | PASS | - | - | - | - | - |
| `ingest` | PASS | - | - | - | - | FAIL |
| `mcp` | PASS | - | - | - | - | PASS |
| `ports` | PASS | - | - | - | - | - |
| `simd` | FAIL | - | PASS | FAIL | - | - |
| `store` | PASS | FAIL | TIMEOUT | FAIL | FAIL | PASS |
| `storebench` | PASS | - | - | - | - | - |
| `sys` | PASS | - | PASS | PASS | - | - |
| `testkit` | PASS | FAIL | - | - | - | - |
| `text` | PASS | - | - | - | - | PASS |
| `types` | PASS | - | - | - | - | PASS |
| `vector` | FAIL | PASS | - | FAIL | FAIL | PASS |

### 7.2 Detailergebnisse der Tiefenprüfung

- **Loom (Concurrency-Modellprüfung):**
  - `loom__engine`: **PASS** (3 Loom-Tests gegen Produktionscode).
  - `loom__vector`: **PASS** (3 Loom-Tests gegen Produktionscode).
  - `loom__store`: **FAIL (ATTRAPPE)** — 15 Tests grün (`loom_gate`), definieren aber lokale Mock-/Model-Strukturen statt echter `contextra-store`-Typen.
  - `loom__testkit`: **FAIL (ATTRAPPE)** — 8 Tests grün (`loom_erasure`), importieren aber keinen Produktionscode.
- **Miri (Undefined Behavior, Stacked & Tree Borrows):**
  - `miri__simd__sb` & `miri__simd__tb`: **PASS** (je 15 Tests ok).
  - `miri__sys__sb` & `miri__sys__tb`: **PASS** (je 23 Tests ok).
  - `miri__store__sb`: **TIMEOUT** nach 20 min (`0 ok`, `19` ausgelassen).
  - `miri__store__tb`: **PARTIAL** nach 20 min (`5 ok`, `2` ausgelassen), zudem Abbruch bei `test_compaction_pressure_awareness` wegen `unsupported operation: fsync is only supported on file-backed file descriptors` in `contextra_sys::durability::raw_os_sync_file` (`crates/contextra-sys/src/durability.rs:89`).
- **AddressSanitizer (ASan) & ThreadSanitizer (TSan):**
  - `san__asan__sys`: **PASS** (66 Tests, 4 Ziele, 0 Funde).
  - `san__tsan__graph`: **PASS** (153 Tests, 3 Ziele, 0 Funde).
  - `san__asan__simd`: **FAIL** — `kernel_ulp_randlaengen` (`dot n=385`).
  - `san__asan__store`: **FAIL** — 9/10 Ziele ok; `differential` scheitert in `redb_operation_sequence::differential_redb_under_memory_pressure_large_values` (`crates/contextra-store/tests/differential/redb_operation_sequence.rs:866`): **RSS-Anstieg um `87.261.184 B` (`83,22 MiB`)** bei `1.465.500 B` Payload (Schwelle `71.505.364 B`).
  - `san__asan__vector` & `san__tsan__vector`: **FAIL** — 61/62 Integration-Tests ok; nur `registration_gate::pub_fn_and_file_budget` (`126 > 120`) rot.
  - `san__tsan__engine`: **FAIL** — 47/48 `--lib`-Tests ok; nur `cutover_zwischen_pin_und_sicht_leert_scope_nicht` (`GenerationId(0) != GenerationId(1)`) rot.
  - `san__tsan__store`: **FAIL** — 10/11 `--test stress`-Tests ok; `chaos_power_cut::test_chaos_power_cut_sigkill_recovery` scheitert beim Bauen des `chaos_writer`-Examples wegen `error: profile b01ac59838ebdade is not defined`.
- **LibFuzzer (`cargo-fuzz`, 45 s pro Target im `laptop`-Profil):**
  - **19 Targets PASS:**
    - `crypto`: `decrypt_fuzz` (417.740 execs, cov 382, 9.081 exec/s)
    - `graph`: `fuzz_graph_persist` (290.382 execs, cov 417, 6.312 exec/s)
    - `mcp`: `fuzz_jsonrpc_parsing` (653.525 execs, cov 1.818, 14.207 exec/s, RSS 3.455 MiB!), `fuzz_prompt_injection_guard` (6.690 execs, cov 921)
    - `store` (12 Targets): `fuzz_compaction_interleave` (885 execs, cov 10.469), `fuzz_csg2_decode` (1,06M execs, cov 182), `fuzz_inspect_frame_slice` (2,20M execs, cov 443), `fuzz_manifest_load` (42.038 execs, cov 1.765), `fuzz_memtable_concurrent` (50.088 execs, cov 1.265), `fuzz_recovery_arbitrary_state` (27.981 execs, cov 2.144), `fuzz_sstable_binary_search` (1,43M execs, cov 140), `fuzz_sstable_block_footer` (2,50M execs, cov 104), `fuzz_tenant_codec` (5,97M execs, cov 80, 129.885 exec/s), `fuzz_wal_replay` (130.313 execs, cov 581), `wal_mutation_chaos` (11.150 execs, cov 722), `wal_roundtrip` (175.203 execs, cov 220)
    - `text`: `fuzz_bm25_tokenize` (63.938 execs, cov 2.490), `fuzz_tokenizer_smoke` (22.813 execs, cov 9.230)
    - `types`: `fuzz_byte_reader` (1,39M execs, cov 174)
    - `vector`: `fuzz_hnsw_persistence` (13.773 execs, cov 1.328), `hnsw_insert_search` (423.554 execs, cov 818)
  - **8 Targets FAIL (`contextra-ingest`):** Alle 8 (`fuzz_detect`, `fuzz_docx`, `fuzz_email`, `fuzz_pdf`, `fuzz_pipeline`, `fuzz_safe_archive`, `fuzz_safe_xml`, `fuzz_text`) brechen sofort (`0,2 s`, `rc=1`) ab, weil in `crates/contextra-ingest/fuzz/Cargo.toml` der Block `[package.metadata]\ncargo-fuzz = true` fehlt.
- **Power-Loss P6 (`contextra-store --test core -- --ignored`):**
  - Alle **5/5** erschöpfenden Crash-Prefix-Enumerations-Tests **PASS**: `p6_full_single_op` (68,7 s), `p6_full_batch` (133,8 s), `p6_full_segment_rollover` (47,5 s), `p6_full_group_commit` (87,9 s), `p6_full_aead` (489,3 s).
- **E2E Acceptance (`contextra-e2e --features acceptance`):**
  - **6/7 PASS** (`e2e_0_ingest_search_delete_restart`, `e2e_0_pdf_docx`, `e2e_1_mcp_delete_removes_all_chunks`, `e2e_2_degraded_then_backfill`, `e2e_2_permanent_embed_error_stops_backfill`, `e2e_exit_codes_entsprechen_d110`), **1 FAIL**: `e2e_3_kill_during_bulk_ingest`.

---

## 8. Vollständige Criterion-Messwerte (alle 240 Benchmarks)

#### Crate `bench` (21 Benchmarks)

| Target / Step | Benchmark | Median | Min..Max | CV % | Durchsatz | Qualität | Belastbar |
|---|---|---:|---:|---:|---:|---|---|
| `competitive_kv` | `a_sequential_write_1m/Contextra-LSM/1000000` | 7.42 s | 7.39 s..7.51 s | 0.86 | 1.35e+05 Elem/s | INVALID | nein |
| `competitive_kv` | `a_sequential_write_1m/redb/1000000` | 6.8 s | 6.74 s..6.85 s | 0.80 | 1.47e+05 Elem/s | INVALID | nein |
| `competitive_kv` | `b_random_read_100k/Contextra-LSM/100000` | 295 ms | 291 ms..300 ms | 1.53 | 3.39e+05 Elem/s | INVALID | nein |
| `competitive_kv` | `b_random_read_100k/redb/100000` | 180 ms | 180 ms..181 ms | 0.31 | 5.55e+05 Elem/s | INVALID | nein |
| `competitive_kv` | `c_mixed_50_50_10k/Contextra-LSM/10000` | 314 ms | 305 ms..322 ms | 2.81 | 3.19e+04 Elem/s | INVALID | nein |
| `competitive_kv` | `c_mixed_50_50_10k/redb/10000` | 798 ms | 754 ms..919 ms | 10.33 | 1.25e+04 Elem/s | INVALID | nein |
| `competitive_kv` | `d_scan_10k_range/Contextra-LSM/10000` | 6.09 ms | 5.75 ms..6.25 ms | 4.26 | 1.64e+06 Elem/s | INVALID | nein |
| `competitive_kv` | `d_scan_10k_range/redb_borrowed/10000` | 1.68 ms | 1.66 ms..1.71 ms | 1.48 | 5.96e+06 Elem/s | INVALID | nein |
| `competitive_kv` | `d_scan_10k_range/redb_copied/10000` | 4.66 ms | 4.66 ms..4.67 ms | 0.13 | 2.15e+06 Elem/s | INVALID | nein |
| `competitive_kv` | `e_recovery_time_1m/Contextra-LSM_clean_close/1000000` | 4.53 ms | 4.51 ms..4.54 ms | 0.37 | 2.21e+08 Elem/s | INVALID | nein |
| `competitive_kv` | `e_recovery_time_1m/Contextra-LSM_unclean_wal_rest/1000000` | 43.7 ms | 42.9 ms..44.3 ms | 1.65 | 2.29e+07 Elem/s | INVALID | nein |
| `competitive_kv` | `e_recovery_time_1m/redb/1000000` | 4.85 ms | 3.91 ms..4.96 ms | 12.56 | 2.06e+08 Elem/s | INVALID | nein |
| `engine_core_bench` | `engine_end_to_end/insert_durable_fsync_per_commit` | 2.34 ms | 2.24 ms..2.35 ms | 2.54 | - | CLEAN | ja |
| `engine_core_bench` | `engine_end_to_end/search_hybrid_top10_16_callers` | 3.4 ms | 3.38 ms..3.42 ms | 0.58 | - | CLEAN | ja |
| `engine_core_bench` | `engine_end_to_end/search_hybrid_top10_1_callers` | 720 us | 717 us..724 us | 0.48 | - | CLEAN | ja |
| `engine_core_bench` | `engine_open/reopen_2k_chunks` | 15.5 ms | 15.5 ms..15.9 ms | 1.30 | - | CLEAN | ja |
| `engine_core_bench` | `engine_relations_erasure/digest_matching_1k_full` | 314 us | 314 us..318 us | 0.67 | - | CLEAN | ja |
| `engine_core_bench` | `engine_relations_erasure/slots_matching_1k_10pct_scope` | 48.7 us | 48.5 us..48.8 us | 0.23 | - | CLEAN | ja |
| `engine_core_bench` | `engine_relations_pathrag/find_paths_2hop_full` | 399 us | 392 us..403 us | 1.41 | - | CLEAN | ja |
| `engine_core_bench` | `engine_relations_pathrag/find_paths_stoppable_deadline_stride` | 22 us | 21.4 us..22.1 us | 1.63 | - | CLEAN | ja |
| `engine_core_bench` | `engine_relations_pathrag/relations_of_hub` | 4.61 us | 4.52 us..4.62 us | 1.16 | - | CLEAN | ja |

#### Crate `crypto` (11 Benchmarks)

| Target / Step | Benchmark | Median | Min..Max | CV % | Durchsatz | Qualität | Belastbar |
|---|---|---:|---:|---:|---:|---|---|
| `crypto_benchmarks` | `aes_256_gcm_siv_decrypt/1024` | 2.28 us | 2.27 us..2.28 us | 0.23 | 428 MiB/s | CLEAN | ja |
| `crypto_benchmarks` | `aes_256_gcm_siv_decrypt/1048576` | 1.5 ms | 1.49 ms..1.5 ms | 0.18 | 668 MiB/s | CLEAN | ja |
| `crypto_benchmarks` | `aes_256_gcm_siv_decrypt/16777216` | 24.9 ms | 24.9 ms..25 ms | 0.11 | 641 MiB/s | CLEAN | ja |
| `crypto_benchmarks` | `aes_256_gcm_siv_decrypt/65536` | 93.3 us | 93.1 us..93.4 us | 0.17 | 670 MiB/s | CLEAN | ja |
| `crypto_benchmarks` | `aes_256_gcm_siv_encrypt/1024` | 2.26 us | 2.26 us..2.26 us | 0.11 | 433 MiB/s | CLEAN | ja |
| `crypto_benchmarks` | `aes_256_gcm_siv_encrypt/1048576` | 1.49 ms | 1.49 ms..1.5 ms | 0.11 | 670 MiB/s | CLEAN | ja |
| `crypto_benchmarks` | `aes_256_gcm_siv_encrypt/16777216` | 25.1 ms | 25.1 ms..25.2 ms | 0.07 | 637 MiB/s | CLEAN | ja |
| `crypto_benchmarks` | `aes_256_gcm_siv_encrypt/65536` | 93.1 us | 93 us..93.1 us | 0.07 | 671 MiB/s | CLEAN | ja |
| `crypto_benchmarks` | `argon2id_derive/default_64mib_t3_p1` | 297 ms | 296 ms..297 ms | 0.14 | - | CLEAN | ja |
| `crypto_benchmarks` | `hkdf_key_derivation_latency` | 2.05 us | 2.05 us..2.12 us | 1.87 | - | CLEAN | ja |
| `crypto_benchmarks` | `ledger_mac_hmac_sha256_256b` | 660 ns | 658 ns..660 ns | 0.14 | - | CLEAN | ja |

#### Crate `graph` (12 Benchmarks)

| Target / Step | Benchmark | Median | Min..Max | CV % | Durchsatz | Qualität | Belastbar |
|---|---|---:|---:|---:|---:|---|---|
| `binary_edge_regression` | `binary_edge_regression/binary_edge_insert/n=100000_e=300000` | 3.35 s | 3.35 s..3.36 s | 0.17 | 8.94e+04 Elem/s | DEGRADED | eingeschraenkt |
| `binary_edge_regression` | `binary_edge_regression/binary_edge_insert/n=1000_e=3000` | 12.5 ms | 12.5 ms..12.6 ms | 0.18 | 2.39e+05 Elem/s | DEGRADED | eingeschraenkt |
| `binary_edge_regression` | `binary_edge_regression/binary_edge_insert/n=20000_e=60000` | 457 ms | 456 ms..458 ms | 0.21 | 1.31e+05 Elem/s | DEGRADED | eingeschraenkt |
| `binary_edge_regression` | `binary_edge_regression/binary_edge_insert/n=5000_e=15000` | 89.1 ms | 89.1 ms..89.4 ms | 0.14 | 1.68e+05 Elem/s | DEGRADED | eingeschraenkt |
| `binary_edge_regression` | `binary_edge_regression/binary_edge_insert_batch1000/n=100000_e=300000` | 1.45 s | 1.45 s..1.46 s | 0.19 | 2.07e+05 Elem/s | DEGRADED | eingeschraenkt |
| `binary_edge_regression` | `binary_edge_regression/binary_edge_insert_batch1000/n=1000_e=3000` | 2.15 ms | 2.15 ms..2.16 ms | 0.34 | 1.39e+06 Elem/s | DEGRADED | eingeschraenkt |
| `binary_edge_regression` | `binary_edge_regression/binary_edge_insert_batch1000/n=20000_e=60000` | 149 ms | 148 ms..150 ms | 0.72 | 4.04e+05 Elem/s | DEGRADED | eingeschraenkt |
| `binary_edge_regression` | `binary_edge_regression/binary_edge_insert_batch1000/n=5000_e=15000` | 16.9 ms | 16.8 ms..17 ms | 0.57 | 8.87e+05 Elem/s | DEGRADED | eingeschraenkt |
| `binary_edge_regression` | `binary_edge_regression/binary_edge_lookup/n=100000_e=300000` | 89.1 ns | 88.7 ns..89.6 ns | 0.52 | 1.12e+07 Elem/s | DEGRADED | eingeschraenkt |
| `binary_edge_regression` | `binary_edge_regression/binary_edge_lookup/n=1000_e=3000` | 89.1 ns | 88.4 ns..89.7 ns | 0.72 | 1.12e+07 Elem/s | DEGRADED | eingeschraenkt |
| `binary_edge_regression` | `binary_edge_regression/binary_edge_lookup/n=20000_e=60000` | 88.8 ns | 88.8 ns..88.9 ns | 0.10 | 1.13e+07 Elem/s | DEGRADED | eingeschraenkt |
| `binary_edge_regression` | `binary_edge_regression/binary_edge_lookup/n=5000_e=15000` | 89.5 ns | 88.4 ns..89.6 ns | 0.75 | 1.12e+07 Elem/s | DEGRADED | eingeschraenkt |

#### Crate `infer-http` (2 Benchmarks)

| Target / Step | Benchmark | Median | Min..Max | CV % | Durchsatz | Qualität | Belastbar |
|---|---|---:|---:|---:|---:|---|---|
| `ollama_bench` | `prompt/build_rag_prompt` | 3.95 us | 3.74 us..4.35 us | 7.69 | - | CLEAN | ja |
| `ollama_bench` | `prompt/xml_escape` | 2.51 us | 2.51 us..2.53 us | 0.42 | - | CLEAN | ja |

#### Crate `ingest` (1 Benchmarks)

| Target / Step | Benchmark | Median | Min..Max | CV % | Durchsatz | Qualität | Belastbar |
|---|---|---:|---:|---:|---:|---|---|
| `bm_ingest` | `bm_ingest_markdown_text` | 58.5 us | 58.3 us..58.8 us | 0.48 | - | CLEAN | ja |

#### Crate `simd` (56 Benchmarks)

| Target / Step | Benchmark | Median | Min..Max | CV % | Durchsatz | Qualität | Belastbar |
|---|---|---:|---:|---:|---:|---|---|
| `simd_bench` | `distance_comparison/cosine_f32_bytes_own_simd/1024` | 219 ns | 219 ns..220 ns | 0.20 | 4.67e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/cosine_f32_bytes_own_simd/128` | 61.9 ns | 57.5 ns..62 ns | 4.21 | 2.07e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/cosine_f32_bytes_own_simd/384` | 104 ns | 104 ns..104 ns | 0.41 | 3.68e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/cosine_f32_bytes_own_simd/768` | 175 ns | 175 ns..175 ns | 0.11 | 4.39e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/cosine_f32_own_simd/1024` | 221 ns | 221 ns..223 ns | 0.48 | 4.64e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/cosine_f32_own_simd/128` | 59.2 ns | 59.2 ns..59.3 ns | 0.10 | 2.16e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/cosine_f32_own_simd/384` | 105 ns | 105 ns..105 ns | 0.09 | 3.65e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/cosine_f32_own_simd/768` | 174 ns | 174 ns..175 ns | 0.12 | 4.4e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/cosine_f32_scalar_autovec/1024` | 1.11 us | 1.11 us..1.11 us | 0.06 | 9.2e+08 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/cosine_f32_scalar_autovec/128` | 157 ns | 157 ns..157 ns | 0.07 | 8.13e+08 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/cosine_f32_scalar_autovec/384` | 429 ns | 429 ns..430 ns | 0.14 | 8.94e+08 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/cosine_f32_scalar_autovec/768` | 834 ns | 834 ns..834 ns | 0.05 | 9.21e+08 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/cosine_f32_simsimd/1024` | 334 ns | 334 ns..334 ns | 0.01 | 3.06e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/cosine_f32_simsimd/128` | 66.1 ns | 66 ns..66.2 ns | 0.17 | 1.94e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/cosine_f32_simsimd/384` | 142 ns | 142 ns..142 ns | 0.02 | 2.7e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/cosine_f32_simsimd/768` | 258 ns | 258 ns..258 ns | 0.01 | 2.98e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/dot_product_f32_bytes_own_simd/1024` | 132 ns | 132 ns..132 ns | 0.06 | 7.73e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/dot_product_f32_bytes_own_simd/128` | 26.2 ns | 25.8 ns..26.3 ns | 0.95 | 4.88e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/dot_product_f32_bytes_own_simd/384` | 55.4 ns | 55.4 ns..55.6 ns | 0.23 | 6.93e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/dot_product_f32_bytes_own_simd/768` | 102 ns | 102 ns..102 ns | 0.14 | 7.54e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/dot_product_f32_own_simd/1024` | 134 ns | 134 ns..134 ns | 0.15 | 7.63e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/dot_product_f32_own_simd/128` | 24.9 ns | 24.7 ns..25 ns | 0.50 | 5.15e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/dot_product_f32_own_simd/384` | 57.1 ns | 56.9 ns..57.1 ns | 0.24 | 6.73e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/dot_product_f32_own_simd/768` | 103 ns | 103 ns..103 ns | 0.04 | 7.44e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/dot_product_f32_scalar_autovec/1024` | 372 ns | 372 ns..373 ns | 0.10 | 2.75e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/dot_product_f32_scalar_autovec/128` | 46.1 ns | 46.1 ns..46.5 ns | 0.56 | 2.78e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/dot_product_f32_scalar_autovec/384` | 142 ns | 142 ns..142 ns | 0.09 | 2.71e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/dot_product_f32_scalar_autovec/768` | 279 ns | 279 ns..280 ns | 0.23 | 2.75e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/dot_product_f32_simsimd/1024` | 297 ns | 296 ns..297 ns | 0.02 | 3.45e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/dot_product_f32_simsimd/128` | 36.3 ns | 35.9 ns..36.7 ns | 1.13 | 3.53e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/dot_product_f32_simsimd/384` | 104 ns | 104 ns..104 ns | 0.04 | 3.68e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/dot_product_f32_simsimd/768` | 220 ns | 220 ns..220 ns | 0.02 | 3.5e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/dot_product_u8_own_simd/1024` | 97.1 ns | 96.9 ns..97.1 ns | 0.07 | 1.06e+10 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/dot_product_u8_own_simd/128` | 18.7 ns | 18.7 ns..18.7 ns | 0.02 | 6.83e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/dot_product_u8_own_simd/384` | 43.1 ns | 43 ns..43.1 ns | 0.12 | 8.92e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/dot_product_u8_own_simd/768` | 75.6 ns | 75.5 ns..75.6 ns | 0.12 | 1.02e+10 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/euclidean_f32_bytes_own_simd/1024` | 144 ns | 144 ns..145 ns | 0.44 | 7.09e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/euclidean_f32_bytes_own_simd/128` | 32.5 ns | 32.5 ns..32.5 ns | 0.00 | 3.94e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/euclidean_f32_bytes_own_simd/384` | 67.5 ns | 67.3 ns..67.7 ns | 0.25 | 5.69e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/euclidean_f32_bytes_own_simd/768` | 113 ns | 112 ns..113 ns | 0.46 | 6.82e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/euclidean_f32_own_simd/1024` | 145 ns | 145 ns..145 ns | 0.25 | 7.05e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/euclidean_f32_own_simd/128` | 31.1 ns | 30.9 ns..31.2 ns | 0.45 | 4.12e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/euclidean_f32_own_simd/384` | 65.7 ns | 65.7 ns..65.7 ns | 0.03 | 5.84e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/euclidean_f32_own_simd/768` | 112 ns | 112 ns..113 ns | 0.21 | 6.84e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/euclidean_f32_scalar_autovec/1024` | 381 ns | 378 ns..381 ns | 0.38 | 2.69e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/euclidean_f32_scalar_autovec/128` | 53.1 ns | 53.1 ns..53.1 ns | 0.01 | 2.41e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/euclidean_f32_scalar_autovec/384` | 147 ns | 147 ns..148 ns | 0.06 | 2.6e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/euclidean_f32_scalar_autovec/768` | 285 ns | 285 ns..286 ns | 0.06 | 2.69e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/euclidean_f32_simsimd/1024` | 307 ns | 307 ns..307 ns | 0.03 | 3.34e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/euclidean_f32_simsimd/128` | 43.7 ns | 43.4 ns..43.8 ns | 0.41 | 2.93e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/euclidean_f32_simsimd/384` | 115 ns | 114 ns..115 ns | 0.58 | 3.34e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/euclidean_f32_simsimd/768` | 231 ns | 231 ns..231 ns | 0.04 | 3.32e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/euclidean_sq_u8_own_simd/1024` | 110 ns | 110 ns..110 ns | 0.29 | 9.31e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/euclidean_sq_u8_own_simd/128` | 20.7 ns | 20.7 ns..20.7 ns | 0.03 | 6.19e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/euclidean_sq_u8_own_simd/384` | 47 ns | 47 ns..47 ns | 0.06 | 8.17e+09 Elem/s | DEGRADED | eingeschraenkt |
| `simd_bench` | `distance_comparison/euclidean_sq_u8_own_simd/768` | 85.9 ns | 84.3 ns..86 ns | 1.13 | 8.94e+09 Elem/s | DEGRADED | eingeschraenkt |

#### Crate `store` (45 Benchmarks)

| Target / Step | Benchmark | Median | Min..Max | CV % | Durchsatz | Qualität | Belastbar |
|---|---|---:|---:|---:|---:|---|---|
| `block_cache_bench` | `BlockCache_MultiThreaded_HotSet/readers_16_threads` | 84.5 us | 84.4 us..85.1 us | 0.47 | - | DEGRADED | eingeschraenkt |
| `block_cache_bench` | `BlockCache_MultiThreaded_HotSet/readers_32_threads` | 152 us | 123 us..152 us | 11.64 | - | DEGRADED | eingeschraenkt |
| `block_cache_bench` | `BlockCache_MultiThreaded_HotSet/readers_8_threads` | 54.2 us | 54.2 us..54.4 us | 0.18 | - | DEGRADED | eingeschraenkt |
| `lsm_commit_probe_bench` | `lsm_commit_probe/single_writer_1put_per_commit` | 2.43 s | 2.28 s..2.51 s | 5.00 | - | CLEAN | ja |
| `lsm_concurrency_bench` | `LSM_Concurrent_Commits/commit_tps_writers/1` | 7.87 ms | 7.1 ms..9.26 ms | 13.53 | 127 Elem/s | DEGRADED | eingeschraenkt |
| `lsm_concurrency_bench` | `LSM_Concurrent_Commits/commit_tps_writers/16` | 9.88 ms | 9.69 ms..12.4 ms | 14.11 | 1.62e+03 Elem/s | DEGRADED | eingeschraenkt |
| `lsm_concurrency_bench` | `LSM_Concurrent_Commits/commit_tps_writers/32` | 10 ms | 9.67 ms..11.2 ms | 7.85 | 3.2e+03 Elem/s | DEGRADED | eingeschraenkt |
| `lsm_concurrency_bench` | `LSM_Concurrent_Commits/commit_tps_writers/4` | 9.45 ms | 9.17 ms..12.8 ms | 19.43 | 424 Elem/s | DEGRADED | eingeschraenkt |
| `lsm_concurrency_bench` | `lsm_open_close` | 15 ms | 14.9 ms..16.1 ms | 4.17 | - | DEGRADED | eingeschraenkt |
| `memtable_bench` | `MemTable Concurrent Puts/new_full_key_blake3_sharding` | 2.16 ms | 2.15 ms..2.23 ms | 2.09 | - | CLEAN | ja |
| `memtable_bench` | `MemTable Concurrent Puts/old_first_byte_sharding` | 15.8 ms | 15.7 ms..15.8 ms | 0.32 | - | CLEAN | ja |
| `redb_comparative_bench` | `mixed_workload/contextra_store_mixed_workload` | 41.3 ms | 37.8 ms..43.7 ms | 7.31 | - | DEGRADED | eingeschraenkt |
| `redb_comparative_bench` | `mixed_workload/redb_mixed_workload` | 41.8 ms | 40.9 ms..43.5 ms | 3.12 | - | DEGRADED | eingeschraenkt |
| `redb_comparative_bench` | `random_read/contextra_store_random_read` | 1.28 us | 1.27 us..1.29 us | 0.57 | - | DEGRADED | eingeschraenkt |
| `redb_comparative_bench` | `random_read/redb_random_read` | 1.71 us | 1.71 us..1.73 us | 0.47 | - | DEGRADED | eingeschraenkt |
| `redb_comparative_bench` | `range_scan/contextra_store_range_scan` | 119 us | 119 us..127 us | 3.61 | - | DEGRADED | eingeschraenkt |
| `redb_comparative_bench` | `range_scan/redb_range_scan` | 80 us | 79.2 us..85.1 us | 3.96 | - | DEGRADED | eingeschraenkt |
| `redb_comparative_bench` | `range_scan/redb_range_scan_copied` | 162 us | 161 us..164 us | 0.91 | - | DEGRADED | eingeschraenkt |
| `redb_comparative_bench` | `sequential_write/contextra_store_sequential_write` | 437 ms | 415 ms..441 ms | 3.30 | - | DEGRADED | eingeschraenkt |
| `redb_comparative_bench` | `sequential_write/redb_sequential_write` | 587 ms | 586 ms..598 ms | 1.18 | - | DEGRADED | eingeschraenkt |
| `sstable_bench` | `bloom_probe/hit` | 117 ns | 117 ns..117 ns | 0.03 | - | CLEAN | ja |
| `sstable_bench` | `bloom_probe/miss` | 18.2 ns | 18.2 ns..18.2 ns | 0.18 | - | CLEAN | ja |
| `sstable_bench` | `lsm_point/get_x10` | 11.7 us | 11.7 us..11.7 us | 0.19 | - | CLEAN | ja |
| `sstable_bench` | `lsm_point/multi_get_at_k10` | 9.33 us | 9.32 us..9.58 us | 1.56 | - | CLEAN | ja |
| `sstable_bench` | `sstable_build/streaming_build/5000` | 17.9 ms | 16.6 ms..18 ms | 4.46 | 26.7 MiB/s | CLEAN | ja |
| `sstable_bench` | `sstable_lookups/point_lookup_with_cache` | 890 ns | 870 ns..896 ns | 1.55 | - | CLEAN | ja |
| `sstable_bench` | `sstable_lookups/point_lookup_without_cache` | 3.42 us | 3.37 us..3.45 us | 1.09 | - | CLEAN | ja |
| `sstable_bench` | `sstable_scan/sequential_scan/5000` | 429 us | 427 us..443 us | 2.02 | 1.11e+03 MiB/s | CLEAN | ja |
| `txn_bench` | `snapshot_registry_min_active/min_active_seqno/10` | 1.48 ns | 1.48 ns..1.5 ns | 0.85 | - | CLEAN | ja |
| `txn_bench` | `snapshot_registry_min_active/min_active_seqno/1000` | 1.48 ns | 1.48 ns..1.48 ns | 0.08 | - | CLEAN | ja |
| `txn_bench` | `snapshot_registry_min_active/min_active_seqno/100000` | 1.48 ns | 1.48 ns..1.48 ns | 0.06 | - | CLEAN | ja |
| `txn_bench` | `snapshot_registry_pin_current/pin_current_and_drop/10` | 260 ns | 257 ns..268 ns | 2.16 | - | CLEAN | ja |
| `txn_bench` | `snapshot_registry_pin_current/pin_current_and_drop/1000` | 281 ns | 280 ns..288 ns | 1.56 | - | CLEAN | ja |
| `txn_bench` | `snapshot_registry_pin_current/pin_current_and_drop/100000` | 303 ns | 302 ns..304 ns | 0.33 | - | CLEAN | ja |
| `txn_bench` | `tx_buffer_stage_drain_kv` | 547 ns | 544 ns..548 ns | 0.40 | - | CLEAN | ja |
| `wal_bench` | `E_ST1_Flush_Latency/merge_paused` | 73.9 ms | 65.4 ms..79.1 ms | 9.45 | - | CLEAN | ja |
| `wal_bench` | `E_ST1_Flush_Latency/with_merge_job` | 67.8 ms | 65.7 ms..69.5 ms | 2.80 | - | CLEAN | ja |
| `wal_bench` | `MFW5_Commit_Throughput/concurrent_commits/1` | 7.34 ms | 7.13 ms..7.39 ms | 1.91 | 136 Elem/s | CLEAN | ja |
| `wal_bench` | `MFW5_Commit_Throughput/concurrent_commits/32` | 11.3 ms | 11.1 ms..11.4 ms | 1.25 | 2.84e+03 Elem/s | CLEAN | ja |
| `wal_bench` | `MFW5_Commit_Throughput/concurrent_commits/8` | 10.1 ms | 10 ms..12.2 ms | 11.28 | 795 Elem/s | CLEAN | ja |
| `wal_bench` | `MFW5_Encryption/encode_frame_aead/128` | 9.11 us | 9.1 us..9.13 us | 0.17 | 1.41e+07 Elem/s | CLEAN | ja |
| `wal_bench` | `MFW5_Encryption/encode_frame_aead/32` | 3.02 us | 3.01 us..3.04 us | 0.50 | 1.06e+07 Elem/s | CLEAN | ja |
| `wal_bench` | `MFW5_Encryption/encode_frame_aead/8` | 1.47 us | 1.46 us..1.47 us | 0.17 | 5.45e+06 Elem/s | CLEAN | ja |
| `wal_bench` | `MFW5_VfsFile_Sync_Baseline/growing_write_at_sync_all` | 5.71 ms | 5.68 ms..6.05 ms | 3.57 | - | CLEAN | ja |
| `wal_bench` | `MFW5_VfsFile_Sync_Baseline/prezeroed_write_at_sync_data` | 2.21 ms | 2.07 ms..2.22 ms | 3.91 | - | CLEAN | ja |

#### Crate `sys` (10 Benchmarks)

| Target / Step | Benchmark | Median | Min..Max | CV % | Durchsatz | Qualität | Belastbar |
|---|---|---:|---:|---:|---:|---|---|
| `sys_bench` | `direct_io_m5/buffered_fadvise_point_read_4k` | 1.03 us | 1.03 us..1.07 us | 1.55 | - | CLEAN | ja |
| `sys_bench` | `direct_io_m5/buffered_fadvise_rerank_30x4k` | 30.9 us | 30.9 us..31.5 us | 0.80 | - | CLEAN | ja |
| `sys_bench` | `direct_io_m5/o_direct_point_read_4k` | 103 us | 102 us..104 us | 0.77 | - | CLEAN | ja |
| `sys_bench` | `direct_io_m5/o_direct_rerank_30x4k` | 3.11 ms | 3.09 ms..3.13 ms | 0.49 | - | CLEAN | ja |
| `sys_bench` | `durability/durable_file_sync_data` | 5.75 ms | 5.13 ms..6.64 ms | 9.92 | - | CLEAN | ja |
| `sys_bench` | `durability/durable_flush_file_no_meta` | 2.28 ms | 2.25 ms..2.53 ms | 5.01 | - | CLEAN | ja |
| `sys_bench` | `durability/durable_flush_file_with_meta` | 5.02 ms | 4.75 ms..5.18 ms | 3.19 | - | CLEAN | ja |
| `sys_bench` | `durability/write_all_durable_4k` | 25.2 us | 20.6 us..48.5 us | 37.07 | - | CLEAN | nein |
| `sys_bench` | `mmap/mmap_readonly_map` | 13.4 us | 13.4 us..13.4 us | 0.16 | - | CLEAN | ja |
| `sys_bench` | `mmap/sealed_file_map_readonly` | 13.3 us | 13.3 us..13.5 us | 0.49 | - | CLEAN | ja |

#### Crate `testkit` (2 Benchmarks)

| Target / Step | Benchmark | Median | Min..Max | CV % | Durchsatz | Qualität | Belastbar |
|---|---|---:|---:|---:|---:|---|---|
| `testkit_bench` | `fault_vfs_write_and_read` | 210 ns | 210 ns..212 ns | 0.52 | - | CLEAN | ja |
| `testkit_bench` | `manual_clock_advance_and_read` | 11.3 ns | 11.3 ns..11.3 ns | 0.04 | - | CLEAN | ja |

#### Crate `text` (11 Benchmarks)

| Target / Step | Benchmark | Median | Min..Max | CV % | Durchsatz | Qualität | Belastbar |
|---|---|---:|---:|---:|---:|---|---|
| `text_bench` | `analyzer_pipeline_long_de` | 872 us | 868 us..882 us | 0.86 | - | CLEAN | ja |
| `text_bench` | `analyzer_pipeline_long_en` | 454 us | 453 us..459 us | 0.70 | - | CLEAN | ja |
| `text_bench` | `analyzer_pipeline_short_de` | 6.05 us | 6.01 us..6.11 us | 0.89 | - | CLEAN | ja |
| `text_bench` | `analyzer_pipeline_short_en` | 2.65 us | 2.62 us..2.66 us | 0.82 | - | CLEAN | ja |
| `text_bench` | `bm25_score_term` | 17.8 ns | 17.8 ns..17.8 ns | 0.02 | - | CLEAN | ja |
| `text_bench` | `default_tokenizer_sample` | 4.65 us | 4.63 us..4.68 us | 0.46 | - | CLEAN | ja |
| `text_bench` | `german_morph_tokenizer_sample` | 9.06 us | 9.06 us..9.06 us | 0.04 | - | CLEAN | ja |
| `text_bench` | `inverted_index_insert_commit_200_docs` | 10.2 ms | 10.2 ms..10.3 ms | 0.14 | - | CLEAN | ja |
| `text_bench` | `inverted_index_search_top10_200_docs` | 50.2 us | 50.1 us..50.2 us | 0.14 | - | CLEAN | ja |
| `text_bench` | `segment_from_decoded_20k` | 9.46 ms | 9.46 ms..9.48 ms | 0.14 | - | CLEAN | ja |
| `text_bench` | `tail_search_30k` | 1.56 ms | 1.25 ms..1.59 ms | 12.59 | - | CLEAN | ja |

#### Crate `types` (8 Benchmarks)

| Target / Step | Benchmark | Median | Min..Max | CV % | Durchsatz | Qualität | Belastbar |
|---|---|---:|---:|---:|---:|---|---|
| `types_bench` | `budget_consume_then_available` | 17.3 ns | 17.3 ns..17.4 ns | 0.11 | - | CLEAN | ja |
| `types_bench` | `codec_open_read` | 84.9 ns | 84.9 ns..84.9 ns | 0.02 | - | CLEAN | ja |
| `types_bench` | `codec_write_seal` | 147 ns | 145 ns..148 ns | 1.24 | - | CLEAN | ja |
| `types_bench` | `filter_and_eq_not_gt` | 70.2 ns | 70.2 ns..70.5 ns | 0.23 | - | CLEAN | ja |
| `types_bench` | `ids_doc_id_from_key` | 164 ns | 164 ns..164 ns | 0.01 | - | CLEAN | ja |
| `types_bench` | `ids_tenant_ref_try_new_64b` | 7.26 ns | 7.26 ns..7.29 ns | 0.22 | - | CLEAN | ja |
| `types_bench` | `tombstone_check` | 2.88 ns | 2.88 ns..2.88 ns | 0.04 | - | CLEAN | ja |
| `types_bench` | `tombstone_make` | 18 ns | 18 ns..18 ns | 0.02 | - | CLEAN | ja |

#### Crate `vector` (61 Benchmarks)

| Target / Step | Benchmark | Median | Min..Max | CV % | Durchsatz | Qualität | Belastbar |
|---|---|---:|---:|---:|---:|---|---|
| `acorn_vs_post_filter` | `ACORN_Vs_PostFilter_Baseline/selectivity_01_percent` | 3.78 us | 3.78 us..3.78 us | 0.11 | - | CLEAN | ja |
| `acorn_vs_post_filter` | `ACORN_Vs_PostFilter_Baseline/selectivity_10_percent` | 9.26 us | 9.2 us..9.27 us | 0.38 | - | CLEAN | ja |
| `acorn_vs_post_filter` | `ACORN_Vs_PostFilter_Baseline/selectivity_50_percent` | 40.5 us | 40.5 us..40.7 us | 0.27 | - | CLEAN | ja |
| `distance_bench` | `Distances_dim_128/simd_auto_cosine` | 63.6 ns | 63.1 ns..63.9 ns | 0.66 | 2.01e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_128/simd_auto_dot_product` | 32.8 ns | 32.7 ns..33.1 ns | 0.69 | 3.91e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_128/simd_auto_euclidean` | 41.4 ns | 41.4 ns..46.3 ns | 6.55 | 3.09e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_128/simd_scalar_cosine` | 167 ns | 164 ns..167 ns | 1.05 | 7.64e+08 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_128/simd_scalar_dot_product` | 55.1 ns | 55 ns..55.1 ns | 0.08 | 2.32e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_128/simd_scalar_euclidean` | 64.7 ns | 64.7 ns..64.7 ns | 0.03 | 1.98e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_128/vector_public_cosine` | 317 ns | 316 ns..317 ns | 0.12 | 4.04e+08 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_128/vector_public_dot_product` | 290 ns | 290 ns..291 ns | 0.06 | 4.41e+08 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_128/vector_public_euclidean` | 296 ns | 296 ns..296 ns | 0.04 | 4.32e+08 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_128/vector_trusted_cosine` | 65.6 ns | 63.3 ns..66.2 ns | 2.37 | 1.95e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_128/vector_trusted_dot_product` | 30.7 ns | 30.3 ns..31 ns | 1.13 | 4.16e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_128/vector_trusted_euclidean` | 36.1 ns | 35.1 ns..36.1 ns | 1.57 | 3.55e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_1536/simd_auto_cosine` | 318 ns | 318 ns..319 ns | 0.13 | 4.82e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_1536/simd_auto_dot_product` | 212 ns | 212 ns..213 ns | 0.22 | 7.24e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_1536/simd_auto_euclidean` | 213 ns | 213 ns..213 ns | 0.02 | 7.23e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_1536/simd_scalar_cosine` | 1.66 us | 1.66 us..1.66 us | 0.02 | 9.23e+08 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_1536/simd_scalar_dot_product` | 567 ns | 567 ns..568 ns | 0.07 | 2.71e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_1536/simd_scalar_euclidean` | 572 ns | 572 ns..572 ns | 0.03 | 2.69e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_1536/vector_public_cosine` | 2.99 us | 2.99 us..3 us | 0.17 | 5.14e+08 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_1536/vector_public_dot_product` | 2.88 us | 2.88 us..2.88 us | 0.01 | 5.33e+08 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_1536/vector_public_euclidean` | 2.88 us | 2.88 us..2.89 us | 0.01 | 5.32e+08 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_1536/vector_trusted_cosine` | 318 ns | 317 ns..319 ns | 0.27 | 4.84e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_1536/vector_trusted_dot_product` | 207 ns | 207 ns..207 ns | 0.09 | 7.42e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_1536/vector_trusted_euclidean` | 208 ns | 208 ns..214 ns | 1.58 | 7.38e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_384/simd_auto_cosine` | 111 ns | 108 ns..111 ns | 1.85 | 3.45e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_384/simd_auto_dot_product` | 63.5 ns | 63.4 ns..63.6 ns | 0.17 | 6.05e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_384/simd_auto_euclidean` | 73.5 ns | 73.2 ns..73.5 ns | 0.23 | 5.22e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_384/simd_scalar_cosine` | 439 ns | 438 ns..439 ns | 0.07 | 8.75e+08 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_384/simd_scalar_dot_product` | 152 ns | 152 ns..153 ns | 0.28 | 2.52e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_384/simd_scalar_euclidean` | 157 ns | 157 ns..158 ns | 0.37 | 2.44e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_384/vector_public_cosine` | 806 ns | 806 ns..807 ns | 0.04 | 4.76e+08 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_384/vector_public_dot_product` | 771 ns | 771 ns..771 ns | 0.01 | 4.98e+08 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_384/vector_public_euclidean` | 769 ns | 769 ns..770 ns | 0.06 | 4.99e+08 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_384/vector_trusted_cosine` | 112 ns | 112 ns..112 ns | 0.24 | 3.42e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_384/vector_trusted_dot_product` | 60 ns | 59.3 ns..61.1 ns | 1.52 | 6.4e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_384/vector_trusted_euclidean` | 74 ns | 73.7 ns..74.1 ns | 0.26 | 5.19e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_768/simd_auto_cosine` | 180 ns | 179 ns..196 ns | 5.06 | 4.27e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_768/simd_auto_dot_product` | 110 ns | 110 ns..110 ns | 0.26 | 6.99e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_768/simd_auto_euclidean` | 119 ns | 119 ns..119 ns | 0.27 | 6.43e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_768/simd_scalar_cosine` | 846 ns | 846 ns..847 ns | 0.09 | 9.07e+08 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_768/simd_scalar_dot_product` | 291 ns | 291 ns..291 ns | 0.07 | 2.64e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_768/simd_scalar_euclidean` | 295 ns | 295 ns..296 ns | 0.17 | 2.6e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_768/vector_public_cosine` | 1.53 us | 1.53 us..1.53 us | 0.10 | 5.03e+08 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_768/vector_public_dot_product` | 1.46 us | 1.46 us..1.46 us | 0.01 | 5.25e+08 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_768/vector_public_euclidean` | 1.47 us | 1.47 us..1.47 us | 0.12 | 5.23e+08 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_768/vector_trusted_cosine` | 179 ns | 178 ns..180 ns | 0.64 | 4.3e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_768/vector_trusted_dot_product` | 107 ns | 107 ns..113 ns | 3.17 | 7.17e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_bench` | `Distances_dim_768/vector_trusted_euclidean` | 117 ns | 117 ns..119 ns | 1.07 | 6.56e+09 Elem/s | DEGRADED | eingeschraenkt |
| `distance_nan_impact_bench` | `distance_nan_impact/compute_distance_trusted_no_nan_scan` | 204 ns | 204 ns..204 ns | 0.05 | - | CLEAN | ja |
| `distance_nan_impact_bench` | `distance_nan_impact/compute_distance_validated_nan_scan` | 1.55 us | 1.55 us..1.55 us | 0.01 | - | CLEAN | ja |
| `hnsw_bench` | `vector_index/filtered_1pct_k10/20000` | 462 us | 462 us..463 us | 0.16 | - | CLEAN | ja |
| `hnsw_bench` | `vector_index/flat_20k_384_scratch/20000` | 1.61 ms | 1.61 ms..1.62 ms | 0.19 | - | CLEAN | ja |
| `hnsw_bench` | `vector_index/flat_sq8_k10/20000` | 1.62 ms | 1.61 ms..1.62 ms | 0.31 | - | CLEAN | ja |
| `hnsw_bench` | `vector_index/hnsw_ef64_k10/20000` | 901 us | 897 us..904 us | 0.41 | - | CLEAN | ja |
| `sq8_bench` | `SQ8/asymmetric_dist_cosine` | 2.82 us | 2.82 us..2.82 us | 0.02 | - | CLEAN | ja |
| `sq8_bench` | `SQ8/dequantize` | 4.52 us | 4.52 us..4.53 us | 0.16 | - | CLEAN | ja |
| `sq8_bench` | `SQ8/quantize` | 21.8 us | 21.8 us..21.8 us | 0.02 | - | CLEAN | ja |
| `sq8_bench` | `SQ8/symmetric_dist_cosine` | 5.33 us | 5.32 us..5.33 us | 0.09 | - | CLEAN | ja |
---

## 9. Priorisierte Handlungsempfehlungen & Neue Spezifikations-Baselines

### 9.1 P0 — Sofortige Korrektheits-, Crash- und Gate-Blocker

1. **`contextra-simd` ULP-Bug bei `dot` (`n = 385`):**
   - *Ort:* `crates/contextra-simd/tests/kernel_ulp_randlaengen.rs:37` (Proptest-Fehler bei `n = 385`, `idx = 6`).
   - *Aktion:* Scalar-Tail-/Remainder-Handling der AVX2-`dot`-Implementierung für Längen `384 + 1` (Rest nach Vielfachen von 8/16/32) korrigieren und unter ASan + Release-Stress verifizieren.
2. **`contextra-engine` Cutover-Race in `search_slots_tests`:**
   - *Ort:* `crates/contextra-engine/src/collection/search_slots_tests.rs:231:5` (`GenerationId(0) != GenerationId(1)`).
   - *Aktion:* Sichtbarkeits-Cutover zwischen Pin und Generation-Wechsel atomar/synchronisiert korrigieren; unter TSan + 6x Stress-Lauf verifizieren.
3. **`contextra-e2e` Crash-Konsistenz beim Bulk-Ingest (`e2e_3_kill_during_bulk_ingest`):**
   - *Ort:* `tests/e2e` (`contextra ["search", "kopfaaaa", "--json"]` -> `exit status 3: collection not found: default`).
   - *Aktion:* Collection-Katalog-Erstellung vor Beginn des Bulk-Ingests durabel syncen (WAL/Manifest-Fsync vor erstem Chunk), sodass ein `SIGKILL` mitten im Ingest niemals eine nicht-existente `default`-Collection hinterlässt.
4. **`scale-100k` Abbruch beim Erase (`Storage("erasure io error")`):**
   - *Ort:* `scale-100k` (`2000`, `10000`, `30000` Chunks brechen nach dem letzten Intervall vor `reopen`/`erase` ab).
   - *Aktion:* Ursache des `erasure io error` im Erase-Pfad unter großen/frischen Segmenten beheben, damit `reopen` und `erase` in `scale-100k` wieder vollständig gemessen werden.
5. **Triviale Build-/Gate-Fixes (sofort grün machbar):**
   - `crates/contextra-text/src/memory_index.rs:219:52`: `.ok()` durch explizite Fehlerbehandlung oder `#[expect(..., reason = "D-93/<kategorie>: ...")]` ersetzen (`clippy` grün).
   - `crates/contextra-ingest/fuzz/Cargo.toml`: `[package.metadata]` mit `cargo-fuzz = true` ergänzen (alle 8 Ingest-Fuzzer freischalten).
   - `crates/contextra-vector/src/`: Öffentliche Funktionen (`126 pub fn > 120`) auf `<= 120` konsolidieren (`registration_gate` grün).
   - `benchmarks/contextra-bench/tests/r1_measure_smoke.rs:28:5`: Erwartete Metrik-Anzahl von `15` auf `16` aktualisieren.
   - `crates/contextra-graph/benches/csr_traversal_bench.rs:57:18`: Test-Graph mit gültigen `EntityId >= 1` statt reservierter `EntityId 0` initialisieren.

### 9.2 P1 — Architektur- & Performance-Engpässe

1. **Write Amplification von `38,8x` / `116x` auf R1-Pflicht `<= 6,0x` (Ziel `<= 3,5x`) senken:**
   - Haupttreiber ist die Kombination aus per-Document-WAL-Fsync, Metadaten-Frames und häufigen Compaction-/Segment-Neuschreibungen bei `10k–30k` Chunks. Batching-Granularität, WAL-Frame-Overhead und Compaction-Trigger müssen für Bulk-Ingest gezielt optimiert werden.
2. **ASan Memory-Spike in `contextra-store` bei großen Werten untersuchen:**
   - `differential_redb_under_memory_pressure_large_values` zeigt `+83,22 MiB` RSS-Wachstum bei nur `1,40 MiB` geschriebener Payload (Op-Index 20). Buffer-/Arena-Freigabe bei großen Werten und `Compact`/`Restart`-Sequenzen prüfen.
3. **Public-API-Overhead in `contextra-vector` (`7,2x–13,6x`) reduzieren:**
   - `vector_public_*` verliert gegenüber `vector_trusted_*` (`107 ns` vs. `1.460 ns` bei `dim=768`) fast die gesamte SIMD-Beschleunigung durch einen separaten NaN/Inf-Scan. Validierung in den SIMD-Ladevorgang integrieren oder für intern validierte Vektoren konsequent den Trusted-Pfad nutzen.
4. **Kaltstart & RSS-Overhead (`contextra-store` vs. SQLite) adressieren:**
   - `490,6 ms` / `101,1 MiB` (10k Chunks) vs. `10,17 ms` / `9,4 MiB` bei SQLite. Bei `2,76 s` Kaltstart mit `21 MiB` WAL-Rest dominiert das WAL-Replay (`10.002` Frames). Checkpointing/WAL-Truncate-Strategie und Lazy-Loading von Index-Strukturen beim `Engine::open` prüfen.
5. **HNSW-Latenzsprung & Settle-Zeit bei 30k Dokumenten (`1,70 ms -> 6,15 ms`, `105,9 s` Settle):**
   - Hintergrund-HNSW-Build und Tail-Suche zwischen 20k und 30k Chunks profilieren.

### 9.3 P2 — Verifikations- & Messhygiene

1. **Echte Loom-Tests für `store` und `testkit`:** Mock-Modelle in `loom_gate` und `loom_erasure` durch Tests gegen die produktiven Lock-/Epoch-/Publish-Typen ersetzen.
2. **Miri-Laufzeit in `store` kürzen & `fsync` abstrahieren:** Iterationen unter `cfg!(miri)` reduzieren (unter 20 min halten) und `RealFs::sync_dir` im Miri-Pfad über `cfg!(miri)`-fähige VFS-Abstraktion testen.
3. **TSan-Subprozess-Build (`chaos_writer`):** `chaos_power_cut` so anpassen, dass `target/`-Profile unter `-Zbuild-std` / TSan nicht am generierten Profilnamen (`b01ac59838ebdade`) scheitern.
4. **Messumgebung für belastbare `competitive_kv`- & `storebench`-Entscheidungen:** Mindestens `>= 5` Wiederholungen ohne Swap-Paging (`swapoff` / mehr freier RAM) und mit `RLIMIT_MEMLOCK = unlimited` durchführen, sowie echte Embedding-Korpora für Hybrid- und Reranking-Validierung ergänzen.
5. **`contextra-adapt`:** Unit-Tests in `crates/contextra-adapt/src/` ergänzen (aktuell `0` Tests).

## 10. Wiederholungslauf nach den Store-Änderungen (Stand 2026-12-19)

Der Nachtlauf wird mit denselben Profilen und Limits wie in Abschnitt 5 wiederholt (`python3 tools/ctx.py bench-nacht --profil laptop --compare-prev --max-hours 8`). Diese Tabelle nennt, was sich im Store seit dem Lauf vom 2026-12-17 geändert hat und woran der Wiederholungslauf es misst. Stand der Verifikation je Zeile steht in `crates/contextra-store/BACKLOG.md`; „Soll“ heißt: Code ist da, die Messung liefert der Nachtlauf.

| Befund | Änderung | Messpunkt im Wiederholungslauf | Soll |
|---|---|---|---|
| `B-542` | FS-Tests unter Miri ausgewiesen (`ignore = "requires OS fsync"`), `proptest` ohne `getcwd`, Fixture per `include_bytes` | `miri__store__sb`, `miri__store__tb` (§7) | je < 180 s, 0 Fehler, ≥ 50 aktive Tests |
| `B-547` | Löschreserve = `ERASE_RESERVE_MIN_*` je Profil (Standard 264 MiB statt 128 MiB); Micro-Checkpoint-Takt 1 000 Frames | Kaltstart 10k Chunks (§6.3), `disk_full_*` im Fault-Lauf | kein Unterschreiten von `INV-ENOSPC-1`; Kaltstart-Werte neu messen, keine Baseline anheben |
| `B-55c` | Pending-Delete-Backoff hat einen Verbraucher (`retry_until_drained`, `LsmStorage::run_pending_delete_worker`); Test `erasure::pending::tests::retry_until_drained_*` | `store_fault_injection` (§5), `store` Stress | 0 rot, 0 flaky |

Hinweis zur Messhygiene (§9.3 Punkt 4): Vor dem Lauf `python3 tools/ctx.py bench-doctor` ausführen und genug freien RAM sicherstellen (`tools/cc/iso.sh` startet unter 2 500 MiB nicht). Ein DEGRADED-Lauf ist keine Entscheidungsgrundlage und ändert keine Baseline.
