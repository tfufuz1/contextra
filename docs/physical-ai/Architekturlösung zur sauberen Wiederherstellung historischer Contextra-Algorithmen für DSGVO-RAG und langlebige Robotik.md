# Architekturlösung zur sauberen Wiederherstellung historischer Contextra-Algorithmen für DSGVO-RAG und langlebige Robotik

Die sauberste Lösung, historische Robotik- und Kognitionsalgorithmen wiederherzustellen, ohne den gehärteten DSGVO-RAG-Kern zu beschädigen, ist kein `git revert` und kein pauschales Re-Importieren alter Crates, sondern ein striktes **Extract–Purify–Adapt–Gate-Verfahren (EPAG)** auf einem einzigen, unveränderten Speicherkern (`STORE_FORMAT = 8`, `MFW5`-WAL, `CSG2`-Segmente, `CommitApplier` und `ErasureKernel`). Beide Anwendungsfälle — lokales DSGVO-RAG im DACH-Mittelstand und autarkes Langzeitgedächtnis auf Robotern — teilen sich genau dieses transaktionale Fundament und verzweigen ausschließlich über **vier kanonische Erweiterungsnähte**, optionale Cargo-Features und fail-closed validierte Einsatzprofile (`DeploymentProfile`).

  

Die Bestandsaufnahme des aktuellen `HEAD` liefert dabei einen entscheidenden Befund: Ein wesentlicher Teil der als „verloren“ wahrgenommenen Robotik-Algorithmen existiert bereits im aktuellen Workspace und muss nicht erst aus der Git-Historie geborgen werden. Sowohl ACORN (`FilteredIndex`), `AdaptiveEfStateMachine` und SQ8 (`ScalarQuantizer`) in `contextra-vector` als auch Block-Max-WAND und `search_stoppable` in `contextra-text`, `BootClock` und `DeadlineTimer` in `contextra-ports` bzw. `contextra-sys`, `DecayFunction` in `contextra-types` sowie der vollständige CSR-Graph inklusive Forward-Push-PPR und `GraphErasure` (`contextra-graph`, 10.545 Zeilen) und der Hardlink-Cloner (`contextra-checkpoint`, 1.335 Zeilen) liegen im `HEAD` vor — teils aktiv verdrahtet, teils bewusst entkoppelt. Die tatsächlich entfernten Kernbausteine (Hyperkanten, Ed25519-`DeletionProof`, WAL-HMAC, Scope-DEK-`CryptoShred`, `mlock`, Konsolidierungs-/Maintenance-Schleifen, synaptische Kantenverstärkung, `ClmScratchpad`, PID, LinUCB, FC-TS und IPS) lassen sich gezielt aus dokumentierten Git-Anker-Commits extrahieren und gegen die heutigen Ring- und Löschinvarianten neu anbinden.

  

Vor jedem ersten Wiederherstellungs-Commit gilt jedoch eine zwingende Vorbedingung: Die offenen **Gate-A-Blocker für Release 1.0** gemäß `SPEC.md` (Stand `HEAD a0a5e3b4a`, 15.12.2026) müssen im Kern vollständig geschlossen und verifiziert sein — insbesondere der P0-Datenverlust bei nebenläufigem `upsert`/`erase` (`B-706`, für den im aktuellen Code-Snapshot bereits `DocLocks`-Streifen angelegt sind, der aber das 100-Runden-Gate bestehen muss), die Umstellung des produktiven SSTable-Lesepfads von `mmap` auf `pread` plus SIEVE-Block-Cache (`B-501`), die Entkopplung der Suche vom Tokio-Executor (`B-704`), der `ahash`-Determinismus-Lint (`B-44`), die vollständige Byte-Offset-Crash-Matrix in CI (`B-42`) sowie reale `r1-measure`-Messwerte (`B-43`). Werden komplexe Robotik- und Kognitionsmodule vor Schließung dieser Lücken reaktiviert, multiplizieren sich Datenverlust-, `SIGBUS`- und Nichtdeterminismus-Risiken über alle Schichten.

  

---

## Bestandsaufnahme: Warum ein naives Git-Restore scheitert — und was im HEAD bereits existiert

Ein direktes Zurückholen alter Crates wie `memfuse-db`, `contextra-db`, `contextra-cognition` oder ganzer Verzeichnisse aus `archiv/v0` würde vier zentrale Härtungen der DSGVO-RAG-Phase brechen. Erstens schrieben frühere Stände über ein Zwei-Phasen-Commit-Modell (`begin_transaction`, `TxId`, `Intent-Log`, kompensierende Aktionen und direkte `StorageEngine`-KV-Mutationen), während der aktuelle Kern ausschließlich über `LsmStorage::submit_commit(CommitRequest)` in einen einzigen atomaren `MFW5`-WAL-Frame schreibt und RAM-Sichten über `CommitApplier` sowie dichte `ChunkSlot(u32)` mit `VisTable` (`ins_seq`/`ret_seq`) synchronisiert. Zweitens verletzen ältere Module die heute in CI erzwungenen Engineering-Gates: das `-F`-Zero-Panic-Gate (`R-1`), die zehnstufige Lock-Rangordnung in `lock_order.rs` (`RANK_FLUSH_MUTEX = 100` bis `RANK_SNAPSHOT_REGISTRY = 970`, `R-5`), die feste Ring-Abhängigkeitsprüfung in `tests/arch` (`capabilities.toml`, `INV-LAYER-1/2`) sowie den festen Hash-Seed-Determinismus (`DetMap`/`DetSet`, `D-185`). Drittens unterlaufen ungesicherte historische Funktionen wie der Hardlink-Checkpoint-Restore oder abgeleitete Konsolidierungs-Zusammenfassungen ohne Provenienz-Löschkaskade die physische Löschgarantie (`Purged` + `verify-erased`), weil gelöschte personenbezogene Daten über Hardlinks oder verdichtete Knoten wiederbelebt oder zurückgelassen werden können. Viertens würde das unkontrollierte Anhängen neuer Methoden an `Contextra` das Architektur-Gate `I-FAS-2` verletzen, das die öffentliche Fassade in `crates/contextra/tests/api_surface.rs` auf höchstens 20 Methoden begrenzt.

  

