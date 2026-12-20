> **Veraltet (Stand 2026-12-20):** Überholt/ungeprüft — Zahlen (u. a. 1.064 MiB aus Commit 6e6cd1f) gelten nicht als aktueller Stand; maßgeblich sind `docs/CLAIMS.md` und `D-207`.

# Entscheidungsreife Lösungsarchitektur für Contextra (Commit 6e6cd1f)

## 1. Executive Summary

Stand 17.12.2026 befindet sich Contextra (`tfufuz1/contextra`, Commit `6e6cd1f`) in einer akuten Reife- und Verifikationskrise: Im 100k-Lauf von `storebench` erreicht der Kern 1.064 MiB RSS, scheitert an einer fehlenden Segmentdatei (`B-511`), verzeichnet im Crash-Test nur zwei bestätigte Schreibvorgänge und gewinnt 0 von 4 Entscheidungskriterien gegen SQLite. Zusätzlich deckt die Signaturprüfung mehrere Code-gegen-SPEC-Widersprüche auf, darunter bereits implementiertes `S3-FIFO` (statt angeblichem `SIEVE`), invertierte RRF-Standardgewichte (`Vector 1,0` vs. `Text 0,65`) und `p_cost = 1` in Argon2id.

  

**Priorisierte Rangliste der zehn Kernprobleme und Handlungsempfehlungen:**

  

1. **P1 (P0 · Crash-Konsistenz &** **`B-511`****) — Konfidenz: hoch:** `B-511` über ein deterministisches Publikationsprotokoll (`DurableFileWitness`, persistente `next_file_id`, Task-Join bei `close`) und eine dreistufige Testpyramide (`CrashVfs`-Vollmatrix, `LazyFS`, ≥ 3.000 reale Crash-ACKs) schließen, `O_DIRECT`-Recovery-Verifikation gegen `fsyncgate` ergänzen und `B-22` streichen.
    
2. **P3 (P0 · RAM-Budget, Kaltstart & Make-vs-Buy) — Konfidenz: hoch:** Bedingter Weiterbau mit hartem 6-Wochen-Stop-Loss (Dreifach-Vektorhaltung entfernen, `mimalloc`, Delta-Kaltstart, `upsert_batch`); bei Verfehlung von ≤ 384 MiB Prozess-RSS oder ≤ 1,5 s Kaltstart verbindlicher Wechsel auf einen `redb`-Hybrid-Kern.
    
3. **P4 (P0 · Nebenläufigkeit & Erase) — Konfidenz: hoch:** Sporadischen Hang in `DocLocks` durch globales `LockRank`, `tracing-mutex` und Shuttle-PCT (2.000 Läufe, 4 Stripes) schließen, `B-703` per `GenSlotLedger` ohne Vollscan lösen und das Stress-Gate auf 300 Runden anheben.
    
4. **P2 (P1 · Flash-Löschgarantie & Beweiswert) — Konfidenz: hoch:** Flash-FTL-Regress in `Regulated` über TPM-2.0-NV-`EpochKEK` (oder eMMC-RPMB) auflösen, `B-500` durch `CommitSeq`-OCC restlos beseitigen und den Ed25519-`DeletionProof` ehrlich als operator-attestiertes RFC-9162-Audit-Artefakt deklarieren.
    
5. **P5 (P2 · Gefilterte ANN & Löschen) — Konfidenz: hoch:** SQ8-Crossover bei `5.000 · (384/d)` fixieren, ACORN-1 durch NaviX-`adaptive-local`/RACORN-1 ersetzen, ARM64-NEON-`u8` (`B-250`) sofort schließen und MN-RU-Reparatur mit 15-%-Rebuild sowie `Regulated`-Snapshot-Invalidierung verbinden.
    
6. **P6 (P2 · Fristen-/Anytime-Suche) — Konfidenz: hoch:** Dedizierten `ComputePool` (L1 > L2), atomare Cancel-Prüfung (Stride 64) und lock-freien `ArrayQueue`-Slab-Pool für `try_observe` einführen sowie Gate B-1 ehrlich an Linux-OS-Vorbedingungen knüpfen.
    
7. **P8 (P2 · Evaluation, Fusion, Abstention) — Konfidenz: hoch:** RRF-Gewichtsbug sofort beheben, Evaluation auf eine deutsche 3-Säulen-Suite (N ≥ 600, gepaarter Permutationstest + BH-FDR) stellen, konvexe Kombination ergänzen und Gate B-6 nach Reranker-Verfügbarkeit abstufen.
    
8. **P9 (P2 · Regulatorik & Offline-Zeit) — Konfidenz: hoch:** Aktive CRA-Meldepflicht (seit 11.09.2026) und MaschinenVO (ab 20.01.2027) sofort bedienen, AI-Act-Omnibus-Fristen (VO 2026/1744) einplanen, `OFFLINE_PII_GRACE = 7 Tage` setzen und AGPLv3+OEM mit CLA vor externen PRs vollziehen.
    
9. **P7 (P3 · Graph & Konsolidierung vs. Art. 17) — Konfidenz: mittel:** Release 1.1 auf gehärtetes `_ctx.relations` + PathRAG (strukturierte Relationen) und subjekt-partitionierte Stufe-1-Konsolidierung begrenzen; Leiden, B2B-Auto-Extraktion und Stufe 2 verschieben.
    
10. **P10 (P3 ·** **`contextra-adapt`** **Mathematik) — Konfidenz: hoch:** Drei mathematische Defekte in `D-204` korrigieren (kontinuierlicher `ef`-PI-Akkumulator, 2-Matrix-D-LinUCB, Streichung von IPS zugunsten gepaarter Schatten-Evaluation mit N ≥ 2.500) und `FC-TS`/`Replicator` streichen.
    

---

## 2. Entscheidungsreife Lösungen der Kernprobleme

### P1 · Crash- und Power-Loss-Konsistenz des Eigenbau-LSM beweisen (Tier 1, P0)

#### a) Kernaussage

Der Datenverlustbefund `B-511` (`vis-…-s…38705-…-m0009.csg`) weist auf ein Publikations- oder Aufräum-Race zwischen dem Hintergrund-Segment-Merge (`MergeJob`), dem Verzeichnis-Scan von `cleanup_obsolete_artifacts`, ungesyncter Umbenennung oder fehlendem Task-Quiesce beim Schließen hin. Ein statistisch und strukturell belastbarer Beweis für „0 verlorene Commits“ erfordert eine `CrashVfs`-Vollmatrix über alle Publikationsgrenzen, kombiniert mit `LazyFS` (≥ 3.000 bestätigte Real-Crash-Commits) und einer `O_DIRECT`-Verifikationslesung beim Cold-Reload gegen `fsyncgate`. `B-22` (zwei Manifest-Generationen) wird für Release 1.0/1.1 gestrichen, um `STORE_FORMAT = 8` stabil zu halten.

  

#### b) Stand der Technik mit Quellen

**Ist-Zustand im Code:** Der Ausfall `Not found: …/vis-…-s…38705-…-m0009.csg` ist im 100k-Lauf von `storebench` **Verifiziert**, seine genaue Ursache ist jedoch **Ungeprüft**. In `contextra-store` existieren bereits `PendingDelete::attach_manifest` als Tiefenverteidigung in `drain_pending` sowie das Staging-Verzeichnis `<data_dir>/staging/` für `MergeJob` (**Statisch geprüft**). Demgegenüber bleibt `TxBuffer` entgegen SPEC §5.1 in `lsm/ops/write.rs` und `lsm/recovery.rs` aktiv verdrahtet (`B-512`, **Statisch geprüft**). Der vorhandene Crash-Test in `storebench` bestätigte über 1.000 Kill-Zyklen lediglich zwei Schreibvorgänge (**Verifiziert**).

  

**Q1.1 Taxonomie „Manifest verweist auf fehlende Datei“ und Zuordnung von** **`B-511`****:** Die Postmortem- und Issue-Historie produktiver eingebetteter Speicher-Engines zeigt, dass fehlende Manifest-Referenzen systematisch fünf Ursachenklassen entspringen, die sich zwischen Multi-File-LSM-Stores (LevelDB, RocksDB, Pebble, BadgerDB, WiredTiger, fjall) und Single-File-CoW-Stores (LMDB, bbolt, redb, SQLite) fundamental unterscheiden.

  

Die erste Ursachenklasse ist das **fehlende** **`fsync(dir)`** **nach Dateierzeugung oder** **`rename`**. Pillai et al. (OSDI 2014, **Evidenz A**, _Übertragbar: ja — identische ext4/XFS-POSIX-Semantik_) analysierten elf verbreitete Systeme (darunter LevelDB 1.10/1.15 und SQLite) und deckten 60 Crash-Schwachstellen unter einem schwachen Dateisystemmodell sowie über 30 unter ext3/ext4/btrfs auf, wobei sechs Anwendungen fehlende Verzeichnis-`fsync`s aufwiesen. Auch RocksDB dokumentierte noch im Oktober 2022 in seinem Engineering-Blog (_Verifying crash-recovery with lost buffered writes_, **Evidenz A**, _Übertragbar: ja_) einen Recovery-Abbruch durch fehlenden Verzeichnis-Sync für eine kritische Metadatendatei sowie eine Race-Condition zwischen WAL-Sync und Manifest-Tracking.

  

Die zweite Ursachenklasse betrifft **Reihenfolgefehler zwischen Manifest-Persistenz und Obsolete-File-Deletion**, insbesondere während des Herunterfahrens. RocksDB Issue #9419 (2022–2023, **Evidenz B**, _Übertragbar: ja_) dokumentiert Produktionsausfälle, bei denen SST-Dateien während `DB::Close` physisch gelöscht wurden, während der zugehörige Manifest-Tail nicht mehr persistent wurde; der Neustart brach mit `No such file or directory` ab. RocksDB Issue #6430 (Februar 2020, **Evidenz B**, _Übertragbar: ja_) belegt eine eingefrorene Manifest-Revision bei weiterlaufender Compaction-Dateilöschung. Dasselbe Muster ist aus Bitcask-Kompaktierungen bekannt, bei denen alte Segmente vor der atomaren Umbenennung gelöscht wurden (**Evidenz B**, _Übertragbar: ja_).

  

