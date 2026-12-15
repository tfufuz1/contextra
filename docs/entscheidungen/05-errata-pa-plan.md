<!-- Teil von docs/ENTSCHEIDUNGEN.md (Register Rev. 12). Index: docs/ENTSCHEIDUNGEN.md. Nur diesen Teil lesen. -->
# Register Teil 5: Errata, Prüfaufträge, Korrekturen, Umsetzungsplan

## 1e. Errata (Wortlaut)

**Erratum `E-34` (2026-12-01, Basis `HEAD 7e17f1b58`):**
- **Belege am Code:** `crates/contextra-store/src/erasure/mod.rs:293-1764` (`StoreErasureKernel` vollständig implementiert), `crates/contextra-store/src/erasure/gate.rs:410-453` (`StoreGate` mit `~1 ns` `AtomicBool::load(Acquire)`-Fast-Path), `crates/contextra-store/src/erasure/journal.rs:1070-1115` (`Journal::open` mit 8-MiB-Vorab-Allokation → auf lazy/≤ 64 KiB umzustellen), `crates/contextra-store/src/erasure/purge_lsm.rs:714-802` (`KernelStoreScanner` mit `K-51`-Scope-Defekt), `crates/contextra-engine/src/erasure/driver.rs:1-544` (resumable Saga ohne Locks über Layer-Calls), `crates/contextra-engine/src/contextra_impl/lifecycle.rs:129-137` (`LayerRegistry::default()` leer), `crates/contextra/tests/deletion_e2e.rs:62-164` (`test_tdel_1` 60s-Timeout durch `K-51`, `test_tdel_3` `BLOCKED`-Scheintest).
- **Verifikation:** `cargo test -p contextra-store --lib erasure::` (14/14 PASS) und `cargo test -p contextra-store --test core erasure_` (12/12 PASS) belegen die Funktionsfähigkeit des Store-Kerns; `D-34` wird daher auf den Rückbau des unverdrahteten Compliance-/Scrub-/Alt-Purger-Mantels präzisiert, während der schlanke Löschketten-Kern erhalten bleibt und in `R0.3a` fertig verdrahtet wird.

**Erratum `E-43` (2026-12-02, Basis `HEAD ffd75a6b0`, Evidenz `evidence/bench-20261202T011303Z-b792f7f32/`) — Performance-Härtung (`D-38`…`D-45`):**
- **Belege am Code:** `crates/contextra-rank/src/fusion/rrf.rs:41-107` (String-/HashMap-Fusion, Vollsortierung; 2×10k = 11,46 ms), `crates/contextra-mvcc/src/ssi.rs:912,947,982,1041-1044` + `seq_log.rs:463-483` (SSI-Validierung `O(R·Historie)`), `crates/contextra-store/src/sstable/bloom.rs:90-91` (BLAKE3 je Bloom-Probe), `crates/contextra-store/src/sstable/reader.rs:789-799,881-896` (`spawn_blocking` je Blocklesevorgang; ungecachter Punktzugriff 9,4 µs), `crates/contextra-vector/src/hnsw/core_search.rs:79-84,173-176` + `partial_rebuild.rs:54` (Write-Lock und Allokationen im Suchpfad), `crates/contextra-vector/benches/hnsw_delete_search_bench.rs:29-36,105` (Recall nur auf Zufallsdaten), `crates/contextra-engine/src/collection/search/hybrid/query.rs:103,143,158,171` (sequenzielle Signale, `len()` je Query), `crates/contextra-checkpoint/benches/checkpoint_bench.rs:143-165` (wachsender Zustand), `crates/contextra-graph/src/csr/inner/mod.rs:170-175` (Deep-Clone).
- **Normänderungen:** (1) §6.1 — die Hash-Wahl „FNV-1a / fester `ahash`-Seed“ wird durch **XXH3-64** (`twox-hash`, Seed 0) ersetzt (`D-41`). (2) §6.2/§3.2-Format-Liste — SSTable **V5** (= V4 + Footer-Byte `bloom_hash_id`) mit Reader-Kompatibilität V3/V4/V5 (Regel 3, `D-41`). (3) §6.4 — `StorageEngine::multi_get_at` (additiv, Default-Implementierung) (`D-42`). (4) §7.3 — HNSW-Suchpfad inkl. Telemetrie lesend; das `0,514`-Recall-Gate aus der Crate-Doku entfällt zugunsten der Gates aus `D-43`. (5) §8.3 — die Abnahmetabelle wird um die R1-Gates aus `D-39`…`D-45` ergänzt; bestehende Schwellen bleiben als Mindestanforderung gültig, die `E-43`-Schwellen sind die Zielwerte für `R4.1`.
- **Verifikation:** statische Code-Lesung + Auswertung `bench_results.csv`; es wurde **kein** `cargo`-Lauf für `E-43` ausgeführt. Jede Entscheidung wird in ihrem Arbeitspaket rot-vor-grün mit dem genannten Gate nachgewiesen.

**Erratum `E-44` (2026-12-03, Basis `HEAD 3d61081cb`) — Loom-Cfg der Sync-Fassade (`D-02`, `B-06`):**
- **Beleg:** Unter globalem `RUSTFLAGS="--cfg loom"` schaltet `tokio` in seinen eigenen Loom-Modus und bricht mit `error[E0432]: unresolved import crate::sync::AtomicWaker` ab (`tokio-1.54.1/src/task/local.rs:9`; `evidence/bench-20261202T011303Z-b792f7f32/results.csv:106`, `logs/104_loom__mvcc.log`; am 2026-12-03 reproduziert).
- **Normänderung:** `contextra-sync` und `contextra-mvcc` schalten auf das eigene Cfg **`contextra_loom`** (`RUSTFLAGS="--cfg contextra_loom"`). Dies präzisiert `D-02` („`cfg(loom)`“), die Loom-Zeile in §3.1 und jede Nennung von `--cfg loom` für diese beiden Crates (§8.1, `crates/contextra-mvcc/{AGENTS,SPEC}.md` `DEC-04`).
- **Nicht umfasst:** `store`, `engine`, `vector`, `testkit` und `db` behalten ihre crate-eigenen `cfg(loom)`-Pfade, bis ihre Pakete migrieren; `check-cfg` führt beide Namen, der Runner wählt das Cfg je Crate.

