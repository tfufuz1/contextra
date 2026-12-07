# Contextra – Schwachstellen-Inventar (verifiziert)

**Stand:** Klon `2ac8f50` (einzelner Commit „Shell-Commit“, 07.12.2026), Toolchain 1.89.0. **Methode:** `evidence/` (23 Läufe) gesichtet, jede Aussage gegen den Produktionscode am HEAD gelesen. Testcode wurde mit einem klammerbewussten `#[cfg(test)]`-Filter ausgeschlossen. Zusätzlich lief `cargo clippy --workspace --lib --bins --locked` (0 Warnungen, 0 Fehler). **Grenzen:** Keine Tests, Benches, Loom, Miri oder Fuzz am HEAD ausgeführt. Evidenzbefunde stammen aus fremden Läufen auf älteren Ständen (die Commit-Hashes der Läufe liegen nicht in der Einzel-Commit-Historie des Klons und sind nicht abgleichbar). Schweregrade sind meine Einschätzung: **K** kritisch, **H** hoch, **M** mittel, **N** niedrig.

## 1. Ergebnis in Kürze

- Die Kernbefunde der zwei vorliegenden Analysen (SV-01 bis SV-08) sind am Code **bestätigt**. Vier Punkte brauchten Korrekturen (Abschnitt 2).
- Zwei meiner eigenen früheren Befunde waren **falsch bzw. veraltet** und sind hier zurückgenommen (B3, D2).
- Der Produktionscode ist bei den mechanischen Regeln sauber: 0 `unwrap`/`expect`/`panic!`, kein `unsafe` außerhalb `sys`/`simd`, kein Netzwerk im MCP, kein bestätigtes Lock über `.await`.
- Die gravierendsten Risiken liegen in der **Konsistenzarchitektur** (Saga statt Commit, Vektorsignal nicht snapshot-treu), in der **WAL-Recovery** (stilles Verwerfen eines beschädigten letzten Frames, kein Salvage), in der **Observer-Zustellung** (profilabhängige Panic-Isolation, verlustbehaftet) und in **lückenhafter Verifikation** (Loom, Miri, Fuzz, E2E, Panic-Scanner).

## 2. Verifikation der Behauptungen aus dem Zwischenstand

| ID | Behauptung | Ergebnis | Beleg am HEAD |
| --- | --- | --- | --- |
| SV-01 | Vektorsignal nicht snapshot-treu | **Bestätigt** | `vector_index_impl.rs:290` (`seq = tx.inner()`, also Engine-TxId); `core_rebuild.rs:423–427` (`do_delete` entfernt sofort aus `doc_to_node`, setzt globales `deleted_nodes`); `collection/search/filtered.rs:219` ruft `search_filtered` ohne Sequenz, erst die Hydration filtert |
| SV-02 | Saga, verschluckte Marker, `Ok(())` bei unsicherem Commit | **Bestätigt** | `db_transaction_commit.rs:285–305` (Stage-1-Marker: `if let Ok` und `let _ =`), `:362–367` (Ersatz `b"{}"`), `:387–399` (Fehler nur geloggt, danach `Ok(())`) |
| SV-03 | Kompensation asymmetrisch, Graph-Kompensation unerreichbar, Tenant fest 1 | **Bestätigt** | `compensating_actions.rs:255–285` (HNSW-Delete, Fehler nur geloggt, Schleife läuft weiter); `db_transaction_commit.rs:325` (`TenantId::try_new(1).unwrap_or_default()`); `:351` (Graph-Aktion wird nach dem letzten fehlbaren Schritt eingereiht) |
| SV-04 | `load_index` baut still unvollständig auf | **Bestätigt** | `collection/mod.rs:579–609` (`Err(_) => continue`; ganzer Scan im `Vec`; „default“ scannt Präfix leer) |
| SV-05 | Open-Verfügbarkeit hängt an der Historie | **Bestätigt, präzisiert** | `contextra_impl/lifecycle.rs:218–229` (30-s-Timeout, Fehler), `:394–416` (`scan_prefix` über alle `__tx_intent:`). Die einzigen Löschpfade (`collection/maintenance.rs:239,368`) betreffen Consolidation- und wiederhergestellte Pending-Intents. Ein Löschpfad für erfolgreich abgeschlossene `Committed`-Marker fehlt (Ergebnis einer Suche, kein Beweis) |
| SV-06 | `seq_log` quadratisch und unbegrenzt | **Bestätigt** | `seq_log.rs:164–178` (`rfind` über alle Einträge je Insert), `:194–211` (linearer `is_visible`), `vector_index_impl.rs:346–351` (Klon des ganzen Logs je Suche); `compact_seq_log` hat nur Test- und Loom-Aufrufer |
| SV-07 | WAL V4: Gap-Regel, CRC-32, Ganzdatei-Replay, kein Salvage | **Bestätigt, mit Ergänzung** | `wal/v4.rs:9–11,83–112`; `wal/io.rs:70–80`; `RecoveryPolicy::Quarantine` existiert nur für SSTables (`lsm/recovery.rs`) |
| SV-08 | Panic-Ratchet umgehbar | **Teilweise bestätigt** | `tools/zero_panic_analyzer.py:~82` setzt `in_test_module = True` bei `#[cfg(test)]` **oder** `#[test]` in einer Zeile. Reine `//`-Zeilen werden vorher übersprungen, die Aussage „auch in einem Kommentar“ gilt nur für nachgestellte Kommentare. Dass das Flag nie zurückgesetzt wird, habe ich im gelesenen Ausschnitt nicht gesehen, die ganze Datei aber nicht geprüft. `bench_lib/workspace.py:~185` schneidet beim ersten `#[cfg(test)]` ab (bestätigt, siehe SV-08 unten) |

