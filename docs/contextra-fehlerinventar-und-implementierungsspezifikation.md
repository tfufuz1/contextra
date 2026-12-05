# Contextra: Fehlerinventar und Implementierungsspezifikation, Version 3

| Feld | Inhalt |
| --- | --- |
| **Stand** | 2026-12-05 (Revalidierung gegen den Quellcode und die Evidenz) |
| **Repo-Basis** | Klon von `https://github.com/tfufuz1/contextra`, HEAD `420a6e1` („Shell-Commit“, squashed Snapshot), Branch `main` |
| **Nicht im Klon** | Der in Version 2 genannte Commit `444fdb848` ist nicht vorhanden. `target/` und `benchmarks/results/` fehlen im Klon. Alle Aussagen zu diesen Quellen sind deshalb nicht verifiziert |
| **Prüfumgebung** | 1 vCPU, 3,9 GB RAM, Linux, rustc/cargo 1.89.0 (Pin), cargo-nextest 0.9.152. Kein Ollama, kein Miri/ASan/TSan/Loom-Lauf |
| **Ersetzt** | Version 2 (`contextra-fehlerinventar-und-implementierungsspezifikation.md`, Stand 2026-12-04, Abschnitt V) |
| **Normrahmen** | 1. `docs/SPEC.md` · 2. `docs/ENTSCHEIDUNGEN.md` · 3. `capabilities.toml` · 4. grüner Code am HEAD |

Legende für den Status: **behoben** (am Code und/oder an einem Lauf belegt) · **teilweise** · **offen** (am Code belegt) · **Fehlbefund** (Version 2 war falsch) · **nicht geprüft** (in Version 2 behauptet, am 05.12. nicht wiederholt) · **Ursache revidiert**.

---

## 0. Zusammenfassung

1. **Build ist grün.** `cargo check --workspace --all-targets --locked` läuft mit Exit 0 und 0 Warnungen durch (147 s). Die Build-Blocker B-01, B-03 und die Fuzz-Manifeste B-04 sind beseitigt; der `diskann`-Code und `contextra-ingest` existieren nicht mehr.
2. **Clippy ist grün.** `cargo clippy --workspace --all-targets --keep-going -- -D warnings` endet mit Exit 0 und 0 Warnungen (112 s, 22 Crates). Die in Version 2 genannten 488 Clippy-Fehler (G-01) bestehen in diesem Stand nicht mehr. Rot bleibt nur `cargo fmt --check`, mit einem Diff in `tests/arch/src/lib.rs:55`.
3. **Zwei Befunde aus Version 2 sind falsch.** Die Zahl von 2.532 Panic-Stellen (G-02) zählt Testcode mit; die Workspace-Lints setzen `unwrap_used`, `expect_used`, `panic` und `indexing_slicing` auf `deny`. P-04 („drei `expect()` im Produktionspfad von `cow.rs`“) ist falsch, die Stellen liegen in `#[cfg(test)]`-Blöcken.
4. **P-02 (Recall-Abfall bei `rebuild_region`) ist reproduziert.** Die Werte stimmen mit Version 2 überein. Ohne Rebuild liegt der Recall bei 30 % und 50 % Löschung höher als mit Rebuild. Der Rebuild-Pfad ist die Ursache.
5. **P-03 hat eine andere Ursache als in Version 2 beschrieben.** Kanteneinfügungen sind mit COW-Strukturen (`cow.rs`) nahezu linear. Hyperkanten schreiben dagegen in `Arc<HashMap>`-Felder mit `Arc::make_mut`; die Kosten pro Einfügung wachsen mit der Zahl der Hyperkanten (93 µs → 690 µs).
6. **V-04 (MCP-Stdio) ist widerlegt.** Die fehlende Umgebungsvariable ist nicht die Ursache. Die Tests benötigen das Feature `test-utils` und zwei bzw. drei Server-Argumente, die sie nicht übergeben. Ein Experiment in einem Klon bestätigt das: danach bestehen alle vier Tests, die Integrationssuite steht bei 56/56.
7. **Die Evidenz vom 04.12. (Commit `6dce125f4`) ist ungültig für Performance-Aussagen.** Alle fünf Micro-Läufe melden `PASS`, obwohl die Qualität `INVALID` ist (Swap-Thrashing mit 19.489 bis 137.242 Seiten, Temperatur 102 bis 104 °C). Das bestätigt M-03 und M-05.
8. **Das Blocker-Bild ist vollständiger als der Performance-Stand.** Die Fixes der Build- und Lint-Ebene sind im Code belegt. Für Store, Retrieval-Qualität, Graph-Skalierung und Durability fehlen belastbare Nachweise.

