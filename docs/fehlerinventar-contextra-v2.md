# Contextra – Fehlerinventar v2 (offene Befunde, geprüft gegen HEAD `c385a95`)

**Grundlage:** Benchmark-Evidenz vom 28.11. bis 06.12.2026, die beiden hochgeladenen Alt-Dokumente (Audit-Befundliste HEAD `fbd159d`, Inventar v3 HEAD `420a6e1`) und der Quellcode am Klon-HEAD `c385a95`.

## 0. Vorbehalte und Korrekturen zu meiner ersten Fassung

1. **Statisch.** Ich habe Code gelesen und Evidenz ausgewertet. Ausgeführt habe ich nur `cargo fmt --all --check` (Exit 0). Ein Befund mit „behoben“ heißt hier: **im Code am HEAD behoben gelesen**, nicht per Testlauf bestätigt.
2. **Die Snapshots passen nicht zusammen.** Die Alt-Dokumente beziehen sich auf `fbd159d` und `420a6e1`, die Messläufe auf `492100b77`, der Klon ist ein Squash-Commit `c385a95`. Keiner dieser Stände ist im Klon prüfbar. Beide Alt-Dokumente liegen auch unter `docs/`.
3. **„Vollständiger Lauf am 2. November“:** In `evidence/` gibt es keinen Lauf vom 2.11. Der einzige vollständig durchgelaufene ist `bench-20261202T011303Z-b792f7f32` (02.12., 372 min, Arbeitsbaum dirty). Ich habe ihn als Referenz genommen. Der Lauf vom 28.11. (792 min) ist ebenfalls vollständig, aber älter.
4. **Meine IDs heißen jetzt `BX-xx`** (vorher `F-01…F-18`), damit sie nicht mit den `F-xx` des Audits kollidieren. Alt-Befunde zitiere ich als „Audit F-xx“ bzw. „Spez. P-xx/D-xx/…“.
5. **Korrektur zur Abbruchursache:** Meine Hypothese „harter Prozess-Tod“ ist mit Ihrer Angabe und der älteren Evidenz plausibler als OOM zu formulieren (Abschnitt 2).

## 1. Lauf-Historie

| Lauf | Commit | Dauer | Ausgang |
|---|---|---|---|
| 28.11. | `ff2c2a41c` | 792 min | vollständig; 8 FAIL, 1 TIMEOUT. `competitive_kv` TIMEOUT bei 10 800 s, **`harness_scale__100000` rc=-9 (SIGKILL) nach 5671 s**, Swap 12 292 MiB belegt |
| 01.12. | `868a64362` | 433 min | Strg-C; Gate „Swap in Benutzung“ blockiert bench/harness; 103 abgebrochen |
| 02.12. | `b792f7f32` | 372 min | **vollständig**; 31 FAIL, 1 TIMEOUT, 2 PARTIAL, 8 SKIPPED (siehe 3.2) |
| 05.12. morgens | `dbfc0e6d8` | 249 min | Strg-C; 4 FAIL, 11 UNGUELTIG (Quellstand während des Laufs geändert), 93 abgebrochen |
| 05.12. abends (A) | `492100b77` | 286 min | endet ohne Abbruchgrund nach `crypto_benchmarks`; 80 PENDING |
| 06.12. (B) | `492100b77` | 47 min | endet ohne Abbruchgrund nach `stress__store`; 104 PENDING |

**Seit dem 02.12. gibt es keinen einzigen Lauf, der die Deep-Stufe (Loom, Miri, ASan/TSan, Fuzz) erreicht hat.** Alle Befunde dort stammen vom 02.12.

## 2. Warum A und B stehen blieben (Rev.)

Belege für Speichermangel auf dem Host (nicht im Prozess selbst):

