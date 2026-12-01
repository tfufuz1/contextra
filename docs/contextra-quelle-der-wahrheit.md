# Contextra – Stabilisierungs- und Qualitätsspezifikation (Quelle der Wahrheit)

*Principal-Rust-Review (Systemprogrammierung, Durability, Concurrency, RAG-Speicherkerne) · Stand HEAD `1014edda5` (01.12.2026)*

## 0. Geltung, Methode, Grenzen

Dieses Dokument ist eigenständig. Es ersetzt alle früheren Stabilisierungs-, Befund- und Benchmark-Spezifikationen vollständig und verweist auf keine davon. Maßgeblich sind der Quelltext am genannten HEAD und die im Repository abgelegte Evidenz.

**Methode.** Das Repository wurde geklont und statisch gelesen: Quelltext, Tests, Benchmarks, Runner, Evidenz-Logs, `Cargo.toml`, `Cargo.lock`, `deny.toml`, `.gitignore`. Jeder Befund wurde gegen `1014edda5` geprüft, nicht gegen einen älteren Stand. Seit dem Stand `7e8e40b46` kamen drei Commits hinzu (u. a. das neue Crate `contextra-ingest` mit 140 Dateien und 30 666 eingefügten Zeilen, VNNI-Korrektur in `contextra-simd`, Fail-closed-Fassaden in `contextra-vector`).

**Verifikationsgrenze (verbindlich).** In der Prüfumgebung sind weder `cargo` noch `rustc` verfügbar. **Nichts wurde kompiliert, getestet oder gemessen.** Jede Aussage zu Verhalten, Laufzeit oder Kompilierbarkeit ist eine statische Schlussfolgerung und gehört in einen roten Reproduktionstest, bevor sie als bewiesen gilt.

| Marke | Bedeutung |
| --- | --- |
| **\[V-Q\]** | Am Quelltext von `1014edda5` gelesen |
| **\[V-L\]** | In einer im Repository abgelegten Evidenzdatei gelesen |
| **\[Ü\]** | Aus früherer Analyse übernommen, an HEAD nicht neu geprüft (vor Umsetzung neu verifizieren) |
| **\[H\]** | Hypothese mit Falsifikationstest |
| **\[O\]** | Entscheidung offen |

## 1. Normrahmen und Leitprinzipien

Bindend sind `AGENTS.md` (Regeln 1–10), `CLAUDE.md`, `docs/SPEC.md`, `capabilities.toml` und das Entscheidungsregister `docs/ENTSCHEIDUNGEN.md`. **Kein Arbeitspaket ändert WAL-, SSTable-, Manifest- oder HNSW-Byteformate** (AGENTS Regel 3).

1. **Rot vor grün.** Jeder Fix beginnt mit einem Test, der den Fehler reproduziert; die rote Ausgabe steht im PR.
2. **Kein Abschwächen oder Umkehren von Tests ohne dokumentierte Freigabe** (Regel 9). Änderungen an Test-Mechanik (Sleep → Latch, Global → Instanz) sind nur zulässig, wenn die geprüfte Invariante erhalten bleibt und im PR benannt wird.
3. **Fail-closed.** Fehler führen zu typisiertem Abbruch, nie zu stillem Teilerfolg, `panic!` oder Hänger.
4. **Sperrbesitz ist Typ, nicht Konvention** (`&TruncateGuard`-Zeuge).
5. **Keine Performance-Zahl ohne gültige Messung:** Swap = 0, validiertes Blockgerät (`fsync` ≥ 20 µs, `findmnt -T` protokolliert), Median der Lauf-Mediane, CV < 15 %.
6. **Ein Arbeitspaket pro PR**, HEAD im PR nennen.
7. **`unsafe` nur in `contextra-sys` und `contextra-simd`**, jeweils mit `// SAFETY:`.
8. **Ein Test, der nur isoliert grün ist, bleibt ein Befund.**
9. **Ein Test, dessen Name etwas anderes verspricht als seine Assertion prüft, ist defekt**, auch wenn er grün ist.

## 2. Statusabgleich gegen HEAD

### 2.1 Im Code umgesetzt (nicht erneut implementieren, Restmängel beachten)

| Thema | Stand an HEAD | Restmangel |
| --- | --- | --- |
| WAL-Self-Deadlock | `allow_when_torn` im Flusher-Befehl `Truncate`; Poison wird erst nach Erfolg gelöscht **\[V-Q\]** | Lock-Ordnung der `*_locked`-Varianten nicht vollständig gelesen **\[Ü\]** |
| Instanzgebundene Fault-Injection | `WalFaults` in `wal/fault.rs`; keine prozessweiten `FAIL_*`-Statics mehr in `contextra-store/src` **\[V-Q\]** | Ein Test importiert noch ein gelöschtes Static (**F-02**) |
| Pending-Delete vor WAL-Listing | `StoreErasureKernel::open_early` läuft vor `read_dir` (`lsm/recovery.rs:212–246`) **\[V-Q\]** | Wirkung auf **F-05** ungemessen |
| Flusher-Leerlauf-Timer | `InFlightAppendGuard`, `in_flight_appends`, Fensterbedingung `has_more_in_flight` (`wal/flusher.rs:298–345`) **\[V-Q\]** | **F-07** |
| `wal_bench` | Setup (`TempDir`, `KeyManager`, `Wal::open`) liegt vor `Instant::now()` im `iter_custom`-Block (`wal_bench.rs:101–119`, `160–178`) **\[V-Q\]** | **F-09** (Parallelität der Appends) |
| Runner-Gate | Kein automatisches `CONTEXTRA_BENCH_ALLOW_FAST_FS=1` mehr **\[Ü\]** | **F-18** |
| AVX2-Unrolling | 4 Akkumulatoren für Euklid und Skalarprodukt **\[Ü\]** | **F-23** |
| SIMD-Dispatch | `OnceLock<KernelTable>`, `KernelTable::for_target` als gemeinsame Quelle für freie Funktionen und `Dispatcher` (`dispatch.rs:97, 132`) **\[V-Q\]** | **F-23** |
| VNNI-`u8`-Kernel | Bias-Korrektur (`b ^ 0x80`, Korrektur um `sum_a << 7` modulo 2³²) und `avx512bw`-Fallback in `kernels/avx512.rs` **\[V-Q\]** | **F-30** |
| Vector-Distanz-API | Hauptfunktionen delegieren an `contextra_simd`; fail-closed `try_*_u8` vorhanden (`distance.rs:599–611`) **\[V-Q\]** | **F-22** |
| Deutscher Compound-Splitter | Flat-Trie, `OnceLock`-Standardwörterbuch, Stack-DP **\[Ü\]** | **F-14**, **F-15** |

### 2.2 Weiterhin offen (an HEAD bestätigt)

| Thema | Beleg |
| --- | --- |
| Graph-Deep-Clone je Mutation | `csr/inner/mod.rs:178–179`: `if self.changed { self.arc_swap.store(Arc::new((*self.guard).clone())) }` **\[V-Q\]** |
| Seq-Lücken-Restart-Defekt | `next_wal_seq` und `CommitOrderGate` kommen im Code nicht vor (0 Treffer); beide Reproduktionstests tragen `#[ignore]` **\[V-Q\]** |
| Evidenz im Git-Index | 5 113 getrackte Dateien unter `evidence/`, davon 10 `.wal_integrity_key`; `.gitignore` enthält keine `evidence/**`-Regel **\[V-Q\]** |
| Szenario B des Retrieval-Benchmarks | `run_scenario_b` (`benchmarks/contextra-bench/src/main.rs:714–716`) ignoriert beide Parameter und liefert unbedingt `Err(CapabilityUnsupported)` **\[V-Q\]** |
| `INV-FSYNC-1` | 0 Treffer in `docs/SPEC.md`; Invariante existiert nur im Code **\[V-Q\]** |

## 3. Befundkatalog (F-01 … F-36)

Schwere: **Blocker** = Datenverlust, Korrumpierung oder Build/Test unmöglich; **Hoch** = falsche Aussage, Fehlmessung oder Normverletzung; **Mittel**; **Niedrig**.

### A. Durability und Store