---

## 1. Methodik und Grenzen

- Alle Punkte mit Status **behoben**, **offen**, **teilweise** oder **Fehlbefund** wurden am 05.12. im Quellcode oder durch einen Lauf geprüft. Die Belege stehen in Abschnitt 3 bzw. 4.
- Punkte mit **nicht geprüft** stammen aus Version 2 und sind nicht wiederholt. Sie sind keine Aussage über den aktuellen Stand.
- Alle Messungen liefen auf 1 vCPU mit 3,9 GB RAM. Zeiten sind nur relativ zur Gegenprobe im selben Lauf sinnvoll. Absolute Werte sind nicht mit den Referenzhosts (`docs/SPEC.md` §8.3) vergleichbar.
- Einzelmessungen sind einmalig (keine Wiederholung, keine CV). Das ist ausdrücklich als Stichprobe gekennzeichnet.
- Zwei Messsonden (`examples/p03_*.rs`, `examples/p02_probe.rs`) und das Experiment in `mcp_test.rs` wurden nach der Messung wieder entfernt. Der Klon hat 0 geänderte Dateien.

---

## 2. Evidenz vom 04.12.2026 (Commit `6dce125f4`, Profil `laptop`, 8 CPUs, 9,7 GiB)

| Lauf | Schritte | Status / Qualität | Befund |
| --- | --- | --- | --- |
| `micro-20261204T193509Z` | `hnsw_delete_search` | PASS / INVALID | 109.763 Swap-Seiten, 103,0 °C |
| `micro-20261204T193831Z` | `hnsw_bench` | PASS / INVALID | 21.260 Swap-Seiten, 102,8 °C |
| `micro-20261204T194150Z` | `wal_bench` | PASS / INVALID | 20.755 Swap-Seiten, 102,5 °C |
| `micro-20261204T194709Z` | `text_bench` | PASS / INVALID | 19.489 Swap-Seiten, 102,2 °C |
| `micro-20261204T195039Z` | `rank_bench` | PASS / INVALID | 137.242 Swap-Seiten, 104,2 °C |
| `micro-20261204T200431Z` | – | Abbruch (`SignalAbort`), 0 Schritte | – |
| `scale-20261204-6dce125f4` | `harness_build` | PASS / CLEAN | 384,6 s, `--features external-benchmarks` |
| `scale-20261204-6dce125f4` | `harness_synthetisch` | PASS / DEGRADED | 100 Seiten Swap |
| `scale-20261204-6dce125f4` | `harness_ann_synthetisch` | PASS / INVALID | 1.188 Seiten Swap, 100,5 °C |

Die Recall-Werte im `harness_ann_synthetisch` (z. B. `max_recall_at_10=0.947`, `qps_at_recall_0_90=392.2`) stammen aus einem `INVALID`-Lauf und sind nicht belastbar. Sie dürfen nicht als Qualitätsnachweis zitiert werden.

Der Vergleich `micro-20261204T193509Z` gegen `bench-20261202T011303Z` meldet bei `HNSW_Delete_Search/search_k10/0pct_deleted` eine Regression von +33,4 %. Das Urteil ist aufgrund der `INVALID`-Qualität nicht belastbar.

---

## 3. Eigene Messungen vom 05.12.2026