**Erratum `E-45` (2026-12-03, Basis `HEAD 5e6017a09`) — Commit-Register mit Per-Key-Historie (`D-40`):**
- **Beleg:** Mit dem in `D-40` genannten Modell `exact: BTreeMap<Key, u64>` geht beim Überschreiben die ältere Sequenz verloren; `forget_range` des jüngeren Commits erzeugte dann einen False Negative (`INV-MVCC-SSI-1`). Die bisherige Rekonstruktion durchsuchte ältere Buckets linear (`crates/contextra-mvcc/src/ssi.rs:424-439` am `HEAD e0888142e`; `D-40` verbietet Historien-Scans). Test `forget_range_keeps_older_commit_of_same_key`, `tests/ssi_forget_oracle.rs`.
- **Normänderung:** `exact: BTreeMap<Bytes, VecDeque<u64>>` (alle ungeprunten Sequenzen je Key), Index `by_seq: BTreeMap<u64, Vec<Bytes>>`, `coarse_by_seq: BTreeMap<u64, {seq_lo, Vec<Bytes>}>`. Die Kapazität zählt `(Key, Sequenz)`-Paare plus Präfixe. `forget_range` und Prune bleiben `O(R · log K)`.

**Erratum `E-46` (2026-12-03, Basis `HEAD b739c6ab0`) — MSA v4.0 / Rev. 8 (`D-46`…`D-64`):**
- **Belege am Code:** `crates/contextra-mcp/src/config.rs` (`create_embedding_provider`: nur `mock` unter `test`/`test-utils`; Startversuch des Binaries Exit 1 bei leer, `none`, `ollama`, `onnx`, `mock`); `crates/contextra-mcp/src/server_tools.rs` (Chunks als `{id}:chunk:{i}`, je Chunk ein `insert`) gegen `crates/contextra-mcp/src/tools_crud.rs` (`handle_delete` → `col.delete(id)`) und `crates/contextra-engine/src/collection/crud/delete.rs` (genau ein Schlüssel); `crates/contextra-crypto/src/crypto.rs:99-120` (HKDF direkt aus Passphrase); `.github/workflows/ci.yml` (nur `ubuntu-latest`).
- **Normänderungen:** Produktdefinition `docs/SPEC.md` §1; neue Crates `contextra-ingest`, `contextra-cli`, Umbenennung `contextra-infer-ollama` → `contextra-infer-http` (§3.1; `capabilities.toml` folgt im jeweiligen WP, Regel 2); neue Fehlervarianten R-6; neue Persistenzformate Dokument-Manifest, Ingest-Fortschritt, Fingerprint, `keys.hdr` (Regel 3); Plan R0–R4 → F0–F4; `D-32` (Ingest-Teil) ersetzt durch `D-50`; `D-29` präzisiert durch `D-63`; `D-10` präzisiert durch `D-57`; `D-45`-Graph-Gates nur für Feature `graph`.
- **Verifikation:** Build und Start des MCP-Binaries ausgeführt; alles Übrige statisch gelesen. Kein Test- oder Benchmark-Lauf für E-46.

**Erratum `E-47` (2026-12-03, Basis `HEAD ce8ccd9e7`) — Lokale Oberfläche (`D-65`).** Normänderungen: §3.1 (neues Crate `contextra-gui`; `contextra-cli` als Grundgerüst mit optionaler Kante `gui`), §3.3 (befristete Ausnahme), neuer §8.10, §10.4 (`GUI-A1`…`A4`), §11 (Spur `G.0`…`G.3`); `deny.toml`: `contextra-gui` als `tokio`-Wrapper. Belege: `crates/contextra-gui/Cargo.toml` (interne Kanten), `crates/contextra-engine/src/erasure/api.rs:93-133` (`erase` auf Dokumentebene löst nur Basisschlüssel auf), `crates/contextra-engine/src/erasure/api.rs:212-249` (`docs` zählt nur `DocScope::Set`), `crates/contextra-gui/src/worker.rs` (Plan-Bindung). Verifikation: Crate-Tests, Clippy für `gui`/`cli` und `tests/arch` ausgeführt; `cargo deny check` grün, mit `--all-features` rot (`E7`); keine GUI mit Fenster gestartet.

**Erratum `E-48` (2026-12-05, Basis `HEAD 420a6e176`) — `contextra-infer-http` im Workspace (`D-48`, WP `F0.2a`).** Normänderung: §3.1 Status. Neue Kanten in `capabilities.toml`: `contextra-infer-http` → `ports`, `types` (entspricht §3.1). Belege: `Cargo.toml` (`members`), `crates/contextra-infer-http/Cargo.toml` (`default = ["client", "ports-compat"]`), `crates/contextra-infer-http/src/client/config.rs` (`Dialect`), `crates/contextra-infer-http/tests/openai_dialect.rs`.

**Erratum `E-49` (2026-12-05, Basis `HEAD 420a6e176`) — `contextra mcp` und degradierter Betrieb (`D-48`, WP `F0.2b`).** Normänderungen: §3.1 Status `contextra-cli`; Kanten `contextra-cli` → `contextra`, `mcp`, `infer-http`, `ports` (laut §3.1 vorgesehen; `infer-http` vorerst nicht optional). `deny.toml`: `contextra-cli`, `contextra-infer-http` als `tokio`-Wrapper. Neue Persistenzform: Dokument mit leerem `embedding` und Metadatum `embedding: "pending"`; `__meta:dimension` wird bei Start ohne Embedder nicht geschrieben. Ältere Builds finden `pending`-Dokumente nicht korrekt (kein Downgrade). Belege: `crates/contextra-engine/src/collection/crud/insert.rs` (`insert_pending`), `crates/contextra-engine/src/contextra_impl/lifecycle.rs` (`open_text_only`), `crates/contextra-engine/tests/pending_embeddings.rs`, `crates/contextra-cli/src/mcp.rs`.

**Erratum `E-50` (2026-12-05, Basis `HEAD ad9f3cd99`) — Rev. 9 / MSA v4.1, vertikale Verschmelzung (`D-66`…`D-77`):**
- **Belege am Code:** `crates/contextra-engine/src/transaction/db_transaction_commit.rs:224-385` (vier durable Commits, Saga), `crates/contextra-engine/src/transaction/compensating_actions.rs:255-330` (löschende Kompensation), `crates/contextra-vector/src/hnsw/vector_index_impl.rs:289-307,346-351` und `crates/contextra-vector/src/hnsw/seq_log.rs:194-211` (TxId als Sichtbarkeit, Vollscan je Kandidat), `crates/contextra-store/src/lsm/ops/write.rs:597-598` (Sequenz je Operation), `crates/contextra-engine/src/collection/mod.rs:81-101,579-609` (JSON-Embedding, Neuaufbau beim Öffnen), `crates/contextra-vector/src/hnsw/types.rs:600-604,795-801,1190-1212` (Persistenz ohne Produktionsaufrufer), `crates/contextra-mcp/src/server_tools.rs:306` (Commit je Chunk).
- **Normänderungen:** `docs/SPEC.md` §3.1 (Graph optional in `engine`), §5.1 (Chunk-Identität), §5.2 (Löschen = `Retire` des Slots), §6.1 (ersetzt `D-60`), §6.3 (Batch-Frame), neuer §6.9 (Commit- und Sichtbarkeitsmodell), §6.7 (Checkpoint ohne Index-Neuaufbau), §8.2–§8.4 (`QueryScope`, Flat-Grundpfad, Text-Segmente), §10.2/§10.3 (neue Gates), §11 (Phase V). Neue Persistenzformate (Batch-Frame, `r:{slot}`, Vektor-/Text-Segmente, Sichtbarkeitstabelle, Manifest-Eintrag mit `applied_seq`) mit Migration, Fixture und Kompatibilitätstest.
- **Herleitung:** §1f „Herleitung Rev. 9“; Befunde `A-01`…`A-22` in `docs/fehlerinventar.md`.
- **Verifikation:** statisch; kein Build-, Test- oder Benchmark-Lauf. Die Wirkungsaussagen zu `A-01`, `A-02`, `A-07` sind Herleitungen und werden in `V0` durch rote Tests bestätigt oder widerlegt.

