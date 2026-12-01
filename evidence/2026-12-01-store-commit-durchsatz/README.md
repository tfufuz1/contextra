# Evidenz: Store-Commit-Durchsatz (PR 1, WP-16 Rest / WP-2B Vorbedingung)

**Datum:** 01.12.2026 · **HEAD:** `868a64362` (Auftrag nannte `868a64362`; `CLAUDE.md` §5 nennt `d5fa77f` als Befund-HEAD, das ist eine Abweichung und wird hier so vermerkt) · **Paket:** `contextra-store` (Schreibzone `crates/contextra-store/**`), `contextra-mvcc` unverändert.

## 0. Status in einem Satz

PR 1 ist **nicht vollständig grün**: Die Ziele „fsync = 1 je Commit“ und „D-04 belegt“ sind erreicht. Die Abnahme „alle bestehenden Crash- und Fault-Injection-Tests grün“ ist **nicht** erfüllt, weil 17 Tests bereits am HEAD rot sind (Abschnitt 5). PR 2 (`CommitOrderGate`) wurde deshalb **nicht begonnen**, die Vorgabe „PR 2 erst nach grünem PR 1“ greift.

## 1. Messumgebung

| Merkmal | Wert | Klasse |
|---|---|---|
| Host | virtuelle Maschine, **2 vCPU**, 8 GB RAM (Auftrag: 1 vCPU, 3 GB) | Befund zur Umgebung |
| Toolchain | rustc/cargo 1.89.0 über conda-forge (micromamba 2.9.0) | – |
| Dateisystem der Messung | ext4 auf `/dev/vda` (virtio-Blockgerät), `require_real_fsync()` bestanden | Medium real, Latenz nicht gate-tauglich |
| fsync-Median (Python-Probe, 4 KiB, 200 Schreibvorgänge) | 127 µs | orientierend |
| fsync-Anteil im Commit (Stufen-Probe) | 211–219 µs, 71–73 % der Commit-Zeit | orientierend |
| Spezifikation: fsync 4,6 ms | andere Maschine, nicht reproduziert | – |

Hinweis zur Klassifikation (D-03): Absolute Zeiten sind **orientierend**. Verhältnisse zweier Messungen **in derselben Sitzung** und Zählwerte (Syscalls, Allokationen, Batchgrößen) sind **belastbar** für diesen Host.

## 2. Ergebnisse

### 2.1 Syscalls je Commit (belastbar)

Zählung: `strace -f -c -e trace=fsync,fdatasync` über `examples/commit_path_counts.rs`, Differenz zweier Läufe.

| Lauf | fsync | fdatasync | Befund |
|---|---|---|---|
| Setup (0 Commits) | 13 | 2 | Öffnen, Segment- und Manifestanlage |
| 1 Commit | 14 | 2 | |
| 101 Commits (1 Writer) | 114 | 2 | **(114 − 13) / 101 = 1,00 fsync je Commit, 0 fdatasync** |
| 32 Writer × 4 Commits (128) | 18 (3 Läufe identisch) | 2 | **5 fsync für 128 Commits = 25,6 Commits je fsync** |

Ergebnis: Der Regelpfad enthält **keine** Verzeichnis- oder Manifest-Syncs. Das Ziel „genau 1 fsync je WAL-Commit“ ist im Einzel-Writer-Fall erreicht. Die Gruppenbildung ist bei 32 Writern stabil (25,6 Commits je fsync).

### 2.2 Allokationen je Commit (belastbar, valgrind DHAT)

Zählung über `examples/commit_path_counts.rs` (Debug-Build), Differenz N=101 gegen N=1.

- Gesamt: **≈ 45,7 Blöcke und ≈ 7,98 KB je Einzel-Commit.**
- Größte Posten (Bytes je Commit): geboxte Commit-Future 2 232 B (Trait-Signatur, Handoff H-5), `tx_buffer`-Index `IndexOp`-Vec 1 024 B (mvcc, nicht in Zone), Payload-Vec 512 B (`prepare_append_payload`), `WalFile::write_all` Kopie 329 B, `WalEntry::to_bytes` 329 B, zwei `spawn_blocking`-Task-Zellen je 256 B.

### 2.3 Range-Scan-Allokationen (belastbar, DHAT)

Zählung über `examples/scan_path_counts.rs`, je Scan 500 Einträge.

