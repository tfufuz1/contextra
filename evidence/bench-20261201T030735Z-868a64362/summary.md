# Contextra Benchmark und Belastungstest

> **UNVOLLSTAENDIG:** Abbruch durch Benutzer (Strg-C) (ABGEBROCHEN: 103, PENDING: 0)

- Commit `868a64362` (2026-12-01 02:56:06 +0100), Branch `main`, ungespeicherte Aenderungen: False, Cargo.lock `cc2d9110e1c7`, reproduzierbar: ja
- Start 2026-12-01T03:07:35+00:00, Dauer 432.7 min, Profil `standard`, Wiederholungen je Bench 3 (adaptiv bis 5 bei CV > 30 %)
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9 GiB RAM
- CPU: AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx
- Toolchain: rustc 1.89.0 (29483883e 2025-08-04)
- Messverzeichnis: `<REPO>/evidence/bench-20261201T030735Z-868a64362/tmp`, fsync wirksam: True
- native: False, Overflow-Checks aus: False, tune: False

## Gesamt

- **FAIL**: 7
- **ABGEBROCHEN**: 103
- **PASS**: 42

**MESSUNG UNGUELTIG ODER EINGESCHRAENKT:**
- Umgebung: Swap in Benutzung (939 MiB; --tune versucht swapoff, sonst `sudo swapoff -a`)
- Gate blockiert: bench/harness wurden uebersprungen