**Erratum `E-51` (2026-12-05, Basis `HEAD ad9f3cd99`) — Konsumenten von `contextra-db` entkoppelt (`D-28`, Vorlauf `F3.1`):** Die Fassade `contextra` und `contextra-bench` binden `contextra-engine` (bzw. `contextra-ports` für `QueryRewriter`, `TextEmbeddingEngine`, `DriftStatusProvider`) direkt ein. Belege am Code: `crates/contextra/Cargo.toml` (Abhängigkeit `contextra-engine`), `crates/contextra/src/lib.rs:46-52` (Re-Exports), `crates/contextra/src/query_rewriter.rs:27`, `crates/contextra/src/builder.rs:32-81,160`, `crates/contextra/src/agent_memory.rs:31`, `benchmarks/contextra-bench/Cargo.toml` (`contextra-engine`), `benchmarks/contextra-bench/src/{main.rs,beir_eval.rs,bin/scale_100k.rs}`. Entfernt: die fünf nicht eingebundenen Quelldateien `benchmarks/{competitive_bench,migration_benchmarks,relate_bench,rrf_scale_bench,scale_bench}.rs` (in keinem `Cargo.toml`, `context_compaction` existiert nicht). `contextra-db` bleibt bis zur Testtriage (`F3.1`) Workspace-Mitglied, hat aber keinen Konsumenten mehr außer seinen eigenen Tests und Examples. Verifikation: siehe Bericht; kein Lauf in diesem Erratum-Eintrag selbst.

**Erratum `E-52` (2026-12-05, Basis `HEAD ad9f3cd99`) — Entfernung von `contextra-db` und `contextra-infer-onnx` (`D-28`, `D-48`):** Beide Crates sind ohne Konsumenten. `contextra-db` war die Fassade vor `contextra`; alle Re-Exports stammen aus `contextra-engine` und `contextra-ports`, nur die Tests und Examples waren eigen (47 Testdateien, 4 Examples, `fuzz/`). Die Tests bleiben über `git show ad9f3cd99:crates/contextra-db/tests/<datei>` erreichbar; eine Übernahme nach `crates/contextra/tests/` ist nicht erfolgt. `contextra-infer-onnx` war außerhalb des Workspace und ohne Nutzer. Belege: `Cargo.toml` (Mitglieder und `[workspace.dependencies]` ohne beide Einträge), `capabilities.toml` (Block `[crates.contextra-db]` entfernt), `deny.toml` (Wrapper-Liste), `tests/arch/src/lib.rs` (`RING_TABLE` ohne beide Einträge; Fixture des Abwärts-Tests auf `contextra`), `Cargo.lock`. Verifikation: `cargo tree` ohne Kante auf `contextra-db`; siehe Bericht.

**Erratum `E-53` (2026-12-05, Basis `HEAD cc648ddad`) — Semantik von `SUPERSEDES` (§8.7), vom Auftraggeber bestätigt.** Befund: `crates/contextra-engine/src/collection/search/hybrid/query.rs:568-597` leitet die Menge ersetzter Dokumente nur aus den Links der geprüften Treffer ab; passt die neue Fassung nicht zur Anfrage, wird die alte ausgeliefert. Normänderung: §8.7 Regeln 1–4. Umgesetzt in `crates/contextra-engine/src/collection/crud/supersedes.rs` (Format v1). Grenze zu `erase`: Einträge, in denen das gelöschte Dokument nur Quelle ist, behalten dessen gehashte `DocId`.

**Erratum `E-54` (2026-12-07, Basis `HEAD 55e121e26`) — MSA v4.2 / Rev. 10, finale Architektur-, Durability- und Konsistenz-Entscheidungen (`D-79`…`D-87`).** Normänderungen: Kopf, §1 (`P3`/`P5`), §2, §3.1/§3.2/§3.3 (`contextra-infer-onnx` entfernt, `CommitApplier` in `ports`, `CollectionId`/`CollectionName`/`GenerationId` in `types`, `contextra-gui` nach 1.0, Rückbau Observer/SSI/`encryption-at-rest`/`vector/persistence/durable.rs`), §4 (`R-1` `-F`-Clippy-Gate, `R-4` `DirSyncStatus`, `R-5` Lock-Ordnung ab `V3`, `R-6` `NeedsMigration`/`WalTailAmbiguous`, `R-7` ab `F1.5`, `R-9` `[profile.bench]` `overflow-checks = true`), §5.1 (`t:{tenant}:c:{col_id}:r:{slot_be32}`, `chunk_slots`, explizites `contextra migrate`), §5.3/§5.4 (G1 auf allen Lesewegen, G3 inkl. WAL-Rotation & Segment-Rewrite, zweiphasiges `compact()` mit `GenerationId`), §6.3 (`MFW5` Klartext + AEAD-verkettet mit `boot_random[8]||counter[4]`-Nonce, `WalCheckpoint.retired_hwm_seq`, `(tenant, col_id)` je Op, `commit_unix_ms`, 3-Wege-Tail-Klassifikation über `RecoveryPolicy`, `I-WAL-1`, Streaming-Replay, WAL-Writer-Aktor), §6.4–§6.6 (`CommitApplier`, SSI entfällt ab `V3`), §6.9 (Schritt-2-Vergabe von `CommitSeq`+`ChunkSlot`+FCW, `TimeIndex`, gelocktes `pin_current`, `OnceLock`-`VisTable` mit `NEVER`, `has_vector`-Bitmap, Pipeline WAL-Writer-Aktor → Applier-Task über `CommitApplier`, `FlushBarrier`), §7.1/§8.2 (ohne `onnx`, `has_vector`-Nachholen), §8.10 (`E1`–`E7` final), §9.3/§9.4, §10.1–§10.3 (`tests/arch` + `#[ignore]`-Gate), §11, Anhang A. Belege: `crates/contextra-store/src/wal/v4.rs:1-120`, `crates/contextra-store/src/wal/flusher.rs:108-120`, `crates/contextra-store/src/wal/replay.rs:102-124`, `crates/contextra-store/src/wal/mod.rs:14-23,144-203`, `crates/contextra-store/src/lsm/ops/write.rs:603-607,1086-1196`, `crates/contextra-store/src/lsm/ops/read.rs:34-47,181-220`, `crates/contextra-store/src/lsm/config.rs:47-79`, `crates/contextra-store/src/erasure/purge_lsm.rs:819-820`, `crates/contextra-store/src/io_seam.rs:113-126`, `crates/contextra-store/tests/fault/wal_flusher_rollback.rs:61-87`, `crates/contextra-store/tests/core/no_encryption_feature.rs:1-18`, `crates/contextra-mvcc/src/snapshot.rs:312-430`, `crates/contextra-vector/src/persistence/durable.rs:167-202`, `crates/contextra-vector/src/compute_pool.rs:72-90`, `crates/contextra-cli/src/mcp.rs:1-120`, `tests/e2e/tests/e2e.rs:95-150`, `Cargo.toml:120-139,175-177`, `deny.toml:7-26`, `Cargo.lock` (`eframe 0.33.3`, `ttf-parser 0.25.1`). Verifikation: `cargo test -p contextra-mvcc --locked m7_full_register_does_not_reject_disjoint_transactions` grün (1/1, 0.00 s); übrige Belege direkt am `HEAD 55e121e26` gelesen.