| # | Prüfung | Befehl / Methode | Ergebnis |
| --- | --- | --- | --- |
| M1 | Workspace-Check | `cargo check --workspace --all-targets --locked` | Exit 0, 0 Warnungen, 0 Fehler, 147 s (nur Default-Features) |
| M2 | Clippy | `cargo clippy --workspace --all-targets --keep-going -- -D warnings` | Exit 0, 0 Warnungen, 112 s, 22 Crates |
| M3 | Format | `cargo fmt --all -- --check` | Exit 1, ein Diff: `tests/arch/src/lib.rs:55` (`ALLOWLIST` leer, rustfmt erwartet `&[]` in einer Zeile) |
| M4 | Fuzz-Manifeste | `cargo metadata --no-deps` in `crates/contextra-{crypto,mcp,text,vector,store,db,graph}/fuzz` | 7 von 7 parsen |
| M5 | nextest-Parser | `cargo nextest run` auf Demo-Crate mit einem Fehler und einem Timeout, Flags aus `contextra_bench_all.py` | `testparse.parse_nextest` liefert `FAILED` und `TIMEOUT` korrekt (4 Tests, 2 ok, 1 FAILED, 1 TIMEOUT) |
| M6 | libtest-Parser | `cargo test` auf Demo-Crate mit einem Fehler, `parse_tests` | Korrekt (3 ok, 1 FAILED) |
| M7 | Tool-Tests | `python3 -m unittest discover -s tools/tests` | 46 von 46 OK (Version 2 nannte 40) |
| M8 | Unit-Test | `cargo nextest run -p contextra-sync` | 3 von 3 PASS |
| M9 | RRF-Gewichte | Code-Lesung `engine/src/fusion.rs:16-23` | Ohne explizite Gewichte: `(1/3, 1/3, 1/3)` |
| M10 | Recall `partial_rebuild` | Messsonde, n=10.000, dim=128, Seeds 42/1337, 50 Queries, k=10, m=16, efC=100, efS=64, Cosinus auf normierten Vektoren, Ground Truth exakt (Brute Force) | siehe Tabelle unten |
| M11 | Kanteneinfügung Binär | Messsonde, Release, letzte 200 von E Einfügungen | siehe Tabelle unten |
| M12 | Hyperkanten-Einfügung | Messsonde, Release, letzte 200 von E Einfügungen, 2 Rollen pro Hyperkante | siehe Tabelle unten |
| M13 | MCP-Stdio | Integrationstest-Binary, zuerst ohne, dann mit `--features test-utils` und ergänzten Server-Argumenten | siehe Abschnitt 5, N-02 |

**M10, Recall@10 (Mittel über 50 Queries, einmal gemessen):**

| Gelöscht | Ohne Rebuild | Mit `rebuild_region` | Version 2 (mit Rebuild) |
| --- | --- | --- | --- |
| 0 % | 0,604 | 0,604 | 0,604 |
| 10 % | 0,600 | 0,588 | 0,588 |
| 30 % | 0,558 | 0,498 | 0,498 |
| 50 % | 0,510 | 0,436 | 0,436 |

**M11, Binärkanten, mittlere Kosten je Einfügung:**

| Knoten | Kanten | µs je Einfügung |
| --- | --- | --- |
| 1.000 | 3.000 | 2,0 |
| 5.000 | 15.000 | 2,8 |
| 20.000 | 60.000 | 3,4 |

Die Kosten wachsen bei 20-fachem Graphen nur um Faktor 1,7. Die Version-2-Zahlen (`binary_edge_insert` 6,62 ms → 236,0 ms) entsprechen 2,2 µs → 3,9 µs je Kante. Das ist nahezu linear. Die Einstufung als „O(E·(N+E))“ ist für Binärkanten nicht belegt.

**M12, Hyperkanten (2-är), mittlere Kosten je Einfügung:**

| Knoten | Kanten gesamt | µs je Einfügung (letzte 200) | Gesamtzeit |
| --- | --- | --- | --- |
| 1.000 | 1.000 | 56 | 36 ms |
| 1.000 | 3.000 | 93 | 200 ms |
| 5.000 | 3.000 | 134 | 247 ms |
| 5.000 | 15.000 | 690 | 5.622 ms |

Version 2 nennt für 5k/15k 7,73 s. Die Gesamtzeit liegt damit in derselben Größenordnung, die Abweichung entspricht den unterschiedlichen Hosts. Die Kosten pro Einfügung wachsen mit der Zahl der Hyperkanten und mit der Zahl der Knoten.

