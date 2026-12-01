# Contextra — Analyse der Benchmark- und Belastungstest-Evidenz

> **Entscheidungsregister (Rev. 3).** Offene Fachfragen dieses Dokuments sind in [`ENTSCHEIDUNGEN.md`](ENTSCHEIDUNGEN.md) entschieden (Verweise `D-xx`). Wo dieses Dokument noch „offen“ sagt, ist nur die *Ausführung* gemeint. Rev. 4: Die Datei existiert im Repository weder am Benchmark-Commit noch auf HEAD (K12).

| | |
|---|---|
| **Gegenstand** | `evidence/audit-20261128T031011Z-ff2c2a41c/` und `evidence/bench-20261128T032417Z-ff2c2a41c/` |
| **Gemessener Stand** | Commit `ff2c2a41c` (2026-11-28 02:34 +0100), `main`, **Arbeitsbaum dirty** |
| **Messhost** | AMD Ryzen 5 3500U (4C/8T, Zen+, Mobil), 9,65 GiB RAM, Linux 7.3.3 (Liquorix), rustc 1.89.0 |
| **Profil** | `standard` (Criterion: 1 s Warm-up, 3 s Messzeit, 50 Samples, 3 Wiederholungen) |
| **Autor der Analyse** | Principal-Rust-Engineering-Review (Systemprogrammierung, Durability, Concurrency, RAG-Speicherkern) |
| **Methode** | Statische Auswertung der abgelegten Evidenz plus Lesen der betroffenen Quelltexte. **Es wurde nichts neu ausgeführt.** Rev. 4: nachträglich gegen die Logs (`logs/`, 79 Dateien) und den Quelltext am Benchmark-Commit `ff2c2a41c` geprüft, siehe Abschnitt 0a. |

Kennzeichnung der Aussagen: **[B]** = Befund, direkt aus Evidenz oder Quelltext belegt. **[H]** = Hypothese, plausibel, aber noch nicht bewiesen; jeweils mit Prüfschritt.

---

## 0a. Korrekturen Rev. 4 (nach Auswertung der Logs)

Die Erstfassung entstand ohne Logs. Die Prüfung der Logs und des Quelltexts am Benchmark-Commit `ff2c2a41c` führt zu folgenden Korrekturen. Alle übrigen Aussagen der Erstfassung wurden gegengeprüft und bestätigt, soweit nicht anders vermerkt.

| # | Erstfassung | Korrektur | Beleg |
|---|---|---|---|
| K1 | Laufdauer 639 min | **792 min** (791,9). Der Anteil der drei größten Schritte beträgt damit ca. 50 %, nicht 63 %. | `summary.md`, `results.json` `duration_min` |
| K2 | `sys_bench` bricht an `mlock`/`FailClosed` ab (Hypothese) | Abbruch durch **`StorageFull` (`No space left on device`)** bei `sys_bench.rs:67`. Die `mlock`-Hypothese ist widerlegt: kein Log enthält `mlock` oder `MEMLOCK`. | `logs/038_bench__sys__sys_bench.log` |
| K3 | `open_compliance_profile_succeeds_without_license`: Ursache nicht ableitbar, Kandidat `mlock` | Ursache ist belegt: `Internal("no valid activation found for feature ring Sovereign")`. Der Test scheitert an einer fehlenden Lizenzaktivierung, nicht an `mlock`. | `logs/071_stress__contextra.log` |
| K4 | Engine-Test: Fehler bedeutet veraltetes Handle oder überlebende Daten | Der Test bricht mit `Error: Erased` über ein `?` ab, bevor die Assertions laufen. Die Assertions sind damit für diesen Lauf nicht ausgewertet. | `logs/077_stress__engine.log`, `tenant_index_persistence_reload.rs` |
| K5 | Lock-Hash im Lauf leer, `env.txt` mit leerem Hash | Lock-Hash `0eb11eb71a9bfe84…` steht in `results.json` und stimmt mit `Cargo.lock` am Benchmark-Commit überein. Die Bench-Evidenz hat keine `env.txt`; nur die Audit-Evidenz hat eine. | `results.json`, `git show ff2c2a41c:Cargo.lock` |
| K6 | „Nur ein weiterer Commit“ bis HEAD | Bis `c93788a02` drei Commits, bis zum Prüfstand `c7189b8d7` insgesamt 49. | `git rev-list --count` |
| K7 | Logs fehlen | Logs liegen vor: 79 Dateien Bench, 2 Dateien Audit. Die Befunde zu sys_bench, Compliance-Test und Engine-Test stützen sich jetzt darauf. | `evidence/…/logs/` |
| K8 | Rauschstatistik (3.2): CV > 30 % = 90, CV < 10 % = 52 | Neu gezählt über 202 IDs (200 mit gültigem CV): **CV > 10 % = 92 (46,0 %), CV > 30 % = 68 (34,0 %), CV > 50 % = 64 (32,0 %), CV < 10 % = 108 (54,0 %)**. M/Md > 1,3: 82 (40,6 %), M/Md > 1,5: 53 (26,2 %). Median des Quotienten: 1,17 (bestätigt). | `bench_results.csv`, `bench_runs.csv` |
| K9 | Aggregation nicht spezifiziert | Zwei gültige Aggregationen liegen vor. `bench_results.csv` und `summary.md` nutzen den **Median der drei Lauf-Mediane** und den CV dieser Werte. Die Analyse nutzt den **Mittelwert der Lauf-Mittelwerte** (Anhang A). Die Werte weichen ab, z. B. `sstable_scan/sequential_scan/5000`: 347 µs bzw. CV 15,6 % (Median-Aggregation) gegenüber 360 µs bzw. CV 57 % (Mittel-Aggregation). Die Analyse bleibt bei ihrer Definition, muss aber sie und die Zahlen des Summaries nennen. | `bench_runs.csv` |
| K10 | Graph-Klon im Drop als Ursache (5.3) | Am Benchmark-Commit korrekt belegt. Auf HEAD ist der Drop geändert (Klon nur bei gesetztem `changed`-Flag). Die Kosten pro Kantenmutation sind dort nicht nachgemessen. | `git show ff2c2a41c:…/csr/inner/mod.rs` Zeile 170 bis 172; `git diff ff2c2a41c HEAD` |
| K11 | Journal-Sync: Software-Defekt unwahrscheinlich | Bestätigt: `journal.rs:165-172` ruft bei `Always` `flush()` auf, `platform.rs:26` `sync_all()`. Der Rust-seitige Fsync-Gate (`bench_support.rs`) existierte am Benchmark-Commit noch nicht. | `git show ff2c2a41c:…` |
| K12 | `ENTSCHEIDUNGEN.md` als Entscheidungsregister | Datei existiert weder am Benchmark-Commit noch auf HEAD. Die Entscheidung D-01 ist damit im Repository nicht nachweisbar. | `git cat-file -e` |
| K13 | `harness_scale__100000`: OOM-Kill | Nicht belegt. Log 070 enthält nur den Befehlskopf. Speicherplatzmangel (K2) ist als gleichzeitiger Kandidat zu prüfen. | `logs/070_harness_scale__100000.log` |
| K14 | `stress__bench` flaky wegen Kapazität/Zeit | Nicht belegt. Die Flake-Aufzeichnung zeigt beide Modi als `ok`, der Fehlerfall fehlt. Log 072 enthält kein `FAILED`. | `flake_report.csv`, `logs/072_stress__bench.log` |

Bestätigt ohne Korrektur: T-DEL-1 schlägt in allen vier Modi fehl (`flake_report.csv`, `logs/071`), Kommentar „schlägt auf aktuellem Stand fehl“ (`deletion_e2e.rs:78`), `consolidation_enabled: false` (Zeile 48), `test_tdel_3` ruft keine Proof-Verifikation auf, Harness-Zeitstempel `2026-09-03`, `total_queries: 5`, Szenario B mit 0 Abfragen, Audit mit 1 PASS und 149 PENDING, alle Quotienten der Store-Gegenüberstellung mit `redb` (19,6×, 29,7×, 6,4×, 1,0×), Memtable-Faktor, Wilson-Intervall 38 bis 96 %.

---

## 1. Management-Zusammenfassung

Der Lauf (792 min) liefert belastbare Aussagen zu einzelnen Komponenten, aber **kein Gesamturteil über Durability und Concurrency**. Drei Gründe: Die Messumgebung war verrauscht, der Lauf ist unvollständig (12 Stress-Crates, alle Tiefenprüfungen und der gesamte Audit fehlen), und mehrere Benchmarks messen nicht, was ihr Name verspricht.

**Die fünf wichtigsten Aussagen**

1. **Physische Löschung ist nicht nachgewiesen (P0).** `test_tdel_1_canary_bytes_erased_after_compaction` schlägt in allen vier Ausführungsmodi fehl. Der Test kommentiert selbst, dass er auf dem aktuellen Stand fehlschlägt. Nach Schreiben, Löschen, Flush und Close liegen die Canary-Bytes noch im Datenverzeichnis. Die schnellen Deletion-Proof-Benchmarks (Verifikation ≈ 0,5 µs) belegen die Proof-Mathematik, nicht die tatsächliche Datenvernichtung.
2. **Die Sync-Messwerte sind nicht als Durability-Kosten verwendbar (P1).** `journal_append/append_always_sync` benötigt 2,6 µs pro Append, obwohl der Code `File::sync_all()` aufruft. Das ist auf keinem Blockgerät mit wirksamem Flush möglich. Das Messverzeichnis hat vermutlich ein wirkungsloses `fsync`. Alle Durability-Zahlen (Journal, WAL, LSM, `redb`-Vergleich) sind damit Obergrenzen. Fehlt der Syscall im `strace`, wäre es ein echter Defekt (dann P0).
3. **Der Graph-Schreibpfad ist quadratisch (P0).** `InnerWriteGuard::drop` klont bei **jedem** Schreibzugriff das komplette `GraphInner` und publiziert es per `ArcSwap`. 15 000 Kanten kosten 17,8 s, pro Kante 1,19 ms statt 0,12 ms bei 3 000 Kanten. Das erklärt 126 min Laufzeit dieses einen Bench-Targets und kann mit den 100k-Scale-Problemen zusammenhängen (Hypothese; am Benchmark-Commit im Quelltext belegt, auf HEAD teilweise geändert, siehe 5.3).
4. **Schreiblatenz des Stores liegt 20–30× hinter `redb` (P1).** Sequentielles Schreiben 1,09 s gegen 55,6 ms, Mixed Workload 52 ms gegen 1,75 ms. Lesen ist gleichauf. Der Funktionsumfang unterscheidet sich (MVCC, WAL-Integrität), die Lücke ist aber zu groß, um sie damit allein zu erklären.
5. **Evidenzlücken sind selbst ein Befund (P1).** Keine Stress-Ergebnisse für `store`, `mvcc`, `vector`, `simd`, `sys`, `graph`; kein `loom`, `miri`, `fuzz`, `mutation`, `clippy`, `deny`. Genau die Crates mit der höchsten Concurrency- und Unsafe-Last sind ungeprüft.

**Positiv belegt:** Memtable-Sharding-Fix (≈ 10× schneller, 60,2 → 5,5 ms), SSI-Validierung und Snapshot-Registry skalieren erwartungsgemäß (O(1) bzw. nahezu linear), Block-Cache skaliert bis 32 Threads ohne Kollaps, Checkpoint-Writer skalieren sublinear, Crypto/Checkpoint/Durable-FS-Stresstests sind grün (253 / 124 / 40 Tests, keine Flakes), eigene SIMD-Kernel sind 2–5× schneller als Auto-Vektorisierung.

### Ampel nach Subsystem