| Stand | Bytes je Scan | Blöcke je Scan |
|---|---|---|
| vor Änderung | 267 680 | 1 097 |
| nach Vorreservierung von `results` | 242 623 (−9,4 %) | 1 089,8 |

Von den ca. 1 090 Blöcken je Scan entfallen **1 000** auf die zwei `to_vec()`-Kopien je Eintrag in `scan`/`scan_bounded` (`read.rs`). Sie sind durch den Rückgabetyp `Vec<(Vec<u8>, Vec<u8>)>` des `StorageEngine`-Traits erzwungen (`contextra-ports/src/storage.rs:242`). Die BTreeMap-Zusammenführung verursacht nur ca. 80 Blöcke je Scan.

### 2.4 Zeiten (orientierend, Verhältnisse belastbar)

Release-Build, `BENCH_DATA_DIR` auf ext4 (`/dev/vda`), Criterion mit `--warm-up-time 2 --measurement-time 15..20 --sample-size 10`. Intervalle sind die Criterion-Grenzen der Probe.

| Benchmark | contextra | redb | Verhältnis (belastbar) | Spezifikationswert |
|---|---|---|---|---|
| `sequential_write` (100 Tx à 100 Puts) | 86,0 ms [84,0; 89,2] | 68,4 ms [66,4; 69,6] | **1,26×** | 19,6× (tmpfs, ungültig) |
| `mixed_workload` | 7,04 ms [6,86; 7,18] | 4,18 ms [4,02; 4,36] | **1,68×** | 29,7× (tmpfs, ungültig) |
| `random_read` | 0,72 µs [0,68; 0,76] | 0,89 µs [0,85; 0,96] | **0,81×** (schneller) | 1,0× |
| `range_scan` vor Änderung | 133,5 µs [127,4; 138,3] | 39,6 µs [35,7; 42,8] | 3,37× | 6,4× |
| `range_scan` nach Vorreservierung | 132,4 µs [129,1; 136,8] | 42,1 µs [40,2; 43,3] | **3,15×** | – |

Einzel-Put-Commit (`lsm_commit_probe`, 1 000 Commits, 3 Läufe): Mittel 294,5–299,8 µs je Commit. Anteile: `flusher_fsync` 71,5–73,0 %, `wal_ack` 95,7 % (umfasst den fsync), `flusher_write` 11,1–12,1 %, `prepare` 2,3 %, `flusher_window_wait` 0,15 µs.

Interpretation:
- Die Lücke „19,6× / 29,7×“ stammt aus dem tmpfs-Lauf, der laut D-03 ungültig ist. Auf dem echten Medium liegt sie bei **1,26× / 1,68×**, also innerhalb des Zielwerts „≤ 3× redb“ aus WP-16.
- Der Range-Scan liegt mit 3,15× knapp über dieser Schwelle. Die Ursache liegt im API-Rückgabetyp (2.3), nicht im Merge. Ohne Änderung an `contextra-ports` ist die Lücke im Store nicht schließbar (Handoff H-4).
- Der Einzel-Commit wird zu 71 % vom fsync bestimmt. Software-Optimierungen am Commit-Pfad können daher nur wenige Prozent bewegen.

### 2.5 D-04: Flusher-Sammelfenster (belastbar, Mutation nachgewiesen)

- Befund im Code: `wal/flusher.rs` betritt das Sammelfenster nur bei `batch_window_micros > 0 && has_more_in_flight(guards)`. `LsmConfig::default()` setzt `wal_flusher_window_micros: Some(0)`, das Fenster ist im Standardpfad also ohnehin aus (Stufe `flusher_window_wait` = 0,15 µs).
- Neuer Test `tests/commit_flusher_window_single_writer.rs`: Fenster 5 s, Commit muss in 2 s fertig sein.
  - **Mit D-04 (HEAD + Änderung): grün**, 0,01 s.
  - **Ohne D-04 (Bedingung temporär entfernt): rot**, `panicked at tests/commit_flusher_window_single_writer.rs:31:14`, nach 2,15 s. Die Datei wurde danach aus einer Sicherung wiederhergestellt und stimmt mit dem Stand vor der Mutation überein.
- Einordnung von N-12: Die Aussage „unbedingter 100-µs-Timer auf jedem Commit“ gilt nur für Aufrufer, die `WalFlusherConfig::default()` direkt verwenden. Für `LsmConfig::default()` (Benchmarks) greift sie nicht. Die Ursache 1 aus WP-16 ist für den Standardpfad damit **widerlegt**, D-04 bleibt für die anderen Aufrufer wirksam.