- **28.11.:** `harness_scale__100000` stirbt mit rc=-9 (SIGKILL von außen), obwohl der Schritt nur 1354 MB RSS hatte. Gleichzeitig waren 12 292 MiB Swap belegt. Das ist das klassische Bild eines OOM-Kills bei Speicherdruck durch andere Prozesse.
- **A (05.12.):** `competitive_kv` mit 85 226 Swap-Seiten und 1300 Major Faults bei nur 1,1 GB RSS. Auch hier belegt etwas anderes den Speicher.
- **B (06.12.):** Es gibt **keine Speicher-Telemetrie** für die Stress-Phase (`telemetry.csv` existiert nur für Bench-Schritte, und die Datei fehlt im Ordner B). Ein OOM ist nicht belegbar, aber nicht widerlegt.
- Beide Läufe haben **keinen Abbruchgrund** und `ABGEBROCHEN: 0`. Der SIGTERM-Handler des Harness (`contextra_bench_all.py:548–565`) lief also nicht, was zu SIGKILL/OOM, Strom-aus oder Suspend passt. Das spricht gegen Strg-C und gegen einen Harness-Fehler.

**Prüfen Sie auf dem Laptop** (der Beweis liegt im Kernel-Journal, nicht in der Evidenz):

```
journalctl -k -b -1 | grep -iE 'out of memory|oom-kill|killed process'
journalctl -b -1 -u systemd-oomd
last -x | head
```

Wenn für A „Rechner war aus“ galt, endete A ggf. durch Shutdown, nicht durch OOM. Das trennt das Journal sauber.

**Gegenmaßnahme (BX-15, BX-19):** Harness in einem Memory-begrenzten Scope starten, damit der OOM-Killer nur den Lauf trifft statt den Desktop, plus Heartbeat und Speichermessung in jedem Schritt (Abschnitt 4.3). Nach einem harten Tod ist `--resume <outdir>` (`contextra_bench_all.py:2844`) der naheliegende Weg; ob es nach SIGKILL sauber fortsetzt, habe ich nicht geprüft.

## 3. Prüfung der Alt-Befunde

### 3.1 Behoben (im Code am HEAD gelesen)

| Alt-ID | Befund | Beleg am HEAD |
|---|---|---|
| Audit F-04 | BM25-Fallback las mit `u64::MAX` | `wand.rs` liest mit gepinntem `seq` (`:346`); `u64::MAX` nur noch als `is_latest`-Marke (`:297`). **Rest:** Adapter `:674`, `:814` prüfen |
| Audit F-05 | `decode_compact(..).ok()` verschluckt Korruption | `wand.rs:346` nutzt `?` |
| Audit F-06 / Spez. P-07 | `take_while(b != b'0')` kappt Namespace mit `0` | Schleife weg; Suffix `tbs:0:` wird gezielt abgeschnitten (`wand.rs:304–312`, K-003) |
| Audit F-09 | `truncate(k*3)` vor Supersedes-Filter | Nur noch `truncate(k)` (`query.rs:589`); PROGRESS.log: Filter zieht seitenweise nach |
| Audit F-10 | `delete_document` verschluckt defekten Vorwärtsindex | Erst parsen mit `map_err(..)?`, dann löschen (`index_struct.rs:524–530`) |
| Audit F-11 (Teil) | Defektes Dokument ergibt `Ok(None)` | `crud/read.rs:46–58` gibt Fehler zurück; `get_links_at` ebenfalls. **Nicht geprüft:** `hydrate.rs` |
| Audit F-08 (Teil) | `get_links` las `u64::MAX` | `get_links_at(doc_id, seq)` (`links.rs:279–301`) |
| Audit F-13 | D-28/D-30 „✔ Code“ ohne Umsetzung | `contextra-db`, `volatile_vault.rs`, `homeostat.rs`, `pid_latency_controller.rs`, `multistep.rs` existieren nicht mehr |
| Audit F-21 (Teil) | `contextra-infer-onnx` nicht baubar | Crate entfernt (nur `contextra-infer-http` in `crates/`) |
| Audit F-03 (Teil) | `verify.sh --fault` ohne `legacy`/`test-hooks` | `verify.sh:345` nutzt `fault-injection,test-hooks,legacy-wal-key` für den Store |
| Spez. G-01 / V-02 | `fmt --check` rot | **ausgeführt:** Exit 0 |
| Spez. G-01 / V-01 | Clippy | `clippy` PASS für alle 23 Crates in A **und** B |
| Spez. B-01, B-03 | `diskann` und Build-Blocker | Code entfernt; `check` und Test-Builds PASS in A und B |
| Spez. P-09 / V-04 / N-02 | MCP-Stdio-Tests | Tests übergeben `--allow-write --provider` (`mcp_test.rs:959`), Selbst-Dev-Dependency mit `test-utils` (`Cargo.toml:42`); `stress__mcp` 167 Tests PASS, 0 flaky (A) |
| Spez. P-01 | Gleiche RRF-Drittel | `DEFAULT_RRF_WEIGHTS = (0.5, 0.325, 0.175)` (`saos.rs:162`) = 1,0/0,65/0,35 normiert. **Wirkung auf Recall nicht gemessen** (siehe BX-17) |
| Spez. P-14 | Bloom mit BLAKE3 | XXH3-128 ab Format 5 (laut Spez., Code nicht erneut gelesen) |
| Spez. P-04, G-02 | Fehlbefunde | bleiben gestrichen |
| 05.12. morgens | `chaos_power_cut` „Could not locate chaos_writer binary“ (7/7 rot) | In A und B 6/6 PASS |
| 05.12. morgens | `stress__mvcc` 1 rot | In A und B 141/141 PASS (der rote Test ist `#[ignore]`, siehe U-02) |
| 05.12. morgens | `stress__db` 29 rot | Crate entfernt |