Die dritte Ursachenklasse ist die **Mutation des In-Memory-Manifestzustands vor dauerhafter** **`fsync`****-Bestätigung**. In BadgerDB (Dgraph Issue #1291 und Postmortem 2021, **Evidenz B**, _Übertragbar: ja_) führte ein `Sync()`-Fehler (etwa `file already closed` nach Manifest-Rewrite) dazu, dass `applyChanges()` den Hauptspeicher bereits fortgeschrieben hatte, während der Plattenstand zurückblieb — nachfolgende Kompaktierungen schlugen mit `MANIFEST removes non-existing table` fehl und der Neustart scheiterte an fehlenden Tabellen.

  

Die vierte Ursachenklasse sind **Compaction-gegen-Flush/Ingest-Races auf Dateimengen und Metadaten**. CockroachDB Pebble Issue #2474 (April 2023, **Evidenz B**, _Übertragbar: ja_) belegt eine Wettlaufsituation zwischen Flushable-Ingest und Intra-L0-Compaction, die Manifest-Generationsinvarianten verletzte. TiKV/RocksDB veröffentlichten einen schweren Korruptionsfehler in der Interaktion von `DeleteRange` und Level-1-Compaction (**Evidenz B**, _Übertragbar: teilweise — Contextra nutzt kein_ _`DeleteRange`_). In WiredTiger traten Metadaten-Korruptionen (`.wt` / `WiredTiger.turtle`) insbesondere nach abgebrochenen Index-Builds oder unsauberen Reparatur-Unterbrechungen auf (**Evidenz C**, _Übertragbar: teilweise_).

  

Die fünfte Ursachenklasse ist **nicht-idempotente Recovery oder verfrühtes Boot-Cleanup**, das vor Abschluss des vollständigen Manifest- und WAL-Replays Dateien aus einer Pending-Liste entfernt. Im Gegensatz zu Multi-File-LSMs umgehen **SQLite**, **LMDB**, **bbolt** und **redb** diese Dateinamen-Desynchronisation strukturell durch Ein-Datei-Layout mit atomaren Meta-Pages bzw. Rollback-/WAL-Journalen (**Evidenz A**, _Übertragbar: Design-Referenz_). Bei **sled** wurden gravierende Zweifel an der ACID-/Flush-Durability dokumentiert und das Projekt ist praktisch unbetreut (**Evidenz B**, _Übertragbar: Warnbeispiel_); für das jüngere **fjall** (2.0 seit 2024) liegen in den untersuchten Quellen keine dokumentierten Manifest-Fehldatei-Postmortems vor, was allerdings auch der geringeren Produktionslaufzeit geschuldet ist.

  

Für **Contextra** **`B-511`** liefert bereits der Dateiname `vis-…-s…38705-…-m0009.csg` die entscheidende Spur: Der Suffix `-m0009` identifiziert eindeutig eine vom Hintergrund-`MergeJob` (`lsm/ops/segment_merge.rs`) erzeugte, zusammengeführte Sichtbarkeits-Segmentdatei. Aus den Code-Signaturen von `compaction.rs`, `segment_merge.rs`, `segments.rs` und `storebench/measure.rs` ergeben sich vier priorisierte Ursachenhypothesen mit konkreter Prüfinstrumentierung:

  

1. **Hypothese H1 (Priorität 1 — Race zwischen** **`MergeJob::commit_window`****,** **`cleanup_obsolete_artifacts`** **und Shutdown/****`worker_quiesce`****):** `cleanup_obsolete_artifacts` in `lsm/ops/compaction.rs` scannt das gesamte `data_dir` und übergibt jede abgeleitete Datei (`is_derived_file`), die nicht in `FlushCommit::keep_artifacts` steht, an `PendingDelete`. Gleichzeitig verschiebt `MergeJob::commit_window` gestagete `-mNNNN.csg`-Dateien aus `<data_dir>/staging/` nach `data_dir` und ruft `replace_artifacts_entries` auf. Wird `keep_artifacts` in `build_and_commit_flush_sstable` _vor_ einem zwischenzeitlichen `commit_window` aufgebaut — oder stellt `run_merge_loop` gemäß seinem Moduldoku-Kommentar (_„Ein laufendes Fenster wird zu Ende geführt; nur Warten und die Pause zwischen Fenstern sind abbrechbar“_) ein Fenster erst fertig, während `LsmStorage::close()` bereits zurückkehrt und `storebench` mittels `worker_quiesce` und `copy_dir_reflink` kopiert — verschwindet genau die jüngste `-mNNNN.csg` relativ zum persistierten Manifest. **Prüfinstrumentierung:** Globale, append-only Publikations-Spur (`PUB_TRACE`) für jedes `Stage`, `Rename`, `ManifestAppend`, `KeepSnapshot`, `PendingAdd` und `Unlink` mit `(mono_ns, thread_id, file, seq, holds_flush_mutex)` sowie Laufzeit-Assertion, dass `keep_artifacts` ausschließlich innerhalb von `RANK_FLUSH_MUTEX` frisch aus dem Manifest gelesen wird und `LsmStorage::close()` hart auf alle Hintergrund-`JoinHandle`s wartet.
    
2. **Hypothese H2 (Priorität 2 — Fehlende** **`sync_dir`****-Barriere zwischen** **`rename(staging → data_dir)`** **und** **`Manifest::append_batch`****):** Bei Abbruch zwischen `rename` und `Manifest::append_batch` kann der Manifest-Append ohne dauerhaften Verzeichniseintrag auf dem Medium landen. **Prüfinstrumentierung:** `CrashVfs::for_each_crash_point` mit `CrashPolicy::PartialNamespace` und `DropUnsynced` über die komplette Op-Sequenz von `commit_window`.
    
3. **Hypothese H3 (Priorität 3 — Dateinamen-Kollision mit** **`pending-delete.list`** **über flüchtigen** **`segment_counter`****):** `choose_unique_segment_name` (`segments.rs`) nutzt einen flüchtigen `AtomicU64`-Zähler und eine einmalige Schnappschuss-Prüfung gegen `manifest_names` und `pending_names`. Nach Neustart oder bei nebenläufigem Eintrag kann ein früherer Name erneut vergeben und von einem verzögerten `drain_pending` abgeräumt werden. **Prüfinstrumentierung:** Persistierung einer streng monotonen `next_file_id: u64` im Manifest und Assertion `!(new_name ∈ ever_deleted_set)`.
    
4. **Hypothese H4 (Priorität 4 — Unvollständiges Quiesce im** **`storebench`****-Kopierpfad):** `worker_quiesce` öffnet und schließt den Store lediglich ein zweites Mal als Ersatz für das fehlende `Contextra::quiesce` (`B-750`). **Prüfinstrumentierung:** Prüfung offener Dateideskriptoren unter `/proc/self/fd` und aktiver Tokio-Tasks unmittelbar nach `Contextra::close()` (Sollwert: 0 auf `data_dir`).
    

**Q1.2 Vergleich der Test- und Verifikationsverfahren für Crash-Konsistenz:**

  

|**Verfahren**|**Primärquelle & Jahr**|**Evidenz**|**Fundrate (Manifest-/Sync-Bugs)**|**Rust-Integration**|**Determinismus**|**CI-Laufzeit (10-GB-Host)**|**Übertragbar auf Contextra?**|
|---|---|---|---|---|---|---|---|
|**CrashVfs + Prefix/Reorder**|Eigenbau + B³-Prinzip (Mohan et al., FAST '19)|A|Sehr hoch für Sync- & Publikations-Ordnung|Nativ (`Vfs`-Port vorhanden)|100 %|2–5 min|**Ja** (Primärwerkzeug)|
|**ALICE / BOB**|Pillai et al., OSDI '14|A|Hoch für fehlende `fsync(dir)` / Reordering|Indirekt (`strace`-Log-Analyse)|Hoch|5–15 min|**Ja** (für reales ext4/XFS-Trace)|
|**CrashMonkey / ACE**|Mohan et al., FAST/TOS '19|A|Sehr hoch für FS-Kernel-Verhalten|Kernel-Modul (`dm-log-writes`, Root)|Hoch|15–60 min|**Teilweise** (braucht Root/VM)|
|**Chipmunk / Silhouette**|LeBlanc, EuroSys '23; Jiao, FAST '25|B|Sehr hoch für PMEM-Cachelines|Niedrig (PMEM-spezifisch)|Hoch|10–30 min|**Nein** (Block-Storage, kein PMEM)|
|**LazyFS (FUSE)**|INESC TEC / Jepsen, 2023–2026|A|Sehr hoch für ungesyncte Writes & Torn-Ops|Direkt auf Release-Binary (FUSE)|Mittel–Hoch (Config-Modus)|3–10 min|**Ja** (ideal für E2E-Abnahme)|
|**DST (VOPR / MadSim)**|TigerBeetle; RisingWave MadSim|A|Extrem hoch für Multi-Step-Races + Crash|Nativ (`Clock`/`Rng`/`Vfs`-Ports)|100 % (Seed)|1–10 min (1.000 Seeds)|**Ja** (höchster Kosten-Nutzen)|
|**Jepsen / Antithesis**|Kingsbury; Antithesis|A/B|Hoch für Black-Box-Chaos|Extern (Clojure / kommerz. Hypervisor)|Niedrig (Jepsen) / Hoch (Antithesis)|30+ min / Cloud|**Teilweise** (Einzelprozess-Store)|
|**TLA+ / Quint / Stateright**|Model Checking|B|Beweist Protokoll-Design, nicht Code|Stateright nativ in Rust|100 %|< 1 min|**Ja** (Publikationsprotokoll)|
|**Loom / Shuttle (PCT)**|Tokio Loom; AWS Shuttle (SOSP '21)|A|Sehr hoch für Lock-/Task-Interleavings|Nativ (Feature-Flag)|100 % (Seed)|1–5 min|**Ja** (Shuttle skaliert über I/O-Mocks)|
|**Kani / Verus**|AWS Kani (ASE '26); Verus (SOSP '24)|B|Symbolischer Beweis für Parser/Codecs/FSM|Nativ (`cargo kani`)|100 %|2–8 min (fokussiert)|**Ja** (für `MFW5`/`CSG2`-Decoder)|

**Q1.3 Dateisystem- und Hardware-Garantien (ext4, XFS, eMMC/NVMe) sowie Prüfsummen:** Auf Linux **ext4 (****`data=ordered`****,** **`barrier=1`****)** und **XFS** darf ein Store ausschließlich garantieren, dass Dateisystem-interne Metadaten konsistent bleiben und bei ext4 `data=ordered` Datenblöcke vor der zugehörigen Metadaten-Transaktion auf das Medium geschrieben werden. Weder ext4 noch XFS garantieren ohne explizites `fsync(file)` vor `rename(tmp, dst)` und nachfolgendes `fsync(parent_dir)`, dass der neue Name nach Stromausfall existiert oder nicht als 0-Byte-Datei endet; ext4s `auto_da_alloc`-Heuristik ist ausdrücklich kein verlässlicher Haltbarkeitsvertrag (**Evidenz A**, _Übertragbar: ja_).

  

Hinsichtlich **`fdatasync`** **bei Größenänderung und** **`fallocate`** **vs. Zero-Fill** verlangt POSIX (`fdatasync(2)`), dass Metadaten genau dann mitgeschrieben werden, wenn sie zum Wiederlesen der Daten nötig sind — dies schließt `st_size` ein. Auf ext4 und XFS legt `fallocate(0)` jedoch lediglich _unwritten extents_ (`EXT_UNWRITTEN`) an; der erste reale Schreibvorgang in einen solchen Extent erzwingt beim anschließenden `fdatasync` dennoch eine Extent-Tree-Metadaten-Transaktion im Journal (**Evidenz A**, _Übertragbar: ja_). Contextras bestehende Praxis in `lsm/actor.rs` — explizites 1-MiB-Pre-Zeroing mit initialem `sync_all`, gefolgt von reinem `sync_data` innerhalb des vorgefüllten Bereichs — vermeidet Extent-Konversionen im Commit-Hot-Path und ist daher ausdrücklich beizubehalten.

  

Auf Blockgeräteebene flushen Enterprise-NVMe-Laufwerke mit **Power-Loss-Protection (PLP)** ihren flüchtigen Schreibcache (VWC) über Kondensatoren, während Consumer-NVMe und eMMC ohne PLP Atomarität höchstens bis zur gemeldeten **Atomic Write Unit Power Fail (****`AWUPF`****/****`NAWUPF`****)** bieten (typisch 4 KiB, im Linux-Kernel über `/sys/block/<dev>/queue/physical_block_size` abgebildet, **Evidenz A**, _Übertragbar: ja_). Jeder WAL-Frame oberhalb von 4 KiB kann bei Stromausfall zerrissen (Torn Write) oder in beliebiger Blockreihenfolge persistiert werden — exakt das klassische Torn-Page-Problem von PostgreSQL bei 8-KiB-Seiten. Für **Prüfsummen und** **`prev_tag`****-Ketten** folgt daraus: Ein 32-Bit-CRC-32C lässt Zufallskorruption mit einer Wahrscheinlichkeit von $2^{-32} \approx 2{,}3 \times 10^{-10}$ je Record unentdeckt; für Frames > 4 KiB verhindert eine zusätzliche End-Prüfsumme (oder 4-KiB-Block-CRC) gemeinsam mit dem invertierten End-Marker (`end = !len`) jede unerkannte Teilpersistenz. Im verschlüsselten Betrieb (`MFW5_FLAG_ENCRYPTED`) schützt der 128-Bit-AES-GCM-SIV-Tag (Fehlerrate $2^{-128}$) mit `prev_tag` im 28-Byte-AAD (`seg_id |

  

| frame_offset |

| prev_tag`[cite: 3]) kryptografisch gegen Reordering, fehlende Zwischenframes und stille Verkürzung — sofern`prev_tag `bei jeder Segmentrotation im Manifest (`WalCheckpoint.anchor_tag`, bereits im Code vorhanden) verankert wird.

  

**Q1.4** **`fsyncgate`** **auf Linux ≥ 6.x/7.x und Grenzen des Cold-Reloads:** Seit Linux 4.13 sorgt `errseq_t` im Kernel dafür, dass jeder offene Dateideskriptor einen asynchronen Writeback-`EIO` zuverlässig einmal bei `fsync()` gemeldet bekommt (Corbet, LWN 2018; Linux `core-api/errseq`, **Evidenz A**, _Übertragbar: ja_). Entscheidend und bis Kernel 6.x/7.x unverändert gilt jedoch: **`errseq_t`** **korrigiert nur das Melden des Fehlers, nicht die Datenverlust-Semantik**. Nach fehlgeschlagenem Writeback markieren ext4 (`data=ordered`) und XFS die betroffenen Page-Cache-Seiten als _clean_, belassen den neuen Inhalt aber im Hauptspeicher (Rebello et al., _CuttleFS_, USENIX ATC '20 / ACM TOS '21, **Evidenz A**, _Übertragbar: ja_).

  

PostgreSQL reagierte 2018 mit Commit `9ccdd7f6` („PANIC on fsync() failure“), RocksDB schaltet nach fatalen Sync-Fehlern auf read-only/fatal, und etcd terminiert den Prozess. Ein aktueller realer Postmortem-Befund in **etcd/bbolt Issue #1335** (**Evidenz A**, _Übertragbar: ja_) beweist allerdings, dass **selbst ein Prozess-Neustart („Cold-Reload“) über Buffered I/O oder** **`mmap`** **nicht ausreicht**: Der neu gestartete Prozess liest aus dem Linux-Page-Cache genau jene als _clean_ markierten, aber nie auf Platte geschriebenen Meta-Pages, behandelt die verlorene Transaktion als committed und korrumpiert ab der nächsten Allokation bzw. nach dem ersten echten Power-Loss die gesamte Datenbank. Auch `POSIX_FADV_DONTNEED` ist lediglich ein Best-Effort-Hinweis, der bei geteilten Mappings versagen kann. **Cold-Reload nach** **`Poisoned`** **(****`B-514`****) ist daher nur sicher, wenn der Recovery-Pfad WAL-Tail und Manifest über** **`O_DIRECT`** **(Bypass des Page Cache) gegenliest.** Bestätigte Daten vor dem `EIO` sind bei funktionierender Hardware intakt; ein bereits bestätigter Commit ist genau dann nachweislich verloren, wenn die via `O_DIRECT` vom Blockgerät verifizierte höchste gültige `CommitSeq` unter der im RAM gemeldeten `last_acked_seq` liegt — in diesem Fall bleibt der Store fail-closed `Poisoned`.

  

**Q1.5 Torn-Tail vs. Mid-Log-Korruption bei recycelten WAL-Segmenten (****`B-515`****):** RocksDBs Erfahrung mit `recycle_log_file_num` zeigt das zentrale Risiko: Hinter dem aktuellen Schreibende liegen formal gültige Alt-Frames aus der vorherigen Segmentnutzung, weshalb RocksDB WAL-Recycling bei strikten Recovery-Modi (`kPointInTimeRecovery`, `kAbsoluteConsistency`) zwangsweise abschaltet (**Evidenz A**, _Übertragbar: ja_). Eine robuste Trennung gelingt deterministisch über zwei Regeln: Erstens trägt der `MFW5`-Header jedes recycelten Segments eine im Manifest monoton hochgezählte `wal_segment_epoch: u64`, die in jeden Frame-Header und in den CRC-32C-/AEAD-AAD-Input einfließt. Zweitens scannt die Recovery beim ersten ungültigen Frame ab Offset `off` den Rest des Segments in 4-Byte-Schritten nach `MFW5_SYNC` (`0xC7F5_A5C7`): Findet sich dahinter kein prüfsummengültiger Frame mit `frame.epoch == header.epoch` (nur Nullen oder `epoch < header.epoch`), liegt ein harmloser Recycling-Torn-Tail vor; findet sich mindestens ein gültiger Frame derselben Epoche dahinter, ist Mid-Log-Korruption bewiesen (fail-closed `Corrupt`). Die Fehlklassifikationsrate liegt damit bei ≤ 2⁻³² (unverschlüsselt) bzw. ≤ 2⁻¹²⁸ (AEAD) und unterbietet die Zielmarke < 1 % um Größenordnungen. Dennoch bringt WAL-Recycling auf ext4/XFS gegenüber 1-MiB-Pre-Zeroing nur geringe Metadaten-Vorteile bei zusätzlichem `incompat_flags`-Risiko — es sollte daher aus Release 1.0 in **Release 1.1** verschoben werden (Änderung zu `D-201`).

  

**Q1.6** **`B-22`** **(Fehlendes atomares** **`rename`****):** Eingebettete Datenbanken lösen nicht-atomares `rename` über drei bewährte Muster: SQLite vermeidet `rename` vollständig und nutzt Rollback-Journal-Header-Zeroing oder WAL-Prüfsummenketten; LMDB, bbolt und redb alternieren zwischen zwei prüfsummengeschützten Meta-Pages (`meta0`/`meta1`) innerhalb derselben Datei; LevelDB/RocksDB nutzen eine kleine Zeigerdatei `CURRENT` auf `MANIFEST-NNNN`, was unter Windows historisch wiederholt Lock- und Rename-Fehler verursachte. Da Contextras Tier-1-Plattformen explizit **Linux** **`x86_64`** **und** **`aarch64`** **auf ext4/XFS** sind (SPEC §10.1), wo `rename(2)` atomar ist, während Windows ungeprüftes Tier 2 bleibt, sollte **`B-22`** **gestrichen** werden. Ein Formatbruch (`STORE_FORMAT = 9`) vor 1.0 für eine ungetestete Sekundärplattform ist nicht zu rechtfertigen.

  

**Q1.7 Belastbare Beweislast für „0 verlorene Commits“:** Nach der einseitigen Clopper-Pearson-Obergrenze für 0 beobachtete Fehler in N unabhängigen Versuchen gilt:

  

$$p_{\text{upper}}(\alpha, N) = 1 - \alpha^{1/N}$$

Eine numerische Auswertung entlarvt die Aussagekraft des vorhandenen `storebench`-Crash-Tests: Bei lediglich **N = 2** bestätigten Schreibvorgängen liegt die 95-%-Obergrenze der Verlustwahrscheinlichkeit bei **77,64 %** (99-%-Grenze: 90,00 %) — der Test ist statistisch wertlos und tötete den Worker offenkundig fast immer bereits vor dem ersten `ACK`. Selbst N = 100 erlaubt noch 2,95 % Verlustwahrscheinlichkeit. Eine belastbare Beweislast für Gate A-1 entsteht erst aus der Kombination dreier komplementärer Nachweise: (1) deterministisch-erschöpfende `CrashVfs`-Op- und Byte-Offset-Vollmatrix (0 strukturelle Protokolllücken), (2) deterministische Simulation (`SimDriver`) über ≥ 1.000 Seeds × 500 Ops inkl. `ENOSPC`/`EIO`/`fsyncgate`-Injektion und (3) ein repariertes `LazyFS` + Real-Crash-Protokoll in `storebench` über **≥ 300 Zyklen mit erzwungenem Vorlauf von zufällig 1..=25** **`\n`****-terminierten** **`ACK`****-Zeilen je Zyklus**, was **N ≥ 3.500** real überlebte, bestätigte Commits über Flush-, Merge- und Compaction-Grenzen hinweg liefert (bei N = 3.000 gilt bereits p₉₅ < 0,100 % und p₉₉ < 0,153 %; bei N = 3.500 sinkt p₉₅ auf < 0,086 %).

  

#### c) Optionenmatrix

|**Option**|**Korrektheitsgarantie**|**RAM**|**Latenz**|**Komplexität (LOC)**|**Determinismus**|**Lizenz**|**Reife**|
|---|---|---|---|---|---|---|---|
|**O1: Publikations-Zeuge +** **`next_file_id`** **+** **`O_DIRECT`****-Poison-Verify +** **`CrashVfs`****-Vollmatrix +** **`LazyFS`** **+ DST**|Beweist Protokoll-Ordnung, reale OS-`fsync`-Barrieren und `fsyncgate`-Sicherheit|+2 MiB (nur Test)|0 ms (Hot Path)|~1.400 LOC|100 % (Stufe 1–2)|Eigen / Apache-2.0 (`LazyFS` Dev)|Hoch|
|**O2: O1 + WAL-Recycling (****`B-515`****) sofort in 1.0**|Wie O1, aber höhere Recovery-Komplexität durch Epochen-Scanner|0|−5 % bei WAL-Roll|~2.100 LOC|100 %|Eigen|Mittel|
|**O3: O1 + Dual-Manifest (****`B-22`****) für Windows**|Wie O1 + Schutz bei nicht-atomarem `rename`|0|+1 `fsync`/Manifest|~2.500 LOC (**Formatbruch**)|100 %|Eigen|Niedrig|
|**O4: Nur Kernel-VM (****`CrashMonkey`****) ohne** **`CrashVfs`****-DST**|Testet Kernel+FS, aber langsam und schwer deterministisch reproduzierbar|≥ 2 GiB VM|N/A|~800 LOC Skripte|Mittel|GPL-2.0 (Test)|Mittel|

#### d) Empfehlung mit Begründung und Verwerfungsgründen

**Empfehlung: Option O1** — sofortige Durchsetzung von sechs Publikationsinvarianten (`INV-PUB-1..6`), ersatzlose Entfernung von `TxBuffer` (`B-512`), `O_DIRECT`-Prüflesung im Cold-Reload (`B-514`) und Ausbau der dreistufigen Verifikation (`CrashVfs` + `SimDriver` + `LazyFS`). **Verbindlicher Invariantenkatalog der Publikation:**

  

1. `INV-PUB-1`: Jede im Manifest referenzierte Datei (`.sst`, `.csg`, `actor_state`, `time_index`) ist _vor_ `Manifest::append_batch` fertig geschrieben, mit `fsync(file)` gesichert, unter ihrem finalen Namen in `data_dir` umbenannt und per `sync_dir(data_dir)` dauerhaft.
    
2. `INV-PUB-2`: Dateinamen entstammen einer im Manifest persistierten, streng monotonen `next_file_id: u64` und werden niemals wiederverwendet.
    
3. `INV-PUB-3`: `cleanup_obsolete_artifacts` und `commit_window` halten exklusiv `RANK_FLUSH_MUTEX` (100); `keep_artifacts` wird _innerhalb_ dieses kritischen Abschnitts frisch aus dem aktuellen `Manifest` gelesen.
    
4. `INV-PUB-4`: `PendingDelete::remove_after_commit` prüft vor jedem `remove_file` gegen das aktuelle Manifest und entfernt ausschließlich Dateien, die nach einem dauerhaften Manifest-Commit nicht mehr referenziert sind.
    
5. `INV-PUB-5`: `LsmStorage::close()` und `Contextra::quiesce()` brechen `MergeJob` und `Compaction` ab und `.await`en deren `JoinHandle` vollständig vor Freigabe von `DirLock`.
    
6. `INV-PUB-6`: Nach `fsync`-`EIO` (`Poisoned`) darf `recover_from_poison` den Store nur freigeben, wenn eine `O_DIRECT`-Verifikationslesung die Persistenz mindestens bis zur letzten bestätigten `CommitSeq` belegt; sonst bleibt der Store fail-closed gesperrt.
    

**Verwerfungsgründe:** Option O2 (`B-515` in 1.0) erzeugt unnötigen Format-8-`incompat`-Druck bei geringem Nutzen und wird nach 1.1 verschoben (Kippung der 1.0-Terminierung aus `D-201`). Option O3 (`B-22`) erzwingt einen Formatbruch für eine ungeprüfte Tier-2-Plattform. Option O4 überschreitet das 10-GB-CI-Budget und ersetzt keine deterministische Seed-Reproduktion.

  

#### e) Rust-Umsetzungsskizze

Zielcrates: `contextra-store` (Ring 1, `#![forbid(unsafe_code)]`, Zero-Panic) und `contextra-testkit` (Tooling). Anbindung an vorhandene Typen `FlushCtx`, `MergeJob`, `Manifest`, `PendingDelete`, `StoreIo` und `CrashVfs`.

  

```rust
// crates/contextra-store/src/manifest/publish.rs (Ring 1, #![forbid(unsafe_code)], Zero-Panic)
use crate::erasure::pending::PendingDelete;
use crate::io_seam::StoreIo;
use crate::lsm::lock_order::{OrderedMutexGuard, RANK_FLUSH_MUTEX};
use crate::manifest::{Manifest, ManifestEntry};
use contextra_types::{CommitSeq, ContextraError, Result};
use std::path::{Path, PathBuf};

/// Typisierter Zeuge für INV-PUB-1: Datei ist fsynced, umbenannt und per sync_dir dauerhaft.
pub(crate) struct DurableFileWitness {
    final_name: String,
    final_path: PathBuf,
}

impl DurableFileWitness {
    /// Führt sync_file(staged) -> rename(staged, final) -> sync_dir(data_dir) aus.
    /// Bei Fehler vor dem rename wird `staged_path` best-effort entfernt; niemals Panic.
    pub(crate) async fn publish_from_staging(
        io: &StoreIo,
        staged_path: &Path,
        data_dir: &Path,
        final_name: String,
    ) -> Result<Self> {
        io.sync_file(staged_path).await?;
        let final_path = data_dir.join(&final_name);
        io.rename(staged_path, &final_path).await?;
        io.sync_dir(data_dir).await?;
        Ok(Self { final_name, final_path })
    }

    pub(crate) fn name(&self) -> &str { &self.final_name }
}

/// Einziger Publikationspfad für Flush, Merge und Erase-Rewrite unter RANK_FLUSH_MUTEX (INV-PUB-3).
pub(crate) async fn commit_and_prune_obsolete(
    _flush_guard: &OrderedMutexGuard<'_, (), RANK_FLUSH_MUTEX>,
    io: &StoreIo,
    data_dir: &Path,
    manifest: &Manifest,
    pending: &PendingDelete,
    witnesses: &[DurableFileWitness],
    entries: Vec<ManifestEntry>,
    min_replay_seg_id: u32,
) -> Result<CommitSeq> {
    // 1. Prüfen: jede neue SegmentRef in `entries` besitzt einen Eintrag in `witnesses`,
    //    sonst Err(ContextraError::internal("unwitnessed manifest file")).
    // 2. Manifest::append_batch_durable(&entries) -> fsync(manifest).
    // 3. Erst nach durablem Manifest: `keep_set` frisch aus `manifest` lesen und obsolete
    //    abgeleitete Dateien über `pending.remove_after_commit` entsorgen.
    let _ = (io, data_dir, manifest, pending, witnesses, entries, min_replay_seg_id);
    Err(ContextraError::internal("stub"))
}

/// Cold-Reload-Prüfport gegen fsyncgate (INV-PUB-6, B-514).
pub(crate) trait DirectRecoveryVerifier: Send + Sync {
    /// Liest WAL-Tail und Manifest via O_DIRECT (umgeht „clean“ markierte Page-Cache-Reste).
    fn verify_durable_seq_direct(&self, data_dir: &Path, min_acked: CommitSeq) -> Result<CommitSeq>;
}
```

#### f) Abnahmetests und Messprotokoll (Gate A-1 / A-8)

1. **Gate A-1a (****`CrashVfs`****-Vollmatrix):** Ein deterministisches Szenario (3 Flushes, 2 Segment-Merges `-m0001`/`-m0002`, 1 Compaction, 1 Cutover, 1 Erase) wird über 100 % aller Op-Zähler n ∈ 0..=N × alle fünf `CrashPolicy`-Varianten sowie über 100 % der Byte-Offsets eines verschlüsselten und unverschlüsselten `MFW5`-Frames gefahren. Pflichtschwelle: **0 verlorene ACKs, 0 halbe Commits, 0 fehlende Manifest-Dateien**.
    
2. **Gate A-1b (****`LazyFS`** **+ Real-Crash in** **`storebench`****):** 300 Zyklen mit erzwungenen 1..=25 `\n`-terminierten `ACK`-Zeilen vor `SIGKILL` + `lazyfs::clear-cache` → Ziel **≥ 3.500 bestätigte Commits**, 0 Verluste, 0 halbe Zustände, 0 Open-Failures (Clopper-Pearson p₉₅ < 0,086 %).
    
3. **Gate A-1c (****`fsyncgate`****-Injektion):** `CrashVfs` simuliert nach `fail_sync(..., ErrKind::Io)` das Linux-Verhalten (Seiten bleiben im Cache, Platte bleibt alt); `recover_from_poison` muss den Verlust via `O_DIRECT` erkennen und fail-closed ablehnen.
    
4. **Gate A-8 (****`B-40`****-Soak):** Zehn vollständige Durchläufe à 100.000 Dokumente + `quiesce()` + `close()` + Reopen + `doctor` + Rauchsuche: **10/10 ohne Befund**.
    

#### g) Risiken und Restunsicherheit

Laufwerke mit lügnerischem Write-Cache (ignorierte `FLUSH`/`FUA`-Kommandos) lassen sich rein softwareseitig nicht absichern; hier greift ausschließlich das Hardware-Diagnose-Gate in `contextra doctor` (`B-203`: `fsync`-Latenzprobe < 20 µs als Warnung, Prüfung von `/sys/block/*/queue/fua` und `/proc/mounts`). Solange `B-511` auf der Zielmaschine noch nicht isoliert im Trace gefangen wurde, verbleibt eine Restunsicherheit, ob ein bislang übersehener fünfter Pfad (etwa im Reflink-Kopiepfad) beteiligt war — die `PUB_TRACE`-Instrumentierung macht genau dies in einem Lauf sichtbar.

  

#### h) Folgen für Backlog-IDs und Formateinfluss

- **Ändern:** `B-511` (P0: `PUB_TRACE`, `DurableFileWitness`, `JoinHandle`-Await in `close`), `B-514` (P1: `O_DIRECT`-Recovery-Verify nach `Poisoned`), `B-515` (von Release 1.0 auf **Release 1.1 / P3** verschieben), `B-40` (`SimDriver` + `LazyFS`-Suite).
    
- **Streichen:** `B-22` (Zwei Manifest-Generationen für Non-Atomic-Rename).
    
- **Neu:** `B-519` (P0: Persistente monotone `next_file_id: u64` im Manifest statt flüchtigem `AtomicU64`).
    
- **Formateinfluss:** **Kein Formatbruch** (`STORE_FORMAT = 8` bleibt erhalten; `next_file_id` nutzt bestehende `compat_flags`-Erweiterung im Manifest; `B-515` wird erst in 1.1 per `incompat_flags` eingeführt).
    

---

### P2 · Löschgarantie auf Flash, Schlüsselvernichtung, Beweiswert (Tier 1)

#### a) Kernaussage

Das Überschreiben von `keys/subjects.kdb` auf demselben Flash-Medium schließt die Flash-FTL-Lücke nicht, da Wear-Leveling alte Kopien des Schlüsselcontainers in unadressierbaren Reserveblöcken konserviert. Eine belastbare Root-of-Erasure verlangt in `Regulated` einen hardware-überschreibbaren 32-Byte-`EpochKEK` im TPM-2.0-NV-Index (oder eMMC-RPMB), ergänzt um Key-Commitment für Schlüsselcontainer, die vollständige Beseitigung von `doc_key`-Resten (`B-500`) über `CommitSeq`-OCC und die ehrliche Einordnung des Ed25519-`DeletionProof` als operator-attestiertes RFC-9162-Audit-Artefakt.

  

#### b) Stand der Technik mit Quellen

**Ist-Zustand im Code:** In `contextra-crypto` sind `KeyManager`, `keys.hdr` (94 B, Magic `CKH1`), `aead.rs` (AES-256-GCM-SIV mit `MAX_SEALS_PER_KEY = 2³⁰`), `InstallKey` und `KeyProvider` (`Passphrase`, `CredentialFile`, `Callback`) **Statisch geprüft** vorhanden. Vollständig fehlen im Code (`Soll`): `SubjectKeyRegistry`/`subjects.kdb` (`B-300`), Ed25519-`DeletionProof` (`B-301`), `Hold-DEK`, `mlock`-Vault (`B-202`), HPKE-Export, `ctx_emergency_wipe` und zweistufiges `verify-erased`. **Code-Widerspruch:** `KdfParams::DEFAULT` in `contextra-crypto` setzt `p_cost = 1`, während SPEC §9.1 für `Edge+` `p = 4` vorschreibt.

  

**Q2.1 Flash-FTL-Regress-Problem und Root-of-Erasure-Architekturen:** Wei et al. (_Reliably Erasing Data From Flash-Based Solid State Drives_, USENIX FAST 2011, S. 7 Tabelle 2, **Evidenz A**, _Übertragbar: ja — NAND-FTL-Out-of-Place-Updates gelten unverändert für heutige NVMe/eMMC-Medien_) extrahierten Rohdaten direkt von zerlegten Flash-Chips: Das FTL hielt bis zu 16 veraltete Kopien kleiner Dateien zurück, und sämtliche dateibasierten Überschreibverfahren ließen auf SSDs signifikante Reste bestehen (Dateisystem-Delete 4,3–91,3 %, DoD-7-Pass 0,01–4,1 %, Gutmann 0,8–4,3 %, Pseudozufalls-Overwrite 6,16–75,7 %). Analog dokumentiert die `cryptsetup`/LUKS2-FAQ ausdrücklich, dass das Überschreiben eines LUKS-Keyslots auf einer SSD wegen Wear-Leveling keinen garantierten Schutz bietet und abgetrennte Header oder Hardware-Token (TPM/Smartcard) empfiehlt (**Evidenz A**, _Übertragbar: ja_). Reardon, Basin und Capkun (_SoK: Secure Data Deletion_, IEEE S&P 2013, S. 301–315, **Evidenz A**, _Übertragbar: ja_) formalisieren dies als das **Schlüssel-Regress-Problem**: Kryptografisches Löschen verschiebt die physische Löschpflicht lediglich auf den Wurzel-Schlüssel.

  

Zur nachweisbaren Vernichtung von 32 Byte Schlüsselmaterial stehen auf eingebetteten Linux-Systemen vier Hardware-Mechanismen zur Verfügung:

  

1. **TPM 2.0 NV-Index (****`TPM2_NV_Write`** **/** **`TPM2_NV_UndefineSpace`****):** Ein diskretes oder Firmware-TPM verwaltet kleine NV-Slots in internem, direkt adressiertem Speicher ohne OS-sichtbares FTL. Das Überschreiben eines 32-Byte-`EpochKEK` überschreibt die alte Epoche im Security-Controller unmittelbar.
    
2. **eMMC / UFS RPMB (Replay Protected Memory Block):** Authentifizierte, schreibzählergeschützte Hardware-Partition auf gelötetem Flash (JEDEC-Standard; Linux-Kernel-Subsystem `drivers/misc/rpmb` seit Kernel 6.12, **Evidenz A**, _Übertragbar: ja auf ARM64/R0/R2_).
    
3. **Secure Element / HSM (PKCS#11):** Bietet dieselbe isolierte Epochen-Speicherung auf Industrie-Hardware ohne TPM.
    
4. **NVMe Sanitize (****`0x04`** **Crypto Erase /** **`0x02`** **Block Erase), TCG Opal und eMMC Sanitize:** Wirken ausschließlich **laufwerks- oder namespace-weit** (bei eMMC zudem nur auf zuvor per `discard` ungemappte Bereiche, weshalb eine logische Löschung zwei Schritte erfordert) und hängen von der Vertrauenswürdigkeit der Laufwerksfirmware ab. Sie taugen für Geräte-Außerbetriebnahme oder `emergency_wipe`, nicht für granulare Art.-17-Subjektlöschungen im laufenden Betrieb.
    

Unter den bekannten Referenzarchitekturen scheiden **Ephemerizer** (Perlman 2005) und **FADE** (Tang et al.) wegen externer Key-Server gegen `INV-EGRESS-1` (Offline-Pflicht) aus. **Android FBE / Linux** **`fscrypt`** **v2** (`FS_IOC_REMOVE_ENCRYPTION_KEY`, Linux-Kernel-Dokumentation, **Evidenz A**, _Übertragbar: teilweise_) entfernt Master-Keys sauber aus dem Kernel-RAM und evictet ungenutzte Inodes, vernichtet jedoch weder Kopien des gewrappten Schlüssels auf Flash noch Schlüssel offener Dateien. Das geeignete Vorbild für Contextra ist **Apple Effaceable Storage / Secure Enclave** (Apple Platform Security, **Evidenz A**, _Übertragbar: ja als Architekturmuster_), übertragen auf offene Linux-Hardware als **Forward-Secure Key Evolution im TPM-NV / RPMB**: Der Hardware-Slot hält lediglich einen 32-Byte-`epoch_kek` plus 8-Byte-`epoch`. Beim Widerruf eines Subjekts erzeugt Contextra `epoch_kek_{e+1}`, schreibt die bereinigte `keys/subjects.{e+1}.kdb` atomar auf Platte (`fsync` + `sync_dir`), überschreibt erst danach den Hardware-Slot atomar auf `(e+1, epoch_kek_{e+1})` und entfernt schließlich `subjects.{e}.kdb`. Crash vor dem Hardware-Write lässt Epoche `e` intakt (idempotenter Retry); ab dem Hardware-Write sind **sämtliche alten Flash-FTL-Kopien, ext4-Journals, CoW-Snapshots und Offline-Backups von** **`subjects.kdb`** **irreversibel unlesbar**!

  

**Empfohlene Root-of-Erasure je Profil:**

  

- **`Regulated`****:** Pflicht **TPM 2.0 NV-Index** (oder dediziertes Secure Element / eMMC-RPMB) für 32-Byte-`EpochKEK` + `mlock`-Vault + getrennter Offline-Recovery-Slot (nur im Tresor). Ohne Hardware-Root lehnt `Regulated` den Start fail-closed ab (`PolicyViolation`) oder stuft den Nachweis explizit ab.
    
- **`Edge`****:** Empfohlen **eMMC-RPMB** (auf Jetson/ARM64) oder **TPM 2.0 NV**; Fallback auf Datei-`subjects.kdb` mit ausdrücklicher Kennzeichnung `hardware_root_backed = false`.
    
- **`Standard`** **/** **`Micro`****:** Datei-`subjects.kdb` unter Argon2id-KEK (auf `Micro` ohne TPM-Pflicht); klare Garantiegrenze, dass Chip-Off-FTL-Forensik auf demselben Medium nicht abgedeckt ist.
    

**Q2.2 Beweiswert des Ed25519-****`DeletionProof`****, Normen und Behördenpraxis:** Im Bedrohungsmodell „Prover = Betreiber“ (selbst mit TPM-gebundenem Signaturschlüssel) bescheinigt ein Ed25519-`DeletionProof` exakt drei Eigenschaften: (1) Authentizität und Nichtabstreitbarkeit der Lösch-Erklärung durch genau diese Instanz, (2) kryptografische Bindung an die Ergebnisse der internen `LayerScanner`-Prüfung und (3) bei Verankerung in einem append-only **Merkle-Transparenzlog nach RFC 9162** (Certificate Transparency, **Evidenz A**, _Übertragbar: ja_) die Manipulations- und Lösch-Erkennbarkeit der gesamten Audit-Historie. Er beweist **nicht**, dass der Betreiber vor dem Löschen keine unprotokollierte Zweitkopie erstellt hat (Garg et al., `2002.10635`, 2020; Zatona 2026). _Proofs of Secure Erasure_ (Perito & Tsudik, ESORICS 2010, S. 643–662, **Evidenz B**, _Übertragbar: nein_) erfordern eine exakt bekannte Gesamtspeichergröße und Vollüberschreiben mit Zufallsbytes — auf mehrgigabytegroßen Host-SSDs für selektive Art.-17-Löschungen technisch unanwendbar.

  

Für die aufsichtsrechtliche Praxis (keine Rechtsberatung, Verweis auf Primärtexte) liefern fünf aktuelle Dokumente klare Maßstäbe: Der **EDPB CEF 2025 Report on the Right to Erasure** (angenommen 10.02.2026, veröffentlicht 18.02.2026; 32 Aufsichtsbehörden, 764 Verantwortliche, **Evidenz A**, _Übertragbar: ja_) hebt in Issue 6 (_Deletion of personal data in the context of back-ups_, S. 20–22) hervor, dass die Hälfte der Behörden systematische Mängel bei Backups fand; ein reines Schlüsselvernichtungs-Zertifikat ohne Prozess- und Verifikationsbeleg genügt nicht, während verschlüsselte Backups + dokumentierte Haltefristen + datensparsames Nachlöschregister beim Restore als Best Practice gelten. **NIST SP 800-88 Rev. 2** (_Guidelines for Media Sanitization_, 26.09.2025, **Evidenz A**, _Übertragbar: ja_) trennt streng zwischen **Verification** (technische Prüfung) und **Validation** (organisatorische Freigabe) und stuft **Cryptographic Erase** (§ 3.1.2) als _Purge_ nur ein, wenn Daten nie unverschlüsselt auf dem Medium lagen und **alle Kopien** des Schlüssels vernichtbar sind. **DIN EN ISO/IEC 27555:2025-09** (ersetzt DIN 66398:2016-05, Early Revision 2026 aktiv, **Evidenz A**, _Übertragbar: ja_) strukturiert Löschklassen, Vorhaltefristen und Aussetzen der Löschung (`Restricted`). In Deutschland verlangen **BSI IT-Grundschutz CON.6** (Edition 2023, CON.6.A1 und CON.6.A12), **DSK Kurzpapier Nr. 11** / **BfDI**, **BayLfD** und **CNIL** ein dokumentiertes Löschkonzept, verschlüsselte Sicherungen und nachvollziehbare Löschprotokolle.

  

**Q2.3 Crypto-Shredding für abgeleitete Indizes:** Chakraborttii et al. (_Ghost Vectors_, `2606.18497`, Juni 2026, **Evidenz C**, _Übertragbar: ja_) zeigten, dass soft-gelöschte Embeddings aus Roh-HNSW-Dateien mit > 0,999 Kosinus-Ähnlichkeit ausgelesen werden können und selbst unter SQ8/PQ32 noch 78–93 % der Text-Rekonstruktionsqualität erhalten bleiben. Da geteilte Indizes (Postings, SQ8, HNSW, `RelationIndex`) nur mit dem `Store-DEK` verschlüsselt sind, bleiben gelöschte Einträge in _historischen Backups_ dieser Indexdateien entschlüsselbar. Eine Per-Subject-Segmentierung explodiert bei tausenden Betroffenen in Latenz und RAM. Dagegen bietet **SISA-artiges Kohorten-Sharding** (nach Bourtoule et al., IEEE S&P 2021, **Evidenz A**, _Übertragbar: teilweise_) über S = 16 Hash-Kohorten (`blake3(subject_id) % 16`) mit eigenem `Cohort-DEK` in `subjects.kdb` einen praxistauglichen Kompromiss: Bei `erase_subject` wird nur 1/16 des Index (6,25 %) physisch neu aufgebaut und unter einem frischen `Cohort-DEK'` verschlüsselt, während der alte `Cohort-DEK` über den TPM-NV-Epoch-Switch geschreddert wird. Im Such-Hot-Path entsteht keinerlei Subject-DEK-Entschlüsselung; die Kosten liegen bei ca. +10–15 % Suchlatenz (16 kleinere Sub-Segmente) und +15–25 % Graph-RAM. Für Release 1.0 bleibt der physische Segment-Rewrite + Betriebsvorgabe (Index-Segmente vom Backup ausschließen, da aus kanonischen Payloads rebuildbar); 16-Kohorten-DEK-Sharding folgt als Opt-in in Release 1.1 für `Regulated`.

  

**Q2.4** **`B-500`** **(Beibehaltener** **`doc_key`** **im Katalog nach** **`Purged`****):** Ein nach `Purged` gespeicherter `doc_key` (z. B. Kundennummer oder Dateiname) ermöglicht direkte Re-Identifikation und Membership Inference. Auch ein deterministischer Hash oder gekürzter HMAC ohne vernichtbaren Schlüssel gilt nach **EDPB Guidelines 01/2025 on Pseudonymisation** (16.01.2025, **Evidenz A**, _Übertragbar: ja_) weiterhin als personenbezogen, solange Wörterbuch- oder Linkability-Angriffe möglich sind. Da der einzige Zweck der Aufbewahrung der ABA-Schutz für `ExpectedVersion::Exactly(v)` ist, empfiehlt sich der **vollständige Verzicht**: Wird die Dokument-OCC-Version direkt als die global streng monotone **`CommitSeq`** **der letzten Dokument-Mutation** definiert, kann eine spätere Neuanlage unter demselben `doc_key` niemals eine historische Version `v` wiederholen. Der `doc_key` wird bei `Purged` damit restlos aus dem Katalog getilgt.

  

**Q2.5 Existenz-Seitenkanäle:** Timing-Unterschiede (schnelles `NotFound` vs. langsamer Segment-Rewrite) und `df`- bzw. Dateigrößen-Sprünge an `subjects.kdb` verraten unprivilegierten Beobachtern frühere Existenz. Wirksame Gegenmaßnahmen sind: (1) `erase` liefert synchron ein konstantes Job-Ticket (keine frühe Existenz-Auskunft an unprivilegierte Aufrufer), (2) `keys/subjects.kdb` wird auf feste **64-KiB-Blöcke gepaddet**, und (3) Segment-Rewrites laufen zeitlich geglättet im Bündelungsfenster (`D-99`). Gegen privilegierte Root-Beobachter mit `blktrace` bleiben Block-I/O-Muster prinzipiell messbar und werden als Grenze dokumentiert.

  

**Q2.6 Kryptografie-Bewertung (AES-256-GCM-SIV, Key-Commitment, Audit-Stand, Argon2id, TPM2):** AES-256-GCM-SIV (RFC 8452) leitet pro Nonce frische AES- und POLYVAL-Unterschlüssel ab und eliminiert den katastrophalen GHASH-Schlüsselbruch von AES-GCM. Bei Q = 2³⁰ Nachrichten und 96-Bit-Zufallsnonces liegt die Kollisionswahrscheinlichkeit bei Q²/2⁹⁷ ≈ 2⁻³⁷ (≈ 7,3 × 10⁻¹²); da `aead.rs` zudem eine zufällige 96-Bit-Basis mit einem 64-Bit-Atomzähler kombiniert, ist die 2³⁰-Rotationsgrenze konservativ und belastbar (**Evidenz A**, _Übertragbar: ja_). Allerdings sind AES-GCM und AES-GCM-SIV **nicht key-committing**: Len et al. (_Partitioning Oracle Attacks_, USENIX Security '21, **Evidenz A**, _Übertragbar: teilweise_) zeigten Multi-Key-Kollisionen gegen passwortgeschützte Container. Contextra benötigt daher für `keys.hdr` und `subjects.kdb` zwingend **Key-Commitment** (umsetzbar ohne Cipher-Wechsel über einen 32-Byte-Tag `BLAKE3-keyed(kek, "CTX-COMMIT-V1" |

  

| nonce |

| aad |

| aead_tag)` im Container-Header).

  

Hinsichtlich des **Audit-Stands der Rust-Crates** warnt die Dokumentation von RustCrypto `aes-gcm-siv` ausdrücklich: _„No security audits of this crate have ever been performed“_ und schließt Prozessoren mit variabler Multiplikationszeit aus (**Evidenz A**, _Übertragbar: ja_). Während `aes-gcm`/`chacha20poly1305` (NCC Group, Feb. 2020 — ältere Versionen vor AVX2/ARM-Backends) und `curve25519-dalek` 1.x (Quarkslab 2020) geprüft wurden, ist für `aes-gcm-siv` die Erzwingung von Hardware-AES-NI / ARMv8-CE (schließt S-Box-Cache-Timing aus), die komplette **Project-Wycheproof-Testsuite** (103 Vektoren für AES-256-GCM-SIV) im CI sowie ein Dritt-Audit vor `Regulated`-Zertifizierung zwingend. Bei **Argon2id** entsprechen SPEC-Profile (`Micro: 19 MiB, t=3, p=1`; `Edge+: 64 MiB, t=3, p=4`) dem OWASP-Minimum (19 MiB, t=2, p=1; Stand Nov. 2026) und RFC 9106 Second Recommended (64 MiB, t=3, p=4) — der Code-Bug `KdfParams::DEFAULT.p_cost = 1` muss für `Edge+` auf `4` korrigiert werden. Bei **TPM2 Signed-PCR-Policies (****`systemd-pcrlock`****)** reduziert die `fwupd`-Integration geplante Firmware-Lockouts, doch gilt `systemd-pcrlock` 2026 in der Praxis bei unerwarteten Secure-Boot-/UEFI-Updates weiterhin als nicht lockout-frei; der Offline-Recovery-Slot bleibt daher unverzichtbar, darf aber niemals lokal auf dem Gerät gespeichert werden.

  

**Q2.7 Realistische Garantie von** **`ctx_emergency_wipe`****:** Ein zuverlässiger Notfall-Wipe stoppt zuerst alle aktiven Schreiber deterministisch über `CancellationToken` und `RANK_FLUSH_MUTEX` (verhindert das Race, dass ein Schreiber nach dem Wipe noch mit einem RAM-DEK committet), nullt alle `mlock`-Schlüsselpuffer, evictet die TPM-Handles, löscht bzw. überschreibt den TPM-NV-`EpochKEK` und entfernt `keys.hdr` (inkl. Offline-Recovery-Slot) sowie `subjects.kdb`. Die Garantie gilt vollständig nur dann, wenn der externe Papier-/Tresor-Recovery-Key nicht länger einen auf alten Flash-Kopien liegenden `Store-DEK` öffnen kann — also bei aktivem TPM-NV-Root oder anschließendem NVMe-/eMMC-Hardware-Sanitize.

  

**Garantiematrix (Medium × Mechanismus × Stufe):**

  

|**Ebene / Medium**|**Physischer Rewrite (`Purged`)**|**Software-`subjects.kdb` (ohne TPM)**|**TPM-2.0-NV / RPMB `EpochKEK` + `subjects.kdb`**|**NVMe / eMMC Hardware-Sanitize**|
|---|---|---|---|---|
|Aktive Dateien in `data_dir` (Payloads)|**bewiesen**|**bewiesen**|**bewiesen**|**bewiesen** (gesamt)|
|Aktive Index-Dateien (`CSG2`/HNSW/Graph)|**bewiesen**|nicht gewährleistet (`Store-DEK`)|**bewiesen** (mit 16-Kohorten-DEK) / sonst Rewrite|**bewiesen** (gesamt)|
|ext4-Journal (`jbd2`) & CoW-Snapshots|nicht gewährleistet|nicht gewährleistet (FTL/Journal-Kopie)|**bewiesen** (Payloads; alter `EpochKEK` weg)|**bewiesen** (gesamt)|
|SSD-/eMMC-FTL-Reserveblöcke|nicht gewährleistet|nicht gewährleistet|**bewiesen** (Payloads) / plausibel (mit Kohorten)|**plausibel** (firmwareabhängig)|
|Externe Daten-Backups (ohne Key-Medium)|nicht gewährleistet|**bewiesen** (nur ohne Backup von `subjects.kdb`)|**bewiesen** (selbst _mit_ altem Backup von `subjects.kdb`)|nicht anwendbar|
|Prozess-RAM / Swap / Core-Dumps|nicht gewährleistet|plausibel (`mlock` + `ZeroizeOnDrop` + `PR_SET_DUMPABLE=0`)|plausibel (`mlock` + `ZeroizeOnDrop`)|nicht anwendbar|

**Zulässige Produktaussage (verbindliche Formulierung der Garantiegrenze):**

  

> _„Contextra entfernt personenbezogene Payloads und abgeleitete Indexeinträge vollständig und strukturell verifiziert aus allen aktiven Dateien im Datenverzeichnis (__`verify-erased`_ _Stufe 1+2). Gegenüber Flash-FTL-Reserveblöcken, Dateisystem-Journals und getrennten Daten-Backups erreicht Contextra kryptografische Unzugänglichkeit nach NIST SP 800-88 Rev. 2 (Purge) und DIN EN ISO/IEC 27555:2025 ausschließlich durch Subject-DEK-CryptoShred unter einer Hardware-Root-of-Erasure (TPM 2.0 NV-Index oder eMMC-RPMB) im Profil_ _`Regulated`__; ohne Hardware-Root schützt das Verfahren nicht gegen forensische Chip-Off-Analysen desselben Flash-Mediums. Der Ed25519-__`DeletionProof`_ _attestiert Integrität und Vollständigkeit der systeminternen Lösch- und Verifikationsschritte des Betreibers innerhalb eines RFC-9162-Audit-Logs; er kann technisch nicht ausschließen, dass Daten vor dem Löschzeitpunkt außerhalb von Contextra kopiert wurden.“_
> 
>   

#### c) Optionenmatrix

|**Option**|**Korrektheitsgarantie**|**RAM**|**Latenz (`erase_subject`)**|**Komplexität (LOC)**|**Determinismus**|**Lizenz**|**Reife**|
|---|---|---|---|---|---|---|---|
|**O1: TPM-NV/RPMB-****`EpochKEK`** **+** **`subjects.kdb`** **(2-Slot) + Key-Commitment +** **`CommitSeq`****-OCC + RFC-9162-Log**|**Bewiesen** für Payloads gegen FTL/Backups (mit TPM/RPMB); 0 `doc_key`-Reste|+2 MiB (`mlock`)|~5–15 ms|~1.800 LOC|100 % (`KeyMaterialSource`)|MIT/Apache-2.0 (`tss-esapi` Apache-2.0)|Hoch|
|**O2: O1 + 16-Kohorten-DEK-Sharding für** **`CSG2`****-Indizes**|Zusätzlich **bewiesen** für Index-Backups/FTL|+8–15 MiB|+10–15 % Suche; 1/16 Rebuild|~3.200 LOC|100 %|Eigen|Mittel|
|**O3: Nur Datei-basiertes** **`subjects.kdb`** **ohne TPM-NV (aktueller SPEC-Stand)**|**Regress-Lücke** auf Flash-FTL & Journal|+1 MiB|~2 ms|~900 LOC|100 %|Eigen|Mittel|

#### d) Empfehlung mit Begründung und Verwerfungsgründen

**Empfehlung: Option O1 für Release 1.0** und **Option O2 als** **`Regulated`****-Opt-in in Release 1.1** (schärft `D-203`). Nur eine Hardware-Root-of-Erasure (TPM-NV / RPMB) bricht das von Wei et al. und Reardon et al. belegte Flash-FTL-Regress-Problem und erfüllt NIST SP 800-88 Rev. 2 § 3.1.2 ohne zirkuläre Annahmen. **O3** wird für `Regulated` verworfen, da es gegen forensische Flash-Analysen ungedeckt bleibt.

  

#### e) Rust-Umsetzungsskizze

Zielcrates: `contextra-ports` (Ring 0), `contextra-crypto` (Ring 0, `#![forbid(unsafe_code)]`), `contextra-sys` (Ring 0, Unsafe-Insel 1 für `mlock`).

  

```rust
// crates/contextra-ports/src/root_of_erasure.rs (Ring 0, #![forbid(unsafe_code)])
use contextra_types::Result;

/// Hardware-Root-of-Erasure für den 32-Byte-EpochKEK (schließt Flash-FTL-Regress).
pub trait EpochRootStore: Send + Sync {
    /// Liest aktuelle Epoche und 32-Byte-Root-Key in einen Zeroizing-Puffer.
    fn load_current(&self) -> Result<(u64, [u8; 32])>;
    /// Überschreibt den Hardware-Slot atomar (TPM2_NV_Write / RPMB Authenticated Write).
    fn advance_epoch(&self, expected_epoch: u64, next_epoch: u64, next_root: &[u8; 32]) -> Result<()>;
    /// Vernichtet den Slot unwiderruflich (für `ctx_emergency_wipe`).
    fn destroy_root(&self) -> Result<()>;
    /// Ehrliches Flag für DeletionProofV4 (keine falsche Hardware-Behauptung).
    fn hardware_backed(&self) -> bool;
}

// crates/contextra-crypto/src/proof.rs (Ring 0, Zero-Panic)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeletionProofV4 {
    pub proof_version: u16,            // 4
    pub erasure_id: [u8; 16],
    pub target_commitment: [u8; 32],   // BLAKE3-keyed(audit_salt, target) — kein Klartext
    pub hardware_root_backed: bool,    // true nur bei TPM-NV / RPMB
    pub pending_graph_ops: u64,        // Invariante: zwingend == 0 (INV-DELETE-1)
    pub layer_witness_root: [u8; 32],  // Merkle-Wurzel aller LayerWitness-Digests
    pub audit_log_index: u64,          // Position im RFC-9162-Audit-Merkle-Log
    pub audit_tree_head: [u8; 32],
    pub ed25519_signature: [u8; 64],
}
```

**Fehlerpfade (Zero-Panic):** Scheitert `advance_epoch`, bleibt `subjects.{e}.kdb` unberührt und der Widerruf liefert typisiert `ContextraError::Crypto` (idempotent wiederholbar); erst nach `Ok(())` wird `subjects.{e}.kdb` entfernt. Alle Schlüsseltypen verzichten auf `Clone`/`Serialize` und tragen `ZeroizeOnDrop` (erzwungen durch `arch-tests::check_schluesseltypen`).

  

#### f) Abnahmetests und Messprotokoll (Gate A-7)

1. **Wycheproof- & Key-Commitment-Gate:** 103/103 AES-256-GCM-SIV-Vektoren grün plus Partitioning-Oracle-Test auf `keys.hdr` und `subjects.kdb` (100 % Ablehnung bei Multi-Key-Kollisionskonstruktion).
    
2. **Flash-Regress-Simulation (****`swtpm`****):** Vollständiger Verzeichnis-Snapshot _vor_ `erase_subject` → Widerruf gegen `swtpm`-TPM2-NV-Emulator → Entschlüsselungsversuch des alten Snapshots inkl. alter `subjects.kdb` unter neuem TPM-NV-Zustand → **0 % entschlüsselbar**.
    
3. **Zweistufiges** **`verify-erased`** **&** **`Hold-DEK`****:** 50 `Purged`-Subjekte + 10 `LegalHold`-Subjekte → 0 Reste für `Purged` (Exit 0), `Hold-DEK`-Daten bleiben lesbar (`Restricted`, Exit 10), Positiv-Kontroll-Canary wird 100 % erkannt, 0 `doc_key`-Reste im Katalog (`B-500`).
    
4. **Externer Verifier (****`verify-proof`****):** Unabhängiges CLI prüft 100 `DeletionProofV4`-Artefakte inkl. RFC-9162-Consistency-Proofs (Exit 0 bei gültig, Exit 8 bei Einzelbit-Manipulation).
    

#### g) Risiken und Restunsicherheit

Der fehlende Dritt-Audit von RustCrypto `aes-gcm-siv` und `argon2` stellt bei BSI-/ISO-Kundenaudits ein formales Risiko dar und sollte vor `Regulated`-GA extern auditiert werden. Auf Zielsystemen ohne TPM 2.0 oder eMMC-RPMB bleibt die FTL-Restkopie-Grenze physikalisch unaufhebbar und muss im `DeletionProof` (`hardware_root_backed = false`) offengelegt werden.

  

#### h) Folgen für Backlog-IDs und Formateinfluss

- **Ändern:** `B-300` (`EpochRootStore`-Port + TPM2-NV/RPMB + 2-Slot-Switch + 64-KiB-Padding), `B-301` (`DeletionProofV4` + RFC-9162-Audit-Log), `B-302` (`KdfParams::DEFAULT.p_cost` von `1` auf `4` korrigieren), `B-500` (auf `CommitSeq`-OCC ohne `doc_key`-Retention umstellen).
    
- **Neu:** `B-305` (P2: BLAKE3-Key-Commitment in `keys.hdr`/`subjects.kdb` + Wycheproof-CI-Gate), `B-306` (P3/1.1: Optionales 16-Kohorten-DEK-Sharding für `CSG2` in `Regulated`).
    
- **Formateinfluss:** **Kein Bruch von** **`STORE_FORMAT = 8`** (`subjects.kdb` ist separates Schlüsselmedium; `keys.hdr` nutzt `CKH2` mit Key-Commitment bei Lesekompatibilität zu `CKH1`).
    

---

### P3 · Ressourcenprofil und Existenzberechtigung des Eigenbau-Stores (Tier 1)

#### a) Kernaussage

Die gemessenen 1.064 MiB RSS bei 100k×384d beruhen nicht auf einer prinzipiellen Schwäche des LSM-Eigenbaus, sondern auf einer **dreifachen Vektorhaltung** (`FlatIndex.raw` + `FlatIndex.codes` + `HnswNode.vector: F32`), unkomprimierten In-Memory-Postings/`ViewAccumulator`-Strukturen und glibc-Arena-Fragmentierung. Da ein Vollwechsel auf SQLite+FTS5+`sqlite-vec` an 8-Thread-Suchlatenz (p99 = 3.131 ms), gefilterter ANN-Suche, Fristenabbruch und physischer Segmentlöschung scheitert, empfiehlt sich ein **bedingter Weiterbau mit hartem 6-Wochen-Stop-Loss-Gate** (≤ 384 MiB Prozess-RSS, ≤ 512 MiB cgroup-Peak, ≤ 1,5 s Kaltstart) und vordefiniertem **Hybrid-Fallback (****`redb`** **+ eigene** **`CSG2`****/Erasure-Schicht)** bei Zielverfehlung.

  

#### b) Stand der Technik mit Quellen

**Ist-Zustand und Code-Widerspruch:** `results.json` belegt 1.064 MiB RSS (HWM 1.083 MiB) und 142 Docs/s bei 100k×384d gegenüber 7,9 MiB SQLite-Prozess-RSS, 34,5 ms Kaltstart, 151 Docs/s und 3.131 ms 8T-p99-Suche (**Verifiziert**). **Widerspruch zwischen SPEC/Prompt und Code:** In `crates/contextra-store/src/sstable/block_cache.rs` ist **`S3FifoCacheBackend`** (Yang et al., SOSP '23, 6.594 Traces, bis zu 72 % niedrigere Miss-Ratio und 46 % weniger Cache-Bedarf als LRU) mit `DetMap`/`DetSet` **bereits implementiert und verifiziert** (`B-501` Teil 1); ein `SieveCacheBackend` existiert im Code nicht (**Statisch geprüft**). Offen sind dagegen `O_DIRECT` + `AlignedBuffer` (`B-201`), `MemoryGovernor`, Delta-Kaltstart (`B-43d/e`) und `upsert_batch` (`B-751`) (**Statisch geprüft**).

  

**Q3.1 Erklärung der ≈ 900 MiB RSS-Lücke, Allokatoren und Systemreferenzen:** Die Signaturanalyse (Dateien 03, 04, 05, 08) und das Komponentenmodell schlüsseln die 1.064 MiB eindeutig in vier Blöcke auf:

  

1. **Dreifache Vektorhaltung (~370–520 MiB):** `FlatIndex::Page` speichert `raw: Vec<f32>` (146,5 MiB) und `codes: Vec<u8>` + `Sq8Params` (38,15 MiB) parallel (`B-350`, **Statisch geprüft**). Ab 20.000 Vektoren (`HNSW_MIN_VECTORS = 20_000` in `apply/views.rs`) baut `BuildJob` zudem einen `HnswIndex`, dessen `HnswNode.vector: VectorData::F32` (Datei 03) **nochmals 146,5 MiB** **`f32`****-Rohvektoren** plus ~20–35 MiB Graph-Arena kopiert — während des Rebuilds existieren alte und neue Graph-Generation temporär nebeneinander!
    
2. **Unkomprimierter In-Memory-Textindex und** **`ViewAccumulator`** **(~150–320 MiB):** 100k Chunks × ~1,3 KB erzeugen mit deutschem Decompounding rund 100 eindeutige Postings/Chunk (10 Mio. Postings). Unkomprimierte `TextView`-Listen belegen ~80–160 MiB; beim Segment-Flush/-Laden baut `ViewAccumulator` (`csg2.rs`) zusätzlich eine verschachtelte `BTreeMap<String, BTreeMap<ChunkSlot, u32>>` auf, die mit 32–48 B Knoten-Overhead kurzzeitig **320–480 MiB Peak-Heap** erzeugt.
    
3. **LSM-MemTables, S3-FIFO-Cache, Metadaten & Runtime (~100–160 MiB):** Active + Immutable `MemTable`, Block-Cache, `MetadataIndex`, `VisTable` und Benchmark-Runtime.
    
4. **glibc-****`ptmalloc2`****-Fragmentierung und Cross-Thread-Freeing (~150–250 MiB Retention):** glibc erstellt unter Multi-Thread-Last (Tokio + Rayon + `spawn_blocking`) mehrere Arenen und gibt freigegebenen Speicher unterhalb der dynamischen `mmap`-Schwelle (bis 32 MiB) nicht zurück, solange ein einziges lebendes Objekt am Arena-Ende liegt (**Evidenz A**, _Übertragbar: ja_). Cross-Thread-Freeing (Allokation im `spawn_blocking`-HNSW-Build, Freigabe im Hauptthread) vergrößert die Retention selbst unter jemalloc um Faktor 1,97×; Transparent Huge Pages (THP) verschärfen fragmentierte Seiten zusätzlich.
    

Beim **Allokatorvergleich** zeigen Praxisberichte ein differenziertes Bild: `mimalloc` (MIT) reduziert Fragmentierung und Multi-Thread-RSS auf x86_64 und ARM64 meist deutlich (ein Entwicklerbericht verweist auf ~50 % geringeres RSS gegenüber glibc), benötigt aber für niedrigen Leerlauf-RSS zwingend `-DMI_NO_ALIGNED_HINT=1` (verhindert nicht freigegebene 64-KiB-Page-Map-Tabellen je 512-MiB-Adressbereich, dokumentiert in `rust-glancer` Issue #268) sowie `mi_collect(true)` nach Index-Checkpoints. Als wichtiges **Gegenbeispiel** berichtet `pranitha.dev` (**Evidenz C**, _Übertragbar: ja_), dass `mimalloc` nach event-getriebenen Bursts ebenfalls Spitzen-RSS halten kann, bis neue Allokationen oder `mi_collect` die Seiten bereinigen, während `jemalloc` über Decay-Timer kontinuierlich zurückgibt (allerdings gilt `jemalloc` upstream 2025/2026 als weitgehend unbetreut). Die zwingende Diagnosekette auf R1 lautet daher: `dhat-rs` (Callsite-Spitzen), `heaptrack` / `bytehound` (100k-Lauf) und `/proc/self/smaps_rollup` (`Anonymous`, `Pss`, `AnonHugePages`).

  

**Referenzzahlen vergleichbarer Engines (100k × 384d):** **Qdrant** (Memory Tiers 1.19/1.20: Pinned SQ8 + Cold `f32` + HNSW `m=16`, **Evidenz B**, _Übertragbar: ja_) benötigt ~38,1 MiB SQ8 + ~16 MiB Graph + ~5,2 MiB ID-Tracker (52 B/Punkt) ≈ **60–85 MiB** Vektor-RAM. **Tantivy** (immutable Segmente + `mmap`, **Evidenz B**, _Übertragbar: teilweise_) arbeitet mit ~15–40 MiB Prozess-RSS und < 10–50 ms Startzeit, lagert aber Indizes im OS-Page-Cache aus. Eine Blog-Messung schätzt **LanceDB** (IVF-PQ + `mmap`) auf ~120 MiB RSS und **SQLite +** **`sqlite-vec`** auf ~50 MiB RSS (**Evidenz C/D**, _Übertragbar: teilweise — Page Cache zählt im cgroup-Limit mit_). **hnswlib/USearch/FAISS** belegen ~165–180 MiB (`f32`) bzw. ~55–65 MiB (SQ8-only, skaliert aus 1M-Benchmarks, **Evidenz B/C**), **pgvector** (`halfvec` HNSW) ca. 80–160 MiB pro 100k×384d (**Evidenz C**).

  

**Q3.2 Zielarchitektur-Vergleich (Edge ≤ 512 MiB / Micro ≤ 128 MiB bei Recall@10 ≥ 0,95):**

  

|**Verfahren**|**RAM @ 100k×384d (Vektor+Index)**|**RAM @ 1M×768d**|**Recall@10 (mit Top-3k-Rescore)**|**QPS (1T, 100k×384d, geschätzt)**|**Eignung für `Micro` / `Edge`**|**Evidenz & Übertragbarkeit**|
|---|---|---|---|---|---|---|
|**Flat/HNSW** **`f32`**|~162 MiB|~3,2 GiB|0,98–1,00|~2.000–4.000|Nur `Standard`|A · ja|
|**SQ8-in-RAM + Disk-****`f32`****-Rescoring + HNSW/NaviX**|**~53,4 MiB** (38,1 SQ8 + 15,3 Graph)|~900 MiB|**0,98–0,995** (ohne Rescore ~0,985)|~1.500–3.000|**Optimal für** **`Edge`** **(Flat-SQ8 in** **`Micro`****: 19,1 MiB @ 50k)**|A · ja|
|**4-bit Extended RaBitQ + Disk-Rescoring**|~35 MiB|~450 MiB|~0,97–0,99 (stark rescore-abhängig)|~1.200–2.500|Erst ab ≥ 500k oder d ≥ 768 lohnend (1.2)|B · teilweise|
|**1-bit Binary / RaBitQ + Rescoring**|~21 MiB|~180 MiB|< 0,90 bei d = 384 (starker Verlust < 512d)|~3.000+|**Ungeeignet bei d = 384**|B · nein bei d = 384|
|**PQ / OPQ (M = 48..96)**|~20–25 MiB|~150–250 MiB|~0,88–0,95|~1.000–2.000|Codebook-Drift bei Streaming-Updates|A · teilweise|
|**Matryoshka (MRL) 256d + SQ8**|~40 MiB|~360 MiB|~0,96–0,98 (modellabhängig)|~2.000–3.500|Stark bei MRL-Modellen (Nomic v2, Qwen3)|B · teilweise (modellabhängig)|
|**DiskANN (Vamana) + SQ8/PQ**|~45–55 MiB|~500 MiB|0,95–0,98|~300–1.000 (NVMe)|Erst ab ≥ 500k sinnvoll (1.2)|A · teilweise|
|**SPANN (IVF on Disk)**|~50 MiB (Min. 30 % RAM-Ratio)|~1,0 GiB|0,95|~200–600|Rand-Duplikation erschwert Art.-17-Löschen|B · nein|
|**IVF-Flat +** **`mmap`**|~15 MiB RSS (+150 MiB Page Cache)|~100 MiB RSS|0,95–0,98|~500–1.500|Verletzt `D-196` (SIGBUS, UMA-OOM)|A · nein (`Edge`/`Regulated`)|

**Exaktes Komponenten-RAM-Budgetmodell:** Für N Chunks der Dimension d, HNSW-Grad M (M = 0 in `Micro`) und u ≈ 100 eindeutige Postings je Chunk (Delta-Varint ≈ 3,5 B/Posting) gelten die exakten Teilbudgets:

  

$$R_{\text{vec}} = N \cdot (d + 16)\text{ B}, \qquad R_{\text{graph}} = N \cdot (8M + 32)\text{ B}\ (\text{für } M > 0), \qquad R_{\text{vis+meta}} = N \cdot 44\text{ B}$$

$$R_{\text{text, ram}} = \begin{cases} N \cdot 3{,}5\,u\text{ B} & \text{Edge/Standard (komprimierte Postings im RAM)} \\ 0 & \text{Micro (Postings blockweise aus } \text{CSG2} \text{ über S3-FIFO)} \end{cases}$$

$$R_{\text{total}} = R_{\text{vec}} + R_{\text{graph}} + R_{\text{vis+meta}} + R_{\text{text, ram}} + R_{\text{memtable}} + R_{\text{s3fifo}} + R_{\text{compact\_peak}} + R_{\text{runtime}}$$

Damit ergeben sich für **Edge (100k × 384d, M = 16)** exakt 38,15 + 15,26 + 4,20 + 35,0 + 64,0 + 64,0 + 48,0 (Compaction-Peak) + 35,0 = **303,6 MiB Steady-State bzw. 351,6 MiB Peak** (sicher unter 0,88 · 512 = 450,6 MiB). Für **Micro (50k × 384d, M = 0)** ist entscheidend, dass der Textindex **nicht** im RAM gehalten wird (~41 MiB), sondern blockweise über `O_DIRECT` + `S3-FIFO` (16 MiB) gelesen wird — dann sinkt der Peak auf 19,07 + 0 + 2,10 + 0 + 8,0 + 16,0 + 16,0 + 20,0 = **81,2 MiB** (sicher unter 0,88 · 128 = 112,6 MiB).

  

**Q3.3 Kaltstart ≤ 2 s (Ziel ≤ 500 ms):** Der gegenwärtige Engpass (Drift #6) ist `ManifestState::restorable_views_seq()` in `manifest/state.rs`: Sobald `artifacts_seq < applied_seq`, verwirft Contextra sämtliche persistierten `CSG2`-Segmente und erzwingt einen O(N)-Vollaufbau. Die Lösung folgt dem bewährten **Immutable-Segment + WAL-Delta-Muster** von Lucene, Tantivy und Qdrant (**Evidenz A**, _Übertragbar: ja_): Beim Öffnen wird stets die konsistente `CSG2`-Kette bis `artifacts_seq` geladen (inkl. persistierter `VisTable` und `MetadataIndex`, `B-517`) und ausschließlich das kleine WAL-Delta `(artifacts_seq, applied_seq]` nachgespielt (< 50 ms). Entscheidend ist dabei **SQ8-Direct-Load**: `Csg2Reader::open` validiert Header, Footer und BLAKE3 in O(1), und beim Start werden nur `VisTable` (2,3 MiB), `MetadataIndex` (2 MiB) sowie die **SQ8-Region** (38,1 MiB) sequenziell gelesen — die 146,5 MiB `f32`-Region bleibt cold auf Platte! Zusammen mit einem persistierten `HNSW v4`-Topologie-Snapshot (`OpenMode::Fast`) sinkt der Kaltstart auf **~150–350 ms (NVMe)** bzw. **~500–900 ms (eMMC)**. Crash-Konsistenzbedingung: Jedes Index-Artefakt trägt `artifacts_seq`, `analyzer_fp` und `blake3_prefix` im Manifest; bei jeder Abweichung fällt genau diese Schicht fail-safe auf Replay zurück.

  

**Q3.4 Make-vs-Buy (Ehrliche Entscheidungsmatrix):**

  

|**Backend-Option**|**Belegte Crash-Safety-Historie**|**RAM (100k×384d, inkl. Cache)**|**Wartungsaufwand**|**Determinismus (`Clock`/`Rng`/`Vfs`)**|**Physisches Löschen & Subject-DEK**|**Pre-Scope & Fristenabbruch**|**Lizenz & Risiko**|
|---|---|---|---|---|---|---|---|
|**Eigenbau (****`contextra-store`****) nach Fix**|Mittel (jung; `B-511` offen)|~304–352 MiB|Hoch (1–2 FTE dauerhaft)|**100 %** (nativ)|**100 %** (Segment-Rewrite + `verify-erased`)|**100 %**|Eigen (AGPL+OEM)|
|**Hybrid:** **`redb`** **(oder SQLite-WAL) für Records/Katalog + eigene** **`CSG2`****/SQ8/BM25/Erasure**|**Sehr hoch** (CoW-B-Tree / SQLite)|~220–280 MiB|Mittel (~0,5 FTE)|Hoch (`redb::StorageBackend`)|Sehr gut (eigene `CSG2`-Rewrites + `SECURE_DELETE`)|**100 %** (Suchkern bleibt eigen)|MIT/Apache + Eigen|
|**SQLite + FTS5 +** **`sqlite-vec`** **(Vollwechsel)**|**Sehr hoch**|~120–180 MiB (cgroup inkl. Page Cache)|Niedrig|Niedrig (C-Interna)|Schwach (B-Tree Free-Pages; `VACUUM` teuer)|**Scheitert** (8T p99 = 3.131 ms, kein Filter-ANN)|Public Domain + MIT|
|**LMDB /** **`heed`**|Hoch (2 Meta-Pages)|Niedrig (**zwingend** **`mmap`**)|Niedrig|Niedrig|Schwach (`mmap` SIGBUS, CoW-Freelist)|Nur KV|OpenLDAP|
|**`redb`** **(Pure Rust, allein)**|Hoch (CoW-B-Tree)|~60–120 MiB|Niedrig|Mittel (`StorageBackend`)|Mittel (Ein-Datei-CoW)|Nur KV|MIT/Apache-2.0|
|**`fjall`** **(Pure Rust LSM)**|Mittel (jung, 2.0 seit 2024)|~80–150 MiB|Niedrig|Mittel|Mittel (kein Erasure-Journal)|Nur KV|MIT/Apache-2.0|
|**`sled`**|**Mangelhaft** (unmaintained)|Hoch|N/A|Nein|Nein|Nein|**Ausgeschieden**|
|**RocksDB (****`rust-rocksdb`****)**|**Sehr hoch**|~150–250 MiB|Mittel (C++-Build, 8,5 MB Bin)|Mittel|Mittel (`CompactRange` teuer)|Nur KV|Apache-2.0 / GPLv2|
|**Tantivy +** **`usearch`**|Hoch (Segmente)|~100–160 MiB|Mittel|Mittel (C++ `usearch`)|Mittel (kein Subject-DEK-WAL)|Gut (kein Fristenabbruch in `usearch`)|MIT / Apache-2.0|
|**LanceDB / DuckDB**|Hoch (OLAP/Columnar)|~120–200 MiB|Mittel|Niedrig|Schwach (Object-Store-/OLAP-Design)|Schwach für Einzel-Obs-Commits|Apache-2.0 / MIT|

Der **verteidigbare Differenzierungskern** von Contextra liegt _nicht_ in einem weiteren generischen LSM-KV-Store, sondern im integrierten Dual-Purpose-Verbund aus (1) atomarer, crash-sicherer physischer Löschung + Subject-DEK-CryptoShred über alle Schichten (`ErasureLayer` `c1`–`c7`), (2) Pre-Scope-Hybridsuche (RoaringBitmap + SQ8-Crossover + NaviX/RACORN + deutsches Decompounding) und (3) Physical-AI-Fristenabruf + lock-freiem `try_observe`.

  

**Q3.5 Fairer Benchmark und Neufassung der Entscheidungsregel:** Die alte `storebench`-Regel (a) _„RSS ≤ 512 MiB und ≤ 70 % von SQLite“_ ist methodisch fehlerhaft: SQLites 7,9 MiB erfassen nur den Prozess-RSS, während die gesamte 100k-Datenbank im Linux-Page-Cache liegt, der in Edge-Deployments unter `cgroup v2 memory.max` voll auf das Speicherbudget angerechnet wird. Zudem lief der Kaltstart ohne `POSIX_FADV_DONTNEED` (warm im Page Cache!), die SQLite-Vektorsuche war ein unindizierter Brute-Force-Scan (bei 100k×384d zeigt eine neuere Messung mit `sqlite-vec` 0.1.9 auf einem Apple M3 Pro ~7 ms Einzelquery-Latenz, allerdings ohne Multi-Thread-Filter-ANN), und 320 Queries enthalten nur 3,2 Samples im 1-%-Tail. **Ehrliche Neufassung der Entscheidungsregel (für das 6-Wochen-Gate):**

  

- **(0) Crash-K.O.:** 0 verlorene/halbe Commits über ≥ 300 `LazyFS`-Zyklen / ≥ 3.500 bestätigte ACKs und 0 fehlende Dateien (`B-511`).
    
- **(a) Speicher (cgroup-fair):** `cgroup memory.peak` (RSS + File-Cache) **≤ 512 MiB** und Prozess-`VmRSS` **≤ 384 MiB** bei 100k×384d (Edge); `Micro` ≤ 128 MiB cgroup-Peak bei 50k×384d.
    
- **(b) Kaltstart & Latenz:** Kaltstart nach `POSIX_FADV_DONTNEED` **≤ 1.500 ms** _und_ 8-Thread-Suche p99 **≤ 50 ms** (≥ 1.500 offene Queries, Coordinated-Omission-korrigiert).
    
- **(c) Löschnachweis:** 0 Rohbyte- und Strukturreste nach `erase(Purged)` + bestandene Canary-Positivkontrolle.
    
- **(d) Qualität:** Recall@10 **≥ 0,95** (Abstand zu exaktem Scan ≤ 0,015) und MRR ≥ SQLite − 0,01.
    

**Q3.6 Group-Commit- und Batch-Muster (****`B-751`****):** Die gemessenen 142 Docs/s (Contextra) vs. 151 Docs/s (SQLite) spiegeln exakt ~7 ms pro einzelnem `fdatasync` auf Consumer-NVMe wider (wie auch im UMass-XDN-Vergleich bestätigt: ungebatchtes `sync=true` begrenzt den Durchsatz auf die `fsync`-Rate). Bei identischer Durability pro bestätigtem Commit liefern zwei Muster 20–50× höheren Durchsatz: Erstens bündelt `CollectionHandle::upsert_batch(&[DocumentWrite])` 64–512 Dokumente in einen atomaren `MFW5`-Frame (ein `fdatasync` je Batch → ~3.000–8.000 Docs/s). Zweitens sammelt **Leader-Follower-Group-Commit** im `WalWriterActor` (RocksDB-/PostgreSQL-Muster) alle parallelen Schreiber, die während des laufenden `fdatasync` auflaufen, bis max. 1 MiB ohne künstliches Warte-Delay in den nächsten gemeinsamen Frame.

  

#### c) Optionenmatrix (Make-vs-Buy)

|**Option**|**Korrektheitsgarantie**|**RAM (100k×384d)**|**Latenz (8T p99 / Kaltstart)**|**Komplexität (LOC Delta)**|**Determinismus**|**Lizenz**|**Reife**|
|---|---|---|---|---|---|---|---|
|**O1: Bedingter Weiterbau (4 Chirurgie-Fixes +** **`mimalloc`** **+ 6-Wochen-Stop-Loss)**|Hoch (nach P1/P4-Fix)|~304–352 MiB|≤ 25 ms / ≤ 0,5 s|~2.500 LOC|**100 %**|Eigen (AGPL+OEM)|Mittel→Hoch|
|**O2: Hybrid-Kern (****`redb`** **für Records/Catalog + eigene** **`CSG2`****/SQ8/BM25/Erasure)**|**Sehr hoch** (CoW-B-Tree)|~220–280 MiB|≤ 25 ms / ≤ 0,4 s|~6.000 LOC (Store-Tausch)|Hoch (`StorageBackend`)|MIT/Apache + Eigen|Hoch|
|**O3: Vollwechsel auf SQLite + FTS5 +** **`sqlite-vec`**|Sehr hoch|~120–180 MiB (cgroup)|**3.131 ms** (unbrauchbar für L1/L2) / 0,05 s|~8.000 LOC|Niedrig|Public Domain + MIT|Falscher Fit|

#### d) Empfehlung mit Begründung und Verwerfungsgründen

**Empfehlung: Option O1 (Bedingter Weiterbau mit hartem 6-Wochen-Stop-Loss) und vordefiniertem Schwenk auf Option O2 (****`redb`****-Hybrid-Kern) bei Zielverfehlung.** Die 1.064 MiB RSS entstehen aus vier klar lokalisierten, behebbaren Code-Ursachen (~2.500 LOC) und widerlegen den Eigenbau noch nicht. Gleichzeitig verhindert die harte 6-Wochen-Stop-Loss-Regel eine Sunk-Cost-Falle: Scheitert Option O1 nach sechs Wochen an auch nur einem Kriterium aus (0)/(a)/(b) der revidierten Regel, wird `contextra-store` ohne Verlängerung durch den `redb`-Hybrid-Kern ersetzt (ausdrückliche Ergänzung der Nicht-Ziel-Liste in SPEC §2.4 um eine Fallback-Klausel). **O3 (reines SQLite)** wird verworfen, weil es sowohl das Physical-AI-Latenzversprechen als auch das verifizierbare physische Löschen bricht.

  

#### e) Rust-Umsetzungsskizze

Zielcrates: `contextra-vector` (Ring 0), `contextra-store` (Ring 1), `contextra-engine` (Ring 3), `contextra-cli` (Ring 4).

  

```rust
// 1. crates/contextra-vector/src/flat.rs (Ring 0, B-350): Nur noch SQ8 im RAM!
pub struct Sq8Page {
    codes: Box<[u8]>,           // PAGE_SLOTS * dim — `raw: Vec<f32>` entfällt vollständig!
    params: Box<[Sq8Params]>,   // PAGE_SLOTS * 16 B
    present: u128,
}

// 2. crates/contextra-vector/src/hnsw/types.rs: HNSW-Knoten trägt keine Vektordaten mehr!
pub struct TopologyNode {
    pub(crate) slot: ChunkSlot, // 4 B statt 1.536 B f32-Duplikat; Distanz über &Sq8Store
    pub(crate) committed_tx: u64,
}

// 3. crates/contextra-store/src/manifest/state.rs (B-43d/e): Base-Segmente + WAL-Delta immer nutzbar
impl ManifestState {
    pub fn restorable_views_base(&self) -> Option<(CommitSeq, &FusedFlushArtifacts)> {
        if self.artifacts_seq.0 > 0 && !self.latest_artifacts.segments.is_empty() {
            Some((self.artifacts_seq, &self.latest_artifacts)) // auch bei artifacts_seq < applied_seq!
        } else { None }
    }
}

// 4. crates/contextra-store/src/budget.rs: MemoryGovernor (Σ Teilbudgets <= 0,88 * max_ram_mb)
pub struct MemoryGovernor {
    max_bytes: u64,
    ledger: std::sync::Arc<BudgetLedger>,
}

// 5. crates/contextra-engine/src/collection/mod.rs (B-751): Atomarer Batch-Ingest (1 MFW5-Frame)
// pub async fn upsert_batch(&self, docs: &[DocumentWrite]) -> Result<Vec<WriteOutcome>>
```

#### f) Abnahmetests und Messprotokoll (Gate A-5)

1. **Heap-Forensik & cgroup-Gate:** `dhat-rs` + `heaptrack` + `systemd-run --scope -p MemoryMax=512M` über 10k / 50k / 100k × 384d mit `mimalloc` (`MI_NO_ALIGNED_HINT=1`); Schwelle: Edge `VmRSS ≤ 384 MiB`, `cgroup memory.peak ≤ 512 MiB`; Micro (50k) `cgroup memory.peak ≤ 128 MiB`.
    
2. **Echter Kaltstart (ohne Root):** Nach `close()` führt der Harness `posix_fadvise(fd, 0, 0, POSIX_FADV_DONTNEED)` auf alle Dateien im `data_dir` aus; ein frischer Prozess misst `open() + first_search()` über 5 Läufe (Median ≤ 1,5 s, Ziel ≤ 0,5 s; sowohl sauber geschlossen als auch `--mit-wal-rest`).
    
3. **Schreibdurchsatz-Gate:** `upsert_batch` (Batchgröße 256, `DurabilityMode::Synced`, ext4/NVMe): ≥ 2.500 Docs/s bei 100 % Power-Loss-Durability.
    

#### g) Risiken und Restunsicherheit

Bei außergewöhnlich langen Chunks (z. B. 500 statt 150 Wörter) könnte ein RAM-residenter Textindex im `Edge`-Profil über 50 MiB wachsen; dann muss auch `Edge` auf den blockweisen `S3-FIFO`-Textlesepfad umschalten. Zudem muss `mimalloc` auf ARM64-Jetson gegen glibc (`MALLOC_ARENA_MAX=2`) im Tail-Latenz-Profil vermessen werden, um Page-Fault-Spikes nach `mi_collect` auszuschließen.

  

#### h) Folgen für Backlog-IDs und Formateinfluss

- **Ändern:** `B-350` (P0: auch `HnswNode.vector` entduplizieren), `B-501` (Status korrigieren: `S3-FIFO` erledigt, Fokus auf `O_DIRECT` + `AlignedBuffer`), `B-43d/e` (P0: `restorable_views_base` + WAL-Delta), `B-751` (P1: `upsert_batch` + Leader-Follower-Group-Commit).
    
- **Neu:** `B-520` (P1: `mimalloc` mit `MI_NO_ALIGNED_HINT=1` + `dhat`/`smaps`-Harness), `B-521` (P1: Komprimierter `TextView` / Streaming-`ViewAccumulator` ohne verschachtelte `BTreeMap` + Disk-Text-Modus für `Micro`).
    
- **Formateinfluss:** **Kein Formatbruch** (`STORE_FORMAT = 8`; `CSG2` v2 trennt SQ8- und `f32`-Regionen bereits heute sauber).
    

---

### P4 · Nebenläufigkeit und Erase-Protokoll verifizieren (Tier 1)

#### a) Kernaussage

Der sporadische Hang von `upsert_waehrend_purge_retired` lässt sich strukturell auf Same-Stripe-Self-Deadlocks im write-preferring `tokio::sync::RwLock` (`DocLocks`) oder auf Lock-Inversion über begrenzte Actor-Kanäle zurückführen. Zur dauerhaften Schließung von `B-706`, `B-703` und `B-518` empfiehlt sich eine gestufte Verifikationsstrategie nach Amazon-ShardStore-Vorbild (Stateright/Quint-Protokollmodell → Kani-FSM-Beweis → Shuttle-PCT + `tracing-mutex` → `SimDriver`/`CrashVfs` gegen ein Referenzmodell) sowie ein generationen-bewusstes `GenSlotLedger` ohne Vollscan.

  

#### b) Stand der Technik mit Quellen

**Ist-Zustand im Code:** `DocLocks` (256 Stripes `tokio::sync::RwLock` in `contextra-engine/src/collection/doc_locks.rs`) schützt `upsert` (geteilt) gegen `erase`/`purge_retired` (exklusiv) (**Statisch geprüft**). Fünf Stressläufe waren grün, aber Clippy-Gates sind unverifiziert und ein einmaliger Hang blieb unaufgeklärt (**Ungeprüft**). `older_generations` (`collection/purge.rs`, `B-703`) scannt alte Generationen seitenweise (`SCAN_PAGE = 256`, **Statisch geprüft**). `LockRank` existiert nur store-lokal für zehn Ränge (`100..970`) und fehlt in `engine`, `vector` und `crypto` (`B-518`, **Verifiziert**). Die Konformanzsuite `c1`–`c7` + `k1`–`k2` ist in `contextra-testkit` vorhanden (**Statisch geprüft**).

  

**Q4.1 Formale Modellierung des Erase-Protokolls:** Bornholt et al. (_Using Lightweight Formal Methods to Validate a Key-Value Storage Node in Amazon S3_, SOSP 2021, **Evidenz A**, _Übertragbar: ja — > 40.000 LOC Rust-LSM-Node mit Crash- & Concurrency-Fokus_) bewiesen, dass ein schlankes Referenzmodell (~~1 % der Codegröße) gekoppelt mit Property- und Concurrency-Harnesses (~~12 % LOC) **16 reale Produktionsfehler** (inkl. Crash- und Concurrency-Bugs) verhinderte, ohne auf schwer pflegbare Coq-/Lean-Vollbeweise angewiesen zu sein. Im Rust-Werkzeugspektrum 2026 ergänzen sich vier Werkzeuge optimal: **Stateright** (nativer Rust-Model-Checker) bzw. **Quint** / **TLA+** prüfen das Protokolldesign (`Retired → Gated → Purging → Purged/Restricted` × `upsert` × `compact_collection` × `SnapshotGuard` × `SubjectKeyRevocation`); **Kani** (AWS, ASE '26, `2607.01504`, > 16.000 CI-Harnesses in der Rust-Standardbibliothek, eingesetzt in Firecracker, `s2n-quic` und Cedar, **Evidenz A**, _Übertragbar: ja_) beweist symbolisch Panic-Freiheit und Zustandsübergangs-Invarianten auf Rust-MIR; **Verus** (OOPSLA '23 / SOSP '24, **Evidenz B**, _Übertragbar: erst nach 1.0_) liefert zwar stärkste SMT-Beweise, verursacht aber zu hohe Annotationskosten bei noch evolvierenden Schnittstellen. Der empfohlene Mix (**~3,5 Personenwochen**: 1 PW Stateright-Protokollmodell ~300 LOC, 0,5 PW Kani-Harnesses ~200 LOC für `ErasureState`/`Guarantee`/`VisTable`/`GenSlotLedger`, 2 PW Shuttle-PCT + `SimDriver`/`CrashVfs` ~900 LOC) bietet den höchsten Fehlerfund pro Entwicklerwoche.

  

**Q4.2 Grenzen von Loom, Rolle von Shuttle (PCT) und** **`CrashVfs`****-Kopplung:** Loom explodiert kombinatorisch bereits oberhalb von drei Threads und ~15–20 atomaren Synchronisationspunkten und integriert keine Dateisystem-/I/O-Simulation (**Evidenz A**, _Übertragbar: ja_). **Shuttle** (AWS, Apache-2.0, **Evidenz A**, _Übertragbar: ja_) ersetzt erschöpfende Suche durch **Probabilistic Concurrency Testing (PCT, Burckhardt et al. ASPLOS '10)**: Bei n Tasks, k Schritten und Bug-Tiefe d (Anzahl benötigter Präemptionen, empirisch meist d ≤ 3) garantiert jeder Lauf eine Entdeckungswahrscheinlichkeit von:

  

$$p \ge \frac{1}{n \cdot k^{d-1}}$$

Jeder Fund wird als deterministischer `shuttle::replay`-String ausgegeben. Über ein Cargo-Feature `shuttle` werden die Synchronisationsprimitive (analog dem bereits vorhandenen `contextra-store/src/sync.rs`) gegen Shuttle-Wrapper getauscht und direkt mit `CrashVfs`, `SeededRng` und `ManualTimer` gekoppelt. Ein besonders wirksamer Hebel für `B-706`: In Shuttle-Läufen wird `DocLocks::STRIPES` per Konstruktor von `256` auf **`4`** reduziert — das steigert die Wahrscheinlichkeit von Same-Stripe-Kollisionen um Faktor **64×**!

  

**Q4.3 Linearisierbarkeitsprüfer und 12 präzise Kerninvarianten:** Während **Porcupine** (Wing-Gong-Algorithmus) Einzel-Objekt-Linearisierbarkeit prüft und **Elle** (Kingsbury & Alvaro, PVLDB 2021, **Evidenz A**, _Übertragbar: ja_) Transaktions-Isolationsanomalien (G1a/b/c, G2-item, G-single) über nachverfolgbare Listen-Historien in Linearzeit erkennt, genügt für Contextras Einzelprozess-Store ein deterministisches **sequenzielles Referenzmodell (****`RefEngine`****) + Elle-artiger Versionsgraph-Checker** direkt in `contextra-testkit`. Verbindliche 12 Kerninvarianten (`INV-ERASE-CONC-1..12`):

  

1. **Sichtbarkeits-Monotonie:** Slot x ist in Snapshot s sichtbar genau dann, wenn `ins_seq(x) <= s < ret_seq(x)` und `!gated(x, s)`.
    
2. **Gate-Dominanz:** Sobald `Gated(doc, g_seq)` durabel ist, liefert kein Leseweg (Text, Vektor, Relation, Hydration) für irgendeinen Snapshot einen Slot von `doc` mit `ins_seq <= g_seq`.
    
3. **Kein Upsert-Verlust (****`B-706`****):** Kehrt ein paralleler `upsert(doc, v_new)` mit `Committed(s_new)` und `s_new > g_seq` zurück, überlebt `v_new` sowohl `purge` als auch Neustart; liegt `s_new <= g_seq`, wird er vollständig mitbereinigt (kein halb-verlorener Zustand).
    
4. **Keine Wiederbelebung:** Ein `Purged`-Slot erscheint nach Compaction, Cutover, Segment-Merge oder Crash-Recovery niemals wieder.
    
5. **Generationen-Vollständigkeit (****`B-703`****):** `erase(doc, Purged)` bereinigt alle Slots von `doc` in der aktiven Generation und in allen älteren Generationen g < g_cur.
    
6. **Snapshot-Stabilität:** Ein aktiver `SnapshotGuard(s)` beobachtet weder halb-angewendete Batches noch Tombstone-GC seiner ungelöschten Einträge (`INV-COMPACT-1`), wird jedoch von `Gated` fail-closed maskiert.
    
7. **Linearisierbare OCC:** Zwei parallele `upsert(doc, ExpectedVersion::Exactly(v))` schließen einander aus (genau ein `Committed`, ein `Conflict`).
    
8. **Idempotenz (****`c1`****):** Wiederholtes `erase(id)` oder `purge(cursor)` verändert den Endzustand nicht.
    
9. **Crash-Wiederaufnahme (****`c2`****):** Absturz an jedem Op-Punkt + `resume(cursor)` konvergiert gegen denselben `Purged`-Zustand.
    
10. **Scope-Isolation (****`c3`****):** `erase(doc_A)` verändert keine Bytes oder Sichtbarkeiten von `doc_B` — auch nicht bei gleichem `DocLocks`-Stripe.
    
11. **Witness-Ehrlichkeit (****`c4`****):** `Purged` wird erst persistiert, wenn alle registrierten `LayerScanner` 0 Reste _und_ > 0 Positiv-Kontroll-Treffer melden.
    
12. **Dauerhaftigkeit von** **`Purged`****:** Ein gemeldetes `EraseStage::Purged` überlebt sofortigen `SIGKILL` (Journal + Manifest + `PendingDelete` vor Rückkehr `fsync`ed — schließt die Lücke _„Purged erst mit nächstem Snapshot dauerhaft“_).
    

**Q4.4 Deadlock-Freiheit und Workspace-weites** **`R-5`** **(****`B-518`****):** Compile-Time-Lock-Ordering (`lock_ordering`-Crate) erzwingt Zyklusfreiheit statisch, erfordert jedoch das Durchreichen eines `&mut HeldLockLevel`-Tokens durch jede verschachtelte Methode (hohe Refactoring-Kosten). **`tracing-mutex`** (Pearce-Kelly dynamischer DAG-Zyklustest, produktiv im Fuchsia-OS-Test eingesetzt, **Evidenz A**, _Übertragbar: ja_) detektiert potenzielle Zyklen sofort, wenn A → B und B → A in beliebigen Tests auftreten — auch ohne realen Deadlock! `parking_lot::deadlock` erkennt nur bereits eingetretene Deadlocks; Miri und TSan decken Data Races/UB auf, aber keine logischen Lock-Zyklen. **Empfehlung:** Zentrales `enum LockRank` in `contextra-types` (Ring 0) + `OrderedMutex`/`OrderedRwLock` in `contextra-ports` (Architektur-Gate verbietet unregistrierte Locks im gesamten Workspace) **plus** `tracing-mutex` (`parkinglot`-Feature, im Regelfall ohne ~60-%-Backtrace-Overhead, mit Backtrace bei CI-Fehlschlag). Die erweiterte Rangfolge integriert `DocLocks` (Rang 50, async) und HNSW (Ränge 510/520) vollständig.

  

**Q4.5 Datenstruktur „Alle Generationen finden ohne Vollscan“ (****`B-703`****):** Nach `compact_collection` (`cutover.rs`) bleiben alte Generationen physisch auf Platte, während der Katalog nur Slots der aktuellen Generation kennt. Nach dem Vorbild von **Apache Iceberg v3 Deletion Vectors** (kompakte RoaringBitmaps in Puffin-Sidecars, **Evidenz A**, _Übertragbar: ja_), Lucene `liveDocs` und Bitcask-Hint-Files lässt sich `B-703` ohne Formatbruch lösen: Beim Umschalten von Generation g auf g+1 schreibt der atomare `CompactCutover`-`MFW5`-Frame für jedes in Generation g vorhandene Dokument einen kompakten Hint-Schlüssel `t:{tenant}:c:{col}:ghint:{blake3_16(doc_key)}:{gen:08x} -> EncodedSlotRanges` (RoaringBitmap/RLE) sowie einen 1-KiB-Bloom-Filter je alter Generation. Bei `erase(doc_key)` prüft Contextra in O(1) die Bloom-Filter alter Generationen und führt nur bei Treffer einen gezielten `scan_prefix` auf `ghint:{hash}:` aus — die Komplexität sinkt von O(N_old) auf **O(log N + #betroffene Generationen)** bei 100 % Crash-Atomarität über den `CompactCutover`-Frame!

  

**Q4.6 Ursachen des einmaligen Hangs und CI-Diagnostik:** Im Stack `tokio` + `tokio::sync::RwLock` (`DocLocks`) + `parking_lot` + `spawn_blocking` + `Semaphore` dominieren vier konkrete Hang-Mechanismen: Erstens verursacht `tokio::sync::RwLock` als strikt write-preferring Lock einen sofortigen **Same-Stripe-Self-Deadlock**, sobald ein Task (direkt oder über einen Retry/Sub-Aufruf auf einem zweiten Schlüssel mit gleichem Hash-Byte `blake3(..)[0]`) zweimal denselben Stripe lesend anfordert, während `purge_retired` schreibend auf diesen Stripe wartet — oder wenn Multi-Stripe-Locks nicht streng aufsteigend dedupliziert erworben werden. Zweitens führt **Lock-Inversion über begrenzte Kanäle** zum Stillstand, wenn `purge_retired` unter exklusivem `DocLocks`-Write auf einen vollen `WalWriterActor`-`mpsc`-Kanal wartet, der seinerseits auf eine `upsert`-/`flush_mutex`-Operation wartet. Drittens blockiert ein über `.await` gehaltenes `parking_lot`-Lock oder ein gesättigter Blocking-Pool den Tokio-Executor (beachte zudem die Tokio-`spawn_blocking`-Hang-Regression `#8056`, behoben in Tokio 1.52.1 vom April 2026 — `Cargo.lock`-Version prüfen!). Viertens können nicht-cancellation-safe Futures Semaphor-Permits oder Warteschlangen-Slots blockieren. **CI-Diagnostik:** 20-s-Watchdog-Task in allen Concurrency-Tests (dump von `parking_lot::deadlock::check_deadlock()`, aktiver `DocLocks`-Belegung und Backtraces), `tokio-console` / `async-inspect` bei Reproduktion, `rr record --chaos` für deterministisches Aufzeichnen auf Linux und Shuttle-PCT-Replay.

  

**Statistische Begründung für das revidierte Gate:** Bei R = 5 grünen Läufen (Ist-Stand) beträgt die einseitige 95-%-Clopper-Pearson-Obergrenze der Ausfallwahrscheinlichkeit pro Runde **45,07 %**; selbst bei R = 100 liegt sie noch bei **2,95 %** — ein 1-%-Heisenbug schlüpft mit 0,99¹⁰⁰ = 36,6 % durch. Erst **R = 300 Stressrunden** (p₉₅ < 0,99 %) gekoppelt mit **2.000 Shuttle-PCT-Läufen (d = 3, 4 Stripes)** drückt das unentdeckte Restrisiko belastbar unter 1 %.

  

#### c) Optionenmatrix

|**Option**|**Korrektheitsgarantie**|**RAM**|**Latenz (`erase`)**|**Komplexität (LOC)**|**Determinismus**|**Lizenz**|**Reife**|
|---|---|---|---|---|---|---|---|
|**O1: Stateright + Kani + Shuttle-PCT + globales** **`LockRank`** **+** **`tracing-mutex`** **+** **`GenSlotLedger`**|Formal geprüftes Protokoll + PCT-Abdeckung + O(log N)-Generationen-Erase|+1–2 MiB (Bloom-Hints)|**< 5 ms** (kein Vollscan)|~2.000 LOC|100 %|Apache-2.0 / MIT (`shuttle`, `tracing-mutex`)|Hoch|
|**O2: Nur Loom + 100-Runden-Stress +** **`older_generations`****-Scan**|Loom skaliert nicht über I/O; 2,95 % Rest-Fehlerrate; O(N_old)-Scan|0|100–2.000 ms|~400 LOC|Teilweise|Eigen|Niedrig|
|**O3: Deduktive Vollverifikation in Verus**|Mathematischer Vollbeweis|0|0|~8.000+ LOC (Spez.)|100 %|MIT|Unökonomisch vor 1.0|

#### d) Empfehlung mit Begründung und Verwerfungsgründen

**Empfehlung: Option O1.** Sie schließt `B-706`, `B-703` und `B-518` vollständig nach dem praxisbewährten Amazon-ShardStore-Muster ohne Formatbruch. **O2** wird wegen der unzureichenden statistischen Aussagekraft von 100 Runden und der linearen Alt-Generationen-Komplexität verworfen; **O3** verschiebt sich erst auf stabilisierte Kernkomponenten nach Release 1.0.

  

#### e) Rust-Umsetzungsskizze

Zielcrates: `contextra-types` (Ring 0), `contextra-ports` (Ring 0), `contextra-store` (Ring 1), `contextra-engine` (Ring 3).

  

```rust
// crates/contextra-types/src/lock_rank.rs (Ring 0 — einzige Wahrheit für R-5, B-518)
#[repr(u16)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LockRank {
    DocLocksAsync = 50,      // Immer vor synchronen Store-Locks; Stripes streng aufsteigend!
    FlushMutex = 100,
    ErasureKernel = 150,
    CommitApplier = 200,
    SubjectKeyRegistry = 250,
    PendingDelete = 300,
    CatalogMutex = 350,
    StateRwLock = 400,
    IndexViews = 500,
    HnswBuild = 510,
    HnswGraph = 520,
    SstablesRwLock = 600,
    MemtableShards = 700,
    ManifestMutex = 800,
    BlockCache = 950,
    ErasureGate = 960,
    SnapshotRegistry = 970,
}

// crates/contextra-engine/src/collection/doc_locks.rs: Deadlock-freies Multi-Stripe-Lock
pub(crate) struct DocLockGuardSet {
    // Streng aufsteigend sortierte, deduplizierte Stripe-Guards (0..STRIPES).
    // Task-lokaler Reentrancy-Check unter debug_assertions fängt Same-Stripe-Self-Deadlocks ab.
    stripes: Vec<(usize, tokio::sync::OwnedRwLockWriteGuard<()>)>,
}
impl DocLocks {
    pub(crate) async fn write_many_sorted(&self, keys: &[&DocKey]) -> DocLockGuardSet {
        let mut ids: Vec<usize> = keys.iter().map(|k| self.stripe_of(k)).collect();
        ids.sort_unstable();
        ids.dedup();
        let mut guards = Vec::with_capacity(ids.len());
        for id in ids {
            if let Some(lock) = self.stripes.get(id) {
                guards.push((id, lock.clone().write_owned().await));
            }
        }
        DocLockGuardSet { stripes: guards }
    }
}
```

#### f) Abnahmetests und Messprotokoll (Gate A-3)

1. **Stateright- & Kani-Gate:** 0 verletzte Invarianten (`INV-ERASE-CONC-1..12`) im Stateright-Modell; 0 Panics/Überläufe in Kani-Harnesses auf `ErasureState`, `Guarantee`, `VisTable` und `GenSlotLedger`.
    
2. **Shuttle-PCT-Gate:** 2.000 PCT-Läufe (d = 3, `STRIPES = 4`) auf `upsert` × `erase` × `purge_retired` × `compact_collection`: **0 Hangs, 0 verlorene Upserts, 0 Reste, 0 Lock-Zyklen (****`tracing-mutex`****)**.
    
3. **Stress-Gate (revidiert):** 300 Runden real-async Stress (`upsert_waehrend_purge_retired` + `upsert_waehrend_erase`, Watchdog 20 s, `STRIPES = 16`) + Konformanz `c1`–`c7`/`k1`–`k2`: **300/300 grün** (p₉₅ < 0,99 %).
    
4. **`B-703`****-Komplexitäts-Gate:** 5 Generationen × 10.000 Dokumente → `erase(doc)` darf höchstens **≤ 10 KV-Reads** ausführen (gemessen via `records_read`).
    

#### g) Risiken und Restunsicherheit

Shuttle erfordert das Wrapping aller im geprüften Pfad verwendeten Synchronisationsprimitive; fremde Crates, die direkt `std::sync::Mutex` nutzen, entziehen sich dem Shuttle-Scheduler und müssen über das `LockRank`-Architektur-Gate ausgeschlossen werden.

  

#### h) Folgen für Backlog-IDs und Formateinfluss

- **Ändern:** `B-706` (Same-Stripe-Reentrancy-Check, Watchdog, Shuttle-PCT, 300-Runden-Gate), `B-703` (Umstellung auf `GenSlotLedger`), `B-518` (globales `LockRank` in `contextra-types`), `B-950` (`await_holding_lock` + `LockRank`-Architektur-Gate).
    
- **Neu:** `B-710` (P1: Stateright-Protokollmodell + Kani-FSM-Harnesses), `B-711` (P1: synchrone `Purged`-Persistenz vor API-Rückkehr).
    
- **Formateinfluss:** **Kein Formatbruch** (`STORE_FORMAT = 8`; `GenSlotLedger`-Hints nutzen reguläres `WalOp::KvPut`).
    

---

### P5 · Gefilterte ANN-Suche mit physischem Löschen (Tier 2)

#### a) Kernaussage

Die Crossover-Schwelle `EXACT_SQ8_SCAN_THRESHOLD = 5.000` (skaliert mit 384/d) ist unter SIMD-SQ8 sowohl rechnerisch optimal (< 0,4 ms, 100 % Recall) als auch der wirksamste Schutz gegen den belegten Einbruch von ACORN-1 bei Selektivitäten unter 1 %. Oberhalb dieser Schwelle sollte ACORN-1 ohne Zusatz-RAM durch **NaviX** **`adaptive-local`** **/ RACORN-1** ersetzt, `B-250` (ARM64-NEON-`u8`) sofort geschlossen und physisches Löschen per MN-RU-Reparatur mit 15-%-Rebuild (bzw. sofortigem Snapshot-Invalidate in `Regulated`) verankert werden.

  

#### b) Stand der Technik mit Quellen

**Ist-Zustand im Code:** `contextra-vector` enthält `acorn` (`acorn_filtered`, `gamma_augmentation`), `ScalarQuantizer`, `FlatIndex` und `HnswIndex` (**Statisch geprüft**); `AdaptiveEfStateMachine` steht hinter `#[cfg(test)]` (**Statisch geprüft**); `EXACT_SQ8_SCAN_THRESHOLD` fehlt noch in `contextra-types`, während `views.rs` `HNSW_MIN_VECTORS = 20_000` nutzt (**Statisch geprüft**). In `contextra-simd/src/kernels/neon.rs` fehlen sämtliche `u8`- und `f32_bytes`-Kerne (`B-250`, **Statisch geprüft**).

  

**Q5.1 Gefilterte ANN-Suche 2024–2026 und Crossover-Kostenmodell:** Prädikat-spezifische Indizes wie **Filtered-DiskANN** (Gollapudi et al., WWW '23), **NHQ** (Wang et al., NeurIPS '23), **UNG** (Cai et al., SIGMOD '24/'25) und **iRangeGraph** (Xu et al., 2024) setzen statische Label- oder Range-Schemata voraus, leiden bei mehreren Labels unter _Label Interference_ (Chen et al., PVLDB '26, **Evidenz B**, _Übertragbar: nein_) und sind mit beliebigen dynamischen Pre-Scope-Bitmaps (`VisTable \ ErasureGate ∩ ACL ∩ Filter ∩ TimeWindow`) inkompatibel. **ACORN** (Patel et al., SIGMOD '24, `2403.04871`, **Evidenz B**, _Übertragbar: ja_) ermöglicht prädikat-agnostische Suche (2–1.000× höherer Durchsatz als Vorläufer), verliert jedoch bei Selektivität < 1 % und advers korrelierten / Off-Cluster-Filtern erheblich an Recall und Geschwindigkeit. Zwei neuere Verfahren beheben dies auf einem unveränderten Standard-HNSW-Graph ohne Zusatz-RAM: **NaviX (****`adaptive-local`****)** (Sehgal & Salihoglu, VLDB '25, `2506.23397`, **Evidenz B**, _Übertragbar: ja_) schaltet pro besuchtem Knoten anhand der lokalen Selektivität $\sigma_l = |S \cap N(c)| / |N(c)|$ zwischen `onehop-s`, `directed` 2-Hop und `blind` 2-Hop um; **RACORN-1** (Kim & Choe, Jul./Nov. 2026, `2607.00768`, Apache-2.0-Referenz auf USearch-Basis, **Evidenz C**, _Übertragbar: ja_) erreicht auf acht Indizes (1M–100M Vektoren) bei 1 % Selektivität und Recall 0,9 einen Speedup von **1,3–8,4×** gegen HNSW und **2,2–10,5× unter adverser Korrelation**. Auch die Produktionspraxis — Qdrant 1.16+ (Filterable HNSW + ACORN) und Weaviate (Pre-Filter-Allowlist + ACORN als Default) — bestätigt die Pre-Filter-Graph-Strategie.

  

Für das **Crossover-Kostenmodell** über (N, d, s, SIMD) gilt bei K = |allowed| = s · N Kandidaten:

  

$$T_{\text{exact}}(K, d) = K \cdot t_{\text{SQ8+gather}}(d), \qquad T_{\text{graph}}(N, s, d, ef) \approx V(N, s, ef) \cdot \left(t_{\text{hop}} + \bar{c}_{\text{eval}} \cdot t_{\text{SQ8+gather}}(d)\right)$$

Die Auswertung für d = 384, N = 100k, s = 5 %, ef = 64 zeigt, dass `EXACT_SQ8_SCAN_THRESHOLD = 5.000` (allgemein `round(5_000 * 384 / d)`) auf allen SIMD-Plattformen exakt im optimalen Fenster liegt — aber auf ARM64 ohne `B-250` drastisch einbricht:

  

**Q5.2 Löschen in Graphindizes und starke Löschgarantie:** Native HNSW-`mark_deleted`- und Replaced-Update-Strategien erzeugen bei fortlaufendem Löschen unzugängliche Knoten (_unreachable points_), deren Recall-Verlust selbst durch stark erhöhtes `ef` nicht kompensierbar ist (Xiao et al., `2407.07871`, Juli 2024, **Evidenz B**, _Übertragbar: ja_). **MN-RU** (`2407.07871`) repariert 1-Hop- und 2-Hop-Nachbarn mit α-RNG-Pruning (2–4× schneller als native HNSW-RU). **FreshDiskANN** (Singh et al., `2105.09613`, Mai 2021, **Evidenz A**, _Übertragbar: teilweise_) stabilisiert Recall bis 50 % Churn über α-RNG (α = 1,2) + `StreamingMerge` (< 1 ms Insert/Delete, ~10 % der Rebuild-Zeit bei 10 % Delta); **IP-DiskANN** (Xu et al., `2502.13826`, Feb. 2025, **Evidenz B**, _Übertragbar: ja_) führt Reparaturen vollständig in-place ohne Batch-Konsolidierung aus (und vergleicht gegen 20-%-Replace-Schwellen). Bei aktiver MN-RU-/IP-DiskANN-Reparatur ist eine **Rebuild-Schwelle von 15 % [P]** (statt bisher 20 % in `HNSW_REBUILD_DELETION_RATIO`) ein sicherer Kompromiss. Da In-Place-Kantenreparatur topologische Spuren hinterlassen kann, verlangt eine **starke Löschgarantie auf Dateiebene (****`Regulated`****)** nach `erase(Purged)`: (1) sofortiges Zeroize der SQ8-Zeile + MN-RU-Reparatur im RAM, (2) vollständiges Verwerfen des persistierten `.hnsw`-Snapshots (wie in `purge_segments.rs` via `D-98` angelegt) und deterministischer Neuaufbau ausschließlich aus lebenden Slots. Die Dateiebene-Verifikation erfolgt über **Canary-Vektoren** (Prüfung: 0 Kanten auf Canary-Slot, Entry-Point ≠ Canary, 0 Rohbyte-Funde der SQ8-/`f32`-Canary-Signatur in `.csg`/`.hnsw`).

  

**Q5.3 Embedding-Inversion und DSGVO-Rechtsstatus:** Morris et al. (2023) rekonstruierten bis zu 92 % von 32-Token-Eingaben; Zhuang et al. (`2402.12784`, 2024, **Evidenz B**) zeigten, dass Rauschen allein die Suchgüte stark beschädigt und geheime Transformationen nur Online-APIs absichern; **Chakraborttii et al. (****`2606.18497`****, Juni 2026,** ****Evidenz C******,** **_Übertragbar: ja_****)** belegten an 1.000 synthetischen klinischen Texten (als obere Schranke), dass Vec2Text noch 49,9–65,0 % der Patientennamen rekonstruiert und **SQ8/PQ32 noch 78–93 % der Rekonstruktionsqualität erhalten**; **MIRAGE** (EMNLP 2026, **Evidenz B**) verkettet mehrteilige Chunks sogar ohne Victim-Trainingspaare. Nach **EDPB Opinion 28/2024** (17.12.2024, §§ 27–37, **Evidenz A**, _Übertragbar: ja_) bleiben sowohl Embeddings als auch SQ8-Codes und Stufe-1-Zentroide aus personenbezogenen Texten **personenbezogene Daten nach Art. 4 Nr. 1 DSGVO** — `D-125` wird vollständig bestätigt, und Konsolidierungs-Zentroide unterliegen zwingend der Löschpflicht!

  

**Q5.4 SQ8-Details, deutsche Embeddings, RaBitQ und** **`O_DIRECT`****-Rescoring-p99:** Statt ausreißerempfindlichem Min/Max je Vektor liefert **per-Vektor 0,5–99,5-%-Quantil-Clipping** (bei d = 384 das zweitkleinste und zweitgrößte Element) ohne globales Training einen Recall@10-Verlust unter 0,005–0,01 vor Rescoring und < 0,003 nach Top-3k-Rescoring auf deutschen Modellen wie `bge-m3` (MIT), `multilingual-e5` (MIT), `nomic-embed-text-v2` (Apache-2.0) und `Qwen3-Embedding` (Apache-2.0). **`jina-embeddings-v3/v5`** **stehen unter CC-BY-NC 4.0** und sind für kommerzielle OEM-Auslieferungen gesperrt. RaBitQ lohnt bei N ≤ 10⁵ und d = 384 gegenüber SQ8 kaum (bleibt Release 1.2 ab N ≥ 500k / d ≥ 768). Beim **Disk-Rescoring per** **`O_DIRECT`** dauern 30 zufällige 4-KiB-Reads auf NVMe ~40–80 µs Median / ~0,6 ms p99 je Read (< 1,5 ms p99 bei parallelem Batched-`pread`); auf **eMMC** (R0 `Micro`, 1–2 ms Random Read, p99 bis 10 ms) sprengen 30 Reads das L1-Budget — auf eMMC/L1 entfällt Disk-`f32`-Rescoring daher zugunsten von reinem SQ8-Scoring.

  

**Q5.5 ARM64-SIMD (****`B-250`****) und Rust 1.89:** Laut GCC `aarch64-cores.def` (**Evidenz A**, _Übertragbar: ja_) besitzen sowohl Jetson Orin (`Cortex-A78AE`, ARMv8.2-A) als auch Raspberry Pi 5 (`Cortex-A76`, ARMv8.2-A) `neon` und **`dotprod`** (`UDOT`/`SDOT`), aber **weder** **`i8mm`** **noch** **`SVE`**. Rust 1.89.0 (07.08.2025) stabilisierte `#[target_feature]` für AArch64-Features, während ein offener Bericht (`lance` Issue #6551) `vdotq_u32` noch als gated nannte (Widerspruch `W-09`). Die risikofreie Lösung für `B-250` implementiert sofort einen 100 % stabilen **Basis-NEON-****`u8`****-Kern (****`vmull_u8`** **+** **`vpadalq_u16`****)** (~6–8× schneller als Skalar) plus Laufzeit-Dispatch auf `dotprod`, sofern `rustc 1.89.0` `vdotq_u32` stabil kompiliert.

  

#### c) Optionenmatrix

|**Option**|**Korrektheitsgarantie**|**RAM (100k×384d)**|**Latenz (1 % Sel., p95)**|**Komplexität (LOC)**|**Determinismus**|**Lizenz**|**Reife**|
|---|---|---|---|---|---|---|---|
|**O1: SQ8-Crossover (****`5000·384/d`****) + NaviX** **`adaptive-local`** **/ RACORN-1 + MN-RU (15 %) + NEON-****`u8`**|100 % Recall ≤ K*; 0 Ghost-Pointer; Canary-verifiziert|~53,4 MiB|~0,35 ms (Scan) / ~1–2 ms (Graph)|~1.200 LOC|100 %|Eigen / Apache-2.0-Alg.|Hoch|
|**O2: Starres ACORN-1 + ACORN-γ (bisheriger SPEC-Plan)**|Bricht bei s < 1 % (großes N) und adverser Korrelation ein|~53,4–70 MiB|~3–8 ms bei adverser Korrelation|~600 LOC|100 %|MIT-Alg.|Mittel|
|**O3: Filtered-DiskANN / UNG**|Nur feste Labels; scheitert an beliebigen Bitmaps|~80–120 MiB|~1 ms (nur Label)|~2.500 LOC|100 %|MIT|Inkompatibel|

#### d) Empfehlung mit Begründung und Verwerfungsgründen

**Empfehlung: Option O1** — ersetzt starres ACORN-1/ACORN-γ (`D-202`) durch NaviX `adaptive-local` / RACORN-1, schließt `B-250` sofort für 1.0, senkt den Rebuild-Trigger mit MN-RU auf 15 % und deaktiviert Disk-`f32`-Rescoring auf eMMC im L1-Pfad. **O2** verliert bei korrelierten Filtern Faktor 2–8× an Durchsatz; **O3** bricht das generelle Pre-Scope-Bitmap-Modell.

  

#### e) Rust-Umsetzungsskizze

Zielcrates: `contextra-simd` (Ring 0, Unsafe-Insel 2), `contextra-vector` (Ring 0, `#![forbid(unsafe_code)]`).

  

```rust
// crates/contextra-simd/src/kernels/neon.rs (Ring 0, Unsafe-Insel 2, B-250)
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
pub(crate) unsafe fn dot_product_u8_neon(a: &[u8], b: &[u8]) -> u32 {
    // SAFETY: Caller garantiert a.len() == b.len(); neon ist Basis-Feature auf aarch64.
    // Verarbeitung in 16-Byte-Chunks via vld1q_u8 + vmull_u8 (low/high) + vpadalq_u16 -> u32; Rest skalar.
    0
}

// crates/contextra-vector/src/acorn/adaptive.rs (Ring 0, Zero-Panic)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalFilterHopMode { OneHopAllowed, DirectedTwoHop, BlindTwoHop }

/// NaviX adaptive-local Entscheidung anhand lokaler Selektivität sigma_l = |allowed ∩ N(u)| / |N(u)|.
#[inline]
pub fn choose_local_hop_mode(matching_neighbors: usize, total_neighbors: usize) -> LocalFilterHopMode {
    if total_neighbors == 0 { return LocalFilterHopMode::OneHopAllowed; }
    if matching_neighbors.saturating_mul(100) >= total_neighbors.saturating_mul(35) {
        LocalFilterHopMode::OneHopAllowed
    } else if matching_neighbors.saturating_mul(100) >= total_neighbors.saturating_mul(8) {
        LocalFilterHopMode::DirectedTwoHop
    } else {
        LocalFilterHopMode::BlindTwoHop
    }
}
```

#### f) Abnahmetests und Messprotokoll

- **Crossover- & Filter-Sweep (R1 AVX2 & R2 Jetson Orin NEON):** N ∈ {10k, 100k}, d ∈ {384, 768}, Selektivität s ∈ {0,1 %, 0,5 %, 1 %, 5 %, 10 %, 50 %} (unkorreliert, korreliert, antikorreliert), 500 Queries/Punkt auf `bge-m3` und `multilingual-e5`. Pflichtschwellen: Recall@10-Verlust SQ8+Rescore ≤ 0,01; NaviX/RACORN ≥ +0,05 Recall@10 gegen Post-Filterung bei s = 1 %; NEON-`u8` ≥ 4× schneller als Skalar bei bit-identischem Ergebnis.
    
- **Canary-Graph-Erasure-Gate:** 20 % Lösch-Churn + 50 Canary-Vektoren → 0 Ghost-Pointer, 0 Rohbyte-Reste nach `Regulated`-Purge, Recall@10-Abfall vor Rebuild ≤ 0,02.
    

#### g) Risiken und Restunsicherheit

Die optimalen σ_l-Umschaltschwellen (0,35 / 0,08) von `adaptive-local` hängen von Graphgrad m = 16 und Embedding-Anisotropie ab und sind am Referenzkorpus zu kalibrieren. Die `vdotq_u32`-Stabilität unter `rustc 1.89.0` erfordert einen kurzen Compile-Check (Fallback `vmull_u8` ist garantiert stabil).

  

#### h) Folgen für Backlog-IDs und Formateinfluss

- **Ändern:** `B-250` (P1: sofort für 1.0 mit `vmull_u8` + `f32_bytes`), `B-100` (`EXACT_SQ8_SCAN_THRESHOLD` in `contextra-types` anlegen).
    
- **Neu:** `B-351` (P2: NaviX `adaptive-local`/RACORN-1), `B-352` (P2: MN-RU-Nachbarschaftsreparatur + 15-%-Rebuild + Canary-Graph-Scanner).
    
- **Formateinfluss:** **Kein Formatbruch** (`STORE_FORMAT = 8`).
    

---

### P6 · Fristen- und Anytime-Suche auf Linux ohne Echtzeitgarantie (Tier 2)

#### a) Kernaussage

Auf unkonfiguriertem Standard-Linux ohne `PREEMPT_RT` sind L2-Fristen (100–500 ms, p99-Überschreitung ≤ 5 ms) robust erreichbar, während L1 ≤ 20 ms (p99-Overrun ≤ 5 ms) unter GPU-/Storage-Last oder cgroup-`cpu.max`-Throttling OS-seitig gerissen wird. Die Engine löst alle internen Quellen von Tail-Latenz durch einen dedizierten `ComputePool` (L1 > L2), atomare Cancel-Flag-Prüfung alle 64 Kandidaten ohne vDSO-Syscall im Suchloop und einen vorallokierten, 100 % sicheren `ArrayQueue<Box<ObserveSlot>>`-Pool für `try_observe` (p99,9 ≤ 100 µs gegen `fsync`-Stalls).

  

#### b) Stand der Technik mit Quellen

**Ist-Zustand im Code:** `SearchBudget` (`start_ns`, `deadline_ns`, `signal_deadline_ns`, `cancel: Arc<AtomicBool>`) in `contextra-types` und `DeadlineTimer` in `contextra-ports` sind angelegt (**Statisch geprüft**). `ComputePool`, `SearchLimiter` und `ObservationHandle` fehlen im Code (**Statisch geprüft**). In `contextra-text/src/search.rs` prüft `search_stoppable` das Abbruch-Flag erst alle `STOP_TAKT = 256` Kandidaten statt `DEADLINE_CHECK_STRIDE = 64` (**Statisch geprüft**).

  

**Q6.1 Belastbarkeit von p99-Fristen unter Linux ohne** **`PREEMPT_RT`****:** Der ab Kernel 6.6 eingeführte **EEVDF-Scheduler** (Corbet, LWN April 2024, **Evidenz A**, _Übertragbar: ja_) verbessert Latenz-Fairness gegenüber CFS, eliminiert aber nicht nicht-präemptierbare Kernel-Abschnitte, IRQs oder Page-Reclaim-Pausen. Praktische Messstudien mit `cyclictest` und `rtla timerlat` (Bristot de Oliveira, IEEE TC 2025 & Linux Kernel Docs, **Evidenz A**) auf der Zielplattform **NVIDIA Jetson Orin** zeigen die realen Grenzen: Ein Engineering-Leitfaden (ProventusNova, **Evidenz C**, _Übertragbar: ja_) beziffert die Worst-Case-Wakeup-Latenz auf Standard-L4T-Linux im Leerlauf auf 2–5 ms und **unter Last auf 15–30 ms**, gegenüber 50–120 µs (Idle) bzw. 150–500 µs (Last) mit `PREEMPT_RT`. Eine Messstudie auf Jetson Orin (WimCorp, Dez. 2025, **Evidenz C**, _Übertragbar: ja_) wies nach, dass `PREEMPT_RT` allein zwar `stress-ng`-Max-Latenz von 318 µs auf 56 µs senkte, GPU-, Storage- und EtherCAT-Last aber weiter Spikes > 100 µs erzeugte — erst `PREEMPT_RT` **plus CPU-Isolation (****`isolcpus`****,** **`nohz_full`****,** **`rcu_nocbs`****, GPU-IRQ-Pinning)** drückte das Maximum über 600.000 Samples unter 20 µs. Selbst identische AGX-Orin-Module zeigten in Foren-Messungen (August 2026) noch Modul-zu-Modul-Streuungen bis 90+ µs.

  

Zusätzlich verursacht **cgroup v2** **`cpu.max`****-Throttling** (z. B. 50 ms Quota pro 100 ms Periode) bei mehrfädiger Last deterministische **50–90-ms-Stalls** selbst bei freier Host-CPU (**Evidenz A**, _Übertragbar: ja_), und **Jetson-DVFS** / thermisches Throttling drosselt Frequenzen dynamisch. **Machbarkeitsurteil und Zielwert-Korrektur (Gate B-1):** L2 (100–500 ms, p99-Overrun ≤ 5 ms) ist auf Standard-Linux ohne `cpu.max`-Throttling realistisch. L1 (≤ 20 ms, p99-Overrun ≤ 5 ms) ist auf Standard-Linux **nur mit OS-Betriebsprofil** (kein `cpu.max`-Throttling, `performance`-Governor/`jetson_clocks`, `ComputePool`-Isolation) erreichbar; auf ungetuntem Standard-Linux unter paralleler GPU-/Storage-Last ist Gate B-1 ehrlich auf **p95-Overrun ≤ 5 ms / p99-Overrun ≤ 10 ms** zu kalibrieren. `PREEMPT_RT` wird erst für harte Fristen < 10 ms oder garantierte p99,9-Zusagen < 2 ms zwingend.

  

**Q6.2 Anytime-Qualität und Uhrabfrage-Kosten:** Document-at-a-Time WAND/BMW (heute in `contextra-text`) traversiert Postings in `DocId`-Reihenfolge; ein vorzeitiger Abbruch verwirft den hinteren Teil des Korpus. Impact-ordered / Score-at-a-Time-Verfahren wie **JASS** (Lin & Trotman, ICTIR '15; Mackenzie et al., **Evidenz A**, _Übertragbar: teilweise_) sammeln die höchsten Term-Beiträge zuerst und erreichen bei 10–20 % Laufzeit den Großteil des End-nDCG. Da BMW auf ≤ 100k Chunks in Contextra typischerweise unter 2 ms fertig wird, genügt BMW + Stride 64 in 1.0/1.1; Impact-Ordering wird erst ab > 250k Chunks (Release 1.2) notwendig. Bei HNSW liefert frühe Beam-Truncation (vgl. **DARTH**, Chatzakis et al., SIGMOD '25, `2505.19001`, **Evidenz B**; **Ada-ef**, 2025) eine glatte Anytime-Kurve.

  

Für die **Abbruchprüfung** kostet `clock_gettime(CLOCK_BOOTTIME)` via vDSO zwar nur ~20–40 ns im Mittel, erzeugt aber bei Kernel-Timekeeping-Seqlock-Updates gelegentliche **5–6-µs-Ausreißer** (**Evidenz B**, _Übertragbar: ja_). Ein `AtomicBool::load(Ordering::Relaxed)` kostet dagegen **< 1 ns** ohne jeden Syscall! Die sauberste Lösung nutzt den vorhandenen `DeadlineTimer` (Timer-Thread / Tokio-Timer-Wheel), der `SearchBudget.cancel` exakt bei `signal_deadline_ns` setzt, während Text- und Vektor-Loops alle **`DEADLINE_CHECK_STRIDE = 64`** Kandidaten ausschließlich `cancel.load(Ordering::Relaxed)` prüfen (Auslaufzeit < 0,1 ms statt 10 ms!).

  

**Q6.3 Rust-Muster (****`ComputePool`****,** **`parking_lot`****, Ringpuffer, Allokationen):** Weder Tokio-`spawn_blocking` noch der globale `rayon`-Pool priorisieren L1 über L2. Ein dedizierter `ComputePool` mit 1–2 fest gepinnten Worker-Threads und getrennten Kanälen (`l1_rx` stets vor `l2_rx` abgefragt) schließt L1-Rückstau und Tokio-Worker-Blockade (`B-704`) strukturell aus. Da `parking_lot::Mutex` kein Linux `FUTEX_LOCK_PI` bietet, darf der Hot Path von `try_observe` (p99,9 ≤ 100 µs) **weder Locks noch Heap-Allokationen** enthalten. Bei lock-freien Ringpuffern scheidet `rtrb` aus (nur SPSC und Sicherheitswarnung `RUSTSEC-2026-0274`); `crossbeam-channel` hatte `RUSTSEC-2025-0023` (gepatcht). Die beste reine Safe-Rust-Lösung (`#![forbid(unsafe_code)]`) ist ein **`crossbeam_queue::ArrayQueue<Box<ObserveSlot>>`****-Slab-Pool** (vgl. Sharded-ArrayQueue-Muster): Alle `Box<ObserveSlot>`-Objekte (z. B. je 4 KiB, zusammen ≤ 8 MiB im `BudgetLedger`) werden beim Start vorallokiert und liegen in einer Free-Queue; `try_observe` zieht lock-free eine `Box`, kopiert die Bytes hinein und schiebt den Zeiger in die Ready-Queue (**0** **`malloc`****, 0 Locks, ~100–300 ns**, vollständig immun gegen 500-ms-`fsync`-Stalls!).

  

**Q6.4 Tail-Latenz-Messmethodik:** Geschlossene Benchmark-Schleifen leiden unter **Coordinated Omission** (Gil Tene, **Evidenz A**, _Übertragbar: ja_) und verschleiern p99-Spikes um Faktor 10–100×. Verbindlich für Gate B-1/B-2 sind ein offenes Lastmodell (feste Soll-Ankunftsrate λ, Latenz = `t_done - t_scheduled`), `HdrHistogram`, ≥ 10 % Warm-up-Verwurf, Frequenz-Pinning (`performance`/`jetson_clocks`) und mindestens **N ≥ 10.000 Samples** für p99 sowie **N ≥ 100.000 Samples** für `try_observe` p99,9 (jeweils ≥ 100 Tail-Beobachtungen).

  

#### c) Optionenmatrix

|**Option**|**Korrektheitsgarantie**|**RAM**|**Latenz (`try_observe` p99,9 / L1-Overrun)**|**Komplexität (LOC)**|**Determinismus**|**Lizenz**|**Reife**|
|---|---|---|---|---|---|---|---|
|**O1: Eigener** **`ComputePool`** **(L1 > L2) + Atomar-Cancel (Stride 64) +** **`ArrayQueue<Box<ObserveSlot>>`**|0 L1-Rückstau; 0 `fsync`-Stall; 0 Heap-Alloc im Producer; 100 % Safe Rust|≤ 8 MiB (Slab, budgetiert)|**< 5 µs** / ≤ 5 ms (OS-getunt) bzw. ≤ 10 ms (Standard-Linux)|~900 LOC|100 % (`DeadlineTimer`)|MIT/Apache-2.0 (`crossbeam-queue`)|Hoch|
|**O2: Tokio** **`spawn_blocking`** **+** **`rayon`** **+ vDSO-Clock je 64 Schritte**|L2 verdrängt L1; Allokations- und vDSO-Spikes|~2 MiB|~20–80 µs / 10–40 ms|~300 LOC|Hoch|MIT/Apache-2.0|Unzureichend|
|**O3:** **`PREEMPT_RT`** **+** **`SCHED_DEADLINE`** **+ PI-Futex als Pflicht**|Beste Tail-Garantie (< 1 ms)|+16 MiB (`mlockall`)|< 10 µs / < 1 ms|~1.500 LOC + Root/Cap|Mittel (OS)|Eigen + Linux-RT|Nur für Spezial-OEM|

#### d) Empfehlung mit Begründung und Verwerfungsgründen

**Empfehlung: Option O1** als Standard für Release 1.1, flankiert von einem optionalen `PREEMPT_RT`/CPU-Isolations-Leitfaden für harte Robotik-OEMs. **O2** scheitert an L1-Starvation und Allokations-Tail-Spikes; **O3** scheitert als Default an Root-/Kernel-Anforderungen in Standard-B2B-Umgebungen.

  

#### e) Rust-Umsetzungsskizze

Zielcrates: `contextra-engine` (Ring 3, `#![forbid(unsafe_code)]`, Zero-Panic), `contextra-text` (Ring 0: `STOP_TAKT = 64`).

  

```rust
// crates/contextra-engine/src/observe/slab_ring.rs (Ring 3, #![forbid(unsafe_code)], Zero-Panic)
use crossbeam_queue::ArrayQueue;
use std::sync::Arc;

pub const OBSERVE_SLOT_BYTES: usize = 4096;

pub struct ObserveSlot {
    pub len: usize,
    pub priority: u8,            // 0 = P0 (50 % reserviert, INV-ROB-9), 1..=3 = P1..P3
    pub event_hash: u64,         // BLAKE3-Prefix(source_id || event_code) für P0-Coalescing
    pub boottime_ns: u64,
    pub payload: [u8; OBSERVE_SLOT_BYTES],
}

/// 100 % safe, lock- und allokationsfreier MPSC-Slab-Ringpuffer für try_observe (p99,9 <= 100 µs).
pub struct ObservationSlabRing {
    free_p0: ArrayQueue<Box<ObserveSlot>>,
    free_other: ArrayQueue<Box<ObserveSlot>>,
    ready_p0: ArrayQueue<Box<ObserveSlot>>,
    ready_other: ArrayQueue<Box<ObserveSlot>>,
}

impl ObservationSlabRing {
    /// Nicht-blockierender Ingest ohne malloc, ohne Mutex, ohne Tokio-Betretung (INV-ROB-2).
    pub fn try_enqueue(&self, priority: u8, event_hash: u64, boottime_ns: u64, data: &[u8]) -> Result<(), ObserveRejectReason> {
        let (free_q, ready_q, reject) = if priority == 0 {
            (&self.free_p0, &self.ready_p0, ObserveRejectReason::P0Overflow)
        } else {
            (&self.free_other, &self.ready_other, ObserveRejectReason::QueueFull)
        };
        if data.len() > OBSERVE_SLOT_BYTES { return Err(ObserveRejectReason::PayloadTooLarge); }
        let mut slot = free_q.pop().ok_or(reject)?;
        slot.len = data.len();
        slot.priority = priority;
        slot.event_hash = event_hash;
        slot.boottime_ns = boottime_ns;
        if let Some(dst) = slot.payload.get_mut(..data.len()) { dst.copy_from_slice(data); }
        ready_q.push(slot).map_err(|_| reject)
    }
}
```

#### f) Abnahmetests und Messprotokoll (Gate B-1 / B-2)

1. **Gate B-1 (Offene Last, CO-korrigiert):** 10.000 L1-Queries (50 QPS, Frist 20 ms) parallel zu 10 QPS L2-Queries (200 ms) und 50 Docs/s Schreiblast. Schwelle (ungedrosselter Host): L1 p99-Overrun ≤ 5 ms (auf unkonfiguriertem Standard-Linux unter Last: p95 ≤ 5 ms, p99 ≤ 10 ms), Task-Auslauf nach Cancel ≤ 2 ms, 0 L1-Rückstau.
    
2. **Gate B-2 (****`try_observe`** **gegen 500-ms-****`fsync`****-Stall):** `FaultVfs` blockiert `fsync` 500 ms lang; 100.000 `try_observe`-Aufrufe aus 4 Threads → **p99,9 ≤ 100 µs**, 0 verlorene P0-Tickets (Loom-Test), `CTX_ERR_P0_OVERFLOW` bei Sättigung distinkter P0-Codes.
    

#### g) Risiken und Restunsicherheit

Thermisches Throttling auf passiv gekühlten ARM64-Boards kann die CPU-Leistung plötzlich halbieren und muss über `PressureMonitor` als `degraded_signals` gemeldet werden. `crossbeam-queue` muss über `cargo audit` laufend überwacht werden.

  

#### h) Folgen für Backlog-IDs und Formateinfluss

- **Ändern:** `B-704` (P2: eigener `ComputePool` mit L1/L2-Queues), `B-45` (Atomar-Cancel-Flag, `STOP_TAKT` in `contextra-text/src/search.rs` von `256` auf `64`, OS-Vorbedingungen in Gate B-1), `B-46` (`ArrayQueue<Box<ObserveSlot>>`-Slab-Pool).
    
- **Formateinfluss:** **Kein Formatbruch** (`STORE_FORMAT = 8`).
    

---

### P7 · Abgeleitete Daten gegen Art. 17 DSGVO (Tier 2)

#### a) Kernaussage

Aktuelle Benchmarks (2025/2026) belegen, dass GraphRAG Vanilla-RAG auf einfachen Faktenfragen sogar unterliegt und seine Vorteile fast ausschließlich bei Multi-Hop- und strukturierten Relationsfragen entfaltet — ohne LLM-Extraktion bleibt automatischer NLP-Graphaufbau auf lokalen B2B-Korpora schwach. Für Release 1.1 erhalten deshalb ausschließlich das gehärtete `_ctx.relations` + PathRAG (für strukturierte Relationen) und **subjekt-partitionierte Stufe-1-Konsolidierung** ein Go, während Leiden, automatische B2B-Extraktion und Stufe 2/GASP gestrichen bzw. auf 1.2+ verschoben werden.

  

#### b) Stand der Technik mit Quellen

**Ist-Zustand im Code:** `contextra-engine/src/relations/` (`_ctx.relations`, `RelationIndex`, PathRAG `find_paths`) existiert im Code, aber `B-708` (`ErasureLayer`/`c1`–`c7` + `should_stop`) ist offen (**Statisch geprüft**). `contextra-graph` (`CsrGraph`, Forward-Push PPR, bitemporal, `GraphErasure`) existiert in Ring 0, verstößt jedoch durch `ahash::AHashMap` gegen `R-3` (`B-44d`, **Statisch geprüft**).

  

**Q7.1 Evidenz 2024–2026 für Graph- und Relations-Retrieval:** **GraphRAG-Bench** (Xiang et al., `2506.05690v3`, Feb. 2026, **Evidenz B**, _Übertragbar: teilweise — nutzt LLM-Extraktion_) zeigt eine klare Aufgabentrennung: Auf Level-1-Einzelpassagen-Fragen **unterliegt GraphRAG Vanilla-RAG** (z. B. −13,4 % auf Natural Questions und −16,6 % auf zeitkritischen Fragen), weil Graph-Expansion irrelevante Redundanzen einspeist. Erst auf **Level 2–3 (Multi-Hop-Reasoning und übergreifende Synthese)** gewinnt GraphRAG deutlich (HippoRAG 87,9–90,9 % Evidence Recall, HippoRAG 2 85,8–87,8 % Context Relevance). Ein systematischer Review von 38 Primärstudien (2026) und **LogicRAG** (`2508.06105`) bestätigen zudem, dass Microsoft GraphRAG, LightRAG, HippoRAG 2, PathRAG und LazyGraphRAG entscheidend von **LLM-gestützter Entitäts- und Triplet-Extraktion** abhängen. Ohne In-Process-LLM (offline Kern) liefert rein regelbasierte NLP-Extraktion auf freien deutschen B2B-Texten brüchige Graphen — echte Stärke entsteht nur auf **explizit strukturierten Relationen** (Physical-AI-Beobachtungen `LOCATED_IN`/`PLACED`/`CAUSED_BY`, Aktenzeichen-/Vertragsverweise). **Go/No-Go-Urteil für Release 1.1:**

  

- **GO (1.1):** `_ctx.relations` + `RelationIndex` (nach `B-708` `c1`–`c7`) + PathRAG `find_paths` für strukturierte/explizite Relationen.
    
- **BEDINGTES GO (1.1, Feature** **`graph`** **aus):** `contextra-graph` (`CsrGraph` + Forward-Push PPR) erst nach `ahash → DetMap` (`B-44d`) und bestandenem G3-Gate (Δ nDCG@10 ≥ +0,02).
    
- **NO-GO in 1.1 (streichen/verschieben):** **Leiden-Communities**, automatische B2B-Freitext-Extraktion, Kantenverstärkung (`hebb`/`pher`), **Stufe-2-Konsolidierung + GASP** (bleiben 1.2+).
    

**Q7.2 Löschen in abgeleiteten Strukturen (Multi-Source, Leiden, Hubs):** Bei Entitäten aus mehreren Quelldokumenten reicht ein entitätsweites `provenance_docs` nicht: **Jede Kante und jedes Attribut** benötigt eine eigene `source_docs`-Menge, sodass `erase(doc_A)` exakt die aus A stammenden Kanten/Attribute tilgt und die Entität selbst erst bei leerem `provenance_docs` entfällt (`INV-GRAPH-DEL-1`). Bei **Leiden-Clustering** können einzelne Kantenlöschungen Community-Grenzen global verschieben; selbst **Dynamic Frontier (DF) Leiden** (Sahu, `2405.11658`, 2024, **Evidenz B**, _Übertragbar: teilweise_) muss betroffene Communities neu verfeinern und alle daraus abgeleiteten Zusammenfassungen invalidieren — ein weiterer zwingender Grund gegen Leiden in 1.1. Bei **Hub-Entitäten (10.000+ Kanten)** löst ein zweistufiges Verfahren den Zielkonflikt zwischen sofortiger Unsichtbarkeit und begrenzter Löschlatenz (`INV-GRAPH-LOCAL-1`): In `Gated` maskiert `ReadGate` / `AllowedSources` in **O(1) (< 1 ms)** anhand der `source_doc_id` jeder Kante (im `GraphIndex`-Port bereits vorgesehen); die physische Bereinigung arbeitet danach bis 1.000 Hyperkanten synchron und den Rest I/O-gedrosselt über die persistente Queue ab, wobei `DeletionProof` zwingend `pending_graph_ops(subject) == 0` voraussetzt (`INV-DELETE-1`).

  

**Q7.3 Konsolidierung gegen Art. 17 DSGVO:** Gemäß **EDPB Opinion 28/2024**, **WP29 Opinion 05/2014** und **DIN EN ISO/IEC 27555:2025** bleiben konsolidierte Zusammenfassungen und Zentroide aus personenbezogenen Quellen personenbezogen, solange Singling-out, Linkability und Inversion nicht ausgeschlossen sind. Weder k-Anonymität (schützt im Hochdimensionalen nicht gegen Singling-out) noch Differential Privacy (zerstört Utility bei kleinen lokalen Clustern n < 50 und schützt extraktive Textzitate nicht) lösen dieses Problem für lokale Edge-Korpora. Die einzig robuste Lösung ist **strikte Subjekt-Partitionierung der Stufe-1-Konsolidierung**: Clustering (`θ_cons = 0,90` + Transitivity Veto ≥ 0,80) darf ausschließlich Dokumente mit **identischer** **`subject_id`** (oder explizit PII-freie Systembeobachtungen mit `subject_id = None`) bündeln. Dann greift `D-203` (sofortige Löschung aller transitiven Ableitungen) ohne jeden Kollateralschaden für andere Betroffene.

  

**Q7.4 Messmethodik (Stufe 1, GASP, Faithfulness):** Der Rekonstruktionsfehler der Stufe 1 sollte nicht nur als Kosinus-Abstand, sondern als relativer Retrieval-Verlust Δ nDCG@10 zwischen Roh-Episoden und konsolidierten Knoten (≤ 3 % bei ≥ 5× Verdichtung) gemessen werden. Für Faithfulness-Bewertungen (GASP in 1.2) warnt die aktuelle Literatur 2025/2026: **RAGAS, AlignScore (Zha et al. 2023) und VeriScore** erreichten auf logisch fehlerhaften Reasoning-Traces bei 95 % Retention nur **11,0–40,8 % Recall** (**Evidenz B**, _Übertragbar: ja_); globale menschliche Labels leiden unter **Averaging Bias**, und Zero-Shot-LLM-Judges verzerren systematisch. Belastbare Faithfulness-Gates erfordern daher satz-/claim-basierte Entailment-Prüfer (MiniCheck / **FaithJudge**, `2505.04847`, Few-Shot-Human-Anker) plus ≥ 20 % blinde menschliche Gegenannotation.

  

#### c) Optionenmatrix

|**Option**|**Korrektheitsgarantie (Art. 17)**|**RAM**|**Latenz**|**Komplexität (LOC)**|**Determinismus**|**Lizenz**|**Reife**|
|---|---|---|---|---|---|---|---|
|**O1: 1.1 nur** **`_ctx.relations`** **+ PathRAG (strukturiert) + Subjekt-partitionierte Stufe 1; kein Leiden/Auto-NLP**|**100 %** (O(1)-Gate + `D-203` ohne Kollateralschaden)|+5–15 MiB|+1–3 ms (nur bei Ankern)|~1.000 LOC|100 %|Eigen|Hoch|
|**O2: Volle Verschmelzung inkl. Leiden + Auto-NLP + subjektübergreifende Konsolidierung in 1.1**|Hoch-Risiko (Kaskadensturm, Leiden-Drift, EDPB-Konflikt)|+40–80 MiB|+10–30 ms|~4.500 LOC|Mittel (`ahash` offen)|Eigen|Niedrig|
|**O3: Graph & Konsolidierung komplett aus 1.1 streichen**|100 %|0|0|0|100 %|Eigen|Hoch (verliert Physical-AI-Weltmodell)|

#### d) Empfehlung mit Begründung und Verwerfungsgründen

**Empfehlung: Option O1** — präzisiert `D-200`, `D-202` und `D-203` für Release 1.1. **O2** widerspricht der GraphRAG-Bench-Evidenz ohne LLM-Extraktion und erzeugt unbeherrschbare Art.-17-Kaskaden.

  

#### e) Rust-Umsetzungsskizze

Zielcrate: `contextra-engine` (Ring 3, `#![forbid(unsafe_code)]`, Zero-Panic). Bezug auf `RelationIndex`, `ErasureLayer`, `LayerScanner`.

  

```rust
// crates/contextra-engine/src/relations/erasure.rs (Ring 3, B-708, c1-c7)
use contextra_ports::erasure::{ErasureLayer, LayerError, PurgeCx, PurgeOutcome, ResolvedScope};
use contextra_ports::scanner::{LayerScanner, WitnessLayer};
use contextra_ports::BoxFuture;

pub struct RelationErasureLayer { /* Arc<RelationIndex> + persistente pending_graph_ops Queue */ }

impl ErasureLayer for RelationErasureLayer {
    fn layer(&self) -> WitnessLayer { WitnessLayer::Custom("RelationIndex".to_owned()) }
    /// O(1) RAM-Maskierung über source_doc_id (< 1 ms, auch bei 50k-Hub-Entitäten).
    fn on_gate<'a>(&'a self, scope: &'a ResolvedScope) -> BoxFuture<'a, Result<(), LayerError>> {
        let _ = scope; Box::pin(async { Ok(()) })
    }
    /// Bis 1.000 Hyperkanten synchron, Rest über persistente Queue (INV-GRAPH-LOCAL-1); Cursor-resumierbar.
    fn purge<'a>(&'a self, scope: &'a ResolvedScope, cx: &'a PurgeCx<'a>) -> BoxFuture<'a, Result<PurgeOutcome, LayerError>> {
        let _ = (scope, cx); Box::pin(async { Err(LayerError::transient("stub")) })
    }
    fn scanner(&self) -> &dyn LayerScanner { unimplemented!() /* im Produktivcode: &self.scanner */ }
}
```

_(Hinweis: Im Produktivcode liefert_ _`scanner(&self)`_ _die Feldreferenz_ _`&self.scanner`_ _ohne_ _`unimplemented!`_ _— Zero-Panic-Regel_ _`R-1`__.)_

  

#### f) Abnahmetests und Messprotokoll (Gate B-6 Graph/Konsolidierung)

1. **Konformanz** **`c1`****–****`c7`** **+** **`k1`****–****`k2`** auf `RelationErasureLayer` und `GraphErasure` (100 % grün).
    
2. **Hub-Backpressure-Test:** Entität mit 25.000 Kanten, Löschung einer Quelle → `Gated` < 2 ms, sofort 0 sichtbare Kanten, Queue-Abbau ≤ 1.000 Kanten/Tick, `DeletionProof` erst bei `pending_graph_ops == 0`.
    
3. **Qualitäts-Gate (G3):** Δ nDCG@10 ≥ +0,02 auf ≥ 400 Multi-Entity-Fragen (gepaarter Permutationstest, p < 0,01) bei 0 Regression auf Level-1-Fragen (Δ ≥ −0,005).
    

#### g) Risiken und Restunsicherheit

Subjekt-partitionierte Konsolidierung setzt voraus, dass Aufrufer `subject_id` konsequent pflegen; unmarkierte Dokumente (`subject_id = None`) dürfen in `Regulated` fail-closed nicht mit PII-Dokumenten zusammengeführt werden.

  

#### h) Folgen für Backlog-IDs und Formateinfluss

- **Ändern:** `B-708` (P2: `RelationErasureLayer` + `c1`–`c7` + `should_stop`), `B-44d` (P2: `ahash → DetMap` in `contextra-graph`).
    
- **Streichen / Verschieben aus 1.1:** Leiden, automatische B2B-NLP-Extraktion und `hebb`/`pher`-Edge-Reinforcement nach 1.2+.
    
- **Neu:** `B-712` (P3/1.1: Subjekt-Partitionierung in Stufe-1-Konsolidierung + Per-Edge-Provenienz).
    
- **Formateinfluss:** **Kein Formatbruch** (`STORE_FORMAT = 8`).
    

---

### P8 · Evaluationsvalidität, Fusion, Kalibrierung, Abstention (Tier 2)

#### a) Kernaussage

Die historische 31-Szenarien-Baseline hat eine statistische Power unter 0,10 und taugt nicht als Qualitäts-Gate; zum Nachweis von Δ nDCG@10 = 0,02 (Power 0,80, BH-FDR) sind **N = 500–800 gepaarte, real annotierte Queries** auf deutschen Benchmarks und Domänenfragen erforderlich. Zudem weist der Code einen gravierenden **RRF-Gewichtsdreher** auf (`Vector 1,0` vs. `Text 0,65`), und die Abstention-Schwellen in Gate B-6 (`AUROC ≥ 0,80`, `ECE ≤ 0,05`) sind ohne Cross-Encoder-Reranker empirisch überzogen.

  

#### b) Stand der Technik mit Quellen

**Ist-Zustand und Code-Widerspruch:** Die gespeicherte Recall-Baseline stützt sich auf 31 Szenarien (**Verifiziert**); `storebench` nutzt 320 synthetische deutsche Paraphrasen und `r1.rs` 60 synthetische Fragen (**Statisch geprüft**). **Schwerer Code-Widerspruch:** `contextra-engine/src/search/fusion.rs` gewichtet standardmäßig **Vector** **`1,0`** **/ Text** **`0,65`** **/ Tertiär** **`0,35`** und `contextra-types` definiert `DEFAULT_RRF_WEIGHTS = (0.5, 0.325, 0.175)`, während SPEC §6.1 **Text** **`0,65`** **/ Vector** **`0,35`** festschreibt.

  

**Q8.1 Stichprobenumfang, Statistik und Annotationsprotokoll:** Nach Sakai (SIGIR '16, **Evidenz A**, _Übertragbar: ja_) und direkter Power-Berechnung ($N = \lceil (z_{\alpha/2} + z_\beta)^2 (\sigma_\Delta / \Delta)^2 \rceil$) erfordert der Nachweis von Δ nDCG@10 = 0,02 (Power 0,80) bei typischer gepaarter Standardabweichung σ_Δ = 0,15–0,20 im Einzelvergleich (α = 0,05) **N = 442–785 Queries** und bei fünf parallelen Systemvergleichen unter BH-FDR (effektives α ≈ 0,01) **N = 657–1.168 Queries**. Als Testverfahren ist der **gepaarte Permutationstest** (10.000 Permutationen) oder BCa-Bootstrap dem Sign-/Wilcoxon-Test vorzuziehen, da letztere auf nDCG bei großen Stichproben verzerrte Typ-I-Fehlerraten aufweisen.

  

Zwei peer-reviewte Arbeiten von 2025 begründen zwingend den Verzicht auf rein synthetische Goldsets und blinde LLM-Judges: **Balog, Metzler & Qin** (SIGIR '25, `2503.19092`, **Evidenz A**, _Übertragbar: ja_) wiesen erstmals empirisch einen signifikanten Bias von LLM-Judges zugunsten LLM-basierter Ranker und LLM-generierter Texte nach; **Rahmani et al.** (CIKM '25, `2506.10301`, **Evidenz A**, _Übertragbar: ja_) bestätigten per Linear-Mixed-Effects-Modell signifikante Verzerrungen absoluter Leistungswerte auf synthetischen Testsammlungen (während relative Rangfolgen stabiler bleiben). Das wirtschaftlich optimale **Annotationsprotokoll** kombiniert kostenfreie, menschlich annotierte deutsche Benchmarks (`GerDaLIR` + `MIRACL-DE` + `GermanQuAD`, N = 400–600) mit **200 menschlich annotierten Domänen-/Kennungs-Queries** (Depth-20-Pooling, 4-stufige Skala 0–3, 20 % Doppelannotation mit Ziel Krippendorff's α ≥ 0,67; Aufwand ~17 Personenstunden / ~1.500–2.000 €).

  

**Q8.2 Deutsche Benchmarks (Stand 2026):** **MMTEB /** **`MTEB(deu, v1)`** (Enevoldsen et al., ICLR '25, `2502.13595`, **Evidenz A**, _Übertragbar: ja_) umfasst **GermanQuAD** (Wikipedia QA, CC-BY-4.0), **GermanDPR**, **GerDaLIR** (deutsches Recht, 123k Urteile — realistisch anspruchsvoll, nDCG oft 0,15–0,45 statt > 0,90 auf Wikipedia), **XMarket** und **MIRACL(de)** (Wikipedia Hard Negatives, Apache-2.0). Seit 2026 ergänzt **`RTEB(deu, beta)`** juristische, medizinische und geschäftliche Korpora inkl. geschützter Splits. Entscheidend für die Modellauswahl: Gesamt-MMTEB-Rankings korrelieren schlecht mit deutschem Fach-Retrieval — so liegt `multilingual-e5-large-instruct` im Gesamt-MMTEB vor `bge-m3`, verliert jedoch auf deutschem MIRACL-Retrieval deutlich gegen `bge-m3`.

  

**Q8.3 Score-basierte Abstention und Conformal Risk Control:** Empirische Studien zeigen die engen Grenzen reiner First-Stage-Abstention: Auf SQuAD 2.0 erreichte eine hybride RAG-Pipeline ohne starken Cross-Encoder lediglich **AUROC 0,5475 und ECE 0,1144** (Aug. 2025, **Evidenz C**, _Übertragbar: teilweise_); auch auf juristischem RAG garantiert gute Wahrscheinlichkeitskalibrierung noch keine trennscharfe Abstention (2026). **Conformal Risk Control (CRC)** (Angelopoulos et al., ICLR '24, `2208.02814`, **Evidenz A**, _Übertragbar: ja_) kontrolliert das erwartete Risiko über die Schwellenwahl:

  

$$\hat{\lambda} = \inf \left\{ \lambda : \frac{n}{n+1}\hat{R}_n(\lambda) + \frac{B}{n+1} \le \alpha \right\}$$

mit einer Enge von 2B/(n+1) — für eine Fehlermarge ≤ 0,01 werden n_cal ≥ 200–500 Kalibrier-Queries (davon ≥ 100 unbeantwortbare) benötigt. Unter Domänen-Shift bricht die Austauschbarkeit und verlangt Covariate-Shift-Gewichtung oder kundenspezifische Re-Kalibrierung. **Plausibilitätsurteil Gate B-6:** `ECE ≤ 0,05` und `AUROC ≥ 0,80` (bei 20 % Unanswerables) sind **mit Cross-Encoder-Logit plausibel, ohne Reranker unrealistisch** → Gate B-6 in zwei Stufen aufteilen (`First-Stage: ECE ≤ 0,06, AUROC ≥ 0,75`; `Mit Reranker: ECE ≤ 0,05, AUROC ≥ 0,82`).

  

**Q8.4 Fusion, Ranking und deutsches BM25 (2025–2026):** **Bruch et al.** (ACM TOIS '23, `2210.11934`, **Evidenz A**, _Übertragbar: ja_) zeigten, dass eine linear normierte **Konvexe Kombination (CC)** RRF sowohl in-domain als auch out-of-domain übertrifft, sobald α auf einer kleinen gelabelten Menge abgestimmt wird (Sekundäranalysen nennen ~40 Queries). **Louis et al.** (`2409.01357`, Sept. 2024, **Evidenz B**, _Übertragbar: ja — nicht-englisches Recht_) nuancieren dies entscheidend: Im **Zero-Shot-Betrieb** hilft Hybrid-Fusion (RRF wie CC) zuverlässig, bei **in-domain feingetunten Modellen** schadet ungewichtete Fusion hingegen und verlangt sorgfältig getunte CC-Gewichte! Query-adaptives α nutzt den bereits vorhandenen Kennungs-Tokenizer (`is_identifier`): Kennungs-/Aktenzeichen-Queries → α_dense ≈ 0,25–0,35 (BM25 dominiert); konzeptionelle Fragen → α_dense ≈ 0,65–0,75. Beim **CPU-Reranking ≤ 150 M Parameter** benötigte `cross-encoder/mmarco-mMiniLMv2-L12-H384-v1` (118 M, Apache-2.0) in einem NAS-CPU-Benchmark (FP32, **Evidenz C**) 178–409 ms; die Vorgabe ≤ 100 ms auf CPU ist daher realistisch nur mit **ONNX INT8-Quantisierung und Top-20–25 Paaren** (statt 50) einzuhalten. Für deutsches BM25 belegen Braschler & Ripplinger (IR Journal 2004) und Savoy (CLEF '04, **Evidenz A**) ~+10 % Effektivitätsgewinn durch Decompounding + leichtes Stemming bei `k1 = 1,2–1,5` und `b = 0,75`. Ergänzend bestätigen Qu, Tu & Bao (NAACL '25 Findings, `2410.13070`) und Shaukat et al. (`2603.06976`, März 2026), dass struktur- und absatzbasiertes Chunking semantischem LLM-Chunking im Kosten-Nutzen überlegen bleibt, und Hines et al. (`2403.14720`, März 2024) belegen den Nutzen von Spotlighting/Datamarking (ASR < 2 % statt > 50 %) für Contextras Packer-Rahmung.

  

**Q8.5 Gedächtnis-Benchmarks:** **LongMemEval** (Wu et al., ICLR '25, `2410.10813`), **LoCoMo** (Maharana et al., ACL '24, `2402.17753`) und **MemoryAgentBench** (Hu et al., ICLR '26, `2507.05257`) testen Dialog-Verläufe ohne echte Bitemporalität oder physische Sensorbeobachtungen. Zudem dokumentiert **Veracium** (`2607.21962`, Juli 2026, **Evidenz C**) ein Audit, das **6,4 % fehlerhafte Answer-Keys in LoCoMo** (99/1.540) nachwies, während Lysenstøen (`2606.04194`, Juni 2026, **Evidenz C**) zeigt, dass Fusionsgewinne auf LoCoMo (+8,8–17,2 pp) auf LongMemEval-S verblassen und Cross-Encoder dort sogar schaden können. Für Physical AI sollte `contextra-bench` daher einen deterministischen **Ground-Truth-First-Beobachtungs-Generator** (Validitätsintervalle, Widersprüche, As-of-Queries nach Veracium-Prinzip) einführen.

  

**Q8.6 Einordnung der 44 offenen Berichtsfragen (Transparenzhinweis):** Da `docs/research/` im Datenpaket fehlt, sind die exakten Einzelwortlaute der 44 Fragen nicht verifiziert; auf Themenblock-Ebene gilt jedoch eine klare Priorisierung: **Durch Recherche klärbar** (sofort entscheidbar) sind Block D (Flash-FTL, EDPB CEF 2025 / Opinion 28/2024, `B-500`), Block A (Crash-Taxonomie, `fsyncgate`, `B-22`) sowie theoretische Anteile von G (GraphRAG-Bench, Leiden) und K (`contextra-adapt`-Mathematik, CRC). **Zwingend durch Messung am Referenzgerät (R1/R2) zu klären** sind in absteigendem Wert/Aufwand-Verhältnis: (1) H-Block (SQ8-Crossover K* und NaviX/RACORN auf R1 AVX2 vs. R2 NEON, 2 Tage), (2) B-Block (RSS-Profiling `dhat`/`heaptrack`, `mimalloc` vs. glibc, Kaltstart-Delta, 2 Tage), (3) E-Block (CC vs. RRF + adaptives α + SQ8-Recall auf `GerDaLIR`/`MIRACL-DE`, 3 Tage), (4) K-Block (Kalibrier-ECE/AUROC ohne vs. mit INT8-Reranker, 3 Tage) und (5) G-Block (PathRAG Δ nDCG@10 auf strukturierten Multi-Entity-Queries, 3 Tage).

  

#### c) Optionenmatrix

|**Option**|**Validität / Power**|**RAM**|**Latenz**|**Komplexität (LOC)**|**Determinismus**|**Lizenz**|**Reife**|
|---|---|---|---|---|---|---|---|
|**O1: Deutsche 3-Säulen-Eval (N ≥ 600) + RRF-Fix +** **`ConvexMinMax`** **(adaptives α) + gestuftes Gate B-6**|Power ≥ 0,80 für Δ = 0,02 (BH-FDR); kein Synthetik-Bias|0 (Bench)|0 ms (CC) / +60–90 ms (opt. INT8 Top-25)|~1.100 LOC|100 %|Apache-2.0 / CC-BY-4.0|Hoch|
|**O2: Beibehaltung 31 Szenarien / 320 Paraphrasen + fixes RRF + fixes** **`τ = 0,35`**|Statistisch blind (Power < 0,10); Gewichtsdreher bleibt|0|0|0|100 %|Eigen|Unzureichend|

#### d) Empfehlung mit Begründung und Verwerfungsgründen

**Empfehlung: Option O1** — sofortige Korrektur des RRF-Gewichtsdrehers, Ergänzung von `ConvexMinMax` mit kennungs-adaptivem α (RRF als Zero-Shot-Fallback), Aufbau der deutschen 3-Säulen-Suite (N ≥ 600) und Differenzierung von Gate B-6 mit Split-CRC statt fixem `τ_abstain = 0,35`. **O2** verfehlt jede statistische Trennschärfe.

  

#### e) Rust-Umsetzungsskizze

Zielcrates: `contextra-types` (Ring 0), `contextra-engine` (Ring 3), `contextra-bench` (Tooling).

  

```rust
// crates/contextra-types/src/constants.rs (R-14: einzige Quelle!)
pub const DEFAULT_TEXT_WEIGHT: f64 = 0.65;
pub const DEFAULT_VECTOR_WEIGHT: f64 = 0.35;

// crates/contextra-engine/src/search/fusion.rs (Ring 3, Zero-Panic)
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FusionMode {
    WeightedRrf { k: f64, text_w: f64, vec_w: f64 },          // Zero-Shot-Fallback
    ConvexMinMax { alpha_dense: f64, adaptive_id_alpha: f64 }, // Bruch et al. (2210.11934)
}

pub struct ConformalAbstainer {
    threshold_lambda: f64, // via Split-CRC auf Rohsignal-Features kalibriert (nie auf RRF!)
    calibration_n: usize,
}
```

#### f) Abnahmetests und Messprotokoll (Gate B-6)

1. **Retrieval-Power-Gate:** Gepaarter Permutationstest (10.000 Permutationen, BH-FDR) über N = 600 Queries (200 `GerDaLIR` + 200 `MIRACL-DE` + 200 Domäne/Kennungen) mit 95-%-BCa-CI.
    
2. **Abstention-Gate (revidiert):** Kalibrierung auf n_cal = 500 (davon 100 unbeantwortbar), disjunkter Holdout n_test = 500 (20 % unbeantwortbar): First-Stage `ECE ≤ 0,06`, `AUROC ≥ 0,75`; mit ONNX-INT8-Reranker (Top-25, CPU ≤ 100 ms) `ECE ≤ 0,05`, `AUROC ≥ 0,82`; Falschablehnung ≤ 5 %.
    

#### g) Risiken und Restunsicherheit

Domänenwechsel beim OEM-Kunden verletzt die Split-CRC-Austauschbarkeit; vor Produktivschaltung von Abstention ist eine 50–100-Query-Kundenkalibrierung (`contextra eval --calibrate`) vorzusehen.

  

#### h) Folgen für Backlog-IDs und Formateinfluss

- **Ändern:** `B-709` (RRF-Gewichtsdreher korrigieren), `B-34` (`GerDaLIR`/`MIRACL-DE`-Loader + Permutationstest/BH-FDR).
    
- **Neu:** `B-713` (P2: `FusionMode::ConvexMinMax` + Kennungs-adaptives α), `B-714` (P3/1.1: Ground-Truth-First-Beobachtungs-Benchmark).
    
- **Formateinfluss:** **Kein Formatbruch** (`STORE_FORMAT = 8`).
    

---

### P9 · Regulatorik und Offline-Zeitmodell (Tier 3)

#### a) Kernaussage

Am Stichtag 17.12.2026 gelten die **CRA-Meldepflichten bereits seit 11.09.2026** (Vollanwendung 11.12.2027) und die **EU-Maschinenverordnung ab 20.01.2027**, während der **Digital Omnibus on AI (VO (EU) 2026/1744)** die Hochrisiko-Fristen des EU AI Act verbindlich auf 02.12.2027 (Anhang III) bzw. 02.08.2028 (Anhang I) verschoben hat. Für den asymmetrischen Offline-Konservatismus in `Regulated` wird **`OFFLINE_PII_GRACE = 7 Tage`** festgelegt, und der Lizenzwechsel auf **AGPLv3 + OEM-Lizenz** muss mit CLA vor ersten externen PRs erfolgen. _(Hinweis: Die folgende Darstellung stützt sich auf Primärtexte und stellt keine Rechtsberatung dar.)_

  

#### b) Stand der Technik mit Quellen

**Q9.1 Gesetzliche Fristen und Defaults:** **EU AI Act (VO (EU) 2024/1689) Art. 19 Abs. 1 & Art. 26 Abs. 6** fordern mindestens **6 Monate** (`180 Tage`) Log-Aufbewahrung für Hochrisiko-KI-Systeme, _sofern Unions- oder nationales Recht (insbesondere Datenschutzrecht) nichts anderes vorsieht_ (**Evidenz A**, _Übertragbar: ja_). Im deutschen Handels- und Steuerrecht (**§ 257 HGB, § 147 AO**, reformiert seit 01.01.2025 durch das 4. BEG) gelten **6 Jahre** (`2.190 Tage`, Handelsbriefe), **8 Jahre** (`2.920 Tage`, Buchungsbelege — gesenkt von 10 auf 8 Jahre!) und **10 Jahre** (`3.650 Tage`, Bücher/Jahresabschlüsse, **Evidenz A**, _Übertragbar: ja_). Die **EU-MDR (VO (EU) 2017/745) Art. 10 Abs. 8** verlangt **10 Jahre** (nicht-implantierbar) bzw. **15 Jahre** (implantierbar) für technische Dokumentation (**Evidenz A**, _Übertragbar: ja_); die **MaschinenVO (EU) 2023/1230** verlangt **10 Jahre** für technische Doku und **5 Jahre** (`1.825 Tage`) für Software-Änderungsprotokolle (**Evidenz A**). Die „30 Tage“ für PII in Logs entstammen keinem Gesetz, sondern der Praxis von BayLDA und BSI-Datenschutzerklärung, während für reine Webserver-IP-Logs oft 7 Tage angesetzt werden. **Revision:** `StandardPii(max_ttl_days = 30)` bleibt als allgemeiner Default (7 Tage für Zugriffslogs konfigurierbar); `StatutoryLog` ergänzt `2920` (8 J. HGB/AO) und `3650` (10 J. MDR/MVO). Der Konflikt Löschpflicht vs. Aufbewahrungspflicht wird durch das PII-freie Audit-Log (opake IDs + gesalzene Hash-Commitments) und `Hold-DEK` (`Restricted`) sauber getrennt.

  

**Q9.2 Vertrauenswürdige Offline-Zeit und** **`OFFLINE_PII_GRACE`****:** Standard-32,768-kHz-RTC-Quarze driften **±20 bis ±50 ppm** (~1,7–4,3 s/Tag, ~10–26 min/Jahr), TCXO ±1–5 ppm (**Evidenz A**, _Übertragbar: ja_); leere RTC-Batterien springen auf 1970-01-01 und fallen sofort an `rtc_wall < manifest.last_trusted_wall_ms` auf. **TPM 2.0** **`TPMS_CLOCK_INFO`** (`clock` zählt nur Power-On-Zeit, NV-Update-Takt z. B. ~262 s, `safe = NO` nach unordentlichem Shutdown, **Evidenz A**) schützt gegen Zeitrücksetzangriffe im Betrieb, misst aber keine ausgeschaltete Lagerzeit. Host-seitiges **NTS (RFC 8915)** liefert authentifizierte Wanduhr ohne Kern-Egress (`INV-EGRESS-1`, **Evidenz A**). Da Container `/proc/sys/kernel/random/boot_id` standardmäßig mit dem Host teilen, kombiniert Contextra `(host_boot_id, process_start_boottime_ns)` über `CLOCK_BOOTTIME` (überlebt Suspend). **Festlegung** **`OFFLINE_PII_GRACE = 7 Tage`** **(168 h, konfigurierbar 1..30 Tage, ≤ max_ttl_days):** Ohne verifizierte RTC (`wall >= last_trusted_wall_ms`) oder NTS-Sync zählt Contextra `unverified_uptime_ns` und `unverified_boot_count`; ab > 7 Tagen Uptime oder > 14 ungeprüften Boots sperrt `Regulated` neue `StandardPii`-Schreibvorgänge (`PolicyViolation`) und setzt Alt-PII nahe Ablauf vorsorglich auf `Gated`, bis ein verifizierter Sync rückwirkend abbaut.

  

**Q9.3 Cyber Resilience Act (VO (EU) 2024/2847) — Primärdaten Stand 17.12.2026:** Veröffentlicht ABl. L 20.11.2024, in Kraft seit 10.12.2024; Kapitel IV (Benannte Stellen) seit 11.06.2026; **Art.-14-Meldepflichten (24h Frühwarnung / 72h Meldung / 14d–1m Abschlussbericht an ENISA SRP + CSIRT) sind seit 11.09.2026 anwendbar** — über Art. 69 Abs. 3 auch für Bestandsprodukte! **Vollanwendung (Anhang I inkl. sicherem Löschen Teil I § 2(m), SBOM Teil II § 1, ≥ 5 J. Support, CE) folgt am 11.12.2027** (Bußgelder bis 15 Mio. € / 2,5 % Umsatz, **Evidenz A**, _Übertragbar: ja_). Dual-Licensing (AGPLv3 + kommerzielle OEM-Lizenz) begründet kommerzielle Tätigkeit → Contextra unterliegt den CRA-Herstellerpflichten (Standard-Klasse, interne Kontrolle Anhang VI; OEM-Komponente liefert technische Doku + SBOM). Rust-Toolchain: **CycloneDX 1.6** via `cargo-cyclonedx` (v0.5.10) und Einbettung in jedes Release-Binary per **`cargo-auditable`** (v0.7.8).

  

**Q9.4 EU AI Act (nach Digital Omnibus!) und MaschinenVO 2023/1230:** Die **Verordnung (EU) 2026/1744 („Digital Omnibus on AI“)** vom 08.07.2026 (ABl. 24.07.2026, **in Kraft seit 27.07.2026**, **Evidenz A**, _Übertragbar: ja_) hat die Hochrisiko-Fristen verbindlich verschoben: **Anhang-III-Hochrisiko-KI gilt ab 02.12.2027**, **Anhang-I-Produkt-KI (Maschinen/Medizin) ab 02.08.2028**, während Art.-5-Verbote (02.02.2025 / 02.12.2026), GPAI (02.08.2025) und Art.-50-Transparenz (02.08.2026; Legacy-Marking-Frist endete 02.12.2026) bereits aktiv sind. Die **EU-Maschinenverordnung (VO (EU) 2023/1230)** gilt verbindlich ab **20.01.2027** (in 34 Tagen!): Software für Sicherheitsfunktionen ist „Sicherheitsbauteil“ (Art. 3 Nr. 3), selbstlernende Sicherheits-KI fällt unter Anhang I Teil A (Benannte Stelle Pflicht), und Schutz vor Korrumpierung gilt ab 20.01.2027 (Anhang III Nr. 1.1.9). `INV-ROB-1` („nie im Regelkreis“) trägt regulatorisch **nur zusammen mit vertraglicher Einsatzgrenze und Freedom-from-Interference-Nachweis des Integrators** (ISO 13849 / IEC 61508).

  

**Q9.5 Lizenzstrategie (****`B-30`****), CLA und Modell-Lizenzen:** Statisches Linken einer AGPLv3-Rust-Crate bildet ein kombiniertes Werk unter AGPLv3 (inkl. § 13 Netzwerkklausel) — optimal für Dual-Licensing, erfordert aber den Lizenzwechsel vor 1.0 (Alleineigentum) und ein **verbindliches CLA** vor dem ersten externen PR. `cargo-deny` darf nur permissive Abhängigkeiten (`MIT`, `Apache-2.0`, `BSD-2/3`, `ISC`, `Zlib`, `Unicode-3.0`) zulassen. ACORN, RACORN, DiskANN und RaBitQ stehen unter MIT/Apache-2.0; bei Modellen sind `bge-m3` (MIT), `nomic-embed-v2` (Apache-2.0) und `Qwen3-Embedding` (Apache-2.0) kommerziell nutzbar, während **`jina-embeddings-v3/v5`** **(CC-BY-NC 4.0) und** **`ModernGBERT`** **(RAIL) für OEMs gesperrt sind**.

  

**Anforderungs-Mapping-Tabelle:**

  

|**Anforderung**|**Primärquelle**|**Technische Umsetzung in Contextra**|**Default**|
|---|---|---|---|
|Schwachstellen-Meldung (24h/72h)|VO (EU) 2024/2847 Art. 14 (ab 11.09.2026)|`cargo-auditable` + `cargo audit` + CVD-Runbook + ENISA-SRP|Pflicht ab sofort|
|SBOM & Sicheres Löschen|VO (EU) 2024/2847 Anh. I Teil I § 2(m), Teil II § 1 (ab 11.12.2027)|`cargo-cyclonedx` (1.6) + `erase(Purged)` + `CryptoShred`|Pflicht vor 1.0|
|Automatisches Logging (≥ 6 Mon.)|VO (EU) 2024/1689 Art. 12, 19, 26(6) + VO 2026/1744 (ab 02.12.2027)|PII-freies RFC-9162-Audit-Log, `StatutoryLog(180)`|`180d` (`365/1825/2920/3650`)|
|Korruptionsschutz / keine Sicherheits-KI|VO (EU) 2023/1230 Anh. III 1.1.9, Art. 3(3) (ab 20.01.2027)|`INV-ROB-1`, `CredentialFile`/TPM2, kein `adapt` in 1.0/1.1|Fail-Closed|
|Speicherbegrenzung & Löschung|DSGVO Art. 5(1)(e), Art. 17; ISO 27555:2025|`StandardPii(30)`, `OFFLINE_PII_GRACE = 7d`, `Hold-DEK`|`30d` / Grace `7d`|

#### c) Optionenmatrix

|**Option**|**Compliance-Abdeckung**|**RAM**|**Latenz**|**Komplexität (LOC)**|**Determinismus**|**Lizenz**|**Reife**|
|---|---|---|---|---|---|---|---|
|**O1:** **`OFFLINE_PII_GRACE = 7d`** **+ RTC/TPM-Check +** **`cargo-auditable`****/****`cyclonedx`** **+ AGPLv3/CLA vor 1.0**|CRA 2026/2027, MVO 01/2027, AI Act 12/2027, DSGVO|+0,1 MiB|< 1 µs|~700 LOC + CI|100 % (`BootClock`)|AGPLv3 + OEM|Hoch|
|**O2: Unbegrenzte Offline-Grace & Lizenzwechsel nach 1.0**|Verletzt Art. 5(1)(e) bei Dauer-Offline; blockiert Dual-Licensing|0|0|~200 LOC|100 %|MIT/Apache|Risiko hoch|

#### d) Empfehlung mit Begründung und Verwerfungsgründen

**Empfehlung: Option O1.** Datierte Compliance-Roadmap: **Sofort (Dez. 2026):** CRA-Art.-14-Prozess (`SECURITY.md`, ENISA SRP) + `cargo-auditable`/`cargo-cyclonedx` + Lizenzwechsel `B-30`/CLA · **20.01.2027:** MaschinenVO-Einsatzgrenze (`INV-ROB-1`) & Integritäts-Doku · **Q2 2027:** Release 1.0 · **02.12.2027:** EU AI Act Anhang III · **11.12.2027:** CRA-Vollanwendung (CE/Anhang I) · **02.08.2028:** AI Act Anhang I / MaschinenVO delegierte KI-Akte.

  

#### e) Rust-Umsetzungsskizze

Zielcrates: `contextra-types` (Ring 0, `B-100`), `contextra-store` (Ring 1, Manifest-Zeitanker).

  

```rust
// crates/contextra-types/src/retention.rs (Ring 0, B-100)
pub const OFFLINE_PII_GRACE_DAYS_DEFAULT: u32 = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetentionClass {
    StandardPii { max_ttl_days: u32 },        // Default: 30 (7 für Access-Logs)
    StatutoryLog { min_retention_days: u32 }, // Presets: 180 (AI Act), 1825 (MVO), 2920 (HGB/AO), 3650 (MDR)
    LegalHold { hold_id: [u8; 16] },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WallClockTrust { RtcBatteryOk, NtsVerified, Unverified { offline_uptime_ns: u64, boots: u32 } }
```

#### f) Abnahmetests und Messprotokoll

- **Offline-Clock-Suite (****`ManualClock`****):** (1) Rücksprung auf 1970 → `Regulated` meldet `WallClockTrust::Unverified` + fail-closed; (2) `CLOCK_BOOTTIME` > 7 d ohne Sync → neue `StandardPii`-Writes mit `PolicyViolation` abgewiesen; (3) nach Sync rückwirkender Abbau über `boot_epoch → wall_offset`.
    
- **CRA-CI-Gate:** `cargo auditable build --release`, `cargo cyclonedx --format json --spec-version 1.6`, `cargo deny check licenses advisories bans` → 0 Fehler, 0 CC-BY-NC-/GPL-Abhängigkeiten.
    

#### g) Risiken und Restunsicherheit

Harmonisierte CRA-Standards (u. a. `EN 40000-1-3`) und MaschinenVO-Normen liegen im Dezember 2026 noch nicht abschließend im EU-Amtsblatt vor; vor Markteintritt bleibt eine fachanwaltliche Prüfung zwingend.

  

#### h) Folgen für Backlog-IDs und Formateinfluss

- **Ändern:** `B-100` (`OFFLINE_PII_GRACE_DAYS_DEFAULT = 7` + Presets `2920`/`3650`), `B-30` (AGPLv3 + CLA vor ersten externen PRs), `B-852` (RTC-Monotoniecheck in `doctor`).
    
- **Neu:** `B-951` (P1: `cargo-auditable` + `cargo-cyclonedx` 1.6 + CRA-CVD-Runbook `SECURITY.md`).
    
- **Formateinfluss:** **Kein Formatbruch** (`STORE_FORMAT = 8`; `last_trusted_wall_ms` als `compat`-Erweiterung).
    

---

### P10 · Mathematik und Gates von contextra-adapt (Release 1.2) (Tier 3)

#### a) Kernaussage

Die mathematische Überprüfung der durch `D-204` „korrigierten“ SPEC-§8.4-Formeln offenbart **drei fundamentale Defekte**: Der Velocity-PI bleibt durch per-Schritt-`round()` in einer Quantisierungs-Totzone (bis +156 % Fehler!) hängen, Discounted-LinUCB fehlt die zweite Varianzmatrix $\tilde{V}_t$ aus Russac et al., und IPS ist gegen eine deterministische Baseline (`Cascade`) mathematisch undefiniert. Zudem ist Gate C mit 1.000 IPS-Entscheidungen für ≤ 1 Pp Non-Inferiority statistisch nicht erreichbar; `contextra-adapt` ist auf vier korrigierte Module und gepaarte Schatten-Evaluation (N ≥ 2.500) zu verschlanken.

  

#### b) Stand der Technik mit Quellen und Formale Korrektheitsprüfung

**Ist-Zustand im Code:** Das Crate `contextra-adapt` existiert nicht im Workspace (**Statisch geprüft**); Spezifikation liegt in SPEC §8.4 (`D-204`).

  

**Q10.1 Korrektheitsurteil je Formel (numerisch simuliert):**

  

|**Modul / Formel (SPEC §8.4)**|**Urteil**|**Begründung & mathematischer Nachweis**|**Korrigierte Formel & hergeleitete Parameter**|
|---|---|---|---|
|**1. Velocity-PI-Latenzregler** $\text{pool}_t = \text{clamp}(\text{pool}_{t-1} + \text{round}(\Delta u_t \cdot \text{span}))$|**FEHLERHAFT**|`round(du · span)` löscht jeden Schritt mit $\\|k_i e \cdot \text{span}\\| < 0{,}5$ komplett! Bei `span = 4` bleibt der Regler für $\\|e\\| < 39{,}1\ \%$ (Simulation: `pool = 3`, +18,5 % stationärer Fehler), bei `Edge`/`Regulated` (`span = 1`) sogar bis **156,2 % Fehler** kleben (Åström & Hägglund, **Evidenz A**, _Übertragbar: ja_).|Kontinuierlicher Akkumulator $u_t = \text{clamp}(u_{t-1} + \Delta u_t, 0, 1)$; Stellglied **nicht** Threadpool (`span ≤ 1` in Edge!), sondern `ef_search` ∈ [16, 256] mit Hysterese ±0,6 um Stufen; $k_p \in [0{,}15; 0{,}30]$, $k_i \in [0{,}10; 0{,}25]$ wegen 1-Step-Totzeit.|
|**2. JSD-CUSUM** $G_t = \max(0, G_{t-1} + J_t - J_{\text{ref}} - \delta_J) > h_J$|**UNTERBESTIMMT**|$J_{\text{ref}}, \delta_J, h_J$ fehlen; unter H₀ skalieren sie mit Binzahl K und Fenstergröße n: $\mathbb{E}[J_t] \approx \frac{K-1}{8n}$, $\sigma_J \approx \frac{\sqrt{2(K-1)}}{8n}$.|Für K = 20, n = 500 (300.000 MC-Fenster): $J_{\text{ref}} \approx 0{,}0048$, $\delta_J = 1{,}0\,\sigma_J$; für 5-Minuten-Fenster (2.016/7d): **$h_J = 5{,}0\,\sigma_J$** (ARL₀ = 4.615 → **0,44 FA/7d**); für 1-Minuten-Fenster (10.080/7d): **$h_J = 6{,}0\,\sigma_J$** (ARL₀ = 16.667 → **0,60 FA/7d**).|
|**3. Catoni-CUSUM** (Catoni 2012)|**KORREKT (unterbestimmt)**|Robustheit gegen schwere Ränder bestätigt (Simulation Student-t(2,2) + 1 % 50×-Spikes: p95-Fehler sinkt von 1,205 auf 0,767); fehlender Skalenparameter α.|$\alpha = \sqrt{2 \ln(1/\delta) / (n \hat{v})}$ mit robuster Varianz $\hat{v} = (1{,}4826 \cdot \text{MAD})^2$.|
|**4. Cholesky-Discounted-LinUCB** (Russac et al., NeurIPS '19, `1909.09146`)|**FEHLERHAFT**|SPEC führt nur _eine_ Matrix $A_a$. Russac et al. (Algorithm 1, **Evidenz A**, _Übertragbar: ja_) zeigen, dass gültige Konfidenzellipsoide **zwei Matrizen** $V_t$ (γ) und $\tilde{V}_t$ (γ²) für $a^\top V_t^{-1}\tilde{V}_t V_t^{-1} a$ erfordern (Regret $O(d^{2/3} B_T^{1/3} T^{2/3})$).|Zweite Matrix $\tilde{V}_a \leftarrow \gamma_b^2 \tilde{V}_a + (1-\gamma_b^2)\lambda I + x x^\top$ ergänzen; direkte `f64`-Cholesky-Faktorisierung auf d ≤ 16 ist numerisch exakt (κ ≤ 49,3, rel. Fehler 1,33 × 10⁻¹⁶, ~1 µs, kein instabiles Downdating).|
|**5. Online-ACI** (Gibbs & Candès, NeurIPS '21, `2106.00170`)|**KORREKT (bedingt)**|Asymptotische Abdeckung unter Shift korrekt (**Evidenz A**, _Übertragbar: teilweise_), aber blind ohne zeitnahe wahre Labels `err_t`!|Nur aktivieren bei vorhandenem Feedback-Kanal (`err_t` innerhalb ≤ 24 h); Schrittweite $\gamma_{\text{ACI}} \in [0{,}005; 0{,}02]$.|
|**6. IPS-Evaluation** gegen deterministische Baseline|**FEHLERHAFT**|Eine deterministische Baseline (`Cascade`) hat Propensity $b(a \mid x) \in \{0, 1\}$ → Division durch 0 für jede abweichende Aktion (Positivity-Verletzung)! Selbst mit Exploration verlangt hohe Varianz **SNIPS** (Swaminathan & Joachims, NIPS '15, **Evidenz A**).|**IPS komplett streichen!** Im Schattenmodus (`INV-ROB-8`) beide Arme parallel auf derselben Anfrage (im Hintergrund-Budget) ausführen → **exakter gepaarter Vergleich** ohne Propensity-Varianz!|

**Q10.2 Statistische Erreichbarkeit von Gate C:** Für Non-Inferiority ≤ 1 Pp (Δ = 0,01, einseitig α = 0,05, Power 0,80) erfordert selbst ein direkter gepaarter Vergleich bei kontinuierlichem nDCG (σ_d = 0,10–0,15) **N = 619–1.392 Entscheidungen** und bei binärer Metrik (p_disc = 0,05–0,10) **N = 3.092–6.183 Entscheidungen**; mit IPS (typische effektive Stichprobengröße ESS ≈ N/4) steigt der Bedarf auf **N = 2.476–24.732**! Gate C mit „≥ 1.000 Entscheidungen via IPS“ ist damit **statistisch nicht erreichbar** und muss auf **N ≥ 2.500 gepaarte Schatten-Entscheidungen** (kontinuierliches nDCG, ohne IPS) korrigiert werden.

  

**Q10.3 Sicherheitsarchitektur (Simplex / ISO 13849 / IEC 61508):** Gemäß der **Simplex-Architektur** (Seto et al. 1998; Sha 2001, **Evidenz A**, _Übertragbar: ja_) darf der unzertifizierte adaptive Regler nie ohne deterministischen **Decision Switch** (harte Parameterklemmen, ≤ 2 % CPU-Quota, sofortiger Rückfall auf `Cascade` bei Drift/Overrun) eingreifen. Zusammen mit MaschinenVO 2023/1230 (Anhang I Teil A für selbstlernende Sicherheitsfunktionen) reicht `INV-ROB-1` („nie im Regelkreis“) **nur dann**, wenn `contextra-adapt` in `Regulated` standardmäßig **deaktiviert** bleibt und der Integrator Freedom from Interference zur Sicherheitssteuerung nachweist.

  

#### c) Optionenmatrix

|**Option**|**Mathematische Korrektheit**|**RAM**|**CPU-Budget**|**Komplexität (LOC)**|**Determinismus**|**Lizenz**|**Reife**|
|---|---|---|---|---|---|---|---|
|**O1: Verschlanktes, korrigiertes** **`contextra-adapt`** **(Akkumulator-****`ef`****-PI, 2-Matrix-D-LinUCB, JSD+Catoni-CUSUM, Schatten-Parallel-Eval; ohne IPS/FC-TS/Replicator)**|**Korrekt** (Russac '19, Catoni '12, Åström)|≤ 4 MiB|≤ 1,5 %|~1.400 LOC|100 %|Eigen|Hoch (1.2)|
|**O2: Unveränderter SPEC-§8.4-Entwurf (****`D-204`****)**|**3 mathematische Defekte**|≤ 6 MiB|≤ 2 %|~2.600 LOC|100 %|Eigen|Defekt|

#### d) Empfehlung mit Begründung und Verwerfungsgründen

**Empfehlung: Option O1** — **kippt bzw. korrigiert Teile von** **`D-204`**: **Streichen** von IPS, `Replicator`, `FC-TS` und Poolgrößen-PI in `Micro`/`Edge`/`Regulated`; **Korrigieren** von Velocity-PI (kontinuierlicher Akkumulator auf `ef_search`), D-LinUCB (2-Matrix-Varianz $\tilde{V}_t$) und JSD-CUSUM (δ_J = 1,0 σ_J, h_J = 5,0–6,0 σ_J je Abtasttakt).

  

#### e) Rust-Umsetzungsskizze

Zielcrate: `contextra-adapt` (Ring 3, Release 1.2, `#![forbid(unsafe_code)]`, Zero-Panic).

  

```rust
// crates/contextra-adapt/src/lib.rs (Ring 3, Release 1.2, Zero-Panic)
pub struct ContinuousVelocityPi {
    u_cont: f64,     // [0.0, 1.0] erhält Integralanteil exakt ohne round()-Verlust
    e_prev: f64,
    kp: f64,         // [0.15, 0.30]
    ki: f64,         // [0.10, 0.25]
    deadband: f64,   // 0.03
    hysteresis: f64, // 0.6 gegen Limit Cycles
    last_ef: usize,
}

pub struct DiscountedLinUcbArm<const D: usize> {
    v_mat: [[f64; D]; D],   // V_t  = gamma   * V_{t-1} + x x^T + (1 - gamma) * lambda * I
    v_tilde: [[f64; D]; D], // V~_t = gamma^2 * V~_{t-1} + x x^T + (1 - gamma^2) * lambda * I
    b_vec: [f64; D],
}
```

#### f) Abnahmetests und Messprotokoll (Gate C revidiert)

1. **Sprungantwort-Test:** Strecke mit 1-Step-Totzeit und ±20 % Lastsprung → Überschwingen ≤ 20 %, Einschwingzeit ≤ 10 Samples, stationärer Restfehler ≤ Totband 0,03.
    
2. **ARL-Simulation:** 300.000 Null-Fenster → ARL₀ ≥ 4.000 (≤ 0,5 FA/7d @ 5-min-Fenster) bzw. ARL₀ ≥ 15.000 (@ 1-min-Fenster); bei 20-%-Drift ARL₁ ≤ 15 Fenster.
    
3. **Gate C (revidiert):** ≥ 20 % Rechenersparnis bei ≤ 1 Pp nDCG-Verlust über **N ≥ 2.500 gepaarte Schatten-Entscheidungen** (95-%-BCa-CI der Non-Inferiority > −0,01), CPU ≤ 2 %.
    

#### g) Risiken und Restunsicherheit

D-LinUCB mit d ≤ 16 erfordert aussagekräftige, auf [−1, 1] normierte Query-Features; Online-ACI bleibt ohne zeitnahes Nutzerfeedback blind und darf erst bei explizitem Feedback-Kanal aktiviert werden.

  

#### h) Folgen für Backlog-IDs und Formateinfluss

- **Ändern:** `D-204` und Gate C (SPEC §8.4 & §10.2) entsprechend der korrigierten Formeln und N ≥ 2.500 Schatten-Evaluation.
    
- **Neu:** `B-1100` (P4/1.2: schlankes `contextra-adapt` ohne IPS/FC-TS/Replicator).
    
- **Formateinfluss:** **Kein Formatbruch** (`STORE_FORMAT = 8`).
    

---

### ZUSÄTZLICH · Drei weitere schwerwiegende Befunde aus den Code-Signaturen (Z1–Z3)

#### Z1 · Typ-Kollision DocId(u64) vs. u128 und invertierte RRF-Gewichte (Dateien 01, 06, 08)

- **a) Kernaussage:** Im Workspace existieren drei widersprüchliche RRF-Standardgewichte, wobei der Produktivpfad Vektoren (`1,0`) stärker gewichtet als Text (`0,65`) — genau entgegengesetzt zu SPEC §6.1 (`Text 0,65 / Vector 0,35`). Gleichzeitig definiert `contextra-types` `DocId(u64)`, während SPEC §3.1, `contextra-text` (`DocKey(u128)`) und `contextra-graph` (16-Byte-Wire) 128-Bit erwarten.
    
- **b) Stand der Technik & Code-Beleg:** **Statisch geprüft** in Datei 01 (`DocId(pub u64)`, `DEFAULT_RRF_WEIGHTS = (0.5, 0.325, 0.175)`), Datei 06 (`contextra-text/src/contract.rs`: `DocKey(pub u128)`; `contextra-graph/src/codec.rs`: 16-Byte-`DocId`) und Datei 08 (`contextra-engine/src/search/fusion.rs`: Vector `1,0`, Text `0,65`, Tertiär `0,35`). Die Gewichtsinversion verfälscht jeden Hybrid-Benchmark (insbesondere bei Kennungen und deutschen Komposita).
    
- **c) Optionen & d) Empfehlung:** Sofortige Durchsetzung von `R-14` (einzige Konstante `DEFAULT_TEXT_WEIGHT = 0.65`, `DEFAULT_VECTOR_WEIGHT = 0.35` in `contextra-types`, Entfernung aller Duplikate) und explizite Bereinigung von SPEC §3.1 auf `DocId(u64)` mit Kollisionsprüfung im `CatalogState` (kein Formatbruch, da interne Slots `ChunkSlot(u32)` sind und Graph-Codec `u128` zero-extended liest).
    
- **e)–h) Umsetzung, Gate, Risiko, Backlog:** `arch-tests`-Regel verbietet doppelte RRF-Gewichtskonstanten; neuer P1-Eintrag **`B-102`**; **0 Formatbruch** (`STORE_FORMAT = 8`).
    

#### Z2 · Unregistrierte 9-Ebenen-Lock-Hierarchie & WP-V4-Zeroize-Konflikt in HnswIndexCore (Datei 03) + ahash-Determinismusbruch (Datei 06)

- **a) Kernaussage:** `HnswIndexCore` verwaltet neun tief verschachtelte, nicht im `LockRank` geführte `parking_lot`-Locks und dokumentiert selbst einen gestoppten WP-V4-RCU-Konflikt, weil `HnswNode` Klartext-Vektoren besitzt, die unter `#![forbid(unsafe_code)]` bei offenen Lese-`Arc`s nicht in-place genullt werden können (`INV-VEC-ZEROIZE-1`). Parallel bricht `contextra-graph` durch `ahash::AHashMap` mit Zufallsseed die harte Determinismus-Regel `R-3`.
    
- **b) Stand der Technik & Code-Beleg:** **Statisch geprüft** in `crates/contextra-vector/src/hnsw/types.rs` (`L1 save_mutex` bis `L9 Arena/Clock`, WP-V4-Kommentar) und `crates/contextra-graph/src/csr/` (`CowIdMap`, `pagerank.rs` liefert `ahash::AHashMap`).
    
- **c) Optionen & d) Empfehlung:** Durch Auslagerung der Vektor-Payloads aus `HnswNode` in die einzige SQ8-Page-Tabelle (synergistisch mit P3!) hält der HNSW-Graph nur noch `ChunkSlot(u32)`-Topologie — der Klartext-Zeroize-Konflikt entfällt vollständig, RCU über `Arc<GraphTopology>` wird sofort sauber umsetzbar, und die 9 Locks schrumpfen auf 2 (`HnswBuild = 510`, `HnswGraph = 520`) im globalen `LockRank`. In `contextra-graph` werden alle `ahash`-Maps auf `DetMap`/`BTreeMap` umgestellt (`B-44d`).
    
- **e)–h) Umsetzung, Gate, Risiko, Backlog:** `arch-tests` verbietet `ahash` in Produktions-Crates und prüft sämtliche Locks gegen `LockRank`; verschärft `B-350`, `B-44d`, `B-518`; **0 Formatbruch**.
    

#### Z3 · Ring-2-Sicherheitslücken: Unbegrenzter PDF-RAM (B-600) & Redirect-/DNS-Umgehung von INV-EGRESS-1 in contextra-infer-http (Datei 07)

- **a) Kernaussage:** `PdfExtractor` (`lopdf`, `contextra-ingest`) begrenzt den Speicher beim Objektstrom-Parsen nicht, sodass eine manipulierte PDF im `Micro`/`Edge`-Profil OOM erzwingt (`B-600`). In `contextra-infer-http` prüft `EndpointPolicy::check_endpoint` den URL-String vor dem `reqwest`-Aufruf; ohne `redirect::Policy::none()`, `no_proxy()` und Loopback-IP-Pinning ohne DNS-Lookup kann ein HTTP-302-Redirect oder manipulierter Resolver `INV-EGRESS-1` umgehen.
    
- **b) Stand der Technik & Code-Beleg:** **Statisch geprüft** in `crates/contextra-ingest/src/formats/pdf/mod.rs` (`B-600`) und `crates/contextra-infer-http/src/client/{policy.rs, core.rs}` (`B-650`).
    