## 3. Durchgeführte Änderungen (je Datei ein Satz)

- `benches/redb_comparative_bench.rs`: Messverzeichnis ist `BENCH_DATA_DIR` oder `target/bench-fsync-probe`, nie das Standard-TMPDIR; `require_real_fsync()` bricht ab, wenn das Medium kein echtes Blockgerät ist; protokolliert `durability_mode` und Verschlüsselung.
- `benches/lsm_commit_probe_bench.rs`: dieselbe Messverzeichnis-Regel, `require_real_fsync()` fail-closed, `TempDir` je Iteration im Messverzeichnis.
- `benches/lsm_concurrency_bench.rs`: `LSM_Compaction_Extreme_Load` (75 s je Iteration) läuft nur mit `CONTEXTRA_BENCH_NIGHTLY=1`.
- `src/lsm/ops/read.rs`: `scan` und `scan_bounded` reservieren die Ergebnis-Kapazität vor (−9,4 % Bytes je Scan, Zeitwirkung innerhalb des Rauschens).
- `tests/commit_flusher_window_single_writer.rs` (neu): D-04-Regressionstest, rot ohne, grün mit Fix (Abschnitt 2.5).
- `examples/commit_path_counts.rs` (neu): Zählsonde für Commits (strace/DHAT), nur sichere Rust-Konstrukte.
- `examples/scan_path_counts.rs` (neu): Zählsonde für Range-Scans (DHAT).
- `tools/dhat_blocks.py` (neu, unter dieser Evidenz): Auswertung der DHAT-JSON je Stelle.
- `STATUS.md`, `PLAN.md`: WP-16 auf PARTIAL, WP-2B-S2 auf BLOCKED, V-21, H-4, H-5, Testlauf-Befund.

Verworfen (gemessen oder begründet, nicht umgesetzt):
- **Kopie in `WalFile::write_all` entfernen** (329 B je Commit): Wirkung unter 1 µs von ca. 295 µs. Eingriff in den Flusher-Fehlerpfad mit Poison-Semantik steht nicht im Verhältnis.
- **write + fsync in einem `spawn_blocking`-Hop zusammenlegen**: würde Fehlerzuordnung (`WriteFailed` gegen `FsyncFailed`) und Fault-Injection-Reihenfolge verändern. Ohne zusätzliche Crash-Tests nicht vertretbar, und der Nutzen liegt ebenfalls im einstelligen Prozentbereich.
- **Änderung am Rückgabetyp des Range-Scans**: liegt in `contextra-ports`, außerhalb der Zone (H-4).

## 4. Nicht ausgeführt (ehrlich getrennt)

- **Clippy** (`cargo clippy -p contextra-store --all-targets`): bricht in `contextra-crypto` (lib, 12 Fehler `indexing may panic`) ab, daher werden die Store-Lints gar nicht geprüft. Außerhalb der Zone (HANDOFF H-6). Die geänderten Dateien enthalten kein neues Indexieren, kein `unwrap`/`expect` im Produktionscode und kein `unsafe`.
- **Heap-Zählung mit eigenem `#[global_allocator]`**: nicht möglich, weil `unsafe` im Store verboten ist. Ersatz: valgrind DHAT.
- **perf/samply**: nicht installiert. Ersatz: Stufenzähler der Commit-Probe und DHAT.
- **Verschlüsselte Vergleichs-ID** (`encryption_passphrase` gesetzt) im redb-Vergleich: nicht gemessen. Der Bench protokolliert nur den Zustand.
- **Nightly `LSM_Compaction_Extreme_Load`** (75 s je Iteration): nicht gelaufen.
- **Zeitmessung bei 32 Writern**: nur Zählwerte (Commits je fsync), keine Latenz.
- **Full-Feature-Matrix** (`--features fault-injection,inspect,legacy-wal-key,test-hooks`): nicht gelaufen. Der Auftrag nennt sie nicht als Abnahme, sie ist aber durch den bekannten Kompilierfehler `FAIL_APPEND_FOR_TX` (AGENTS §Bekannte Befunde) ohnehin nicht grün.
- **Loom, cargo deny, Erasure-Gates**: nicht ausgeführt, von dieser PR-Änderung nicht betroffen.
- **Crash- und Fault-Injection bei Schreibpfad-Änderungen**: keine Schreibpfad-Änderung in PR 1 (nur Lesepfad, Benches, Tests, Examples).