**Erratum `E-55` (2026-12-07, Basis `HEAD c1bde28`, Merge `store/v3-mvcc-to-txn`) — `contextra-mvcc` in `contextra-store` aufgenommen (`D-77`, Teil von `V3`).** Normänderungen: §3.1 (Zeile `contextra-mvcc` entfällt; `contextra-store` führt das Modul `txn/` und streicht `mvcc` aus den Abhängigkeiten). `capabilities.toml`: Abschnitt `crates.contextra-mvcc` entfernt; `contextra-mvcc` aus `may_depend_on` von `engine`, `store`, `vector` gestrichen (`vector` nutzte es nie im Code, `crates/contextra-vector/Cargo.toml`). Der Code ist verhaltensgleich verschoben (`crates/contextra-store/src/txn/{buffer,pins,ssi,seq_log,committed}.rs`; Tests `tests/txn/`). Einzige Verhaltens-Nähe: Der unerreichbare `_`-Arm in `crates/contextra-store/src/lsm/ops/write.rs` (`validate_commit_ops`) entfällt, weil `IndexOp` im eigenen Crate vollständig bekannt ist. Der tote `cfg(feature = "mvcc")`-Block in `crates/contextra-checkpoint/src/hardlink_cloner.rs` ist entfernt (das Feature war nie definiert). Der Rückbau von SSI (`D-83`) folgt im Zuge von `V3`. `contextra-sync` → `store/src/sync.rs` bleibt offen. Neue interne Kanten: keine (`engine` bindet `store` bereits).

**Erratum `E-56` (2026-12-08, Basis `HEAD d73cbe0c87e6cfa14023294341dafaf13a5a291d`) — Rev. 11, Restentscheidungen vor `V0` (`D-88`…`D-97`):**
- **Nummer.** Der Auftrag nannte `E-55`. Die Nummer ist seit dem Merge `a09bd95ca` durch die Aufnahme von `contextra-mvcc` belegt (`E-55`). Rev. 11 führt deshalb `E-56` (W-26).
- **Wirksamkeit.** `E-56` ändert Normtext in `docs/SPEC.md`. Der SPEC-Diff ist nach Freigabe durch den Nutzer (2026-12-08) in `docs/SPEC.md` übernommen (MSA v4.3). `D-88`…`D-97` binden die Pakete ab `V0`.
- **Normänderungen (angewendet, MSA v4.3).** `SPEC` Kopf, §1 P3 (`D-96`), §2, §3.1 (`contextra-cli` ohne `migrate`, `contextra-crypto` ohne Legacy-`WalHmac`), §4 `R-1` (`D-93`), `R-6` (`UnsupportedStoreVersion`, `WalApplyFailed`; `NeedsMigration` entfällt), §5.1 (Slot-Reuse, Idempotenz, kanonischer Datensatz, Altbestände ohne Migration), §5.3 (Quarantäne als Löschschicht), §5.4 (`compact()`-Auslösung), §6.3 (kein Legacy-Replay, `WalTailPolicy`), §6.5 (`apply_batch`-Signatur), §6.9 (Schritt 2, Kompensation, Slot-Raum, `NEVER`, Rückbau), §9.1, §9.4, §10.1, §10.3, §11 (`V0`, `V2`, `V3`, `F0.3`, `F1.6`, `F3.1`, `F3.4`), Anhang A (seit der Bereinigung vom 2026-12-08 nur noch Verweis auf dieses Register).
- **Ersetzt oder präzisiert.** `D-81` Nr. 5 ersetzt durch `D-92`; `D-63` Migrationsabsatz entfällt; „Regel 3“ (Formatmigration, früher `AGENTS.md`) bis 1.0 nach `D-92` Nr. 4; `D-66`-Gate, `D-68`, `D-80`, `D-81` Nr. 4, `D-83` präzisiert (Statuszeilen an den Einträgen).
- **Belege am Code.** `crates/contextra-store/src/wal/io.rs:60-90,648-650,711-712`; `crates/contextra-store/src/wal/flusher.rs:489-493`; `crates/contextra-store/src/lsm/ops/write.rs:561-568`; `crates/contextra-store/src/lsm/recovery.rs:440-446,512-536`; `crates/contextra-store/src/lsm/config.rs:69-79`; `crates/contextra-store/src/wal/v4.rs:98-114`; `crates/contextra-types/src/error.rs:425`; `crates/contextra-engine/src/collection/crud/insert.rs:349,353`; `crates/contextra-engine/src/export.rs:151`; `crates/contextra-engine/src/collection/query_builder/builder_exec.rs:177`; `crates/contextra-engine/src/collection/fingerprint.rs:60-66`; `crates/contextra-engine/src/transaction/db_transaction_commit.rs:325`; `crates/contextra-rank/src/fusion/types.rs:257` neben `crates/contextra-types/src/types/saos.rs:162`; `clippy.toml`.
- **Verifikation.** ✔ Lauf: Clippy-Probelauf für `D-93` (192 Produktionsstellen), `cargo test -p contextra-store --locked --test txn` (74/74, 0 ignoriert). Alles Übrige statisch gelesen. Kein Build des Release-Binaries, kein E2E-, Loom-, Miri- oder Fuzz-Lauf.