**Zählungen:** `unsafe` in `simd` 329, `sys` 17 (bestätigt); `let _ =` in Store 75, Testkit 62, Ports 26, Engine 17 (bestätigt); `unwrap_or_default` in Engine 22, Store 21, Vector 12 (bestätigt).

**Korrekturen an den übernommenen Aussagen:**

1. **E2E:** „CLI danach teilweise nachgezogen“ trifft am HEAD **nicht** zu. `crates/contextra-cli/src/lib.rs:41–46` kennt nur `Gui` und `Mcp`. `ingest`, `search`, `delete` fehlen weiterhin (D1).
2. **K-013** (Telemetrie-Write im Suchpfad als Default aktiv) ist am HEAD **veraltet**: Das Feature `partial-index-rebuild` ist in keinem Crate-Manifest aktiviert (nur die Definition in `contextra-vector/Cargo.toml:48`).
3. **K-002, K-003, K-038** sind behoben, stehen aber in `KNOWLEDGE.md` noch als offen.
4. **Ihr „Missbrauch nicht belegt“ bei SV-08** gilt weiter für konkrete Verstöße (mein Scan findet 0), der **Blindfleck ist aber messbar**: Der Cut-Scanner übersieht in 17 Dateien zusammen rund **5 900 Produktionszeilen** (u. a. `store/lsm/recovery.rs` 980, `store/wal/mod.rs` 904, `vector/hnsw/types.rs` 833, `engine/collection/mod.rs` 540). Beispiel: `graph/csr/inner/cow.rs` hat `#[cfg(test)]` schon in Zeile 15.

**Von mir zurückgenommen:**

- **B3** (`traversal_tracker.write()` im Suchpfad als Befund): Der Code liegt hinter einem Feature, das nirgends aktiviert ist. Kein Default-Befund.
- **D2** (`block_next_sync` ohne `cfg` in der Release-API): falsch. `wal/mod.rs:5–6` gated `pub mod fault` mit `#[cfg(feature = "fault-injection")]`.

## 3. Inventar

### A. Durability, WAL, Recovery