### 3.2 Befunde vom 02.12., die seitdem **nicht erneut gemessen** wurden

Die Deep-Stufe lief nie wieder. „Behoben“ ist hier nicht belegbar, auch wenn PROGRESS.log Teile als erledigt führt.

| Schritt (02.12.) | Fehlerbild | Stand |
|---|---|---|
| `loom__engine`, `loom__store` | E0658 `arbitrary_self_types` auf `&Arc<SnapshotRegistry>` | **ungeprüft** |
| `loom__mvcc` | E0432 `AtomicWaker` im tokio-Build | PROGRESS.log (03.12.) meldet Loom mvcc 10/10 PASS, aber nicht im Harness bestätigt |
| `loom__vector` | E0308 im Lib-Build | ungeprüft (Vektor-Tests laufen in A/B grün, Loom nicht) |
| `loom__testkit` | „Attrappe“: `loom_erasure` testet keinen Produktionscode | ungeprüft |
| `loom__crypto`, `loom__graph` | keine Loom-Modelle (SKIPPED) | **offen**, Spez. B-06 |
| `miri__store__sb/tb`, `miri__sys__sb/tb` | Test-Abbruch (0 ok) | **ungeprüft** |
| `san__asan__store`, `san__tsan__store` | E0599 `legacy_integrity_key_for_test` | Spez. B-05: jetzt `cfg(any(test, feature = "test-hooks"))`; unter Sanitizer **ungeprüft** |
| `san__tsan__engine` | 244 ok, 1 Ziel fehlgeschlagen | ungeprüft |
| `san__tsan__graph` | TIMEOUT 20 min | ungeprüft |
| `fuzz__*` (7 Ziele) | Manifest nicht parsbar | Spez. M4: 7/7 parsen jetzt; **Fuzz-Lauf selbst nie ausgeführt** |
| `bench__types__types_bench` | keine Criterion-Daten | ungeprüft |
| `harness_build` | E0308 in `contextra-bench` (lib) | ungeprüft; in A/B wegen PENDING nie erreicht |
| `binary_edge_regression` | PARTIAL, 9 Benchmarks × 1 Lauf, >1800 s | ungeprüft |
| `competitive_kv` | PARTIAL/TIMEOUT in **vier Läufen** (28.11., 02.12., 05.12. abends; 05.12. Cap 5400 s) | **offen**, BX-10 |

## 4. Offene Befunde (konsolidiert)