| ID | Schwere | Befund | Beleg | Paket |
| --- | --- | --- | --- | --- |
| **F-01** | **Blocker** | **Seq-Lücken-Restart-Defekt.** Ein fehlgeschlagener Commit gibt seine Sequenznummern nicht zurück; der Folge-Commit schreibt hinter die Lücke ins selbe Segment. Nach Crash vor Flush scheitert `LsmStorage::open` mit `Sequence gap detected`. Der Bestandstest `test_flusher_rollback_after_partial_append_failure` erwartet Lücken, `test_sequence_number_gap_rejected` (Crypto) verbietet sie: **zwei Tests widersprechen sich.** Beide Reproduktionstests sind mit Verweis auf INV-SEQ-1 `#[ignore]`d | `docs/ENTSCHEIDUNGEN.md` D-26; `tests/failed_commit_seq_gap_restart.rs:17`; `tests/replay_accepts_seq_gaps.rs:30` **\[V-Q\]** | WP-2 |
| **F-02** | **Blocker (Build)** | **`failed_commit_seq_gap_restart.rs` kompiliert nicht.** Zeile 10 importiert `contextra_store::wal::FAIL_APPEND_FOR_TX`, Zeilen 33/35 setzen es per `store(...)`. Das Static existiert in `contextra-store/src` nicht mehr. `#[ignore]` verhindert nur die Ausführung, nicht die Kompilierung. Das Test-Target bricht damit den Build von `--all-targets` unter `--features fault-injection`. Der Kommentar „Fault-Statics sind prozessweit“ ist veraltet. Die Entscheidung (`WalFaults::arm(TxMatch, Action)` statt Static) ist im Crate-Entscheidungsregister bereits getroffen, aber nicht umgesetzt | `tests/failed_commit_seq_gap_restart.rs:10,33,35`; `grep` über `src`; Crate-Dokumente führen den Mangel als offen **\[V-Q\]**; Kompilierfehler selbst **\[H\]** | WP-1 |
| **F-03** | **Hoch** | **Die 29 Rotfälle des Store-Volllaufs sind nicht an HEAD gemessen.** Der Lauf erfolgte auf `12756df` (Feature-Branch `wp-2/commit-order-gate`, kein `main`), als **root**, mit Toolchain `stable` statt Pin 1.89.0, auf 2 Kernen / 7 GiB. Ergebnis: 141 Binaries, 584 Tests, 555 bestanden, 29 rot, 13 übersprungen. Zwei Rotfälle sind nachweislich root-Effekte (als `nobody` grün), drei sind statische Wächter. Instabil sind `test_chaos_task_massacre` und `test_crash_kill_durability`. Der Befund „29 Rotfälle“ gilt für diesen Stand, nicht für HEAD | `evidence/2026-11-30-hd-store-nextest/README.md` **\[V-L\]** | WP-1 |
| **F-04** | **Hoch** | **Testname widerspricht Assertion, Freigabe fehlt.** `test_group_commit_leader_releases_commit_mutex_during_disk_io` (`lsm/tests/commit_tests.rs:391`) heißt „releases“, kommentiert „try_lock() MUST succeed“, asserted aber `try_lock_res.is_err()` mit Meldung „commit_mutex must be held … see D-26“. Der Test prüft das Gegenteil seines Namens. Der Entscheidungseintrag D-26 trägt den Status „vorgeschlagen, Freigabe durch zweite Person steht aus“ und gilt laut eigenem Text erst nach dieser Freigabe. Das verletzt Regel 9. `lock_order.rs:29` dokumentiert für `commit_mutex` „keine feste Schranke“ (Sperre über fsync-Dauer) | `commit_tests.rs:391–440`; `docs/ENTSCHEIDUNGEN.md:146–151`; `lsm/lock_order.rs:29` **\[V-Q\]** | WP-2 |
| **F-05** | **Hoch** | **Ursache von `test_crash_kill_durability` ist ungeklärt; die Hypothese „Listing erkennt Segmente an `.uuid`“ ist durch den Code widerlegt.** Das Listing in `recovery.rs:255` akzeptiert nur Namen `wal-*.log`. Der gemessene Fehler (`Failed to open WAL for mmap: Not found: wal-…0000.log` bei vorhandenem `.uuid`-Sidecar) deutet auf ein Rennen zwischen Listing und Löschung eines Segments (Sidecar-Löschung bei `recovery.rs:801`). Die Reihenfolge „Pending-Delete vor Listing“ wurde erst nach dem Messlauf eingeführt. Ob der Fehler damit behoben ist, ist **nicht gemessen** | `lsm/recovery.rs:212–268, 801` **\[V-Q\]**; Wirkung **\[H\]** | WP-1, WP-3 |
| **F-06** | Mittel | **Poison-Fehler sind stringbasiert.** Der Flusher erzeugt `format!("WAL handle poisoned ({cause_enum:?}); …")` und liefert `ContextraError::Storage(String)`. Die `PoisonCause` ist intern typisiert, geht am Ausgang aber verloren; Aufrufer können `Poisoned` nicht von `DurabilityOutcomeUnknown` unterscheiden | `wal/flusher.rs:246–252` **\[V-Q\]** | WP-3 |
| **F-07** | Mittel | **Flusher: Testzweig im Produktionspfad, dreifach kopierte Schleife.** `has_more_in_flight` liefert `true`, wenn `guards_len == 0` (Zeile 299). Dieser Zweig hebelt die Leerlaufkürzung für jeden Append ohne Guard aus. Die Drain-Schleife ist nahezu identisch mehrfach vorhanden. Es fehlt eine Vorher/Nachher-Messung | `wal/flusher.rs:298–358` **\[V-Q\]** | WP-9 |
| **F-08** | Mittel | **Weitere Rotgruppen ohne Ursachenanalyse:** Replay lehnt WAL ab (3), Group-Commit-/Ketten-Erwartungen (8), `Datenverzeichnis bereits in Benutzung` (3), Manifest/SSTable inkl. Resurrection-Schutz (3), `test_chaos_task_massacre` (auch als `nobody` rot), Backpressure-Test (schon in der Baseline rot, last- und profilabhängig) | Evidenz-READMEs der Läufe vom 30.11.2026 **\[V-L\]** | WP-3 |
| **F-09** | Mittel | **`wal_bench`: Zeitfenster enthält Task-Spawn und parallele Appends mit extern vergebenen Seqs.** Setup liegt korrekt außerhalb. Die Producer rufen aber nebenläufig `prepare_batch(vec![(op, base + producer_id + 1)])` und `append_batch` auf. Ob die HMAC-Kette und die dichte Seq-Reihenfolge dabei eingehalten werden oder die Appends in beliebiger Task-Reihenfolge landen, ist nicht belegt; ebenso nicht, dass tatsächlich Gruppenbildung (ein `fsync` für mehrere Producer) gemessen wird | `wal_bench.rs:101–140, 160–195` **\[V-Q\]**; Auswirkung **\[H\]** | WP-4, WP-9 |

### B. Tests