---

## 4. Statustabelle aller Befund-IDs

Die Spalte „Beleg“ nennt die Art der Prüfung: **Code** (Quellcode am 05.12. gelesen), **Lauf** (am 05.12. ausgeführt), **Evidenz** (04.12.-Artefakt), **Übernommen** (nur aus Version 2).

### 4.1 Build und Features (B)

| ID | Status | Beleg | Befund am 05.12. / Restarbeit |
| --- | --- | --- | --- |
| B-01 | behoben | Code, Lauf (M1) | Modul `diskann`, Feature `experimental-diskann` und Testdatei sind entfernt. Der Build läuft ohne Fehler |
| B-02 | behoben | Evidenz (`scale-20261204`) | `harness_build` PASS mit `--features external-benchmarks`. Die Harness-Messungen selbst sind `INVALID` (Swap) |
| B-03 | behoben | Code | `diskann_collection_fallback.rs` existiert nicht mehr |
| B-04 | behoben | Lauf (M4) | 7 von 7 Fuzz-Manifeste parsen. Der Fuzz-Build ist nicht gelaufen |
| B-05 | teilweise | Code | `legacy_integrity_key_for_test` ist jetzt `cfg(any(test, feature = "test-hooks"))` (`wal/hmac.rs:227`). Sanitizer-Lauf nicht geprüft |
| B-06 | nicht geprüft | Übernommen | Loom-Läufe nicht ausgeführt. Laut Version 2 fehlen Modelle für `crypto` und `graph` |
| B-07 | teilweise | Code | `docid_128_hnsw` hat `required-features`. `contextra-ingest` ist entfernt. `infer-ollama` und `infer-onnx` sind nicht in `members` |

### 4.2 Store, Durability, Concurrency (D)

| ID | Status | Beleg | Befund am 05.12. / Restarbeit |
| --- | --- | --- | --- |
| D-01 | teilweise | Code | Shard-Hash ist XXH3-64 über den ganzen Schlüssel (`memtable.rs:148`). Stress-Nachweis offen |
| D-02 | behoben | Code | `LeaderCancelGuard` nutzt blockierendes `lock()`. Der Test `test_group_commit_leader_holds_commit_mutex_during_disk_io_d26` ist konsistent |
| D-03 | teilweise | Code | `has_more_in_flight` ist jetzt `in_flight > guards_len` (`flusher.rs:439`). Die Pauschal-`true`-Bedingung entfällt. Poison-Drain nicht geprüft |
| D-04 | nicht geprüft | Übernommen | Größen-Assertion für `ContextraError` fehlt laut Version 2 |
| D-05 | nicht geprüft | Übernommen | `range_scan` nicht neu gemessen |
| D-06 | offen | Code | Kein `Zeroizing` in `contextra-store` und `contextra-sys` (Suche ohne Treffer). `MFW4` und `0o600` sind laut Version 2 vorhanden |
| D-07 | nicht geprüft | Code | `persistence/atomic.rs` existiert im Klon nicht. Der Befund ist am angegebenen Ort nicht prüfbar |
| D-08 | offen | Code | `wal_tail_offset: None` in `hardlink_cloner.rs:271`. Kein `sync_all`/`sync_dir`-Nachweis |
| D-09 | nicht geprüft | Übernommen | Miri nicht gelaufen |

### 4.3 RAG-Kern, Retrieval, Performance (P)