- **c) Optionen & d) Empfehlung:** In `OllamaClient::try_with_config` zwingend `reqwest::Client::builder().redirect(Policy::none()).no_proxy()` setzen und `localhost` hart auf `127.0.0.1` / `::1` pinnen (bzw. UDS bevorzugen); für PDFs hartes Eingabelimit (`4 MiB` in `Edge`, `ingest-office` aus in `Micro`) plus Decompress-Budget vor Objektallokation (oder isolierter `rlimit`-Subprozess in B2B-CLI).
    
- **e)–h) Umsetzung, Gate, Risiko, Backlog:** Fuzz-Target `fuzz_pdf` unter `RLIMIT_AS = 128 MiB`; E2E-Test gegen `FakeOllama` mit HTTP-302-Redirect auf `http://1.1.1.1` muss fail-closed `EgressViolation` liefern; schärft `B-600` (P1) und `B-650` (P1); **0 Formatbruch**.
    

---

## 3. Querschnitt: Abhängigkeitsmatrix, Release-Reihenfolge und Entscheidungsvorlagen

### 3.1 Abhängigkeitsgraph und Kritischer Pfad

Die zehn Kernprobleme (P1–P10) und drei Signaturbefunde (Z1–Z3) bilden einen gerichteten Abhängigkeitsgraphen mit einem eindeutigen **kritischen Pfad bis zum 6-Wochen-Stop-Loss-Gate**: `P1` (`B-511`/Publikationsprotokoll) + `P4` (`B-706`/`LockRank`) + `Z2` (HNSW-Entduplizierung) speisen direkt `P3` (RAM-Budget und Delta-Kaltstart). Erst nach Bestehen des **6-Wochen-Stop-Loss-Gates** (Bestätigung Eigenbau-Store vs. Wechsel auf `redb`-Hybrid-Kern) werden die nachgelagerten Ausbaustufen `P2` (TPM-NV-CryptoShred), `P5` (NaviX/MN-RU) und `P6` (`ComputePool`/Anytime) auf dem endgültigen Store-Fundament vollendet.

  