| Subsystem | Status | Kernaussage |
|---|---|---|
| Crypto (AEAD, KDF) | 🟢 | Stress 253/253 grün; Durchsatz ≈ 0,4–0,65 GiB/s (je nach Mittel/Median) |
| Checkpoint | 🟢 | Stress 124/124 grün; Writer-Skalierung sublinear |
| MVCC (Bench) | 🟢 / ⚪ | Skalierung korrekt; **Stress und loom fehlen** |
| Memtable / Block-Cache / SSTable | 🟢 | Fix belegt, Cache skaliert |
| WAL / LSM-Commit | 🟡 | Messwerte plausibel, aber Bench-Design und Medium unklar |
| Durable-FS | 🟡 | Stress grün; Sync-Messung unplausibel, Medium klären |
| Löschung / Deletion-E2E | 🔴 | Canary-Test deterministisch rot |
| Graph (Schreibpfad) | 🔴 | O(N+E) pro Schreibzugriff |
| Engine / Facade (`contextra`) | 🔴 | 3 deterministische Test-Rotfälle |
| Vector / SIMD | 🟡 | Kernel schnell, öffentlicher Pfad langsamer als Skalar; ANN nur synthetisch |
| Retrieval-Genauigkeit | ⚪ | n = 5, Reranking nie ausgeführt, statisches Fixture |
| Audit / Tiefenprüfung | ⚪ | 1 von 150 Schritten ausgeführt |

---

## 2. Evidenz-Inventar und Vollständigkeit

### 2.1 Was vorliegt

| Artefakt | Inhalt | Bewertung |
|---|---|---|
| `audit-…/summary.md`, `results.*`, `env.txt` | Audit-Lauf `--all` | **Abgebrochen nach Preflight**: 1 PASS, 149 PENDING, Dauer 0,0 min |
| `bench-…/summary.md`, `results.csv`, `results.json` | 90 Schritte | 66 PASS, 8 FAIL, 1 TIMEOUT, 3 INFO, 12 PENDING |
| `bench-…/criterion/` | 4 816 Rohdateien (28 MiB gesamt für `evidence/`) | vollständig für 24 Bench-Targets, je 3 Läufe |
| `bench-…/data/*.json` | aggregierte Kennzahlen | Basis dieser Analyse |
| `bench-…/harness/synthetic/` | Retrieval-Genauigkeit | statisches Fixture, siehe 8.2 |

### 2.2 Was fehlt

- **Logs.** Im Analysezeitpunkt lagen die Logs nicht vor. Rev. 4: Sie liegen jetzt vor (Bench 79 Dateien, Audit 2 Dateien) und sind ausgewertet (K7).
- **Stress** für 12 Crates: `graph`, `mcp`, `mvcc`, `ports`, `rank`, `simd`, `store`, `sys`, `testkit`, `text`, `types`, `vector` (Status PENDING). `db` brach beim Build ab.
- **Tiefenprüfung** (Audit-Gruppe 5): 21 Fuzz-Targets, `mutation`, 6× `loom`, `miri`/`asan` für `simd` und `sys`, `coverage`, `test_release_workspace`.
- **Statische Prüfung** (Gruppe 2): `fmt`, `clippy` pro Crate, `deny`, `audit`, `panic_flaeche_lib`, `unsafe_inventar`.
- **Reproduzierbarkeit:** `results.json` trägt den Lock-Hash `0eb11eb71a9bfe84…`, der mit `Cargo.lock` am Benchmark-Commit übereinstimmt (K5). Die Bench-Evidenz hat keine `env.txt`. Beide Läufe liefen auf `dirty: True`, ein Patch des Arbeitsbaums liegt nicht bei. Bis `c93788a02` liegen drei Commits nach `ff2c2a41c` (K6).

### 2.3 Zeitbudget (792 min gesamt, Rev. 4)

| Schritt | Dauer | Ergebnis | Anmerkung |
|---|---:|---|---|
| `competitive_kv` | 180 min | TIMEOUT, keine Daten | 3 h verbrannt, leere Ergebnisdatei |
| `binary_edge_regression` | 126 min | PASS | fast ausschließlich O(N+E)-Klon, siehe 5.3 |
| `harness_scale__100000` | 94,5 min | FAIL, `rc=-9`, keine Ausgabe | vermutlich OOM-Kill |
| `lsm_concurrency_bench` | 45 min | PASS | davon 75 s je Iteration der Compaction-Last |
| `stress__engine` | 41 min | 1 rot | 244 Tests |
| Rest | ≈ 390 min | | Builds, übrige Messungen, Stress (K1) |

Rund **50 % der Gesamtzeit** (≈ 400 min von 792 min) gingen in drei Schritte, die entweder gescheitert sind oder durch einen behebbaren Defekt aufgebläht wurden.

---

## 3. Messumgebung und Messqualität

### 3.1 Warnungen des Harness **[B]**

- Systemlast 3,55 bei 8 CPUs.
- **Swap in Benutzung: 12 292 MiB** bei nur 9,65 GiB RAM. Es wurde also aktiv ausgelagert.
- Mobil-CPU (Ryzen 5 3500U), thermisch und durch Boost-Verhalten variabel.
- `native=False`, `tune=False`: kein `target-cpu=native`.

### 3.2 Rauschstatistik über alle 202 Benchmark-IDs **[B]**

| Kennzahl (Streuung der drei Lauf-Mittelwerte, CV) | Anzahl | Anteil |
|---|---:|---:|
| CV > 30 % | 68 | 34,0 % |
| CV > 50 % | 64 | 32,0 % |
| CV < 10 % | 108 | 54,0 % |
| Mittelwert/Median > 1,3 | 82 | 40,6 % |
| Mittelwert/Median > 1,5 | 53 | 26,2 % |

Der mediane Quotient Mittelwert/Median beträgt 1,17: Die Verteilungen sind rechtsschief, weil einzelne Ausreißer (Swap, Scheduler, Frequenzwechsel) den Mittelwert nach oben ziehen.

### 3.3 Konsequenzen für die Lesart

1. **Der Median ist die robustere Kennzahl.** Mittelwerte sind systematisch pessimistisch (bis +100 % in Einzelfällen, etwa `aes_256_gcm_siv_decrypt/1048576`: Mittel 3,13 ms, Median 1,58 ms).
2. **Unterschiede unter etwa 2× zwischen zwei Benchmarks derselben Gruppe sind nicht belastbar**, sofern beide CV > 30 % haben. Das betrifft u. a. HNSW-Delete (0 % vs. 30 %), gefilterte Suche nach Selektivität und fast alle SIMD-Rangfolgen.
3. **Belastbar** sind: große Faktoren (Memtable 10×, Store vs. `redb` 20–30×), Skalierungsordnungen (Graph quadratisch, MVCC linear) und alle Benchmarks mit CV < 10 %.
4. Aussagen zu Durchsatz, die auf Mittelwerten beruhen, sind in diesem Dokument als Bandbreite (Mittel–Median) angegeben.

---

## 4. Ausführungsstatus im Detail

### 4.1 Rote Schritte

| Schritt | Ursache | Typ |
|---|---|---|
| `bench__sys__sys_bench` | `StorageFull` (`No space left on device`) bei `sys_bench.rs:67` (Log 038) | **[B]** Speicherplatz des Messverzeichnisses erschöpft. `mlock` ist in keinem Log belegt, die Hypothese ist verworfen (K2) |
| `bench__vector__acorn_vs_post_filter` | `Unrecognized option: 'warm-up-time'` | Harness-Defekt |
| `bench__vector__overfetch_selectivity` | dito | Harness-Defekt |
| `harness_scale__100000` | `rc=-9`, 5 671 s, Log nur Befehlskopf | **[H]** SIGKILL. Ursache nicht belegt, OOM oder Speichermangel auf dem Messmedium sind Kandidaten (K13) |
| `stress__contextra` | 2 deterministische Rotfälle | Produktfehler, siehe 6 |
| `stress__bench` | 1 flaky (`scale_100k_smoke`) | `flake_report.csv` zeigt beide erfassten Modi als `ok`, der Fehlerfall fehlt. Log 072 enthält kein `FAILED` **[B]**, Ursache offen (K14) |
| `stress__db` | Target `diskann_collection_fallback` braucht Feature `experimental-diskann` | Harness-Defekt |
| `stress__engine` | 1 deterministischer Rotfall | Produktfehler, siehe 6 |
| `bench__bench__competitive_kv` | >10 800 s je Lauf | Zeitbudget fehlt/ungeeignet |

### 4.2 Kommentar zu den Harness-Defekten **[B]**

- Die beiden `acorn`/`overfetch`-Benches haben `harness = false` ohne Criterion-Main und akzeptieren die Criterion-Flags des Profils nicht. Sie erzeugen **nie** Daten, solange der Runner sie wie Criterion-Targets aufruft. Logs 046 und 062 bestätigen den Fehler `Unrecognized option: 'warm-up-time'` **[B]**.
- `stress__db` lässt sich nicht bauen, weil der Runner `required-features` nicht berücksichtigt. Folge: Das Crate, in dem `diskann_collection_fallback` liegt, hat **keinerlei** Stress-Evidenz.
- Das Ergebnis `stress__bench: flaky` zeigt im Detail nur die Modi `par#1:ok` und `t2n#3:ok`. Der fehlgeschlagene Modus ist in der Aufzeichnung nicht sichtbar, das Protokoll ist unvollständig.

---

## 5. Befunde nach Subsystem

### 5.1 Durability: WAL, LSM-Commit, Journal

#### a) Journal-Sync ist nicht plausibel **[B] + [H]**

| Benchmark | Mittel | Median |
|---|---:|---:|
| `journal_append/append_always_sync` | 2,64 µs | 2,62 µs |
| `journal_append/append_manual_sync` (kein Sync) | 11,33 µs | 8,08 µs |
| `durable_flush_file_no_meta` (`sys_bench`) | 212 ns | 204 ns |

- Code **[B]**: `append()` ruft bei `Always` zwingend `flush()` auf, und `sync_file(DataAndMetadata)` ist in `platform.rs` direkt `File::sync_all()`. Der Code ist korrekt, ein Software-Defekt im Sync-Aufruf ist daher unwahrscheinlich. Rev. 4 bestätigt das am Benchmark-Commit (`journal.rs:165-172`, `platform.rs:26`). Der Rust-seitige Fsync-Gate (`bench_support.rs`) existierte dort noch nicht, ein Fehler dieser Art wäre also nicht abgefangen worden (K11).
- 2,6 µs pro 148-Byte-Record (20 B Header + 128 B Payload) inklusive `sync_all` entspricht keinem Blockgerät mit wirksamem Flush. `Manual` ohne Sync ist 3–4× **langsamer** als `Always`, was nur durch Messartefakte erklärbar ist.
- `durable_flush_file_no_meta` ruft Sync auf einer unveränderten Datei auf. Das ist ein No-Op und misst nicht die Flush-Latenz.
- Die WAL-Benches (`TempDir::new()`) nutzen dasselbe Temp-Verzeichnis. Ein Group-Commit mit einem Producer braucht 1,76 ms je Batch. Wenn `fsync` auf diesem Medium praktisch kostenlos ist, ist diese Zeit **Software-Overhead** (Verschlüsselung, Thread-Übergabe, Allokation), nicht Flush-Latenz. Das stützt die Befunde zu R5.
- **[H]** Wahrscheinlichste Erklärung: Das Messverzeichnis liegt auf einem Medium mit wirkungslosem `fsync` (tmpfs, Overlay, Cache-/`sync=disabled`-Konfiguration, `eatmydata`). **Konsequenz:** *Alle* Sync-bezogenen Zahlen dieses Laufs (Journal, WAL, LSM, redb-Vergleich mit `Durability::Immediate`) sind Obergrenzen für die Geschwindigkeit, keine Durability-Kosten.
- **Prüfschritt:** `findmnt -T "$TMPDIR"` und `strace -f -c -e trace=fsync,fdatasync <bench-binary> --bench append_always_sync`. Erwartung: ein `fsync` pro Append. Zeigt `strace` den Syscall, liegt es am Medium. **Stand Rev. 4:** Für diesen Lauf gibt es keinen strace-Nachweis. Im späteren Lauf `bca05eadf` (anderer Commit, anderer Lauf) meldete der Rust-Gate 14,6 µs Fsync-Median, der Python-Probe 4,6 ms, und strace zählte 200 Aufrufe aus einem abgebrochenen Prozess. Das Medium ist damit weiterhin nicht geklärt; die Lesart „wirkungsloses fsync“ bleibt Hypothese. Fehlt er, liegt ein echter Durability-Defekt vor.

#### b) LSM-Concurrency-Benchmark misst den Setup, nicht den Commit **[B]**

| Writer | Zeit/Iteration | Commits | rechn. TPS |
|---:|---:|---:|---:|
| 1 | 286,2 ms | 100 | ≈ 350 |
| 4 | 289,6 ms | 400 | ≈ 1 380 |
| 16 | 297,4 ms | 1 600 | ≈ 5 380 |
| 32 | 307,1 ms | 3 200 | ≈ 10 400 |