| # | Ort | Befund | Schw. |
| --- | --- | --- | --- |
| A1 | `wal/v4.rs:83–112`, Test `damaged_last_frame_is_a_torn_tail` | Ein beschädigter **letzter** Frame (Bitrot, Teilschreibung nach Ack) gilt als Torn Tail und wird nur mit `warn!` abgeschnitten. Ein bereits bestätigter Commit kann damit still verloren gehen. Die Spec räumt die Grenze ein (`v4.rs:7–8`), bietet aber keine Gegenmaßnahme (kein Tail-Marker, keine Kette, CRC-32 ohne Manipulationsschutz) | **H** |
| A2 | `wal/v4.rs:~25–32` vs. `ENTSCHEIDUNGEN.md` D-56 | Die Norm verlangt „lückenlos anschließende `seq_no`“, der Code prüft nur „gültiger Frame mit größerer Sequenz“. Abweichung ohne Erratum (Regel 1 in AGENTS.md) | **M** |
| A3 | `wal/v4.rs:~25` (`has_later_frame`) | Byte-Scan über den Rest der Datei ab jedem Offset, mit CRC je plausiblem Kandidaten. Im Fehlerfall mindestens O(n) Vorprüfungen, bei absichtlich präparierten Dateien deutlich teurer | **N** |
| A4 | `wal/io.rs:70–80` | Replay liest die ganze WAL-Datei in einen `Vec` (Speicher proportional zur Segmentgröße beim Open, Verstoß gegen das RAM-Ziel P2) | **M** |
| A5 | `lsm/recovery.rs`, `lsm/config.rs:71` | Salvage/Quarantäne gibt es nur für SSTables. Ein Mid-Log-Defekt im WAL blockiert das Öffnen dauerhaft (fail-stop ohne Reparaturpfad) | **M** |
| A6 | `lsm/config.rs:47–54` | Im `Buffered`-Modus kann nach Stromausfall laut eigener Doku „Korruption“ gemeldet werden, obwohl nur ein ungesyncter Rest fehlt | **M** |
| A7 | Evidenz `hd-store-nextest` (30.11.) | Store öffnete nach SIGKILL in 7 von 12 Läufen nicht (`wal-…000.log` fehlte). K-020 zeigt, dass `crash_kill_durability` später leer lief (Exit 0 ohne Schreibvorgang). Status am HEAD **unbekannt** | **K (offen)** |
| A8 | Evidenz `hd-store-nextest` | `chaos_task_massacre` (Schlüssel fehlt in bestätigten Commits), `fsync_timeout_triggers_clean_rollback` (Schlüssel einer abgebrochenen Tx nach Neustart sichtbar). K-023, K-024, K-026, K-029 beschreiben verwandte Fixes, ein Nachweis grüner Läufe fehlt | **H (offen)** |
| A9 | `wal/flusher.rs:410–801` | `let _ = ack.send(...)`: Bei abgebrochenem Commit ist der Ausgang möglicherweise durable, der Aufrufer erfährt es nicht, und es gibt keinen Zähler | **M** |
| A10 | Evidenz `store-commit-durchsatz`, Abschn. 5 | `test_flusher_rollback_after_partial_append_failure` erwartet Seqs 1 und 3, Replay meldet `Sequence gap detected`. Widerspruch zu `test_sequence_number_gap_rejected` (Crypto). Entweder Testorakel oder Seq-Semantik falsch | **M** |

Bestätigt **positiv**: fsync-Fehler vergiften den Handle (`wal/flusher.rs:41–82`, `compare_exchange` auf erste Ursache), Schreibfehler ebenso. 1,00 fsync je Commit (Evidenz, alter Stand).

### B. Observer und Panic-Isolation

| # | Ort | Befund | Schw. |
| --- | --- | --- | --- |
| B1 | `lsm/observer.rs:146`, `Cargo.toml:156,168,173` | Panic-Isolation per `catch_unwind` wirkt nur im Profil `release` (`panic="unwind"`). `release-dist` und `release-abort` setzen `panic="abort"`: Ein panickender Observer beendet dort den Prozess. Zugesicherte Fail-open-Semantik ist profilabhängig | **H** |
| B2 | `observer.rs` (`DEFAULT_MAX_OBSERVER_LATENCY` = 1 ms; `notify_with_context`) | Synchroner `recv_timeout` im Commit-Pfad mit 1-ms-Limit verwirft Events schon bei Scheduler-Jitter und sperrt den Observer für 1 s. `entries.to_vec()` klont je Observer und Commit. Evidenz: `observer_blocking_failopen` (Close 1,32 s statt <500 ms), `campaign_observer_blocking_fail_open_stress` (Einbruch 3,1 s), `wal_observer` (≥ 50 ms) | **H** |
| B3 | `observer.rs`, `AsyncObserverAdapter::on_commit` | `try_send` ohne Fehlerbehandlung, Event geht bei vollem Kanal lautlos verloren, und `entries` wird zu einem leeren Batch | **H** |
| B4 | `observer.rs`, `BoundedObserverWorker::new` | `thread::Builder::spawn(..).ok()` verschluckt Spawn-Fehler, der Worker wird ohne Thread registriert. `_thread_handle` wird nie gejoint | **M** |
| B5 | `vector/compute_pool.rs:77` | `catch_unwind` schluckt Job-Panics (nur Log). Kommentar nutzt den Marker `// SAFETY:` ohne `unsafe` | **N** |

### C. Nebenläufigkeit und Latenz