|**Arbeitspaket**|**Ziel-Release**|**Kritischer Pfad?**|**Harte Vorbedingungen (eingehend)**|**Entsperrt (ausgehend)**|
|---|---|---|---|---|
|**P1 · Crash &** **`B-511`**|1.0|**Ja**|Sofort (Woche 1)|`P3` (Stop-Loss Crash-K.O.)|
|**P4 · Erase &** **`LockRank`**|1.0|**Ja**|Sofort (Woche 1)|`P3`, `P2` (`B-500`/Proof), `P7` (`c1`–`c7`)|
|**Z1–Z3 · Signatur-Fixes**|1.0|**Ja (****`Z2`****)**|Sofort (Woche 1)|`P3` (`Z2` HNSW-RAM), `P8` (`Z1` RRF-Gewicht)|
|**P5 (Teil 1) · ARM64 NEON (****`B-250`****)**|1.0|Nein|Sofort|`P5` (1.1), `P6` (Jetson L1)|
|**P3 · RAM & Kaltstart**|1.0|**Ja**|`P1`, `P4`, `Z2`|**6-Wochen-Stop-Loss-Gate**|
|**6-Wochen-Stop-Loss-Gate**|1.0 (Woche 6)|**Entscheidungstor**|`P1` + `P3` + `P4`|`P2`, `P5` (1.1), `P6` (oder Schwenk auf `redb`-Hybrid)|
|**P2 · TPM-NV CryptoShred & Proof**|1.0|**Ja**|`6-Wochen-Gate`, `P4`|`P7` (Art.-17-Kaskade), `P9` (CRA/DSGVO)|
|**P9 · CRA, MaschinenVO & Lizenz**|1.0 (CRA sofort!)|Ja (Compliance)|CRA/Lizenz sofort; Vollabnahme nach `P2`|Release 1.0 GA|
|**P5 (Teil 2) · NaviX & MN-RU**|1.1|Nein|`6-Wochen-Gate`, `B-250`|`P6` (L1-Vektor-Budget)|
|**P6 ·** **`ComputePool`** **&** **`try_observe`**|1.1|Nein|`6-Wochen-Gate`, `P5`|`P10` (Latenzregler-Strecke)|
|**P8 · 3-Säulen-Eval, CC & Abstention**|1.1|Nein|`Z1` (RRF-Fix)|`P7` (G3-Gate), `P10` (Gate C)|
|**P7 · Relations & Stufe 1**|1.1|Nein|`P2`, `P4`, `P8`|Release 1.1 GA|
|**P10 ·** **`contextra-adapt`** **(korrigiert)**|1.2|Nein|`P6`, `P8`|Release 1.2 GA (+ DiskANN / RaBitQ / 16-Kohorten)|