| ID | Schwere | Befund | Beleg | Paket |
| --- | --- | --- | --- | --- |
| **F-10** | Hoch | **`test_tdel_3_proof_verification_fails_with_invalid_key` prüft keinen Proof.** Der Test legt eine Collection an, löscht sie und schließt die Datenbank. Erzeugung und Verifikation eines Löschnachweises (weder mit gültigem noch mit falschem Schlüssel) kommen nicht vor. Der Name verspricht eine Garantie, die nicht geprüft wird | `contextra/tests/deletion_e2e.rs:141–155` **\[V-Q\]** | WP-11 |
| **F-11** | Hoch | **`open_compliance_profile_succeeds_without_license` widerspricht dem Code.** Der Testkommentar behauptet, das Lizenz-Gate sei entfernt. Das Profil `Compliance` setzt `FeatureRing::Sovereign` (`performance_profile.rs`) und wird in `license.rs` gegated. Die Produktentscheidung fehlt **\[O\]** | `tests/wiring_matrix.rs:74–88` **\[V-Q\]** | WP-11 |
| **F-12** | Mittel | **Platzhaltertests und nackte `#[ignore]`.** 6 Tests für ADR-N12/N13 in `wal_spec_pending.rs` beschreiben unimplementiertes Verhalten und laufen nie. Zusätzlich 2 `#[ignore]` ohne Begründung (`contextra-db/tests/layer_bounds.rs:67`, `cross_domain_chaos_matrix_test.rs:199`). Insgesamt 17 `#[ignore]` im Workspace | `grep` über `crates` **\[V-Q\]** | WP-12 |
| **F-13** | Mittel | **Wanduhr-Assertion im Unit-Test.** `csr_benchmark.rs:178–183` verlangt `p50 < 1,0 ms` für `add_edge` im Test-Profil. Das ist ein Performance-Gate in der falschen Ebene (Debug-Profil, geteilte CPU). Gemessen wurden 5,1269 ms: das Rot ist das echte Symptom von F-24, die Form ist flaky | `graph/tests/csr_benchmark.rs:178`; Evidenz-Log **\[V-Q\]\[V-L\]** | WP-7 |
| **F-14** | Hoch | **Umbau des Compound-Splitters ohne Differential-, Golden- und Allokationstest.** Tests zum Splitter existieren (`morphology/tests.rs`, `tests/domain_compound_integration.rs`, `tests/domain_vocab_quality.rs`), aber `compound_splitter.rs` selbst enthält 0 `#[test]`, und es gibt weder einen Vergleich alte/neue Zerlegung noch einen Allokationstest für `decompose`. Die Aussage „der Umbau ist verhaltensgleich“ ist nicht belegt | `grep` in `crates/contextra-text` **\[V-Q\]** | WP-10 |

### C. Benchmarks und Messkette

| ID | Schwere | Befund | Beleg | Paket |
| --- | --- | --- | --- | --- |
| **F-15** | Hoch | **`text_bench` vergleicht Äpfel mit Birnen.** `analyzer_pipeline_*_en` und `*_de` analysieren denselben **deutschen** Text (`short_text`, `long_text`). Die englische Pipeline stemmt also fremden Text ohne Kompositazerlegung. Das Verhältnis „DE ≤ 5× EN“ hat keine Aussagekraft | `text/benches/text_bench.rs:45–70` **\[V-Q\]** | WP-5 |
| **F-16** | Hoch | **Szenario B ist ein Stub; verwaiste Inferenz-Crates.** `run_scenario_b` gibt unbedingt `CapabilityUnsupported` zurück. `crates/contextra-infer-onnx` und `crates/contextra-infer-ollama` existieren mit Quelltext, Tests und `capabilities.fragment.toml`, sind aber weder Workspace-Mitglied noch in `capabilities.toml` oder `AGENTS.md` geführt. Ihre Tests laufen in keinem Gate | `benchmarks/contextra-bench/src/main.rs:714–720`; `Cargo.toml` (`members`) **\[V-Q\]** | WP-5, WP-12 |
| **F-17** | Hoch | **Statisches Retrieval-Fixture als Messergebnis abgelegt.** `harness/synthetic/results.json` im Lauf vom 28.11.2026 trägt `timestamp: 2026-09-03T10:00:00Z`, `total_test_queries: 10`, `total_queries: 5` je Szenario, identische Baseline- und Feature-Metriken (alle Deltas 0,0). Der Harness-Code schreibt zur Laufzeit `current_utc_timestamp()`; die Datei stammt also nicht aus dem aktuellen Code. Herkunft unbekannt, Zahlen sind kein Messergebnis | `evidence/bench-20261128T032417Z-ff2c2a41c/harness/synthetic/results.json`; `main.rs:935, 960` **\[V-L\]\[V-Q\]** | WP-5 |
| **F-18** | Hoch | **Lauf `bca05eadf` ist ein Gate-Abbruch und liefert keine Leistungsdaten, deklariert sich aber widersprüchlich.** Das Banner meldet „MESSUNG UNGUELTIG“ (Swap 525 MiB) und „bench/harness wurden uebersprungen“, zugleich aber „PASS 39“, „fsync wirksam: True“, „reproduzierbar: ja“; 106 Schritte sind `PENDING`; 39,6 min Laufzeit bestehen im Wesentlichen aus Builds. Der Schritt `fsync_syscall_check` meldet „KEIN fsync-Syscall … echter Durability-Defekt (P0)“, obwohl die Logdatei fsync-Aufrufe enthält: Ursache war ein Einheitenfehler der Rust-Probe und ein `strace`-Parser, der deutsche Dezimalkommas nicht las (Fix laut früherer Analyse umgesetzt **\[Ü\]**). Das Label „P0“ wird ohne `rc == 0`-Prüfung der Vorstufe vergeben. `build__simd__simd_bench` meldet 0,3 s / 57 MiB: nicht erklärt **\[H\]** | `evidence/bench-20261129T200542Z-bca05eadf/summary.md` **\[V-L\]** | WP-4 |
| **F-19** | Hoch | **13-h-Lauf nicht reproduzierbar, Speicherbehauptung unbelegt.** `bench-20261128T032417Z-ff2c2a41c`: ungespeicherte Änderungen, kein `env.txt`, kein `dirty.patch`, Swap ≈ 12 GiB, Last ≈ 3,55 auf 8 CPUs. Die Aussage, der Lauf sei auf einem `tmpfs` unter `/tmp` (5 GiB) erfolgt, ist in **keiner** committeten Evidenzdatei belegt: `grep` nach `findmnt` findet nur die Datei `…bca05eadf/logs/039_fmt.log` (Fremdtreffer im Quelltext), `tmpfs` nur dort. `StorageFull` in `sys_bench` und der SIGKILL von `harness_scale__100000` sind belegt, ihre Ursache nicht | Evidenzverzeichnis, `grep` **\[V-L\]** | WP-4 |
| **F-20** | Mittel | **Absolute Heimatpfade (`/home/freddy/…`)** in getrackten Reports: `bca05eadf/{env.txt,summary.md,results.csv,results.json}`, `audit-…ff2c2a41c/results.csv` (CLAUDE.md §6) | `grep` über `evidence` **\[V-L\]** | WP-4, WP-6 |
| **F-21** | Mittel | **Gemischte Toolchains.** Messlauf `bca05eadf`: `rustc 1.89.0`. Store-Läufe vom 30.11.: `stable` statt Pin. Aussagen „Pin erfüllt“ und „Pin nicht erreichbar“ gelten für unterschiedliche Umgebungen; Ergebnisse sind nicht ohne Weiteres übertragbar | Summaries, Store-READMEs, `CLAUDE.md` **\[V-L\]** | WP-1 |

### D. Produktions- und Performance-Code