| # | Ort | Befund | Schw. |
| --- | --- | --- | --- |
| C1 | `store/memtable.rs:158–193` (`merge_range`) | Hält die Read-Guards aller 16 Shards während des gesamten Merge-Laufs inklusive Nutzer-Callback `visit`. Schreiber warten auf den langsamsten Callback. Jeder Range-Scan berührt alle Shards | **M** |
| C2 | Evidenz `stress__store` (9 bzw. 10 flaky in zwei Läufen) | `wal_truncate_ordering::proof_concurrent_flush_and_truncate` (Timeout, in 4 von 6 Läufen rot), `group_commit_stress` (P50 16,5 ms statt <10 ms), mehrere Proptest-Timeouts, `wal_backpressure`. Das Truncate-Muster erwies sich laut PROGRESS.log (WP-2, 06.12.) als echte Konsistenzfehler-Ursache | **H** |
| C3 | `mvcc/ssi.rs:35,61–73` | `AHashMap` (zufälliger Seed je Prozess) im SSI-Zustand. Keine Iteration mit Entscheidungswirkung gefunden. Verstoß gegen die P28-Regel (BTreeMap), ohne belegte Folge | **N** |
| C4 | `lsm/config.rs:94` | `ssi_max_tracked_keys` = 1 000 000. Langlebige Leser koppeln die Verfügbarkeit (fail-closed bei Überschreitung). WP-1 (D-78, 06.12.) soll das per Coarsening mildern, nicht nachgemessen | **M** |

### D. Snapshot-Isolation und Korrektheit

| # | Ort | Befund | Schw. |
| --- | --- | --- | --- |
| D1 | siehe SV-01 | Vektorsignal nicht snapshot-treu (Engine-TxId vs. Store-Seq, sofortige globale Löschung, nach Neustart eine einzige `insert_seq`) | **H** |
| D2 | `store/lsm/ops/read.rs:34–47`; `engine/collection/crud/{insert,update,delete,links}.rs`; `relate.rs:38` | `get_at_seq_tracked(tx, key, u64::MAX)`: Lesen am neuesten Stand, Registrierung mit `snapshot_seq.min(current_seq)`. Laden von `current_seq` und Lesen sind nicht atomar (Abweichung in konservativer Richtung). Es gibt keinen stabilen Begin-Snapshot je Tx | **M** |
| D3 | `read.rs:49–67` (`scan_prefix_tracked`) | Snapshot je Scan frisch aus `last_applied_seq`. Zwei Scans derselben Tx können verschiedene Snapshots sehen | **M** |
| D4 | `engine/…/builder_exec.rs:177`, `engine/src/export.rs:151` | `TxId::new(u64::MAX)` als Ersatzkontext im Query- und Exportpfad. Fehlender Kontext wird still als „spätester Zeitpunkt“ gelesen | **M** |
| D5 | `vector/hnsw/seq_log.rs:164–211` | siehe SV-06: O(n) je Insert und je Kandidat, Log wird je Suche geklont, `compact_seq_log` ohne Produktionsaufrufer | **H** |
| D6 | `engine/collection/mod.rs:579–609` | siehe SV-04. Dazu: `DocId::from_key(..)?` bricht den ganzen Open ab, JSON-Fehler dagegen werden übersprungen (inkonsistent). HNSW-Persistenz (`save`/`load_mmap`) hat außerhalb der Vektor-Crate keinen Aufrufer (K-036 bestätigt) | **H** |
| D7 | Evidenz `bench-20261205T071236` | `contextra-db`-Tests rot (`drop_collection` hinterlässt Daten, Dimension-Mismatch, PathRag unter Snapshot-Isolation, Split-Brain-Orphan). Die Crate existiert nicht mehr, Fortbestehen in der Engine ungeprüft | **M (offen)** |

### E. Engine-Saga (siehe auch SV-02/03)