**Erratum `E-57` (2026-12-08, Basis `HEAD d73cbe0c87e6cfa14023294341dafaf13a5a291d`) — Rev. 12, Konzeptabgleich (`D-98`…`D-103`):**

> **Rev. 13:** teilweise ersetzt durch `D-123` (Blockmarker deterministisch statt zufällig je Anfrage) und `D-139` (keine Linux-Sandbox in 1.0, Worker-Prozess mit Ressourcenlimits).
- **Wirksamkeit.** `E-57` ändert Normtext in `docs/SPEC.md` (MSA v4.4), auf Anordnung des Nutzers vom 2026-12-08 endgültig entschieden und übernommen. `D-98`…`D-103` binden die Pakete `V0`, `V1`, `V4`, `F0.5`, `F1.2`, `F1.3`, `F1.4`, `F2.1`, `F2.3`, `F2.4`, `F3.5`, `F3.6`.
- **Normänderungen (angewendet, MSA v4.4).** `SPEC` Kopf; §1 P4 (Verweis §5.5); §4 `R-2` (Geheimnis-Typen), `R-6` (`SnapshotExpired`), `R-10` (Reserve, `ReadOnlyDegraded`); §5.3 (Bündelung, Reserve, Nachweis); §5.5 neu (Garantiegrenze); §6.7 (HNSW-Snapshot bei G3 verworfen); §6.9 (Snapshot-Frist, Flush lässt gesperrte Slots aus); §7.2 (Sandbox des `ingest-worker`); §8.4/§8.5 (Statistik über `QueryScope`); §8.6 (Blockgrenzen); §8.10 Nr. 7; §9.1, §9.3, §9.4 (Reserve, Frist, Host-Diagnose); §10.1 (Sprachgate, Geheimnis-Gate); §10.3; §11 (`V0`, `V1`, `V4`, `F0.5`, `F1.2`, `F1.3`, `F1.4`, `F2.1`, `F2.3`, `F2.4`, `F3.5`, `F3.6`).
- **Ersetzt oder präzisiert.** Grenzsatz in `D-54` ersetzt durch `D-100`. Alle Verweise auf „`AGENTS.md` Regel 8“ (`D-01`, `D-34`, `D-42`, `D-64`, `SPEC` §1, §8.5, §8.10) zeigen auf `SPEC` §5.5 (`D-101`). `D-52` Rendering um zufällige Blockgrenzen ergänzt: Jede `recall`-Antwort begrenzt Belegblöcke mit einer je Anfrage über `Rng` gewürfelten Marke (16 Hex-Zeichen), die im Belegtext nicht vorkommt (sonst neu würfeln); Steuerzeichen werden aus Belegen entfernt. `D-50` ergänzt: Unter Linux läuft `contextra ingest-worker` zusätzlich unter Landlock (kein Dateisystemzugriff außer stdin/stdout) und einer seccomp-Positivliste mit `PR_SET_NO_NEW_PRIVS`, über die Crates `landlock` und `seccompiler` hinter Feature `sandbox` (Default an im Binary unter Linux); macOS und Windows behalten die Prozessisolation ohne Zusatzschicht. `D-36`/`R-2` ergänzt: Typen mit Schlüsselmaterial (`KeyManager`, Teilschlüssel, DEK/KEK aus `D-63`) implementieren weder `Clone`, `Default` noch `Serialize` und nur ein geschwärztes `Debug`; `tests/arch` prüft das per Typliste. `contextra doctor` (`SPEC` §9.4) meldet zusätzlich Swap (aktiv/verschlüsselt/unbekannt), Core-Dump-Einstellung und `erase_reserve`, nur als Diagnose.
- **Belege am Code.** `crates/contextra-ports/src/scanner/session.rs:53-61`; `crates/contextra-store/src/erasure/purge_lsm.rs:783-860`; `crates/contextra-vector/src/compat/scanner.rs:57-72`; `crates/contextra-ports/src/scanner/layer.rs:12-27`; `crates/contextra-types/src/error.rs:507`; `crates/contextra-store/src/io_seam/append_file.rs:67`; `crates/contextra-engine/src/erasure/driver.rs:476-488`; `crates/contextra-engine/src/erasure/config.rs:29`; `crates/contextra-store/src/txn/pins.rs:49,56`; `crates/contextra-text/src/memory_index.rs:73,314`; `crates/contextra-crypto/src/crypto.rs:81-97`; `crates/contextra-store/src/sstable/builder.rs:271`.
- **Verifikation.** Alles statisch gelesen. Kein Build, kein Testlauf.

---

## 2. Prüfaufträge (PA) – Ergebnisse

Legende: ✔ Code (gelesen) · ✔ Lauf (ausgeführt) · ▷ Lauf nötig (Konsequenz ist festgelegt).