| ID | Schwere | Befund | Beleg | Paket |
| --- | --- | --- | --- | --- |
| **F-22** | Mittel | **Vector-Distanz-API: Restlücken.** Fail-closed `try_*_u8` existieren. Die alten Wrapper `euclidean_distance_sq_u8`/`dot_product_u8` fallen bei **ungleichen Längen ohne jede Warnung** auf den Skalarkern mit `zip`-Semantik zurück (kürzere Länge, stilles Abschneiden); nur der SIMD-Fehlerzweig loggt. `map_simd_err` wandelt jeden `SimdError` in `VectorError::InvalidInput(String)` und verliert den Typ (z. B. `DimensionMismatch`). `euclidean_distance_sq_f32_u8`, `dot_product_f32_u8`, `normalize_inplace` sind als eigene Funktionen vorhanden; ob sie noch skalar sind, ist **nicht geprüft** **\[Ü\]** | `vector/src/distance.rs:550–552, 620–636, 639–687` **\[V-Q\]** | WP-8 |
| **F-23** | Mittel | **SIMD-Schicht.** (a) `KernelTable` ist `pub struct` (`dispatch.rs:97`) und damit öffentliche Oberfläche einer `unsafe`-Zeiger-Tabelle; Sichtbarkeit einschränken. (b) 17 Vorkommen von `is_x86_feature_detected!` in `dispatch.rs`: die `Dispatcher`-Methoden prüfen weiterhin je Aufruf; die Moduldoku beschreibt das nur teilweise. (c) NEON deckt auf `aarch64` nur einen Teil der Kernels ab, der Rest bleibt skalar, ohne Doku **\[Ü\]**. (d) Kosinuskern mit 2 statt 4 Akkumulatoren je Summe **\[Ü\]**. (e) Kein gemessener Beleg, dass die Gleichstandsziele erreicht sind | `simd/src/dispatch.rs` **\[V-Q\]** (b–d teils **\[Ü\]**) | WP-8 |
| **F-24** | **Hoch** | **Graph: tiefer Klon bei jeder Kantenmutation.** `InnerWriteGuard::drop` publiziert bei `changed == true` einen vollständigen Klon von `GraphInner`. Jede Schreiboperation kostet O(N+E), eine Schleife über E Kanten O(E·(N+E)). Belege: `test_add_edge_median_latency_10k_nodes_100k_edges` misst 5,1269 ms; der 100k-Lauf endete mit `rc=-9`. Die Skalierungszahl 369,5 ms → 17,82 s (48× bei 5× Daten) stammt aus einem verrauschten Lauf (**F-19**) und gilt nur als Größenordnung **\[Ü\]** | `graph/src/csr/inner/mod.rs:171–179` **\[V-Q\]**; Logs **\[V-L\]** | WP-7 |
| **F-25** | Mittel | **`min_component_len` wirkt nicht pro Komponente.** Der Parameter prüft nur die Tokenlänge (`n <= min_component_len`, `compound_splitter.rs:234`); Komponenten sind fest ab 2 Bytes zulässig. `with_min_length(4)` erzwingt also keine Mindestlänge der Teile | `compound_splitter.rs:225–270` **\[V-Q\]** | WP-10 |
| **F-26** | Hoch | **Globaler Zustand nach Zeigeradresse.** `AUTO_EXTRACTION_REGISTRY` ist ein prozessweites `LazyLock`-Static (`engine/src/collection/crud/auto_extraction.rs:155`), Zugriffe in den Zeilen 196–227. Einträge werden laut früherer Analyse mit `Arc::as_ptr(&self.kv_locks) as usize` geschlüsselt, nur eingefügt, nie entfernt **\[Ü\]**. Nach Freigabe einer Collection kann eine neue dieselbe Adresse erhalten und fremde Extraktionskonfiguration erben; die Map wächst unbegrenzt **\[H\]** | `auto_extraction.rs:155–227` **\[V-Q\]** | WP-11 |
| **F-27** | Mittel | **`relate_with_provenance`: Platzhalter-DocId und Fehlerpfade ohne Rollback.** Die Relation wird mit `dummy_doc_id = DocId::from_key(from)?` registriert. Die `?`-Pfade nach `storage.put` (`DocId::from_key(from)?`, später `DocId::from_key(src_str)?`) kehren zurück, ohne `db_tx.rollback()` aufzurufen; nur der `put`-Fehler rollt zurück. Ob `Drop` der Transaktion aufräumt, ist ungeprüft **\[H\]** | `engine/src/collection/relate.rs:46–75` **\[V-Q\]** | WP-11 |
| **F-28** | Mittel | **Implementierungslücke Checkpoint-Klon.** `HardlinkCloneResult::wal_tail_offset` ist immer `None` („best-effort explicit placeholder“). Wiederaufsetzen am WAL-Ende ist damit nicht belegt | `checkpoint/src/hardlink_cloner.rs:132–138` **\[V-Q\]** | WP-11 |
| **F-29** | Niedrig | **Stille No-ops.** `NoopLlmGenerator::generate` liefert `Ok("[]")` als Erfolg (`auto_extraction.rs:67–73`): ein fehlender Generator ist von „nichts extrahiert“ nicht unterscheidbar. Doc-Kommentar „placeholder“ an `RequestContext` (`graph/src/types.rs`) und ein erledigtes `TODO(welle-3)` in `ports/src/vector_index.rs` **\[V-Q\]**; Mock-Strukturen liegen in Testmodulen und sind unkritisch | `grep` **\[V-Q\]** | WP-11 |
| **F-30** | Mittel | **VNNI-Korrektur ist nicht auf Zielhardware gelaufen.** Algebra geprüft: `vpdpbusd` multipliziert `u8 × i8`; mit `b ^ 0x80` (= `b − 128` als `i8`) gilt `Σ a·(b−128) = Σ a·b − 128·Σ a`, die Korrektur `+ (Σ a) << 7` (wrapping, mod 2³²) ist damit korrekt. Praktisch verifiziert wurde nur auf einer CPU mit `avx2`+`fma`; der VNNI-Pfad ist auf Hardware ungetestet (Tests melden `SKIPPED`, wenn Features fehlen). Die Behauptung, HNSW, SQ8 und DiskANN riefen die `u8`-Funktionen nicht auf, ist **\[Ü\]** | `contextra-simd/src/kernels/avx512.rs` **\[V-Q\]**; Hardware **\[H\]** | WP-8 |
| **F-31** | Hoch | **Neues Crate `contextra-ingest` ist ungeprüft und liegt außerhalb jedes Gates.** 140 Dateien, 30 666 eingefügte Zeilen seit dem letzten geprüften Stand (Extraktoren, Golden-Tests, Archiv-Bomben-Tests, Fuzz). Es ist weder Workspace-Mitglied noch in `capabilities.toml` oder `AGENTS.md` geführt; seine Tests laufen in keinem Gate. Inhalt wurde in dieser Prüfung **nicht** reviewt | `Cargo.toml` (`members`), `git diff --stat` **\[V-Q\]** | WP-12 |

### E. Hygiene, Supply Chain, Dokumentation

| ID | Schwere | Befund | Beleg | Paket |
| --- | --- | --- | --- | --- |
| **F-32** | Hoch | **Evidenz und Schlüsselmaterial im Git-Index.** 5 113 getrackte Dateien unter `evidence/`, davon 10 `.wal_integrity_key` (aus Bench-`TempDir`s), 59 unter `tmp/`, 4 816 Criterion-Rohdateien. `.gitignore` enthält keine Regel für `evidence/**/tmp/`, `evidence/**/criterion/` oder `**/.wal_integrity_key`. Eine CI-Sperre fehlt. Index-Bereinigung genügt, solange die Test-Herkunft der Schlüssel bestätigt ist | `git ls-files`, `.gitignore` **\[V-Q\]** | WP-6 |
| **F-33** | Mittel | **Keine einzelne Quelle der Wahrheit.** `docs/` enthält mehrere überlappende Spezifikationen mit abweichenden Ständen; zusätzlich führen Crate-Dokumente (`STATUS.md`, `PLAN.md`, `AGENTS.md`, `SPEC.md` je Crate) eigene, teils widersprüchliche Status (z. B. Paket als „READY“, obwohl andernorts als erledigt beschrieben). `CLAUDE.md` §5 trägt einen fest eingetragenen HEAD; `CLAUDE.md` §3 beschreibt eine Einschränkung der Agenten-Sandbox wie einen Repo-Zustand **\[Ü\]** | `docs/`, Crate-Dokumente **\[V-Q\]** | WP-12 |
| **F-34** | Mittel | **Supply Chain und Lints rot.** `cargo deny`/`audit` scheiterten im Lauf `bca05eadf` (unmaintained `bincode`, `fxhash`; eine Verwundbarkeit im AVX-512-Backend einer Kurvenbibliothek; „1 vulnerability found“). `Cargo.lock`: `lru 0.16.4`, `tokio 1.53.1`. `deny.toml` trägt vier `ignore`-Einträge ohne Ablaufdatum (`RUSTSEC-2024-0384`, `-2024-0436`, `-2026-0285`, `-2026-0205`). Advisory-IDs und Zielversionen am Umsetzungstag mit `cargo audit` und `cargo update --dry-run` bestimmen, nicht aus Altbeständen übernehmen. `fmt` rc=1. `clippy` bricht an der veralteten Variante `ContextraError::GraphRepairFailed` ab (`contextra-types/src/error.rs:360`, `error_dto.rs:347`) und prüft nachgelagerte Crates damit nicht | Logs 039/040/042/043; `Cargo.lock`; `deny.toml:6–11` **\[V-L\]\[V-Q\]** | WP-12 |
| **F-35** | Mittel | **`INV-FSYNC-1` fehlt in `docs/SPEC.md`** (0 Treffer). Die Invariante existiert nur im Code (`contextra-durable-fs/src/health.rs`); Code verweist auf nicht existierende SPEC-Abschnitte **\[Ü\]** | `grep` **\[V-Q\]** | WP-3, WP-12 |
| **F-36** | Niedrig | **Panic-Fläche und Lint-Zählungen** (u. a. ca. 2 500 Stellen mit `unwrap`/`expect`/`panic!`, davon > 1 200 in `contextra-store`) sind nicht neu gezählt **\[Ü\]** | – | WP-12 |