- Die Zeit ist **praktisch konstant (286–307 ms, CV ≤ 1 %)** über zwei Größenordnungen Last. Jede Iteration legt ein `TempDir` an, öffnet `LsmStorage::new` und gibt die Engine am Ende wieder frei. Ein fixer Anteil von ≈ 280 ms dominiert.
- Die im Quelltext als Kommentar hinterlegte Baseline (12 000 / 42 000 / 115 000 / 180 000 TPS) wird **nirgends durchgesetzt**; die gemessenen rechnerischen TPS liegen bei 3–6 % davon. Das ist wegen des Bench-Designs kein Regressionsbefund, zeigt aber, dass die Baseline nicht aus diesem Bench stammt.
- Das Gate „TPS@16 ≥ 0,6·16·TPS@1“ wäre mit diesen Zahlen formal erfüllt (5 380 ≥ 3 360), aber nur, weil TPS@1 durch den Fixanteil künstlich klein ist.
- **Maßnahme:** `LsmStorage` einmal pro Gruppe öffnen (`iter_custom`), nur die Commit-Schleife zeitnehmen, Setup und Shutdown getrennt als eigener Bench ausweisen.
- `LSM_Compaction_Extreme_Load` (50 000 Puts, große Werte): 75,2 s je Iteration, CV 1 %. Stabil, dient als Langläufer-Referenz.

#### c) WAL-Group-Commit: Fenster bringt hier keinen Gewinn **[B]**, Gültigkeit **[H]**

Zeit je Batch (Mittel) und daraus abgeleitete Commits/s:

| Producer | Fenster 0 µs | Fenster 100 µs | Fenster 500 µs |
|---:|---:|---:|---:|
| 1 | 1,76 ms (≈ 570/s) | 3,24 ms (≈ 310/s) | 2,82 ms (≈ 355/s) |
| 8 | 1,04 ms (≈ 7 700/s) | 1,85 ms (≈ 4 300/s) | 3,05 ms (≈ 2 600/s) |
| 32 | 0,75 ms (≈ 42 400/s) | 2,49 ms (≈ 12 900/s) | 2,33 ms (≈ 13 700/s) |
| 128 | 2,60 ms (≈ 49 200/s) | 2,96 ms (≈ 43 200/s) | 2,45 ms (≈ 52 200/s) |

- Gruppenbildung skaliert stark mit der Producer-Zahl (1 → 128 Producer: ≈ 85× mehr Commits/s). Das bestätigt, dass die Group-Commit-Mechanik funktioniert.
- Ein Sammelfenster **schadet** bei ≤ 32 Producern (bis 3× Latenz) und ist bei 128 neutral. Der übliche Nutzen eines Fensters (mehr Operationen pro fsync) kann sich nur zeigen, wenn fsync teuer ist.
- **[H]** Das Ergebnis hängt vom Speichermedium ab. Auf einem Gerät mit billigem Flush wirkt ein Fenster nur als Wartezeit. **Vor jeder Entscheidung über den Default `window_us` ist der Bench auf der Zielhardware (NVMe mit Power-Loss-Protection bzw. Consumer-SSD) zu wiederholen.**
- `WAL_Encryption/batch_preparation` (8/32/128 Records): 1,0–1,7 ms, **nicht monoton in der Batchgröße** (8: 1,08 ms, 128: 1,03 ms; CV 50–74 %). Keine Aussage möglich.

#### d) Memtable, Block-Cache, SSTable **[B]**

| Benchmark | Ergebnis | Bewertung |
|---|---|---|
| Memtable Concurrent Puts | alt (First-Byte-Sharding) 60,2 ms, neu (BLAKE3-Vollschlüssel) 5,5 ms; Median 31,8 → 3,3 ms | **≈ 10× schneller**, Fix belegt |
| Block-Cache Hot-Set | 8 / 16 / 32 Threads: 82,6 / 133 / 226 µs (CV ≤ 11 %) | Skalierung ≈ proportional zur Überzeichnung (8 logische CPUs); **kein Kollaps** |
| SSTable Punktabfrage | ohne Cache 37,3 µs, mit Cache 2,2 µs | 17× durch Cache |
| SSTable Scan / Build | ≈ 615 MiB/s / ≈ 71 MiB/s (n = 5 000) | Build ist der schwächere Teil |

#### e) Vergleich mit `redb` **[B]**

Setup laut Bench: 10 000 Einträge à 128 B, Batch 100, beide mit `Durability::Immediate`.

| Workload | Contextra Store | redb | Faktor |
|---|---:|---:|---:|
| Sequentielles Schreiben | 1,09 s | 55,6 ms | **19,6×** langsamer |
| Mixed (100 Ops) | 52,1 ms | 1,75 ms | **29,7×** langsamer |
| Range-Scan | 447 µs | 70,2 µs | **6,4×** langsamer |
| Zufälliges Lesen | 2,22 µs | 2,22 µs | **1,0×** (Gleichstand) |

- Sequentielles Schreiben: 10,9 ms pro 100-Put-Transaktion bei Contextra gegen 0,56 ms bei `redb`.
- Querbezug **[H]**: Ein Ein-Put-Commit kostet in `lsm_concurrency` maximal ≈ 2,9 ms, ein 100-Put-Commit hier 10,9 ms. Das deutet auf ≈ 80 µs **pro `put`**, also auf Arbeit im Put-Pfad (WAL-Append, Verschlüsselung, Allokationen, `await`-Punkte) statt auf den Commit-Sync. Profil mit `perf`/`samply` auf `sequential_write` klären das.
- Einschränkung: Ob `LsmStorage` im Bench WAL-Verschlüsselung und HMAC-Kette aktiv hat, wurde nicht geprüft. Wenn ja, ist der Vergleich nicht äquivalent, und die Lücke gehört in die Kosten der Integritätsfunktionen.

### 5.2 Kryptografie **[B]**

| Operation | Mittel | Median | Durchsatz (Mittel / Median) |
|---|---:|---:|---|
| AES-256-GCM-SIV Encrypt 1 MiB | 2,16 ms | 1,65 ms | 462 / 606 MiB/s |
| AES-256-GCM-SIV Encrypt 16 MiB | 39,6 ms | 24,9 ms | 405 / 643 MiB/s |
| AES-256-GCM-SIV Decrypt 1 MiB | 3,13 ms | 1,58 ms | 319 / 633 MiB/s |
| AES-256-GCM-SIV Decrypt 16 MiB | 45,1 ms | 32,9 ms | 355 / 486 MiB/s |
| HKDF-Ableitung | 2,98 µs | 1,96 µs | |
| HMAC-Integritätsschlüssel | 469 ns | 319 ns | |

- Auf Zen+ Mobil ohne VAES sind 0,4–0,65 GiB/s plausibel. Die Streuung (CV bis 81 %) verhindert eine genauere Aussage; die Differenz Encrypt/Decrypt bei kleinen Blöcken ist **nicht belastbar**.
- Die 3 µs je HKDF-Ableitung sind nur relevant, wenn pro Record abgeleitet wird. Das sollte im Aufrufpfad geprüft werden (**Prüfschritt:** Grep nach `derive` in Hot-Paths von `contextra-store`/`engine`).

**Deletion-Proof (nur Proof-Mechanik):**

| N | Creation (Mittel) | Full Issuance | Verifikation |
|---:|---:|---:|---:|
| 1 | 1,52 µs | 6,8 µs | 0,58 µs |
| 100 | 46 µs | 56 µs | 1,4 µs (Median 0,53) |
| 10 000 | 4,3 ms | 3,1 ms | 0,53 µs |
| 1 000 000 | **1,06 s** | **1,23 s** | 1,45 µs (Median 0,54) |

- Verifikation ist **konstant** (≈ 0,5 µs, unabhängig von N). Erstellung ist nahezu linear mit einem Kostensprung pro Element von ≈ 0,43 µs (10k) auf ≈ 1,06 µs (1M), typisch für Cache-Effekte.
- **Bewertung:** Ein Proof über 1 Mio. Elemente blockiert ≈ 1,2 s. Als Batch-/Hintergrundoperation vertretbar, als synchroner Aufruf im Request-Pfad nicht.
- **[H]** Verifikation in 0,5 µs entspricht etwa ein bis zwei SHA-256-Operationen. Das passt zu einer MAC-Prüfung, nicht zur Prüfung eines Merkle-Pfads. **Prüfschritt:** Bedrohungsmodell bestätigen (wer verifiziert extern? braucht er den Schlüssel?).
- **Wichtig:** Diese Kennzahlen sagen nichts über die tatsächliche Vernichtung der Daten aus, siehe Abschnitt 6.1.

### 5.3 Graph **[B]**

| Benchmark | n = 1 000 / e = 3 000 | n = 5 000 / e = 15 000 | Faktor bei 5× Daten |
|---|---:|---:|---:|
| `binary_edge_insert` | 369,5 ms | 17,82 s | **48×** |
| `hyperedge_2ary_insert` | 656,5 ms | 27,25 s | **41,5×** |
| Zeit pro Kante (binär) | 123 µs | 1,19 ms | 9,6× |

Lesepfade sind dagegen gesund: Kantenabfrage und 2-Hop-BFS 80–330 ns, `get_neighbors` ≈ 80–108 ns, praktisch unabhängig von n.

**Ursache (aus Quelltext belegt am Benchmark-Commit `ff2c2a41c`, Zeilen 170 bis 172):** `contextra-graph/src/csr/inner/mod.rs`

```rust
impl<'a> Drop for InnerWriteGuard<'a> {
    fn drop(&mut self) {
        self.arc_swap.store(Arc::new((*self.guard).clone()));   // deep clone
    }
}
```

`GraphInner` ist `#[derive(Clone)]` mit `HashMap`, `Vec`, `AHashMap<…, HashSet<…>>` und weiteren Feldern (`id_map`, `entities`, `pending_edges`, `edge_store`, `doc_to_edges`, …). **Jede** `inner_write()`-Sektion, also jede einzelne Kantenmutation in `add_edge`, kopiert somit alle Entitäten, alle ausstehenden Kanten und alle Indizes. Aufwand pro Schreibzugriff O(N+E), gesamt **O(E·(N+E))**. Das passt zum gemessenen Exponenten ≈ 2,4 (ln 48 / ln 5). **Rev. 4:** Auf HEAD ist der Drop geändert. Es wird nur noch geklont, wenn ein Flag `changed` gesetzt ist (Test `read_only_write_guard_does_not_publish_a_snapshot`). Ob pro Kantenmutation weiterhin ein vollständiger Klon anfällt, ist auf HEAD nicht nachgemessen (K10).

**Auswirkungen**
- 126 min der 792 min Laufzeit.
- Hochgerechnet (≈ 60 ns je Element und Insert) kostet bei 100k Entitäten und 300k Kanten ein einzelner Insert ≈ 20–25 ms, ein Bulk-Load liegt in der Größenordnung von Stunden. **[H]** Das erklärt `scale_100k_smoke` flaky und `harness_scale__100000` abgebrochen, ist aber nicht bewiesen (Logs fehlen).
- Zusätzlich hoher Speicherspitzenverbrauch durch kurzzeitig doppelte Datenstände, was zum Swap-Problem passt.

**Lösungsrichtung (Reihenfolge nach Aufwand)**
1. **Publish-on-demand:** `ArcSwap` nur bei Commit/Compaction/explizitem `publish()` aktualisieren, nicht im `Drop` (auf HEAD teilweise umgesetzt, siehe oben). Leser sehen Pending-Kanten über einen separaten, schmalen, schnell klonbaren Zustand.
2. **Strukturelles Teilen:** schwere Felder in `Arc<Vec<…>>` oder persistente Strukturen (`im`/`rpds`) legen, sodass `clone()` O(1) wird und Schreiber via `Arc::make_mut` nur den geänderten Teil kopieren.
3. **Batch-API:** `insert_edges_direct(&[…])` mit einer Publikation je Batch.

Nach dem Fix muss `binary_edge_regression` um Größen (z. B. n = 20k, 100k) erweitert und als **Skalierungsgate** (Exponent ≤ 1,2) eingerichtet werden.

### 5.4 MVCC **[B]**