Die Auswertung des aktuellen Funktionsinventars (4.631 Funktionen im `HEAD`, davon 1.859 `pub` und 27 `unsafe` ausschließlich in `contextra-simd`) zeigt, wie umfangreich das bereits vorhandene, teils lediglich entkoppelte Fundament im Repository ist.

  

Besonders aufschlussreich ist der Kopplungsbefund im aktuellen Workspace: In `contextra-ports` werden laut statischer Heuristik derzeit 52 von 108 öffentlichen Typen und Traits nach außen nicht konsumiert — darunter ausdrücklich `BootClock`, `DeadlineTimer`, `CheckpointCoordinator` und `BackupSource`, flankiert von weiteren vorbereiteten Port-Traits wie `GroundingValidator`, `ResponseGroundingValidator`, `DriftStatusProvider`, `Reranker` und `EgressPolicy`. In `contextra-store` sind 204 von 212 öffentlichen Elementen nach außen ungenutzt oder rein intern verdrahtet, darunter `BudgetLedger` und `CostBasedAdaptivePlanner`. Die Schnittstellen-Architektur für die Robotik-Rückkehr wurde beim DSGVO-Umbau also gezielt vorgehalten; es fehlen primär die saubere Verdrahtung und die selektive Portierung der eigentlichen Algorithmenkerne.

  

---

## Zielarchitektur: Ein gemeinsamer Kern, vier Nähte und zwei saubere Produktprofile

Damit Contextra zukünftig **DSGVO-RAG** und **langlebige Robotik** ohne Code-Duplikation und ohne gegenseitige Regressionen leistet, müssen beide Produktwelten als unterschiedliche Kompositionen desselben Ring-0-bis-Ring-3-Kerns modelliert werden. Die Trennlinie verläuft nicht zwischen „RAG-Code“ und „Robotik-Code“, sondern zwischen dem **verifizierten, deterministischen Speicherkern** (immer aktiv) und **zuschaltbaren Domänen- und Kognitionsschichten**, die über Cargo-Features, Einsatzprofile und die verbindlichen Freigabestufen G0–G5 gesteuert werden.

  

### Die vier kanonischen Erweiterungsnähte

Jeder wiederhergestellte Algorithmus muss exakt an diese vier Schnittstellen angepasst werden; alternative Seitenpfade am Speicherkern vorbei sind über `tests/arch` (`capabilities.toml`) auszuschließen.

  

1. **Persistenz-Naht (****`CommitApplier`** **+** **`_ctx.`****-Präfix,** **`STORE_FORMAT = 8`** **eingefroren):** `STORE_FORMAT = 8` bleibt über Release 1.0 und 1.1 unverändert. Alle wiederhergestellten Zustände — Graph-Entitäten und Hyperkanten unter `__graph:`, Konsolidierungs-Provenienz, `Observation`-Metadaten unter dem reservierten Präfix `_ctx.` (`_ctx.mono_ns`, `_ctx.wall_ms`, `_ctx.record_kind`), `RetentionPin` sowie versionierte Bandit- und Drift-Zustände — laufen ausschließlich als `StagedOp::KvPut`/`KvDelete` bzw. `PutChunk` durch `LsmStorage::submit_commit`. Der `EngineApplier` (`CommitApplier::apply_batch`, `freeze_delta`, `restore`) übernimmt bestätigte `DurableBatch`-Ereignisse synchron in Text, Vektor, `TimeIndex` und — sofern aktiviert — in `CsrGraph`. Damit bleiben Crash-Atomarität (`INV-RECOVER-1`) und `MFW5`-Single-WAL-Durability ohne 2PC-Komplexität gewahrt.
    
2. **Lese- und Frist-Naht (****`QueryScope`** **+** **`SearchBudget`** **+** **`SearchLimiter`****):** Kein wiederhergestelltes Such-, Graph- oder Kalibrierungsmodul darf direkt auf den Store zugreifen. Jeder Lesezugriff empfängt genau einen `QueryScope`, der einen einheitlichen `CommitSeq` pinnt (`INV-SEARCH-1`), die `allowed: RoaringBitmap` inklusive `ErasureGate` (G1-Sperre), ACL-`Principal` und Taint-Ausschluss erzwingt und eine monotone Frist (`SearchBudget`, `DeadlineTimer`) mitführt. Kooperative Abbruchprüfungen (`should_stop: &dyn Fn() -> bool` alle 256 Kandidaten — in `contextra-text::search_stoppable` bereits vorhanden) werden symmetrisch in `contextra-vector` (HNSW/ACORN) und `contextra-graph` (BFS/PPR) eingebaut.
    
3. **Lösch- und Nachweis-Naht (****`ErasureLayer`** **+** **`LayerScanner`** **+ Provenienz-Kaskade):** Kein zustandsbehaftetes Modul aus der Historie darf produktiv freigeschaltet werden, bevor es `ErasureLayer` und `LayerScanner` (`contextra-ports`) implementiert und die Konformitätssuite `c1_idempotence` bis `c7_gate_respect` in `contextra-testkit` besteht. Jedes abgeleitete Artefakt (Graphkante, Hyperkante, Konsolidierungs-Zusammenfassung) trägt zwingend seine Quellen-ID (`source_doc_id` / `origin_source_id`), damit `erase` und `erase_source` lokal und ohne Vollscan kaskadieren können.
    
4. **Fassaden- und Profil-Naht (****`I-FAS-2`****-Sub-Handles +** **`DeploymentProfile`****):** Um die 20-Methoden-Grenze auf `Contextra` dauerhaft einzuhalten, werden Domänen-APIs über schlanke, geborgte Sub-Handles gebündelt: `db.observations()` (`ObservationHandle<'_>`, bereits in `D-199` festgelegt) sowie feature-gegatet `db.graph()`, `db.maintenance()` und `db.compliance()`. Die Profil-Validierung in `ContextraBuilder::build()` prüft alle Kombinationen fail-closed (`INV-CFG-1`): `Regulated` erzwingt `KeyProvider`, `DurabilityMode::Synced`, `SameDevicePolicy::Reject`, `use_mmap = false`, `deletion-proof` und `crypto-shred`.
    