## 4. Verworfene und überholte Annahmen (Errata)

Diese Aussagen kursieren in älteren Analysen und gelten am HEAD **nicht** (mehr):

1. *„Der 13-h-Lauf lief auf `tmpfs`, `findmnt` bestätigt es.“* Unbelegt (**F-19**). Weder `findmnt`-Ausgabe noch ein `tmpfs`-Beleg liegt in der Evidenz.
2. *„Das WAL-Listing erkennt Segmente an `.uuid`.“* Falsch: Es filtert `wal-*.log` (**F-05**).
3. *„Der Test `…releases_commit_mutex…` wurde zu `…holds…` umbenannt.“* Falsch: Der Name ist unverändert, nur die Assertion ist umgekehrt (**F-04**).
4. *„Der Flusher schläft unbedingt 100 µs je Einzel-Commit“* und *„der Compound-Splitter allokiert O(n²)“* und *„AVX2 nutzt nur einen Akkumulator“* beschreiben Stände **vor** den inzwischen gemergten Fixes. Offen sind nur noch die in **F-07**, **F-14**, **F-15**, **F-23** genannten Restmängel.
5. *„`wal_bench` misst `TempDir`/KDF in der Schleife.“* Überholt: Setup liegt außerhalb des Zeitfensters. Offen ist **F-09**.
6. *„Compound-Splitter hat keine Tests.“* Zu ungenau: Es fehlen Differential-, Golden- und Allokationstests (**F-14**).
7. *„Lauf `bca05eadf` ist ein reproduzierbarer PASS mit 39 grünen Schritten.“* Falsch: Es sind keine Bench- oder Harness-Messungen entstanden (**F-18**).
8. *„Die 29 H-D-Rotfälle gelten für `main`.“* Falsch: Messstand war ein Feature-Branch, als root (**F-03**).

## 5. Arbeitspakete

Jedes Paket ist ein PR. Reihenfolge in Abschnitt 6.

| WP | Titel | Befunde | Prio |
| --- | --- | --- | --- |
| **WP-1** | Build reparieren, Baseline an HEAD neu messen | F-02, F-03, F-05, F-21 | **P0** |
| **WP-2** | Seq-Lücken beseitigen, Rückweg zu `CommitOrderGate` | F-01, F-04 | **P0** |
| **WP-3** | Durability-Rotfälle triagieren, Poison typisieren | F-05, F-06, F-08, F-35 | **P0** |
| **WP-4** | Messkette und Gates fertigstellen | F-09, F-18, F-19, F-20 | **P0** |
| **WP-5** | Benchmarks und Harness korrigieren | F-15, F-16, F-17 | **P1** |
| **WP-6** | Evidenz-Hygiene | F-20, F-32 | **P0** |
| **WP-7** | Graph: Basis plus Delta | F-13, F-24 | **P1** |
| **WP-8** | Vector und SIMD | F-22, F-23, F-30 | **P1** |
| **WP-9** | Store-Durchsatz | F-07, F-09 | **P1** |
| **WP-10** | Text | F-14, F-25 | **P1** |
| **WP-11** | Engine, Facade, Checkpoint | F-10, F-11, F-26–F-29 | **P1** |
| **WP-12** | Gates, Supply Chain, Doku, Crates | F-12, F-16, F-31, F-33–F-36 | **P2** |

### WP-1: Build reparieren, Baseline an HEAD neu messen

**Soll.** (1) `failed_commit_seq_gap_restart.rs` auf `LsmStorage::faults().arm(TxMatch, Action)` und die RAII-Guards von `WalFaults` umstellen; Kommentar „prozessweit“ löschen. (2) Prüfen, dass **kein** weiteres Test-, Bench- oder Doku-Beispiel ein entferntes Static referenziert (`grep` plus `cargo test --no-run --all-targets` mit allen Features). (3) Store-Volllauf als **Nicht-Root** auf HEAD mit gepinnter Toolchain 1.89.0, `--retries 0`, drei Wiederholungen neu ausführen; Rotfälle gegen F-08 abgleichen; je Gruppe ein Ticket mit rotem Reproduktionstest. (4) Lauf als Evidenz ablegen (Commit, Toolchain, Benutzer, Host, Befehl im README).

**Abnahme.** `cargo test --no-run -p contextra-store --locked --features fault-injection,inspect,legacy-wal-key,test-hooks --all-targets` kompiliert; der neue Lauf nennt HEAD, Toolchain und Benutzer; `tools/check_no_global_faults.py` ist grün.

### WP-2: Seq-Lücken und Group-Commit

**Stufe 1 (Blocker).** Bevorzugt Lösung (b): Es entstehen keine Lücken. Die WAL-Sequenznummer wird erst beim Zusammenstellen des WAL-Batches unter der Serialisierung aus einem Zähler `next_wal_seq` vergeben, der nur bei erfolgreichem Append fortschreitet, getrennt von der `TxId`. Bei Append-Fehler und Truncate (geschützt durch `&TruncateGuard`) bleibt der Zähler unverändert. Initialisierung beim Öffnen aus dem letzten verifizierten Record + 1. Lösung (a), ein Verifier mit strenger Monotonie statt Dichte, ändert eine Audit-Invariante und ist nur mit Zustimmung des Audit-Verantwortlichen zulässig **\[O\]**.

**Widerspruch der Bestandstests auflösen.** Entweder `test_flusher_rollback_after_partial_append_failure` an Lösung (b) anpassen (die Invariante „verworfener Append hinterlässt keine Lücke“ wird *schärfer*) oder Lösung (a) beschließen. Beides im PR benennen.

**Invertierte Assertion (F-04).** Entweder die Freigabe der zweiten Person für den Entscheidungseintrag dokumentieren und den Testnamen an die Assertion anpassen (`…holds_commit_mutex…`), oder die ursprüngliche Assertion (`try_lock().is_ok()`) wiederherstellen und den Test bis Stufe 2 mit Ticketverweis `#[ignore]`n. Ein Test, dessen Name seine Assertion verfehlt, ist nicht zulässig.

**Stufe 2.** Erst nach grünen Stufe-1-Tests: `CommitOrderGate` (Ticket → Turn), Eintrittsphase unter `commit_mutex` ohne I/O (SSI-Validierung, Queue-Übernahme, Ticket, höchstens 64 offene Tickets), Ausführungsphase in Ticket-Reihenfolge (`wal_seq`-Vergabe, `prepare_batch`, `truncate_lock`, Append+fsync, Apply, `advance_visibility`). `Drop` eines Tickets ohne Turn gibt die Nummer frei und ruft `ssi.forget_range` auf. `rotate_and_seal`, Compaction-Truncate, Purge und Manifestwechsel rufen `gate.quiesce().await` auf. Rang des Gates zwischen `commit_mutex` (200) und `truncate_lock` (500) in `lock_order.rs`; kein Halten von `commit_mutex` beim Warten auf das Gate. Rollout hinter Feature-Flag `commit_order_gate`.

**Abnahme.** `failed_commit_seq_gap_restart` (Fenster 0 und 500) und `replay_accepts_seq_gaps` ohne `#[ignore]` grün; `test_sequence_number_gap_rejected` grün; nach Stufe 2 Loom-Modell (Ticket, Enter, Drop, Quiesce) ohne Verklemmung und ein Crash-Test mit Kill zwischen Append und Apply.

### WP-3: Durability-Rotfälle und Poison-Typisierung