## 5. Testlauf (vor und nach PR 1)

`cargo test -p contextra-store --locked --no-fail-fast`, 16 Minuten, 2 vCPU.

| | bestanden | rot | ignoriert | Testbinaries |
|---|---|---|---|---|
| HEAD `868a64362` | 498 | 17 | 12 | 141 |
| nach PR 1 | 498 | 18 | 12 | 142 (+ neuer D-04-Test) |

Die 17 roten Tests am HEAD sind nach PR 1 **identisch rot** (Diff der Testnamen). Der 18. rote Test ist neu und **flaky**:

- `test_wal_try_append_backpressure_when_queue_full` (`tests/wal_backpressure.rs:154`): im Suite-Lauf rot, in 5/5 Einzelläufen grün. Der Scan- und Benchmark-Teil berührt diesen Pfad nicht. Die Ursache ist Last-/Timing-abhängig, nicht geklärt.

Befundliste der 17 vorbestehend roten Tests:

| Test | Klasse | Einordnung |
|---|---|---|
| `wal::tests::io_tests::test_wal_rotate_and_seal_readonly_guarantee` | Umgebung | als root rot (root umgeht Dateirechte), als Nobody grün (geprüft mit `setpriv`). Nicht abgeschwächt. |
| `test_chaos_dropped_write_error_propagation_and_recovery` | Umgebung | Schreibschutz-Annahme gilt für root nicht |
| `test_flush_durability_on_failure` | Umgebung | „Verzeichnis read-only“ gilt für root nicht |
| `test_recovery_fd_exhaustion_regression` | Fixture | Fixture schreibt `Put` und `TxEnd` mit gleicher Seq `1` in dieselbe WAL-Datei; Replay weist das korrekt ab |
| `test_wal_recovery_linear_throughput_no_runtime_stall` | Fixture | Fixture schreibt mit Null-Schlüssel, `open_read_only(None)` verifiziert mit `.wal_integrity_key` der Datei. Produkt verhält sich korrekt |
| `test_system_pressure_wal_queue_backpressure_transition` | Timing | Sampler alle 100 ms, Gruppenfenster 200 ms, 600 Tasks. Queue wird möglicherweise nie gesampelt. Hypothese, nicht bewiesen |
| `test_follower_timeout_chain_integrity` | Timing | Follower-Timeout 10 ms gegen Leader-Fenster 200 ms |
| `test_observer_fail_open_timeout_and_latency_unaffected` | Timing | Observer-Latenz unter 2 vCPU |
| `test_wal_append_blocks_until_flusher_frees_capacity` | Timing | Kapazitätsblock, unter Last instabil |
| `test_file_descriptor_leak_on_repeated_open_close` | ungeklärt | Lecknachweis 23 → 11, Richtung unklar (Parallelläufe?) |
| `differential_lsm_vs_redb`, `differential_redb_under_memory_pressure_large_values`, `prop_model_based_lsm_simulation` | ungeklärt | „Datenverzeichnis bereits in Benutzung“: Dir-Lock aus einem parallelen Testlauf oder einem Altlauf. Nicht geklärt |
| `production_code_does_not_grow_direct_fs_usage` | **Guard-Befund** | `io_seam.rs`: 24 direkte fs-Aufrufe, erlaubt 20 (INV-IO1). Ratchet überschritten |
| `test_memtable_shard_for_monotonicity_and_prefix_distribution` | **echter Befund** | `shard_for` nicht monoton: `__meta:0001` in Shard 2 vor `prev_shard` 15. Verletzt die Monotonieregel des Tests |
| `test_no_encryption_or_legacy_features` | Guard (bewusst rot) | Feature `encryption-at-rest` soll entfernt sein, ist es nicht |
| `test_no_test_hooks_in_release_api` | **Guard-Befund** | Test-Hooks ohne `cfg`-Schutz in `src/` |

Die Einordnung „echter Befund“ bezieht sich auf die Korrektheit des Codes. Die übrigen Zeilen sind Test-, Umgebungs- oder Guard-Befunde. Die Guards sind bewusst rot und zeigen offene Arbeit an.

## 6. Befund zur WAL-Seq-Lücke (WP-2B) – nicht in PR 1 behoben