| ID | Ergebnis | Klasse | Folge |
| --- | --- | --- | --- |
| PA-01 | Seal-Test unter Root nicht ausführbar | ▷ | grün als Nicht-Root ⇒ kein Fix; rot ⇒ Fix in S1 (unverändert) |
| PA-02 | Test `manifest_rollover_keeps_wal_hwm_and_dead_sstables` (`manifest/tests.rs:134`) und `wal_hwm`-Roundtrip (`:60`) **existieren** | ✔ Code / ▷ grün | F1 erledigt, sobald grün |
| PA-03 | `store/tests/loom_catalog_publish.rs` modelliert Flush, Compaction **und Rollover**, prüft aber nur ein **Modell** (B6) | ✔ Code | F2 für das Modell erledigt; Echtcode-Nachweis über D-02 |
| PA-04 | `rollover.rs`: `rename_attempted` ⇒ Poison bei jedem Fehler ab `rename` (inkl. `sync_dir`, Reopen) | ✔ Code | **F4 erledigt** |
| PA-05 | `wal/mod.rs:850` kürzt Torn-Tail beim Öffnen (`wal.truncate`) | ✔ Code | **F5 erledigt; in `V3` durch `D-81` (3-Wege-Klassifikation) präzisiert** |
| PA-06 | `manifest/core.rs:75,94,263`: leere Datei ⇒ leer; < 5 Byte nur Magic-Präfix ⇒ Neu-Init; Nicht-Präfix ⇒ Fehler | ✔ Code | **F6 erledigt**; Test „1–4 Byte“ ergänzen |
| PA-07 | `compaction.rs:203` `manifest.append_batch` **vor** `sstables.write()` (`:208`) | ✔ Code | **F9 erledigt** (außerhalb) |
| PA-08 | `VfsFile` hat `read_at`, `write_at`, `append`, `set_len`, `len`, `sync_data`, `sync_all` | ✔ Code | Port unverändert; Fehlendes nur additiv |
| PA-09 | Produktives `tokio::fs`: `wal/mod.rs:66` (Shim), `lsm/engine.rs:403,468,484`, `scanner/wal.rs:71,92`, `scanner/sstable.rs:80,148` (`fsync.rs:43` Test, `io_seam.rs` Kommentar) | ✔ Code | **mit WAL-Writer-Aktor/`StoreIo` in `V3` erledigt** |
| PA-10/11/12/13/18 | wie SPEC Anhang C | ✔ Code | unverändert |
| PA-14 | siehe D-20 | ✔ Code | Pflichttest ergänzen |
| PA-15 | Nur 2 Dateien der Engine referenzieren `TenantScopedStorage` | ✔ Code (indiz) | **Annahme B:** Pfade nachziehen, Test je Pfad (WP-E) |
| PA-16 | siehe D-18 | ✔ Code | Feld bleibt |
| PA-17 | siehe D-19 | ✔ Code | Migration |
| PA-19 | Build/Test/Clippy/Deny + 3 `#[ignore]` | ▷ | **ersetzt durch `-F`-Clippy-Integritätsgate (`D-85`)** |
| PA-20 | siehe D-17 | ✔ Code | Regel präzisiert |
| PA-21 | `python3 tools/erasure_gates.py`: **487 Dateien, 1 Verstoß, 29 Altlasten**; Verstoß: `crates/contextra-crypto/src/dek.rs` hat Baseline-Eintrag `G-2 … 1`, aber 0 Funde | ✔ Lauf | **Baseline senken** (Eintrag streichen, nie erhöhen); bis dahin ist das Gate rot |
| PA-23 | Re-Verifikation nach Pull auf `b6c2716` (29.11.2026): K-33 (`mod.rs:394`, `recovery.rs:288`), K-45 (`driver.rs:175`), K-46 (`driver.rs:127,335,339`), K-49 (`driver.rs:106–113`) bestätigt; A-4 im Kernel implementiert (`mod.rs:313,1187`); `erasure_gates.py` ⇒ 495 Dateien, 0 Verstöße, 28 Altlasten (PA-21 erledigt) | ✔ Code, ✔ Lauf | SPEC Rev. 4; K-61…K-64; Nichts wurde mit `cargo` gebaut oder getestet |
| PA-22 | `TST-STORE-SST-3`, `TST-VEC-CB-1`, `TST-MCP-CUR-1`, `TST-STORE-LOCK-1` | ▷ | rot ⇒ WP in §9 ergänzen |
| PA-24 | Braucht die Engine nach `D-67`/`D-68` noch SSI, oder genügt Snapshot-Isolation mit First-Committer-Wins auf dem Dokument-Manifest? | ◆ entschieden (`D-83`), erweitert (`D-97`) | `PA-24`-Test in `V0` belegt Ghost-Chunk-Anomalie ohne Konfliktprüfung; in `V3` ersetzt `O(1)` Dokument-Manifest-FCW das SSI-Modul vollständig, SSI wird gelöscht, `F1.0` entfällt. Rev. 11: zusätzlicher dokumentübergreifender Fall (`T-RMW-1` c); `D-83` steht unter Vorbehalt von `PA-25` |
| PA-25 | Inventar aller Read-Modify-Write-Pfade (`D-97`) | ▷ `V0` | Klasse (a) Aktor / (b) FCW / (c) ein Schreiber / (d) idempotent je Pfad; Pfad ohne Klasse ⇒ Rot-Test und Neuentscheidung vor dem SSI-Rückbau |
| PA-26 | OOM-Journal: Abbrüche der Messläufe vom 28.11., 05.12., 06.12. | ▷ Messhost | OOM belegt ⇒ Lauf unter `MemoryMax` wiederholen; nicht belegt ⇒ Heartbeat (`BX-19`) zuerst |
| PA-27 | `BX-03`: `proof_concurrent_flush_and_truncate_no_panic` flackert | ▷ | reproduziert ⇒ Ursache benennen, Fix nur wenn der Pfad `V3` überlebt; 200 grüne Läufe ⇒ widerlegt |
| PA-28 | `A7`/`A8` am HEAD (Subprozess-Kill mit Zeugenprotokoll, `chaos_task_massacre`, `fsync_timeout_triggers_clean_rollback`) | ▷ | rot ⇒ `V0`-Rot-Test, Behebung durch `V3`-Pipeline; grün ohne Zeugen ⇒ Test ungültig (`K-020`) |
| PA-29 | Deep-Lauf Loom/Miri/Fuzz | ▷ | rot ⇒ Eintrag je Befund; Build rot ⇒ `F0.5` zuerst |
| PA-30 | `BX-17`: Hybrid vs. bestes Einzelsignal | ▷ | unterschritten ⇒ Kalibrierung nach `D-59` |
| PA-31 | `P-02`: `rebuild_region` senkt Recall | ▷ | rot ⇒ `F3.4`, vor der `D-95`-Messung |
| PA-32 | `D-06`, `D-08` am HEAD | ▷ | Abweichung ⇒ Statuszeile |
| PA-33 | Windows `sync_parent` (`vector/persistence/durable.rs:167-213`) | ▷ Windows | Poison bei `UnsupportedOnPlatform` bestätigt ⇒ bleibt im `V4`-Umzug (`D-84`) |
| PA-34 | `#[ignore]` in `ssi.rs` | ✔ Code, ✔ Lauf | 0 `#[ignore]` in `store/src/txn` und `store/tests/txn`; `cargo test -p contextra-store --locked --test txn` 74/74 grün, 0 ignoriert (HEAD `d73cbe0c8`). Erledigt; SSI entfällt in `V3` |

**Diagnoseplan Rev. 11 (Befehle und erwartete Ergebnisse).** Keine dieser Fragen ist entschieden; Eigentümer in §4.

| PA | Gegenstand | Vorgehen | Erwartetes Ergebnis | Folge je Ausgang |
| --- | --- | --- | --- | --- |
| – | – | – | – | *(historisch leer in Rev. 11; in Rev. 13+ aufgelöst)* |

**Prüfaufträge aus der Inventar-Konsolidierung (2026-12-08).** Befunde ohne D-Eintrag aus `docs/fehlerinventar.md`. **Rev. 13:** alle sechs entschieden in `D-117` (Standardwert, Messgate, WP).