### Auflösung der sechs strukturellen Zielkonflikte zwischen DSGVO-RAG und Robotik

Die Koexistenz beider Domänen erfordert explizite Architekturverträge an genau jenen sechs Stellen, an denen DSGVO-Compliance und langlebige Robotik gegensätzliche Anforderungen stellen.

  

|**Zielkonflikt**|**Gefahr bei naiver Kombination**|**Saubere Dual-Purpose-Lösung**|
|---|---|---|
|**1. Checkpoints vs. Art. 17 DSGVO**|Hardlink-Klone (`contextra-checkpoint`) halten gelöschte SSTable-Inodes physisch am Leben und können gelöschte personenbezogene Daten beim Restore wiederbeleben.|`contextra-checkpoint` bleibt hinter Feature `checkpoint` (Default aus). Aktivierung erst nach Implementierung der **Tombstone-Manifest-Restore-Sperre** (`E-9`) und eines `WitnessLayer::Checkpoints`-Scanners. In `Regulated` sind unbereinigte Hardlinks im `data_dir` ausgeschlossen.|
|**2. Konsolidierung & Graph vs. Art. 17 DSGVO**|Verdichtete semantische Knoten (Stufe 1/2) und Graphkanten enthalten abgeleitete Personendaten, die nach `erase` der Quellepisode verbleiben.|Harte Provenienzpflicht (`source_doc_id`) an jeder Kante, Hyperkante und Zusammenfassung. `erase` löst eine lokale Graph-Kaskade (`GraphErasure::erase_ops`, bis 1.000 Hyperkanten synchron, Rest über persistente Queue) sowie Neubewertung bzw. Löschung betroffener Zusammenfassungen aus. Auto-Extraktion ist im Profil `Regulated` standardmäßig aus (`E-5`).|
|**3. Wanduhr (Audit/TTL) vs. Offline-BootClock (Robotik)**|Jetson-Hardware verliert ohne RTC-Stützbatterie beim Kaltstart die Systemzeit; wanduhrbasierte Indizes und Decay brechen bei NTP-Sprüngen.|Ordnung, `TimeIndex` und Vergessen nutzen ausschließlich `CommitSeq` bzw. `CLOCK_BOOTTIME` + `boot_id` (`INV-ROB-5`, `D-188`). Optionale Weltzeit (`_ctx.wall_ms`) wird über eine `boot_id -> wall_offset`-Korrekturtabelle rückwirkend für DSGVO-Aufbewahrungsfristen (30-Tage-TTL) und Audits aufgelöst.|
|**4. Office-Ingest & Fachwortschatz vs. Edge-Footprint**|PDF-/DOCX-/E-Mail-Parser und `legal`/`medical`-Wörterbücher blähen Robotik-Binaries und RAM unnötig auf.|Optionale Cargo-Features `ingest-office` (`contextra-ingest`) und `domain-vocabs` (`contextra-text`) nach `D-195`: im DSGVO-RAG-CLI/MCP standardmäßig an, im Robotik-Edge-Build per `--no-default-features` abwählbar.|
|**5. Cloud-Egress-DLP vs. Offline-Garantie (****`INV-EGRESS-1`****)**|Das frühere `contextra-privacy` (DLP/Surrogate Vault für externe LLMs) kollidiert mit dem strikten Offline-Versprechen für Roboter.|Striktes Egress-Verbot (`EndpointPolicy::loopback_only`) im gesamten Kern und Robotikprofil. Falls B2B-Kunden später Cloud-LLM-Sanitisierung verlangen, entsteht dafür ein eigenständiges Ring-4-Gateway-Crate (`contextra-egress-guard`), das im Robotikprofil nie gelinkt wird.|
|**6. Adaptive Algorithmen vs. Determinismus & Sicherheit**|Online-Bandits, PID-Regler und Replicator-Gewichte können oszillieren, nicht-deterministisch driften oder L1-Latenzen sprengen.|Vollständige Isolation in Ring-3-Crate `contextra-adapt` (Feature-Flag, Default aus, ≤ 2 % CPU-Budget), verpflichtender **Schattenmodus** (`INV-ROB-8`), harte Parameter-Klemmen, Anti-Windup (`INV-PID-1`), deterministische `Rng`/`Clock`-Injektion und automatischer Rückfall auf feste Baselines.|

---

## Vollständige Triage- und Git-Archäologie-Matrix: Was wie und woher wiederhergestellt wird

Die systematische Gegenüberstellung des aktuellen `HEAD` mit der historischen Verlust- und Verlaufsdokumentation teilt sämtliche Funktionen in vier präzise Handlungskategorien.

  

### Kategorie A: Im HEAD vorhanden — nur verdrahten, optimieren oder härten

Für diese Bausteine ist **keine Git-Archäologie nötig**; sie liegen kompiliert im aktuellen Workspace und benötigen lediglich die Integration an die vier Nähte oder gezielte Optimierungen.

  

