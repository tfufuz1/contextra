# Contextra Audit und Messung

- Commit: `f2bafcb88` (2026-12-07 03:55:41 +0100), Branch `main`, hinter origin: 0, ungespeicherte Aenderungen: True
- Start: 2026-12-07T02:58:03+00:00  Dauer: 1.0 min  Profil: `standard`
- Toolchain-Pin: `1.89.0`; Preflight: **PASS** (cargo 1.89.0 (c24e10642 2025-06-23) | Pin 1.89.0)
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | MemTotal:       10120436 kB
- Nutzer: freddy

## Gesamt

- **FAIL**: 2
- **INFO**: 8
- **PASS**: 5
- **ABGEBROCHEN**: 143

Hinweis: Bei `befund_*`-Schritten bedeutet FAIL, dass der Befund **vorliegt**. `INFO` ist eine Messung oder ein Hinweis ohne Urteil.

## Rote und uebersprungene Schritte

| Schritt | Status | Sek | Detail | Log |
|---|---|---:|---|---|
| `befund_repo_huelle` | FAIL | 0.0 | 1 Befunde | `logs/004_befund_repo_huelle.log` |
| `befund_cfg_features_undefiniert` | FAIL | 0.2 | 1 Crates mit undefinierten Features | `logs/005_befund_cfg_features_undefiniert.log` |

## Messung

- Profil `standard`, Wiederholungen je Criterion-Bench: 3, Criterion-Argumente: `(Standard)`
- native CPU-Optimierung: False; Overflow-Checks aus: False; zusaetzliche Umgebung: -

### Ressourcenverbrauch je Schritt (Top 12 nach CPU-Zeit)

| Schritt | Wand s | CPU user s | CPU sys s | Spitzen-RSS MiB | Last vorher/nachher |
|---|---:|---:|---:|---:|---:|
| `fmt_check` | 3.1 | 2.9 | 0.1 | 77.0 | 0.42/0.42 |
| `toolchain_versionen` | 0.4 | 0.2 | 0.2 | 31.5 | 0.31/0.37 |
| `cargo_fetch` | 0.6 | 0.3 | 0.1 | 113.8 | 0.37/0.37 |
| `cargo_tree_duplicates` | 0.3 | 0.2 | 0.1 | 90.4 | 0.37/0.37 |

## unsafe-Inventar gegen capabilities.toml

- `contextra-arch-tests`: 0 Zeilen, island=False, nicht in capabilities.toml
- `contextra-simd`: 335 Zeilen, island=True, ok
- `contextra-sys`: 18 Zeilen, island=True, ok

## Reife-Behauptung vs. Beleg (capabilities.toml gegen diesen Lauf)

| Crate | behauptet | Tests | Clippy | Urteil |
|---|---|---|---|---|
| `contextra` | stable | ABGEBROCHEN | ABGEBROCHEN | **Behauptung ohne Beleg** |
| `contextra-bench` | stable | ABGEBROCHEN | ABGEBROCHEN | **Behauptung ohne Beleg** |
| `contextra-checkpoint` | stable | ABGEBROCHEN | ABGEBROCHEN | **Behauptung ohne Beleg** |
| `contextra-cli` | alpha | ABGEBROCHEN | ABGEBROCHEN | - |
| `contextra-crypto` | beta | ABGEBROCHEN | ABGEBROCHEN | **Behauptung ohne Beleg** |
| `contextra-e2e` | alpha | ABGEBROCHEN | ABGEBROCHEN | - |
| `contextra-engine` | beta | ABGEBROCHEN | ABGEBROCHEN | **Behauptung ohne Beleg** |
| `contextra-graph` | stable | ABGEBROCHEN | ABGEBROCHEN | **Behauptung ohne Beleg** |
| `contextra-gui` | alpha | ABGEBROCHEN | ABGEBROCHEN | - |
| `contextra-infer-http` | alpha | ABGEBROCHEN | ABGEBROCHEN | - |
| `contextra-mcp` | beta | ABGEBROCHEN | ABGEBROCHEN | **Behauptung ohne Beleg** |
| `contextra-ports` | stable | ABGEBROCHEN | ABGEBROCHEN | **Behauptung ohne Beleg** |
| `contextra-rank` | stable | ABGEBROCHEN | ABGEBROCHEN | **Behauptung ohne Beleg** |
| `contextra-simd` | beta | ABGEBROCHEN | ABGEBROCHEN | **Behauptung ohne Beleg** |
| `contextra-store` | beta | ABGEBROCHEN | ABGEBROCHEN | **Behauptung ohne Beleg** |
| `contextra-sync` | beta | ABGEBROCHEN | ABGEBROCHEN | **Behauptung ohne Beleg** |
| `contextra-sys` | stable | ABGEBROCHEN | ABGEBROCHEN | **Behauptung ohne Beleg** |
| `contextra-testkit` | stable | ABGEBROCHEN | ABGEBROCHEN | **Behauptung ohne Beleg** |
| `contextra-text` | beta | ABGEBROCHEN | ABGEBROCHEN | **Behauptung ohne Beleg** |
| `contextra-types` | stable | ABGEBROCHEN | ABGEBROCHEN | **Behauptung ohne Beleg** |
| `contextra-vector` | beta | ABGEBROCHEN | ABGEBROCHEN | **Behauptung ohne Beleg** |