| Benchmark | Ergebnis | Skalierung |
|---|---|---|
| SSI-Commit | 617 ns (CV 79 %) | |
| SSI-Validierung disjunkt | 10 → 1,15 µs; 100 → 20,9 µs; 1 000 → 334,5 µs | ≈ linear, ≈ 0,1–0,33 µs je Read-Set-Eintrag |
| Snapshot register/drop | ≈ 3 µs bei 10 / 1 000 / 100 000 | **O(1)** |
| `min_active_seqno` | 1,2 / 2,4 / 3,9 ns | **O(1)** |
| `seq_log_entry_is_visible` | 7,3 ns | O(1) |

Algorithmische Eigenschaften sind wie entworfen. Offen bleibt: **keine Stress- und keine loom-Evidenz** für `contextra-mvcc`, obwohl SSI und Snapshot-Registry klassische Orte für Lost-Update-/Ordering-Fehler sind. Absolute Werte unterliegen CV bis 93 % und sind nur als Größenordnung zu lesen.

### 5.5 Checkpoint **[B]**

| Benchmark | Mittel | Hinweis |
|---|---:|---|
| Erstellen 1 / 10 / 100 KB | 14 / 62 / 273 µs | ≈ 2,7 µs/KB bei 100 KB |
| Restore | 7,6 µs | CV 81 %, nur Größenordnung |
| Cache-Hit / Miss | 262 ns / 28,9 µs | Faktor ≈ 110 |
| Concurrent Writers 1 / 10 / 100 | 44,5 µs / 178 µs / 1,39 ms | sublinear (100 Writer ≈ 31× von 1) |

Stress 124/124 grün, keine Flakes. Hier liegt gute Evidenz vor.

### 5.6 Vector, SIMD, ANN

#### a) SIMD-Kernel (Dimension 768, Mittel / Median) **[B]**

| Metrik | Skalar (Auto-Vec) | eigene SIMD | eigene SIMD (Bytes) | `simsimd` |
|---|---:|---:|---:|---:|
| Euklid f32 | 1,13 µs / 803 ns | 490 / 579 ns | 240 / 188 ns | 187 / 172 ns |
| Dot f32 | 829 / 777 ns | 323 / 181 ns | 373 / 394 ns | 662 / 893 ns |
| Cosine f32 | 1,28 µs / 942 ns | 372 / 209 ns | 288 / 201 ns | 320 / 211 ns |

- Eigene SIMD ist **2–5× schneller** als Auto-Vektorisierung und liegt bei Cosine/Euklid **auf Augenhöhe mit `simsimd`**. Die Dot-Zeile von `simsimd` ist durch Ausreißer unbrauchbar (Median > Mittel).
- **Auffälligkeit [B]:** `euclidean_f32_own_simd` (Slice-Eintritt) ist über alle vier Dimensionen **nach Median konsistent 2,5–3,5× langsamer** als `euclidean_f32_bytes_own_simd` (Median 115 vs. 32 ns bei 128, 579 vs. 188 ns bei 768). Dieses Muster ist trotz hoher Streuung zu regelmäßig für Zufall. **[H]** Der Slice-Pfad macht Ausrichtungs- oder Längenprüfung, Kopie oder fällt auf einen schlechteren Kernel zurück. **Prüfschritt:** Disassembly beider Eintrittspunkte (`cargo asm`), `perf stat` auf Instruktionsanzahl.
- Quantisierte Kerne: `dot_product_u8` 384 Dim in 51 ns (≈ 7,5 Gelem/s), `euclidean_sq_u8` 768 Dim in 277 ns. Das ist der Hot-Path für SQ8 und sieht gesund aus.

#### b) Öffentlicher Distanzpfad ist langsamer als Skalar **[B] + [H]**

`contextra-vector::distance` (Dimension 1 536):

| Funktion | Mittel | Median | Skalar-Variante (Median) | Verhältnis |
|---|---:|---:|---:|---:|
| `cosine_distance` | 5,47 µs | 5,48 µs | 1,97 µs | **2,8× langsamer** |
| `dot_product_distance` | 3,96 µs | 5,27 µs | 1,58 µs | **3,3× langsamer** |
| `euclidean_distance` | 2,18 µs | 1,68 µs | 1,67 µs | Gleichstand |

Zusätzlich: Bei Dimension 768 kostet `compute_distance(…, Cosine)` 4,41 µs (Median 2,27 µs), der direkte `cosine_distance`-Aufruf 1,26 µs (Median 1,08 µs), also **2–3,5× Wrapper-Overhead**, obwohl der Bench „no_nan_scan“ heißt. Außerdem ist `cosine_distance` bei 768 Dim (1,26 µs) 4,3× schneller als bei 1 536 Dim (5,47 µs), obwohl linear nur ≈ 2× zu erwarten wären. Das deutet auf Messrauschen oder Cache-/Ausrichtungseffekte hin.

**[H]** Gründe: Laufzeit-Dispatch ohne Inlining, Eingabevalidierung (`Result`, NaN-Scan, Dimensionsprüfung), oder der öffentliche Pfad nutzt den eigenen Kernel unter `native=False` nicht. **Prüfschritt:** `perf annotate`, Vergleich mit `RUSTFLAGS="-C target-cpu=native"`, Wiederholung auf ruhigem Host. Falls bestätigt, ist dies die **wichtigste Vektor-Optimierung**, weil jeder HNSW-Schritt diesen Pfad nutzt.

#### c) HNSW, Filtersuche, Rebuild **[B], überwiegend nicht belastbar**

| Benchmark | Mittel | Median | Aussage |
|---|---:|---:|---|
| `HNSW_Search k=10` | 50,5 µs | 49,6 µs | stabil (CV 2 %) |
| `HNSW_Search k=50` | 68,6 µs | 46,4 µs | Mittel verzerrt |
| `HNSW_Insertion` (100 Docs) | 11,2 ms | 6,9 ms | ≈ 69–112 µs je Dokument |
| Delete 0 % / 30 % | 282 / 496 µs | 210 / 179 µs | **widersprüchlich** (Mittel + 76 %, Median − 14 %) |
| Gefilterte Suche 1 / 5 / 20 / 50 % | 2,7 / 3,4 / 3,9 / 1,3 ms | 2,9 / 4,7 / 4,2 / 1,6 ms | nicht monoton, CV 50–92 % |
| Rebuild-Region 10 / 20 / 30 / 40 % gelöscht | 18,7 / 17,4 / 14,1 / 10,2 ms | | nur Zeiten, **keine Recall-Werte** |

- `HNSW_Delete_Search` beantwortet die Frage „wie stark leidet die Suche mit Tombstones“ **nicht**: Mittel und Median zeigen in verschiedene Richtungen.
- `Partial_Rebuild_Recall_Regression_Curve` heißt „Recall“, exportiert aber nur Laufzeiten. Der Recall steht höchstens im fehlenden Log. Ohne ihn ist der Bench für die Regression wertlos.
- Es fehlt `acorn_vs_post_filter` und `overfetch_selectivity` komplett (Harness-Defekt), also genau der Vergleich, der die Filtersuche-Strategie begründen würde.

#### d) ANN-Harness **[B]**

Einziges Ergebnis: `harness_ann_synthetisch`: Recall@10 = 1,0, 3 937 QPS, p50 0,269 ms, p99 1,415 ms. Die Gate- und Größenläufe (`ci_gate`, `10000x128`, `100000x128`, `de_mini`) stehen im Audit auf **PENDING**; im Bench-Lauf brach der 100k-Scale-Lauf ab. Aussage zu ANN-Qualität im relevanten Maßstab: **keine**.

### 5.7 Text und Ranking **[B]**

| Benchmark | Mittel | Median |
|---|---:|---:|
| Analyzer kurz EN / DE | 2,4 µs / 92 µs | 1,6 / 77 µs |
| Analyzer lang EN / DE | 0,95 ms / 12,5 ms | 1,07 / 6,5 ms |
| `german_morph_tokenizer_sample` | 115 µs | 52 µs |
| `bm25_score_term` | 15,6 ns | 15,1 ns |
| RRF 2 Listen × 10 000 Dok. | 15,7 ms | 15,6 ms (CV 4 %) |
| RRF 8 Listen × 10 000 Dok. | 29,5 ms | 28,8 ms (CV 1 %) |
| gewichtetes RRF 2×100 vs. RRF 2×100 | 327 vs. 74 µs | 319 vs. 62 µs |

- Der **deutsche Analyzer ist 6–48× langsamer als der englische** (je nach Kennzahl und Eingabelänge: lang 13× Mittel / 6× Median, kurz 38× / 47×). Ob die Eingaben gleich lang sind, wurde nicht geprüft. Falls ja, ist das der Engpass für Ingestion deutscher Korpora (relevant, weil das Produktprofil auf Deutsch ausgelegt ist).
- RRF skaliert linear in der Dokumentzahl, ≈ 1,6 µs je Dokument bei 2 Listen. Gewichtetes RRF kostet 4–5× das einfache RRF. **[H]** zusätzliche `HashMap`-Allokationen oder Float-Sortierung. Nur relevant, wenn es im Query-Pfad liegt.
- Kleine RRF-Fälle (100–1 000 Dokumente) haben CV 26–54 % und sind nicht auswertbar; die Reihenfolge „8 Listen schneller als 2 Listen“ bei 100 Dokumenten ist reines Rauschen.

---

## 6. Deterministische Test-Rotfälle (Stress)

Alle drei schlagen in **allen vier** Ausführungsmodi fehl (parallel, 1 Thread, 2n Threads, `--ignored`). Das schließt Flakiness, Test-Isolation und Thread-Zahl als Ursache aus. Es handelt sich um reproduzierbare Fehler.

### 6.1 `contextra::deletion_e2e::test_tdel_1_canary_bytes_erased_after_compaction` — **P0**

- Szenario: Dokument mit Canary-String einfügen → `flush` → `close` → neu öffnen → `delete` → `flush` → `close` → Datenverzeichnis nach den Canary-Bytes durchsuchen. Erwartet: 0 Treffer.
- Der Testkommentar vermerkt selbst, er schlage „auf aktuellem Stand fehl“. Der Fehler ist also bekannt, aber nicht behoben. Rev. 4: Der Kommentar steht in `deletion_e2e.rs:78`, `consolidation_enabled: false` in Zeile 48 bestätigt, dass keine Compaction läuft.
- Zwei Lesarten, die auseinandergehalten werden müssen:
  1. **Produktlücke:** Löschen entfernt Daten nicht physisch aus WAL/SSTables, solange keine Compaction läuft. Dann ist die DSGVO-/Compliance-Zusage „Löschung“ im Default nicht erfüllt.
  2. **Testlücke:** Der Name sagt „after_compaction“, der Test stößt aber **keine** Compaction an (`consolidation_enabled: false`, nur `flush`). Dann prüft er eine Eigenschaft, die das System nicht verspricht.
- **Entschieden (D-01):** `delete` garantiert **keine** physische Löschung und hat keine Frist (Retire/Tombstone); G3 gilt nur nach `erase(…, Purged)` bis `Sealed` (SLA 24 h). Der Test ist ein **Testfehler**, kein Produktdefekt: Er wird durch `erase`-Variante plus `test_delete_is_retire_not_purge` ersetzt. Zusätzlich Test erweitern: Trefferliste ausgeben (Dateiname/Offset), um WAL, Manifest, SSTable, Vektorindex und Logs zu unterscheiden. **Prüfschritt:** `cargo test -p contextra --test deletion_e2e test_tdel_1 -- --nocapture`.
- Bedeutung für die Evidenz: Alle Deletion-Proof-Benchmarks (5.2) sind nur dann aussagekräftig, wenn dieser Test grün ist.

### 6.2 `contextra::wiring_matrix::open_compliance_profile_succeeds_without_license` — **P1**