Schwere: **P0** blockiert Gate/Durability-Aussage, **P1** Korrektheit/Verlässlichkeit, **P2** Hygiene. Quelle in Klammern.

### 4.1 Korrektheit, Durability, Concurrency

| ID | Sev | Befund | Beleg |
|---|---|---|---|
| **U-02** (Audit F-19) | **P0** | SSI-Register wird nicht begrenzt gehalten. Der Test `m7_full_register_does_not_reject_disjoint_transactions` ist am HEAD weiter `#[ignore = "rot bis WP-03 Phase C (M-7)"]` (`ssi.rs:1054`). Im Lauf vom 05.12. (`--ignored`) schlug er real fehl: `assert!(validator.tracked_commit_keys() <= 8)` (`ssi.rs:1068`). Das bestätigt die Hypothese: ein langlebiger Leser lässt das Register bis zur Grenze wachsen, danach lehnt M-7 Transaktionen fail-closed ab. | Evidenz 05.12. `flake_report.csv`; Code |
| **BX-03** | **P0** | `wal_truncate_ordering::proof_concurrent_flush_and_truncate_no_panic` ist in **drei** Läufen (05.12. morgens, A, B) in je 4 von 6–7 Läufen rot (`…:179 timed out or failed`). Kann ein echtes Lock-Order- oder Starvation-Problem im WAL sein. **Hypothese, vorrangig prüfen.** | alle drei `flake_report` |
| **BX-09** | **P0** | Kein Beleg für Loom, Miri, ASan, TSan und Fuzz seit 02.12.: weder für WAL, Recovery, MVCC noch für die 369 `unsafe` (simd 335, sys 18, arch-tests 15, store 1). Miri in CI nur für `contextra-sys`, nachts, ungepinnt (`ci.yml:104–108`); `simd` fehlt (Audit F-16, F-23). | Abschnitt 3.2 |
| **BX-20** | P1 | Wanduhr-Test `wal_recovery_runtime_stall` fiel im Morgenlauf einmal (`par#1`: Durchsatz < 50 % des Medians). In A/B grün. Bekannt lastempfindlich; nextest-Override `threads-required = "num-cpus"` existiert. | `flake_report` 05.12. |
| Audit F-12 | P1 (Hypothese) | `get_at_seq` filtert mit `last_committed_tx` (`read.rs:~86`), die getrackte Variante klemmt auf `last_applied_seq`. Ob ein committeter, noch nicht angewendeter Commit sichtbar wird, ist weiter ungeprüft. | Code |
| Audit F-15 | P1 | V4-WAL-Open lädt die **ganze Datei** in einen `Vec` (`wal/io.rs:70–77`); keine Segmentgrenze gefunden. Verletzt das RAM-Budget (P2) und ist ein **OOM-Kandidat** bei großen WALs (Store-Tests mit Truncation und Fuzz). | Code |
| Audit F-07 | P1 | Hydration weiter an drei Stellen **vor** der Fusion (`query.rs:367, 396, 502`), je Dokument ein `get_at_seq`-Await (`hydrate.rs:32, 82`); SPEC verlangt genau 1× nach RRF. `multi_get_at` existiert im Store (PROGRESS.log WP-R2), der Engine-Pfad nutzt es nicht. `KNOWLEDGE.md` K-004 verspricht 1× und zitiert einen toten Pfad (Audit F-24). | Code |
| Audit F-08 (Rest) | P1 | Tx-gebundene Lesezugriffe mit `u64::MAX` in `insert.rs:349,353`, `links.rs:40–149`, `delete.rs:52,56`, `relate.rs:38`. Eventuell gewollt („neuester Stand in der Tx“), aber ungeprüft gegen K-004. | Code |
| Audit F-30 (Rest) | P2 | `io_seam.rs:122–125`: `n == 0` wird jetzt als Fehler gemeldet, ein überzähliges `n > data.len()` beendet die Schleife über `unwrap_or_default()` weiter als Erfolg. | Code |
| Spez. D-06 | P1 | Kein `Zeroizing` in `contextra-store`/`contextra-sys` (nur crypto, mcp, contextra). | Code |
| Spez. D-08 | P1 | `HardlinkCloner` setzt `wal_tail_offset: None` (`hardlink_cloner.rs:271`); kein `sync_all`/`sync_dir`-Nachweis. | Code |
| Audit F-02 | P1 | Unter `cfg(windows)` liefert `sync_parent` immer `Err` (`durable.rs:168–177`, beruft sich auf überholtes D-10). Jeder HNSW-Save scheitert und vergiftet den `DurabilityState`. | Code |
| Audit F-14 | P2 | Collection-Namensregel steht doppelt im Engine-File (`collections.rs:93, 212`, je 64 Zeichen); Erasure und MCP haben andere Regeln. Kein gemeinsamer `CollectionName`-Typ. | Code |
| Audit F-18 | P2 | `bincode 1.3.3` als Persistenzformat in `text`, `types`, `graph` (+ graph/fuzz); Advisory-Ignore „befristet bis R1.3“ ohne Datum (`deny.toml:9`). | Code |
| Audit F-31 | P2 | Dreifach implementiertes Atomic-Write-Protokoll (vector, sys, Vfs-Port). | übernommen |