| ID | Gegenstand | Vorgehen | Folge je Ausgang |
| --- | --- | --- | --- |
| `PA-35` | `AU-N01`: kein automatischer MemTable-Flush (`store/lsm/engine.rs:479`, `request_flush()` ohne Wartenden) | Test: Dauer-Insert ohne `flush()` über `memtable_size` hinaus, MemTable-Größe und SST-Zahl beobachten | bestätigt ⇒ Rot-Test in `V0`, Flush-Auslösung über `FlushBarrier`/Budget (`D-80`, `D-55`) in `V3` festlegen; widerlegt ⇒ Befund schließen |
| `PA-36` | `AU-F01`: quadratischer `plb:`-Rewrite im Textindex | Skalierung 1k/2k/4k/8k Dokumente, geschriebene Bytes je Dokument | quadratisch bestätigt ⇒ bleibt bis `V4` (`D-69`), Skalierungsgate bis dahin als bekannt rot führen |
| `PA-37` | `AU-F13`, `AU-H03`: `fsync`-Messwerte auf tmpfs | `findmnt -T` für Bench-Tempdir; `sys_bench` auf ext4 wiederholen | tmpfs ⇒ alle `sys_bench`-Durability-Werte ungültig, Tempdir fest auf validiertes Medium (`D-38`) |
| `PA-38` | `AU-T01`: Soft-Delete-Gate methodisch schwach | ABBA-Design, gleiche Instanz, ≥ 20 Läufe, Konfidenzintervall | Faktor > 1,5 im Intervall ⇒ Befund in `F3.4`; sonst Test ersetzen |
| `PA-39` | `AU-F14`: Recovery-Bench misst kein WAL-Replay | Bench mit Prozess-Kill statt `close()` | Replay-Zeit messbar ⇒ Gate nach `D-69` (Kaltstart) |
| `PA-40` | `Spez. P-03`, `AU-N06`, `AU-N07`: Graph-Mutation superlinear | Profil Kanten-Insert 60k→300k, Default-`rebuild_threshold` | Ursache benannt ⇒ `F3.7`; Graph bleibt bis dahin Default aus (`D-58`) |

---

## 3. Korrekturen an den Eingangsdokumenten (aufgefallen beim Gegenlesen)

| # | Widerspruch | Auflösung |
| --- | --- | --- |
| W-1 | Plan §6.2/§12.1 und Analyse 0.3: Löschsemantik „offen“ ↔ SPEC §5.2 ADR A/F „entschieden“ | D-01 (Option A) |
| W-2 | Plan „Compliance“ ↔ SPEC „Regulated“ gleichgesetzt | getrennte Achsen, D-01, E-36 |
| W-3 | SPEC §5.1 nennt Profil *Embedded* ↔ Code hat nur `Standard`, `Regulated` | D-16, E-35 |
| W-4 | Store-Spec: CRC32C/`crc32c` ↔ SPEC E-11 und Code: `crc32fast`/IEEE | D-09 |
| W-5 | SPEC §6.2 F3 nennt `lsm/engine.rs:398,463,479` ↔ Klon: `:403,468,484` | PA-09 |
| W-6 | Vector §5.3/§7 „Entscheidung nach Benchmark“ ↔ SPEC E-18 | D-12, D-15 |
| W-7 | Store K5: „kein neuer ADR“ ↔ Plan §12.1 „offen“ | Plan zurückgeschrieben |
| W-8 | SPEC E-16 und E-22 mit `[?]` | D-10, D-11 |
| W-9 | `DirSyncUnavailable` als Entscheidung geführt, im Code nicht vorhanden | D-10, Arbeitspaket V2 |
| W-10 | PA-21: Baseline `dek.rs` veraltet, Gate rot | PA-21, E-37 |
| W-11 | `SPEC` §6.9 Slot-Vergabe in Schritt 1 ↔ `D-70` `HNSW([0, covered)) ∪ Flat(tail)` & `D-69` unveränderliche Segmente | `D-79` (Slot-Vergabe + FCW erst in Schritt 2) |
| W-12 | Entwurf `pin()` Dekker-Race / `read.rs` ungelocktes `last_applied_seq` ↔ Snapshot-Treue | `D-79` (`visible.load` in `active.lock()`) |
| W-13 | Aufrufer-Leader-Abbruch nach `fsync` (`write.rs:1109`) ↔ Abbruchsicherheit | `D-80` (WAL-Writer-Aktor → Applier-Task) |
| W-14 | `SPEC` §6.3 „`MFW4` nicht implementiert“ & verschlüsseltes `MFW3` (per-Op) ↔ `wal/v4.rs` (`MFW4`) & Phase-V-Batch-Frame (`D-63`/`D-67`) | `D-81` (`MFW5` Klartext + AEAD-verkettet) |
| W-15 | `D-57` Windows Tier 1 (`sync_dir ⇒ Err`) ↔ `flusher.rs:108`/`durable.rs:167` Self-Poisoning | `D-84` (`Result<DirSyncStatus>`) |
| W-16 | Entwurf `VisTable` mit `arc-swap` ↔ `D-15` / `contextra-sync/API.md` | `D-79` (`OnceLock`-Page-Array, `NEVER`-Init) |
| W-17 | `E-52` entfernt `contextra-infer-onnx` und `contextra-db` ↔ verbliebene Verweise in `SPEC` §3.1/§4/§7.1/§8.2/§11 & `D-64`/`D-77` | `D-85` |
| W-18 | `D-65` offene Punkte `E1`/`E2`/`E3`/`P12`/`E7`/`G.3` ↔ `P5`/`R-7` (`deny.toml` 0 Advisory-Ausnahmen) | `D-85` (GUI nach 1.0, `E1`/`G.3` verworfen) |
| W-19 | `SPEC` §5.1 `chunk_ids` & automatische Migration im `open()` ↔ §6.9 `chunk_slots` & `E6`/`E7` | `D-81` (`chunk_slots`, explizites `contextra migrate`) |
| W-20 | Leeres Feature `encryption-at-rest` schaltet 8 Krypto-Tests ab; Python-Panic-Scanner Blindfleck ↔ `R-1`/`P5` | `D-85` (Feature entfernen + `-F`-Clippy-Gate) |
| W-21 | Nacktes `r:{slot}` & unqualifizierte `MFW5`-Ops kollidieren über Collections; Ring-1-Store mutiert Ring-3-Sichten ↔ `capabilities.toml` | `D-86` (`t:{tenant}:c:{col_id}:r:{slot_be32}`, Ring-0-Port `CommitApplier`) |
| W-22 | `compact()`-Slot-Renummerierung ohne Manifest-Remap & Leser-Generationen ↔ `DocumentManifest.chunk_slots` & `Snapshot` | `D-86` (`GenerationId` + zweiphasiges `CompactCutover`) |
| W-23 | Degradierte `pending`-Embeddings ohne Vektor ↔ unveränderliche Vektorsegmente & `Flat([covered, next_slot))` | `D-86` (`has_vector`-Bitmap + append-only Nachhol-Batch) |
| W-24 | `erase(..., Purged)` ohne WAL-Rotation/Segment-Neuschrieb & ohne `get()`-G1-Check ↔ `T-DEL-1` (`D-34`) | `D-86` (G1 auf allen Lesewegen, G3 inkl. WAL-Unlink & Segment-Rewrite) |
| W-25 | Crate-`PLAN.md`s (`store`, `crypto`, `mvcc`, `cli`, `mcp`, `gui`, `ports`, `types`) führten noch `MFW4`-Batch, `onnx`, `PA-24` offen, `E7` offen | Synchronisiert auf Rev. 10 (`D-79`…`D-87`) |
| W-26 | Auftrag Rev. 11 nennt Erratum `E-55` ↔ `E-55` belegt (mvcc → store), im Register nicht geführt | `E-56` für Rev. 11; `E-55` im Register nachgetragen |
| W-27 | `SPEC` §5.1 „Ein Ersetzen vergibt neue Slots“ ↔ `SPEC` §6.9 / `D-68` „inhaltsgleiche Chunks behalten ihren Slot“; Reuse-Schlüssel deckt `r:{slot}` nicht ab | `D-88` |
| W-28 | `D-81` `RecoveryPolicy::{Quarantine, Fail}` für den WAL-Tail ↔ bestehende SSTable-`RecoveryPolicy::{Quarantine, Fail, Adopt}` (`lsm/config.rs:71`) | `D-91` (`WalTailPolicy`) |
| W-29 | `SPEC` §1 P3 „Kein Verlust bestätigter Commits“ ↔ `D-81` (`Ambiguous`, `Buffered`) | `D-96` |
| W-30 | `D-66`-Gate „kein `u64::MAX` im Query-Pfad (Arch-Gate)“ in `tests/arch` nicht vorhanden ↔ `D-79` `NEVER = u64::MAX` | `D-94` |
| W-31 | `D-81` Nr. 5, `D-63`, Regel 3 (Migrationspflicht) ↔ Nutzerantwort „Re-Ingest reicht“; Regel 3 nur noch über Zitate wirksam (`AGENTS.md` entfernt) | `D-92` |
| W-32 | `SPEC` §6.9 „`apply_batch`-Fehler ⇒ Poison, Replay stellt Konsistenz her“ ↔ deterministisches Replay scheitert am selben Frame | `D-90` |
| W-33 | `SPEC` §6.5 `apply_batch(&DurableBatch) -> Result<()>` ohne Fehlerklasse ↔ Totalität | `D-90` |
| W-34 | `D-80` „Abbruch einer Aufrufer-Future bricht Schreiben nicht ab“ ↔ `flusher.rs:489` verwirft Batches mit lauter abgebrochenen Aufrufern | `D-89` Nr. 5 (zulässig nur vor Eintritt in den Schreibpuffer) |
| W-35 | `D-85` Nr. 3 als vollständiges „Nie still“-Gate gelesen ↔ `-F`-Gate erfasst keine verworfenen `Result`s | `D-93` |
| W-36 | `SPEC` §5.1 Idempotenz („gleicher `content_hash` + Fingerprint ⇒ No-op“) ↔ geänderte `acl_labels`/`source` gehen verloren | `D-88` Nr. 5 |
| W-37 | Vorlage Rev. 11: „`A-21` erledigt“ ↔ zwei Konstanten (`types/saos.rs:162`, `rank/fusion/types.rs:257`), per Gleichheitstest (`rank/fusion/types.rs:534`) gekoppelt; `D-76` verlangt **eine** | teilweise erledigt; Rest mit `rank` → `engine` in `V1` (`D-77`) |
| W-38 | Vorlage Rev. 11 zu N-7: drei Fundstellen ↔ vierte Fundstelle `builder_exec.rs:177` | `D-94` Befund |