- Erwartung laut Kommentar: Nach Entfernen des Lizenz-Gates muss das Compliance-Profil ohne Schlüssel öffnen und `len() == 0` liefern.
- **Rev. 4 (Log 071):** `Error: Internal("no valid activation found for feature ring Sovereign")`. Der Test scheitert also an einer fehlenden Lizenzaktivierung für den Ring `Sovereign`, nicht an Speicherverwaltung (K3). Das Profil-Setup `PerformanceProfile::Compliance` ist die einzige Abweichung gegenüber den benachbarten, grünen Tests.
- **[B] Kandidat (1) bestätigt, Kandidat (2) verworfen:** Kein Log enthält `mlock` oder `MEMLOCK`, und der `sys_bench`-Abbruch ist ein Speicherplatzfehler (K2). Offen ist, warum das Compliance-Profil ohne Lizenz eine Aktivierung verlangt, obwohl der Test das Gegenteil erwartet.
- **Prüfschritt (aktualisiert):** Die Stelle suchen, die `ring Sovereign` ohne gültige Aktivierung ablehnt, und klären, ob der Test (Spezifikation: „ohne Lizenzschlüssel erfolgreich“) mit dem Produktstand übereinstimmt.

### 6.3 `contextra-engine::tenant_index_persistence_reload::test_tenant_drop_collection_invalidates_cache_and_clears_data` — **P1**

- Erwartung: Nach `drop_collection` liefert `collection_for_tenant` ein **neues** Handle (`!Arc::ptr_eq`) und `get("doc_drop")` gibt `None`.
- Ein Fehler hier könnte ein veraltetes Handle oder überlebende Daten bedeuten (Hypothese). Die Logs zeigen einen anderen Fehlerpfad, siehe unten (K4).
- **Rev. 4 (Log 077):** Der Test bricht mit `Error: Erased` über ein `?` ab, bevor eine seiner beiden Assertions läuft (Test: `tenant_index_persistence_reload.rs`, Zeilen 76 bis 104). Der Test erwartet nach `drop_collection` ein neues, leeres Handle. Die Implementierung liefert stattdessen einen `Erased`-Fehler. Ob das ein Defekt ist oder die Spezifikation gelöschter Collections anders lautet, ist eine Spezifikationsfrage (K4). **Prüfschritt:** Die Stelle des `Erased`-Fehlers mit `RUST_BACKTRACE=1` bestimmen.
- Nebenbefund: `test_tdel_3_proof_verification_fails_with_invalid_key` in `deletion_e2e.rs` ruft nur `drop_collection` auf und prüft **keine** Proof-Verifikation mit falschem Schlüssel. Name und Inhalt passen nicht zusammen, der Test ist faktisch wertlos.

### 6.4 `contextra-bench::scale_100k_smoke` — flaky

Zeigt den Kapazitätsbereich, in dem auch `harness_scale__100000` stirbt. Mit dem Graph-Fix (5.3) und einem Speicherlimit je Testlauf neu bewerten.

---

## 7. Risiko-Register

| ID | Risiko | Schwere | Evidenz | Wahrscheinlichkeit | Priorität |
|---|---|---|---|---|---|
| R1 | Gelöschte Daten bleiben physisch erhalten (Canary-Test rot) | Compliance, Datenschutz | [B] Test, deterministisch | hoch | **P0** |
| R2 | Sync-Messungen auf Medium ohne wirksames `fsync`; Durability-Kosten unbekannt (Defekt nur falls `strace` den Syscall vermisst) | falsche Durability-Aussagen | [B] Widerspruch, [H] Medium | hoch | **P1** |
| R3 | Graph-Schreibpfad O(N+E) je Mutation | Skalierung, Speicher | [B] Messung + Quelltext | sicher | **P0** |
| R4 | Mandanten-Drop lässt Daten oder Handle zurück | Mandantentrennung | [B] Test | hoch | **P1** |
| R5 | Store-Schreibpfad 20–30× langsamer als Referenz | Durchsatz | [B] Messung | sicher | **P1** |
| R6 | Keine loom/miri/fuzz/Stress-Evidenz für store, mvcc, vector, simd, sys, graph | Nebenläufigkeits- und UB-Fehler unentdeckt | [B] PENDING | – | **P1** |
| R7 | Compliance-Profil lässt sich nicht öffnen | Funktionsausfall | [B] Test | hoch | **P1** |
| R8 | LSM-Concurrency-Bench misst Setup, Baselines unverbunden | falsche Entscheidungen | [B] Daten + Quelltext | sicher | **P1** |
| R9 | Öffentlicher Distanzpfad langsamer als Skalar | Suchlatenz | [B] Messung, [H] Ursache | mittel | **P2** |
| R10 | Messrauschen (Swap 12 GiB, CV > 30 % bei 45 %) | Fehlentscheidungen | [B] | sicher | **P2** |
| R11 | Harness-Defekte (Flags, Features, Zeitbudget, Logs, Lock-Hash, dirty) | Evidenzverlust | [B] | sicher | **P2** |
| R12 | Retrieval-Qualität nicht belegt (n = 5, Reranking ungemessen, statisches Fixture) | Produktaussagen | [B] | sicher | **P2** |
| R13 | Deutscher Analyzer 6–48× langsamer als englischer | Ingestion | [B], Eingabegleichheit offen | mittel | **P3** |

---

## 8. Methodische Mängel der Messläufe

### 8.1 Harness und Runner **[B]**

| Mangel | Wirkung | Korrektur |
|---|---|---|
| Criterion-Flags an `harness = false`-Targets ohne Criterion | `acorn`, `overfetch` nie gelaufen | Profil-Flags nur an Criterion-Targets; Targets markieren (`criterion = true`) |
| `required-features` ignoriert | `stress__db` ohne Evidenz | Runner liest `cargo metadata` und übergibt `--features` |
| Kein Zeit-Cap pro Target, das nützlich ist | `competitive_kv` verbrennt 3 h ohne Ergebnis | Cap je Target (z. B. 20 min) **und** Teilergebnis speichern |
| Logs im Analysezeitpunkt nicht vorhanden | Fehlerursachen nicht auswertbar (Rev. 4: Logs liegen vor) | `logs/` in den Evidenz-Ordner (komprimiert) oder wenigstens die letzten 200 Zeilen je roter Schritt in `summary.md` |
| Arbeitsbaum dirty, kein Patch abgelegt | nur eingeschränkt reproduzierbar (Lock-Hash vorhanden, K5) | `git diff` als Patch ablegen, bei dirty den Lauf als „unreproduzierbar“ markieren |
| Medium nicht protokolliert | Sync-Zahlen nicht deutbar | `findmnt -T "$TMPDIR"`, Schedulergovernor und Blockgerät in `env.txt` |
| 12 Stress-Schritte „PENDING“ ohne Ursache | unklar ob Abbruch oder Zeitlimit | Lauf-Ende explizit protokollieren (Abbruchgrund) |

### 8.2 Retrieval-Harness (`harness/synthetic`) **[B]**

- Der Zeitstempel in `results.json` ist `2026-09-03T10:00:00Z`, der Lauf war am **2026-11-28**. Die Datei ist ein **statisches Fixture**, nicht das Ergebnis dieses Laufs.
- Der Bericht nennt „10 Abfragen“, `total_queries` beträgt jedoch **5** je Szenario.
- Szenario B (Reranking) hat `total_queries: 0`: **das Reranking wurde nie ausgeführt**, die Tabelle zeigt 0,0 % in allen Spalten. Das ist kein Messwert, sondern fehlende Messung.
- Szenario A: Recall@1 = 80 % entspricht **4 von 5** Treffern. Das Wilson-Intervall (95 %) beträgt ca. **38–96 %**. Der Delta-Wert „+0,0 %“ zwischen Baseline und Kontext-Präfix ist statistisch bedeutungslos.
- Der Bericht räumt selbst ein, die Zahlen seien nicht extrapolierbar. Er darf deshalb **nicht** als Qualitätsnachweis zitiert werden.

---

## 9. Maßnahmenplan

### Phase 0 — sofort (Wahrheitsfindung, ≈ 1–2 Tage)

| # | Maßnahme | Ergebnis | Aufwand |
|---|---|---|---|
| 0.1 | `strace` auf `append_always_sync`, `findmnt -T "$TMPDIR"`, `ulimit -l` | Klärung R2; die `sys_bench`-Ursache ist Speicherplatz (K2), `ulimit -l` für R7 entfällt | S |
| 0.2 | Die drei Rottests mit `--nocapture` einzeln ausführen, Fehlermeldung ins Repo | Ursachen für R1, R4, R7 | S |
| 0.3 | Löschsemantik **entschieden (D-01, Option A)** (Rev. 4: `ENTSCHEIDUNGEN.md` fehlt im Repository, vor Umsetzung klären, K12); Test ersetzen, Norm-Test ergänzen | R1 | M |
| 0.4 | Harness-Flags und `required-features` reparieren, Logs mitliefern | R11, `stress__db` | S |

### Phase 1 — Kernrisiken (≈ 1–2 Wochen)

| # | Maßnahme | Ergebnis | Aufwand |
|---|---|---|---|
| 1.1 | Graph-Schreibpfad: Publikation entkoppeln (5.3), Skalierungsgate | R3, 10–100× schnellere Inserts, 100k-Scale wieder messbar | M |
| 1.2 | LSM-Concurrency-Bench umbauen (Setup außerhalb), Baseline in eine Datei mit Gate überführen | R8 | S |
| 1.3 | Profil von `sequential_write` gegen `redb` (`samply`/`perf`), Kostenanteile (Put, WAL, Crypto, Commit) | R5 | M |
| 1.4 | Pflichtläufe nachholen: Stress `store`, `mvcc`, `vector`, `simd`, `sys`, `graph`; `loom` für `store`, `mvcc`, `engine`; `miri` für `simd`, `sys` | R6 | M |
| 1.5 | Mandanten-Drop-Fehler beheben und mit gezielten Tests absichern | R4 | M |

### Phase 2 — Qualität der Messung (≈ 1 Woche)

| # | Maßnahme | Ergebnis | Aufwand |
|---|---|---|---|
| 2.1 | Messhost: Swap aus (`swapoff -a`) oder RAM erhöhen, `performance`-Governor, `taskset`, ruhiger Host; Last < 1 | R10, CV < 10 % angestrebt | S |
| 2.2 | Berichtsformat auf **Median + Min + MAD** umstellen, Mittelwert nur ergänzend | R10 | S |
| 2.3 | `native` und Standardbuild getrennt messen | Aussage über Verteilungsrisiko | S |
| 2.4 | Zielmedium dokumentieren und Group-Commit-Fenster dort neu messen | 5.1c abschließen | S |
| 2.5 | Wiederholungen auf 5 erhöhen für alle Benches mit CV > 30 %, danach nur noch Befunde mit nicht überlappenden Konfidenzintervallen ausweisen | belastbare Rangfolgen | S |

### Phase 3 — Vector und Retrieval (≈ 2 Wochen)

| # | Maßnahme | Ergebnis | Aufwand |
|---|---|---|---|
| 3.1 | Öffentlichen Distanzpfad profilieren (5.6b), Slice- vs. Byte-Eintritt angleichen | R9 | M |
| 3.2 | `Partial_Rebuild_Recall` Recall als Criterion-Metrik oder JSON exportieren; HNSW-Delete mit festem Seed und größerem Datensatz | belastbare Recall-Kurve | S |
| 3.3 | ANN: `10000x128`, `100000x128`, `ci_gate`, `de_mini` mit Speicherlimit je Lauf durchführen | ANN-Aussage im Maßstab | M |
| 3.4 | Retrieval-Korpus auf ≥ 200 Abfragen, Reranking aktivieren oder Szenario B entfernen; Intervalle ausweisen | R12 | M |
| 3.5 | Deutschen Analyzer profilieren, Eingabegleichheit prüfen | R13 | S |

### Abnahmekriterien (Gate vor der nächsten Evidenzrunde)

1. Alle drei Rottests grün **oder** mit Spezifikationsentscheidung und Ticket dokumentiert.
2. `append_always_sync` zeigt pro Append einen Sync-Syscall **und** eine Latenz auf dem Zielmedium, die zu dessen Flush-Verhalten passt (Größenordnung ≥ 50 µs auf NVMe/SSD).
3. Graph: Exponent der Insert-Zeit ≤ 1,2 über n = 1k…100k.
4. Messlauf: Swap = 0, Last < 1, Median-CV < 15 % für alle Benches, die in Entscheidungen zitiert werden.
5. Lauf vollständig: 0 PENDING, 0 TIMEOUT, Logs und `Cargo.lock`-Hash abgelegt, Arbeitsbaum clean.

---

## 10. Reproduktion