|**Komponente / Algorithmus**|**Aktueller Ort im HEAD**|**IST-Status & verbleibender Integrationsschritt**|
|---|---|---|
|**ACORN (gefilterte Vektorsuche)**|`crates/contextra-vector/src/acorn/` & `hnsw/acorn_filtered.rs`|`FilteredIndex for HnswIndex` und `compute_gamma_edge_budget` existieren. Anbindung in `contextra-engine::search::signals::run_vector_signal` bei gesetztem `FilterExpr`/Scope plus `should_stop`-Abbruch und 1-%-Selektivitäts-Gate.|
|**Adaptives** **`ef`** **(****`AdaptiveEfStateMachine`****)**|`crates/contextra-vector/src/hnsw/adaptive_ef.rs`|Deterministische Zustandsmaschine mit `AdaptiveEfPolicy` und Konvergenzfenster existiert. Hinter Feature `adaptive-ef` (Default aus) schalten und im Schattenmodus gegen festes `ef = 64` messen (Gate G3).|
|**SQ8-Quantisierung & Bias-Kalibrierung**|`crates/contextra-vector/src/quantize/mod.rs` & `hnsw/sq8_bias.rs`|Vollständig implementiert. Optimierung nötig: `FlatIndex` von Dual-RAM (`raw` + `codes`) auf SQ8-resident + `pread`-Rescoring umstellen und ARM64-NEON-`u8`-Kerne in `contextra-simd` ergänzen.|
|**BM25, BM25F, Block-Max-WAND & Stoppable Search**|`crates/contextra-text/src/` (`bm25`, `wand`, `morphology`, `search_stoppable`)|Produktionsreif vorhanden. `search_stoppable` mit `SearchBudget`/`DeadlineTimer` verdrahten; `legal`/`medical`-Wortschätze hinter Feature `domain-vocabs` auslagern (`D-195`).|
|**CSR-Graph, Forward-Push PPR &** **`GraphErasure`**|`crates/contextra-graph/src/` (10.545 LOC, 245 Fn, 0 Nutzer)|`CsrGraph`, bitemporales `traverse_scoped`, kostenbasiertes PPR (`estimate_ppr_cost`, `forward_push.rs`), `GraphBatch::encode` (`GraphKvOp`) und `GraphErasure` (`ErasureLayer` + `LayerScanner`) sind bereits vorhanden. **Offen:** `ahash` auf `DetMap` umstellen (`B-44`), `load_from_storage` auf `CommitApplier`/Startup-Scan migrieren und hinter Feature `graph` in `contextra-engine` verdrahten.|
|**Hardlink-Checkpoints (Basis)**|`crates/contextra-checkpoint/src/` (1.335 LOC, 46 Fn, 0 Nutzer)|`DefaultHardlinkCloner`, `CheckpointManifest` (BLAKE3) und `CheckpointMeta` existieren. **Nicht aktivieren**, bevor Tombstone-Restore-Sperre (`E-9`), RAII-`CheckpointGuard` und `WitnessLayer::Checkpoints`-Scanner ergänzt sind.|
|**Roboterzeit, Fristen, Decay & Budget-Ports**|`contextra-sys/src/boot`, `contextra-ports` (`BootClock`, `DeadlineTimer`), `contextra-types` (`DecayFunction`, `MemoryImportance`, `DetMap`), `contextra-store` (`BudgetLedger`, `SieveCacheBackend`)|Fundament liegt bereit. Benötigt konkrete Verdrahtung (`LinuxBootClock`, `TokioDeadlineTimer`, `TimeIndex`-Slot-Remap bei Cutover, `SstableReader::BlockSource` auf `pread` + SIEVE statt `mmap`-Default für `B-501`).|

### Kategorie B: Direkt aus verifizierten Git-Ankern portieren (EPAG-Protokoll)

Für diese entfernten Funktionen liegen im historischen Verlauf konkrete, verifizierte Referenz-Commits und Branches vor. Sie werden nicht als vollständige Altdateien übernommen, sondern nach dem EPAG-Schema extrahiert, bereinigt und an die vier Nähte angepasst.

  