| ID | Status | Beleg | Befund am 05.12. / Restarbeit |
| --- | --- | --- | --- |
| P-01 | offen | Code (M9) | Ohne explizite Gewichte gleiche Drittel (`engine/src/fusion.rs:21`). Ungewichtetes RRF; Recall-Abfall aus Version 2 (Local-LLM, nicht reproduziert: kein Ollama) |
| P-02 | offen | Lauf (M10) | `rebuild_region` senkt den Recall unter den Stand ohne Rebuild (50 %: 0,436 gegenüber 0,510) |
| P-03 | offen (Mechanismus korrigiert) | Lauf (M11, M12) | Binärkanten nahezu linear. Hyperkanten: Kosten wachsen mit E und N (Abschnitt 5, N-01) |
| P-04 | **Fehlbefund** | Code | Die drei `expect()` in `cow.rs` (Zeilen 183, 191, 292) liegen in `#[cfg(test)]`-Blöcken |
| P-05 | nicht geprüft | Übernommen | Mmap-Tests nicht erneut ausgeführt |
| P-06 | offen | Code | `all_finite` als eigener Durchlauf (`simd/src/lib.rs:88`) |
| P-07 | offen | Code | `take_while(|&b| b != b'0')` in `text/src/wand.rs:303`. Kein Golden-Test geprüft |
| P-08 | teilweise | Code | `AUTO_EXTRACTION_REGISTRY` ist weiter `static` (`engine/…/auto_extraction.rs:136`). DB-Tests nicht gelaufen |
| P-09 | teilweise | Lauf, Code | Ursache belegt (N-02). Der Fix liegt nicht im Repo |
| P-10 | nicht geprüft | Übernommen | `invariant_coverage` nicht erneut ausgeführt |
| P-11 | nicht geprüft | Übernommen | `types_bench` nicht geprüft |
| P-12 | offen | Code | `rank/src/fusion/rrf.rs:53,56` nutzt `AHashMap<String, …>` |
| P-13 | offen | Code | `changes_since` je Read in `mvcc/src/ssi.rs:673` |
| P-14 | behoben | Code | Bloom-Format ≥ 5 nutzt XXH3-128 (`store/src/sstable/bloom.rs`). BLAKE3 nur für Altformate |
| P-15 | nicht geprüft | Übernommen | `spawn_blocking` laut Version 2 entfernt, `to_vec` bleibt |
| P-16 | offen | Code | `tracker.write()` im Suchpfad (`vector/src/hnsw/core_search.rs:161`) |
| P-17 | nicht geprüft | Übernommen | Sequenzielle `await`s in der Hybridsuche |
| P-18 | nicht geprüft | Übernommen | Checkpoint-Bench mit wachsendem Zustand |

### 4.4 Statische Gates und unsafe (G)

| ID | Status | Beleg | Befund am 05.12. / Restarbeit |
| --- | --- | --- | --- |
| G-01 | teilweise | Lauf (M2, M3) | Clippy grün (0 Warnungen, Exit 0). `fmt --check` rot wegen `tests/arch/src/lib.rs:55` |
| G-02 | **Fehlbefund** | Code | Zahl 2.532 zählt Testcode mit. Workspace-Lints setzen `unwrap_used`, `expect_used`, `panic`, `indexing_slicing` auf `deny` (`Cargo.toml:127-137`). Clippy-Gate grün. Eine verlässliche Zählung der Produktionsstellen bleibt zu erstellen |
| G-03 | teilweise | Code | Vorläufige Zählung von `unsafe` in `src/` ohne Tests: 346 (`simd` 329, `sys` 17). Version 2 nennt 369. Die Methode ist nicht validiert |
| G-04 | offen | Übernommen | Miri, ASan, TSan, Fuzz nicht ausgeführt |

### 4.5 Messung, Runner, Doku (M)

| ID | Status | Beleg | Befund am 05.12. / Restarbeit |
| --- | --- | --- | --- |
| M-01 | behoben (Code) | Lauf (M5, M6) | Die Parser `testparse.parse_nextest` und `parse_tests` liefern korrekte Ergebnisse, auch für Fehler und Timeouts. „0 Tests“ in der Evidenz vom 02.12. stammt von einer älteren Tool-Version. Ursache-Hypothese aus Zwischenstand verworfen |
| M-02 | nicht geprüft | Übernommen | `LSM_Concurrent_Commits` nicht neu gebencht |
| M-03 | offen | Code, Evidenz | Status hängt nur an Exit-Code und Schrittzahl (`tools/bench_micro.py`), nicht an `INVALID`. Bestätigt durch fünf Läufe vom 04.12. |
| M-04 | offen | Code | `bench_overnight.py` verweist auf `01_static/summary.md` … `04_stress/summary.md` (Zeilen 147–221), die nicht erzeugt werden |
| M-05 | offen | Evidenz | Alle Läufe vom 04.12. liefen mit Swap-Thrashing und Temperaturen über 88 °C |
| M-06 | nicht geprüft | Übernommen | Statische Fixture in `harness/synthetic/results.json` |
| M-07 | teilweise | Code | `contextra-ingest` und `diskann` entfernt. Weiterer Rückbau laut Version 2 offen (u. a. `db`-Shim, `graph`-Purger) |
| M-08 | offen | Code | `AGENTS.md:21` verweist auf `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md`, die Datei fehlt |