### 4.2 Performance und Retrieval

| ID | Sev | Befund | Beleg |
|---|---|---|---|
| Spez. P-02 / N-06 | **P0** | `rebuild_region` senkt den Recall unter den Stand ohne Rebuild (50 % gelöscht: 0,436 statt 0,510). PROGRESS.log (05.12.) führt `test_partial_rebuild_node_degree_no_isolation` weiter **rot**. Der zugehörige Benchmark `partial_rebuild_recall_bench` lief in keinem Lauf seit dem 02.12. | PROGRESS.log; Spez. M10 |
| Spez. P-03 / N-01 | P1 | Hyperkanten kopieren Maps bei jeder Mutation: `Arc::make_mut` auf drei Nicht-COW-Maps (`hyperedge.rs:161, 166, 174, 179`); 56 → 690 µs je Einfügung. | Code, Spez. M12 |
| Spez. P-13 | P2 | `changes_since` je Read (`ssi.rs:673`). | Code |
| Spez. P-12 | P2 | `AHashMap<String, …>` in RRF (`rrf.rs:53, 56`). | Code |
| Spez. P-16 | P2 | `tracker.write()` im Suchpfad (`core_search.rs:161`). | Code |
| BX-13 | P1 | Random-Read Contextra 189,8 ms vs. redb 118,1 ms je 100 k (1,6× langsamer, aus einem INVALID-Lauf). Der Schreibvergleich ist nicht gleichwertig: redb 1 Transaktion für 1 M Keys, Contextra 200 Commits à 5 000. | A `competitive_kv.json` |
| BX-17 | P2 | Dauerhaft ungemessen: Hybrid vs. bestes Einzelsignal, Recall in der Skalierungsleiter, Reranking (`TASKS.md:180`). Damit ist auch die Wirkung der neuen RRF-Gewichte unbelegt. | `summary.md` |

### 4.3 Tests, Harness und Messung