---

## 4. Verbindlicher Umsetzungsplan

> **Rev. 13:** Reihenfolge und neue WP (`V3E`, `V3R`, `F0.6`, `F1.8`, `F1.9`) nach `D-115`; Schritte je Crate in `crates/*/PLAN.md`. Die Tabelle „Offene Punkte“ unten ist historisch; offene Messwerte stehen in SPEC §10.6.

Der verbindliche Plan ist [`docs/SPEC.md` §11](SPEC.md) (Phasen `V`, `F0`–`F4`; `D-47`, `D-76`). Die Pakete `R0.1`…`R4.1` aus Rev. 7 bleiben als Arbeitspakete innerhalb dieser Phasen erhalten.

**Offene Punkte mit Eigentümer (Rev. 11).**

| Punkt | Eigentümer | Fällig |
| --- | --- | --- |
| SPEC-Diff §1 anwenden (MSA v4.3) | erledigt 2026-12-08 | – |
| `capabilities.toml`: keine Änderung nötig (keine neue Kante, kein neues Crate) | – | – |
| `clippy.toml`: zwei `disallowed-methods`-Einträge (`D-93`) | Agent in `V0` | `V0` |
| Triage der 192 `D-93`-Fundstellen (Fix oder `#[expect]` mit Kategorie) | Agent in `V0`/`F1.1` | vor `V3` |
| `PA-25`…`PA-40` | Agent; `PA-26` auf dem Messhost des Nutzers | `PA-25` in `V0`, Rest vor `F4.1` |
| `T-REUSE-1`, `T-OUT-1`, `T-APPLY-1`, `T-QUAR-1`, `T-RMW-1` anlegen | Agent | `V0` |
| Quelldokumente der Pilot-Bestände aufbewahren (Neu-Einlesen statt Migration bis 1.0, `D-92`) | Nutzer/Pilotkunde | ab Pilot |
| Wert `compact_retired_ratio`, `compact_min_retired` | Messung `F3.4` | `F3.4` |
| Faktor `k` der Apply-Speicherschranke (`D-90`) | Messung `V3` | `V3` |
| Doppelte RRF-Konstante (`rank/fusion/types.rs:257` neben `types/saos.rs:162`) | Agent | `V1` (`rank` → `engine`) |
| SPEC-Diff Rev. 12 anwenden (MSA v4.4) | erledigt 2026-12-08 | – |
| `T-SCAN-1` als Rot-Test (`D-102`) | Agent | `V0` |
| Wert `erase_rewrite_window` (`D-99`) | Messung `F3.6` | `F3.6` |
| `tools/check_wording.py` mit Self-Test und Rot-Probe (`D-101`) | Agent | `F0.5` |