### 4.6 Zusätzliche Befunde (V)

| ID | Status | Beleg | Befund am 05.12. / Restarbeit |
| --- | --- | --- | --- |
| V-01 | behoben | Lauf (M2) | Clippy grün im Snapshot |
| V-02 | offen | Lauf (M3) | Format-Diff verlagert auf `tests/arch/src/lib.rs:55` |
| V-03 | nicht geprüft | Übernommen | `contextra-db` Stress-Läufe nicht wiederholt |
| V-04 | **Ursache revidiert** | Lauf (M13) | Siehe Abschnitt 5, N-02 |
| V-05 | nicht geprüft | Übernommen | `erasure_model::system_matches_model` |
| V-06 | nicht geprüft | Übernommen | Loom-Build der Engine |
| V-07 | nicht geprüft | Übernommen | Timeouts in `graph`/`vector`, nur unter Last belegt |
| V-08 | offen | Code | Verweis in `AGENTS.md:21` auf fehlende Datei (siehe M-08) |

---

## 5. Neue und korrigierte Befunde

### N-01: Hyperkanten-Einfügung kopiert Maps bei jeder Mutation (P-03, korrigiert)

Version 2 führt P-03 auf den Drop-Klon von `GraphInner` zurück. Dieser Klon ist mit den COW-Strukturen (WP-13, `csr/inner/cow.rs`) inzwischen günstig. Die verbleibende Ursache liegt im Hyperkanten-Pfad:

- `insert_hyperedge_direct` (`csr/graph_write/hyperedge.rs:156ff`) ruft `Arc::make_mut` auf `doc_to_hyperedges`, `hyperedge_index` und `child_to_parents` auf. Das sind `Arc<AHashMap<…>>`, keine COW-Strukturen. Die COW-Typen decken nur `id_map`, `reverse_map`, `entities`, `out_weight_sums` und `pending_edges` ab.
- Nach einer Veröffentlichung hält der veröffentlichte Snapshot einen zweiten Arc-Verweis auf diese Maps. Der nächste `make_mut` kopiert die gesamte Map. Die Kosten wachsen damit mit der Größe der Maps, also mit E und N.
- Die Messung M12 passt zu dieser Erklärung, ein Profiling fehlt noch. Die Binärkanten verwenden `pending_edges` (COW) und bleiben deshalb nahezu konstant (M11).

**Abnahme:** Kosten je Hyperkanten-Einfügung bleiben innerhalb eines Faktors 2, wenn E von 3.000 auf 15.000 und N von 1.000 auf 5.000 wächst. Nachweis per Criterion mit Gegenprobe.

### N-02: MCP-Stdio-Tests scheitern aus Konfigurationsgründen (V-04, revidiert)

Der Befund „fehlende Umgebungsvariable `CONTEXTRA_EMBEDDING_PROVIDER`“ ist widerlegt. Am 05.12. wurden folgende Ursachen belegt:

1. **Feature fehlt.** Der Provider `mock` ist nur unter `cfg(any(test, feature = "test-utils"))` einkompiliert (`contextra-mcp/src/config.rs:21`). Das Binary `contextra-mcp-server`, das die Integrationstests starten, wird ohne dieses Feature gebaut. Die Meldung lautet: `CapabilityUnsupported … Feature 'mock' erforderlich`.
2. **Server-Argumente fehlen.** `test_max_rpc_bytes_overflow_and_line_draining_stdio` und `test_slowloris_stdio_attack_simulation` übergeben kein `--provider mock`. Der Server beendet sich beim Start mit `InvalidInput` („Kein Embedding-Provider konfiguriert“), daher „Broken pipe“. `test_stdio_transport_stability` übergibt weder `--provider mock` noch `--allow-write`. Der Server lehnt `contextra_insert` mit `Sandbox: DB-Schreibzugriff gesperrt` ab; das ist der bewusste Read-only-Default (R-01).
3. **`test_e2e_stdio_demo_flow` ist korrekt konfiguriert** (`--allow-write --provider mock`) und besteht mit `test-utils`.