Die Fehlermeldung `Duplicate or non-monotonic sequence number 1 (last: 1)` in `test_recovery_fd_exhaustion_regression` stammt aus dem Fixture (Abschnitt 5), nicht aus der Stufe-1-Sequenzvergabe. Die Stufe-1-Tests (`failed_commit_seq_gap_restart`, `wal_flusher_rollback`, `test_sequence_number_gap_rejected`) sind grün. Vor Stufe 2 sollte das Fixture korrigiert werden. Das ist eine Teständerung, deshalb nicht Teil dieses PR.

## 7. HANDOFF

- **H-4** `contextra-ports` (`src/storage.rs:242`): `StorageEngine::scan` gibt `Vec<(Vec<u8>, Vec<u8>)>` zurück. Ziel: `Bytes`-Ausgabe oder Callback/Iterator. Minimaler Reproducer: `cargo run -p contextra-store --example scan_path_counts -- 101` unter `valgrind --tool=dhat`, Zeile `read.rs:347` mit ca. 1 000 Blöcken je 500 Einträge. Erwartete Korrektur: Rückgabe ohne Kopie. Blockiert: Range-Scan unter 3× redb.
- **H-5** `contextra-ports` (`src/storage.rs:97,158`): `BoxFuture` in `put`/`commit` erzwingt eine Box-Allokation je Aufruf (ca. 2,2 KB je Commit). Niedrige Priorität.
- **H-6** `contextra-crypto` (`src/deletion_proof/creation.rs:398` und weitere, 12 Fehler `indexing may panic`): blockiert `cargo clippy -p contextra-store`. Gehört zur Zone eines anderen Auftrags.
- **H-7** `LSM_Compaction_Extreme_Load`: liegt in `benches/`, also in der Zone, daher hier per Env-Gate umgesetzt. Kein Handoff nötig.

## 8. Vorschlag D-26 Nachtrag (Entwurf, NICHT freigegeben)

Vorbedingung für PR 2, nur als Text. `docs/ENTSCHEIDUNGEN.md` ist unverändert.

> **D-26 Nachtrag (Entwurf, Status: vorgeschlagen, Freigabe durch eine zweite Person ausstehend).**
> Gemessen am HEAD `868a64362` auf ext4 (2 vCPU, nicht gate-tauglich): Option B (Leader hält `commit_mutex` über Append und fsync) liefert 1 fsync je Commit und 25,6 Commits je fsync bei 32 Writern. fsync ist 71 % der Einzel-Commit-Zeit, Software-Anteil (prepare, apply, validate, linger, Locks) ca. 3 %. Die Vorgabe „Pipelining nur nach Benchmark-Beleg“ ist damit für den Einzel-Writer nicht erfüllt, weil der Gewinn aus Option A dort auf den Software-Anteil begrenzt ist. Für den Mehr-Writer-Fall ist der Gewinn aus überlappenden fsyncs **nicht gemessen**.
> **Entscheidung, die eine zweite Person treffen muss:** (1) Option B bleibt bis zu einer Messung mit mehreren Batches in Folge gültig, oder (2) Option A wird hinter Feature `commit_order_gate` gebaut, Standard aus. Dieser Entwurf empfiehlt (2), entscheidet aber nicht.
> **Vorbedingungen für Option A:** `forget_range` in `contextra-mvcc` (WP-M2) mit Tests; Loom-Modell für Ticket/Enter/Drop/Quiesce; Crash-Test „Kill zwischen Append und Apply“; die roten Fixtures aus Abschnitt 5 sollten vorher korrigiert sein.
> **Festgehalten:** Stufe 1 (`Wal::next_wal_seq`) ist Lösung (b) und bleibt unverändert.

## 9. Reproduktion

```text
# Syscalls (aus dem Ordner crates/contextra-store, Binary nach cargo build --example):
strace -f -c -e trace=fsync,fdatasync -o out.txt target/debug/examples/commit_path_counts 101 1
# Mehrere Writer:
target/debug/examples/commit_path_counts 4 32
# Allokationen je Commit (DHAT, Differenz zweier Läufe):
valgrind --tool=dhat --dhat-out-file=a.json target/debug/examples/commit_path_counts 1 1
valgrind --tool=dhat --dhat-out-file=b.json target/debug/examples/commit_path_counts 101 1
python3 evidence/2026-12-01-store-commit-durchsatz/tools/dhat_blocks.py a.json b.json 100 20
# Zeiten (BENCH_DATA_DIR auf einem echten Blockgerät setzen):
BENCH_DATA_DIR=/pfad/zu/ext4 cargo bench -p contextra-store --bench redb_comparative_bench -- sequential_write
```