## Alle Schritte

| Gruppe | Schritt | Status | Sek | CPU s | RSS MiB | Detail |
|---|---|---|---:|---:|---:|---|
| 0-basis | `toolchain_preflight` | PASS | 0.0 | 0.0 | 0.0 | cargo 1.89.0 (c24e10642 2025-06-23) \| Pin 1.89.0 |
| 0-basis | `toolchain_versionen` | INFO | 0.4 | 0.4 | 31.5 |  |
| 0-basis | `cargo_fetch` | PASS | 0.6 | 0.4 | 113.8 |  |
| 0-basis | `cargo_tree_duplicates` | INFO | 0.3 | 0.3 | 90.4 |  |
| 1-befunde | `befund_repo_huelle` | FAIL | 0.0 | 0.0 | 0.0 | 1 Befunde |
| 1-befunde | `befund_cfg_features_undefiniert` | FAIL | 0.2 | 0.0 | 0.0 | 1 Crates mit undefinierten Features |
| 1-befunde | `befund_default_members` | INFO | 0.0 | 0.0 | 0.0 | members=22 default-members=19; nicht in default-members: ['contextra-bench', 'contextra-e2e', 'contextra-infer-http'] |
| 1-befunde | `befund_maturity_claims` | INFO | 0.0 | 0.0 | 0.0 | stable=9 beta=8 Eintraege ohne Crate=0 |
| 1-befunde | `befund_zufall_zeit` | INFO | 0.6 | 0.0 | 0.0 | 8 Crates mit Zufalls-/Zeitquellen (inkl. Test-Module) |
| 1-befunde | `befund_bench_inventar` | INFO | 0.0 | 0.0 | 0.0 | 31 Bench-Ziele, 18 Fuzz-Ziele, 0 fehlende Dateien, 0 fehlende Criterion-Harnesses |
| 1-befunde | `befund_daten_verdrahtung` | PASS | 4.4 | 0.0 | 0.0 | alle Datensaetze referenziert |
| 1-befunde | `befund_profil` | INFO | 0.0 | 0.0 | 0.0 | overflow-checks=true im Release/Bench: Benchmarks messen mit Ueberlaufpruefung (Option --no-overflow-checks vergleicht) |
| 1-befunde | `inventar_loc` | INFO | 0.2 | 0.0 | 0.0 | src=134269 Zeilen in 530 Dateien; test/bench/fuzz=76363 Zeilen in 503 Dateien; 2 Crates mit Datei > 1500 Zeilen |
| 1-befunde | `unsafe_inventar` | PASS | 0.2 | 0.0 | 0.0 | keine Verstoesse |
| 2-statisch | `fmt_check` | PASS | 3.1 | 3.0 | 77.0 |  |
| 2-statisch | `check_alle_targets` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 2-statisch | `check_no_default_features` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 2-statisch | `doc` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 2-statisch | `clippy__contextra` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 2-statisch | `clippy__contextra-arch-tests` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 2-statisch | `clippy__contextra-bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 2-statisch | `clippy__contextra-checkpoint` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 2-statisch | `clippy__contextra-cli` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 2-statisch | `clippy__contextra-crypto` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 2-statisch | `clippy__contextra-e2e` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 2-statisch | `clippy__contextra-engine` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 2-statisch | `clippy__contextra-graph` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 2-statisch | `clippy__contextra-gui` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 2-statisch | `clippy__contextra-infer-http` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 2-statisch | `clippy__contextra-mcp` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 2-statisch | `clippy__contextra-ports` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 2-statisch | `clippy__contextra-rank` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 2-statisch | `clippy__contextra-simd` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 2-statisch | `clippy__contextra-store` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 2-statisch | `clippy__contextra-sync` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 2-statisch | `clippy__contextra-sys` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 2-statisch | `clippy__contextra-testkit` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 2-statisch | `clippy__contextra-text` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 2-statisch | `clippy__contextra-types` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 2-statisch | `clippy__contextra-vector` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 2-statisch | `deny` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 2-statisch | `audit` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 2-statisch | `panic_flaeche_lib` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test__contextra` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test_doc__contextra` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test__contextra-arch-tests` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test_doc__contextra-arch-tests` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test__contextra-bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test_doc__contextra-bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test__contextra-checkpoint` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test_doc__contextra-checkpoint` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test__contextra-cli` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test_doc__contextra-cli` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test__contextra-crypto` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test_doc__contextra-crypto` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test__contextra-e2e` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test_doc__contextra-e2e` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test__contextra-engine` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test_doc__contextra-engine` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test__contextra-graph` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test_doc__contextra-graph` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test__contextra-gui` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test_doc__contextra-gui` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test__contextra-infer-http` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test_doc__contextra-infer-http` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test__contextra-mcp` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test_doc__contextra-mcp` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test__contextra-ports` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test_doc__contextra-ports` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test__contextra-rank` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test_doc__contextra-rank` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test__contextra-simd` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test_doc__contextra-simd` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test__contextra-store` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test_doc__contextra-store` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test__contextra-sync` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test_doc__contextra-sync` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test__contextra-sys` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test_doc__contextra-sys` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test__contextra-testkit` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test_doc__contextra-testkit` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test__contextra-text` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test_doc__contextra-text` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test__contextra-types` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test_doc__contextra-types` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test__contextra-vector` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 3-tests | `test_doc__contextra-vector` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `messhygiene` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench_build` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-bench__competitive_kv` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-checkpoint__checkpoint_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-crypto__crypto_benchmarks` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-graph__csr_traversal_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-graph__binary_edge_regression` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-graph__hyperedge_insert_scaling` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-infer-http__ollama_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-rank__rank_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-simd__simd_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-store__sstable_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-store__memtable_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-store__wal_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-store__lsm_concurrency_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-store__lsm_commit_probe_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-store__block_cache_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-store__redb_comparative_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-store__txn_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-sys__sys_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-testkit__testkit_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-text__text_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-types__types_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-vector__distance_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-vector__sq8_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-vector__hnsw_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-vector__hnsw_delete_search_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-vector__audit_benchmarks` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-vector__partial_rebuild_recall_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-vector__distance_nan_impact_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-vector__acorn_vs_post_filter` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-vector__overfetch_selectivity` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `bench__contextra-vector__contention_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `harness_build` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `harness_synthetic_genauigkeit` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `harness_ann_ci_gate` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `harness_ann__10000x128` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `harness_ann__100000x128` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `harness_dataset__de_mini` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 4-messung | `harness_scale__100000` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `fuzz__crypto__wal_hmac_chain_verify_fuzz` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `fuzz__graph__fuzz_graph_persist` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `fuzz__mcp__fuzz_jsonrpc_parsing` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `fuzz__mcp__fuzz_prompt_injection_guard` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `fuzz__store__fuzz_compaction_interleave` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `fuzz__store__fuzz_manifest_load` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `fuzz__store__fuzz_memtable_concurrent` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `fuzz__store__fuzz_recovery_arbitrary_state` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `fuzz__store__fuzz_sstable_binary_search` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `fuzz__store__fuzz_sstable_block_footer` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `fuzz__store__fuzz_tenant_codec` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `fuzz__store__fuzz_wal_replay` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `fuzz__store__wal_mutation_chaos` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `fuzz__store__wal_roundtrip` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `fuzz__text__fuzz_bm25_tokenize` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `fuzz__text__fuzz_tokenizer_smoke` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `fuzz__vector__fuzz_hnsw_persistence` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `fuzz__vector__hnsw_insert_search` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `mutation` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `loom__crypto` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `loom__engine` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `loom__store` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `loom__sync` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `loom__testkit` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `loom__vector` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `miri__simd` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `asan__simd` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `miri__sys` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `asan__sys` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `test_release_workspace` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
| 5-tief | `coverage` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