**Soll.** Je Gruppe aus F-08 erst reproduzieren, dann beheben. Vorrang haben `test_crash_kill_durability` (Neumessung nach dem Pending-Delete-Fix, mindestens 50 Läufe; Ursachenprüfung des Rennens aus F-05 per Fault-Injection zwischen Listing und Löschung), `test_chaos_task_massacre` (bestätigter Schlüssel fehlt), `test_fsync_timeout_triggers_clean_rollback` (Schlüssel einer abgebrochenen Transaktion nach Neustart sichtbar) und die drei Manifest-/SSTable-Tests. Grundsatz: Ein bestätigtes `Ok(())` kehrt erst nach erfolgreichem `fsync` **und** Apply zurück. Bei fsync-Timeout oder -Abbruch wird nie ein „sauberes Rollback“ versprochen, wenn Bytes bereits auf der Platte sein können: stattdessen `DurabilityOutcomeUnknown` plus Poison. Manifest-Update (inkl. `wal_hwm`, `fsync`, `sync_dir`) liegt zwingend **vor** dem Löschen alter WAL-Segmente; Recovery ignoriert verwaiste Sidecars ohne `.log` unterhalb `wal_hwm`.

**Poison zentral.** Alle Sync-Stellen des Flushers laufen über **eine** Methode `sync_or_poison(site)`, die bei Fehler per Compare-and-Swap `FsyncFailed` setzt (erste Ursache gewinnt) und nie erneut synchronisiert. `ensure_writable()` am Eingang jedes Mutators. Typisierte Fehler `WalError::Poisoned { cause }` und `WalError::DurabilityOutcomeUnknown { cause }` statt `ContextraError::Storage(String)` (F-06). `INV-FSYNC-1` als Erratum in `docs/SPEC.md` aufnehmen (F-35).

**Abnahme.** Volllauf mit 0 Rotfällen in drei Wiederholungen als Nicht-Root; `test_crash_kill_durability` 50/50; Fault-Injection-Test `fail_fsync_once` → Handle vergiftet, `recover_from_poison` liefert `Err`, Reopen liest exakt das HMAC-verifizierte Präfix.

### WP-4: Messkette und Gates

**Soll.** (1) Ist die Python-Probe unwirksam, werden Durability-Benches mit `SKIPPED (fsync_ineffective)` markiert, nie mit Umgehungs-Variable ausgeführt. (2) Preflight-Abbruch bei Swap > 1 MiB **vor** dem Build, nochmals vor den Messungen. (3) Ein einzelner `cargo build --workspace --benches --tests --locked` mit `CARGO_BUILD_JOBS = max(1, min(ncpu, floor(MemAvailable_GiB / 3.5)))`. (4) Ein Label „P0 Durability-Defekt“ wird nur vergeben, wenn der Vorstufenprozess `rc == 0` hatte (F-18). (5) Bei ungültiger Umgebung kein „PASS“-Gesamtzähler, kein „fsync wirksam“, kein „reproduzierbar: ja“; ein `UNVOLLSTAENDIG`-Banner, wenn Schritte `PENDING` bleiben. (6) `SIGTERM`/`SIGHUP`-Handler setzen offene Schritte auf `ABGEBROCHEN` mit `abbruchgrund`. (7) Repo-Wurzel und `$HOME` in allen Reports durch `<REPO>`/`<HOME>` ersetzen (F-20). (8) Bei `dirty: true` automatisch `dirty.patch`; `env.txt` und `findmnt -T` für `BENCH_DATA_DIR` und `target/` immer ablegen (F-19). (9) Aggregation: Median der Lauf-Mediane, CV und M/Md ausweisen; CV > 30 % als `nicht_belastbar`. (10) `build__simd__simd_bench` mit 0,3 s und 57 MiB erklären. (11) `wal_bench`: Producer erhalten ihre Seq-Reihenfolge deterministisch (Barrier), der Benchmark weist die Anzahl `fsync` je Gruppe aus (F-09). (12) Selbsttests `tools/tests/test_bench_runner.py` für `rc=101`, deutsche `strace`-Locale, Swap-Fake, Signal-Finalisierung und Pfad-Sanitizing.

**Abnahme.** Pytest grün; `grep -r '/home/' evidence/<neuer-lauf>/` ohne Treffer; ein Lauf mit Swap > 0 endet vor dem Build mit Exit-Code ≠ 0.

### WP-5: Benchmarks und Harness korrigieren

**Soll.** (1) `text_bench`: EN-Benchmark mit englischem Text, DE-Benchmark mit deutschem Text *gleicher Länge und Tokenzahl*; ein Vergleich mit identischem Text bleibt als „Mehrkosten der Kompositazerlegung“ ausdrücklich so beschriftet (F-15). (2) Harness: Zeitstempel zur Laufzeit, `total_queries >= 100`, Szenario B entweder real (ONNX-Crate in Workspace und `capabilities.toml` aufnehmen) oder aus Report und Summary streichen (F-16). (3) Statische Fixtures dürfen nicht als Ergebnis eines Laufs abgelegt werden; die Datei mit dem Zeitstempel `2026-09-03` wird aus der Evidenz entfernt (F-17). (4) `acorn_vs_post_filter` und `overfetch_selectivity` als `harness = false` führen; der Runner übergibt ihnen keine Criterion-Flags. (5) `redb_comparative_bench`: beide Engines im selben `BENCH_DATA_DIR`, `fsync`-Zahl je Commit mit `strace` ausweisen, Verschlüsselung ausweisen **\[Ü\]**.

### WP-6: Evidenz-Hygiene

**Soll.** Bestätigen, dass alle 10 Schlüssel Test-`TempDir`-Schlüssel sind; dann **keine** History-Umschreibung. `git rm -r --cached` für `evidence/*/tmp` und `evidence/*/criterion`; `.gitignore` ergänzen um `evidence/**/tmp/`, `evidence/**/criterion/`, `**/.wal_integrity_key`; CI-Schritt `git ls-files | grep -E 'wal_integrity_key|/tmp/'` schlägt bei Treffern fehl. Nur `summary.md`, `results.*`, `env.txt` und Logs unter 1 MiB je Lauf bleiben versioniert. Ob `evidence/` bewusst versioniert wird, ist eine Produktentscheidung **\[O\]**.

**Abnahme.** `git ls-files | grep -E 'wal_integrity_key|evidence/.*/tmp/'` ohne Treffer; das CI-Gate schlägt bei einer absichtlich gestagten Schlüsseldatei fehl.

### WP-7: Graph – unveränderliche Basis plus kleines Delta

**Soll.** `CsrBase` (Offsets, Targets, Weights, Validity, `id_map`, Entitäten, Kantenspeicher, `doc_to_edges`) ist unveränderlich und wird nur bei Compaction neu gebaut. `GraphDelta` (neue Entitäten, `pending_edges`, gelöschte Kanten/Entitäten als Bitmaps, neue Hyperkanten) ist klein und wird je Commit geklont. `GraphSnapshot { base: Arc<CsrBase>, delta: Arc<GraphDelta> }` liegt in `ArcSwap`. **Staging-Maps (`staged_*`) gehören ausschließlich in einen reinen Writer-Zustand hinter dem Mutex, nie in den Snapshot und nie in den Klon.** `InnerWriteGuard::drop` publiziert `Arc::new(GraphSnapshot { base: Arc::clone(..), delta: Arc::new(delta.clone()) })`: O(1) für die Basis plus O(|Delta|). Compaction bei `|Delta| > max(1 024, E/16)` oder explizit; `inner_write_batch`/`insert_edges_batch` publizieren genau einmal je Batch. Lesepfade traversieren Basis und Delta; gelöschte Kanten werden per Bitmap in O(1) gefiltert.

**Abnahme.** `read_only_write_guard_does_not_publish_a_snapshot` bleibt grün. `binary_edge_regression` um 20 000/60 000 und 100 000/300 000 erweitern. Zielwert (Hypothese): Zeitverhältnis 5k/15k zu 1k/3k ≤ 6×. Property-Test (`proptest`): zufällige Folgen aus `add_entity`, `add_edge`, `add_hyperedge`, `delete_edge`, `compact`, `rollback` liefern dieselben Leseergebnisse wie ein einfaches Referenzmodell. `scale_100k_smoke` ohne SIGKILL bei ≤ 4 GiB RSS. Die Wanduhr-Assertion in `csr_benchmark.rs:178` wird aus dem Unit-Test entfernt und als Release-Profil-Benchmark mit Gate geführt (F-13).