### 3.2 Empfohlene Umsetzungsreihenfolge (1.0 / 1.1 / 1.2)

1. **Sofort (Woche 1–2, vor neuer Feature-Arbeit):** CRA-Art.-14-Prozess (`SECURITY.md`) + `cargo-auditable`/`cargo-cyclonedx` (`P9`), Lizenzentscheidung `B-30` + CLA (`P9`), RRF-Gewichtsdreher (`Z1`), `KdfParams.p_cost = 4` (`P2`), `reqwest` No-Redirect/Loopback-Pinning (`Z3`), `TxBuffer`-Entfernung (`B-512`) und `PUB_TRACE`-Instrumentierung für `B-511` (`P1`).
    
2. **Sprint 1–3 (Woche 2–6 — Das 6-Wochen-Stop-Loss-Gate):** Schließung von `P1` (`DurableFileWitness`, `next_file_id`, `JoinHandle`-Await, `CrashVfs`-Vollmatrix, `LazyFS` ≥ 3.500 ACKs, `O_DIRECT`-Poison-Verify), `P4` + `Z2` (globales `LockRank`, `tracing-mutex`, `DocLocks`-Sortier-/Reentrancy-Guard, Shuttle-PCT 2.000 Runs, `GenSlotLedger`), `P3` + `P5` (Dreifach-Vektorhaltung entfernen, `mimalloc`, komprimierter `TextView`, Delta-Kaltstart `B-43d/e`, `O_DIRECT` + `AlignedBuffer`, `upsert_batch`, ARM64-NEON-`u8` `B-250`). **Ende Woche 6 Go/No-Go:** Bestehen alle Kriterien (0 Crash-Verluste, Edge-RSS ≤ 384 MiB, Kaltstart ≤ 1,5 s) → Weiterbau; sonst sofortiger Wechsel auf den `redb`-Hybrid-Kern.
    