| ID | Sev | Befund | Beleg |
|---|---|---|---|
| **BX-01** | **P0** | `contextra ingest`/`search`/`delete` fehlen in der CLI (nur `gui`, `mcp`; `lib.rs:12–13, 46–53`). `E2E-0` und `E2E-3` deterministisch rot. Der Morgenlauf vom 05.12. hatte 4 von 5 rot, A 2 von 4. Widerspruch zu SPEC §10.4/F0.4 und `TASKS.md:82, 106`. | alle e2e-Läufe |
| **BX-02** | P0 | Release-Gate `TASKS.md:268` (0 FAIL/TIMEOUT/PARTIAL/SKIPPED/INVALID) in keinem Lauf erreicht. | alle `summary.md` |
| BX-04…08 | P1 | `stress__store` ist in **drei** Läufen FAIL mit je 9–10 flaky Tests (dieselben 9, B zusätzlich `test_shutdown_drop_does_not_block`). Das Muster ist stabil: `t1` grün, `par`/`t2n` rot. Fünf Wanduhr-Assertions (10 ms, 50 ms, 500 ms, 2 s) bei fsync-Median 4,6–5,3 ms und p99 bis 59 ms, fünf nextest-Timeouts (`slow-timeout` 60 s × 3). Details: `group_commit_zero_wait` P50 16,5–25,4 ms; `campaign_observer_blocking` 2,67–3,68 s statt < 2 s; `wal_observer` ≥ 50 ms; `observer_shutdown` 1,32 s statt < 500 ms. Für `campaign_observer` und `observer_shutdown` ist offen, ob der langsame Observer wirklich ausgeschlossen wird (**Hypothese**). | `flake_report` ×3 |
| BX-10/11 | P1 | `competitive_kv` kommt in vier Läufen nie zu Ende (10 800 s → 1800 s → 5400 s Cap, jeweils PARTIAL/TIMEOUT). Ursache: Mixed-Workload mit ≈ 50 000 synchronen Einzel-Commits je Iteration (278,8 s), Criterion ≥ 11 Iterationen × 2 Engines ≈ 100 min. Gemessen werden nur 5 von 8 Benchmarks; redb-Mixed, Scan und Recovery fehlen. Der Test misst im Kern die Platten-fsync-Latenz. | `competitive_kv.rs:253–330`, `MIXED_OP_COUNT=100_000` |
| BX-12 | P1 | Messqualität: `competitive_kv` INVALID (Swap 85 226 Seiten, 100,4 °C), `checkpoint`/`crypto` DEGRADED (104,1/98,9 °C). Cool-Target 75 °C wird weit überschritten; `--tune` ohne Wirkung. | A `telemetry.csv` |
| BX-14 | P1 | Widerspruch: Step-Detail meldet „0 Hang/Timeout/Crash“, obwohl 5 der 10 Flakes als TIMEOUT klassifiziert sind. | `summary.md` vs. `flake__stress__store.json` |
| **BX-15/19** | P1 | Kein Heartbeat, kein `final`-Marker, keine Speichermessung außerhalb der Bench-Schritte, keine Speichergrenze für den Lauf. Ein hart beendeter Lauf (OOM, Suspend) sieht aus wie „Lauf noch aktiv“. | `contextra_bench_all.py:2476–2480` |
| BX-21 | P1 | **INVALID führt nicht zu FAIL**: `crypto`/`checkpoint` stehen als PASS/DEGRADED, `competitive_kv` als PARTIAL/INVALID. `TASKS.md:111` verlangt „`INVALID ⇒ FAIL`, Einzellauf ⇒ FAIL“. Das Gesamt „PASS: 65“ in A enthält also nicht-belastbare Messungen (Spez. M-03/M-05 weiter offen). | A `summary.md`, `telemetry.csv` |
| BX-22 | P2 | Der Morgenlauf vom 05.12. wurde bei laufender Quelländerung gestartet: 11 Schritte UNGUELTIG, Ergebnisse nicht zuordenbar. Der Lauf sollte bei geändertem Arbeitsbaum nicht starten (`reproduzierbar: NEIN`). | `summary.md` 05.12. |
| BX-16 | P2 | `RLIMIT_MEMLOCK` hard = 8 MiB: `mlock(FailClosed)` in `sys_bench` scheitert voraussichtlich, wird nur als INFO geführt. | `env.txt` |
| Audit F-01 | P1 | CI nur `ubuntu-latest` (6 Jobs), keine macOS/Windows-Matrix, obwohl SPEC 3 Tier-1-Plattformen verlangt. | `ci.yml` |
| Audit F-03 (Rest) | P1 | `verify.sh` gibt auch ohne `--fault`/`--miri`/`--deny` `COMPLETE` aus (`:262, :366`), nur ein INFO-Hinweis (`:362`). | `verify.sh` |
| Audit F-17 | P1 | 16 `#[ignore]`-Tests ohne Gate (vorher 17); darunter der rote SSI-Test (U-02) und die `wal_spec_pending`-Tests. | Code |
| Audit F-22 | P2 | `[profile.bench] overflow-checks = false` (`Cargo.toml:177`), `release` hat `true`: Benchmarks messen ein anderes Binary. `release-dist` ungetestet. | Code |
| Audit F-20 | P2 | Arch-Test liest nur `crates/*` und `[dependencies]` (kein Treffer für `dev-`/`build-dependencies`/`benchmarks` in `tests/arch/src/lib.rs`). | Code |
| Audit F-26 | P2 | Test `test_wal_rotate_and_seal_readonly_guarantee` scheitert als root (kein `euid`-Guard gefunden). | Code |
| Audit F-27 | P2 | `test_compaction_stress_and_gc` erreicht das 180-s-Timeout; in A und B 4/6 Läufe rot (siehe BX-08). | Evidenz |
| Audit F-29 | P2 | `mutants-guarantees.toml` verweist auf nicht existierende `kv_shredding.rs`, `deletion_proof.rs`, `ed25519_proof.rs`, `audit_chain.rs` (jetzt auskommentiert, aber ohne Ersatz). | Code |
| Audit F-28 | P2 | `deny.toml`: Fristen (tokio-Wrapper 2027-04-30, bincode „R1.3“) werden von nichts erzwungen. | Code |
| Audit F-24 | P2 | `KNOWLEDGE.md` K-004 zitiert `engine/src/hybrid/hydrate.rs` (Verzeichnis fehlt); Gate 0 zählt nur Zeilen. | Code |
| Audit F-21 (Rest) | P2 | `contextra-infer-ollama` weiter erwähnt in `mcp/API.md`, `engine/API.md`, `types/API.md`. | Code |
| BX-18 | P2 | Evidenz enthält einen absoluten Nutzerpfad (`/home/freddy/…`). | `flake__stress__e2e.json` |