### WP-8: Vector und SIMD

**Soll.** (1) Die verbliebenen Funktionen aus F-22 an `contextra-simd` delegieren oder ihre Skalarität dokumentieren. (2) Die alten `u8`-Wrapper werden `#[deprecated]`, dokumentieren und **loggen** das Abschneiden bei ungleichen Längen oder panikieren nie, und verweisen auf `try_*`. (3) `map_simd_err` bildet `SimdError::DimensionMismatch` auf eine typisierte `VectorError`-Variante ab. (4) `dispatch.rs`: Dispatcher-Methoden auf die Tabelle umstellen oder die Per-Call-Erkennung begründen; `KernelTable` auf `pub(crate)` beschränken; NEON-Abdeckung dokumentieren (F-23). (5) Kosinuskern auf 4 Akkumulatoren, falls die Messung dies stützt. (6) `proptest` über Dimensionen 1 bis 4 097 (auch unausgerichtete Byte-Slices) gegen den Skalarkern, relative Toleranz 1e-5, 0 Panics. (7) VNNI-Pfad auf einer AVX-512-VNNI-CPU ausführen und Ergebnis ablegen (F-30). `rg unsafe crates/contextra-vector/src` bleibt ohne Treffer.

**RCU gegen `INV-VEC-ZEROIZE-1` (Stop-Point).** Ein naives `Arc`-Klonen der HNSW-Struktur verlängert die Lebenszeit gelöschter Vektorbytes im RAM. Vorschlag: Topologie (Nachbarschaften, Layer, `doc_id`-Abbildung, Tombstones) per RCU, Vektor-Payload in einer separat adressierten Arena mit Slot-Generation und Zeroize beim Purge nach einem Epochen-Drain. Entscheidung **\[O\]**: (a) `erase(Purged)` wartet auf den Ablauf der aktuellen Reader-Epoche und zeroisiert deterministisch vor `Sealed` (Empfehlung), oder (b) Zeroisierung beim Drop des letzten `Arc` genügt.

**Abnahme (Zielwerte sind Hypothesen).** `distance_bench` (1 536 d): öffentliche `cosine_distance` ≤ 1,2× des internen SIMD-Kerns. `simd_bench` (768 d): `euclidean_f32` und `euclidean_f32_bytes` auf ±15 %. Beides erst nach WP-4 messen. Miri (skalare Pfade) und ASan für `contextra-simd` grün.

### WP-9: Store-Durchsatz

**Soll.** (1) **Erst messen:** `lsm_commit_probe` (1 Writer, 1 000 Commits à 1 Put) vor und nach dem Flusher-Fix sowie Gruppenbildung bei 32 Writern, jeweils im gültigen Messlauf. (2) F-07 beheben: den Zweig `guards_len == 0` aus dem Produktionspfad entfernen; Tests, die `WalCommand::Append` direkt senden, erzeugen einen Guard über einen `#[cfg(test)]`-Konstruktor. Die mehrfach kopierte Drain-Schleife in eine Hilfsfunktion ziehen. (3) `redb`-Vergleich im selben Verzeichnis mit protokollierter `fsync`-Zahl je Commit (Ziel: genau 1 je WAL-Commit) und ausgewiesener Verschlüsselung. (4) `LSM_Compaction_Extreme_Load` (ca. 75 s je Iteration) in eine nächtliche Gruppe verschieben. (5) Allokationen im `put`-/`prepare_batch`-Pfad und den Range-Scan nur nach sauberem Profil angehen.

**Abnahme.** Der Bericht weist die `fsync`-Zahl je Commit aus; das Ziel `sequential_write` ≤ 3× `redb` ist eine Hypothese und wird nach dem ersten gültigen Lauf neu festgelegt.

### WP-10: Text

**Soll.** (1) **Differentialtest:** Die vorherige Implementierung bleibt als `#[cfg(test)]`-Referenz (`decompose_reference`, aus der Historie wiederhergestellt); ein Test vergleicht beide auf ≥ 500 deutschen Komposita inkl. Umlauten, `ß`, Fugenelementen und Fachvokabular. (2) **Eigenschaftstest:** Die Konkatenation der Teile ergibt stets das Eingabetoken (die Teile sind zusammenhängende Slices); jeder Teil ist ≥ 2 Bytes; `decompose` panikt nie auf beliebigem UTF-8. (3) **Allokationstest:** Für ASCII-Tokens höchstens die Allokation des Rückgabe-`Vec`. (4) `min_component_len` entweder pro Komponente durchsetzen oder in Rustdoc und Parameterbenennung als Mindest-*Tokenlänge* kennzeichnen (F-25). (5) Das alte `HashMap`-basierte `Trie` entfernen, falls nicht mehr verwendet (Verwendung vorher prüfen **\[H\]**). (6) Benchmark-Korrektur: WP-5.

**Abnahme.** Differential-, Eigenschafts- und Allokationstest grün; kein Zerlegungsunterschied zur Referenz im Korpus.

### WP-11: Engine, Facade, Checkpoint

**Soll.** (1) `test_tdel_3_…` zu einem echten Test machen: Löschnachweis erzeugen, mit gültigem Schlüssel `Ok`, mit falschem `Err` (F-10). (2) Compliance-Profil: Entscheidung **\[O\]** (A: ohne `Sovereign`-Lizenz öffnen; B: Gate bleibt, Test erwartet `LicenseError::NotActivated`), als ADR festhalten, Testkommentar anpassen (F-11). (3) Tenant-Drop-Test auf `drop_collection_with_erasure` plus `wait_completed` umstellen; ein zweiter Test prüft `Err(Erased)` **vor** `Completed` (Namenssperre bis `Completed`). (4) `relate_with_provenance`: Rollback auf **allen** Fehlerpfaden (Guard-Muster), echte `DocId` der Relation statt `dummy_doc_id`; Regressionstest mit ungültiger Quelle: die Transaktion darf nicht offen bleiben (F-27). (5) `AUTO_EXTRACTION_REGISTRY` in den Collection-Zustand verlagern oder beim Drop entfernen; Test: Collection droppen, neue anlegen, keine geerbte Konfiguration (F-26). (6) `wal_tail_offset` implementieren oder das Feld samt Platzhaltertext entfernen (F-28). (7) `NoopLlmGenerator` durch einen expliziten Modus ohne Generator ersetzen; stillen Erfolg ausschließen (F-29). (8) Kein `#[ignore]` ohne Ticketverweis.

**Abnahme.** `stress__contextra` und `stress__engine` in allen Modi (`par`, `t1`, `t2n`, `--ignored`) ohne Rotfall.

### WP-12: Gates, Supply Chain, Dokumentation, Crates

**Soll.** (1) Einmaliger reiner `cargo fmt --all`-Commit in `.git-blame-ignore-revs`, danach `fmt --check` als Pflicht. (2) `cargo clippy --workspace --all-targets --keep-going --message-format=json` und Ratchet je Crate (`.clippy-baseline.json`, `.panic-baseline.json`); die veraltete Variante `GraphRepairFailed` entfernen. (3) `cargo deny check` und `cargo audit` grün mit datierten, begründeten Ausnahmen (F-34). (4) Dokumentation: **ein** Dokument als Quelle der Wahrheit (dieses), ältere Stabilisierungs- und Evidenzdokumente nach `docs/archiv/` verschieben oder löschen; Crate-Status (`STATUS.md`, `PLAN.md`) auf einen Verweis auf dieses Dokument reduzieren; `CLAUDE.md` §3 (Sandbox-Einschränkung von Repo-Zustand trennen) und §5 (kein fester HEAD) korrigieren; `INV-FSYNC-1` als Erratum in `docs/SPEC.md`. (5) Platzhaltertests `wal_spec_pending.rs`: ADR-N12/N13 priorisieren oder die Tests in eine Spezifikationsdatei überführen; nackte `#[ignore]` mit Begründung versehen (F-12). (6) Nächtlicher Workflow für Miri, ASan, Loom und Fuzz; die Summary behauptet „bestanden“ nur bei tatsächlichem `PASS`. (7) **Entscheidung** zu `contextra-infer-onnx`, `contextra-infer-ollama` und `contextra-ingest`: Workspace-Mitglied mit Eintrag in `capabilities.toml` und `AGENTS.md` **oder** entfernen; `contextra-ingest` danach vollständig reviewen (F-16, F-31).