3. **Sprint 4–6 (Woche 7–12 — Release 1.0 GA):** Vollständiger Compliance-Kern (`P2`: `EpochRootStore` TPM2-NV/RPMB, `subjects.kdb` 2-Slot + 64-KiB-Padding + Key-Commitment, `Hold-DEK`, `CommitSeq`-OCC `B-500`, `mlock`-Vault, `DeletionProofV4` + RFC-9162-Audit-Log, zweistufiges `verify-erased`, HPKE-Export, `ctx_emergency_wipe`, `contextra-mcp` `Purged`-Verdrahtung) und `P9` (`RetentionClass`, `OFFLINE_PII_GRACE = 7d`, `doctor` RTC-Prüfung, MaschinenVO-Doku).
    
4. **Release 1.1 (Physical AI, Weltmodell & Evaluation):** `P5` (NaviX `adaptive-local`/RACORN-1, MN-RU + 15-%-Rebuild, `AdaptiveEfStateMachine`), `P6` (`ComputePool`, Atomar-Cancel Stride 64, `ArrayQueue<Box<ObserveSlot>>`, `contextra-ffi` mit `panic = "unwind"`), `P8` (deutsche 3-Säulen-Eval N ≥ 600, `ConvexMinMax`, gestuftes Gate B-6 mit Split-CRC, Ground-Truth-First-Beobachtungs-Benchmark), `P7` (`RelationErasureLayer` `c1`–`c7`, `contextra-graph` `DetMap`, subjekt-partitionierte Stufe-1-Konsolidierung, `contextra-checkpoint` mit `E-9`).
    