**Warnungen zur Messumgebung:**
- Swap in Benutzung (939 MiB; --tune versucht swapoff, sonst `sudo swapoff -a`)
- nur 22.0 GiB frei: Release-Builds aller Benches brauchen leicht 15-25 GiB
- RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited`)

## Rote Schritte, Abbrueche und Luecken

| Schritt | Status | Sek | Detail | Log |
|---|---|---|---|---|
| `messumgebung` | FAIL | 2.3 | Messumgebung ungueltig, bench/harness werden uebersprungen: Swap in Benutzung (939 MiB; --tune versucht swapoff, sonst `sudo swapoff -a`) \| Abhilfe: --tune (root/sudo), Host beruhigen, oder --allow-dirty-env (Ergebnisse UNGUELTIG) | `logs/004_messumgebung.log` |
| `fmt` | FAIL | 4.7 | rc=1 | `logs/039_fmt.log` |
| `clippy` | FAIL | 4.3 | error: use of deprecated tuple variant `contextra_types::ContextraError::GraphRepairFailed`: Indexspezifische Fehler gehören in das Crate contextra-vector \| error: casting `usize` to `u32` may truncate the value on targets with 64-bit wide pointers \| error: doc list item without indentation | `logs/040_clippy.log` |
| `deny` | FAIL | 1.5 | error[unmaintained]: Bincode is unmaintained \| error[vulnerability]: Scalar Multiplication Arithmetic Bug in AVX-512 Backend \| error[unmaintained]: fxhash - no longer maintained | `logs/042_deny.log` |
| `audit` | FAIL | 1.7 | error: 1 vulnerability found! | `logs/043_audit.log` |
| `stress__store` | FAIL | 3600.1 | Build der Tests fehlgeschlagen: Timeout/unbekannt | `logs/046_stress__store.log` |
| `stress__vector` | FAIL | 5.6 | Build der Tests fehlgeschlagen: error[E0308]: mismatched types \| error: could not compile `contextra-vector` (lib) due to 1 previous error \| error: could not compile `contextra-vector` (lib test) due to 1 previous error | `logs/047_stress__vector.log` |
| `stress__graph` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `logs/049_stress__graph.log` |
| `stress__sys` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__db` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__engine` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__checkpoint` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__contextra` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__crypto` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__durable-fs` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__mcp` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__ports` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__rank` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__sync` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__testkit` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__text` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__types` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__bench__competitive_kv` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__checkpoint__checkpoint_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__crypto__crypto_benchmarks` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__crypto__deletion_proof_latency_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__durable-fs__fs_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__graph__binary_edge_regression` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__graph__csr_traversal_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__mvcc__mvcc_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__rank__rank_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__simd__simd_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__store__block_cache_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__store__lsm_commit_probe_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__store__lsm_concurrency_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__store__memtable_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__store__redb_comparative_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__store__sstable_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__store__wal_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__sys__sys_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__testkit__testkit_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__text__text_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__types__types_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__vector__acorn_vs_post_filter` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__vector__audit_benchmarks` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__vector__distance_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__vector__distance_nan_impact_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__vector__filtered_search_selectivity_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__vector__flush_threshold_amplification` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__vector__hnsw_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__vector__hnsw_delete_search_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__vector__overfetch_selectivity` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__vector__partial_rebuild_recall_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__vector__sq8_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `harness_build` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `harness_cli_probe` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `harness_synthetisch` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `harness_ann_synthetisch` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `harness_scale__10000` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `harness_scale__20000x768` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `harness_scale__100000` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `loom__crypto` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `loom__engine` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `loom__graph` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `loom__mvcc` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `loom__store` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `loom__sync` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `loom__testkit` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `loom__vector` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `nightly_tooling` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `miri__simd__sb` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `miri__simd__tb` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `san__asan__simd` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `miri__store__sb` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `miri__store__tb` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `miri__store__seeds__campaign_fuzzregress_memtable_concurrent` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `miri__store__seeds__group_commit_flush_race` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `miri__store__seeds__wal_hmac_rollback_race` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `san__asan__store` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `miri__sys__sb` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `miri__sys__tb` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `san__asan__sys` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `san__tsan__engine` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `san__tsan__graph` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `san__tsan__mvcc` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `san__tsan__store` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `san__tsan__vector` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz_tooling` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__crypto__deletion_proof_tamper` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__crypto__deletion_proof_verify_external_fuzz` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__crypto__wal_hmac_chain_verify_fuzz` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__db__rrf_fusion` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__graph__fuzz_graph_persist` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__mcp__fuzz_jsonrpc_parsing` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__mcp__fuzz_prompt_injection_guard` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__store__fuzz_compaction_interleave` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__store__fuzz_manifest_load` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__store__fuzz_memtable_concurrent` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__store__fuzz_recovery_arbitrary_state` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__store__fuzz_sstable_binary_search` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__store__fuzz_sstable_block_footer` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__store__fuzz_tenant_codec` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__store__fuzz_wal_replay` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__store__wal_mutation_chaos` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__store__wal_roundtrip` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__text__fuzz_bm25_tokenize` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__text__fuzz_tokenizer_smoke` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__vector__fuzz_hnsw_persistence` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__vector__hnsw_insert_search` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |

## Abdeckungsmatrix (schlechtester Status je Crate; `-` = kein Schritt geplant = Evidenzluecke)

| Crate | stress | loom | miri | asan | tsan | fuzz |
|---|---|---|---|---|---|---|
| bench | ABGEBROCHEN | - | - | - | - | - |
| checkpoint | ABGEBROCHEN | - | - | - | - | - |
| contextra | ABGEBROCHEN | - | - | - | - | - |
| crypto | ABGEBROCHEN | ABGEBROCHEN | - | - | - | ABGEBROCHEN |
| db | ABGEBROCHEN | - | - | - | - | ABGEBROCHEN |
| durable-fs | ABGEBROCHEN | - | - | - | - | - |
| engine | ABGEBROCHEN | ABGEBROCHEN | - | - | ABGEBROCHEN | - |
| graph | ABGEBROCHEN | ABGEBROCHEN | - | - | ABGEBROCHEN | ABGEBROCHEN |
| mcp | ABGEBROCHEN | - | - | - | - | ABGEBROCHEN |
| mvcc | PASS | ABGEBROCHEN | - | - | ABGEBROCHEN | - |
| ports | ABGEBROCHEN | - | - | - | - | - |
| rank | ABGEBROCHEN | - | - | - | - | - |
| simd | PASS | - | ABGEBROCHEN | ABGEBROCHEN | - | - |
| store | FAIL | ABGEBROCHEN | ABGEBROCHEN | ABGEBROCHEN | ABGEBROCHEN | ABGEBROCHEN |
| sync | ABGEBROCHEN | ABGEBROCHEN | - | - | - | - |
| sys | ABGEBROCHEN | - | ABGEBROCHEN | ABGEBROCHEN | - | - |
| testkit | ABGEBROCHEN | ABGEBROCHEN | - | - | - | - |
| text | ABGEBROCHEN | - | - | - | - | ABGEBROCHEN |
| types | ABGEBROCHEN | - | - | - | - | - |
| vector | FAIL | ABGEBROCHEN | - | - | ABGEBROCHEN | ABGEBROCHEN |

Crates mit `unsafe` (Anzahl) und Miri-Abdeckung: simd=326, sys=24, store=1

## Stress / Belastungstests (Release, mehrere Laeufe)

| Crate | Status | Tests | Laeufe | rot | flaky | Hang/Crash | Detail |
|---|---|---|---|---|---|---|---|
| mvcc | PASS | 129 | 7 | 0 | 0 | 0 | 129 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe |
| store | FAIL | - | - | - | - | - | Build der Tests fehlgeschlagen: Timeout/unbekannt |
| vector | FAIL | - | - | - | - | - | Build der Tests fehlgeschlagen: error[E0308]: mismatched types \| error: could not compile `contextra-vector` (lib) due to 1 previous error \| error: could not co |
| simd | PASS | 96 | 7 | 0 | 0 | 0 | 96 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe |
| graph | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| sys | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| db | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| engine | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| bench | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| checkpoint | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| contextra | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| crypto | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| durable-fs | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| mcp | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| ports | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| rank | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| sync | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| testkit | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| text | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| types | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |

## Ressourcenverbrauch (Top 12 nach CPU-Zeit)

| Schritt | Wand s | CPU user s | CPU sys s | Spitzen-RSS MiB |
|---|---:|---:|---:|---:|
| `stress__store` | 3600.1 | 6844.4 | 173.8 | 2302.1 |
| `build__bench__competitive_kv` | 302.7 | 484.0 | 12.7 | 2199.3 |
| `stress__mvcc` | 203.5 | 364.8 | 20.7 | 812.0 |
| `stress__simd` | 73.3 | 125.4 | 5.4 | 673.3 |
| `build__store__block_cache_bench` | 94.4 | 110.5 | 3.2 | 1309.3 |
| `build__store__redb_comparative_bench` | 100.7 | 97.4 | 2.3 | 1031.8 |
| `build__store__lsm_commit_probe_bench` | 92.4 | 89.3 | 2.0 | 904.8 |
| `build__store__lsm_concurrency_bench` | 89.0 | 86.2 | 2.0 | 938.6 |
| `build__checkpoint__checkpoint_bench` | 61.4 | 59.0 | 1.6 | 616.8 |
| `build__vector__filtered_search_selectivity_bench` | 57.5 | 55.4 | 1.5 | 624.8 |
| `build__store__wal_bench` | 57.1 | 55.2 | 1.4 | 707.8 |
| `build__crypto__crypto_benchmarks` | 56.6 | 54.5 | 1.5 | 575.9 |

## Evidenz-Vollstaendigkeit

| Gruppe | geplant | PASS/INFO | rot (FAIL/TIMEOUT/PARTIAL/UNGUELTIG/ABGEBROCHEN) | Luecke (SKIPPED) |
|---|---|---|---|---|
| setup | 5 | 4 | 1 | 0 |
| build | 32 | 32 | 0 | 0 |
| check | 8 | 4 | 4 | 0 |
| stress | 20 | 2 | 18 | 0 |
| bench | 32 | 0 | 32 | 0 |
| harness | 7 | 0 | 7 | 0 |
| deep | 48 | 0 | 48 | 0 |

## Alle Schritte

| Gruppe | Schritt | Status | Sek | CPU s | RSS MiB | Detail |
|---|---|---|---|---|---|---|
| setup | `system_deps` | PASS | 0.0 | 0.0 | 0.0 | cc, git, curl, make vorhanden |
| setup | `rust_toolchain` | PASS | 0.7 | 0.0 | 0.0 | cargo 1.89.0 (c24e10642 2025-06-23) \| Pin 1.89.0 |
| setup | `workspace_metadata` | PASS | 0.1 | 0.0 | 0.0 | 20 Workspace-Crates, 20 ausgewaehlt, target=<REPO>/target |
| setup | `cargo_fetch` | PASS | 0.6 | 0.0 | 0.0 | Abhaengigkeiten geladen |
| setup | `messumgebung` | FAIL | 2.3 | 0.0 | 0.0 | Messumgebung ungueltig, bench/harness werden uebersprungen: Swap in Benutzung (939 MiB; --tune versucht swapoff, sonst `sudo swapoff -a`) \|  |
| build | `build__bench__competitive_kv` | PASS | 302.7 | 496.7 | 2199.3 |  |
| build | `build__checkpoint__checkpoint_bench` | PASS | 61.4 | 60.6 | 616.8 |  |
| build | `build__crypto__crypto_benchmarks` | PASS | 56.6 | 56.0 | 575.9 |  |
| build | `build__crypto__deletion_proof_latency_bench` | PASS | 46.5 | 46.0 | 577.5 |  |
| build | `build__durable-fs__fs_bench` | PASS | 33.0 | 32.6 | 500.9 |  |
| build | `build__graph__binary_edge_regression` | PASS | 41.3 | 40.8 | 569.7 |  |
| build | `build__graph__csr_traversal_bench` | PASS | 41.1 | 40.8 | 559.7 |  |
| build | `build__mvcc__mvcc_bench` | PASS | 56.3 | 55.7 | 515.8 |  |
| build | `build__rank__rank_bench` | PASS | 0.3 | 0.3 | 61.3 |  |
| build | `build__simd__simd_bench` | PASS | 34.5 | 34.2 | 514.3 |  |
| build | `build__store__block_cache_bench` | PASS | 94.4 | 113.7 | 1309.3 |  |
| build | `build__store__lsm_commit_probe_bench` | PASS | 92.4 | 91.3 | 904.8 |  |
| build | `build__store__lsm_concurrency_bench` | PASS | 89.0 | 88.2 | 938.6 |  |
| build | `build__store__memtable_bench` | PASS | 45.0 | 44.5 | 648.0 |  |
| build | `build__store__redb_comparative_bench` | PASS | 100.7 | 99.7 | 1031.8 |  |
| build | `build__store__sstable_bench` | PASS | 51.7 | 51.3 | 680.8 |  |
| build | `build__store__wal_bench` | PASS | 57.1 | 56.6 | 707.8 |  |
| build | `build__sys__sys_bench` | PASS | 47.4 | 47.0 | 510.1 |  |
| build | `build__testkit__testkit_bench` | PASS | 31.6 | 31.5 | 503.2 |  |
| build | `build__text__text_bench` | PASS | 46.2 | 45.8 | 557.9 |  |
| build | `build__types__types_bench` | PASS | 0.3 | 0.3 | 60.7 |  |
| build | `build__vector__acorn_vs_post_filter` | PASS | 43.2 | 42.8 | 501.9 |  |
| build | `build__vector__audit_benchmarks` | PASS | 18.0 | 17.9 | 399.1 |  |
| build | `build__vector__distance_bench` | PASS | 35.0 | 34.8 | 520.3 |  |
| build | `build__vector__distance_nan_impact_bench` | PASS | 37.0 | 36.7 | 507.6 |  |
| build | `build__vector__filtered_search_selectivity_bench` | PASS | 57.5 | 56.9 | 624.8 |  |
| build | `build__vector__flush_threshold_amplification` | PASS | 7.7 | 7.6 | 299.6 |  |
| build | `build__vector__hnsw_bench` | PASS | 42.1 | 41.7 | 584.1 |  |
| build | `build__vector__hnsw_delete_search_bench` | PASS | 42.3 | 42.0 | 587.1 |  |
| build | `build__vector__overfetch_selectivity` | PASS | 41.7 | 41.4 | 623.0 |  |
| build | `build__vector__partial_rebuild_recall_bench` | PASS | 53.4 | 53.0 | 594.1 |  |
| build | `build__vector__sq8_bench` | PASS | 37.1 | 36.8 | 504.8 |  |
| check | `unsafe_inventar` | PASS | 0.3 | 0.0 | 0.0 | 351 unsafe in 3 Crates (alle erhalten Miri/ASan): simd=326, sys=24, store=1 |
| check | `panic_flaeche` | PASS | 0.6 | 0.0 | 0.0 | 2533 unwrap/expect/panic!/todo in Nicht-Test-Code: store=1256, graph=587, engine=445, checkpoint=79, vector=79, types=68, mcp=10, text=7 |
| check | `fmt` | FAIL | 4.7 | 4.4 | 78.3 | rc=1 |
| check | `clippy` | FAIL | 4.3 | 6.5 | 607.5 | error: use of deprecated tuple variant `contextra_types::ContextraError::GraphRepairFailed`: Indexspezifische Fehler gehören in das Crate co |
| check | `check_tooling` | PASS | 0.2 | 0.0 | 0.0 | cargo-deny, cargo-audit vorhanden |
| check | `deny` | FAIL | 1.5 | 2.4 | 140.8 | error[unmaintained]: Bincode is unmaintained \| error[vulnerability]: Scalar Multiplication Arithmetic Bug in AVX-512 Backend \| error[unmaint |
| check | `audit` | FAIL | 1.7 | 0.9 | 90.1 | error: 1 vulnerability found! |
| check | `fsync_syscall_check` | PASS | 3.2 | 0.0 | 0.0 | 428 Sync-Syscalls, fsync/fdatasync-Median 5347.0 us (Wanduhrzeit, inklusive strace-Overhead) |
| stress | `stress__mvcc` | PASS | 203.5 | 385.5 | 812.0 | 129 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe |
| stress | `stress__store` | FAIL | 3600.1 | 7018.2 | 2302.1 | Build der Tests fehlgeschlagen: Timeout/unbekannt |
| stress | `stress__vector` | FAIL | 5.6 | 8.1 | 636.7 | Build der Tests fehlgeschlagen: error[E0308]: mismatched types \| error: could not compile `contextra-vector` (lib) due to 1 previous error \| |
| stress | `stress__simd` | PASS | 73.3 | 130.8 | 673.3 | 96 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe |
| stress | `stress__graph` | ABGEBROCHEN | 0.0 | 1963.3 | 1339.8671875 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__sys` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__db` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__engine` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__checkpoint` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__contextra` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__crypto` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__durable-fs` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__mcp` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__ports` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__rank` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__sync` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__testkit` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__text` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__types` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__bench__competitive_kv` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__checkpoint__checkpoint_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__crypto__crypto_benchmarks` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__crypto__deletion_proof_latency_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__durable-fs__fs_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__graph__binary_edge_regression` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__graph__csr_traversal_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__mvcc__mvcc_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__rank__rank_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__simd__simd_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__store__block_cache_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__store__lsm_commit_probe_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__store__lsm_concurrency_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__store__memtable_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__store__redb_comparative_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__store__sstable_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__store__wal_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__sys__sys_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__testkit__testkit_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__text__text_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__types__types_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__vector__acorn_vs_post_filter` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__vector__audit_benchmarks` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__vector__distance_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__vector__distance_nan_impact_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__vector__filtered_search_selectivity_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__vector__flush_threshold_amplification` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__vector__hnsw_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__vector__hnsw_delete_search_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__vector__overfetch_selectivity` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__vector__partial_rebuild_recall_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__vector__sq8_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| harness | `harness_build` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| harness | `harness_cli_probe` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| harness | `harness_synthetisch` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| harness | `harness_ann_synthetisch` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| harness | `harness_scale__10000` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| harness | `harness_scale__20000x768` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| harness | `harness_scale__100000` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `loom__crypto` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `loom__engine` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `loom__graph` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `loom__mvcc` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `loom__store` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `loom__sync` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `loom__testkit` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `loom__vector` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `nightly_tooling` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `miri__simd__sb` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `miri__simd__tb` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `san__asan__simd` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `miri__store__sb` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `miri__store__tb` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `miri__store__seeds__campaign_fuzzregress_memtable_concurrent` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `miri__store__seeds__group_commit_flush_race` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `miri__store__seeds__wal_hmac_rollback_race` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `san__asan__store` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `miri__sys__sb` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `miri__sys__tb` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `san__asan__sys` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `san__tsan__engine` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `san__tsan__graph` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `san__tsan__mvcc` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `san__tsan__store` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `san__tsan__vector` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz_tooling` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__crypto__deletion_proof_tamper` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__crypto__deletion_proof_verify_external_fuzz` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__crypto__wal_hmac_chain_verify_fuzz` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__db__rrf_fusion` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__graph__fuzz_graph_persist` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__mcp__fuzz_jsonrpc_parsing` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__mcp__fuzz_prompt_injection_guard` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__store__fuzz_compaction_interleave` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__store__fuzz_manifest_load` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__store__fuzz_memtable_concurrent` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__store__fuzz_recovery_arbitrary_state` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__store__fuzz_sstable_binary_search` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__store__fuzz_sstable_block_footer` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__store__fuzz_tenant_codec` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__store__fuzz_wal_replay` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__store__wal_mutation_chaos` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__store__wal_roundtrip` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__text__fuzz_bm25_tokenize` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__text__fuzz_tokenizer_smoke` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__vector__fuzz_hnsw_persistence` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__vector__hnsw_insert_search` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