**Experiment:** Mit ergänzten Argumenten (`--provider mock` in den drei Tests, `--allow-write` zusätzlich im Stabilitätstest) und `--features test-utils` bestehen alle vier Tests. Die Integrationssuite steht bei 56/56 (vorher 53 bestanden, 3 fehlgeschlagen). Ohne `test-utils` scheitern die Tests weiter. Die Testdatei wurde anschließend zurückgesetzt.

**Offen:** Ob die Benchmark-Pipeline (`contextra_bench_all.py`) `test-utils` aktiviert, ist nicht geklärt. In `.github/`, `scripts/`, `.config/` und `tools/` taucht das Feature nicht auf. Der Fix gehört in die Test-Konfiguration (Feature in der Testdefinition oder im Aufruf) und in die Testargumente.

### N-03: Panic-Zählung in Version 2 (G-02, Fehlbefund)

Die Zahlen aus Version 2 (2.532 gesamt, `store` 1.256, `graph` 587 …) zählen Testcode mit. Der Nachweis:

- Die Workspace-Lints setzen `unwrap_used`, `expect_used`, `panic` und `indexing_slicing` auf `deny` (`Cargo.toml:127-137`).
- Der Clippy-Lauf mit `--all-targets -D warnings` ist grün (M2). Produktionscode mit `unwrap`, `expect`, `panic!` oder Indexierung würde ohne ausdrückliche Ausnahme dort scheitern.
- Eine Stichprobe von zwölf Treffern lag vollständig in Testmodulen (`mod tests`, `#[cfg(test)]`, `#[cfg(all(test, not(contextra_loom)))]`).

Die Zählung in diesem Dokument ist nicht gültig, weil meine eigenen Skripte mehrfach fehlerhaft waren. Eine verlässliche Zählung ist als eigene Aufgabe zu erstellen (Abschnitt 6, Punkt 9).

### N-04: P-04 ist ein Fehlbefund

Die drei `expect()` in `csr/inner/cow.rs` stehen in `#[cfg(test)]`-Blöcken (Zeilen 177–183, 187–191, 285–292). Clippy meldet sie nur, weil `--all-targets` Testcode einschließt. Der Befund ist aus dem Produktionsbestand zu streichen.

### N-05: P-16 beschreibt den aktuellen Benchmark nicht mehr

Version 2 nennt für P-16 eine Recall-Messung mit „unnormiertem DotProduct“. Der aktuelle Benchmark `partial_rebuild_recall_bench.rs` nutzt `DistanceMetric::Cosine` auf normierten Vektoren, die Ground Truth `1 − dot` ist dazu äquivalent. Die Metrik-Inkonsistenz existiert im aktuellen Stand nicht. Der Schreibzugriff-Lock (P-16, `tracker.write()`) bleibt offen.

### N-06: P-02 mit Gegenprobe

Ohne `rebuild_region` liegt der Recall bei 30 % und 50 % Löschung über dem Wert mit Rebuild (M10). Der Rebuild verschlechtert den Recall also um rund 0,07 bei 50 % Löschung. Die Ursache liegt im Rebuild-Algorithmus (`hnsw/core_rebuild.rs`), nicht im Löschen allein. Dies ist der eigentliche Befund für F-02.

### N-07: Evidenz vom 04.12. ist für Performance-Aussagen ungültig

Alle Micro-Läufe vom 04.12. und der Scale-Lauf sind `INVALID`, zum Teil mit fast 140.000 Swap-Seiten und über 100 °C. Diese Ergebnisse dürfen nicht als Regressions- oder Schwellen-Nachweise verwendet werden. Die Regressionsurteile in `vergleich.md` sind damit gegenstandslos.

---

## 6. Priorisierte Restarbeiten