5. **Release 1.2 (Schatten-Adaptivität & Großskalierung):** `P10` (korrigiertes `contextra-adapt` mit Akkumulator-`ef`-PI, 2-Matrix-D-LinUCB, JSD+Catoni-CUSUM, gepaarte Schatten-Evaluation N ≥ 2.500), DiskANN/Vamana, Extended 4-bit RaBitQ, 16-Kohorten-DEK-Sharding (`B-306`), optional Stufe 2 + GASP.
    

### 3.3 Entscheidungsvorlagen (D-206 bis D-214 im Projektformat)

#### D-206 — Publikationsprotokoll, fsyncgate-Verify und Streichung von B-22

- **Kontext:** `B-511` zeigte fehlende `.csg`-Referenzen im Manifest; `fsyncgate` kann selbst nach Neustart alte Page-Cache-Reste liefern; `B-22` würde `STORE_FORMAT = 8` für ungeprüftes Windows brechen.
    
- **Optionen:** (A) `DurableFileWitness` + `next_file_id` + `O_DIRECT`-Recovery-Verify + Streichung `B-22` + Verschiebung `B-515` nach 1.1; (B) sofortiger Formatbruch `STORE_FORMAT = 9`.
    
- **Festlegung:** Option A. `INV-PUB-1..6` sind verbindlich; `B-22` wird gestrichen; `B-515` wechselt nach Release 1.1 (ändert `D-201`).
    
- **Abnahme:** `CrashVfs`-Op-/Byte-Vollmatrix (0 Verluste) + `LazyFS`-Suite (≥ 300 Zyklen, ≥ 3.500 ACKs, 0 Verluste) + `fsyncgate`-Injektionstest grün.
    

#### D-207 — 6-Wochen-Stop-Loss für den Eigenbau-Store und revidierte Benchmark-Regel

- **Kontext:** `storebench` ergab 1.064 MiB RSS (Dreifach-Vektorhaltung + glibc) und 0/4 gegen SQLite, verglich aber Prozess-RSS unfair gegen Page-Cache-Nutzung.
    
- **Optionen:** (A) Sofortiger Vollwechsel auf SQLite (scheitert an 3.131 ms 8T-Suche & Art. 17); (B) unkonditionierter Weiterbau; (C) bedingter Weiterbau mit 4 Chirurgie-Fixes + `mimalloc` + 6-Wochen-Stop-Loss und Fallback auf `redb`-Hybrid-Kern.
    
- **Festlegung:** Option C (ergänzt SPEC §2.4 um `redb`-Hybrid-Fallback). Die Regel „≤ 70 % von SQLite-RSS“ wird durch cgroup-v2-faire Grenzen ersetzt.
    
- **Abnahme:** Nach 6 Wochen: Crash = 0, Edge-cgroup-Peak ≤ 512 MiB, Prozess-RSS ≤ 384 MiB, Kaltstart (`POSIX_FADV_DONTNEED`) ≤ 1.500 ms, 8T-Suche p99 ≤ 50 ms, Recall@10 ≥ 0,95; sonst Wechsel auf Hybrid-Kern.
    

#### D-208 — Hardware-Root-of-Erasure (TPM2-NV/RPMB), Key-Commitment und CommitSeq-OCC

- **Kontext:** Datei-Überschreiben auf Flash lässt alte `subjects.kdb`-Kopien im FTL liegen; `B-500` behält `doc_key` im Katalog; AES-GCM-SIV ist nicht key-committing.
    
- **Optionen:** (A) Reine Software-`subjects.kdb`; (B) `EpochRootStore`-Port (Pflicht TPM2-NV in `Regulated`, RPMB/TPM empfohlen in `Edge`) + 2-Slot-Switch + BLAKE3-Key-Commitment + `CommitSeq`-OCC ohne `doc_key`-Rest + RFC-9162-Audit-Log.
    
- **Festlegung:** Option B (schärft `D-203`). `DeletionProofV4` trägt das ehrliche Flag `hardware_root_backed`.
    
- **Abnahme:** `swtpm`-Snapshot-Replay (0 % Alt-Backup entschlüsselbar), Wycheproof 103/103 grün, 0 `doc_key`-Reste im Katalog nach `Purged`.
    

#### D-209 — Globales LockRank, Shuttle-PCT und GenSlotLedger ohne Vollscan

- **Kontext:** Ungeklärter Hang in `B-706`, store-lokales `LockRank` (ohne `DocLocks` und 9 HNSW-Locks), linearer Alt-Generationen-Scan (`B-703`).
    
- **Optionen:** (A) 100-Runden-Stress + Seiten-Scan; (B) Zentrales `LockRank` in `contextra-types` + `tracing-mutex` + Shuttle-PCT (2.000 Runs, 4 Stripes) + `GenSlotLedger`-KV-Hints.
    
- **Festlegung:** Option B (schärft `D-197` und `R-5`). Gate A-3 steigt auf 300 Stressrunden + 2.000 Shuttle-PCT-Runs.
    