```bash
# Rotfälle einzeln
cargo test -p contextra --test deletion_e2e test_tdel_1 -- --nocapture
cargo test -p contextra --test wiring_matrix open_compliance_profile_succeeds_without_license -- --nocapture
cargo test -p contextra-engine --test tenant_index_persistence_reload \
  test_tenant_drop_collection_invalidates_cache_and_clears_data -- --nocapture

# db-Stress braucht das Feature
cargo test -p contextra-db --features experimental-diskann

# Custom-Main-Benches ohne Criterion-Flags
cargo bench -p contextra-vector --bench acorn_vs_post_filter
cargo bench -p contextra-vector --bench overfetch_selectivity

# Sync-Prüfung
findmnt -T "$TMPDIR"; ulimit -l
cargo bench -p contextra-durable-fs --no-run   # Binary-Pfad ermitteln
strace -f -c -e trace=fsync,fdatasync,sync_file_range \
  target/release/deps/fs_bench-<hash> --bench append_always_sync

# Ruhigere Messung
sudo swapoff -a
sudo cpupower frequency-set -g performance
taskset -c 2-5 cargo bench -p contextra-vector --bench distance_bench
```

---

## Anhang A — Auswertungsmethodik

- Quelle: `bench-…/data/bench__bench__*.json`, je Bench-ID drei Läufe (`sys_bench`: ein Lauf, weil nur zwei Benches Daten lieferten).
- „Mittel“ = Mittelwert der drei Lauf-Mittelwerte; „Median“ = Mittelwert der drei Lauf-Mediane (Criterion-Punktschätzer).
- „CV“ = Variationskoeffizient (Populationsstandardabweichung) der drei Lauf-Mittelwerte. Er misst die **Reproduzierbarkeit zwischen Läufen**, nicht die Streuung innerhalb eines Laufs.
- „M/Md“ = Mittelwert/Median, Indikator für Ausreißer.
- Durchsatzwerte: aus `tp_elems`/`tp_bytes` und dem Mittelwert berechnet. Bei WAL und LSM sind die Elementzahlen je Iteration gleich der Producer- bzw. Writer-Zahl.
- Die Analyse wurde ohne Neuausführung erstellt (kein Rust-Toolchain im Analyse-Sandbox). Alle Quelltextbehauptungen stammen aus dem Stand `HEAD` (`c93788a02`), der gegenüber `ff2c2a41c` nur die Evidenz hinzufügt; Änderungen des dirty Arbeitsbaums der Messung sind unbekannt.

## Anhang B — Vollständige Kennzahlen je Bench-Target

### `checkpoint__checkpoint_bench`

| Benchmark | Läufe | Mittel | Median | CV | M/Md | Durchsatz |
|---|---:|---:|---:|---:|---:|---|
| `checkpoint_rollback/restore_checkpoint` | 3 | 7.64µs | 9.11µs | 81% | 0.84 |  |
| `checkpoint_creation_latency/create_checkpoint_size_kb/100` | 3 | 273.31µs | 258.12µs | 6% | 1.06 |  |
| `checkpoint_creation_latency/create_checkpoint_size_kb/1` | 3 | 14.15µs | 13.17µs | 8% | 1.07 |  |
| `checkpoint_creation_latency/create_checkpoint_size_kb/10` | 3 | 61.71µs | 36.05µs | 61% | 1.71 |  |
| `concurrent_checkpoint_throughput/concurrent_writers/100` | 3 | 1.39ms | 1.29ms | 4% | 1.08 | 0.07Melem/s |
| `concurrent_checkpoint_throughput/concurrent_writers/1` | 3 | 44.54µs | 42.75µs | 6% | 1.04 | 0.02Melem/s |
| `concurrent_checkpoint_throughput/concurrent_writers/10` | 3 | 178.33µs | 166.38µs | 2% | 1.07 | 0.06Melem/s |
| `checkpoint_cache_latency/cache_hit_read` | 3 | 262.2ns | 160.6ns | 24% | 1.63 |  |
| `checkpoint_cache_latency/cache_miss_read` | 3 | 28.91µs | 31.33µs | 92% | 0.92 |  |

### `crypto__crypto_benchmarks`

| Benchmark | Läufe | Mittel | Median | CV | M/Md | Durchsatz |
|---|---:|---:|---:|---:|---:|---|
| `hmac_sha256_integrity_key_derivation` | 3 | 468.7ns | 318.6ns | 47% | 1.47 |  |
| `hkdf_key_derivation_latency` | 3 | 2.98µs | 1.96µs | 19% | 1.52 |  |
| `aes_256_gcm_siv_encrypt/1024` | 3 | 2.47µs | 1.89µs | 34% | 1.31 | 395MiB/s |
| `aes_256_gcm_siv_encrypt/1048576` | 3 | 2.16ms | 1.65ms | 4% | 1.31 | 462MiB/s |
| `aes_256_gcm_siv_encrypt/16777216` | 3 | 39.55ms | 24.90ms | 26% | 1.59 | 405MiB/s |
| `aes_256_gcm_siv_encrypt/65536` | 3 | 134.12µs | 89.38µs | 34% | 1.50 | 466MiB/s |
| `aes_256_gcm_siv_decrypt/1024` | 3 | 6.28µs | 6.53µs | 81% | 0.96 | 155MiB/s |
| `aes_256_gcm_siv_decrypt/1048576` | 3 | 3.13ms | 1.58ms | 50% | 1.98 | 319MiB/s |
| `aes_256_gcm_siv_decrypt/16777216` | 3 | 45.07ms | 32.89ms | 0% | 1.37 | 355MiB/s |
| `aes_256_gcm_siv_decrypt/65536` | 3 | 258.53µs | 262.38µs | 51% | 0.99 | 242MiB/s |

### `crypto__deletion_proof_latency_bench`

| Benchmark | Läufe | Mittel | Median | CV | M/Md | Durchsatz |
|---|---:|---:|---:|---:|---:|---|
| `deletion_proof_full_issuance_latency/100` | 3 | 55.53µs | 60.21µs | 79% | 0.92 |  |
| `deletion_proof_full_issuance_latency/1000000` | 3 | 1.23s | 1.04s | 11% | 1.18 |  |
| `deletion_proof_full_issuance_latency/1` | 3 | 6.78µs | 4.33µs | 27% | 1.57 |  |
| `deletion_proof_full_issuance_latency/10000` | 3 | 3.06ms | 2.41ms | 30% | 1.27 |  |
| `deletion_proof_creation_latency/100` | 3 | 46.30µs | 49.37µs | 91% | 0.94 |  |
| `deletion_proof_creation_latency/1000000` | 3 | 1.06s | 952.30ms | 10% | 1.11 |  |
| `deletion_proof_creation_latency/1` | 3 | 1.52µs | 859.0ns | 11% | 1.77 |  |
| `deletion_proof_creation_latency/10000` | 3 | 4.32ms | 2.56ms | 58% | 1.69 |  |
| `deletion_proof_verification_latency/100` | 3 | 1.36µs | 526.7ns | 36% | 2.58 |  |
| `deletion_proof_verification_latency/1000000` | 3 | 1.45µs | 537.3ns | 10% | 2.69 |  |
| `deletion_proof_verification_latency/1` | 3 | 576.9ns | 563.5ns | 5% | 1.02 |  |
| `deletion_proof_verification_latency/10000` | 3 | 528.8ns | 528.4ns | 2% | 1.00 |  |

### `durable-fs__fs_bench`

| Benchmark | Läufe | Mittel | Median | CV | M/Md | Durchsatz |
|---|---:|---:|---:|---:|---:|---|
| `journal_append/append_always_sync` | 3 | 2.64µs | 2.62µs | 3% | 1.01 |  |
| `journal_append/append_manual_sync` | 3 | 11.33µs | 8.08µs | 35% | 1.40 |  |

### `graph__binary_edge_regression`

| Benchmark | Läufe | Mittel | Median | CV | M/Md | Durchsatz |
|---|---:|---:|---:|---:|---:|---|
| `binary_edge_regression/binary_edge_lookup/n=1000_e=3000` | 3 | 231.2ns | 227.7ns | 24% | 1.02 |  |
| `binary_edge_regression/binary_edge_lookup/n=5000_e=15000` | 3 | 78.9ns | 43.9ns | 14% | 1.80 |  |
| `binary_edge_regression/hyperedge_2ary_insert/n=1000_e=3000` | 3 | 656.46ms | 528.20ms | 4% | 1.24 |  |
| `binary_edge_regression/hyperedge_2ary_insert/n=5000_e=15000` | 3 | 27.25s | 26.90s | 1% | 1.01 |  |
| `binary_edge_regression/hyperedge_2ary_lookup/n=1000_e=3000` | 3 | 295.9ns | 200.0ns | 22% | 1.48 |  |
| `binary_edge_regression/hyperedge_2ary_lookup/n=5000_e=15000` | 3 | 327.5ns | 205.1ns | 23% | 1.60 |  |
| `binary_edge_regression/binary_edge_insert/n=1000_e=3000` | 3 | 369.51ms | 310.53ms | 2% | 1.19 |  |
| `binary_edge_regression/binary_edge_insert/n=5000_e=15000` | 3 | 17.82s | 17.51s | 2% | 1.02 |  |

### `graph__csr_traversal_bench`

| Benchmark | Läufe | Mittel | Median | CV | M/Md | Durchsatz |
|---|---:|---:|---:|---:|---:|---|
| `CSR_Traversal/bfs_2hop_with_pending/n=10000_e=30000_p=100` | 3 | 158.6ns | 90.6ns | 5% | 1.75 |  |
| `CSR_Traversal/bfs_2hop_with_pending/n=1000_e=3000_p=100` | 3 | 276.6ns | 284.6ns | 84% | 0.97 |  |
| `CSR_Traversal/bfs_2hop/n=1000_e=3000` | 3 | 228.7ns | 157.7ns | 48% | 1.45 |  |
| `CSR_Traversal/bfs_2hop/n=10000_e=30000` | 3 | 163.1ns | 95.2ns | 9% | 1.71 |  |
| `CSR_Traversal/get_neighbors/n=1000_e=3000` | 3 | 107.6ns | 75.0ns | 22% | 1.43 |  |
| `CSR_Traversal/get_neighbors/n=10000_e=30000` | 3 | 80.0ns | 77.4ns | 7% | 1.03 |  |

### `mvcc__mvcc_bench`

| Benchmark | Läufe | Mittel | Median | CV | M/Md | Durchsatz |
|---|---:|---:|---:|---:|---:|---|
| `ssi_commit_throughput` | 3 | 616.6ns | 695.0ns | 79% | 0.89 |  |
| `seq_log_entry_is_visible_o1` | 3 | 7.3ns | 10.1ns | 52% | 0.73 |  |
| `ssi_validation_by_read_set_size/validate_disjoint/100` | 3 | 20.86µs | 19.03µs | 67% | 1.10 |  |
| `ssi_validation_by_read_set_size/validate_disjoint/1000` | 3 | 334.53µs | 352.49µs | 93% | 0.95 |  |
| `ssi_validation_by_read_set_size/validate_disjoint/10` | 3 | 1.15µs | 539.6ns | 63% | 2.13 |  |
| `snapshot_registry_register_drop/register_and_drop/100000` | 3 | 3.45µs | 3.20µs | 38% | 1.08 |  |
| `snapshot_registry_register_drop/register_and_drop/1000` | 3 | 2.77µs | 3.13µs | 52% | 0.89 |  |
| `snapshot_registry_register_drop/register_and_drop/10` | 3 | 3.09µs | 3.08µs | 65% | 1.00 |  |
| `snapshot_registry_min_active/min_active_seqno/100000` | 3 | 3.9ns | 3.3ns | 75% | 1.20 |  |
| `snapshot_registry_min_active/min_active_seqno/1000` | 3 | 2.4ns | 3.1ns | 81% | 0.77 |  |
| `snapshot_registry_min_active/min_active_seqno/10` | 3 | 1.2ns | 1.0ns | 26% | 1.23 |  |

### `rank__rank_bench`

