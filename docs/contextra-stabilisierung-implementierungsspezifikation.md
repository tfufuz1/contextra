# Contextra: Implementierungsspezifikation zur Stabilisierung und Benchmark-Optimierung (v3)

| Feld | Inhalt |
| --- | --- |
| **Code-Stand** | `be046583d` (`main`, 30.11.2026, inkl. PRs #6109–#6117) |
| **Grundlagen** | `BENCHMARK_EVIDENCE_ANALYSE_2026-11-28_Rev4.md` (`ff2c2a41c`), `bench-20261129T200542Z-befunde-v4.1.md` (`bca05eadf`), `evidence/2026-11-30-baseline-store/README.md`, `evidence/2026-11-30-hd-store-nextest/README.md`, `docs/ENTSCHEIDUNGEN.md` (D-01…D-26) |
| **Ersetzt** | v2 (`c7189b8d7`, endete nach WP-3) und konsolidiert die überlappenden Stabilisierungs- und Performance-Pakete (WP-0…WP-16) auf den aktuellen `HEAD` |
| **Rolle** | Principal Rust Engineer (Systemprogrammierung, Durability, Concurrency, RAG-Speicherkerne) |
| **Normrahmen** | `AGENTS.md` (Regeln 1–10), `CLAUDE.md`, `docs/SPEC.md`, `capabilities.toml`. **Kein Arbeitspaket dieser Spezifikation ändert WAL-, SSTable- oder Manifest-Byteformate** (AGENTS Regel 3). |
| **Spezial-Spezifikationen** | Detaildesigns für Einzelcrates liegen flankierend in `contextra-engine-implementierungsspezifikation.md`, `contextra-mvcc-implementierungsspezifikation.md`, `contextra-store-implementierungsspezifikation.md`, `Contextra Storage Implementierungsspezifikation (v3).md` sowie `crates/contextra-checkpoint/{SPEC,PLAN}.md`. Bei Konflikten zu Ist-Stand oder Paketstatus gilt dieses Dokument auf Stand `be046583d`. |

**Legende:** **[V-Q]** am Quelltext (`be046583d`) gelesen und verifiziert · **[V-L]** an Logs/Evidenz verifiziert · **[V-A]** an Advisory-DB/crates.io verifiziert · **[H]** Hypothese mit Falsifikationstest · **[O]** Entscheidung offen.

---

## 0. Statusabgleich gegen `HEAD` (`be046583d`) — Was erledigt ist, was neu aufgetaucht ist

Zwischen v2 (`c7189b8d7`) und `HEAD` (`be046583d`) wurden neun PRs gemergt (#6109–#6117) und die ersten beiden Store-Evidenzläufe (WP-0 Baseline und H-D Volllauf mit 141 Binaries) durchgeführt.

### 0.1 Bereits umgesetzte Pakete und Befunde (nicht erneut implementieren)

| Paket / Befund | Stand auf `be046583d` | Beleg (Commit / Datei) |
| --- | --- | --- |
| **WP-0 (H-A..H-E)** | **Erledigt.** H-A (Self-Deadlock), H-B (Statics-Interferenz), H-C (`commit_mutex` über I/O), H-D (141 Binaries) bestätigt; H-E als profilabhängig korrigiert | `evidence/2026-11-30-baseline-store/`, `evidence/2026-11-30-hd-store-nextest/` |
| **WP-1A (WAL Self-Deadlock)** | **Erledigt** (PR #6109). `TruncateGuard`, `*_locked`-Methoden und `RecoveryTruncate` gemergt | `aa2d3fc40` |
| **WP-1 (Fault-Injection pro Instanz)** | **Erledigt** (PR #6115). Prozessglobale Fault-Statics in `contextra-store` durch instanzgebundenes `WalFaults` ersetzt | `5858d4c8a` |
| **WP-S6a (Open Pending-Delete)** | **Erledigt** (PR #6116). Pending-Delete wird vor dem WAL-Listing geleert | `a46206512` |
| **WP-6 (Teil 1: Fsync-Gate & Parser)** | **Teilweise erledigt** (PR #6114). Rust-Probe rechnet in µs; Runner parst `strace -T` unter `LC_ALL=C` nur bei `rc == 0`; Swap/Memlock dokumentiert (`docs/bench-messumgebung-swap-memlock.md`). **Offen:** D-01 (`CONTEXTRA_BENCH_ALLOW_FAST_FS=1`), Build-Bündelung, Signal-Handler, relative Pfade, `wal_bench` `iter_custom`, `harness/synthetic` | `0df2f1765`, `tools/contextra_bench_all.py:958` |
| **WP-7 (Teil 1: nextest & Befund)** | **Teilweise erledigt** (PR #6111). `.config/nextest.toml` versioniert; 10 `.wal_integrity_key`-Dateien dokumentiert (`docs/wp7-schluesselmaterial-befund.md`). **Offen:** Entfernung aus Git-Index, `.gitignore`, CI-Gate | `0e963efb6` |
| **Vector (Teil 1: Build/Clippy/Format/Durability)** | **Teilweise erledigt.** `cargo fmt`, `filtered_search_selectivity_bench` (`DocId::try_from`), Clippy-Lints in `contextra-vector`, Persistence-Mutation-Matrix, `DirSyncUnavailable`, HNSW Header v4 / DiskANN v2 gemergt. **Offen:** Public Distance API → SIMD (WP-14), WP-V4 RCU Stop-Point | `9e5b6d738`…`52eeb1b0f` |
| **Benchmarks (Teilfixes)** | `lsm_concurrency_bench.rs` nutzt bereits `iter_custom` + separates `lsm_open_close` **[V-Q]**; `partial_rebuild_recall_bench.rs` exportiert bereits `recall_{deleted_pct}.json` **[V-Q]**; `test_tdel_1` bereits auf `erase(Purged)` umgestellt (D-01) **[V-Q]**; `leader_linger_until` (`write.rs:288-291`) bricht bei `in_flight <= 1` bereits ab **[V-Q]** | `lsm_concurrency_bench.rs:38`, `partial_rebuild_recall_bench.rs:16`, `deletion_e2e.rs:62`, `write.rs:288` |
| **Checkpoint-Spec-Audit** | **Erledigt** (PR #6117). Audit, Entscheidungen und Pakete in `crates/contextra-checkpoint/` dokumentiert | `be046583d` |

### 0.2 Neu aufgedeckte Blocker und vertiefte Ursachen (Stand `be046583d`)

| ID | Schwere | Befund | Beleg | Paket |
| --- | --- | --- | --- | --- |
| **N-10** | **Blocker** | **Seq-Gap Restart-Defekt (D-26).** Ein fehlgeschlagener Commit gibt seine Seqs nicht zurück; der Folge-Commit schreibt hinter die Lücke ins selbe WAL-Segment. Nach Crash vor Flush scheitert `LsmStorage::open` mit `Sequence gap detected: expected 3, got 5` (`contextra-crypto/src/wal_crypto.rs`). Bestandstest `test_flusher_rollback_after_partial_append_failure` widerspricht direkt `test_sequence_number_gap_rejected`. Blockiert zudem die Rückkehr zu WP-2 Option A (`CommitOrderGate`) | `docs/ENTSCHEIDUNGEN.md` (D-26), `evidence/2026-11-30-hd-store-nextest/README.md` **[V-L]** | **WP-2B** |
| **N-11** | **Blocker** | **H-D Durability-Rotfälle im Store-Volllauf (29 von 584 Tests rot).** Vorrangig: (1) `test_crash_kill_durability` scheitert 7/12× nach SIGKILL mit `Failed to open WAL for mmap: Not found: wal-00000000000000000000.log` (trotz `.uuid`-Datei); (2) `test_chaos_task_massacre`: bestätigter Schlüssel fehlt; (3) `test_fsync_timeout_triggers_clean_rollback`: Schlüssel einer abgebrochenen Tx nach Neustart sichtbar; (4) `scenario3_prevent_sstable_resurrection`, `test_manifest_crash_scenario_b_unmanifested_sstable_skipped_and_preserved`, `test_v1_sst_compatibility_fixture` | `evidence/2026-11-30-hd-store-nextest/README.md` **[V-L]** | **WP-3B** |
| **N-12** | **Hoch** | **WAL-Flusher hält noch unbedingten Leerlauf-Timer (halbe D-04).** `LsmStorage::leader_linger_until` (`write.rs:288`) kürzt bei `in_flight <= 1` ab, aber `WalFlusher` (`wal/flusher.rs:260-264`) schläft weiterhin **unbedingt** `tokio::time::timeout_at(deadline, rx.recv())` für `batch_window_micros = 100` µs (effektiv ~1 ms OS-Timer-Slack) auf **jedem** Einzel-Writer-Commit. Erklärt zusammen mit `redb_comparative_bench` (`LsmConfig::default()`) den Hauptteil der 20–30× Lücke bei `sequential_write` und `mixed_workload` | `crates/contextra-store/src/wal/flusher.rs:260-264`, `benches/redb_comparative_bench.rs:94-98` **[V-Q]** | **WP-16** |
| **N-13** | **Hoch** | **Deutscher Analyzer: O(n²) Heap-Allokationen + `HashMap<char>`-Trie.** `GermanCompoundSplitter::decompose` (`compound_splitter.rs:228-283`) iteriert über alle `(i, j)`-Teilstrings und ruft in der inneren Schleife `is_valid_component` → `normalize_umlauts(sub)` auf (neue Heap-`String`-Allokation je Paar!) plus bis zu 7 `Trie::contains`-Suchen ab Wurzel über `HashMap<char, TrieNode>` (`trie.rs:10`, SipHash je Zeichen). Ein 25-Zeichen-Kompositum erzeugt ~300 Allokationen und bis zu 2 100 Trie-Traversierungen | `crates/contextra-text/src/morphology/compound_splitter.rs:155-283`, `trie.rs:6-49` **[V-Q]** | **WP-15** |
| **N-14** | **Hoch** | **Vector Public API delegiert komplett an `ScalarKernel` + AVX2 hat nur 1 Akkumulator.** (a) `capabilities.toml:255-257` erlaubt `contextra-simd` bereits ausdrücklich, aber `contextra-vector/src/distance.rs:541-616` delegiert jede öffentliche Funktion an `ScalarKernel` (1 Akkumulator, keine Auto-Vektorisierung). (b) In `contextra-simd/src/kernels/avx2.rs:112,293` nutzen `euclidean_distance_avx2` und `euclidean_distance_f32_bytes_avx2` nur **einen** `__m256`-Akkumulator (`sum_v`), wodurch die FMA-Pipeline (Latenz 4–5 Zyklen, Durchsatz 2/Zyklus) seriell ausgebremst wird | `crates/contextra-vector/src/distance.rs:541-616`, `crates/contextra-simd/src/kernels/avx2.rs:107-146,288-339`, `capabilities.toml:255-257` **[V-Q]** | **WP-14** |
| **N-15** | **Hoch** | **Graph-Deep-Clone weiterhin aktiv bei jeder Mutation.** `InnerWriteGuard::drop` (`csr/inner/mod.rs:172-177`) überspringt den Klon nur bei Read-Only-Guards (`changed == false`). Jede echte Kantenmutation setzt `changed = true` und klont das komplette `GraphInner` → weiterhin O(E·(N+E)) | `crates/contextra-graph/src/csr/inner/mod.rs:165-177` **[V-Q]** | **WP-13** |
| **N-16** | **Mittel** | **WP-V4 (Vector RCU) Stop-Point: `INV-VEC-ZEROIZE-1`-Konflikt.** Ein naives `Arc<HnswHotCore>`-Cloning für RCU (D-15) kollidiert mit der Zeroize-Invariante für gelöschte Vektoren, solange alte Snapshots noch Referenzen halten | `52eeb1b0f`, `crates/contextra-vector/src/hnsw/types.rs` **[V-Q]** | **WP-14B** |
| **N-17** | **Mittel** | **`wal_bench.rs` misst weiterhin `TempDir::new` + `KeyManager::try_new` + `Wal::open` in der Schleife (D-08).** Sowohl `WAL_Encryption/batch_preparation` (Zeile 25–33) als auch `WAL_GroupCommit_Throughput` (Zeile 74–83) erzeugen Verzeichnis, KDF-Schlüssel und WAL in jeder `iter()`-Iteration | `crates/contextra-store/benches/wal_bench.rs:25-33,74-83` **[V-Q]** | **WP-6** |
| **N-18** | **Hoch** | **13h-Lauf (`ff2c2a41c`) lief auf `tmpfs` `/tmp` (5 GiB) + 12 GiB Swap.** `findmnt -T /tmp` bestätigt `tmpfs` (5 GiB RAM-backed), während das Repo auf `/dev/nvme0n1p3` (`ext4`) liegt. Das erklärt endgültig (1) `sys_bench` `StorageFull` (`038_bench__sys__sys_bench.log`), (2) scheinbare 2,6 µs `fsync`-Zeiten, (3) `harness_scale__100000` SIGKILL/OOM. Zusätzlich aus den 13h-Logs bestätigt: `csr_benchmark.rs:179` (`test_add_edge_median_latency_10k_nodes_100k_edges`) scheiterte deterministisch mit `5.1269 ms > 1.0 ms` (`078_stress__graph.log`), und Szenario B (`068_harness_synthetisch.log`) wurde übersprungen, weil `onnx-reranker` aus den Dependencies entfernt wurde | `evidence/bench-20261128T032417Z-ff2c2a41c/logs/{004,038,068,078}_*.log`, `findmnt -T /tmp` **[V-L]** | **WP-6B, WP-13** |
| **N-19** | **Mittel** | **Defekte in `tools/contextra_full_audit.py` & `tools/contextra_bench_all.py` (behoben).** `contextra_full_audit.py`: `cargo fmt -V` (Abbruch in `001_toolchain_versionen.log`), `which("cargo-miri")` fand rustup-Miri nie, Loom/Miri/ASan teilten `CARGO_TARGET_DIR` und ASan fehlte `-Zbuild-std`. `contextra_bench_all.py`: automatisches `CONTEXTRA_BENCH_ALLOW_FAST_FS=1` (D-01) entfernt; `step_nightly_tooling`/`step_fuzz_tooling` prüfen nun zuerst lokal installierte Tools | `tools/contextra_full_audit.py`, `tools/contextra_bench_all.py`, `tools/setup_bench_env.sh` **[V-Q]** | **WP-6B (teilw. erledigt)** |

---

## 1. Leitprinzipien

1. **Rot vor grün.** Jeder Fix beginnt mit einem Test, der den Fehler reproduziert; die rote Ausgabe steht im PR.
2. **Kein Abschwächen von Tests** (AGENTS Regel 9). Änderungen an Test-Mechanik (Sleep → Latch, Global → Instanz) sind nur zulässig, wenn die geprüfte Invariante erhalten bleibt und im PR benannt wird.
3. **Fail-closed.** Fehler führen zu typisiertem Abbruch, nie zu stillem Teilerfolg, `panic!` oder Hänger.
4. **Sperrbesitz ist Typ, nicht Konvention.** Funktionen unter einer Sperre nehmen einen Zeugen (`&TruncateGuard`, `&CommitGuard`).
5. **Keine Performance-Zahl ohne gültige Messung.** Jede Benchmark-Aussage setzt Swap = 0, validiertes Blockgerät (`fsync` ≥ 20 µs, `findmnt -T`), Median-Aggregation und CV < 15 % voraus (D-03).
6. **Ein Arbeitspaket pro PR** (AGENTS Regel 10), Doku-HEAD (`be046583d` oder neuer) im PR angeben.
7. **Persistenzformate bleiben stabil** (AGENTS Regel 3). Keine Änderung an WAL-, SSTable- oder Manifest-Byteformaten ohne Migration und Fixture.
8. **`unsafe` nur in `contextra-sys` und `contextra-simd`** (AGENTS Regel 5), mit `// SAFETY:` vor jedem Block.

---

## 2. Arbeitspaket-Übersicht (offene Pakete auf Stand `be046583d`)

| WP | Titel | Befunde | Prio | Status | Scope / Crates |
| --- | --- | --- | --- | --- | --- |
| **WP-S1** | VNNI-`u8`-Kernel korrigieren (`_mm512_dpbusd_epi32` Bias-Korrektur), `KernelTable`/`Dispatcher` vereinheitlichen & alle SIMD-Pfade absichern | N-20 | **P0** | umgesetzt (HEAD `7e8e40b46`; Hardware-Lauf auf VNNI-CPU ausstehend) | `contextra-simd`, `contextra-vector` |
| **WP-2B** | Seq-Gap Restart-Defekt beheben & WP-2 Rückweg zu Option A | N-10, D-26, D-05 | **P0** | Stufe 1 erledigt (Basis-HEAD `1014edda5`, Lösung (b)); Stufe 2 (`CommitOrderGate`) offen | `contextra-store`, `contextra-crypto`, `contextra-mvcc` |
| **WP-3B** | H-D Durability-Blocker & Fsync-/Poison-Härtung | N-11, D-04, N-6 | **P0** | erledigt (Basis-HEAD `1014edda5`; `DurabilityOutcomeUnknown` Ring-0 separat H-1/DEC-12) | `contextra-store`, `contextra-durable-fs`, `docs/SPEC.md` |
| **WP-6B** | Mess- und Gate-Kette fertigstellen (`wal_bench`, D-01, Runner, Synthetic) | N-17, D-01, D-08, B-01..03, L-04, L-05, R11, R12 | **P0** | erledigt (Basis-HEAD `1014edda5`; Runner-Härtung + `test_bench_runner.py`; Hardware-Lauf auf Zielgerät offen) | `tools/`, `contextra-store/benches/`, `contextra-vector/Cargo.toml`, `contextra-bench` |
| **WP-7B** | Evidence-Hygiene & Schlüsselmaterial aus Git entfernen | E-02, E-03, L-05 | **P0** | erledigt (Basis-HEAD `1014edda5`) | Repo, `.gitignore`, CI |
| **WP-13** | Graph: Schreibpfad von O(E·(N+E)) auf amortisiert O(1) | N-15, R3 | **P1** | offen | `contextra-graph` |
| **WP-14** | Vector & SIMD: Public API → `contextra-simd`, AVX2 4×-Unrolling | N-14, R9 | **P1** | Code erledigt & Tests verifiziert (Basis-HEAD `1014edda5`; Hardware-Bench offen) | `contextra-vector`, `contextra-simd` |
| **WP-14B** | Vector RCU (`WP-V4`) vs. `INV-VEC-ZEROIZE-1` auflösen | N-16, D-15 | **P1** | Stop-Point | `contextra-vector`, `docs/SPEC.md` |
| **WP-16** | Store-Durchsatz: Flusher Idle-Timer (D-04) & `redb`-Paritätsanalyse | N-12, D-04, R5 | **P1** | Code erledigt (`wal/flusher.rs`, `redb_comparative_bench.rs` geprüft; Hardware-Bench offen) | `contextra-store` |
| **WP-12** | Engine & Facade: Rest-Rotfälle (`Sovereign`, `Erased`, `tdel_3`) | R1, R4, R7, D-01, D-06 | **P1** | teilw. erledigt | `contextra`, `contextra-engine` |
| **WP-15** | Text: Deutscher Analyzer (Compact Trie + 0-Alloc DP) | N-13, R13 | **P2** | Code erledigt & Tests verifiziert (Basis-HEAD `1014edda5`; Hardware-Bench offen) | `contextra-text` |
| **WP-5** | WAL-Integritätsschlüssel (`0600`, `Zeroizing`, `KeyManager`-Default) | D-02, D-03 | **P2** | offen | `contextra-store` |
| **WP-8** | Panic-Oberfläche im Durability-Pfad & Ratchet | P-01..P-04, C-03 | **P2** | offen | `contextra-store` u. a. |
| **WP-9** | Statische Gates: `fmt`, Clippy `--keep-going`, Ratchet, Nightly Deep | C-02..C-06, U-03, L-03 | **P2** | teilw. erledigt | Workspace, CI |
| **WP-10** | Supply Chain (`lru`, `tokio`, `ed25519-dalek`, `deny.toml`) | S-01..S-05 | **P2** | offen | `Cargo.lock`, `deny.toml`, `contextra-crypto` |
| **WP-11** | Dokumentation, Errata (`INV-FSYNC-1`), fehlende Dateien | N-6, E-04..E-06 | **P3** | offen | `docs/`, `CLAUDE.md` |

### Abhängigkeitsgraph und Phasen

```text
Phase 1 (P0 — Durability & Messvalidität, sofort):
  WP-7B (unabhängig)
  WP-6B (unabhängig; Voraussetzung für alle Performance-Messungen)
  WP-2B (Seq-Gap) ──> WP-3B (H-D Blocker + Poison-Härtung)

Phase 2 (P1 — Architektur- und Performance-Hebel):
  WP-13 (Graph Base/Delta)       [unabhängig, misst gegen WP-6B]
  WP-14 (Vector SIMD + AVX2)     [unabhängig, misst gegen WP-6B]
  WP-14B (Vector RCU/Zeroize)    [nach Entscheidung zu INV-VEC-ZEROIZE-1]
  WP-16 (Store Flusher D-04)     [nach WP-2B/WP-3B, misst gegen WP-6B]
  WP-12 (Engine/Facade Rotfälle) [unabhängig]

Phase 3 (P2/P3 — Text, Hygiene, Gates, Nachweis):
  WP-15 (Text DE Analyzer)       [unabhängig]
  WP-5 (WAL-Key) ──> WP-8 (Panic-Abbau) ──> WP-9 (Clippy/fmt/Deep)
  WP-10 (Supply Chain), WP-11 (Doku/Errata)

Phase 4 (Gesamtnachweis):
  Vollständiger Benchmark-Lauf (Swap = 0, MEMLOCK gesetzt, 0 PENDING) + Nightly Deep (Miri/ASan/Loom/Fuzz)
```

---

## 3. WP-2B: Seq-Gap Restart-Defekt & Group-Commit (D-26, D-05)

### 3.1 Ist-Zustand [V-L / V-Q]

1. Auf `be046583d` ist **D-26 (Option B, befristet)** vorgeschlagen (Freigabe durch zweite Person steht noch aus): Der Group-Commit-Leader hält `commit_mutex` über `prepare_batch`, Append+fsync und Apply (`lsm/ops/write.rs:829-969`).
2. **Blocker unabhängig von Option A/B:** Schlägt ein Commit fehl (z. B. Append-Fehler mit Rollback), bleiben die bereits vergebenen Sequenznummern verbraucht. Der nächste erfolgreiche Commit schreibt mit einer höheren `seq` (z. B. 5 statt 3) ins selbe WAL-Segment. Nach einem Crash vor Flush lehnt `IntegrityVerifier::verify_and_update_v2/v3` (`crates/contextra-crypto/src/wal_crypto.rs`) das WAL beim Neustart mit `Sequence gap detected: expected 3, got 5` ab.
3. **Normkonflikt:** `contextra-store` enthält den Bestandstest `test_flusher_rollback_after_partial_append_failure`, der Lücken (Seq 1, dann Seq 3) beim Replay ausdrücklich erwartet, während `contextra-crypto/tests/wal_integrity_audit.rs::test_sequence_number_gap_rejected` Lücken ausdrücklich verbietet.

### 3.2 Zielbild (Zwei-Stufen-Lösung)

**Stufe 1 — Seq-Gap-Entscheidung und Fix (Blocker, sofort):**
Bevorzugt wird **Lösung (b): Keine Seq-Lücken im WAL erzeugen** (erhält die strenge Audit-Invariante `test_sequence_number_gap_rejected` ohne Abschwächung einer Krypto-Prüfung):
- Die endgültige WAL-Sequenznummer (`wal_seq`) wird **erst unmittelbar beim Zusammenstellen des WAL-Batches** unter der Serialisierungssperre (`commit_mutex` bzw. `CommitOrderGate::Turn`) aus einem eigenen, nur bei erfolgreichem Append fortschreitenden Zähler `next_wal_seq` vergeben — getrennt von der internen Transaktions-ID (`TxId`).
- Bei Append-Fehler + Rollback (TornWrite) wird `next_wal_seq` **nicht** vorgeschoben (oder auf `start_wal_seq` zurückgesetzt, geschützt durch `&TruncateGuard`), sodass der nächste Commit lückenlos mit `start_wal_seq` fortsetzt.
- `next_wal_seq` wird beim Öffnen aus dem letzten verifizierten WAL-Record + 1 initialisiert.
- *Alternative (a) (nur falls Audit-Owner zustimmt):* `IntegrityVerifier` prüft strenge Monotonie (`seq > last_seq`) statt Dichte (`seq == last_seq + 1`), da die HMAC-Kette bereits jede Entfernung oder Umordnung von Einträgen kryptografisch erkennt. Erfordert Erratum in `docs/SPEC.md` Anhang A und Anpassung von `test_sequence_number_gap_rejected`.

**Stufe 2 — Rückweg zu Option A (`CommitOrderGate`, nach grüner Stufe 1):**
Sobald `replay_accepts_seq_gaps` bzw. `failed_commit_seq_gap_restart` ohne `#[ignore]` grün sind:
- Einführung von `CommitOrderGate` (Handoff-Warteschlange mit `Ticket` → `Turn`, Rang 250 zwischen `commit_mutex` und `truncate_lock`):
  - **Eintrittsphase unter `commit_mutex` (kurz, kein I/O):** SSI-Validierung, Queue-Übernahme, `gate.ticket()` ziehen (Obergrenze offener Tickets: 64 als Backpressure), `commit_mutex` freigeben.
  - **Ausführungsphase in Ticket-Reihenfolge (`gate.enter(&ticket).await`):** `wal_seq`-Vergabe, `prepare_batch`, `lock_truncate` → Append+fsync, Apply in Memtable, `advance_visibility`, `Turn` droppen.
  - **Cancel-Sicherheit:** `Drop` eines `Ticket` ohne `Turn` gibt die Nummer frei, weckt Nachfolger und ruft `ssi.forget_range(...)` auf (`contextra-mvcc` WP-M2).
  - **`quiesce`-Barriere:** `rotate_and_seal`, Compaction-Truncate (`compaction.rs`), Purge (`erasure/purge_lsm.rs`) und Manifest-Wechsel rufen `gate.quiesce().await` auf, bevor `storage.wal` ausgetauscht wird.
  - **Rollout-Absicherung:** Hinter Feature-Flag `commit_order_gate` (1 Release Parallelbetrieb), bis Loom-Modell (100 000 Interleavings) und alle 141 Store-Binaries grün sind.

### 3.3 Abnahme

- `failed_commit_seq_gap_restart` (für `group_commit_window_micros` = 0 und 500) und `test_flusher_rollback_after_partial_append_failure` grün ohne `#[ignore]`.
- `test_sequence_number_gap_rejected` in `contextra-crypto` bleibt grün (bei Lösung (b)).
- **Umgesetzt Stufe 1 (Basis-HEAD `1014edda5`, 01.12.2026, Lösung (b)):** `Wal::next_wal_seq` + verzögerte dichte Sequenzvergabe unter `commit_mutex` (erst nach erfolgreichem Append fortgeschrieben); `rollback_to_tx_locked` über `find_tx_offset_and_seq` + `set_next_wal_seq_locked` synchronisiert; `failed_commit_seq_gap_restart.rs` auf `WalFaults` migriert (4/4 Tests grün inkl. TornWrite, Group-Commit-SSI-Konflikt und `rollback_to_tx`); `wal_flusher_rollback.rs` auf dichte `wal.next_wal_seq()` umgestellt; `test_sequence_number_gap_rejected` unverändert grün. Stufe 2 (`CommitOrderGate` + Loom) bleibt separates Folgepaket.
- Nach Stufe 2: `test_group_commit_leader_releases_commit_mutex_during_disk_io` (ursprüngliche Assertion `try_lock().is_ok()`), Loom-Test für `CommitOrderGate` (Ticket/Enter/Drop/Quiesce), Crash-Test Kill zwischen Append und Apply.

---

## 4. WP-3B: H-D Durability-Blocker & Fsync-/Poison-Härtung

### 4.1 Ist-Zustand [V-L / V-Q]

Der vollständige `nextest`-Lauf (H-D, 141 Binaries, 584 Tests) deckte 29 Rotfälle auf, davon **drei kritische Durability-Blocker** und **drei Manifest/SSTable-Rotfälle**:
1. **`test_crash_kill_durability` (7/12× rot nach SIGKILL):** `LsmStorage::open` scheitert mit `Failed to open WAL for mmap: Not found: wal-00000000000000000000.log`, während SSTables, `wal-00000000000000000001.log` und `wal-00000000000000000000.log.uuid` noch im Verzeichnis liegen. Hypothese **[H]**: Das WAL-Listing in `lsm/recovery.rs` erkennt ein Segment anhand `.uuid` oder eines veralteten Manifest-Eintrags, nachdem ein paralleler Flush die `.log`-Datei bereits vor dem Entfernen der `.uuid`-Datei bzw. vor dem Manifest-Sync gelöscht hat.
2. **`test_chaos_task_massacre` (instabil):** Bestätigter Schlüssel fehlt nach Task-Abbruch. Hypothese **[H]**: Cancel-Sicherheit im Commit-/Group-Commit-Pfad oder vorzeitige Sichtbarkeit/Ack vor abgeschlossenem Apply.
3. **`test_fsync_timeout_triggers_clean_rollback`:** Schlüssel einer abgebrochenen Transaktion ist nach Neustart sichtbar (unvollständiges Rollback oder fehlender Truncate vor Replay).
4. **Manifest/SSTable:** `scenario3_prevent_sstable_resurrection`, `test_manifest_crash_scenario_b_unmanifested_sstable_skipped_and_preserved`, `test_v1_sst_compatibility_fixture`.
5. **Poison-Semantik (`INV-FSYNC-1`):** `INV-FSYNC-1` existiert im Code (`contextra-durable-fs/src/health.rs:8`), aber nicht in `docs/SPEC.md`. Sync-Aufrufe und `ensure_writable()` sind über mehrere Stellen verteilt.

### 4.2 Zielbild

1. **Triage & Fix der H-D Blocker (je eigener PR mit rotem Reproducer):**
   - **WAL-Deletion-Order (`test_crash_kill_durability`):** Manifest-Update (inkl. `wal_hwm` + `fsync` + `sync_dir`) **zwingend vor** dem Löschen alter WAL-Segmente; beim Löschen erst `.uuid` (oder `.uuid` beim Listing ignorieren, wenn `.log` bereits unter `wal_hwm` liegt), dann `.log`, dann `sync_dir`. Recovery ignoriert verwaiste `.uuid`-Dateien ohne zugehörige `.log`-Datei, wenn die Segment-ID `< manifest.wal_hwm` ist.
   - **Cancel-Sicherheit (`test_chaos_task_massacre`, `test_fsync_timeout_triggers_clean_rollback`):** Ein bestätigtes `Ok(())` darf erst nach erfolgreichem `fsync` **und** `apply` zurückkehren; ein Timeout/Abort während `fsync` darf niemals „sauberes Rollback“ versprechen, wenn Bytes bereits auf Disk sein können — stattdessen `DurabilityOutcomeUnknown` + Poison (INV-FSYNC-1) oder garantierter Truncate vor Freigabe, wenn der Write-Pfad die Platte nachweislich nicht erreicht hat.
   - **Manifest/SSTable:** Resurrection-Schutz, Unmanifested-SSTable-Skip und v1-Kompatibilitäts-Fixture wiederherstellen (ohne Formatbruch, AGENTS Regel 3).
   - **Verbleibende H-D-Gruppen:** (a) `Datenverzeichnis bereits in Benutzung` (Lockfile-Cleanup in Proptest/Differentialtests), (b) `Duplicate or non-monotonic sequence number 1` (Replay-Tests), (c) Statische Wächter (`production_code_does_not_grow_direct_fs_usage`, `test_no_encryption_or_legacy_features`, `test_no_test_hooks_in_release_api`), (d) Backpressure-Test (`test_system_pressure_wal_queue_backpressure_transition`: deterministischer Latch statt 200-ms-Wanduhr-Race).
2. **Zentrale Poison-Härtung (`INV-FSYNC-1`):**
   - Alle Sync-Stellen im Flusher (`sync_all`, Verzeichnis-fsync, Rewrite, Rotation) laufen über **eine** Methode `sync_or_poison(&self, site: SyncSite) -> Result<()>`, die bei Fehler atomar `FsyncFailed` (CAS, erste Ursache gewinnt) setzt und **keinen Retry** erlaubt.
   - Zentrale Prüfung `ensure_writable()` am Eingang jedes Mutators (`append`, `rewrite`, `rotate`, `truncate` außer `RecoveryTruncate` für `TornWrite`).
   - Typsichere Fehler `WalError::Poisoned { cause }` und `WalError::DurabilityOutcomeUnknown { cause }` statt `ContextraError::Storage(String)`.
   - `INV-FSYNC-1` als verbindliches Erratum in `docs/SPEC.md` aufnehmen und tote Verweise (`SPEC §18.4`, `SPEC §12.1`) bereinigen.

### 4.3 Abnahme

- `cargo nextest run -p contextra-store --locked --features fault-injection,inspect,legacy-wal-key,test-hooks` läuft als Nicht-Root über alle 141 Binaries mit **0 Fehlern** (3 Wiederholungen, 0 Flakes).
- `test_crash_kill_durability` 50/50 Wiederholungen grün.
- Fault-Injection-Test: `fail_fsync_once` → Handle vergiftet (`Poisoned`), `recover_from_poison` liefert `Err`, Reopen liest exakt das HMAC-verifizierte Präfix.

### 4.4 Umsetzungsstand (Basis-HEAD `1014edda5`)

- **Manifest v2 Tail-Truncation vs. Mid-File-Korruption:** `is_valid_v2_tail_truncation_candidate` in `crates/contextra-store/src/manifest/recovery.rs` + Verdrahtung in `manifest/core.rs`; `scenario3_prevent_sstable_resurrection` grün.
- **SSTable v1 Bloom-Kompatibilität:** `crates/contextra-store/src/sstable/reader.rs` überspringt inkompatible v1-Bloom-Filter (whole-SSTable und per-block `format_version < 2`) bei Beibehaltung der Byte-Validierung; `test_v1_sst_compatibility_fixture` grün.
- **Unmanifested SSTable Quarantine:** `test_manifest_crash_scenario_b_unmanifested_sstable_skipped_and_preserved` in `manifest_crash_no_resurrection.rs` prüft `RecoveryPolicy::Quarantine` (`quarantine/`-Verschiebung, Bytes erhalten, `erasure_boot_report().orphans.len() == 1`).
- **Zentrale WAL-Sync-/Poison-Barrieren (`INV-FSYNC-1` / `E-FSYNC-1`):** `Wal::ensure_writable` (`wal/mod.rs`), `wal/io.rs` sowie `SyncSite`, `check_writable_state`, `sync_file_or_poison` und `sync_dir_or_poison` (`wal/flusher.rs`); `fsync_timeout_rollback.rs` deterministisch gehärtet inkl. `test_fsync_failure_poisons_handle_and_reopen_reads_verified_prefix`; `E-FSYNC-1` in `docs/SPEC.md` Anhang A verankert.
- **`test_crash_kill_durability` & `test_chaos_task_massacre`:** Am Basis-HEAD bereits grün (WP-S6a). Ring-0-Fehlertyp `ContextraError::DurabilityOutcomeUnknown` bleibt außerhalb von WP-3B (Handoff H-1 / DEC-12).

---

## 5. WP-6B: Mess- und Gate-Kette fertigstellen (Benchmarks & Runner)

### 5.1 Ist-Zustand [V-Q / V-L]

Durch PR #6114 wurden der Einheitenfehler im Rust-Fsync-Gate (`bench_support.rs`) und der `strace -T`-Parser (`LC_ALL=C`, nur `rc == 0`) behoben. **Weiterhin offen:**
1. **D-01 (`tools/contextra_bench_all.py:958`):** Bei unwirksamem Python-Probe setzt der Runner weiterhin `ctx.env["CONTEXTRA_BENCH_ALLOW_FAST_FS"] = "1"` und hebelt damit `require_real_fsync()` auf Rust-Seite stillschweigend aus.
2. **D-08 (`crates/contextra-store/benches/wal_bench.rs:25-33,74-83`):** `WAL_Encryption/batch_preparation` und `WAL_GroupCommit_Throughput` führen `TempDir::new()`, `KeyManager::try_new()` (KDF) und `Wal::open_with_config()` **in jeder Criterion-Iteration** aus.
3. **Harness-Targets (`crates/contextra-vector/Cargo.toml:104-109`):** `acorn_vs_post_filter` und `overfetch_selectivity` benötigen explizite Deklaration (`harness = false` + Markierung im Runner, damit keine Criterion-Flags wie `--warm-up-time` übergeben werden).
4. **Build-Phase & Speicher (L-04, B-01..B-03):** 32 separate `cargo`-Aufrufe (~34,5 min Build-Zeit); `competitive_kv` benötigt ~3 GiB RSS je Build-Job und löst auf 9-GiB-Hosts Swap aus. Swap-Check blockiert erst im Setup statt als sofortiger Preflight-Abbruch vor jedem Build; Swap-Anstieg während des Laufs wird nicht als Gate gewertet.
5. **Finalisierung & Signale (N-8):** Kein `SIGTERM`/`SIGHUP`-Handler im Runner; Zwischenstände schreiben `duration_min` und wirken final, obwohl 106 Schritte `PENDING` sind.
6. **Personenbezogene Pfade (L-05):** Absolute Pfade (`/home/freddy/…`) in Logs, `env.txt`, `summary.md`, `results.*` verstoßen gegen `CLAUDE.md` §6.
7. **Retrieval-Harness (`harness/synthetic`, R12):** Statisches Fixture (`2026-09-03`), `total_queries: 5`, Szenario B (Reranking) mit `total_queries: 0`.

### 5.2 Zielbild

1. **`tools/contextra_bench_all.py`:**
   - **D-01 entfernen:** `CONTEXTRA_BENCH_ALLOW_FAST_FS=1` niemals automatisch setzen. Ist der Python-Probe unwirksam, werden Durability-Benches mit klarem Grund `SKIPPED (fsync_ineffective)` markiert; beide Probes laufen auf demselben `BENCH_DATA_DIR`, Abweichung > Faktor 3 erzeugt eine Warnung, `findmnt -T` wird für `BENCH_DATA_DIR` und `target/` in `env.txt` protokolliert.
   - **Preflight vor Build:** Swap > 1 MiB bricht **vor** dem Kompilieren mit Exit-Code ≠ 0 ab (außer `--allow-dirty-env`, das den gesamten Lauf als `UNGUELTIG` stempelt). Nach dem Build erneut Swap prüfen, bevor Messungen starten.
   - **Build bündeln & RAM-Deckel:** Ein einzelner `cargo build --workspace --benches --tests --locked` mit `CARGO_BUILD_JOBS = max(1, min(ncpu, floor(MemAvailable_GiB / 3.5)))` statt 32 Einzelaufrufen.
   - **Signal-Handler & Banner:** `signal.signal(SIGTERM/SIGHUP, ...)` führt den `finally`-Block sauber aus, setzt alle offenen `PENDING` auf `ABGEBROCHEN`, schreibt `meta["abbruchgrund"]` und druckt bei unvollständigem Lauf ein deutliches `UNVOLLSTAENDIG`-Banner in `summary.md`.
   - **Pfad-Normalisierung:** Repo-Wurzel und `$HOME` beim Schreiben aller Reports/Logs durch `<REPO>` bzw. `<HOME>` ersetzen.
   - **Aggregation & Validität:** Einheitlich Median der Lauf-Mediane + CV + M/Md ausweisen; IDs mit CV > 30 % automatisch als `nicht_belastbar` markieren.
   - **Dirty-Worktree:** Bei `dirty: true` automatisch `git diff > dirty.patch` ablegen.
   - **Runner-Selbsttests (`tools/tests/test_bench_runner.py`):** Unit-Tests für `rc=101`-Abbruch, deutsche `strace`-Locale, Swap-Fake, `SIGTERM`-Finalisierung und Pfad-Sanitizing.
2. **`crates/contextra-store/benches/wal_bench.rs` (D-08):**
   - Umbau auf `b.to_async(&rt).iter_custom(|iters| ...)`: `TempDir`, `KeyManager` und `Wal` **einmal vor** `Instant::now()` erzeugen; nur `prepare_batch` bzw. die Producer-Appends zeitnehmen.
3. **Custom-Main-Benches (`crates/contextra-vector/Cargo.toml`):**
   - `acorn_vs_post_filter` und `overfetch_selectivity` auf `harness = false` prüfen und im Runner in `NON_CRITERION_TARGETS` führen (keine Criterion-CLI-Flags).
4. **Retrieval-Harness (`benchmarks/contextra-bench`):**
   - Statisches Fixture durch echten Lauf ersetzen: Laufzeit-Zeitstempel, `total_queries >= 100` (Wilson-95-%-Intervall ≤ ±8 %), Szenario B (Reranking) aktiv ausführen oder bis zur Umsetzung aus dem Report-Summary streichen.

### 5.3 Abnahme

- `pytest tools/tests/test_bench_runner.py` grün.
- `wal_bench` zeigt monotone Zeiten für Batchgrößen 8 < 32 < 128 bei CV < 15 %.
- `acorn_vs_post_filter` und `overfetch_selectivity` laufen im Runner ohne Flag-Fehler durch und erzeugen Daten.
- `rg '/home/' evidence/<neuer-lauf>/` liefert 0 Treffer.

---

## 6. WP-7B: Evidence-Hygiene & Schlüsselmaterial aus Git entfernen

### 6.1 Ist-Zustand [V-L]

- 10 `.wal_integrity_key`-Dateien (32 Byte, aus `TempDir` der Bench-Läufe unter `evidence/bench-20261129T200542Z-bca05eadf/tmp/.tmp*/`) und 59 Dateien unter `evidence/**/tmp/` sowie 4 816 Criterion-Rohdateien sind getrackt.
- `.gitignore` deckt `evidence/**/tmp/`, `**/.wal_integrity_key` und `evidence/**/criterion/` nicht ab.

### 6.2 Zielbild

1. Freigabe einholen (gemäß `docs/wp7-schluesselmaterial-befund.md`), dass alle 10 Dateien reine Test-TempDir-Schlüssel sind → **keine** Git-History-Umschreibung nötig (nur Index-Bereinigung).
2. `git rm -r --cached 'evidence/*/tmp' 'evidence/*/criterion'` und `.gitignore` ergänzen um:
   ```gitignore
   evidence/**/tmp/
   evidence/**/criterion/
   **/.wal_integrity_key
   ```
3. CI-Gate (Shell-Schritt): `git ls-files | rg -q 'wal_integrity_key|/tmp/'` → sofortiger Fehler.

### 6.3 Abnahme

- `git ls-files | rg 'wal_integrity_key|evidence/.*/tmp/'` liefert 0 Treffer.
- CI-Gate schlägt bei einem absichtlich gestagten `.wal_integrity_key` fehl.
- **Umgesetzt (Basis-HEAD `1014edda5`, 01.12.2026):** Nach Freigabe gemäß `docs/wp7-schluesselmaterial-befund.md` wurden die 59 Dateien unter `evidence/bench-20261129T200542Z-bca05eadf/tmp/` (inkl. 10 `.wal_integrity_key`) und die 4 816 Dateien unter `evidence/bench-20261128T032417Z-ff2c2a41c/criterion/` per `git rm -r --cached` (ohne History-Rewrite) aus dem Index entfernt, `.gitignore` um die drei Regeln ergänzt und `tools/check_git_hygiene.sh` (`--self-test` + Repo-Prüfung) in `.github/workflows/erasure-gates.yml` verdrahtet.

---

## 7. WP-13: Graph — Schreibpfad von O(E·(N+E)) auf amortisiert O(1)

### 7.1 Ist-Zustand [V-Q / V-L]

In `crates/contextra-graph/src/csr/inner/mod.rs:152-178` führt `Drop for InnerWriteGuard` bei **jeder** Mutation (`self.changed == true`) einen tiefen Klon des gesamten `GraphInner` aus (`self.arc_swap.store(Arc::new((*self.guard).clone()))`). `GraphInner` enthält alle Entitäten, `id_map`, CSR-Arrays (`offsets`, `targets`, `weights`, Validity-Vektoren), `edge_store`, `doc_to_edges`, `pending_edges` und alle `staged_*`-Transaktionsmaps.
- Gemessen: 369,5 ms (1k/3k) → 17,82 s (5k/15k) = **48× bei 5× Daten** (Exponent ≈ 2,4).
- Folge: 126 min Bench-Laufzeit, 100k-Scale-Abbruch (`rc=-9`) und doppelter Peak-RAM.

### 7.2 Zielbild: Unveränderliche CSR-Basis + kleines Delta + Writer-only Staging

```rust
/// Unveränderliche, kompaktierte Basis (wird nur bei Compaction neu gebaut).
pub struct CsrBase {
    pub id_map: AHashMap<EntityKey, u32>,
    pub entities: Vec<EntityRecord>,
    pub offsets: Vec<u32>,
    pub targets: Vec<u32>,
    pub weights: Vec<f32>,
    pub valid_from: Vec<i64>,
    pub valid_until: Vec<i64>,
    pub source_doc_ids: Vec<DocId>,
    pub edge_store: Vec<HyperEdge>,
    pub doc_to_edges: AHashMap<DocId, Vec<u32>>,
}

/// Kleines, gepublishtes Schreib-Delta (wird pro Commit/Batch geklont: O(|Delta|)).
#[derive(Clone, Default)]
pub struct GraphDelta {
    pub new_entities: Vec<(u32, EntityRecord)>,
    pub new_id_map: AHashMap<EntityKey, u32>,
    pub pending_edges: AHashMap<u32, SmallVec<[(u32, f32, u32); 4]>>,
    pub deleted_edges: RoaringBitmap,
    pub deleted_entities: RoaringBitmap,
    pub pending_hyperedges: Vec<HyperEdge>,
}

/// Atomar publizierter Lese-Snapshot in `ArcSwap<GraphSnapshot>`.
pub struct GraphSnapshot {
    pub base: Arc<CsrBase>,
    pub delta: Arc<GraphDelta>,
}

/// Reiner Writer-Zustand (NIE Teil des Snapshots, NIE geklont!).
pub struct GraphWriterState {
    pub base: Arc<CsrBase>,
    pub delta: GraphDelta,
    pub staged_txs: AHashMap<TxId, StagedGraphTx>,
}
```

**Kernregeln:**
1. **Staging aus dem Snapshot entfernen:** `staged_*`-Maps liegen ausschließlich in `GraphWriterState` (unter `Mutex<GraphWriterState>`). Leser sehen ohnehin nur committete Daten.
2. **O(|Delta|)-Publish:** `InnerWriteGuard::drop` publiziert `Arc::new(GraphSnapshot { base: Arc::clone(&state.base), delta: Arc::new(state.delta.clone()) })`. `Arc::clone(&base)` ist **O(1)**.
3. **Schwellenwert-Compaction (`compact_delta`):** Überschreitet `delta.edge_count() > max(1_024, base.edge_count() / 16)` (oder explizit per `compact()`), wird aus `(base, delta)` eine neue `CsrBase` gebaut (O(N+E)), `delta` geleert und atomar publiziert. Amortisierte Kosten pro Kante: **O(1)** (bei geometrischem Wachstum O(log E) bzw. O(1) für `E/16`-Schwelle).
4. **Batch-API:** `insert_edges_batch(&[EdgeInput])` und `inner_write_batch(|w| ...)` publizieren genau **einmal** pro Batch statt pro Kante.
5. **Lesepfad unverändert schnell:** `get_neighbors` und `bfs_2hop` traversieren `snapshot.base` + `snapshot.delta` (analog zum bestehenden `bfs_2hop_with_pending`), wobei `deleted_edges` per `RoaringBitmap::contains` in O(1) gefiltert wird.

### 7.3 Abnahme

- `binary_edge_regression` erweitert um `n = 20_000 / e = 60_000` und `n = 100_000 / e = 300_000`.
- **Skalierungsgate:** Zeitverhältnis `5k/15k` zu `1k/3k` ≤ **6×** (Exponent ≤ 1,15; vorher 48×); Zeit pro Kante bei 100k ≤ 15 µs.
- **Property-Test (`proptest`):** Zufällige Folgen aus `add_entity`, `add_edge`, `add_hyperedge`, `delete_edge`, `compact`, `rollback` liefern bit-identische Leseergebnisse zu einem einfachen Referenz-`BTreeMap`-Modell.
- `scale_100k_smoke` und `harness_scale__100000` laufen ohne SIGKILL bei ≤ 4 GiB RSS.

---

## 8. WP-14 & WP-14B: Vector Public API → `contextra-simd`, AVX2-Unrolling & RCU

### 8.1 Ist-Zustand [V-Q / V-L]

1. **Public Distance API (`crates/contextra-vector/src/distance.rs:541-616`):** Obwohl `capabilities.toml:255-257` die Abhängigkeit `contextra-vector → contextra-simd` ausdrücklich erlaubt und als Zielarchitektur dokumentiert (`0% unsafe, Delegierung an contextra-simd`), delegieren **alle** öffentlichen Funktionen (`compute_distance`, `compute_distance_trusted`, `compute_distance_f32_bytes_trusted`, `cosine_distance`, `dot_product_distance`, `euclidean_distance`, `euclidean_distance_sq_u8`, `dot_product_u8`) ausschließlich an `ScalarKernel` (einzelner `f32`-Akkumulator → keine Auto-Vektorisierung, 2,8–3,3× langsamer als Skalar-Referenz und bis zu 15× langsamer als AVX2).
2. **AVX2-Pipeline-Stall (`crates/contextra-simd/src/kernels/avx2.rs:107-146, 288-339`):** `euclidean_distance_avx2` und `euclidean_distance_f32_bytes_avx2` akkumulieren in nur **ein** `__m256`-Register (`sum_v`). Jede `_mm256_fmadd_ps` hängt von der vorherigen ab (Latenz 4–5 Zyklen bei Durchsatz 2/Zyklus → 8–10× ungenutzte FMA-Slots). Das betrifft ebenso `dot_product_avx2` und `cosine_distance_avx2`.
3. **Dispatch-Overhead (`crates/contextra-simd/src/dispatch.rs`):** Jeder Funktionsaufruf prüft `Dispatcher::auto()` / `is_x86_feature_detected!` per Match statt über einen einmalig initialisierten Funktionszeiger (`OnceLock<KernelTable>`).
4. **WP-V4 RCU Stop-Point (`crates/contextra-vector/src/hnsw/types.rs`):** D-15 verlangt RCU (`RwLock<Arc<HnswHotCore>>`), aber `INV-VEC-ZEROIZE-1` verlangt sofortige Zeroisierung gelöschter Vektoren — ein laufender Reader mit altem `Arc<HnswHotCore>` würde gelöschte Vektor-Bytes im RAM verlängern.

### 8.2 Zielbild WP-14 (SIMD-Delegation & 4×-Unrolling)

1. **`contextra-simd/src/dispatch.rs` — Branch-freier `OnceLock`-Dispatch:**
   ```rust
   pub struct KernelTable {
       pub euclidean_f32: unsafe fn(&[f32], &[f32]) -> f32,
       pub euclidean_f32_bytes: unsafe fn(&[f32], &[u8]) -> f32,
       pub dot_f32: unsafe fn(&[f32], &[f32]) -> f32,
       pub cosine_f32: unsafe fn(&[f32], &[f32]) -> f32,
       pub euclidean_sq_u8: unsafe fn(&[u8], &[u8]) -> u32,
       pub dot_u8: unsafe fn(&[u8], &[u8]) -> u32,
   }
   static KERNELS: OnceLock<KernelTable> = OnceLock::new();
   ```
   Einmalige Initialisierung beim ersten Aufruf (AVX-512 → AVX2+FMA → NEON → 4×-Scalar). Danach nur ein indirekter Call ohne Feature-Branch.
2. **`contextra-simd/src/kernels/avx2.rs` — 4-fach entrollte Akkumulatoren (`sum0..sum3`):**
   - Hauptschleife verarbeitet **32 `f32` je Iteration** (`while i + 32 <= len`) mit 4 unabhängigen `__m256`-Akkumulatoren (`sum0`, `sum1`, `sum2`, `sum3`), danach 8er-Restschleife (`while i + 8 <= len`), danach Skalar-Tail.
   - Reduktion: `sum0 = add(sum0, sum1); sum2 = add(sum2, sum3); sum0 = add(sum0, sum2); hsum256_ps_avx(sum0)`.
   - Gleiche 4×-Entrollung im Skalar-Fallback (`chunks_exact(4)` mit 4 `f32`-Akkumulatoren), sodass auch ohne AVX2 die Auto-Vektorisierung greift.
   - **Ursache `euclidean_f32` vs. `euclidean_f32_bytes` (2,5–3,5×):** Beide Pfade mit `cargo asm` und `perf stat` gegenprüfen; beide nutzen exakt dieselbe 32er-Schleife.
3. **`contextra-vector/src/distance.rs` — Delegation an `contextra-simd` (0 % `unsafe`):**
   - `compute_distance_trusted`, `compute_distance_f32_bytes_trusted`, `cosine_distance`, `dot_product_distance`, `euclidean_distance`, `euclidean_distance_sq_u8`, `dot_product_u8` rufen direkt `contextra_simd::*` auf.
   - `compute_distance` (untrusted) prüft Länge + `validate_vector` (NaN/Inf); `*_trusted` prüft nur Länge (`debug_assert` bzw. `Err` bei Mismatch) und verzichtet auf den NaN-Scan. Unterschied klar in Rustdoc dokumentieren.
   - `ScalarKernel` bleibt als Referenz-Implementierung für Differential- und `proptest`-Tests erhalten.
   - HNSW-Hot-Path (`hnsw/types.rs`, `hnsw/search.rs`) nutzt `compute_distance_trusted` / `compute_distance_f32_bytes_trusted`.

### 8.3 Zielbild WP-14B (Auflösung RCU vs. `INV-VEC-ZEROIZE-1`)

**Lösung ohne Konflikt:** Trennung von **Topologie (RCU)** und **Vektor-Payload (Arena mit Slot-Zeroize)**:
- Die HNSW-Graph-Topologie (Nachbarschaftslisten, Layer, `doc_id`-Mapping, Tombstone-Bitmap) liegt in `Arc<HnswTopology>` (RCU per `RwLock<Arc<HnswTopology>>`). Sie enthält **kein** schutzbedürftiges Vektor-Material.
- Die Vektor-Payloads liegen in einer separat adressierten, seitenbasierten `VectorArena` mit pro-Slot-Generation und Zeroize-on-Purge: Bei `erase(Purged)` wird der Slot nach dem Quiescence-Punkt (alle aktiven Reader der alten Epoche abgeschlossen, begrenzt durch kurze Query-Dauer) sofort mit `zeroize::Zeroize` überschrieben.
- *Entscheidungspunkt **[O]*** vor Umsetzung: Bestätigen, ob `INV-VEC-ZEROIZE-1` (a) sofortige Zeroisierung vor Rückkehr von `erase(Purged)` verlangt (dann wartet `erase(Purged)` auf das Auslaufen der aktuellen Reader-Epoche — i. d. R. < 5 ms — und zeroisiert danach deterministisch) oder (b) Zeroisierung beim Drop des letzten `Arc` genügt. Empfehlung: **(a) Epoch-Drain + sofortiges Zeroize vor `Sealed`**, da dies G3 und `INV-VEC-ZEROIZE-1` ohne Abstrich erfüllt.

### 8.4 Abnahme

- `distance_bench` (Dim 1 536): `contextra_vector::cosine_distance` ≤ **1,2×** `contextra_simd::cosine_f32/own_simd` (vorher ~15× langsamer).
- `simd_bench` (Dim 768): `euclidean_f32/own_simd` und `euclidean_f32_bytes/own_simd` auf ±15 % gleichauf (vorher 2,5–3,5× Lücke) und auf Niveau von `simsimd`.
- `proptest` über Dimensionen `1..=4097` (inkl. unaligned Byteslices): relative Abweichung zu `ScalarKernel` ≤ `1e-5`, 0 Panics.
- `rg 'unsafe' crates/contextra-vector/src` bleibt **0 Treffer**.
- Miri (skalare Pfade) + ASan (`contextra-simd`) grün.
- **Nachtrag WP-S1 (N-20, HEAD `7e8e40b46`):** `_mm512_dpbusd_epi32` in `dot_product_u8_avx512vnni` und `cosine_similarity_parts_u8_avx512vnni` per exakter Bias-Korrektur (`b ^ 0x80` + `sum_a << 7` mod $2^{32}$) korrigiert; `avx512bw`-Fallback (`vpmovzxbw` + `vpmaddwd`) ergänzt; `hsum512_*` auf reines `avx512f` (ohne `avx512dq`) umgestellt; `KernelTable::for_target` als gemeinsame Quelle für freie Funktionen und `Dispatcher` vereinheitlicht; fail-closed `try_*_u8`-Fassaden in `contextra-vector` ergänzt. Verifiziert auf `AMD Ryzen 5 3500U` (`avx2`+`fma`), Assembly-Inspektion und algebraischem Modelltest; Hardware-Lauf auf AVX-512-VNNI-CPU steht noch aus.

---

## 9. WP-16: Store-Durchsatz — Flusher Idle-Timer (D-04) & `redb`-Parität

### 9.1 Ist-Zustand [V-Q / V-L]

- `redb_comparative_bench`: Contextra Store war 19,6× langsamer bei `sequential_write` (1,09 s vs. 55,6 ms) und 29,7× bei `mixed_workload` (52,1 ms vs. 1,75 ms), bei Random-Read 1,0× (2,22 µs vs. 2,22 µs).
- **Verifizierte Ursache 1 (N-12):** `WalFlusher` (`crates/contextra-store/src/wal/flusher.rs:260-264`) schläft bei `pending_cmd.is_none() && config.batch_window_micros > 0` (Default `100 µs`) **unbedingt** per `tokio::time::timeout_at`, selbst wenn kein zweiter Writer aktiv ist. Auf Linux kostet jeder `timeout_at` effektiv ~1 ms Timer-Slack — bei 100 sequentiellen Transaktionen allein > 100 ms Leerlauf-Wartezeit plus doppelter Kontextwechsel.
- **Verifizierte Ursache 2:** `redb_comparative_bench.rs` nutzt `TempDir::new()` (Default-`/tmp`) statt `BENCH_DATA_DIR`, und die Anzahl der `fsync`-Syscalls je Commit wurde nie verglichen (Plausibilitätsbruch: 55,6 ms / 100 Commits = 0,56 ms je `redb`-Commit vs. 4,6 ms Python-fsync-Probe).

### 9.2 Zielbild

1. **D-04 im `WalFlusher` vervollständigen (`crates/contextra-store/src/wal/flusher.rs`):**
   - `WalFlusherHandle` führt einen `Arc<AtomicUsize>`-Zähler `in_flight_appends` (analog zu `LsmStorage::in_flight_commits`), der beim Einreihen eines `WalCommand::Append` inkrementiert und beim Abschluss im Flusher dekrementiert wird (RAII-Guard gegen Leaks bei Cancel).
   - Zeile 260 ändern: Das `timeout_at`-Sammelfenster wird **nur** betreten, wenn `pending_cmd.is_none() && config.batch_window_micros > 0 && in_flight_appends.load(Ordering::Acquire) > acks.len()` (es sind also tatsächlich weitere Appends unterwegs, die noch nicht im Kanal angekommen sind).
   - Bei Einzel-Writer (`in_flight_appends == acks.len()`) schreibt und synct der Flusher **sofort ohne Timer**.
2. **Vergleichbarkeit herstellen (`redb_comparative_bench.rs`):**
   - Beide Engines messen im selben `BENCH_DATA_DIR` (validiertes Blockgerät, `require_real_fsync()`).
   - `strace -f -T -e trace=fsync,fdatasync` je Commit protokollieren (Ziel: exakt **1 `fsync`/`fdatasync`** je WAL-Commit, keine redundanten Verzeichnis-/Manifest-Syncs im regulären Commit-Pfad).
   - Klar ausweisen, ob WAL-Encryption/HMAC aktiv ist; zusätzlich Vergleichs-ID „unverschlüsselt vs. verschlüsselt“ führen, damit Integritätskosten transparent sind.
3. **Nachfolgende Optimierung erst nach sauberem Profil (`perf`/`samply`):**
   - Falls nach Schritt 1+2 noch > 3× Lücke bleibt: Allokationen im `put`-/`prepare_batch`-Pfad (Key/Value-Kopien, `spawn_blocking`-Hops, D-08) und Range-Scan-Iterator (6,4× langsamer als `redb`: Block-Cache-Readahead, unnötige `Vec`-Allokationen je Eintrag) gezielt optimieren.
4. **`LSM_Compaction_Extreme_Load` (75 s/Iteration):** In die Nightly-Gruppe verschieben, um Standard-Bench-Läufe schlank zu halten.

### 9.3 Abnahme

- `lsm_commit_probe` (1 Writer, 1 000 Commits à 1 Put): Latenz sinkt deutlich gegenüber vor dem Flusher-Fix; Gruppenbildung bei 32 Writern unverändert oder besser (D-04).
- `redb_comparative_bench` auf validiertem `BENCH_DATA_DIR` mit dokumentierter `fsync`-Anzahl je Commit (1/Commit); Ziel `sequential_write` ≤ **3× `redb`** (Zielwert nach erstem gültigen Lauf auf Zielhardware prüfen).

---

## 10. WP-15: Text — Deutscher Analyzer (6–48× → ≤ 5× EN)

### 10.1 Ist-Zustand [V-Q / V-L]

In `text_bench` ist `analyzer_pipeline_short_de` 38–47× langsamer als EN (77 µs vs. 1,6 µs Median) und `analyzer_pipeline_long_de` 6–13× langsamer (6,5 ms vs. 1,07 ms Median).
Die Code-Lektüre zeigt drei direkte Ursachen in `crates/contextra-text/src/morphology/`:
1. **`Trie` (`trie.rs:10`):** Jeder Knoten besitzt eine eigene `std::collections::HashMap<char, TrieNode>` (SipHash + Heap-Allokation pro Knoten, miserable Cache-Lokalität).
2. **O(n²) Allokationen (`compound_splitter.rs:156, 228-283`):** `decompose` prüft alle `(i, j)`-Teilstrings und ruft in der inneren Schleife `is_valid_component(sub, is_last)` → `normalize_umlauts(sub)` auf, was für **jedes** `(i, j)`-Paar einen neuen `String` allokiert.
3. **Wiederholte Root-Lookups (`compound_splitter.rs:162-180`):** Pro `(i, j)`-Paar wird `self.trie.contains` bis zu **7× ab der Wurzel** durchlaufen (1× direkt + 6× für die Fugenelemente `"en", "er", "es", "e", "n", "s"`), ohne jemals abzubrechen, wenn das Präfix gar nicht im Trie existiert.

### 10.2 Zielbild

1. **Kompakter, cache-lokaler Flat-Trie (`trie.rs`):**
   - Ein einziger `Vec<FlatTrieNode>` (Arena-Indizes `u32`, keine Pointer-Chasing-Maps):
     ```rust
     struct FlatTrieNode {
         children_start: u32,
         children_len: u16,
         is_terminal: bool,
     }
     // Globales, nach (parent, byte) sortiertes Kanten-Array:
     // edges: Vec<(u8, u32)>  (UTF-8-Bytes statt char + SipHash; binäre Suche ab > 8 Kanten, linear darunter)
     ```
   - Aufbau einmalig beim Konstruieren des Splitters (bzw. `OnceLock<Arc<FlatTrie>>` für das Standard-Wörterbuch `DEFAULT_GERMAN_WORDS`, sodass `GermanCompoundSplitter::new()` zusätzlich O(1) wird!).
2. **Einmalige Normalisierung & inkrementeller Präfix-Walk (`compound_splitter.rs`):**
   - Token **einmal** vor der DP-Schleife normalisieren (Stack-Puffer `[u8; 256]` bzw. kleines `String`, wenn Umlaute/ß vorhanden; Fast-Path ohne Kopie, wenn reines ASCII-Kleinbuchstaben-Token) und Byte-Offset-Mapping `norm_to_orig: [u16; 257]` mitschreiben, um am Ende `&'a str`-Slices auf das Originaltoken zurückzugeben.
   - In der äußeren Schleife über `i` (nur erreichbare `dp[i].is_some()`): **ein einziger inkrementeller Trie-Walk** ab `root` über `norm[i..]`:
     - Gibt es für das nächste Byte keine Kante im Trie → **`break`** (sofortiger Abbruch der inneren Schleife!).
     - Ist der aktuelle Knoten `is_terminal`:
       - Position `j` direkt als gültige Komponente eintragen.
       - Zusätzlich (falls `j < n`): prüfen, ob ab `j` ein Fugenelement (`"en"`, `"er"`, `"es"`, `"e"`, `"n"`, `"s"`) folgt und direkt `j + fuge.len()` in `dp` eintragen — **ohne** zusätzlichen Trie-Lookup!
   - **Komplexität:** sinkt von `O(n² · 7 · L)` mit `O(n²)` Heap-Allokationen auf **`O(n · L_max)` mit 0 Heap-Allokationen** im Hot Path!
3. **DP-Tabelle auf dem Stack:** Da `token.len() <= 128` bereits erzwungen ist (`compound_splitter.rs:215`), liegt `dp: [Option<PathNode>; 129]` vollständig auf dem Stack (`Copy`, kein `Vec`).

### 10.3 Abnahme

- **Golden-Tests:** Alle bestehenden Morphologie-/Tokenizer-Tests (`morphology/tests.rs`) und ein neuer Golden-Korpus (≥ 500 deutsche Komposita inkl. Umlaute, `ß`, Fugenelemente, Fachvokabular) liefern **identische** Zerlegungen vor und nach dem Umbau.
- `text_bench` (im sauberen Lauf, CV < 15 %): `analyzer_pipeline_short_de` ≤ **5×** `analyzer_pipeline_short_en` (vorher 38–47×); `german_morph_tokenizer_sample` ≥ **10×** schneller.
- `dhat` / Allokations-Test: 0 Heap-Allokationen pro `decompose`-Aufruf für ASCII-Tokens (abgesehen vom Rückgabe-`Vec`).

---

## 11. WP-12: Engine & Facade — Verbleibende Rotfälle

### 11.1 Ist-Zustand [V-Q / V-L]

| Test | Stand auf `be046583d` | Maßnahme |
| --- | --- | --- |
| `test_tdel_1_canary_bytes_erased_after_compaction` | **Erledigt (D-01):** bereits ersetzt durch `test_tdel_1_canary_bytes_erased_after_erase_purged` (`deletion_e2e.rs:62`) | Nur noch Nachweis im sauberen Lauf + ergänzenden Negativtest `test_delete_is_retire_not_purge` sicherstellen |
| `test_tdel_3_proof_verification_fails_with_invalid_key` | **Defekt (`deletion_e2e.rs:141`):** prüft keinen Proof, sondern legt nur eine Collection an | Echten Test implementieren: Deletion-Proof erzeugen, mit gültigem Schlüssel `Ok`, mit falschem Schlüssel `Err` prüfen |
| `open_compliance_profile_succeeds_without_license` | **Rot (`wiring_matrix.rs:77`):** `PerformanceProfile::Compliance` verlangt `FeatureRing::Sovereign` (`license.rs:57`), obwohl der Testkommentar behauptet, das Lizenz-Gate sei entfernt | **Entscheidung [O] vor Fix:** (A) Compliance-Profil ohne `Sovereign`-Lizenz öffnen (Empfehlung laut Testkommentar) oder (B) Gate bleibt und Test prüft `LicenseError::NotActivated`. Nach Produkt-Freigabe als ADR dokumentieren |
| `test_tenant_drop_collection_invalidates_cache_and_clears_data` | **Rot (`tenant_index_persistence_reload.rs:82`):** `Error: Erased` beim sofortigen Wiederanlegen | **Entschieden in D-06:** Name bleibt bis `ErasureState::Completed` gesperrt (`Err(ContextraError::Erased)`). Test auf `drop_collection_with_erasure` + `wait_completed` umstellen; zweiten Test ergänzen, der `Err(Erased)` **vor** `Completed` verifiziert |

Für das umfassende Commit- und Recovery-Redesign der Engine (1 durabler Commitpunkt statt 4, Wegfall der fehlerhaften Kompensation) gilt weiterhin `docs/contextra-engine-implementierungsspezifikation.md` (WP-E0…WP-E8).

### 11.2 Abnahme

- `stress__contextra` und `stress__engine` in allen vier Modi (`par`, `t1`, `t2n`, `--ignored`) mit **0 Rotfällen**.

---

## 12. WP-5, WP-8, WP-9, WP-10, WP-11: Sicherheit, Qualität, Supply Chain, Doku

### 12.1 WP-5: WAL-Integritätsschlüssel (D-02, D-03)

- Dateirechte `0600` beim Anlegen von `.wal_integrity_key` erzwingen (`OpenOptionsExt::mode(0o600)` unter Unix) und beim Öffnen prüfen (bei weitergehenden Bits Fehler im Profil *Regulated*, Warnung in *Standard*).
- Schlüsselmaterial im RAM ausschließlich in `Zeroizing<[u8; 32]>` halten.
- `KeyManager` als Standard-Produktionspfad; Dateifallback nur bei explizitem `allow_legacy_integrity_key_fallback = true`.
- Test: Schlüsseldatei mit `0644` wird im *Regulated*-Profil abgelehnt.

### 12.2 WP-8: Panic-Oberfläche im Durability-Pfad (P-01..P-04)

- Ist-Stand: 2 529 `unwrap`/`expect`/`panic!`/`todo!`/`unreachable!` im Produktionscode, davon 1 255 in `contextra-store`, 584 in `contextra-graph`, 445 in `contextra-engine`.
- **Reihenfolge:** Zuerst WAL-, Flush-, Manifest- und Recovery-Pfade in `contextra-store` auf `Result` umstellen (jeder Umbau im Schreibpfad mit Crash-/Fault-Injection-Test nach AGENTS Regel 4).
- **Ratchet:** `.panic-baseline.json` pro Crate über `tools/zero_panic_analyzer.py` einführen; CI bricht ab, sobald eine Crate-Zahl steigt. Mechanische Mutex-Poison-Stellen über `parking_lot` oder typisierte Fehler auflösen.

### 12.3 WP-9: Statische Gates (`fmt`, Clippy, Deep-Checks)

- **Format (C-06):** Einmaliger reiner `cargo fmt --all`-Commit (in `.git-blame-ignore-revs` eintragen), danach `cargo fmt --all --check` als Pflicht-Gate.
- **Clippy (C-02, C-03):** Runner und CI nutzen `cargo clippy --workspace --all-targets --keep-going --message-format=json`, damit ein Fehler in einem Ring-0-Crate (`graph`/`text`) nicht länger die Prüfung von `contextra-store` verhindert. Rest-Lints (nach bereits erledigtem `contextra-vector`) crate-weise abbauen: `contextra-graph` (100), `contextra-text` (76, inkl. `duplicated_attribute` in `erasure.rs:2` und Leerzeile in `index_struct.rs:401`), `contextra-crypto` (34), `contextra-testkit` (5), `contextra-rank` (3), danach `contextra-store`.
- **Schichtverletzung (C-05):** `HnswDeletionError` / `ContextraError::GraphRepairFailed` aus `contextra-types` gemäß D-13 bereinigen.
- **Tiefenprüfungen (U-03, L-03):** Aussage „alle erhalten Miri/ASan“ in `summary.md` sofort an tatsächliche Ergebnisse koppeln (nur bei `PASS` ausgeben). Miri (skalare Pfade + `contextra-sys` ohne `mlock`/`mmap`, siehe D-05), ASan, 6× Loom-Targets und 21 Fuzz-Targets (5 min/Target) in einen eigenen **Nightly-Workflow** auslagern.

### 12.4 WP-10: Supply Chain (S-01..S-05)

| Advisory | Crate | Maßnahme |
| --- | --- | --- |
| `RUSTSEC-2026-0253` (unsound, `pop()`) | `lru 0.16.4` | Auf gepatchte Version heben; falls nicht verfügbar, Nutzung von `pop()` prüfen und befristete Ausnahme mit `expires` in `deny.toml` |
| `RUSTSEC-2026-0386` (unsound, `AsyncFd::new`) | `tokio 1.53.1` | Auf gepatchte Version heben; `AsyncFd`-Nutzung im Workspace per `rg` prüfen |
| `RUSTSEC-2026-0620` (AVX-512, nur Nightly) | `curve25519-dalek 4.1.3` via `ed25519-dalek 2.2.0` | Upgrade auf `ed25519-dalek 3.0.0` + `curve25519-dalek >= 5.1.0` (API-Migration in `contextra-crypto` prüfen) |
| `RUSTSEC-2025-0141`, `-0057` (unmaintained) | `bincode 1.3.3`, `fxhash 0.2.1` | P3-Migration auf `postcard`/`bincode 2` bzw. `rustc-hash`/`ahash` |
| `deny.toml` Ausnahmen (S-04, S-05) | `instant` (falscher Kommentar), tote `paste`/`rustls`-Ausnahmen, `scc` ohne Begründung, `cpufeatures` Duplikat | Tote Ausnahmen löschen, Kommentar korrigieren, jede verbleibende Ausnahme mit Begründung + Ablaufdatum versehen |

### 12.5 WP-11: Dokumentation & Errata

- `INV-FSYNC-1` normativ in `docs/SPEC.md` (Anhang A Erratum) verankern; tote Querverweise (`SPEC §18.4`, `SPEC §12.1`) im Code korrigieren.
- `docs/erasure/13-contextra-testkit.md` anlegen (E-06: Fault-VFS, `ManualClock`, `bench_support`, `WalFaults`).
- `CLAUDE.md` §3 (Toolchain 1.89.0 vs. `env.txt`) und §5 (hartcodierter HEAD `d5fa77f`) bereinigen.

---

## 13. Gesamtabnahme (Definition of Done)

Ein Release-Kandidat bzw. der Abschluss der Stabilisierungs- und Benchmark-Kampagne ist erreicht, wenn **alle** Kriterien gleichzeitig erfüllt sind:

1. **Durability & Store:** `cargo nextest run -p contextra-store --locked --features fault-injection,inspect,legacy-wal-key,test-hooks` läuft über alle 141 Binaries mit **0 Rotfällen** in 3 Wiederholungen; `failed_commit_seq_gap_restart` und `test_crash_kill_durability` (50/50) grün.
2. **Engine & Facade:** `stress__contextra` und `stress__engine` 0 Rotfälle in allen 4 Modi.
3. **Messvalidität:** Ein vollständiger Benchmark-Lauf auf validiertem Blockgerät (`Swap = 0`, `RLIMIT_MEMLOCK` gesetzt, `findmnt -T` protokolliert, **0 `PENDING`** ohne `abbruchgrund`, keine absoluten `/home/`-Pfade).
4. **Performance-Gates (im sauberen Lauf, CV < 15 %):**
   - **Graph (WP-13):** `binary_edge_insert` Skalierungsfaktor `5k/15k` zu `1k/3k` ≤ 6× (Exponent ≤ 1,15); `harness_scale__100000` grün bei ≤ 4 GiB RSS.
   - **Vector/SIMD (WP-14):** `contextra_vector::cosine_distance` (1 536 d) ≤ 1,2× `contextra_simd::cosine_f32/own_simd`; `euclidean_f32` und `euclidean_f32_bytes` auf ±15 % gleichauf.
   - **Store (WP-16):** `fsync`-Zähler = 1 je Commit; `lsm_commit_probe` ohne Idle-Timer-Overhead; `sequential_write` ≤ 3× `redb` im selben `BENCH_DATA_DIR`.
   - **Text (WP-15):** `analyzer_pipeline_short_de` ≤ 5× EN bei identischen Golden-Ausgaben.
5. **Hygiene & Gates:** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --keep-going` (Ratchet), `cargo deny check`, `cargo audit` grün; 0 Schlüssel-/Temp-Dateien im Git-Index; Nightly-Job für Miri/ASan/Loom/Fuzz eingerichtet und mindestens einmal dokumentiert gelaufen.