|**Funktionsgruppe**|**Verifizierte Git-Anker (Commit, Datum, Branch & Quelle)**|**Ziel-Crate / Ring**|**Zwingende Anpassung an `HEAD` (`STORE_FORMAT = 8`)**|
|---|---|---|---|
|**Hyperkanten & n-äre Relationen** (`persist_hyperedge`, `relate_n_ary`, `hyperedges_for_doc`, `tombstone_hyperedge`)|`ba8a1832b` (2026-10-26, `origin/v1-workspace-cleanup-archive-10773139272698760045`): `archiv/v0/crates/contextra-graph/src/csr/graph_write.rs` & `inner.rs`|`contextra-graph` (Ring 0, Feature `graph-hyperedges`)|Kodierung über `GraphBatch::encode` → `GraphKvOp` statt direktem `StorageEngine`-Write; Obergrenze `MAX_HYPEREDGE_PARTICIPANTS = 64`; Anbindung an `GraphErasure` (lokale Kaskade bis 1.000 synchron, `P-24`).|
|**Ed25519-****`DeletionProof`** **v3/v4, kanonisches TLV & Revocation-Log**|`ea157f1cb` (2026-10-23, `origin/v1`): `deletion_proof/verify.rs`, `revocation_log_fsync_test.rs`; `a11f9e579` (2026-10-14): `deletion_proof/canon.rs`; `5b213a3b8` (2026-10-12): `proof_v4_independent_verifier.rs`|`contextra-crypto` (Ring 0, Feature `deletion-proof`)|Erstellung streng **nach** `EraseStage::Purged` (`INV-DELETE-1`), Bindung an `LayerWitness`-Digests aus `StoreErasureKernel` und CLI `contextra verify-proof`; kein Klartext im Payload.|
|**WAL-HMAC-Kette & Vollständigkeitsprüfung** (`wal_mac`, `wp32_spec_tests`)|`b44620591` (2026-11-03, `origin/jules-cleanup-remnants-2826559434697495001`): `chain.rs`; `be04a41a5` (2026-10-19): `wal_crypto.rs`; `e86159566` (2026-11-04): `wp32_spec_tests.rs`|`contextra-crypto` + `contextra-store` (Feature `wal-hmac`)|Integration in bestehende `MFW5`-`prev_tag`-Verkettung ohne Formatbruch (`STORE_FORMAT = 8`), Pflicht im Profil `Regulated`.|
|**Scope-DEK** **`CryptoShred`** **&** **`mlock`****-Vault**|`5eb77c97d` (2026-10-18, `origin/feat/e2-sstable-scope-keys-2323834053092267621`): SSTable v5 Scope-DEK (ADR-N27); `4e4d6e915` (2026-10-13): `contextra-sys/src/vault.rs` (`LockedRegions::is_strict`)|`contextra-sys` (Ring 0) + `contextra-store` (Feature `crypto-shred`)|`mlock` strikt in Unsafe-Insel `contextra-sys` halten (`INV-UNSAFE-1`); Segment-DEK-Wrapping im Manifest über den einzelnen Store-DEK (kein Multi-Key-Umschlag in `keys.hdr`, `STORE_FORMAT = 8` bleibt stabil), Pflicht für `Base`/`Regulated` mit Löschnachweis (`INV-KV-DELETE-1`).|
|**Lebenszyklus-Maintenance, Decay & Konsolidierungs-Schleife** (`MaintenanceScheduler`, `reap_by_thermostat`, `sleep_cycle`)|`ce6505785` (2026-10-06): `contextra-cognition/src/maintenance_scheduler.rs`; `fed037d62` (2026-10-19, `origin/jules/dibud-feature-rank-*`): `contextra-engine/src/collection/maintenance.rs`; `6d35858ff` & `30eec4fb5` (2026-09-08): `memfuse-db` (`reap_by_thermostat`, `sleep_cycle.rs`)|`contextra-engine` (Ring 3, Features `decay`, `consolidation`)|Biologische Metaphern vollständig durch Engineering-Begriffe ersetzen (wie in `6d35858ff` begonnen). Strikte Bindung an `CommitSeq`/`BootClock` (nie Wanduhr), Achtung von `RetentionPin`/`pinned` (`INV-ROB-7`), Unterbrechbarkeit bei `PressureLevel::Elevated/Critical` und Akku < 15 %.|
|**Kantenverstärkung & Widerspruchsregister** (`synaptic.rs`, `immune.rs`)|`278ca40ca` & `7bc666616` (2026-09-07): `memfuse-graph/src/synaptic.rs` (`apply_hebbian_update`, `apply_pheromone_update`, `apply_homeostatic_scaling`, `synaptic_score`); `a8f95726a` (2026-09-07): `memfuse-graph/src/immune.rs` (`ImmunMemory`)|`contextra-graph` (Feature `edge-reinforcement`) + `contextra-engine`|`ImmunMemory` als deterministische `CONTRADICTS`-Regel nach Soll-Spezifikation §7.11/§8.5 neu fassen: Widersprüche löschen nie, `Perceived` überschreibt nie `Verified`/`HumanProvided` (`INV-ROB-4`). Harte `[0, 1]`-Klemmen und Reflexionsebenen-Taktung.|
|**PID-Regler, LinUCB, FC-TS & IPS Off-Policy**|`ce6505785` (Adaptivitäts-Cluster für `PidLatencyController::scale_pool_size`); `1652ee33e` (2026-10-04): `contextra-router/src/router/dispatch_core.rs`; `a6021318e` (2026-10-17, `origin/fix/linucb-cholesky-rebuild-anti-windup-*`); `ba8a1832b` (`archiv/v0/crates/contextra-adapt/tests/fc_ts_off_policy_positivity.rs`); `6ad439d27` (`replay.rs`)|Neues Crate `contextra-adapt` (Ring 3, Features `adapt-pid`, `adapt-bandit`, `adapt-drift`)|`capabilities.toml` und `RING_TABLE` in `tests/arch` im selben Commit erweitern. Anti-Windup (`INV-PID-1`), Cholesky-/Symmetrie-Wächter, deterministischer `Rng`, verpflichtender Schattenmodus (`INV-ROB-8`), Replay-Harness in `contextra-bench`.|
|**`ClmScratchpad`** **& interne Missionsschleife** (`StateGraph`, `session_dag`)|`4efb4ced3` (2026-10-06): `contextra-agent/src/clm_scratchpad.rs`; `33c14ae49` (2026-10-18): `contextra-agent/src/graph.rs`; `ba8a1832b`: `archiv/v0/crates/contextra-graph/src/session_dag.rs`|`contextra-engine` (Feature `scratchpad`, Release 1.1)|Strikte Beschränkung auf **gedächtnisinterne** Aufgaben (Konsolidierung, Re-Embedding, Export) und flüchtiges RAM-Scratchpad mit `ZeroizeOnDrop`. Keine externen Aktor-Tools (`INV-ROB-1`), kein freies LLM-Selbst-Reset.|

### Kategorie C: Dokumentierte Algorithmen mit gezielter Branch-Archäologie vor Portierung

Mehrere fortgeschrittene Algorithmen sind in der fachlichen Domänen- und Soll-Dokumentation spezifiziert, ließen sich in den vorliegenden Auszügen der Verlust- und Historientabellen jedoch nicht einzelnen Commit-Hashes auf Dateiebene zuordnen. Dabei handelt es sich um fünf abgrenzbare Blöcke: Kalibrierung, Abstention und Budget-Fusion aus `contextra-rank` (Platt Scaling, Isotonische Regression/PAVA, Split-Conformal-Prediction, Abstention mit `τ_abstain = 0,35`, DiBuD, mRRF); Konsolidierungs-Wächter und LeanRAG Stage 3 aus `contextra-cognition` (Transitivity Veto, `GroundingValidator`, Diagonal-GMM, Typ-Denoising, Alpha-Knoten); erweiterte Graph- und Extraktionsverfahren (PathRAG, Leiden-Communities, Perkolation, APPRH, regelbasierte und OpenIE-Extraktion); zusätzliche adaptive Wächter (Lyapunov, Catoni-M-Schätzer mit CUSUM, RIE-Greedy, Replicator-Gewichte) sowie die für Release 1.2 geplanten Vektor-Indizes DiskANN (Vamana) und RaBitQ.

  