| Prio | Maßnahme | IDs | Nachweis |
| --- | --- | --- | --- |
| P0 | `cargo fmt` in `tests/arch/src/lib.rs` herstellen | G-01, V-02 | `cargo fmt --all --check` Exit 0 |
| P0 | MCP-Testkonfiguration: Feature `test-utils` und `--provider mock` / `--allow-write` in den Tests (N-02) | P-09, V-04 | `integration` 56/56 |
| P0 | Hyperkanten-Maps auf COW oder Delta umstellen (N-01) | P-03 | Faktor-2-Kriterium aus N-01 |
| P0 | `rebuild_region` so korrigieren, dass Recall ≥ Stand ohne Rebuild (N-06) | P-02 | Messsonde M10 mit `--rebuild` ≥ ohne Rebuild |
| P0 | Benchmark-Status: `INVALID` führt zu `FAIL` (`bench_micro.py`) | M-03, M-05 | Lauf mit Swap > 0 wird `FAIL` |
| P1 | Fusionsgewichte `w_vec=1.0, w_text=0.65, w_graph=0.35` als Default; RRF-Gegenprobe auf Testkorpus | P-01 | ≥ 60 Queries, siehe Version 2 Abschnitt 4 |
| P1 | Suchpfad ohne Schreib-Lock (`TraversalTracker`) | P-16 | Code-Review, Loom-Modell |
| P1 | Produktionszählung (unwrap/expect/panic, unsafe) mit validiertem Skript | G-02, G-03 | Skript mit Testdatei-Erkennung und Gegenprobe |
| P1 | D-08 Hardlink-Cloner: `sync_all`, `sync_dir`, `wal_tail_offset` | D-08 | Crash-Test Checkpoint |
| P1 | `bench_overnight.py`: Verweise auf nicht erzeugte Teilberichte korrigieren | M-04 | Lauf ohne fehlende Verweise |
| P2 | `AGENTS.md:21` Verweis korrigieren | M-08, V-08 | `grep` ohne Treffer |
| P2 | Restliche Befunde, die in Abschnitt 4 als „nicht geprüft“ stehen, am Zielhost nachmessen | diverse | Lauf auf Referenzhost, `INVALID` = 0 |

---

## 7. Abnahme (aktualisiert)

Der Stabilisierungszyklus gilt erst als abgeschlossen, wenn alle folgenden Punkte auf einem sauberen, reproduzierbaren Commit gleichzeitig erfüllt sind:

1. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo check --workspace --all-targets --locked` liefern Exit 0. Stand 05.12.: Clippy und Check erfüllt, fmt nicht.
2. `cargo test --workspace --locked` mit den dokumentierten Features (inklusive `test-utils` für `contextra-mcp`) ist grün. Stand 05.12.: nur `contextra-mcp` integration geprüft.
3. Performance-Gates aus `docs/SPEC.md` §8.3 auf dem Referenzhost, mit `INVALID = 0`. Stand 05.12.: nicht erfüllt, alle Läufe vom 04.12. sind ungültig.
4. Retrieval-Qualität: Hybrid-RRF mit Standardgewichten schlägt den besten Einzelretriever bei R@1, R@5 und MRR. Stand 05.12.: nicht geprüft.
5. Alle Befunde mit Status **offen** oder **teilweise** haben einen Nachweis, der in diesem Dokument zitiert ist.

---

## 8. Reproduktion

Die Messsonden wurden nach der Messung entfernt. Ihr Kern ist im Abschnitt 3 beschrieben und lässt sich wie folgt nachbauen:

- **M10:** Ein Example in `crates/contextra-vector`, Feature `partial-index-rebuild`, Ground Truth über `1 − dot` auf normierten Vektoren, `idx.rebuild_region(ts)` vor der Suche. Bauen mit `cargo build --release --features partial-index-rebuild --example <name>`.
- **M11/M12:** Ein Example in `crates/contextra-graph`, Einfügungen mit `insert_edge_direct` bzw. `insert_hyperedge_direct`, Zeitmessung nur für die letzten 200 Einfügungen.
- **M13:** `cargo test -p contextra-mcp --features test-utils --test integration` mit den Argumenten aus N-02.