| # | Ort | Befund | Schw. |
| --- | --- | --- | --- |
| E1 | `transaction/db_transaction_commit.rs:224–399` | Ein Insert besteht aus mehreren durablen Store-Commits (Intent, Daten, Stage-1-Marker, Committed-Marker) plus Index-Commits. Daten werden nach Phase (b) sichtbar und bei späterem Fehler zurückgezogen. Der Aufrufer erhält bei fehlendem Committed-Marker `Ok(())` | **H** |
| E2 | `compensating_actions.rs:255–285` | Index-Kompensation löscht bedingungslos statt den Vorzustand herzustellen (KV-Kompensation stellt Altwerte wieder her). Delete-Fehler werden geloggt, die Schleife läuft weiter: Teilkompensation ohne Fehlersignal | **H** |
| E3 | `db_transaction_commit.rs:325` | Hartkodierte Tenant-ID 1 in der HNSW-Kompensation (`unwrap_or_default`) | **M** |
| E4 | `db_transaction_commit.rs:351` | `CompensateGraphAction` wird erst nach dem letzten fehlbaren Schritt eingereiht und ist praktisch unerreichbar | **M** |
| E5 | `db_transaction_commit.rs:362–367`; `transaction/cleanup.rs:111,115` | Ersatzmarker `b"{}"` bei Serialisierungsfehler. `scan_pending_intents` (`lifecycle.rs:397–410`) deutet unlesbare Werte als „nicht pending“, ein solcher Marker entzieht den Intent der Recovery | **N** |
| E6 | `lifecycle.rs:231–245` (`collection_name_from_key`) | `__tx_intent:`-Schlüssel werden pauschal der Collection „default“ zugeordnet. Reparatur nicht-default Collections ist damit **zu prüfen** (nur gelesen, nicht verifiziert) | **M (zu prüfen)** |
| E7 | `lifecycle.rs:218–229` | Hartes 30-s-Timeout bei `repair_on_open`, Folge: Open schlägt fehl, Recovery wird beim nächsten Start neu begonnen | **M** |
| E8 | siehe SV-05 | `Committed`-Marker wachsen unbegrenzt (kein Löschpfad gefunden), `scan_prefix` materialisiert sie bei jedem Open | **M** |

### F. Verifikation und Prozess

| # | Ort | Befund | Schw. |
| --- | --- | --- | --- |
| F1 | `tests/e2e/tests/e2e.rs:30,225`; `contextra-cli/src/lib.rs:41–46` | E2E ruft `contextra ingest` auf, das CLI kennt nur `gui` und `mcp`. `stress__e2e` ist strukturell rot, das Ende-zu-Ende-Gate schützt nichts | **H** |
| F2 | `tools/zero_panic_analyzer.py:~82`, `tools/bench_lib/workspace.py:~185` | Zwei Scanner mit unterschiedlicher Testcode-Heuristik, beide baseline-basiert („darf nur sinken“). Cut-Scanner verdeckt \~5 900 Produktionszeilen in 17 Dateien | **H** |
| F3 | Evidenz `bench-20261202T011303Z-b792f7f32` (Deep-Stufe) | Loom: `engine`, `store`, `mvcc`, `vector` kompilieren nicht (E0658/E0432/E0308); `testkit` ist laut Report eine **Attrappe** (8 grüne Tests, kein Produktionscode); `crypto`, `graph` ohne Modelle. Miri: `store` und `sys` rot, `simd` grün. Fuzz: 7 Targets (`crypto`, `mcp` ×2, `text` ×2, `vector` ×2) scheitern am Manifest-Parse, darunter der JSON-RPC-Parser und der Prompt-Injection-Guard der **untrusted-stdio-Eingabe**. Status am HEAD nicht geprüft | **H** |
| F4 | Evidenz `bench-*` | Bench-Gültigkeit: `competitive_kv` INVALID (Budget 5 400 s), `checkpoint_bench`/`crypto_benchmarks` DEGRADED, letzte Läufe unvollständig (80–104 PENDING), `RLIMIT_MEMLOCK` 8 KiB lässt `mlock(FailClosed)` vermutlich scheitern | **M** |
| F5 | `store/Cargo.toml:22` | `encryption-at-rest = []` ist als leeres Feature weiter deklariert (und in `workspace.lints` als erlaubtes cfg geführt), der Guard `test_no_encryption_or_legacy_features` verlangt die Entfernung (laut Evidenz rot) | **N** |
| F6 | `store/wal/mod.rs:136–200` (`contextra_loom`, non-unix) | Sechsfach verschachtelte `unwrap_or_else`-Kette bis zu `loop {}`: Umgehung der `unwrap`-Lints statt Design. Mock-`remove_file` liefert still `Ok(())` | **N** |
| F7 | `contextra-text/src/lib.rs:358–359`, `morphology/tests.rs:246–261`, `collection/mod.rs:~577` | Eingebettete „REVIEW-PASS“-, „zero unsafe verified“- und „RESOLVED“-Kommentare mit Zeitstempeln. Nicht maschinell prüfbar, veralten | **N** |
| F8 | `tools/local-llm/contextra-dev/src/main.rs:29,33,85` | Hartkodierter Pfad `/home/freddy/Projekte/contextra` als Default, ebenso in `systemd`-Unit und Doku | **N** |
| F9 | `KNOWLEDGE.md` | Behobene Defekte (K-002, K-003, K-038) und der veraltete K-013 stehen als offen. Der Anti-Bloat-Anspruch (≤ 200 Zeilen) ist nicht eingehalten | **N** |
| F10 | `store/io_seam`-Guard | `production_code_does_not_grow_direct_fs_usage` laut Evidenz rot (24 direkte fs-Aufrufe, Limit 20). Meine Zählweise weicht ab, nicht unabhängig bestätigt | **N** |