Da die drei maßgeblichen Sammel-Branches bereits identifiziert sind — `origin/v1-workspace-cleanup-archive-10773139272698760045` (`ba8a1832b`, enthält `archiv/v0/crates/*`), `origin/jules/dibud-feature-rank-2186026348575231517` (`33c14ae49`/`fed037d62`) und `origin/feat/contextra-algorithm-sota-analysis-16075250885128797140` (`30eec4fb5`/`6d35858ff`) — sollte vor jeder Neuentwicklung ein standardisierter 15-Minuten-Archäologie-Check je Modul laufen.

  

|**Schritt**|**Ziel**|**Deterministischer Git-Prüfbefehl**|
|---|---|---|
|**1. Archiv-Inventur**|Vollständigen Crate-Bestand im `v0`-Archiv-Commit prüfen|`git ls-tree -r --name-only ba8a1832b -- archiv/v0/crates/`|
|**2. Lösch-Historie**|Letzten nicht-gelöschten Stand verschwundener Module über alle Refs ermitteln|`git log --all --diff-filter=D --summary -- "crates/contextra-rank/**" "crates/contextra-cognition/**" "crates/contextra-adapt/**" "crates/contextra-vector/src/*diskann*" "crates/contextra-vector/src/*rabitq*"`|
|**3. Quarantäne-Entnahme**|Einzeldatei schreibgeschützt zur EPAG-Prüfung extrahieren (nie direkt nach `crates/`)|`git show <COMMIT>:<PFAD> > /tmp/epag_extract.rs`|

Als Entscheidungsregel zwischen **Portieren** und **Clean-Room-Neuschrieb** gilt: Ein gefundenes Alt-Modul wird nur portiert, wenn seine mathematische Kernlogik unter 500 Zeilen isolierbar ist und eigene Property- oder Referenztests mitbringt (typisch für Platt/PAVA, Conformal, DiBuD, Transitivity Veto, Catoni, Lyapunov oder RaBitQ). Ist der Altcode tief mit `StorageEngine`, globalem Zustand, `tokio` in Ring 0 oder `serde_json::Value`-Unwraps verwoben, liefert ein sauberer Neuaufbau gegen die heutigen Ring-0- und Ring-3-Traits die stabilere und wartungsärmere Lösung.

  

### Kategorie D: Bewusst nicht in den Kern wiederherstellen

Eine tragfähige Dual-Purpose-Architektur erfordert ebenso Konsequenz beim Weglassen überholter oder strukturell inkompatibler Altlasten.

  

|**Historische Komponente**|**Grund gegen Wiederherstellung im Kern**|**Aktueller Ersatz / sauberer Sonderpfad**|
|---|---|---|
|**Legacy-2PC-Koordinator** (`memfuse-db` / `contextra-db`: `intent`, `compensating_actions`, `begin_transaction`)|Hohe Fehleranfälligkeit bei Teil-Commits und vollständige Redundanz zur heutigen Architektur.|Atomarer Single-WAL-Pfad über `LsmStorage::submit_commit` (`MFW5`) und `CommitApplier`.|
|**Alternative Storage-Backends** (`contextra-store-redb` `3f7a014f3`, `sled`)|Doppelte Wartungslast ohne eigene `verify-erased`-, `ENOSPC`-Reserve- und Crash-Matrix-Garantien.|Gehärteter `contextra-store` (`STORE_FORMAT = 8`).|
|**Experimentelle Prototypen** (`TEST/hebel_1_chimera_storage_turbo` `d65288476`)|Überholte Nebenpfad-Prototypen für Budgeting und SIMD.|`BudgetLedger` in `contextra-store` und laufzeit-dispatchtes `contextra-simd`.|
|**Cloud-Egress-DLP** (`contextra-privacy`: Surrogate Vault, k-NN Egress Guard) im Kern|Struktureller Verstoß gegen `INV-EGRESS-1` im Robotikprofil.|Ausschließlich als eigenständiges, optionales Ring-4-Gateway-Crate (`contextra-egress-guard`) außerhalb des Robotik-Dependency-Graphen.|
|**In-Process-Modellinferenz** (`contextra-infer-candle`, `contextra-infer-onnx`) im Default-Kern|Vergrößert Binary, Supply-Chain-Risiko (`cargo deny`) und RAM-Profil.|Entkopplung über `EmbeddingProvider`-/`Reranker`-Ports (Loopback/Unix-Socket via `contextra-infer-http` oder optionales separates Ring-2-Adapter-Crate ab 1.2).|

---

## Speicherbudget-Realitätscheck: Platz für Robotik-Erweiterungen unter 512 MiB Edge-RAM

Die Wiederherstellung von Graph-, Zeitindex-, Beobachtungs-Queue- und Kognitionsmodulen darf das harte Edge-Speicherbudget (`max_ram_mb = 512 MiB` für 100.000 Chunks × 384 Dimensionen, relevant für Unified-Memory-Systeme wie NVIDIA Jetson Orin) nicht überschreiten. Die vorliegende Bottom-up-Kalkulation anhand der aktuellen `contextra-vector`-Datenstrukturen identifiziert im `HEAD` sowohl den größten Speicherfresser als auch den wirksamsten Optimierungshebel.

  

Im aktuellen `HEAD` hält `FlatIndex::Page` sowohl die komprimierten SQ8-Codes (`codes: Vec<u8>`, 36,62 MiB) als auch die vollständigen Rohvektoren (`raw: Vec<f32>`, 146,48 MiB) parallel im Arbeitsspeicher. Zusammen mit dem geschätzten Basisbedarf für Textindex, Block-Cache und Store (~129,90 MiB) ergibt sich bei 100.000 × 384 Dimensionen ein rechnerischer RSS von rund **313 MiB**; bei 1.536-dimensionalen Embeddings würden allein die Rohvektoren rund 586 MiB beanspruchen und die 512-MiB-Grenze sprengen. Durch die Umstellung von `FlatIndex` auf einen **SQ8-residenten Pfad mit** **`pread`****-Rescoring** der Top-Kandidaten von Disk entfällt der 146,48-MiB-Rohvektorblock im RAM, sodass der Basis-RSS auf rund **166,5 MiB** sinkt.

  