## 6. Reihenfolge, Teststrategie, Gesamtabnahme, Risiken

```text
Phase 1 (P0 – Build, Messvalidität, Durability):
  WP-1 ──> WP-3        WP-4 (unabhängig)       WP-6 (unabhängig)
  WP-2 Stufe 1 ──> WP-3
Phase 2 (P1 – Architektur und Leistung, jeweils gemessen mit WP-4):
  WP-7   WP-8   WP-9 (nach WP-2/WP-3)   WP-10   WP-11   WP-5
Phase 3 (P2 – Gates, Dokumentation, Crate-Entscheidungen):
  WP-12
Phase 4 (Nachweis):
  Volllauf 3× grün · vollständiger Benchmark-Lauf (Swap 0, 0 PENDING) · Nightly Miri/ASan/Loom/Fuzz
  WP-2 Stufe 2 (CommitOrderGate) erst nach Phase 1 und grünem Loom-Modell
```

**Teststrategie.** Pro Paket ein Regressionstest, der ohne den Fix rot ist (roter Commit zuerst). Deterministisch statt zeitbasiert (Latch/Barrier statt `sleep`, `tokio::time::pause()`, Fault-Injection nur über `WalFaults`). `nextest` mit Prozess-Isolation als Gegenprobe; ein nur isoliert grüner Test bleibt ein Befund. `proptest` für Graph, Vector-Kernel, Compound-Splitter und WAL-Rollback gegen ein Referenzmodell; `loom` für `CommitOrderGate` und Registry. Performance-Ziele zählen nur bei Swap = 0, Last < Kerne/2 und CV < 15 % der betroffenen ID; sonst „nicht belastbar“, kein Merge-Blocker.

**Gesamtabnahme (Definition of Done).**

1. `cargo test --no-run --all-targets` mit allen Store-Features kompiliert; der Store-Volllauf als Nicht-Root auf gepinnter Toolchain läuft in drei Wiederholungen ohne Rotfall; `test_crash_kill_durability` 50/50.
2. `failed_commit_seq_gap_restart` und `replay_accepts_seq_gaps` laufen ohne `#[ignore]`; `test_sequence_number_gap_rejected` grün; kein Test mit Namen, der seiner Assertion widerspricht; keine invertierte Assertion ohne dokumentierte Freigabe.
3. `stress__contextra` und `stress__engine` in allen Modi ohne Rotfall; kein `#[ignore]` ohne Ticketverweis.
4. Ein Benchmark-Lauf ohne Swap, mit `RLIMIT_MEMLOCK`, `findmnt -T` und `env.txt`, 0 `PENDING` ohne `abbruchgrund`, ohne absolute Heimatpfade, mit echtem Retrieval-Harness (≥ 100 Abfragen, Zeitstempel zur Laufzeit).
5. Gemessene Hypothesenziele (Graph-Skalierung, Vector/SIMD, Store, Text) im sauberen Lauf bestätigt oder mit Begründung neu festgelegt.
6. `fmt`, `clippy` (Ratchet), `deny`, `audit` grün; 0 Schlüssel- und Temp-Dateien im Git-Index; jedes Crate im `crates/`-Verzeichnis ist Workspace-Mitglied und in `capabilities.toml` geführt oder entfernt; Nightly-Workflow mindestens einmal gelaufen und dokumentiert.

**Risiken.**

| Risiko | Wirkung | Gegenmaßnahme |
| --- | --- | --- |
| `CommitOrderGate` verletzt Sichtbarkeits- oder HMAC-Reihenfolge | Datenverlust oder Lücken nach Crash | Stufe 1 zuerst; Feature-Flag `commit_order_gate`; Crash- und Loom-Tests vor Aktivierung |
| `RecoveryTruncate` öffnet eine Umgehung der Poison-Sperre | Schreiben auf vergiftetes WAL | Nur aus `recover_from_poison_locked`, nur für `TornWrite`, CAS beim Abschluss; Test je irreversibler Ursache |
| Graph-Umbau ändert Leseergebnisse | falsche Traversierung | Modelltest gegen die bisherige Implementierung vor Löschen des Altpfads |
| Andere Summationsreihenfolge in SIMD ändert Ränge bei Gleichstand | andere ANN-Ergebnisse | Toleranztests; Recall-Vergleich mit echten Daten |
| Compound-Splitter weicht stillschweigend vom Altverhalten ab | schlechtere Suchergebnisse | Differentialtest (WP-10) vor weiterem Umbau |
| VNNI-Pfad auf Hardware falsch | falsche `u8`-Distanzen auf AVX-512-VNNI-CPUs | Hardware-Lauf (WP-8) vor Release; Skalar-Differentialtest |
| Ungeprüftes Crate `contextra-ingest` gelangt in ein Release | unbekannte Sicherheits- und Qualitätsmängel | Review und Gate-Aufnahme (WP-12) vor Aufnahme in den Workspace |
| Produktentscheidungen bleiben offen | WP-11 und WP-12 blockiert | Entscheidungen in Phase 1 einholen |
| Messwerte verrauscht | falsche Prioritäten | Alle Zielwerte als Hypothesen, Neumessung vor und nach jedem Paket |

## 7. Offene Entscheidungen \[O\]

1. Freigabe des Entscheidungseintrags D-26 durch eine zweite Person bzw. Wahl von Lösung (a) oder (b) für F-01.
2. Compliance-Profil lizenzfrei (A) oder gated (B).
3. `INV-VEC-ZEROIZE-1`: Variante (a) oder (b).
4. Bleibt `evidence/` versioniert?
5. Werden `contextra-infer-onnx`, `contextra-infer-ollama` und `contextra-ingest` Workspace-Mitglieder oder entfernt?
6. Freigaben des Produktverantwortlichen für verschlüsselte Medien im Profil *Regulated* und den Port `MediaScrub`.

## 8. Verifikationsgrenzen und Neu-Messbedarf

- **Nichts wurde kompiliert oder ausgeführt.** F-02 (Kompilierfehler), F-05 (Wirkung des Pending-Delete-Fixes), F-07 (Auswirkung des Testzweigs), F-09 (Reihenfolge paralleler Appends), F-26 (Adresswiederverwendung) und F-27 (Transaktions-`Drop`) sind aus dem Quelltext abgeleitet und brauchen je einen roten Test.
- **Mit \[Ü\] markierte Aussagen** (Fsync-Gate-Fix, AVX2-Akkumulatoren, Graph-Skalierungszahlen, Panic- und Lint-Zählungen, Verweise auf SPEC-Abschnitte, `redb`-Änderung, Splitter-Umbau, `filtered_search_selectivity_bench`-Build-Fix) wurden an HEAD nicht neu geprüft.
- **Nicht reviewt:** der Inhalt von `contextra-ingest` und der beiden Inferenz-Crates (F-16, F-31).
- **Evidenz ist veraltet oder verrauscht.** Store-Lauf: Stand `12756df`, root, ungepinnte Toolchain. 13-h-Lauf: ungespeicherte Änderungen, Swap ≈ 12 GiB, Last ≈ 3,55. Lauf `bca05eadf`: ungültige Umgebung, keine Bench-Messungen. **Alle Performance-Zahlen aus diesen Läufen taugen nur für Größenordnungen (Faktoren > 10× und Skalierungsordnungen).**
- **Erste Messaufgaben nach WP-1 und WP-4:** (1) Store-Volllauf an HEAD, (2) `lsm_commit_probe` und `wal_bench` an HEAD, (3) `simd_bench` und `distance_bench` an HEAD inkl. VNNI-Hardware, (4) korrigierter `text_bench`, (5) Graph-Skalierung vor dem Umbau als Basis, (6) `fsync`-Zahl je Commit für Contextra und `redb`.