| Benchmark | Läufe | Mittel | Median | CV | M/Md | Durchsatz |
|---|---:|---:|---:|---:|---:|---|
| `rank_calibration/isotonic_lookup` | 3 | 8.5ns | 5.3ns | 21% | 1.61 |  |
| `rank_calibration/calibrate_score_isotonic` | 3 | 324.9ns | 165.1ns | 61% | 1.97 |  |
| `rank_calibration/platt_predict` | 3 | 10.6ns | 8.2ns | 18% | 1.29 |  |
| `rank_calibration/calibrate_score_platt` | 3 | 19.0ns | 11.4ns | 56% | 1.66 |  |
| `rank_fusion/reciprocal_rank_fusion_2x100` | 3 | 73.71µs | 61.50µs | 19% | 1.20 |  |
| `rank_fusion/weighted_reciprocal_rank_fusion_2x100` | 3 | 326.70µs | 318.66µs | 68% | 1.03 |  |
| `rank_fusion/rrf_fuse/4lists_10000docs` | 3 | 18.94ms | 18.45ms | 3% | 1.03 |  |
| `rank_fusion/rrf_fuse/2lists_100docs` | 3 | 209.88µs | 195.34µs | 54% | 1.07 |  |
| `rank_fusion/rrf_fuse/8lists_10000docs` | 3 | 29.47ms | 28.82ms | 1% | 1.02 |  |
| `rank_fusion/rrf_fuse/4lists_1000docs` | 3 | 2.14ms | 905.02µs | 50% | 2.36 |  |
| `rank_fusion/rrf_fuse/8lists_1000docs` | 3 | 2.42ms | 1.58ms | 6% | 1.53 |  |
| `rank_fusion/rrf_fuse/8lists_100docs` | 3 | 162.90µs | 156.95µs | 7% | 1.04 |  |
| `rank_fusion/rrf_fuse/4lists_100docs` | 3 | 337.73µs | 299.28µs | 54% | 1.13 |  |
| `rank_fusion/rrf_fuse/2lists_10000docs` | 3 | 15.73ms | 15.58ms | 4% | 1.01 |  |
| `rank_fusion/rrf_fuse/2lists_1000docs` | 3 | 853.86µs | 634.84µs | 26% | 1.35 |  |

### `simd__simd_bench`

| Benchmark | Läufe | Mittel | Median | CV | M/Md | Durchsatz |
|---|---:|---:|---:|---:|---:|---|
| `distance_comparison/euclidean_f32_scalar_autovec/384` | 3 | 508.1ns | 406.6ns | 25% | 1.25 | 755.79Melem/s |
| `distance_comparison/euclidean_f32_scalar_autovec/1024` | 3 | 2.47µs | 3.45µs | 80% | 0.72 | 415.04Melem/s |
| `distance_comparison/euclidean_f32_scalar_autovec/768` | 3 | 1.13µs | 802.9ns | 26% | 1.41 | 678.44Melem/s |
| `distance_comparison/euclidean_f32_scalar_autovec/128` | 3 | 291.8ns | 381.8ns | 85% | 0.76 | 438.70Melem/s |
| `distance_comparison/euclidean_sq_u8_own_simd/384` | 3 | 216.1ns | 218.9ns | 49% | 0.99 | 1777.18Melem/s |
| `distance_comparison/euclidean_sq_u8_own_simd/1024` | 3 | 380.8ns | 360.3ns | 9% | 1.06 | 2689.01Melem/s |
| `distance_comparison/euclidean_sq_u8_own_simd/768` | 3 | 276.5ns | 222.3ns | 28% | 1.24 | 2777.16Melem/s |
| `distance_comparison/euclidean_sq_u8_own_simd/128` | 3 | 45.2ns | 51.1ns | 61% | 0.88 | 2831.26Melem/s |
| `distance_comparison/dot_product_f32_scalar_autovec/384` | 3 | 389.8ns | 372.4ns | 3% | 1.05 | 985.10Melem/s |
| `distance_comparison/dot_product_f32_scalar_autovec/1024` | 3 | 3.29µs | 1.18µs | 20% | 2.80 | 311.27Melem/s |
| `distance_comparison/dot_product_f32_scalar_autovec/768` | 3 | 828.8ns | 777.3ns | 3% | 1.07 | 926.64Melem/s |
| `distance_comparison/dot_product_f32_scalar_autovec/128` | 3 | 109.4ns | 106.8ns | 1% | 1.02 | 1170.33Melem/s |
| `distance_comparison/cosine_f32_simsimd/384` | 3 | 162.5ns | 120.0ns | 20% | 1.35 | 2362.82Melem/s |
| `distance_comparison/cosine_f32_simsimd/1024` | 3 | 919.3ns | 853.0ns | 91% | 1.08 | 1113.90Melem/s |
| `distance_comparison/cosine_f32_simsimd/768` | 3 | 319.8ns | 210.9ns | 16% | 1.52 | 2401.23Melem/s |
| `distance_comparison/cosine_f32_simsimd/128` | 3 | 77.6ns | 52.5ns | 29% | 1.48 | 1649.86Melem/s |
| `distance_comparison/dot_product_f32_own_simd/384` | 3 | 151.1ns | 91.0ns | 42% | 1.66 | 2540.83Melem/s |
| `distance_comparison/dot_product_f32_own_simd/1024` | 3 | 546.3ns | 347.7ns | 55% | 1.57 | 1874.28Melem/s |
| `distance_comparison/dot_product_f32_own_simd/768` | 3 | 322.9ns | 181.1ns | 63% | 1.78 | 2378.15Melem/s |
| `distance_comparison/dot_product_f32_own_simd/128` | 3 | 83.4ns | 95.9ns | 73% | 0.87 | 1535.33Melem/s |
| `distance_comparison/euclidean_f32_bytes_own_simd/384` | 3 | 141.2ns | 87.6ns | 21% | 1.61 | 2720.14Melem/s |
| `distance_comparison/euclidean_f32_bytes_own_simd/1024` | 3 | 275.5ns | 246.2ns | 10% | 1.12 | 3716.37Melem/s |
| `distance_comparison/euclidean_f32_bytes_own_simd/768` | 3 | 240.4ns | 188.1ns | 18% | 1.28 | 3194.72Melem/s |
| `distance_comparison/euclidean_f32_bytes_own_simd/128` | 3 | 33.3ns | 32.3ns | 4% | 1.03 | 3846.07Melem/s |
| `distance_comparison/cosine_f32_scalar_autovec/384` | 3 | 1.49µs | 1.44µs | 46% | 1.03 | 258.17Melem/s |
| `distance_comparison/cosine_f32_scalar_autovec/1024` | 3 | 3.11µs | 3.63µs | 90% | 0.86 | 329.66Melem/s |
| `distance_comparison/cosine_f32_scalar_autovec/768` | 3 | 1.28µs | 941.8ns | 21% | 1.36 | 601.01Melem/s |
| `distance_comparison/cosine_f32_scalar_autovec/128` | 3 | 208.9ns | 158.3ns | 16% | 1.32 | 612.76Melem/s |
| `distance_comparison/cosine_f32_bytes_own_simd/384` | 3 | 226.3ns | 248.0ns | 75% | 0.91 | 1696.96Melem/s |
| `distance_comparison/cosine_f32_bytes_own_simd/1024` | 3 | 531.3ns | 263.9ns | 31% | 2.01 | 1927.31Melem/s |
| `distance_comparison/cosine_f32_bytes_own_simd/768` | 3 | 287.9ns | 201.0ns | 21% | 1.43 | 2667.88Melem/s |
| `distance_comparison/cosine_f32_bytes_own_simd/128` | 3 | 92.9ns | 48.1ns | 61% | 1.93 | 1378.51Melem/s |
| `distance_comparison/dot_product_f32_bytes_own_simd/384` | 3 | 107.9ns | 84.9ns | 15% | 1.27 | 3559.08Melem/s |
| `distance_comparison/dot_product_f32_bytes_own_simd/1024` | 3 | 835.3ns | 734.9ns | 62% | 1.14 | 1225.85Melem/s |
| `distance_comparison/dot_product_f32_bytes_own_simd/768` | 3 | 373.1ns | 394.0ns | 70% | 0.95 | 2058.17Melem/s |
| `distance_comparison/dot_product_f32_bytes_own_simd/128` | 3 | 136.0ns | 146.2ns | 37% | 0.93 | 941.43Melem/s |
| `distance_comparison/cosine_f32_own_simd/384` | 3 | 369.4ns | 231.2ns | 29% | 1.60 | 1039.49Melem/s |
| `distance_comparison/cosine_f32_own_simd/1024` | 3 | 1.06µs | 891.7ns | 27% | 1.19 | 966.97Melem/s |
| `distance_comparison/cosine_f32_own_simd/768` | 3 | 371.8ns | 208.5ns | 14% | 1.78 | 2065.52Melem/s |
| `distance_comparison/cosine_f32_own_simd/128` | 3 | 155.2ns | 53.8ns | 51% | 2.88 | 824.89Melem/s |
| `distance_comparison/dot_product_f32_simsimd/384` | 3 | 126.1ns | 80.9ns | 4% | 1.56 | 3045.01Melem/s |
| `distance_comparison/dot_product_f32_simsimd/1024` | 3 | 234.8ns | 227.9ns | 2% | 1.03 | 4360.72Melem/s |
| `distance_comparison/dot_product_f32_simsimd/768` | 3 | 661.5ns | 892.5ns | 54% | 0.74 | 1160.95Melem/s |
| `distance_comparison/dot_product_f32_simsimd/128` | 3 | 71.5ns | 31.2ns | 55% | 2.29 | 1789.26Melem/s |
| `distance_comparison/dot_product_u8_own_simd/384` | 3 | 51.0ns | 36.4ns | 38% | 1.40 | 7529.50Melem/s |
| `distance_comparison/dot_product_u8_own_simd/1024` | 3 | 226.0ns | 221.8ns | 39% | 1.02 | 4530.65Melem/s |
| `distance_comparison/dot_product_u8_own_simd/768` | 3 | 246.1ns | 190.5ns | 18% | 1.29 | 3120.33Melem/s |
| `distance_comparison/dot_product_u8_own_simd/128` | 3 | 73.9ns | 82.8ns | 59% | 0.89 | 1731.13Melem/s |
| `distance_comparison/euclidean_f32_own_simd/384` | 3 | 242.5ns | 222.0ns | 54% | 1.09 | 1583.55Melem/s |
| `distance_comparison/euclidean_f32_own_simd/1024` | 3 | 570.8ns | 758.7ns | 77% | 0.75 | 1793.97Melem/s |
| `distance_comparison/euclidean_f32_own_simd/768` | 3 | 489.7ns | 579.0ns | 68% | 0.85 | 1568.22Melem/s |
| `distance_comparison/euclidean_f32_own_simd/128` | 3 | 108.4ns | 115.0ns | 68% | 0.94 | 1181.31Melem/s |
| `distance_comparison/euclidean_f32_simsimd/384` | 3 | 136.0ns | 86.2ns | 28% | 1.58 | 2822.51Melem/s |
| `distance_comparison/euclidean_f32_simsimd/1024` | 3 | 739.3ns | 738.5ns | 50% | 1.00 | 1385.17Melem/s |
| `distance_comparison/euclidean_f32_simsimd/768` | 3 | 186.5ns | 172.3ns | 6% | 1.08 | 4118.14Melem/s |
| `distance_comparison/euclidean_f32_simsimd/128` | 3 | 104.5ns | 109.8ns | 75% | 0.95 | 1225.35Melem/s |

### `store__block_cache_bench`

| Benchmark | Läufe | Mittel | Median | CV | M/Md | Durchsatz |
|---|---:|---:|---:|---:|---:|---|
| `BlockCache_MultiThreaded_HotSet/readers_8_threads` | 3 | 82.58µs | 80.13µs | 4% | 1.03 |  |
| `BlockCache_MultiThreaded_HotSet/readers_16_threads` | 3 | 133.33µs | 129.98µs | 11% | 1.03 |  |
| `BlockCache_MultiThreaded_HotSet/readers_32_threads` | 3 | 226.40µs | 213.16µs | 11% | 1.06 |  |

### `store__lsm_concurrency_bench`

| Benchmark | Läufe | Mittel | Median | CV | M/Md | Durchsatz |
|---|---:|---:|---:|---:|---:|---|
| `LSM_Concurrent_Commits/tps_writers/16` | 3 | 297.42ms | 297.12ms | 0% | 1.00 | 0.01Melem/s |
| `LSM_Concurrent_Commits/tps_writers/1` | 3 | 286.17ms | 286.20ms | 0% | 1.00 | 0.00Melem/s |
| `LSM_Concurrent_Commits/tps_writers/4` | 3 | 289.56ms | 289.52ms | 0% | 1.00 | 0.00Melem/s |
| `LSM_Concurrent_Commits/tps_writers/32` | 3 | 307.05ms | 306.65ms | 1% | 1.00 | 0.01Melem/s |
| `LSM_Compaction_Extreme_Load/50k_puts_large_values_under_compaction` | 3 | 75.23s | 74.32s | 1% | 1.01 | 0.00Melem/s |