Addiert man darauf die wiederhergestellten Robotik-Kernstrukturen, ergibt sich folgende transparente Bilanz (analytische Kalkulation auf Code-Struktur-Basis vor realer R1-/R2-Messung): Ausgehend von `166,52 MiB` für die SQ8-residente Basis-Engine beanspruchen die `try_observe`-Warteschlange über `BudgetLedger` höchstens `8,00 MiB` (Startwert `D-187`), der `TimeIndex` bei 100.000 Beobachtungen × 24 Byte exakt `2,29 MiB` (`100.000 × 24 / 1.048.576`) sowie `CsrGraph` bei 1 Million Kanten (`≈ 16,00 MiB` laut Spezifikationsabschätzung ~16 B/Kante) zuzüglich 100.000 Entitäten × ~24 Byte (`2,29 MiB`) rund `18,29 MiB`. In Summe liegen die Kern-Engine und alle drei Robotik-Erweiterungen bei rund **195,1 MiB** — damit verbleiben **über 315 MiB** Spielraum bis zur harten 512-MiB-Grenze.

  

Flankierend zu dieser Speicherbereinigung sollte auf ARM64-Robotik-Hardware (`aarch64`, z. B. Jetson Orin NX) ein konkreter Performance-Engpass in `contextra-simd` behoben werden: Während `dot_product_u8`, `euclidean_distance_sq_u8` und `cosine_similarity_parts_u8` auf `x86_64` bereits über AVX-512 VNNI/BW und AVX2 laufen, fallen sie auf ARM64 noch auf skalare Schleifen zurück. Die Ergänzung von ARM-NEON-`u8`-Kernen inklusive kreuzvalidierter Skalar-Referenztests in `contextra-simd` ist entscheidend, damit der SQ8-residente Pfad auf Robotern sowohl beim RAM als auch bei der L2-Suchlatenz überzeugt.

  

---

## Das EPAG-Wiederherstellungsprotokoll und phasenweiser Umsetzungsplan

Um Architektur-Drift während der Wiederherstellung systematisch auszuschließen, durchläuft **jede** portierte oder reaktivierte Komponente verpflichtend das vierstufige EPAG-Protokoll als Pull-Request-Checkliste:

  

1. **Extract (Isolierte Entnahme):** Die reine Algorithmus-Logik wird aus dem Referenz-Commit in einen Quarantäne-Bereich gezogen — ohne alte `StorageEngine`-Aufrufe, ohne `tokio`-Abhängigkeit in Ring 0, ohne `SystemTime::now()` und ohne biologische Alt-Benennungen.
    
2. **Purify (Härtung auf aktuelles Qualitätsniveau):** Durchsetzung von `#![forbid(unsafe_code)]` (außer `contextra-sys`, `contextra-simd` und künftig `contextra-ffi`), Umstellung aller Hash-Maps auf `DetMap`/`DetSet` oder `BTreeMap` (`D-185`), Beseitigung aller Panics für das `-F`-Clippy-Gate (`R-1`), Injektion von `Clock`/`BootClock`/`Rng`, Eingabevalidierung gegen `NaN`/`±∞` und Einhaltung der `lock_order.rs`-Rangfolge (`R-5`).
    
3. **Adapt (Anbindung ausschließlich über die vier Nähte):** Persistenz nur über `CommitRequest`/`CommitApplier` (`STORE_FORMAT = 8`), Lesen nur über `QueryScope` inklusive `should_stop`-Fristprüfung, Löschen über `ErasureLayer` + `LayerScanner` (mit bestandener `contextra-testkit`-Suite `c1`–`c7`), und Veröffentlichung an der Fassade über Sub-Handles (`I-FAS-2`) samt `capabilities.toml`-Update im selben Commit.
    
4. **Gate (Stufenweise Freigabe G0 bis G5):** Jede Funktion startet hinter einem Cargo-Feature mit Default `aus` (G1), beweist Korrektheit über Unit-, Property-, Differenz- und Crash-Tests (G2), läuft anschließend bei adaptiven oder kognitiven Verfahren im **Schattenmodus** (`INV-ROB-8`) mit gepaarter Messung gegen die einfachere Baseline auf realem Korpus oder Replay (G3) sowie mindestens 14 Tagen Feld- bzw. Replay-Betrieb ohne Regression (G4), bevor sie im Zielprofil Standard wird (G5).
    

### Phasenweiser Umsetzungsplan (Release 1.0 bis 1.2)

Der folgende Fahrplan verbindet die verbindlichen Freigabe-Gates A und B aus `SPEC.md` v7.3 mit dem vollständigen Robotik-Ausbauplan der Soll-Spezifikation v9 und der Markteintrittssequenz.

  