### G. Offene Performance-Schulden (Evidenz, nicht neu gemessen)

- Range-Scan 3,15× redb: `StorageEngine::scan` liefert `Vec<(Vec<u8>, Vec<u8>)>` (`ports/src/storage.rs:242`), 1 000 Allokationen je 500 Einträge.
- `BoxFuture` je `put`/`commit` (ca. 2,2 KB je Commit).
- Distanz-Validierung (WP-14): `compute_distance` untrusted 1,44–1,59× statt ≤ 1,5×.
- Frühere Spec-Zahlen „19,6× / 29,7× langsamer als redb“ waren tmpfs-Artefakte, auf ext4 gemessen 1,26× bzw. 1,68×.

## 4. Geprüft und sauber (nur „keine Treffer im Prüfumfang“)

- **Panic-Fläche:** 0 Treffer für `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, `unreachable!`, `dbg!` im Produktionscode (die drei `expect` aus K-001 in `cow.rs:183,191,292` sind `#[cfg(test)]`).
- **Unsafe:** außerhalb `contextra-sys`/`contextra-simd` keines (nur Testcode-Allokatoren in `tests/`). `store` hat 0.
- **MCP:** keine `TcpListener`, `std::net`, `reqwest`, `hyper`.
- **Lock über `.await`:** 16 Heuristik-Treffer, alle gelesenen waren Fehlalarme. Clippy-Lint `await_holding_lock` steht auf `deny`.
- **Falschmeldung der Evidenz:** „store=1 unsafe“ ist ein Falschpositiv (K-001).

## 5. Maßnahmenplan

1. **Durability zuerst:** A7, A8, A10 deterministisch mit `CrashVfs` reproduzieren (und prüfen, dass Subprozess-Tests wirklich schreiben, K-020). Danach A1 entscheiden: Tail-Marker oder Frame-Kette, damit ein beschädigter letzter Frame nicht still einen bestätigten Commit verwirft.
2. **Observer-Vertrag:** B1–B4 gemeinsam: asynchrone Zustellung mit Zähler und Backpressure, keine Tx-Klone je Commit, Abort-Profil auf den Observer-Pfad testen oder dokumentieren.
3. **Saga auflösen:** E1–E4 entsprechend D-67 (ein Batch-Frame, deterministische Anwendung). Bis dahin: Fehler des Committed-Markers an den Aufrufer geben, Kompensation auf Vorzustand umstellen, Tenant aus dem Kontext statt Konstante.
4. **Snapshot-Disziplin:** D1–D4 über einen Typ `CommitSeq` und einen je Tx gepinnten Begin-Snapshot (D-66).
5. **`seq_log` begrenzen:** `compact_seq_log` an Reaper/Snapshot-Registry hängen, `is_visible` über Index, kein Klon je Suche.
6. **Open-Pfad:** `load_index` streamen und Fehler zählen/melden; `Committed`-Marker bereinigen; E6 prüfen; Timeout durch fortsetzbare Recovery ersetzen.
7. **Verifikation reparieren:** F1 (CLI-Kommandos oder Test deaktivieren und als „nicht aktiv“ führen), F2 (ein Scanner mit AST-basiertem Testcode-Filter, Ziel 0 statt Baseline), F3 (Loom-Builds, Attrappe ersetzen, Fuzz-Manifeste reparieren, insbesondere MCP).
8. **Hygiene:** C1, C3, F5–F9.

## 6. Was ich nicht geprüft habe

Erasure-Kette und Löschgarantien (G1/G3), Manifest-Reihenfolge, Veröffentlichung von `visible_seq`, `block_on` im Text-Scanner, MCP-Injection-Guard-Reihenfolge, Windows-`sync_parent`, vollständige Slice-Indexierung (verlasse mich auf das grüne Lint `indexing_slicing`), alle Evidenz-Befunde mit „nur Evidenz“ ohne Reproduktion (A7, A8, A10, C2, D7, F3, F4, F10).