### 4.4 Nicht geprüft (Wissenslücken, keine Befunde)

Audit F-16 (Qualität der SAFETY-Kommentare), F-25, F-32; Spez. D-01…D-05, D-07, D-09, P-05, P-06, P-08, P-10, P-11, P-15, P-17, P-18, M-02, M-04, M-06, M-08, V-03, V-05…V-07. Für diese habe ich weder Code noch Lauf ausgewertet. Gründe: kein Messlauf erreicht sie, oder die Datei existiert im Klon nicht (z. B. `persistence/atomic.rs`, D-07).

## 5. Reihenfolge der Behebung (ein Arbeitspaket je Schritt)

1. **Journal prüfen** (Abschnitt 2), dann Lauf in einem Memory-Scope fahren (z. B. `systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0`) und parallele Tests begrenzen. Ohne das sind weitere Läufe Zufall.
2. **U-02 und BX-03:** die beiden echten Concurrency-Kandidaten klären (SSI-Register-Begrenzung, WAL-Flush/Truncate). Danach Loom und TSan für `store`/`mvcc`/`engine` nachholen (BX-09).
3. **P-02:** `rebuild_region` korrigieren, Test und Benchmark wieder laufen lassen.
4. **BX-04…08, BX-20:** Test-Schwellen aus der fsync-Probe ableiten, exklusive nextest-Gruppe, Timeout-Overrides; `campaign_observer`/`observer_shutdown` zuerst im Code klären.
5. **BX-10/11/13:** `competitive_kv` verkleinern (Mixed mit weniger Ops oder Batch-Commits), gleiche Transaktionsgranularität für redb.
6. **BX-14/15/19/21:** Timeout-Zähler, Heartbeat, Speicher-Telemetrie in allen Schritten, `INVALID ⇒ FAIL`.
7. **BX-01:** CLI `ingest`/`search`/`delete` (SPEC F0.4), größtes Paket.
8. **Rest** nach Tabelle 4.1 bis 4.3 (F-07 Hydration 1× nach Fusion, F-15 WAL-Open, F-01 CI-Matrix, D-08, D-06).