### `store__memtable_bench`

| Benchmark | Läufe | Mittel | Median | CV | M/Md | Durchsatz |
|---|---:|---:|---:|---:|---:|---|
| `MemTable Concurrent Puts/old_first_byte_sharding` | 3 | 60.18ms | 31.82ms | 12% | 1.89 |  |
| `MemTable Concurrent Puts/new_full_key_blake3_sharding` | 3 | 5.51ms | 3.33ms | 6% | 1.65 |  |

### `store__redb_comparative_bench`

| Benchmark | Läufe | Mittel | Median | CV | M/Md | Durchsatz |
|---|---:|---:|---:|---:|---:|---|
| `random_read/contextra_store_random_read` | 3 | 2.22µs | 1.29µs | 26% | 1.72 |  |
| `random_read/redb_random_read` | 3 | 2.22µs | 1.49µs | 20% | 1.49 |  |
| `mixed_workload/contextra_store_mixed_workload` | 3 | 52.06ms | 51.24ms | 2% | 1.02 |  |
| `mixed_workload/redb_mixed_workload` | 3 | 1.75ms | 1.12ms | 30% | 1.56 |  |
| `range_scan/redb_range_scan` | 3 | 70.24µs | 55.78µs | 28% | 1.26 |  |
| `range_scan/contextra_store_range_scan` | 3 | 446.89µs | 261.76µs | 11% | 1.71 |  |
| `sequential_write/contextra_store_sequential_write` | 3 | 1.09s | 991.99ms | 4% | 1.10 |  |
| `sequential_write/redb_sequential_write` | 3 | 55.55ms | 42.61ms | 24% | 1.30 |  |

### `store__sstable_bench`

| Benchmark | Läufe | Mittel | Median | CV | M/Md | Durchsatz |
|---|---:|---:|---:|---:|---:|---|
| `sstable_scan/sequential_scan/5000` | 3 | 774.83µs | 360.35µs | 57% | 2.15 | 615MiB/s |
| `sstable_build/streaming_build/5000` | 3 | 6.74ms | 4.88ms | 41% | 1.38 | 71MiB/s |
| `sstable_lookups/point_lookup_without_cache` | 3 | 37.32µs | 27.98µs | 35% | 1.33 |  |
| `sstable_lookups/point_lookup_with_cache` | 3 | 2.20µs | 2.93µs | 74% | 0.75 |  |

### `store__wal_bench`

| Benchmark | Läufe | Mittel | Median | CV | M/Md | Durchsatz |
|---|---:|---:|---:|---:|---:|---|
| `WAL_Encryption/batch_preparation/128` | 3 | 1.03ms | 624.27µs | 57% | 1.64 |  |
| `WAL_Encryption/batch_preparation/8` | 3 | 1.08ms | 1.27ms | 74% | 0.85 |  |
| `WAL_Encryption/batch_preparation/32` | 3 | 1.67ms | 2.14ms | 50% | 0.78 |  |
| `WAL_GroupCommit_Throughput/append_batch_concurrency/window_500us_producers_8` | 3 | 3.05ms | 3.31ms | 33% | 0.92 | 0.00Melem/s |
| `WAL_GroupCommit_Throughput/append_batch_concurrency/window_0us_producers_1` | 3 | 1.76ms | 1.60ms | 49% | 1.10 | 0.00Melem/s |
| `WAL_GroupCommit_Throughput/append_batch_concurrency/window_100us_producers_32` | 3 | 2.49ms | 1.99ms | 22% | 1.25 | 0.01Melem/s |
| `WAL_GroupCommit_Throughput/append_batch_concurrency/window_500us_producers_128` | 3 | 2.45ms | 2.45ms | 2% | 1.00 | 0.05Melem/s |
| `WAL_GroupCommit_Throughput/append_batch_concurrency/window_100us_producers_8` | 3 | 1.85ms | 1.83ms | 2% | 1.02 | 0.00Melem/s |
| `WAL_GroupCommit_Throughput/append_batch_concurrency/window_100us_producers_128` | 3 | 2.96ms | 2.13ms | 21% | 1.39 | 0.04Melem/s |
| `WAL_GroupCommit_Throughput/append_batch_concurrency/window_0us_producers_32` | 3 | 754.89µs | 743.36µs | 4% | 1.02 | 0.04Melem/s |
| `WAL_GroupCommit_Throughput/append_batch_concurrency/window_0us_producers_8` | 3 | 1.04ms | 695.42µs | 45% | 1.49 | 0.01Melem/s |
| `WAL_GroupCommit_Throughput/append_batch_concurrency/window_500us_producers_32` | 3 | 2.33ms | 2.31ms | 2% | 1.01 | 0.01Melem/s |
| `WAL_GroupCommit_Throughput/append_batch_concurrency/window_500us_producers_1` | 3 | 2.82ms | 3.10ms | 27% | 0.91 | 0.00Melem/s |
| `WAL_GroupCommit_Throughput/append_batch_concurrency/window_100us_producers_1` | 3 | 3.24ms | 3.92ms | 31% | 0.82 | 0.00Melem/s |
| `WAL_GroupCommit_Throughput/append_batch_concurrency/window_0us_producers_128` | 3 | 2.60ms | 2.99ms | 75% | 0.87 | 0.05Melem/s |

### `sys__sys_bench`

| Benchmark | Läufe | Mittel | Median | CV | M/Md | Durchsatz |
|---|---:|---:|---:|---:|---:|---|
| `durability/durable_flush_file_no_meta` | 1 | 211.9ns | 203.5ns | 0% | 1.04 |  |
| `durability/durable_flush_file_with_meta` | 1 | 1.67µs | 2.19µs | 0% | 0.76 |  |

### `testkit__testkit_bench`

| Benchmark | Läufe | Mittel | Median | CV | M/Md | Durchsatz |
|---|---:|---:|---:|---:|---:|---|
| `manual_clock_advance_and_read` | 3 | 8.4ns | 8.2ns | 2% | 1.02 |  |
| `fault_vfs_write_and_read` | 3 | 298.9ns | 151.4ns | 70% | 1.97 |  |

### `text__text_bench`

| Benchmark | Läufe | Mittel | Median | CV | M/Md | Durchsatz |
|---|---:|---:|---:|---:|---:|---|
| `bm25_score_term` | 3 | 15.6ns | 15.1ns | 3% | 1.03 |  |
| `german_morph_tokenizer_sample` | 3 | 114.85µs | 51.83µs | 48% | 2.22 |  |
| `analyzer_pipeline_short_de` | 3 | 92.03µs | 76.69µs | 31% | 1.20 |  |
| `analyzer_pipeline_short_en` | 3 | 2.40µs | 1.61µs | 25% | 1.49 |  |
| `analyzer_pipeline_long_de` | 3 | 12.50ms | 6.47ms | 7% | 1.93 |  |
| `default_tokenizer_sample` | 3 | 4.65µs | 3.28µs | 21% | 1.42 |  |
| `analyzer_pipeline_long_en` | 3 | 952.21µs | 1.07ms | 71% | 0.89 |  |

### `vector__distance_bench`

| Benchmark | Läufe | Mittel | Median | CV | M/Md | Durchsatz |
|---|---:|---:|---:|---:|---:|---|
| `Distances/dot_product_distance` | 3 | 3.96µs | 5.27µs | 80% | 0.75 |  |
| `Distances/euclidean_scalar` | 3 | 2.06µs | 1.67µs | 27% | 1.23 |  |
| `Distances/euclidean_distance` | 3 | 2.18µs | 1.68µs | 32% | 1.30 |  |
| `Distances/cosine_distance` | 3 | 5.47µs | 5.48µs | 56% | 1.00 |  |
| `Distances/dot_product_scalar` | 3 | 1.89µs | 1.58µs | 21% | 1.20 |  |
| `Distances/cosine_scalar` | 3 | 2.64µs | 1.97µs | 21% | 1.35 |  |

### `vector__distance_nan_impact_bench`

| Benchmark | Läufe | Mittel | Median | CV | M/Md | Durchsatz |
|---|---:|---:|---:|---:|---:|---|
| `distance_nan_impact/cosine_distance_direct` | 3 | 1.26µs | 1.08µs | 20% | 1.16 |  |
| `distance_nan_impact/compute_distance_no_nan_scan` | 3 | 4.41µs | 2.27µs | 49% | 1.94 |  |

### `vector__filtered_search_selectivity_bench`

| Benchmark | Läufe | Mittel | Median | CV | M/Md | Durchsatz |
|---|---:|---:|---:|---:|---:|---|
| `FilteredSearch_Selectivity/selectivity_05_percent` | 3 | 3.40ms | 4.65ms | 50% | 0.73 |  |
| `FilteredSearch_Selectivity/selectivity_50_percent` | 3 | 1.30ms | 1.55ms | 81% | 0.84 |  |
| `FilteredSearch_Selectivity/selectivity_01_percent` | 3 | 2.68ms | 2.91ms | 92% | 0.92 |  |
| `FilteredSearch_Selectivity/selectivity_20_percent` | 3 | 3.85ms | 4.23ms | 56% | 0.91 |  |

### `vector__hnsw_bench`

| Benchmark | Läufe | Mittel | Median | CV | M/Md | Durchsatz |
|---|---:|---:|---:|---:|---:|---|
| `HNSW_Insertion/insert_100_docs` | 3 | 11.20ms | 6.89ms | 16% | 1.62 | 0.01Melem/s |
| `HNSW_Search/search_k50` | 3 | 68.60µs | 46.44µs | 17% | 1.48 |  |
| `HNSW_Search/search_k10` | 3 | 50.46µs | 49.58µs | 2% | 1.02 |  |

### `vector__hnsw_delete_search_bench`

| Benchmark | Läufe | Mittel | Median | CV | M/Md | Durchsatz |
|---|---:|---:|---:|---:|---:|---|
| `HNSW_Delete_Search/search_0_percent_deletes` | 3 | 281.72µs | 209.67µs | 27% | 1.34 |  |
| `HNSW_Delete_Search/search_30_percent_deletes` | 3 | 495.61µs | 179.48µs | 31% | 2.76 |  |

### `vector__partial_rebuild_recall_bench`

| Benchmark | Läufe | Mittel | Median | CV | M/Md | Durchsatz |
|---|---:|---:|---:|---:|---:|---|
| `Partial_Rebuild_Recall_Regression_Curve/rebuild_region_recall_k10/30pct_deleted` | 3 | 14.05ms | 8.73ms | 8% | 1.61 |  |
| `Partial_Rebuild_Recall_Regression_Curve/rebuild_region_recall_k10/20pct_deleted` | 3 | 17.40ms | 9.34ms | 7% | 1.86 |  |
| `Partial_Rebuild_Recall_Regression_Curve/rebuild_region_recall_k10/10pct_deleted` | 3 | 18.67ms | 10.43ms | 6% | 1.79 |  |
| `Partial_Rebuild_Recall_Regression_Curve/rebuild_region_recall_k10/40pct_deleted` | 3 | 10.18ms | 6.92ms | 13% | 1.47 |  |

### `vector__sq8_bench`

| Benchmark | Läufe | Mittel | Median | CV | M/Md | Durchsatz |
|---|---:|---:|---:|---:|---:|---|
| `SQ8/asymmetric_dist_cosine` | 3 | 5.42µs | 6.76µs | 68% | 0.80 |  |
| `SQ8/symmetric_dist_cosine` | 3 | 17.27µs | 18.39µs | 36% | 0.94 |  |
| `SQ8/dequantize` | 3 | 8.55µs | 3.62µs | 45% | 2.36 |  |
| `SQ8/quantize` | 3 | 16.10µs | 10.66µs | 42% | 1.51 |  |

*Hinweis: `Melem/s` bei WAL/LSM/Checkpoint bezieht sich auf Producer- bzw. Writer-Zahl je Iteration (siehe Anhang A). Die Spalte „Läufe“ ist 3, außer bei `sys_bench` (1).*