- **Abnahme:** 0 Lock-Zyklen (`tracing-mutex`), 2.000/2.000 Shuttle-Runs grün, 300/300 Stressrunden grün, ≤ 10 KV-Reads bei `erase` über 5 Generationen.
    

#### D-210 — NaviX adaptive-local / RACORN-1, ARM64-NEON-u8 und eMMC-L1-Rescoring-Grenze

- **Kontext:** ACORN-1 bricht bei < 1 % Selektivität und adverser Korrelation ein; ARM64-NEON-`u8` fehlt (`B-250`); 30 zufällige eMMC-Reads sprengen L1 (20 ms).
    
- **Optionen:** (A) Starres ACORN-1/ACORN-γ; (B) SQ8-Crossover `5000 · (384/d)` + NaviX `adaptive-local`/RACORN-1 + MN-RU (15-%-Rebuild) + NEON-`u8` (`vmull_u8`) + kein Disk-Rescoring auf eMMC/L1.
    
- **Festlegung:** Option B (präzisiert `D-202`).
    
- **Abnahme:** ≥ +0,05 Recall@10 gegen Post-Filterung bei 1 % Selektivität, NEON-`u8` ≥ 4× Skalar, 0 Canary-Spuren nach `Regulated`-Purge.
    

#### D-211 — Realistische L1-Fristen, ComputePool und ArrayQueue-Slab-Ingest

- **Kontext:** Standard-Linux ohne `PREEMPT_RT` hat unter Last 15–30 ms Wakeup-Latenz; vDSO-Calls im Suchloop erzeugen Jitter; `spawn_blocking` isoliert L1 nicht gegen L2.
    
- **Optionen:** (A) `spawn_blocking` + `rayon` + vDSO; (B) Dedizierter `ComputePool` (L1 > L2) + Atomar-Cancel-Flag (Stride 64) + `ArrayQueue<Box<ObserveSlot>>` + konditioniertes Gate B-1.
    
- **Festlegung:** Option B (präzisiert `D-186`/`D-198`). Gate B-1: p99-Overrun ≤ 5 ms gilt bei deaktiviertem `cpu.max`-Throttling und `performance`-Governor (sonst p95 ≤ 5 ms / p99 ≤ 10 ms).
    
- **Abnahme:** 10.000 offene Queries (CO-korrigiert) + 100.000 `try_observe` unter 500-ms-`fsync`-Stall (p99,9 ≤ 100 µs).
    

#### D-212 — Scope-Schnitt Graph/Konsolidierung 1.1 und Subjekt-Partitionierung

- **Kontext:** GraphRAG verliert auf Level-1-Fragen ohne LLM-Extraktion; subjektübergreifende Konsolidierung vernichtet Nutzen unter `D-203`.
    
- **Optionen:** (A) Volles GraphRAG + Leiden in 1.1; (B) 1.1 nur `_ctx.relations` + PathRAG (strukturiert, `c1`–`c7`) + subjekt-partitionierte Stufe-1-Konsolidierung; Leiden/Auto-NLP/Stufe 2 nach 1.2+.
    
- **Festlegung:** Option B (schärft `D-200`/`D-203`/`D-205`).
    
- **Abnahme:** `RelationErasureLayer` `c1`–`c7` grün, Hub-Test (25k Kanten) `Gated` < 2 ms, Δ nDCG@10 ≥ +0,02 auf ≥ 400 Multi-Entity-Fragen.
    

#### D-213 — 3-Säulen-Evaluation, RRF-Gewichtsfix, CC-Fusion und gestuftes Gate B-6

- **Kontext:** Invertierte RRF-Gewichte im Code; 31-Query-Baseline ohne Power; Abstention-AUROC ≥ 0,80 ohne Reranker empirisch unrealistisch.
    
- **Optionen:** (A) Beibehaltung; (B) Einheitliche Konstante (`Text 0,65 / Vec 0,35`), `ConvexMinMax` + adaptives α + RRF-Fallback, N ≥ 600 deutsche 3-Säulen-Eval, gestuftes Gate B-6 (AUROC ≥ 0,75 ohne / ≥ 0,82 mit INT8-Reranker, Split-CRC).
    
- **Festlegung:** Option B (ergänzt `D-121`/`D-202`).
    
- **Abnahme:** Gepaarter Permutationstest + BH-FDR über 600 Queries; CRC-Holdout (n = 500) innerhalb Schwellen.
    

#### D-214 — OFFLINE_PII_GRACE = 7 Tage, CRA-Toolchain und korrigiertes contextra-adapt (1.2)

- **Kontext:** `OFFLINE_PII_GRACE` war ungesetzt; CRA-Meldepflicht seit 11.09.2026 aktiv; drei Formeln in `D-204` (`contextra-adapt`) waren mathematisch defekt.
    
- **Optionen:** (A) Unverändert; (B) `OFFLINE_PII_GRACE = 7d`, `StatutoryLog`-Presets um `2920`/`3650` ergänzt, `cargo-auditable`/`cyclonedx`, korrigiertes `contextra-adapt` (Akkumulator-`ef`-PI, 2-Matrix-D-LinUCB, JSD-CUSUM h = 5,0–6,0 σ, gepaarte Schatten-Eval N ≥ 2.500 ohne IPS/FC-TS/Replicator).
    
- **Festlegung:** Option B (kippt defekte Formeln in `D-204`).
    
- **Abnahme:** Offline-Clock-Suite grün, CRA-SBOM-Gate grün, PI-Sprungantwort + ARL-Simulation + Gate C (N ≥ 2.500).
    

---

## 4. Register

### 4.1 Widerspruchsregister (Code vs. SPEC/Prompt und Literatur)

|**ID**|**Bereich**|**Aussage A (SPEC / Prompt / Quelle 1)**|**Aussage B (Code-Anhang / Quelle 2)**|**Auflösung**|
|---|---|---|---|---|
|**W-01**|Block-Cache|SPEC §5.4: `SieveCacheBackend` im Code, auf `S3-FIFO` umzustellen|Datei 05 (`sstable/block_cache.rs`): `S3FifoCacheBackend` bereits aktiv, `SieveCacheBackend` existiert nicht|**Code gewinnt:** `B-501` auf `O_DIRECT` + `AlignedBuffer` konzentrieren.|
|**W-02**|Argon2id `p_cost`|SPEC §9.1: `Edge+` nutzt `m=64 MiB, t=3, p=4`|Datei 02 (`crypto.rs`): `KdfParams::DEFAULT` setzt `p_cost = 1`|**Code-Bug:** `B-302` setzt `Edge+` auf `p = 4` (RFC 9106).|
|**W-03**|RRF-Gewichte|SPEC §6.1: `Text 0,65 / Vector 0,35`|Datei 01: `(0.5, 0.325, 0.175)`; Datei 08 (`fusion.rs`): `Vector 1,0 / Text 0,65 / Tertiär 0,35`|**Schwerer Code-Bug (Z1):** Sofort via `R-14` vereinheitlichen.|
|**W-04**|`DocId`-Breite|SPEC §3.1: `DocId` 128-Bit; Datei 06 (`text`/`graph`): `u128`|Datei 01 (`contextra-types`): `DocId(pub u64)`|**Code gewinnt (Z1):** `DocId(u64)` + Catalog-Kollisionscheck in SPEC bereinigen.|
|**W-05**|Fehlende Konstanten & Typen|SPEC Anhang A: `Micro`, `EXACT_SQ8_SCAN_THRESHOLD=5000`, `DEADLINE_CHECK_STRIDE=64`, `ErrorClass`, `ctx_emergency_wipe`|Dateien 01/06/08: fehlen bzw. `views.rs` nutzt `20_000`, `text/search.rs` `STOP_TAKT=256`|Drift-Items (`B-100`, `B-101`, `B-45`, `B-300`) schließen.|
|**W-06**|Manifest-Magic & Text-Format|SPEC §5.1: Manifest `MFMN`, Text Format 8|Datei 04 (`manifest/core.rs`): Magic `CMAN` (`MFMN` Legacy); Datei 06 (`format8.rs`): nicht verdrahtet|SPEC §5.1 auf `CMAN` korrigieren; `format8.rs` verdrahten.|
|**W-07**|Hybrid-Fusion (Literatur)|Bruch et al. (`2210.11934`): CC schlägt RRF|Louis et al. (`2409.01357`): bei in-domain feingetunten Modellen schadet ungewichtete Fusion; Lysenstøen (`2606.04194`): Gewinn schrumpft auf LongMemEval-S|**Aufgelöst:** RRF als Zero-Shot-Fallback; CC mit kalibriertem/adaptivem α.|
|**W-08**|ACORN-1 Niedrigselektivität|Patel et al. (`2403.04871`): ACORN 2–1.000× schneller|Sehgal & Salihoglu (`2506.23397`), Kim & Choe (`2607.00768`), EMA (`2606.00734`): Einbruch bei s < 1 % & adverser Korrelation|**Aufgelöst:** SQ8-Exact-Scan ≤ 5.000 + NaviX `adaptive-local`/RACORN-1 darüber.|
|**W-09**|`vdotq_u32` in Rust 1.89|Rust 1.89 stabilisiert `#[target_feature]` AArch64; aktuelle `std`-Doku listet `vdotq_u32`|Lance-Issue #6551 nennt `vdotq_u32` hinter Unstable-Gate|**Offen → Compile-Check auf** **`rustc 1.89.0`****!** Stabiler Fallback `vmull_u8 + vpadalq_u16`.|

### 4.2 Register „nicht verifiziert“

1. **Interne Projektartefakte ohne Volltext im Anhang:** Exakte Fragetexte der 44 offenen Forschungsfragen in `docs/research/`; Originaldateien `results.json` (Messdatum unbekannt), `Cargo.toml`/`Cargo.lock` (exakte Tokio-/Crossbeam-/RustCrypto-Patchversionen) und `capabilities.toml`; Originalarbeiten zu den projektinternen Kürzeln `DiBuD` und `GASP` sowie Volltexte von `D-121`, `D-125` und Forschungsbericht R1.
    
2. **Externe Einzelangaben mit eingeschränkter Primärverifikation:** Volltext von Advisory `RUSTSEC-2026-0274` (`rtrb`, nur Titel-Eintrag bestätigt); Kompilierbarkeit von `core::arch::aarch64::vdotq_u32` exakt unter `rustc 1.89.0` stable; Hersteller-/Blog-Benchmarks zu `pgvectorscale` vs. `Qdrant` (Timescale-Marketing, **Evidenz D**) und `VelesDB` (**Evidenz D**), die ausdrücklich nicht als Korrektheits- oder Leistungsbelege verwendet wurden. Alle 16 im Auftrag gelisteten arXiv-IDs (`2210.11934`, `2105.09613`, `2502.13826`, `2407.07871`, `2506.23397`, `2607.00768`, `2403.04871`, `2403.14720`, `2410.13070`, `2603.06976`, `2503.19092`, `2506.10301`, `2410.10813`, `2606.04194`, `2409.01357`, `2506.05690`) wurden auf Titel, Autoren, Datum und Kernaussage positiv verifiziert (siehe 4.3).
    

### 4.3 Vollständiges Quellenverzeichnis mit Evidenzgrad

_Legende:_ **A** = belegt/repliziert/Primärnorm · **B** = peer-reviewt/mehrfach gestützt · **C** = Einzelquelle/Preprint · **D** = Herstellerangabe.

  

**P1 · Crash-Konsistenz & Dateisysteme**

  

1. Pillai, T. S., Chidambaram, V., Alagappan, R., Al-Kiswany, S., Arpaci-Dusseau, A. C., & Arpaci-Dusseau, R. H. (2014). _All File Systems Are Not Created Equal: On the Complexity of Crafting Crash-Consistent Applications_. USENIX OSDI '14, S. 433–448. **Grad: A** · Übertragbar: ja.
    
2. Mohan, J., Martinez, A., Ponnapalli, S., Raju, P., & Chidambaram, V. (2019). _CrashMonkey and ACE: Systematically Testing File-System Crash Consistency_. ACM TOS 15(2) / FAST '19. **Grad: A** · Übertragbar: teilweise.
    
3. Rebello, A., Patel, Y., Alagappan, R., Arpaci-Dusseau, A. C., & Arpaci-Dusseau, R. H. (2020/2021). _Can Applications Recover from fsync Failures?_ (CuttleFS). USENIX ATC '20 / ACM TOS 17(2). **Grad: A** · Übertragbar: ja.
    
4. Ringer, C., & Munro, T. (2018/2019). _PostgreSQL commit 9ccdd7f6: PANIC on fsync() failure_ & Corbet, J., LWN _PostgreSQL's fsync() surprise_. **Grad: A** · Übertragbar: ja.
    
5. etcd / bbolt Issue #1335 (2025/2026). _Page cache clean-after-EIO meta page corruption across restart_. **Grad: A** · Übertragbar: ja.
    
6. RocksDB Engineering Blog (2022-10-05). _Verifying crash-recovery with lost buffered writes_ & Issues #6430 (2020), #9419 (2022–2023), `db_impl_open.cc` (`recycle_log_file_num`). **Grad: A/B** · Übertragbar: ja.
    
7. CockroachDB Pebble Issue #2474 (2023), BadgerDB Issue #1291 / Postmortem (2020–2021) & WiredTiger Metadata Notes. **Grad: B/C** · Übertragbar: ja/teilweise.
    
8. LazyFS — INESC TEC / HASLab (2023–2026). _When Amnesia Strikes: Understanding and Reproducing Data Loss Bugs with Fault Injection_ & Jepsen `jepsen.lazyfs`. **Grad: A** · Übertragbar: ja.
    
9. TigerBeetle Engineering (2025–2026). _Protocol-Aware Deterministic Simulation Testing (VOPR)_ & RisingWave _MadSim_ (2023). **Grad: A/B** · Übertragbar: ja.
    
10. LeBlanc, H., et al. (2023). _Chipmunk_ (EuroSys '23); Jiao, B., et al. (2025). _Silhouette_ (USENIX FAST '25). **Grad: B** · Übertragbar: nein (PMEM).
    
11. SQLite Docs (_Atomic Commit in SQLite_, _WAL_); Chu, H. (2015). _LMDB_; Linux `fdatasync(2)` / `fallocate(2)` / `fs/ext4/extents.c` / NVMe `AWUPF`. **Grad: A** · Übertragbar: ja.
    

**P2 · Flash-Löschgarantie, Krypto & Beweiswert**

12. Wei, M., Grupp, L. M., Spada, F. E., & Swanson, S. (2011). _Reliably Erasing Data From Flash-Based Solid State Drives_. USENIX FAST '11, S. 7. **Grad: A** · Übertragbar: ja.

13. Reardon, J., Basin, D., & Capkun, S. (2013). _SoK: Secure Data Deletion_. IEEE S&P 2013, S. 301–315. **Grad: A** · Übertragbar: ja.

14. NIST SP 800-88 Rev. 2 (2025-09-26). _Guidelines for Media Sanitization_ (§ 3.1.2). **Grad: A** · Übertragbar: ja.

15. DIN EN ISO/IEC 27555:2025-09 (2025-09). _Guidelines on personally identifiable information deletion_. **Grad: A** · Übertragbar: ja.

16. EDPB (2026-02-10). _CEF 2025 Report: Implementation of the right to erasure by controllers_ (Issue 6, S. 20–22). **Grad: A** · Übertragbar: ja.

17. BSI IT-Grundschutz-Kompendium (Edition 2023). _Baustein CON.6_ & BfDI/DSK Kurzpapier Nr. 11 & BayLfD. **Grad: A** · Übertragbar: ja.

18. Perito, D., & Tsudik, G. (2010). _Proofs of Secure Erasure_ (ESORICS 2010); Garg, S., et al. (2020). _Formalizing Data Deletion_ (`2002.10635`). **Grad: B** · Übertragbar: teilweise.

19. RFC 9162 (_Certificate Transparency Version 2.0_) & Zatona, D. (2026). _Tamper-Evident Audit Logs_. **Grad: A/C** · Übertragbar: ja.

20. Len, J., Grubbs, P., & Ristenpart, T. (2021). _Partitioning Oracle Attacks_ (USENIX Security '21); RFC 8452 (_AES-GCM-SIV_); RustCrypto `aes-gcm-siv` docs. **Grad: A** · Übertragbar: ja.

21. RFC 9106 (_Argon2_) & OWASP Password Storage Cheat Sheet (Nov. 2026). **Grad: A** · Übertragbar: ja.

22. Linux Kernel Docs `fscrypt.rst`; `cryptsetup` FAQ; Apple Platform Security (_Effaceable Storage_); JEDEC eMMC/UFS RPMB & Linux 6.12 `drivers/misc/rpmb`. **Grad: A** · Übertragbar: ja.

23. Bourtoule, L., et al. (2021). _Machine Unlearning_ (SISA). IEEE S&P 2021 (`1912.03817`). **Grad: A** · Übertragbar: teilweise.

  

**P3 · RAM, Kaltstart & Make-vs-Buy**

24. Yang, J., Zhang, Y., Qiu, Z., Yue, Y., & Rashmi, K. V. (2023). _FIFO Queues are All You Need for Cache Eviction_ (S3-FIFO, ACM SOSP '23); Zhang, Y., et al. (2024). _SIEVE_ (USENIX NSDI '24). **Grad: A** · Übertragbar: ja.

25. Rust Allocator Studies (2025–2026): glibc `ptmalloc2` vs. `mimalloc` (`MI_NO_ALIGNED_HINT=1`, Gegenbeispiel `pranitha.dev`) vs. `jemalloc`. **Grad: B/C** · Übertragbar: ja.

26. Qdrant Memory Tiers (1.19/1.20, 2026); Tantivy Segmented Architecture; LanceDB Architecture; `sqlite-vec` (Garcia 2024 & Wavect 5.12.2026 M3 Pro). **Grad: B/C** · Übertragbar: teilweise.

27. Gao, J., & Long, C. (2024/2025). _RaBitQ_ (SIGMOD '24) & _Extended RaBitQ_ (SIGMOD '25) & _RaBitQ-SSD_ (`2610.02652`, 2026). **Grad: A/B** · Übertragbar: teilweise (1.2).

28. Subramanya, S. J., et al. (2019). _DiskANN_ (NeurIPS '19); Chen, Q., et al. (2021). _SPANN_ (NeurIPS '21). **Grad: A** · Übertragbar: teilweise (1.2).

29. `redb` (`cberner/redb`); `fjall` 2.0 (2024); `sled` status; UMass XDN RocksDB vs. SQLite Durability Benchmark. **Grad: B/C** · Übertragbar: ja.

  

**P4 · Nebenläufigkeit & Formale Verifikation**

30. Bornholt, J., Joshi, R., et al. (2021). _Using Lightweight Formal Methods to Validate a Key-Value Storage Node in Amazon S3_ (ShardStore). ACM SOSP '21. **Grad: A** · Übertragbar: ja.

31. AWS `shuttle` (PCT, Burckhardt et al. ASPLOS '10) & `kani` (_Kani: A Model Checker for Rust_, ASE '26, `2607.01504`) & _Verus_ (SOSP '24). **Grad: A/B** · Übertragbar: ja.

32. Kingsbury, K., & Alvaro, P. (2021). _Elle: Inferring Isolation Anomalies from Experimental Observations_ (PVLDB 14(3):268–280); Athalye, _Porcupine_. **Grad: A** · Übertragbar: ja.

33. `tracing-mutex` (Pearce-Kelly DAG) & Fuchsia `fuchsia_sync`; `lock_ordering`; Tokio 1.52.1 Changelog (`#8056`); `async-inspect` / `rr`. **Grad: A/B** · Übertragbar: ja.

34. Apache Iceberg v3 _Puffin Spec_ (`deletion-vector-v1` RoaringBitmap, 2025–2026). **Grad: A** · Übertragbar: ja.

  

**P5 · Gefilterte ANN, Löschen, Embedding-Inversion & ARM64**

35. Patel, L., Kraft, P., Guestrin, C., & Zaharia, M. (2024-03-07). _ACORN_ (SIGMOD '24, `2403.04871`). **Grad: B** · Übertragbar: ja.

36. Sehgal, G., & Salihoglu, S. (2025-06-29). _NaviX_ (VLDB '25, `2506.23397`). **Grad: B** · Übertragbar: ja.

37. Kim, Y., & Choe, G. (2026-07-01 / rev. 2026-11-06). _RACORN_ (`2607.00768`). **Grad: C** · Übertragbar: ja.

38. Singh, A., et al. (2021-05-20). _FreshDiskANN_ (`2105.09613`); Xu, H., et al. (2025-02-19). _IP-DiskANN_ (`2502.13826`); Xiao, W., et al. (2024-07-15). _MN-RU_ (`2407.07871`). **Grad: B** · Übertragbar: ja.

39. Gollapudi, S., et al. (2023). _Filtered-DiskANN_ (WWW '23); Wang, M., et al. (2023). _NHQ_ (NeurIPS '23); Chen et al. (2026). _Label Interference_ (PVLDB 19). **Grad: B** · Übertragbar: teilweise.

40. Chakraborttii, C., et al. (2026-06-16). _Ghost Vectors_ (`2606.18497`); Zhuang et al. (`2402.12784`); _MIRAGE_ (EMNLP 2026); **EDPB Opinion 28/2024** (2024-12-17). **Grad: A/B/C** · Übertragbar: ja.

41. GCC `aarch64-cores.def` (`cortex-a78ae`, `cortex-a76` → `V8_2A, DOTPROD`); Rust 1.89.0 Release Notes (2025-08-07). **Grad: A** · Übertragbar: ja.

  

**P6 · Fristen-/Anytime-Suche & Echtzeit-Linux**

42. Corbet, J. (2024-04-11). _EEVDF Scheduler_ (LWN); Bristot de Oliveira, D. (2025). _RTLA / timerlat_ (IEEE TC 2025 & Linux Kernel Docs). **Grad: A** · Übertragbar: ja.

43. WimCorp (2025-12-22), ProventusNova (2025–2026) & NVIDIA Forum (2026). _Jetson Orin PREEMPT_RT & Isolation Latency Studies_; cgroup v2 `cpu.max` throttling analyses. **Grad: A/C** · Übertragbar: ja.

44. Lin, J., & Trotman, A. (2015). _JASS_ (ICTIR '15); Chatzakis, M., et al. (2025). _DARTH_ (SIGMOD '25, `2505.19001`). **Grad: A/B** · Übertragbar: ja.

45. Tene, G. _HdrHistogram & Coordinated Omission_; Linux `clock_gettime(3)` vDSO; `rtrb` / `crossbeam-queue` & RustSec (`RUSTSEC-2025-0023`, `RUSTSEC-2026-0274`). **Grad: A/B** · Übertragbar: ja.

  

**P7 · Graph-RAG, Konsolidierung & Art. 17**

46. Xiang, Z., et al. (2025-06-06 / rev. 2026-02-22). _When to use Graphs in RAG_ (GraphRAG-Bench, `2506.05690v3`). **Grad: B** · Übertragbar: teilweise.

47. Sahu, S. (2024). _Dynamic Frontier Leiden_ (`2405.11658`); EDPB _Guidelines 01/2025 on Pseudonymisation_ (2025-01-16) & WP29 _Opinion 05/2014_. **Grad: A/B** · Übertragbar: ja.

48. Tamber, M. S., et al. (2025). _FaithJudge_ (`2505.04847`); Averaging Bias (`2608.00205`, 2026); RAGAS/AlignScore audit (2026). **Grad: B/C** · Übertragbar: ja.

  

**P8 · Evaluation, Fusion, Kalibrierung, Abstention & Prompt Injection**

49. Bruch, S., Gai, S., & Ingber, A. (2022/2023). _An Analysis of Fusion Functions for Hybrid Retrieval_ (ACM TOIS 2023, `2210.11934`). **Grad: A** · Übertragbar: ja.

50. Louis, A., van Dijck, G., & Spanakis, G. (2024-09-02). _Know When to Fuse_ (`2409.01357`). **Grad: B** · Übertragbar: ja.

51. Balog, K., Metzler, D., & Qin, Z. (2025-03-24 / rev. 2025-07-09). _Rankers, Judges, and Assistants_ (SIGIR '25, `2503.19092`). **Grad: A** · Übertragbar: ja.

52. Rahmani, H. A., et al. (2025-06-12 / rev. 2025-10-04). _Towards Understanding Bias in Synthetic Data for Evaluation_ (CIKM '25, `2506.10301`). **Grad: A** · Übertragbar: ja.

53. Qu, R., Tu, R., & Bao, F. (2024-10-16). _Is Semantic Chunking Worth the Computational Cost?_ (NAACL '25 Findings, `2410.13070`); Shaukat, M. A., et al. (2026-03-07, `2603.06976`). **Grad: B/C** · Übertragbar: ja.

54. Hines, K., et al. (2024-03-20). _Spotlighting_ (`2403.14720`). **Grad: B** · Übertragbar: ja.

55. Sakai, T. (2016). _Statistical Significance, Power, and Sample Sizes_ (SIGIR '16); Enevoldsen, K., et al. (2025). _MMTEB_ (ICLR '25, `2502.13595`); Braschler, M., & Ripplinger, B. (2004). _German Stemming and Decompounding_ (IR Journal 7(3–4)). **Grad: A** · Übertragbar: ja.

56. Angelopoulos, A. N., et al. (2024). _Conformal Risk Control_ (ICLR '24, `2208.02814`); Evidence-Calibrated RAG SQuAD 2.0 (Aug. 2025). **Grad: A/C** · Übertragbar: ja.

57. Wu, D., et al. (2024/2025). _LongMemEval_ (ICLR '25, `2410.10813`); Maharana, A., et al. (2024). _LoCoMo_ (ACL '24, `2402.17753`); Hu, Y., et al. (2025/2026). _MemoryAgentBench_ (ICLR '26, `2507.05257`); Lysenstøen, C. (2026-06-02, `2606.04194`); _Veracium_ Audit (`2607.21962`, Jul. 2026). **Grad: B/C** · Übertragbar: teilweise.

  

**P9 · EU-Regulatorik, Offline-Zeit & Lizenzen**

58. Verordnung (EU) 2024/2847 (_Cyber Resilience Act_, ABl. L, 20.11.2024). **Grad: A** · Übertragbar: ja.

59. Verordnung (EU) 2024/1689 (_EU AI Act_) i. d. F. der **Verordnung (EU) 2026/1744** (_Digital Omnibus on AI_, 08.07.2026, in Kraft 27.07.2026). **Grad: A** · Übertragbar: ja.

60. Verordnung (EU) 2023/1230 (_EU-Maschinenverordnung_, ab 20.01.2027) & Verordnung (EU) 2017/745 (_EU-MDR_ Art. 10 Abs. 8) & § 257 HGB / § 147 AO (4. BEG 2025). **Grad: A** · Übertragbar: ja.

61. RFC 8915 (_Network Time Security_, Sept. 2020); TCG TPM 2.0 Library Spec Rev. 1.81 (`TPMS_CLOCK_INFO`); `cargo-auditable` / `cargo-cyclonedx`; FSF AGPLv3 FAQ. **Grad: A** · Übertragbar: ja.

  

**P10 · Mathematik & Sicherheit von** **`contextra-adapt`**

62. Åström, K. J., & Hägglund, T. _PID Controllers: Theory, Design, and Tuning_. **Grad: A** · Übertragbar: ja.

63. Russac, Y., Vernade, C., & Cappé, O. (2019). _Weighted Linear Bandits for Non-Stationary Environments_ (D-LinUCB, NeurIPS '19, `1909.09146`). **Grad: A** · Übertragbar: ja.

64. Gibbs, I., & Candès, E. (2021). _Adaptive Conformal Inference Under Distribution Shift_ (NeurIPS '21, `2106.00170`); Catoni, O. (2012). _Challenging the empirical mean_. **Grad: A** · Übertragbar: teilweise.

65. Swaminathan, A., & Joachims, T. (2015). _SNIPS_ (NIPS '15); Seeger, M. (2004). _Low Rank Updates for the Cholesky Decomposition_; Sha, L. (2001). _Using Simplicity to Control Complexity_ (Simplex Architecture). **Grad: A** · Übertragbar: ja.

  

---

## 5. Offene Punkte (Zwingend am Referenzgerät zu messen)

Die folgenden sieben Fragen sind durch Literaturrecherche nicht abschließend beantwortbar und erfordern gezielte Experimente auf dem Referenzgerät R1 (Ryzen 5 3500U / ext4) bzw. R2 (Jetson Orin NX / ARM64):

1. **Exakte Root-Cause von** **`B-511`** **(****`vis-…-m0009.csg`****):** _Experimentdesign:_ 100k-`storebench`-Lauf mit aktivierter `PUB_TRACE`-Instrumentierung (jedes `Stage`, `Rename`, `ManifestAppend`, `KeepSnapshot`, `PendingAdd`, `Unlink`) plus deterministischer `CrashVfs`-Wiedergabe der erfassten `commit_window`/`cleanup_obsolete_artifacts`-Sequenz. Ziel: 100 % Reproduktion vor und 0 Befunde nach Fix.
    
2. **Reale Heap-Aufschlüsselung der 1.064 MiB RSS und Allokatorvergleich (****`mimalloc`** **vs. glibc):** _Experimentdesign:_ 100k×384d-Lauf unter `heaptrack`, `/proc/self/smaps_rollup` (`Anonymous`, `Pss`, `AnonHugePages`) und `systemd-run --scope -p MemoryMax=512M` in drei Varianten — (a) glibc Default, (b) glibc `MALLOC_ARENA_MAX=2`, (c) `mimalloc` (`MI_NO_ALIGNED_HINT=1`) — vor und nach `B-350`/HNSW-Entduplizierung.
    
3. **Kalibrierung von** **`EXACT_SQ8_SCAN_THRESHOLD`** **und NaviX-σ_l-Schwellen auf x86 und ARM64:** _Experimentdesign:_ Sweep über N ∈ {10k, 100k}, d ∈ {384, 768}, Selektivität s ∈ {0,1 %, 0,5 %, 1 %, 5 %, 10 %, 50 %} (unkorreliert & antikorreliert) auf R1 (AVX2) und R2 (Jetson Orin NEON-`u8`, `B-250`) mit realen `bge-m3`- und `multilingual-e5`-Vektoren; Messung von QPS, p99 und Recall@10 (≥ 500 Queries/Punkt).
    
4. **`rustc 1.89.0`** **AArch64-****`vdotq_u32`****-Compile-Prüfung und NEON-Speedup:** _Experimentdesign:_ Nativer Compile- und Mikro-Benchmark auf Jetson Orin (`rustc 1.89.0 --target aarch64-unknown-linux-gnu`) von `dot_product_u8` in drei Varianten (Skalar, `vmull_u8 + vpadalq_u16`, `vdotq_u32` falls stabil) über 10⁵ Vektorpaare (d = 384) auf Bit-Identität und Latenz.
    
5. **Reale** **`O_DIRECT`****-Rescoring-p99 auf NVMe (R1/R2) vs. eMMC (R0):** _Experimentdesign:_ 5.000 zufällige Batches à 30 × 4-KiB-`O_DIRECT`-Reads aus einem 200-MiB-`CSG2`-Container (nach `POSIX_FADV_DONTNEED`, parallele Schreiblast 10 MB/s), aufgezeichnet per `HdrHistogram` zur Validierung der eMMC-L1-Abschaltregel.
    
6. **Scheduler-Tail-Latenz auf Jetson Orin ohne vs. mit** **`PREEMPT_RT`** **unter CUDA-Last:** _Experimentdesign:_ Offener Lastgenerator (50 QPS L1 + 10 QPS L2 + 200 Hz `try_observe` + parallele GPU-/`stress-ng`-Last über 30 min = 90.000 L1-Samples), `rtla timerlat` + `HdrHistogram` (CO-korrigiert) auf Standard-L4T vs. `jetson_clocks` + `isolcpus` vs. `PREEMPT_RT`.
    
7. **Kalibrierungs-AUROC/ECE und Fusion-α auf deutschem 3-Säulen-Korpus:** _Experimentdesign:_ N = 600 Queries (200 `GerDaLIR` + 200 `MIRACL-DE` + 200 Domäne/Kennungen) + 150 unbeantwortbare Queries; Vergleich BM25-only, Dense (`bge-m3`), RRF (`0,65/0,35`), `ConvexMinMax` (query-adaptives α) und ONNX-INT8 `mmarco-mMiniLMv2` (Top-25 CPU-Latenz + Abstention-AUROC/ECE), ausgewertet per gepaartem Permutationstest + BH-FDR.