|**Phase & Release**|**Inhalt (DSGVO-RAG & Robotik vereint)**|**Konkrete Quellen / Anker**|**Hartes Ausstiegskriterium**|
|---|---|---|---|
|**Phase 0: Gate A — Verified Core** _(Release 1.0)_|Schließung und Nachweis aller Kern-Blocker: `B-706` (`upsert`/`erase`-Race), `B-501` (`pread` + SIEVE statt `mmap`-Default in `SstableReader`), `B-704` (Tokio-Executor-Entkopplung), `B-44` (`ahash`-Lint), `B-42` (Byte-Offset-Crash-Matrix in CI), `B-43` (`r1-measure`-Baseline). Feature-Schnitt `ingest-office` und `domain-vocabs` (`D-195`).|Aktueller `HEAD` (`SPEC.md` §8.8 Gate A)|Alle 9 Gate-A-Kriterien grün; 0 verlorene/halbe Commits; 0 Datenverluste in 100 Runden `upsert`/`erase`; reale R1-Baseline protokolliert.|
|**Phase 1: Dual-Purpose-Brücke & Compliance-Krypto** _(Release 1.0.x / 1.1)_|**A) Robotik Gate B:** `search_within`/`recall_within` (L1 ≤ 20 ms / L2 ≤ 500 ms, `should_stop` in Text & Vektor), `try_observe` (P0–P3, 8 MiB `BudgetLedger`), `LinuxBootClock` + `TimeIndex` (`remap` bei Cutover), `erase_source` (Lock-Reihenfolge `0..256`), `RetentionPin`, `prepare_shutdown`, `DeploymentProfile`-Matrix, `contextra-ffi` (C-ABI). **B) Krypto-Wiederherstellung (stärkt beide Welten):** Ed25519 `DeletionProof v3/v4` + `verify-proof`, WAL-HMAC, Scope-DEK `CryptoShred`, `mlock`. **C) Edge-Optimierung:** SQ8-residentes `pread`-Rescoring + ARM64-NEON-`u8`-Kerne.|`HEAD`-Ports + Git-Anker `ea157f1cb`, `a11f9e579`, `5b213a3b8`, `b44620591`, `e86159566`, `5eb77c97d`, `4e4d6e915`|Alle 7 Gate-B-Kriterien grün (`p99` Fristüberschreitung ≤ 5 ms, `try_observe` `p99,9` ≤ 100 µs, C-ABI unter ASan/LSan fehlerfrei); `DeletionProof` extern prüfbar; Ziel-RSS deutlich unter 512 MiB (rechnerisch ~195 MiB bei 100k × 384d, real auf R1/R2 zu messen).|
|**Phase 2: Wissensgraph, Kalibrierung & deterministische Kognition** _(Release 1.1)_|**A) Graph:** `contextra-graph` an `EngineApplier` & `StoreErasureKernel` verdrahten, Hyperkanten portieren, regelbasierter Extraktor (in `Regulated` aus). **B) Retrieval-Qualität:** ACORN in `search::signals` aktivieren; Kalibrierung (Platt/PAVA/Conformal) + Abstention + optional `DiBuD` (G3-Gate). **C) Deterministische Kognition:** Habituation, fester & adaptiver Decay, Konsolidierung Stufe 1 + Transitivity Veto + Grounding Validator (mit Quellen-Löschkaskade), flüchtiges `ClmScratchpad`. **D) Checkpoints:** `contextra-checkpoint` erst nach Tombstone-Restore-Gate (`E-9`) freigeben.|`HEAD` (`contextra-graph`, `acorn`, `checkpoint`) + Git-Anker `ba8a1832b`, `ce6505785`, `fed037d62`, `30eec4fb5`, `4efb4ced3`, `33c14ae49` + Archäologie-Check `contextra-rank`/`cognition`|Graph-Gate (Δ nDCG@10 ≥ +0,02 auf Mehr-Entitäten-Fragen), Kalibrierungs-Gate (ECE ≤ 0,05, Abstention AUROC ≥ 0,80, Falschablehnung ≤ 5 %), Konsolidierung Stufe 1 (≥ 5× weniger Episoden bei ≤ 3 % Rekonstruktionsfehler), `c1`–`c7` Erasure-Conformance grün.|
|**Phase 3: Schatten-Adaptivität & Großskalierung** _(Release 1.2)_|**A)** **`contextra-adapt`** **(Ring 3, Schattenmodus):** PID-Latenzregler, Homöostat, LinUCB (Cholesky/Anti-Windup), FC-TS, IPS Off-Policy, Lyapunov-/Catoni-Driftwächter, Replicator-Gewichte, `replay`-Harness. **B) Graph-Erweiterungen:** PathRAG, Leiden, Perkolation, Kantenverstärkung & `CONTRADICTS`-Regeln. **C) Großskalierung:** DiskANN (Vamana), RaBitQ, ggf. generative Konsolidierung Stufe 2 (nur `Base`/`Regulated`), optionales externes B2B-Egress-Gateway (`contextra-egress-guard`).|Git-Anker `1652ee33e`, `a6021318e`, `ba8a1832b`, `6ad439d27`, `278ca40ca`, `a8f95726a` + Archäologie-Check|Bestandene G3-Gates je Algorithmus (z. B. ≥ 1.000 Schattenentscheidungen mit 95-%-Bootstrap-CI > 0 bei IPS, PID-Überschwingen ≤ 20 %, ≤ 2 % CPU-Overhead) + ≥ 14 Tage Replay-Validierung (G4).|

### Profil- und Feature-Zuordnung im Zielzustand

Im täglichen Build- und Auslieferungsbetrieb stellt die strikte Cargo-Feature-Trennung sicher, dass DSGVO-RAG-Kunden keine ungetestete Robotik-Komplexität mitkompilieren und Robotik-Teams auf ARM64 keine Office-Parser-Altlasten im Arbeitsspeicher tragen. Für den **DSGVO-RAG-Build** (B2B, Kanzleien, Praxen, `contextra-mcp`) werden Profil `Standard` oder `Regulated` mit `ingest-office`, `domain-vocabs`, `mcp`, `deletion-proof`, `crypto-shred`, `wal-hmac`, `acorn` und `calibration` (sowie optional `http-embeddings` auf Loopback) kombiniert. Für den **Robotik-Edge-Build** (Jetson, IPC, ROS 2 via `contextra-ffi`) greift Profil `Edge` oder `Regulated` ausgehend von `--no-default-features` mit `ffi`, `sq8`, `hnsw`, `acorn`, `habituation`, `decay` und `calibration` — ab Release 1.1 stufenweise erweitert um `consolidation`, `graph`, `graph-hyperedges`, `graph-ppr` und `scratchpad`, während `adapt-*` ausschließlich nach bestandenem Schatten-Gate (G3/G4) produktiv geschaltet wird.

  

Durch diese Sequenz — erst Gate A schließen, dann bereits vorhandene `HEAD`-Module verdrahten, Krypto-Nachweise und Physical-AI-Schnittstellen über die vier Nähte vereinen und erst zuletzt kognitive sowie adaptive Algorithmen im Schattenbetrieb freigeben — wird Contextras historische Algorithmen-Tiefe vollständig nutzbar, ohne die Crash-, Determinismus- oder DSGVO-Löschgarantien erneut zu gefährden.