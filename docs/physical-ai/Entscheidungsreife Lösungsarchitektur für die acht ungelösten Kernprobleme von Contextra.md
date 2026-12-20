> **Veraltet (Stand 2026-12-20):** Überholt/ungeprüft — Zahlen (u. a. 1.064 MiB aus Commit 6e6cd1f) gelten nicht als aktueller Stand; maßgeblich sind `docs/CLAIMS.md` und `D-207`.

# Entscheidungsreife Lösungsarchitektur für die acht ungelösten Kernprobleme von Contextra

## Teil A: Executive Summary

|**Problem**|**Prio**|**Kernempfehlung**|**Konfidenz (Begründung)**|**Wichtigste Quelle**|
|---|---|---|---|---|
|**P1 · Crash- & Power-Loss-Konsistenz**|**P0**|Manifest auf atomares CoW-`rename` (V3) mit BLAKE3-Dateidigests, `DurableFileWitness`-Publikationsbarriere, CRC-32C-Epochen-WAL (`MFW5`) und `O_DIRECT`-Cold-Reload nach `fsync`-`EIO` umstellen.|**Hoch** — Publikationsreihenfolge, `errseq_t`-Verhalten und Log-Ununterscheidbarkeit sind durch Primärforschung belegt; nur die isolierte Auslöserkette von `B-511` bedarf noch eines `PUB_TRACE`-Laufs.|Alagappan et al. (FAST '18); Rebello et al. (ATC '20)|
|**P2 · Physisches Löschen & Crypto-Shred**|**P0/P1**|Monotone Dateinamen (`sst-{id:016x}.sst`), Single-Source-of-Truth im Manifest, gebündelte SSTable-Rewrites mit Subject-Filter, `EpochKEK` im TPM-2.0-NV-Index/RPMB sowie ehrliche operator-attestierte Ed25519-Nachweise.|**Hoch** — Flash-FTL-Remanenz und NIST-Purge-Kriterien sind eindeutig belegt; offen bleibt die reale TPM-NV-Verschleißrate unter Feld-Löschraten.|Wei et al. (FAST '11); NIST SP 800-88 Rev. 2 (2025); Lethe (SIGMOD '20)|
|**P3 · Skalierung, Kaltstart & RAM-Budget**|**P0/P1**|Paginierte Scans, Delta-WAL-Replay auf `CSG2`-Artefakten, L0-Tiered/L1+-Leveled-Fence-Index, dynamischer 512-Bit-Blocked-Bloom und striktes **6-Wochen-Stop-Loss-Gate** gegen `redb` v5.0.1 als Fallback.|**Mittel-Hoch** — Filter- und Index-Mathematik sind gesichert; ob der Eigenbau-LSM ≤ 384 MiB RSS und ≤ 1,5 s Kaltstart auf R1/R2 erreicht, entscheidet erst die Zielmessung.|Fjall v3 Architektur (2026); `redb` v5.0.1|
|**P4 · Vektorindex-Lebenszyklus & ARM64**|**P1**|HNSW-Persistenz in `CSG2`/V4-Snapshot, hart gekappter Flat-Tail (≤ 4.096), alleinige SQ8-RAM-Wahrheit + Disk-`f32`-Rescore (auf eMMC/L1 aus), NaviX `adaptive-local` + MN-RU und **stabiles** **`vmull_u8`****+****`vpadalq_u16`** statt `vdotq_u32` (erst Rust 1.98).|**Hoch** — Rust-1.98-Stabilisierung von `vdotq_u32` und ACORN-1-Grenzen sind primär belegt; reale `O_DIRECT`-Rescore-p99 auf R0/R2 sind noch zu messen.|Rust `core::arch` / `#117224` (2026); Qdrant ACORN-Bench (2026); NaviX (VLDB '25)|
|**P5 · Nebenläufigkeit, Fristen & MCP**|**P1**|Analyse vor Schreibsperre ziehen, unveränderliche Snapshots via `arc-swap` v1.9.5, dedizierter WAL-OS-Thread ohne `io_uring`, Shuttle-PCT auf 4 `DocLocks`-Stripes und nebenläufiger `MCP 2026-07-28`-Dispatcher mit Einzelschreiber.|**Hoch** — Lock-Konvoi, `io_uring`-Seccomp-Sperren und MCP-`2026-07-28`-Abbruchregeln sind eindeutig; nur die reale Jetson-EEVDF-Tail-Latenz unter CUDA-Last ist offen.|MCP Spec `2026-07-28`; Vespa Soft/ANN Timeout; Shuttle PCT|
|**P6 · Deutsch-Retrieval, Fusion & Eval**|**P1/P2**|`GermanNormalizationFilter` + CISTEM (60 LOC, 0 Deps) auf Komposita-Teilen, Code-Bug auf SPEC-RRF (0,65/0,35) korrigieren, N ≥ 900 Eval-Suite (3 × 300), zweistufiges Abstention-Gate und `GenerationId`-Zero-Downtime-Reembed.|**Mittel-Hoch** — Stemming- und Fusionsevidenz sind hoch; konkrete deutsche Hybrid-Gewichte (`α`) und ONNX-INT8-CPU-Latenzen erfordern Korpusmessung auf R1/R2.|Weißweiler & Fraser (2018); Bruch et al. (TOIS '23); Louis et al. (2024)|
|**P7 · Abgeleitete Daten & Art. 17 DSGVO**|**P2**|Embeddings/Graphkanten zwingend als personenbezogen behandeln, subjekt-partitionierte Konsolidierung + Kaskadenlöschung, PathRAG auf `_ctx.relations` für 1.1 und **vollständige Entfernung von** **`doc_key`** aus dem Katalog per `CommitSeq`-OCC.|**Hoch** — EDPB 28/2024 und Ghost-Vectors-Empirie widerlegen Soft-Delete und SQ8-Anonymität klar; `CommitSeq`-OCC eliminiert `B-500` restlos.|EDPB Opinion 28/2024; Ghost Vectors (`arXiv:2606.18497`, 2026)|
|**P8 · Regulatorik, Lizenz & Offline-Zeit**|**P2**|CRA-Art.-14-Meldepflicht (seit 11.09.2026 bei OEM-Monetarisierung), MaschinenVO (20.01.2027), KI-VO Digital Omnibus VO (EU) 2026/1744 (in Kraft 27.07.2026) verifiziert; **`OFFLINE_PII_GRACE = 7 Tage`** **unbelegt und streichen**.|**Hoch (Normtexte) / Mittel (Auslegung)** — Alle EU-Verordnungen und Fristen primär über EUR-Lex geprüft; Dual-Licensing-CLA und Rollenabgrenzung erfordern zwingend eine Fachanwältin.|EUR-Lex VO (EU) 2026/1744; EU-Komm. CRA Guidance `C(2026) 5252`|

### Die drei Entscheidungen mit dem größten Hebel

1. **Verbindliches 6-Wochen-Stop-Loss-Gate für den Eigenbau-LSM (P1 + P3):** Der aktuelle Speicherkern verliert im `storebench`-Bericht (Hypothese) 0 von 4 Kriterien gegen SQLite, referenziert fehlende Segmente (`B-511`), scheitert ab 100.001 Dokumenten (`MAX_SCAN_MERGE_ACCUMULATOR`) und erreicht 1.064 MiB RSS. _Folge bei Verschiebung:_ Jede weitere Schicht (P2 Crypto-Shred, P4 Persistenz, P7 Graph) wird auf einem unsicheren Fundament gebaut; verfehlt der Eigenbau nach sechs Wochen `0` Crash-Fehler in 3.500 LazyFS-Commits, ≤ 384 MiB RSS und ≤ 1,5 s Kaltstart, schwenkt der KV-Unterbau sauber auf `redb` v5.0.1.
    
2. **Einmaliges Bündeln der** **`incompat_flags`****-Format-Erweiterung und Entduplizieren der Vektorspeicherung (P1 + P2 + P3 + P4):** Durch den Übergang auf `incompat_flags` in `STORE_FORMAT = 8` (atomares Manifest V3 mit BLAKE3-Dateidigests, SSTable V6 mit Trailer-Hash/AAD/Blocked-Bloom, WAL-Epoche + CRC-32C) sowie das Streichen der `f32`-RAM-Kopie in `FlatIndex` (-146,5 MiB bei 100k × 384d) fallen Datenkorruption, der `NAME_MAX`-Abbruch nach 13 Löschungen und die RAM-Überschreitung in einer Welle weg. _Folge bei Verschiebung:_ Mehrfache Formatbrüche vor 1.0 und ein unheilbares Speicher- und Löschleck bei ersten Pilotkunden.
    
3. **Sofortige Bereinigung falscher Hardware-, Toolchain- und Rechtsannahmen (P4 + P5 + P8):** `vdotq_u32` ist unter dem gepinnten Rust 1.89.0 **nicht** stabil nutzbar (erst ab Rust 1.98.0), kommerzielles OEM-Dual-Licensing löst bereits **seit dem 11. September 2026** die CRA-Hersteller-Meldepflicht nach Art. 14 aus, und `OFFLINE_PII_GRACE = 7 Tage` besitzt keine nachweisbare Rechtsgrundlage. _Folge bei Verschiebung:_ Blockierter ARM64-Build, ungemeldete CRA-Pflichtverstöße ab dem ersten kommerziellen Pilotvertrag und unhaltbare Compliance-Zusagen im Datenblatt.
    

---

## Teil B: Entscheidungsreife Lösungen (P1 bis P8)

### P1 · Crash- und Power-Loss-Konsistenz des Eigenbau-LSM (Priorität P0)

#### a) Kernaussage

Ein lokal betriebener Ein-Knoten-Store kann gemäß dem Ergebnis aus _Protocol-Aware Recovery_ einen abgerissenen Schreibvorgang im allerletzten Log-Frame prinzipiell nicht sicher von echtem Bitrot unterscheiden; deshalb muss das Manifest (`MFMN`) von einem anfälligen Append-Log mit stillem Tail-Abschneiden (`SW-01`) auf **atomares Snapshot-Neuschreiben per** **`write → fsync → rename → sync_dir`** umgestellt werden. Ein typsicherer `DurableFileWitness` im Kompilierpfad erzwingt die auf `ext4` und `XFS` beweisbar crash-sichere Publikationsreihenfolge (neue Dateien schreiben → `fsync` → `rename` → `sync_dir` → erst danach Manifest-Commit → erst danach Unlink), womit `B-511` strukturell ausgeschlossen wird. Alle SSTable-V6-Trailer und `CSG2`-Segmente erhalten 32-Byte-BLAKE3-Dateidigests im Manifest (`SW-02`) sowie vollständige AEAD-AAD-Bindung (`SW-03`), während WAL-Frames (`MFW5`) über `wal_segment_epoch`, Offset-gebundenes CRC-32C und eine End-Prüfsumme bei Frames > 4 KiB abgesichert werden (`SW-11`). Nach einem `fsync`-`EIO` (`fsyncgate`, `B-514`) erzwingt `recover_from_poison` einen vollständigen Cold-Reload inklusive **`O_DIRECT`****-Verifikationslesen** gegen verwaiste, als _clean_ markierte Linux-Page-Cache-Seiten.

  

#### b) Belege

1. **Alagappan et al. —** **_Protocol-Aware Recovery for Consensus-Based Storage_****, USENIX FAST 2018 (Best Paper):** `https://www.usenix.org/conference/fast18/presentation/alagappan`. _Aussage:_ Die Autoren zeigen an `CLStore`/LogCabin/ZooKeeper, dass lokaler Speicher Crash-bedingte unvollständige Schreibvorgänge über getrennte Persistenz-Records von Korruption mitten im Log trennen kann, beim allerletzten Log-Eintrag jedoch prinzipiell nicht disambiguieren kann und dort auf Konsens-Replikate angewiesen ist. _Übertragbarkeit:_ Unmittelbar auf Contextras Ein-Knoten-Store übertragbar — ohne Replikate verbietet sich stilles Abschneiden im Manifest (`SW-01`), während WAL-Torn-Tail-Erkennung streng auf den vorab genullten Bereich oberhalb der Manifest-High-Water-Mark (`retired_hwm_seq`) beschränkt werden muss.
    
2. **RocksDB WAL Recovery Modes & MANIFEST — Meta/RocksDB Wiki & History:** `https://github.com/meta/rocksdb/wiki/WAL-Recovery-Modes`. _Aussage:_ RocksDB unterscheidet `kTolerateCorruptedTailRecords` (Heuristik ohne Trennung von Tail-Bitrot und Torn Write), `kAbsoluteConsistency` (jeder Fehler = Korruption), `kPointInTimeRecovery` (Default ab v6.6, schließt Trunkierungslücken erst zusammen mit `track_and_verify_wals_in_manifest`) und `kSkipAnyCorruptedRecords`, und prüft SST-Dateien per `DB::VerifyFileChecksums` gegen das Manifest (`force_consistency_checks`; der exakte Quelltext von `paranoid_checks` war in den abgerufenen Wiki-Auszügen nicht enthalten). _Übertragbarkeit:_ Bestätigt die Notwendigkeit von Dateiprüfsummen im Manifest (`SW-02`/`SW-03`) und der fail-closed-Manifest-Behandlung.
    
3. **LevelDB Log Reader & SQLite WAL Format — LevelDB Issue** **`#1315`** **/ SQLite Docs & Analyse (2025):** `https://github.com/google/leveldb/issues/1315` und `https://www.sqlite.org/wal.html`. _Aussage:_ LevelDB (`db/log_reader.cc`) liest CRC-gesicherte 32-KiB-Fragmente und kann EOF fälschlich als unvollständigen Record maskieren; SQLite nutzt zwei 32-Bit-Checkpoint-Salts plus eine kumulative Prüfsummenkette über alle WAL-Frames, verwirft aber beim ersten Prüfsummenfehler still alle Folgeframes. _Übertragbarkeit:_ Die Salt-/Epochenbindung von SQLite ist ideal für recycelte `MFW5`-Segmente (`wal_segment_epoch`), während stilles Abschneiden ab dem ersten Fehler für Contextras Manifest und für WAL-Bereiche vor `retired_hwm_seq` inakzeptabel ist.
    
4. **etcd, LMDB,** **`redb`****,** **`sled`****,** **`Fjall`** **& TigerBeetle im Recovery-Vergleich:** `https://etcd.io/docs/v3.7/op-guide/data_corruption/`, `https://crates.io/crates/redb`, `https://fjall-rs.github.io/post/fjall-3/` und `https://docs.tigerbeetle.com/concepts/safety/`. _Aussage:_ `LMDB` und `redb` v5.0.1 vermeiden WAL-Tail-Ambiguität durch Copy-on-Write-B+Bäume mit doppelten Meta-Pages (`redb` prüfsummiert zusätzlich alle Seiten); `etcd` isoliert defekte WAL-Dateien (`*.wal.broken`) und prüft Korruption über Cluster-Revisionshashes; `sled` führt laut Fjall-Benchmarks `fsync` nicht zuverlässig aus; `Fjall` v3 schützt Blöcke mit 128-Bit-`XXH3` (Details zur internen WAL-Tail-Heuristik waren in der Fjall-3-Release-Doku nicht dokumentiert); TigerBeetle kombiniert Hash-Ketten, `O_DIRECT`, mehrfache Superblock-Kopien und Protocol-Aware Recovery ohne stilles WAL-Abschneiden. _Übertragbarkeit:_ Untermauert atomares CoW-`rename` für das Manifest, `O_DIRECT` gegen Page-Cache-Geister und durchgehende Dateiprüfsummen.
    
5. **Pillai et al. —** **_All File Systems Are Not Created Equal_** **(ALICE/BOB), USENIX OSDI 2014:** `https://www.usenix.org/conference/osdi14/technical-sessions/presentation/pillai`. _Aussage:_ Die Analyse von 16 Konfigurationen aus `ext2/3/4`, `XFS`, `btrfs` und `ReiserFS` entdeckte 60 Crash-Schwachstellen in 11 produktiven Systemen und zeigte, dass `rename()` allein nur den Verzeichniseintrag atomar tauscht, ohne vorangehendes Datei-`fsync` und nachfolgendes Verzeichnis-`fsync` jedoch Null-Dateien oder verlorene Namen erzeugt. _Übertragbarkeit:_ Legt das zwingende Minimalprotokoll für `contextra-sys/src/durable.rs` (Datei 02) über alle POSIX-Dateisysteme fest.
    
6. **Mohan et al. —** **_Finding Crash-Consistency Bugs with Bounded Black-Box Crash Testing_** **(CrashMonkey & ACE), USENIX OSDI 2018 & Linux** **`ext4`****-Doku:** `https://www.usenix.org/conference/osdi18/presentation/mohan` und `https://www.kernel.org/doc/html/v5.4/admin-guide/ext4.html`. _Aussage:_ CrashMonkey/ACE fanden 24 von 26 historischen sowie 10 neue Kernel-Bugs (8 in `btrfs`, 2 in `F2FS`, darunter gebrochene `rename`-Atomarität und verlorene `fsync`-Dateien), während `ext4` (`data=ordered`) und `XFS` deutlich stabiler waren; `ext4`-`auto_da_alloc` fängt vergessene `fsync`s nur heuristisch ab und existiert auf `XFS` nicht. _Übertragbarkeit:_ Rechtfertigt die Fail-Closed-Ablehnung von `btrfs`/`ZFS` (SPEC §2.5) und verbietet jede implizite Abhängigkeit von `ext4`-Heuristiken.
    
7. *_Rebello et al. —_ __Can Applications Recover from fsync Failures?___, USENIX ATC 2020 / ACM TOS 2021 & Linux_ _`errseq_t`_ _(bis Kernel 6.18/7.2, 2026):_* `https://www.usenix.org/conference/atc20/presentation/rebello` und `https://www.kernel.org/pub/linux/kernel/v6.x/ChangeLog-6.18.50`. _Aussage:_ Auf `ext4`, `XFS` und `btrfs` markiert der Linux-Kernel Seiten nach Writeback-`EIO` als _clean_ und gibt sie zur Eviction frei; `errseq_t` korrigiert bis in aktuelle 6.x/7.x-Kernel nur die Fehler-_Meldung_ je FD, nicht den Datenverlust (ein erneutes `fsync()` meldet fälschlich `0`, Page-Cache-Reads zeigen „Schrödinger-Daten“). Gegenposition aus der Cloud-Storage-Literatur (CloudJump-Analyse): Bei kurzlebigen transienten Cloud-`EIO`s vermeidet erst vollständiges **`O_DIRECT`** (oder anwendungsseitiges Pinning + Re-Write aus eigenen Puffern ohne Checkpoint-Fortschritt) einen harten Prozess-`PANIC`. _Übertragbarkeit:_ Für eine eingebettete Bibliothek ohne Prozess-`PANIC`-Recht ist bei gepuffertem WAL **Handle-Poisoning + vollständiger Cold-Reload mit** **`O_DIRECT`****-Verifikationslesen (****`B-514`****)** die sicherste Lösung.
    
8. **Koopman —** **_32-Bit CRCs_** **(IEEE DSN 2002),** **`crc-fast`****/****`crc32c`** **& BLAKE3/XXH3 Benchmarks:** `https://users.ece.cmu.edu/~koopman/networks/dsn02/dsn02_koopman.pdf`, `https://crates.io/crates/crc-fast/1.2.1`, `https://github.com/BLAKE3-team/BLAKE3` und `https://github.com/cyan4973/xxhash`. _Aussage:_ Castagnoli CRC-32C (`0x1EDC6F41`) hält `HD = 6` (alle 1–5-Bit-Fehler) bis `5.243` Bit und `HD = 4` (alle 1–3-Bit-Fehler) bis `2.147.483.615` Bit (~~256 MiB), während IEEE CRC-32 (~~~~`0x04C11DB7`~~~~) bereits ab~~ ~~`2.974`~~ ~~Bit unter~~ ~~`HD = 5`~~ ~~und ab~~ ~~`91.607`~~ ~~Bit (~~11,4 KiB) unter `HD = 4` abfällt. Hardware-CRC-32C erreicht auf Server-CPUs (AMD Genoa / AWS Graviton4) `18,5–21,1 GiB/s` bei 1 KiB (`31,6–54,6 GiB/s` bei 1 MiB) — _übertragen auf R1 (Zen+, SSE4.2) und R2 (Cortex-A78AE, ARMv8-CRC):_ geschätzt `~4–12 GiB/s` (`< 1 µs` je 4-KiB-Block). `XXH3` erreicht `31,5–57,9 GB/s` (ohne HD-Garantie), BLAKE3 `~2,2–17 GB/s` (kryptografische 128-Bit-Kollisionsresistenz, auf `aarch64` seriell langsamer als auf x86). _Übertragbarkeit:_ CRC-32C (positions- und epochengebunden) ist optimal für WAL-Frames/SST-Blöcke, BLAKE3-256 für Datei-Trailer und Manifest-Integrität.
    
9. **Ramos et al. —** **_When Amnesia Strikes_** **(LazyFS, PVLDB 2024), TigerBeetle VOPR, FoundationDB DST & Kernel** **`dm-log-writes`****/****`dm-flakey`****:** `https://www.researchgate.net/publication/383578399_When_Amnesia_Strikes_Understanding_and_Reproducing_Data_Loss_Bugs_with_Fault_Injection`, `https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/internals/vopr.md` und Kernel-Doku. _Aussage:_ Eine dreistufige Testpyramide kombiniert deterministische In-Memory-Simulation (Seed-reproduzierbar wie FoundationDB/VOPR/`CrashVfs`), Userspace-FUSE-Amnesie (`LazyFS` mit ungesynctem Cache-Verlust + nicht-linearen Torn Writes, genutzt in Jepsen-Analysen) und Kernel-Block-Replay (`dm-log-writes` an jedem `FUA`/`FLUSH`, `dm-flakey error_writes`). _Übertragbarkeit:_ Liefert mit Clopper-Pearson-Absicherung (`N = 2.000` `CrashVfs`-Seeds → `p95 < 0,15 %`, `3.500` LazyFS-Commits → `p95 < 0,086 %`) das belastbare Gate für P1.
    

#### c) Optionenmatrix

|**Option**|**Korrektheit**|**Aufwand**|**Risiko**|**RAM / Latenz**|**Formatbruch**|
|---|---|---|---|---|---|
|**O0 · Nichts tun** (Status quo)|**Ungenügend** (`B-511`, `SW-01/02/03/11`, `fsyncgate` offen)|0 PW|**Kritisch** (stiller Datenverlust, nicht öffnende Stores)|Unverändert|Nein|
|**O1 · Nur Manifest-Heuristik flicken** (Append-Manifest behalten, `sync_dir` nachziehen)|**Mittel** (`SW-01` bleibt prinzipiell unlösbar im letzten Frame; `SW-02/03` offen)|~1,5 PW|Hoch (Torn-Tail vs. Bitrot im Manifest bleibt heuristisch)|Keine messbare Änderung|Nein|
|**O2 · Atomares Manifest V3 +** **`DurableFileWitness`** **+** **`incompat_flags`** **+** **`O_DIRECT`****-Cold-Reload (Empfohlen)**|**Hoch / Beweisbar sicher** (alle `SW-01/02/03/11`, `B-511`, `B-514` geschlossen)|~4–5 PW|Niedrig (Dual-Reader hält Bestand lesbar)|+< 0,1 ms je Flush (atomares Manifest ~10–50 KiB), 0 RAM-Zuwachs|**Soft-Bump** via `incompat_flags` in Format 8 (Bestand lesbar)|
|**O3 · Vollständiger Neubau als Single-File-CoW-Store (LMDB/redb-Stil)**|**Hoch** (keine WAL-/Multi-File-Sync-Lücken)|~12+ PW (oder Kauf `redb` → P3)|Hoch (bricht `MFW5`/`CSG2`-Vertrag)|Höhere Schreibverstärkung auf eMMC|**Harter Bruch** (verletzt harte Schreibpfad-Vorgabe)|

#### d) Empfehlung mit Begründung und Verwerfungsgründen

**Empfehlung: Option O2.** Sie schließt `SW-01`, `SW-02`, `SW-03`, `SW-11`, `B-511` und `B-514` vollständig, ohne den verbindlichen `MFW5`/`CSG2`/`submit_commit`-Vertrag zu brechen.

  

Da Manifest-Updates ausschließlich bei Flush, Compaction, Cutover und Erase auftreten (nicht je Einzel-Commit), ersetzt jeder Manifest-Commit das bisherige Append-Log durch ein vollständiges atomares Snapshot-Schreiben über `AtomicFileWriter::create` (`02`, `contextra-sys/src/durable.rs`): `MANIFEST.tmp` (inklusive `compat_flags`, `incompat_flags`, persistenter monotoner `next_file_id: u64`, aller `live`/`dead`-Dateien mit **32-Byte-BLAKE3-Digest und Dateigröße** sowie Trailer-BLAKE3) → `fsync(MANIFEST.tmp)` → `rename(MANIFEST.tmp, MANIFEST)` → `sync_dir(data_dir)`. Unter dem Zielnamen `MANIFEST` liegt dadurch niemals ein abgerissener Frame; jeder Prüfsummenfehler in `MANIFEST` ist folglich eindeutig echtes Bitrot (`Corruption`, fail-closed) und schließt `SW-01` ab.

  

Um `B-511` (Manifest referenziert fehlende Datei) strukturell auszuschließen, akzeptiert `Manifest::commit_state` ausschließlich `DurableFileWitness`-Tokens, die erst nach der Barriere `fsync(file) → rename → sync_dir(data_dir)` ausgestellt werden. Zusätzlich wartet `LsmStorage::close_once` (`05`, `lsm/mod.rs`) alle laufenden `JoinHandle`s von `MergeJob`, `CompactionEngine` und `PendingDelete` geordnet unter `FLUSH_MUTEX` ab, bevor `DirLock` freigegeben wird. SSTable V6 ergänzt im Trailer einen 32-Byte-BLAKE3 über Index, Filter, Metadaten und `max_seq` (`SW-02`) sowie verpflichtende AEAD-Kontextbindung über `KeyManager::seal(&Aad { domain: Domain::Sst, … })` (`01`, `aead.rs`, `SW-03`). Im WAL (`MFW5`, `06`) aktivieren freie Bits in `Mfw5Header::flags: u8` hardwarebeschleunigtes `CRC-32C` (Bit 1), `wal_segment_epoch: u64` im Header und Prüfsummen-Input gegen Altbytes bei recycelten Segmenten (Bit 2) sowie eine End-Prüfsumme für Frames > 4 KiB gegen nicht-sequenzielle Block-Torn-Writes (Bit 3, `SW-11`). Die WAL-Recovery stuft ein fehlerhaftes Ende nur dann als `Torn` ein, wenn der Offset strikt hinter `WalCheckpointV5::retired_hwm_seq` liegt **und** alle Bytes dahinter bis EOF `0x00` sind (`remaining_stream_is_all_zeros`, `06`). Nach einem `fsync`-`EIO` (`B-514`) schließt `recover_from_poison` sämtliche FDs, verwirft den gesamten RAM-Zustand, ruft best-effort `POSIX_FADV_DONTNEED` auf und liest Manifest sowie WAL über `Vfs::read_verified` (`O_DIRECT`, `02`, `vfs.rs`) direkt vom Medium neu ein.

  

**Verwerfungsgründe:** **O0** verletzt `INV-RECOVER-1/2` und blockiert Release 1.0. **O1** belässt die prinzipiell unlösbare Tail-Ambiguität im Manifest und schützt weder SSTable-Trailer noch AEAD-Kontext. **O3** bricht die harte Randbedingung (`submit_commit`/`MFW5`/`CSG2`) und bleibt erst als Stop-Loss-Fallback in P3 zulässig.

  

#### e) Umsetzungsskizze für Rust

Betroffene Dateien: **02** (`contextra-sys/src/durable.rs`, `contextra-ports/src/vfs.rs`), **05** (`contextra-store/src/lsm/mod.rs`), **06** (`contextra-store/src/manifest/{core.rs, entry.rs, state.rs}`, `sstable/{builder.rs, reader.rs}`, `wal/mfw5.rs`, `lsm/ops/{compaction.rs, segment_merge.rs}`).

  

```rust
// Datei 06: crates/contextra-store/src/manifest/core.rs (Ring 1, Zero-Panic, kein [])
/// Beweist statisch: Dateiinhalt (fsync) UND Verzeichniseintrag (sync_dir) sind durabel (B-511).
#[derive(Debug, Clone)]
pub(crate) struct DurableFileWitness {
    pub(crate) name: String,
    pub(crate) len: u64,
    pub(crate) blake3: [u8; 32],
}

pub(crate) fn publish_staged_file(
    io: &crate::io_seam::StoreIo,
    tmp: &std::path::Path,
    dest: &std::path::Path,
    blake3: [u8; 32],
    len: u64,
) -> contextra_types::Result<DurableFileWitness> {
    let parent = dest
        .parent()
        .ok_or_else(|| contextra_types::ContextraError::invalid_input("missing parent dir"))?;
    io.vfs().rename(tmp, dest)?; // tmp wurde zuvor via contextra_sys::durable::sync_file gesynct
    io.vfs().sync_dir(parent)?;
    let name = dest
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| contextra_types::ContextraError::invalid_input("invalid file name"))?
        .to_owned();
    Ok(DurableFileWitness { name, len, blake3 })
}

pub const INCOMPAT_MANIFEST_V3_ATOMIC: u32 = 1 << 0;
pub const INCOMPAT_SST_V6_TRAILER_AAD: u32 = 1 << 1;
pub const INCOMPAT_WAL_V5_CRC32C_EPOCH: u32 = 1 << 2;
pub const KNOWN_INCOMPAT_MASK: u32 =
    INCOMPAT_MANIFEST_V3_ATOMIC | INCOMPAT_SST_V6_TRAILER_AAD | INCOMPAT_WAL_V5_CRC32C_EPOCH;

pub(crate) fn validate_incompat_flags(incompat: u32) -> contextra_types::Result<()> {
    let unknown = incompat & !KNOWN_INCOMPAT_MASK;
    if unknown != 0 {
        return Err(contextra_types::ContextraError::UnsupportedStoreVersion {
            found: format!("incompat_flags=0x{unknown:08x}").into_boxed_str(),
        });
    }
    Ok(())
}
```

#### f) Abnahmetests

1. **Testpyramide Stufe 1 — Deterministische Crash-Enumeration (****`CrashVfs`****, Datei 09):** Byte-Offset-Vollmatrix für `MFW5` (`B-42`) plus `for_each_crash_point_with` über alle 5 `CrashPolicy`-Modi (`DropUnsynced`, `TornTail`, `PartialNamespace`, `BitFlip`, `KeepAll`) auf Flush, Segment-Merge, Cutover und Erase: **≥ 2.000 Seeds / 100 % aller Syscall-Punkte** (Clopper-Pearson `p95 < 0,15 %`), Erwartung: **0 verlorene Commits, 0 halbe Zustände, 0 fehlende Dateien im Manifest (****`B-511`****)**; jeder injizierte Bitflip im Manifest oder SSTable-Trailer liefert zwingend `Corruption`. Hardware: CI (`x86_64`) + R2 (`aarch64`).
    
2. **Testpyramide Stufe 2 —** **`LazyFS`****-Power-Loss-Matrix (****`storebench`****):** **≥ 300 Crash-Zyklen** mit je 1..25 `\n`-terminierten ACKs vor `SIGKILL` + `lazyfs::clear-cache` + nicht-linearem Torn Write → **≥ 3.500 bestätigte Commits** (`p95 < 0,086 %`), 0 Verluste, 0 Open-Failures. Hardware: R1 (`ext4`, NVMe).
    
3. **Testpyramide Stufe 3 — Kernel-Block-Layer (****`dm-log-writes`** **+** **`dm-flakey`****):** Replay an jedem `FUA`/`FLUSH`-Punkt eines 10.000-Dokumente-Laufs auf echtem `ext4` (`data=ordered,barrier=1`) → `doctor` 100 % grün; `dm-flakey error_writes` injiziert echtes Writeback-`EIO` → Store wechselt in `Poisoned`, `recover_from_poison` lädt über `O_DIRECT` ohne Divergenz. Hardware: R1.
    
4. **Soak-Test (****`B-40`****):** **10 vollständige Zyklen** à 100.000 Dokumente + Hintergrund-Merge + `quiesce()` + `close()` + Reopen + `doctor` + Rauchsuche auf R1: **10/10 ohne Befund**.
    

#### g) Risiken und Restunsicherheit

Laufwerke mit lügnerischem flüchtigem Schreibcache (ignorierte `FLUSH`/`FUA`-Befehle auf Consumer-NVMe/eMMC ohne Power-Loss-Protection) sind rein softwareseitig nicht absicherbar; hier schützt ausschließlich die Hardware-Diagnose in `contextra doctor` (`B-203`, Datei 02: `fsync`-Latenzprobe < 20 µs als Warnung, Prüfung von `/sys/block/*/queue/fua` und `/proc/mounts`). Die konkrete Auslöserkette des einmalig in `storebench` berichteten `B-511` (`vis-…-m0009.csg`) war ohne Repository-Ausführung nur statisch auf fehlendes `JoinHandle`-Await in `close()`, fehlendes `sync_dir` und flüchtigen `segment_counter` eingrenzbar; erst ein Lauf mit `PUB_TRACE`-Instrumentierung auf R1 schließt einen weiteren ungesehenen Pfad endgültig aus.

  

#### h) Folgen für Backlog und Format

- **Betroffene Backlog-IDs:** Schließt `B-511` (P0), `B-514` (P1), `B-515` (P2), `B-40` (P1), `B-42` (P0), `B-203` (P2); **streicht** **`B-22`** (Zwei Manifest-Generationen für Non-Atomic-Rename sind auf Tier-1-Linux-`ext4`/`XFS` überflüssig). Neu anlegen: **`B-519`** **(P0: Persistente monotone** **`next_file_id: u64`** **im Manifest)**.
    
- **Format-Bump:** **Kein Breaking-Bump weg von** **`STORE_FORMAT = 8`** — gebündelte Aktivierung über `incompat_flags` (Teil C), sodass bestehende Format-8-Dateien lesbar bleiben und bei Compaction/Rollover automatisch auf V3/V6/CRC-32C migrieren.
    
- **Reihenfolge:** **Welle 1 (P0-Blocker)** vor P2 (Teil 2), P3-Stop-Loss-Gate und P4-Persistenz.
    

---

### P2 · Physisches Löschen: vollständig, bezahlbar, nachweisbar (Priorität P0/P1)

#### a) Kernaussage

Der Abbruch nach 13 physischen Löschungen (`purge_lsm.rs:281`) wird sofort durch feste 24-Byte-Dateinamen (`sst-{file_id:016x}.sst`) aus der persistenten Manifest-`next_file_id` behoben, während `pending-delete.list` entfällt und vollständig in `ManifestState::dead` aufgeht. Statt jede überlappende SSTable pro Einzellöschung neu zu schreiben, bündelt Contextra Löschläufe als **Bulk-Erase mit FADE-Tombstone-Altersschwelle (****`D_th`****)** und **Per-SSTable-DocKey/Subject-Filtern**, sodass jede betroffene SSTable je Löschzyklus höchstens einmal umgeschrieben wird. Weil Datei-Überschreibungen auf NAND-Flash (SSD/eMMC) laut Wei et al. (FAST '11) und NIST SP 800-88 Rev. 2 (2025) bis zu 87 % FTL-Restkopien hinterlassen, unterbleiben TBW-schädigende Überschreibläufe vor `unlink`; echte Flash-Löschgarantie liefert ausschließlich **Subject-DEK-Crypto-Shredding** mit einer hardware-überschreibbaren 32-Byte-`EpochKEK` im TPM-2.0-NV-Index bzw. eMMC-RPMB. Der Ed25519-`DeletionProof` wird ehrlich als **operator-attestiertes, RFC-9162-hash-verkettetes Audit-Artefakt** deklariert und durch zweistufiges `verify-erased` (strukturell entschlüsselt + Positiv-Kontroll-Selbsttest + Sparse-Merkle-Abwesenheitsbeweis + Rohbyte-Leckscan) abgesichert.

  

#### b) Belege

1. **Sarkar, Papon, Staratzis, Athanassoulis —** **_Lethe: A Tunable Delete-Aware LSM Engine_** **(FADE & KiWi), ACM SIGMOD 2020:** `https://subhadeep.net/assets/fulltext/Lethe_A_Tunable_Delete-Aware_LSM_Engine.pdf`. _Aussage:_ FADE garantiert eine konfigurierbare Löschlatenz-Obergrenze `D_th` über Datei-Metadaten zu Tombstone-Anzahl und -Alter bei nur **4 %–25 % höherer Schreibverstärkung** (langfristig im 1-Jahres-Lauf teils nur +0,7 % netto), **1,17×–1,4× höherem Lesedurchsatz** und **2,1×–9,8× geringerer Platzverstärkung**; KiWi reduziert sekundäre Range-Delete-I/O um **76 %** via 2D-Delete-Tiles (`h = 8`). _Übertragbarkeit:_ FADE integriert sich direkt in `CostBasedAdaptivePlanner` (`05`, `compaction/adaptive.rs`), während das leichtgewichtige `Subject→SST`-Filter-Mapping die KiWi-Idee für Contextra ohne komplexe 2D-Tile-Sortierung annähert.
    
2. **RocksDB (****`CompactOnDeletionCollector`****,** **`DeleteRange`****), TiKV, Cassandra, ScyllaDB & FoundationDB:** `https://github.com/facebook/rocksdb/blob/main/include/rocksdb/utilities/table_properties_collectors.h`, `https://tikv.org/deep-dive/key-value-engine/rocksdb/`, `https://cassandra.apache.org/doc/4.1/cassandra/operating/compaction/index.html`, `https://docs.scylladb.com/manual/branch-2026.4/cql/compaction.md` und `https://apple.github.io/foundationdb/configuration.html`. _Aussage:_ RocksDB löst gezielte Compactions über Sliding-Window-Tombstone-Zähler (`sliding_window_size`, `deletion_trigger`, `deletion_ratio`) aus und nutzt `DeleteFilesInRange` für vollständig überdeckte SSTables (TiKV spart per Compaction Guard 45 % Write-I/O); Cassandra/ScyllaDB nutzen `gc_grace_seconds` für verteilte Replikat-Reparatur und Single-SSTable-Tombstone-Compaction (ScyllaDB verzichtet auf `unchecked_tombstone_compaction`); FoundationDBs B-Tree-Engines (SQLite/Redwood) benötigen für physische Bereinigung vollständige Server-Rewrites (`perpetual_storage_wiggle`). _Übertragbarkeit:_ Im Ein-Knoten-Store kollabiert `gc_grace_seconds` auf `oldest_snapshot_seq`, und bereichs-/filtergestützte LSM-Rewrites sind B-Tree-Vollrebuilds überlegen. _(Hinweis zu Bulk-Erase-Algorithmen: Neben RocksDBs_ _`DeleteRange`__/__`DeleteFilesInRange`_ _und Lethes FADE/KiWi wurde kein eigenständiger veröffentlichter LSM-Algorithmus für beliebige gestreute Punktschlüssel-Bulk-Erases jenseits gebündelter Ein-Pass-Filter-Rewrites gefunden — gesucht in SIGMOD/VLDB/FAST-Proceedings.)_
    
3. **Wei, Grupp, Spada, Swanson —** **_Reliably Erasing Data From Flash-Based Solid State Drives_****, USENIX FAST 2011 & eMMC-Remanenzstudie:** `https://www.usenix.org/event/fast11/tech/full_papers/Wei.pdf` und `https://pure.uva.nl/ws/files/117732461/Experimental_Evaluation_of_e.MMC_Data_Recovery.pdf`. _Aussage:_ Direkte NAND-Chip-Auslesungen auf 12 SSDs (6 %–25 % Over-Provisioning) zeigten, dass normales Dateisystem-Löschen 4,3 %–91,3 % und selbst **100-faches Überschreiben einer Einzeldatei noch 79 %–87 %** der Daten wiederherstellbar zurücklässt; auf eMMC ist `TRIM` nur ein Hinweis, und `Sanitize` bereinigt nur ungemappte Bereiche. _Übertragbarkeit:_ Belegt eindeutig, dass Datei-Überschreiben vor `unlink` auf NVMe (R1/R2) und eMMC (R0) wirkungslos ist und nur die Flash-Lebensdauer (TBW) zerstört.
    
4. **NIST SP 800-88 Revision 2 (26. September 2025) &** **`NVMe Sanitize`** **/** **`ATA Secure Erase`** **/ IEEE 2883-2022:** `https://csrc.nist.gov/pubs/sp/800/88/r2/final` und `https://safeguard.sh/resources/blog/nvme-and-ata-sanitize-commands-explained-crypto-erase-block-erase-and-overwrite`. _Aussage:_ NIST SP 800-88 Rev. 2 erklärt Mehrfach-Überschreiben für obsolet, verweist für gerätespezifische Verfahren auf IEEE 2883-2022 (wo § 8.8 für verlötetes eMMC kein Geräte-Purge vorsieht) und erkennt **Cryptographic Erase (CE)** als vollwertiges _Purge_ an — zwingend unter den Vorbedingungen: keine frühere Klartextspeicherung, ≥ 128-Bit-Schlüsselstärke und verifizierte Vernichtung aller Schlüsselkopien; `NVMe Sanitize` und `ATA Secure Erase` wirken stets nur geräte-/namespace-weit (15–45 min bei Block Erase auf Multi-TB-SSDs), nicht pro Einzelsubjekt. _Übertragbarkeit:_ Zwingt zu per-Subjekt-Crypto-Shredding für Art. 17 auf laufenden Systemen.
    
5. **TPM 2.0 Library Spec v1.84 (TCG, Dez. 2024), eMMC RPMB & physikalische Schlüsselangriffe:** `https://cdn.trustedcomputinggroup.org/production/Trusted_Platform_Module_2_0_Library_Part_3_Version_184_pub_2337d80b91.pdf`, `http://www.skyhighmemory.com/download/applicationNotes/Understanding%20and%20Using%20eMMC%20RPMB.pdf`, EMFI-Studie (`arXiv:2511.22340`, Nov. 2025) und Halderman et al. (_Cold Boot Attacks_, USENIX Security '08). _Aussage:_ TPM-2.0-NV-Indizes (beachte NV-Verschleißgrenzen!) und eMMC-RPMB (authentifizierte 256-B-Blöcke mit monotonem Zähler + HMAC-SHA256, Einmal-Schlüsselprogrammierung im TEE) ermöglichen echtes In-Place-Überschreiben ohne FTL-Restkopien; gegen Swap/Core-Dumps/Cold-Boot bleiben `mlock`, `MADV_DONTDUMP`, `PR_SET_DUMPABLE=0` und sofortiges Zeroizing nötig, während physische EMFI- und Cold-Boot-Angriffe im Labor Restrisiken darstellen. _Übertragbarkeit:_ Bildet das Hardware-Root-of-Erasure für `Regulated` auf R1 (TPM 2.0) und R0/R2 (fTPM/TPM2/RPMB).
    
6. **EDPB Coordinated Enforcement Report 2025 (10. Februar 2026), BSI** **`CON.6.A12`****, RFC 9162 & Sparse Merkle Tree (Proof-of-Absence):** `https://jetico.com/blog/what-the-edpbs-right-to-erasure-report-reveals-about-where-organizations-still-struggle/`, `https://recyclwerk.de/datenloeschung-it-hardware` und `https://www.ndss-symposium.org/wp-content/uploads/2017/09/12_2_1.pdf`. _Aussage:_ Der EDPB-Bericht über 764 Verantwortliche (32 Aufsichtsbehörden) rügte fehlende Backup-Löschprozesse und mangelnde Nachweise; Datenschutzbehörden (u. a. CNIL, ICO) und BSI `CON.6` erkennen kryptografische Löschung bei getrennt verwalteten Schlüsseln an. RFC-9162-Transparenzlogs und Sparse Merkle Trees liefern $O(\log N)$-Inklusions- und Abwesenheitsbeweise über den jeweils beglaubigten Zustand. _Übertragbarkeit:_ Belegt die Kombination aus Ed25519-signierter Auditkette und SMT-Abwesenheitsnachweis über `SubjectKeyRegistry` bei ehrlicher Einordnung als _operator-attestiert_.
    

#### c) Optionenmatrix

|**Option**|**Korrektheit**|**Aufwand**|**Risiko**|**RAM / Latenz**|**Formatbruch**|
|---|---|---|---|---|---|
|**O0 · Nichts tun**|**Defekt** (Abbruch nach 13 Löschungen; `O(K·S)` Rewrites; kein Crypto-Shred)|0 PW|**Kritisch** (Art.-17-Ausfall)|Extrem hohe Write-Amp|Nein|
|**O1 · Nur Dateiname +** **`unlink`** **+ Software-****`subjects.kdb`** **auf demselben Flash**|**Unvollständig** (alte `subjects.kdb` überlebt in SSD-FTL-Blöcken)|~3 PW|Hoch (Schein-Crypto-Shred auf Flash)|Niedrig|Additiv (`keys/subjects.kdb`)|
|**O2 · Feste File-IDs + Bulk-FADE-Rewrite (≤ 1× je SSTable) +** **`EpochKEK`** **(TPM2-NV/RPMB/ext. KMS) + 2-Stufen-****`verify-erased`** **+ Ed25519-Proof (Empfohlen)**|**Vollständig** (ehrlich NIST-SP-800-88-r2-konform innerhalb dokumentierter Hardware-Grenzen)|~6–7 PW|Mittel (TPM2-NV-Wear-Budget & Key-Backup-Disziplin managen)|~1–2 MiB Key-Cache; WA ≤ +25 % (FADE), ≤ 1 Rewrite je SSTable pro Batch|**Soft-Bump** (`incompat_flags` + externes `keys/subjects.kdb`)|
|**O3 · Voll-Device-****`NVMe Sanitize`** **/** **`eMMC Sanitize`** **je Löschantrag**|**Unpraktikabel** (löscht gesamten Datenträger aller Nutzer)|~1 PW|**Inakzeptabel** (Verfügbarkeitsverlust, 15–45 min Block Erase)|Minuten bis Stunden Downtime|Nein|

#### d) Empfehlung mit Begründung und Verwerfungsgründen

**Empfehlung: Option O2.**

  

Zunächst schließt der Sofort-Fix in `purge_lsm.rs:281` (`05`) die `NAME_MAX`-Grenze dauerhaft, indem jede neu geschriebene SSTable einen festen 24-Byte-Namen (`sst-{file_id:016x}.sst`) aus der persistenten `next_file_id` des Manifests erhält; gleichzeitig wird `pending-delete.list` als redundante zweite Wahrheitsquelle gestrichen und vollständig über `ManifestState::dead` (`06`) plus aktive `FileLeaseGuard`s (`05`, `file_lease.rs`) gesteuert.

  

Um „jede SSTable höchstens einmal neu schreiben“ zu garantieren, bündelt `erase_compact_tick` (`05`, `purge_lsm.rs`) wie `purge_segments.rs` alle aktuell im `GatePhase::Erased` befindlichen Aufträge (sowie eine neue `erase_batch`-Schnittstelle) in einem Durchlauf. Jede SSTable trägt im Manifest V3 ihren Schlüsselbereich `[first_key, last_key]`, ihren Per-File-Bloom-Filter sowie im Profil `Regulated` ein 64-Byte-`subject_bloom`; unbeteiligte SSTables werden überhaupt nicht geöffnet. Für reguläre logische Löschungen (`delete` → `Retired`) plant `CostBasedAdaptivePlanner` (`05`, `compaction/adaptive.rs`) anhand von FADE-Metadaten (`oldest_tombstone_seq`, `tombstone_count` in `SstableMetadata`) rollierende Compactions innerhalb einer konfigurierbaren Obergrenze `D_th` (+4 %–25 % Schreibverstärkung statt Voll-Compaction-Spikes).

  

Für echtes flash-sicheres Crypto-Shredding (`B-300`, Datei 01) wird die Hierarchie `Root-EpochKEK (32 B, hardware-überschreibbar in TPM-2.0-NV-Index / eMMC-RPMB / externem KMS)` → verschlüsselt `keys/subjects.kdb` (Key-Commit-AEAD) → enthält `Store-DEK`, `Subject-DEK(subject_id)`, `Doc-DEK` (Mehr-Subjekt-Dokumente) und `Hold-DEK(hold_id)` (kollisionsfreies `LegalHold`) umgesetzt. Beim Widerruf werden `Subject-DEK`s im `mlock`-Vault (`B-202`, `MADV_DONTDUMP`, `PR_SET_DUMPABLE=0`) zeroized, aus `subjects.kdb` entfernt, und der **`EpochKEK`** **wird hardwareseitig überschrieben** — gebatcht pro Erase-Batch bzw. maximal einmal je 5 s, um TPM-NV-Verschleiß zu vermeiden —, sodass alle alten FTL-Kopien von `subjects.kdb` sofort kryptografisch unlesbar werden. Im unverschlüsselten Betrieb wird ausdrücklich **nicht** überschrieben, und der Bericht weist ehrlich `Guarantee::ActiveFilesOnly` aus.

  

Beim zweistufigen `verify-erased` (`B-301`, `05`/`07`) gilt eine klare Trennung: Weil ein Rohbyte-Scan auf verschlüsseltem Bestand sowohl aktive als auch gelöschte Chiffretexte nicht lesen kann (`DiskCheck::NotPossible` für Chiffretext-Abwesenheit), fungiert Stufe 2 (`ErasureMarks::scan_dir`) im verschlüsselten Betrieb ausschließlich als **Klartext-Leck-Wächter** (`DiskCheck::PlaintextLeakCheckOnly`), während Stufe 1 (strukturell entschlüsselte Prüfung aller `LayerScanner` inklusive zwingendem Positiv-Kontroll-Selbsttest `positive_control`) zusammen mit einem **$O(\log N)$** **Sparse-Merkle-Tree-Abwesenheitsbeweis** über den aktiven Bestand der `SubjectKeyRegistry` den technischen Purge-Beleg liefert. Der Ed25519-`DeletionProof` (verankert in einer hash-verketteten PII-freien Auditkette nach RFC 9162) wird rechtlich ehrlich als _operator-attestiert_ (in `Regulated` hardware-signiert) ausgewiesen.

  

**Verwerfungsgründe:** **O0** ist funktional kaputt. **O1** schließt die FTL-Lücke alter `subjects.kdb`-Versionen nicht. **O3** zerstört Fremddaten und unterbricht den Betrieb für bis zu 45 Minuten.

  

#### e) Umsetzungsskizze für Rust

Betroffene Dateien: **01** (`contextra-crypto/src/{lib.rs, subject_keys.rs, deletion_proof.rs}`), **02** (`contextra-sys/src/vault.rs`), **05** (`contextra-store/src/erasure/{purge_lsm.rs, pending.rs, mod.rs}`), **07** (`contextra-engine/src/collection/purge.rs`).

  

```rust
// Datei 05: crates/contextra-store/src/erasure/purge_lsm.rs (Fix Zeile 281!)
pub(crate) fn next_sst_path(data_dir: &std::path::Path, file_id: u64) -> std::path::PathBuf {
    data_dir.join(format!("sst-{file_id:016x}.sst")) // fix 24 Byte, kein Namenswachstum
}

// Datei 01: crates/contextra-crypto/src/subject_keys.rs (Ring 0, Zero-Panic)
pub trait EpochKekStore: Send + Sync {
    /// Liest (epoch, 32B KEK) aus TPM2-NV / RPMB / externem KMS.
    fn load_epoch_kek(&self) -> contextra_types::Result<(u64, ZeroizingKey32)>;
    /// Überschreibt Hardware-Slot atomar mit neuem KEK (vernichtet Vorgänger-Epoche).
    fn rotate_epoch_kek(
        &self,
        new_epoch: u64,
        new_kek: &ZeroizingKey32,
    ) -> contextra_types::Result<()>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiskCheckVerdict {
    ClearPlaintext,            // Klartext-Store: 0 Treffer in aktiven Dateien (keine FTL-Garantie)
    PlaintextLeakCheckOnly,    // Verschlüsselter Store: 0 Klartext-Lecks; Chiffretext via Stufe 1 + SMT
    ResidueFound { hits: u64 },
}

// Ablauf SubjectKeyRegistry::revoke_batch(&self, subjects: &[SubjectRef], rng: &dyn Rng):
// 1. Subject-DEKs im mlock-Vault zeroizen & aus BTreeMap entfernen (Hold-DEKs bleiben intakt).
// 2. SMT-Wurzel + Proof-of-Absence über aktive Subject-Hashes berechnen.
// 3. Neuen 32B EpochKEK via Rng erzeugen -> subjects.kdb.tmp mit Key-Commit-AEAD versiegeln.
// 4. fsync(subjects.kdb.tmp) -> rename -> sync_dir -> EpochKekStore::rotate_epoch_kek().
```

#### f) Abnahmetests

1. **Endlos-Erase-Test (Regression** **`purge_lsm.rs:281`****):** **100 aufeinanderfolgende physische** **`erase(…, Purged)`****-Läufe** auf derselben Collection auf R1: **100/100 erfolgreich**, maximale Dateinamenlänge in `data_dir` streng ≤ 32 Byte (statt Absturz bei Lauf 14).
    
2. **Einmal-Rewrite- & FADE-Gate:** 50 SSTables, Bulk-Erase von 500 Dokumenten aus genau 5 SSTables → `sst_rewrites_total == 5` (die 45 unberührten SSTables erzeugen 0 Read-/Write-Bytes); Write-Amp-Aufschlag bei 2 % kontinuierlichen Deletes über 100k Ops mit FADE ≤ +25 % gegenüber Baseline ohne FADE.
    
3. **Crypto-Shred-Negativtest (R1 mit** **`swtpm`** **/ echtem TPM 2.0):** Kopiere gesamte `data_dir` + altes `keys/subjects.kdb` _vor_ `erase_subject("user:anna")` (simuliert FTL-Remanenz), führe `erase_subject` + `EpochKEK`-Rotation aus → Öffnen der alten `subjects.kdb`-Kopie mit aktuellem TPM-NV-Index scheitert deterministisch (`Crypto`), `verify-erased` meldet Stufe 1 = 0 Treffer + Positiv-Kontrolle bestanden + `PlaintextLeakCheckOnly`, `contextra verify-proof` prüft Ed25519-Signatur und SMT-Nichtmitgliedschaft offline.
    
4. **`ENOSPC`****-Löschtest (****`B-50c`****,** **`INV-ENOSPC-1`****):** Kleines 256-MiB-`ext4`-Loopback-Image bis `ENOSPC` füllen → `RESERVE` (64 MiB) wird freigegeben, `erase(…, Purged)` schließt erfolgreich ab, danach nimmt der Store wieder Writes an. Hardware: R1 + R0 (eMMC).
    

#### g) Risiken und Restunsicherheit

TPM-2.0-NV-Indizes besitzen herstellerabhängige Schreibzyklen-Grenzen (TCG Spec Part 1 warnt explizit vor NV-Wear-Out); häufige ungebündelte Einzel-Rotationen können Billig-TPMs verschleißen, weshalb Epochen-Batching (max. 1 NV-Write je Batch / 5 s) Pflicht ist. Physische Laborangriffe (EMFI auf eMMC-RPMB, Cold-Boot auf unverschlüsseltes DRAM) lassen sich rein softwareseitig nicht vollständig eliminieren und müssen in der Garantiegrenze benannt bleiben. Am Referenzgerät zu messen (Experiment M6): reale `TPM2_NV_Write`- bzw. `RPMB`-Latenz und FADE-WA unter Robotik-Replay.

  

#### h) Folgen für Backlog und Format

- **Betroffene Backlog-IDs:** Schließt `B-300` (P2), `B-301` (P2), `B-202` (`mlock`-Vault, P2), `B-513` (`INV-ENOSPC-1`, P1), `B-50c` (P2), `B-518` (2-Stufen-`verify-erased`, P2), `B-851` (CLI-Vereinheitlichung, P2). Neu anlegen: **`B-520`** **(P0: Feste 24-Byte-SSTable-Namen in** **`purge_lsm.rs:281`** **+ Streichung** **`pending-delete.list`****)** und **`B-521`** **(P1: FADE-Compaction + Per-SSTable-Subject/DocKey-Filter +** **`erase_batch`****)**.
    
- **Format-Bump:** Gebündelt in der `incompat_flags`-Erweiterung (Teil C: `subject_bloom`, `oldest_tombstone_seq`, `tombstone_count`); `keys/subjects.kdb` ist eine eigenständige getrennte Schlüsseldatei.
    
- **Reihenfolge:** `B-520` (Dateinamen-Bug) sofort an Tag 1 in **Welle 1**; `B-300`/`B-301`/`B-521` in **Welle 2** nach dem P1/P3-Stop-Loss-Gate.
    

---

### P3 · Skalierungsgrenzen, Kaltstart und Speicherbudget (Priorität P0/P1)

#### a) Kernaussage

Die 100.001-Dokumente-Blockade beim Öffnen wird sofort behoben, indem `reload_manifests` (`07`, `engine.rs:409`) und `load_records` auf paginierte Block-Scans (`scan_prefix_blocks`) umgestellt werden und persistierte `MetadataIndex`/`VisTable`/`RelationIndex`-`CSG2`-Artefakte künftig auch bei vorhandenem WAL-Rest geladen werden (`B-43d`, Delta-Replay). Die flache SSTable-Liste weicht einem **L0-Tiered / L1..L3-Leveled-Layout mit Fence-Pointern**, partitionierten 4-KiB-Index-/Filterblöcken im `S3FifoCacheBackend` und einem **zweiphasig dynamisch dimensionierten 512-Bit-Blocked-Bloom-Filter** (`SW-05`, verhindert den rechnerisch belegten FPR-Kollaps auf 83,19 % bei 500k Schlüsseln). Ein zentraler `MemoryGovernor` auf `BudgetLedger` erzwingt `Σ ≤ 0,88 · max_ram_mb`, flankiert von einem optionalen `mimalloc`-Binary-Feature zur Messung gegen `glibc MALLOC_ARENA_MAX=2` auf R1/R2. **Make-vs-Buy:** Der Eigenbau-LSM bleibt nur vertretbar, wenn er innerhalb eines strikten **6-Wochen-Stop-Loss-Gates** ≤ 384 MiB RSS, ≤ 1,5 s Kaltstart (100k × 384d) und `0` Crash-Fehler erreicht — andernfalls ersetzt `redb` v5.0.1 den KV-Unterbau bei vollem Erhalt von `contextra-text`, `contextra-vector` und `contextra-crypto`.

  

#### b) Belege

1. **Kaltstart-Strategien (****`mmap`** **vs.** **`O_DIRECT`****, persistierte Sekundärindizes) & Literaturstand:** `https://github.com/quickwit-oss/tantivy`, `https://fjall-rs.github.io/post/fjall-3/` und `https://oneuptime.com/blog/post/2026-09-08-choose-sqlite-duckdb-rocksdb-lmdb/view`. _Aussage:_ `Tantivy` erreicht < 10 ms Kaltstart per `mmap`-Directory, `LMDB` liest per `mmap`-B+Tree mit ~1,10 µs Durchschnittslatenz, aber `mmap` riskiert `SIGBUS`, unkontrollierte RSS und GPU-UMA-Konflikte auf Jetson; `Fjall` v3 nutzt partitionierte 4-KiB-Index-/Filterblöcke + Block-Cache für speicherschonendes Lazy Loading. _(Hinweis: Belastbare, hardware-spezifische Kaltstart-Messwerte für RocksDB,_ _`redb`__, Fjall v3, SQLite, LanceDB und DuckDB auf einem 100k × 384d-Hybrid-Korpus wurden in den Primärdokus nicht gefunden — Messung erfolgt in M1.)_ _Übertragbarkeit:_ Bestätigt `O_DIRECT` + `S3-FIFO` + persistierte `CSG2`-Indizes mit Delta-WAL-Replay statt Full-Scan beim `open()`.
    
2. **Make-vs-Buy-Primärvergleich (Stand 17. Dezember 2026):**
    

|**System / Stack**|**Lizenz**|**Stand (Dez. 2026)**|**Löschsemantik (Art. 17 / `ENOSPC`)**|**Crash-Garantien**|**Binärgröße (zusätzlich)**|**ARM64**|
|---|---|---|---|---|---|---|
|**Eigenbau-LSM (gehärtet, P1–P3)**|Eigen (AGPLv3 + OEM)|Aktiv (HEAD)|`MAX_FILE_BYTES`-Split + `RESERVE` (`INV-ENOSPC-1`), Bulk-FADE, `Subject-DEK`|Atomares `MFW5` + Manifest V3 + `CrashVfs`|0 MB (im Kern)|Tier 1 (Linux)|
|**SQLite 3.55.0 + FTS5 +** **`sqlite-vec`** **v0.1.7**|Public Domain + MIT/Apache-2.0|SQLite 07.12.2026; `sqlite-vec` DiskANN Alpha 7 Mo. überfällig|`secure_delete` + `VACUUM` (2× Platz bricht `INV-ENOSPC-1`); FTS5-Overflow erst in 3.54.0 gefixt; `sqlite-vec` löscht erst pro ~1024-Vektor-Chunk|WAL-Prüfsummenkette (verwirft Folgeframes still bei Fehler)|~1–2 MB (C-Amalgamation)|Voll|
|**`redb`** **v5.0.1**|MIT OR Apache-2.0|Aktiv (Nov. 2026, `no_std`, `StorageBackend`)|CoW-B+Tree; physische Freigabe per `compact()`, kein natives `O_DIRECT`|ACID-CoW + Seitenprüfsummen; keine publizierten Jepsen-Beweise|~1–2 MB (reines Rust)|Voll|
|**`Fjall`** **v3.1.13 (****`lsm-tree`** **v3.1.10)**|MIT OR Apache-2.0|Aktiv (Sept./Okt. 2026, `#![forbid(unsafe_code)]`)|Tombstones, `drop_range`, Compaction-Filter, Blob-GC; keine `ENOSPC`-Reserve|WAL + 128-Bit-`XXH3`-Blockprüfsummen; kein `CrashVfs`-Port|~1,5 MB (reines Rust)|Voll|
|**`rocksdb`** **Crate v0.25.0**|Apache-2.0|Gewartet (MSRV 1.88, ~Aug. 2026)|`CompactOnDeletionCollector`, `DeleteFilesInRange`|Sehr reif (`kPointInTimeRecovery`, Manifest-Checksums)|~8,5 MB + ~90 s C++-Build (**bricht** **`INV-UNSAFE-1`**)|Ja (C++-Cross-Build)|
|**`LanceDB`** **v0.42.1 (****`lance`** **v15.0)**|Apache-2.0|Hochaktiv (Dez. 2026)|Versionierte Fragmente; Cleanup/Compaction verzögert|Atomare Manifest-Versionen|**~50–60 MB** **`cdylib`** (Arrow/DataFusion/`tokio` — **bricht** **`Micro`****/Ring 0**)|Ja|
|**`Tantivy`** **v0.27.0 +** **`USearch`** **v2.26.6**|MIT + Apache-2.0|Aktiv (Okt.–Dez. 2026)|Soft-Delete bis Segment-Merge / Mark-Delete|**Kein atomarer Single-WAL über beide Engines** (`INV-COMMIT-1` gebrochen); `tantivy` nutzt `mmap`|~5–8 MB (USearch C++ FFI)|Ja|

3. **Filter-Dimensionierung (****`SW-05`****) — Blocked Bloom vs. Binary Fuse (Graf & Lemire, ACM JEA 2022) vs. Ribbon (Dillinger & Walzer, SEA 2021 / RocksDB):** `https://www.researchgate.net/publication/366724463_Binary_Fuse_Filters_Fast_and_Smaller_Than_Xor_Filters`, `https://rocksdb.org/blog/2021/12/29/ribbon-filter.html` und `https://crates.io/crates/xorf/versions`. _Aussage:_ Unsere Nachrechnung bestätigt, dass `BloomFilter::new(100_000, 0.01)` (`958.506` Bit = `117,0 KiB`, `k = 7`) bei 500k Schlüsseln auf **83,19 % FPR** und bei 1M Schlüsseln auf **99,53 % FPR** kollabiert. Dynamischer 512-Bit-Blocked-Bloom benötigt ~~10,5 bpk (1 Cache-Line/Lookup, ~32 ns/Key Bauzeit,~~ ~~`128,2 KiB`~~ ~~bei 100k /~~ ~~`1,28 MiB`~~ ~~bei 1M);~~ ~~`BinaryFuse8`~~ ~~(~~~~`xorf`~~ ~~v0.13.0, MIT, ~9,04 bpk bei 0,39 % FPR, braucht~~ ~~`default-features = false`~~ ~~gegen OS-RNG und deduplizierte~~ ~~`u64`~~~~-Keys); RocksDB-Ribbon spart ~30 % Platz (~~7,0 bpk), kostet aber ~230 bpk Bau-RAM und 3–4× Bau-CPU. _Übertragbarkeit:_ Ein eigener 512-Bit-Blocked-Bloom in `sstable/bloom.rs` löst `SW-05` deterministisch mit 0 neuen Abhängigkeiten.
    
4. **LSM-Topologie (Leveled vs. Tiered & Fence-Pointer) — RocksDB Wiki & Alibaba/ScyllaDB-Analyse:** `https://github.com/meta/rocksdb/wiki/Compaction`. _Aussage:_ Reines Size-Tiered-LSM (`T = 4`) treibt die temporäre Platzverstärkung stark hoch (Scylla-Messung: 9,3 GB Spitze für 1,2 GB Daten) und erhöht Lese-Fanout; **L0-Tiered + L1+-Leveled** begrenzt Space-Amp auf ~10 % und Point-Lookups auf höchstens eine SSTable je Level ab L1 (binäre Suche auf kompakten Fence-Pointern). _Übertragbarkeit:_ Entscheidend für 10 bis 1.000.000 Schlüssel auf 512 MiB RAM und `INV-ENOSPC-1`.
    
5. **Allokator-Evidenz (****`mimalloc`** **vs.** **`glibc MALLOC_ARENA_MAX`****):** Leijen et al., MSR-TR-2019-18, Microsoft Research Blog (13.05.2026) & `mimalloc` v3.7.2 / v2.5.5 (30.11.2026, MIT; Rust-Crate `0.1.52`) sowie Gegenbelege. _Aussage:_ Standard-`glibc` neigt unter Multi-Threading zu 2–3× RSS-Fragmentierung (RocksDB/Besu; `MALLOC_ARENA_MAX=2` senkt RSS deutlich). `mimalloc` reduziert Fragmentierung durch 64-KiB-Seiten-Sharding, zeigt aber Gegenbelege: +30 % RSS in einer Tackler-Rust-Messung (Okt. 2026), Latenzanstieg bei Allokationen > 64 KiB und mögliche p99-Page-Fault-Spitzen bei aggressivem Purging. _(Unabhängige ARM64-Jetson-Orin-Tail-Latenz-Benchmarks wurden nicht gefunden.)_ _Übertragbarkeit:_ `mimalloc` nur als opt-in Binary-Feature bereitstellen und in Experiment M2 gegen `glibc MALLOC_ARENA_MAX=2` auf R1/R2 messen.
    

#### c) Optionenmatrix

|**Option**|**Korrektheit / Anforderungen**|**Aufwand**|**Risiko**|**RAM / Kaltstart (100k × 384d)**|**Formatbruch**|
|---|---|---|---|---|---|
|**O0 · Nichts tun**|**Bricht ab 100.001 Docs** (`LimitExceeded`); FPR 83,2 % bei 500k; 1.064 MiB RSS|0 PW|**Kritisch**|1.064 MiB / O(N)-Scan|Nein|
|**O1 · Eigenbau-LSM härten (Leveled L1+, Blocked-Bloom, Delta-CSG2,** **`MemoryGovernor`****) + 6-Wochen-Stop-Loss-Gate (Empfohlen)**|**Vollständig** (100 % Determinismus, `CrashVfs`, `INV-ENOSPC-1`, `O_DIRECT`, Single-WAL)|~5–6 PW|Mittel (muss Stop-Loss-Gate bestehen)|Ziel **≤ 250–384 MiB** / **≤ 1,5 s**|**Soft-Bump** (`incompat_flags`)|
|**O2 · Buy-Hybrid:** **`redb`** **v5.0.1 (KV) + eigene** **`contextra-text`****/****`vector`****/****`crypto`** **(Stop-Loss-Fallback)**|**Hoch** (ACID-CoW, `StorageBackend` für `CrashVfs`), bricht jedoch bestehenden `MFW5`/`CSG2`-Vertrag und bietet kein `O_DIRECT`|~4–5 PW|Niedrig-Mittel (höhere eMMC-WA bei Random-Updates)|~200–300 MiB / **< 0,5 s**|**Voll-Wechsel** (erfordert explizite Freigabe gegen Schreibpfad-Vorgabe)|
|**O3 · Buy-Komplett: SQLite 3.55 + FTS5 +** **`sqlite-vec`** **v0.1.7**|**Verletzt harte Vorgaben** (`VACUUM` bricht `INV-ENOSPC-1`, `sqlite-vec` Alpha, FTS5-CVEs, schwache Prefix-Scans)|~4 PW|Hoch (unreife Vektor-Ext., kein `O_DIRECT`)|~180–280 MiB / < 0,3 s|**Voll-Wechsel**|
|**O4 · Buy-Komplett:** **`tantivy`** **0.27 +** **`usearch`** **2.26 +** **`fjall`** **3.1**|**Verletzt** **`INV-COMMIT-1`** **&** **`use_mmap=false`** (3 Speicher ohne atomaren Single-WAL; `tantivy` `mmap`; `usearch` C++)|~6–8 PW|Hoch (2PC-/Split-Brain-Rückkehr)|~250–400 MiB / < 0,5 s|**Voll-Wechsel**|

#### d) Empfehlung mit Begründung und Verwerfungsgründen

**Empfehlung: Option O1 mit verbindlichem 6-Wochen-Stop-Loss-Gate auf Option O2 (****`redb`** **v5.0.1).**

  

Ein Eigenbau-LSM ist gegenüber etablierten Embedded-Datenbanken ausschließlich durch das gleichzeitige Zusammentreffen von vier Kernanforderungen begründbar: (1) deterministische In-Process-Crash-Simulation via `CrashVfs`, (2) garantierte `ENOSPC`-Löschbarkeit durch `MAX_FILE_BYTES`-Split + `RESERVE`, (3) nativer `O_DIRECT` + `S3-FIFO`-Lesepfad ohne Jetson-UMA-Doppelpufferung und (4) ein einziger atomarer `MFW5`-Commit über KV, Text, Vektor und Relationen (`INV-COMMIT-1`). Verfehlt der gehärtete Eigenbau nach sechs Wochen jedoch die harten Zielwerte (≤ 384 MiB RSS, ≤ 1,5 s Kaltstart, `0` LazyFS-Crash-Fehler), beendet das Stop-Loss-Gate die Eigenentwicklung zugunsten von `redb` v5.0.1 (`StorageBackend`-Adapter für `CrashVfs`, MIT/Apache-2.0 — als bewusst freigegebener Architekturwechsel).

  

In Option O1 greifen fünf gezielte Umbauten ineinander: Erstens wechseln `reload_manifests` (`07`, `engine.rs:409`) und `load_records` auf paginierte Block-Scans (`LsmStorage::scan_prefix_blocks`, `06`, `lsm/ops/read.rs`, Seite = 4.096 Keys), sodass `MAX_SCAN_MERGE_ACCUMULATOR = 100_000` (`02`) den Store-Start nie mehr blockiert. Zweitens werden `MetadataIndex`, `VisTable`, `RelationIndex` und `DocumentManifest`-Tabellen in `CSG2`/`CSB1` mitpersistiert, und `open()` nutzt `load_frozen_views` künftig auch dann, wenn `artifacts_seq < applied_seq` (`B-43d`), indem nur noch die Delta-WAL-Frames `(artifacts_seq, applied_seq]` nachgespielt werden. Drittens ersetzt `LsmLevels` (L0-Tiered bis 4 Dateien + L1..L3 streng disjunkte Leveled-Fence-Pointer mit `MAX_FILE_BYTES = 4 / 16 / 64 MiB` und `T = 4` in `Micro`/`Edge`) die flache SSTable-Liste, während 4-KiB-Index- und Filterblöcke on-demand über `S3FifoCacheBackend` gepaged werden. Viertens sammelt `SstableBuilder::add` (`06`, `sstable/builder.rs:309`) nur noch `Xxh3`-64-Bit-Hashes (`8 B/Key`) und konstruiert in `finish()` einen deterministischen **512-Bit-Cache-Line-Blocked-Bloom** exakt auf `actual_keys` (`10,5 bpk` ≈ 1 % FPR, 0 neue Crates). Fünftens erweitert ein zentraler `MemoryGovernor` auf `BudgetLedger` (`05`, `budget.rs`) die Kontierung auf alle sechs Teilsysteme (`Σ ≤ 0,88 · max_ram_mb`) mit aktiver Cache-Verkleinerung (`S3FifoCacheBackend::shrink_to`) ab 80 % Auslastung; `mimalloc` (`0.1.52`, MIT) wird nur als optionales Binary-Feature in Ring 4 für den Vergleichstest M2 gegen `glibc MALLOC_ARENA_MAX=2` aufgenommen.

  

**Verwerfungsgründe:** **O0** bricht ab 100.001 Dokumenten und sprengt das RAM-Budget. **O3** (`SQLite` + `sqlite-vec`) scheitert an `INV-ENOSPC-1`, fehlendem `O_DIRECT`, FTS5-Sicherheitslücken und Alpha-Reife von `sqlite-vec`. **O4** reißt die Single-WAL-Atomarität auf und führt `mmap` wieder ein.

  

#### e) Umsetzungsskizze für Rust

Betroffene Dateien: **05** (`contextra-store/src/budget.rs`), **06** (`sstable/{builder.rs, bloom.rs}`, `lsm/{mod.rs, recovery.rs}`), **07** (`contextra-engine/src/engine.rs`).

  

```rust
// Datei 06: crates/contextra-store/src/sstable/builder.rs (löst SW-05, 0 neue Crates, kein [])
pub(crate) struct BlockedBloomBuilder {
    key_hashes: Vec<u64>, // 8 B je eindeutigem Key, deterministisches Xxh3_64
}
impl BlockedBloomBuilder {
    pub(crate) fn add_hash(&mut self, h: u64) { self.key_hashes.push(h); }
    pub(crate) fn finish(self, bits_per_key: usize) -> crate::sstable::bloom::BlockedBloom {
        let n = self.key_hashes.len().max(1);
        let num_blocks = n.saturating_mul(bits_per_key).div_ceil(512).max(1);
        let mut words = vec![0u64; num_blocks.saturating_mul(8)]; // 512 Bit = 8 x u64
        for h in self.key_hashes {
            let block = crate::util::hash_index(h, num_blocks);
            let base = block.saturating_mul(8);
            let mut x = h;
            for _ in 0..7 { // k = 7 Bits innerhalb einer 64-Byte-Cache-Line
                x = x.wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(27);
                let bit = crate::util::hash_index(x, 512);
                if let Some(w) = words.get_mut(base.saturating_add(bit >> 6)) {
                    *w |= 1u64 << (bit & 63);
                }
            }
        }
        crate::sstable::bloom::BlockedBloom::from_words(num_blocks, words)
    }
}

// Datei 06: Leveled Fence-Index ersetzt flache Vec<Arc<SstableReader>>
pub(crate) struct FenceEntry {
    pub(crate) first_key: bytes::Bytes,
    pub(crate) last_key: bytes::Bytes,
    pub(crate) reader: std::sync::Arc<crate::sstable::SstableReader>,
}
pub(crate) struct LsmLevels {
    pub(crate) l0: Vec<std::sync::Arc<crate::sstable::SstableReader>>, // überlappend (max 4)
    pub(crate) levels: [Vec<FenceEntry>; 3], // L1..L3 streng disjunkt, binär durchsuchbar
}
// Datei 07 (engine.rs::reload_manifests): LsmStorage::scan_prefix_blocks(prefix, |page| ...)
// statt scan_prefix() -> öffnet > 100.000 Dokumente ohne LimitExceeded!
```

#### f) Abnahmetests

1. **Skalierungs-Gate (100.001+ Dokumente):** Collection mit **150.000 Dokumenten** füllen, schließen, neu öffnen, 100 Punkt-Reads + 50 Suchanfragen auf R1: **0** **`LimitExceeded`****-Fehler**, Kaltstart ≤ 1,5 s (bei 100k × 384d mit warmem `CSG2`-Checkpoint + 1.000 Delta-WAL-Frames).
    
2. **Bloom-FPR-Gate (****`SW-05`****):** SSTables mit 10k, 100k und 500k Schlüsseln bauen und gegen 100.000 fehlende Schlüssel testen: gemessene FPR in **allen drei Größen ≤ 1,5 %** (Ziel 1,0 %; aktuell bei 500k: 83,19 %), Filtergröße bei 10k Schlüsseln ≤ 15 KiB.
    
3. **RAM-Budget- & 6-Wochen-Stop-Loss-Gate (R1 & R2):** 100.000 Chunks × 384d einfügen + 30 min gemischte Lese-/Schreib-/Erase-Last im Profil `Edge` (`max_ram_mb = 512`): Peak-RSS (`VmHWM` + `cgroup memory.current`) streng **≤ 384 MiB** (Ziel) bzw. **≤ 450 MiB** (0,88 × 512 MiB hart), Kaltstart **≤ 1,5 s**. Bei Verfehlung verbindlicher Schwenk auf `redb` v5.0.1.
    

#### g) Risiken und Restunsicherheit

Ob `mimalloc` v3 gegenüber `glibc` (`MALLOC_ARENA_MAX=2`) auf ARM64 (Jetson Orin R2) und Zen+ (R1) unter Contextras Allokationsmuster aus 4-KiB-Blockcache-Seiten und variablen Postings sowohl geringeren RSS als auch niedrigere p99-Latenz erzielt, ist angesichts widersprüchlicher Literaturbefunde nur durch Messung auf R1/R2 zu klären (Experiment M2). Ebenso muss die Kaltstartzeit mit 100k `RelationIndex`-Einträgen auf R0 (eMMC) gemessen werden.

  

#### h) Folgen für Backlog und Format

- **Betroffene Backlog-IDs:** Schließt `B-43d` (Delta-WAL auf `CSG2`, P2), `B-43e` (P2), `B-501` (`O_DIRECT` + S3-FIFO, P1), `B-512` (`TxBuffer`/SSI entfernen, P1), `B-516` (`MemoryGovernor` + Streaming-Compaction, P2), `B-517` (`CSG2`-Metadaten/VisTable, P2), `B-201` (`O_DIRECT`/`posix_fadvise`/`statfs`, P1), `B-150` (P2). Neu anlegen: **`B-522`** **(P0:** **`reload_manifests`** **auf** **`scan_prefix_blocks`** **umstellen)**, **`B-523`** **(P1: 512-Bit-Blocked-Bloom in** **`sstable/builder.rs`****,** **`SW-05`****)**, **`B-524`** **(P1:** **`LsmLevels`** **L0-Tiered / L1+-Leveled + Fence-Pointer)** und **`B-525`** **(P1: 6-Wochen-Stop-Loss-Benchmark-Gate)**.
    
- **Format-Bump:** Gebündelt im `incompat_flags`-Bump (Teil C): SSTable V6 ergänzt `filter_kind = BlockedBloom512`, Manifest V3 speichert `level: u8`; Altdateien bleiben lesbar.
    
- **Reihenfolge:** `B-522`, `B-512`, `B-523` in **Welle 1**; `B-524`, `B-43d`, `B-516` und Stop-Loss-Gate `B-525` am Abschluss von **Welle 1**.
    

---

### P4 · Vektorindex-Lebenszyklus: Persistenz, Tail, Mehrfachhaltung, gefilterte Suche mit Löschen (Priorität P1)

#### a) Kernaussage

Der HNSW-Verlust beim Neustart (`hnsw_snapshot: None`) und der unbegrenzte lineare Tail (`max(8192, covered/2)`) werden durch eine **zweistufige Graph-Architektur (persistierter unveränderlicher Base-HNSW in** **`CSG2`****/V4 + höchstens ein kleiner Delta-HNSW + hart gekappter Flat-Tail ≤ 4.096 Slots)** behoben. Die dreifache Vektorhaltung entfällt zugunsten einer **einzigen RAM-residenten** **`Sq8VectorStore`****-Tabelle** (38,1 MiB für 100k × 384d); `HnswIndex` hält nur noch `ChunkSlot(u32)`-Topologie (13,7 MiB), während `f32`-Rohvektoren ausschließlich auf Platte in `CSG2` liegen und auf NVMe für Top-`3·k` nachbewertet werden (auf eMMC/L1 deaktiviert). Für gefilterte Suche ersetzt ein **byte-skalierter SQ8-Exact-Crossover (****`2 MiB`** **≈** **`5.000 · 384/d`** **Slots) + NaviX** **`adaptive-local`** auf Standard-`M=16`-HNSW das bisherige ACORN-γ ohne RAM-Aufschlag, während physisches Löschen SQ8-Codes zeroized, **MN-RU-Kantenreparatur** ausführt und ab 15 % Tombstones (in `Regulated` beim nächsten Flush) sauber neu baut. Für ARM64-SIMD (`B-250`) belegen die offiziellen Rust-Quellen, dass `vdotq_u32` erst in **Rust 1.98.0** stabilisiert wurde — unter dem gepinnten **Rust 1.89.0** ist **`vmull_u8`** **+** **`vpadalq_u16`** die einzige stabile, deterministische und bit-identische Lösung.

  

#### b) Belege

1. **Persistenz & Inkrement (Lucene-HNSW, Elastic 2025, Vespa, Qdrant, FreshDiskANN, SPFresh, LM-DiskANN, hnswlib/USearch):** `https://www.elastic.co/search-labs/blog/hnsw-graphs-speed-up-merging`, `https://docs.vespa.ai/en/querying/approximate-nn-hnsw.html`, `https://arxiv.org/html/2410.14452v1`, `https://arxiv.org/html/2505.17152v1` und `https://cse.unl.edu/~yu/homepage/publications/paper/2023.LM-DiskANN-Low%20Memory%20Footprint%20in%20Disk-Native%20Dynamic%20Graph-Based%20ANN%20Indexing.pdf`. _Aussage:_ Lucene persistiert HNSW pro unveränderlichem Segment, hält kleine Segmente flach und beschleunigt Force-Merges per Join-Set um 1,72×; Vespa pflegt einen mutablen In-Memory-Graphen mit Disk-Rescoring; Qdrant kombiniert quantisierte RAM-Segmente mit Disk-Originalen; FreshDiskANN degradiert unter Churn (8,0 → 12,0 ms), SPFresh (SOSP '23) tauscht grobes Clustering gegen niedrigeren Recall, LM-DiskANN (2023) optimiert auf Milliarden-SSD-Graphen, und `hnswlib`/`USearch` serialisieren zwar kompakt (`index.bin`), belassen aber bei Mark-Delete gelöschte Vektoren auf Platte. _Übertragbarkeit:_ Ein persistierter Base-HNSW + kleiner Delta-HNSW + harter 4.096-Flat-Tail hält die Tail-Länge ohne Lock-Komplexität und ohne Milliarden-Disk-Overhead eng beschränkt.
    
2. **Löschen in HNSW — Xiao et al. (MN-RU,** **`arXiv:2407.07871`****, 2024), PRO-HNSW (ICDE 2026) & Ghost Vectors (****`arXiv:2606.18497`****, Juni 2026):** `https://arxiv.org/abs/2407.07871`, `https://www.computer.org/csdl/proceedings-article/icde/2026/836500a405/2iThk8ndV6w` und `https://arxiv.org/pdf/2606.18497`. _Aussage:_ Naives Mark-Delete erzeugt unerreichbare Knoten und laut Ghost Vectors einen **4,3-%-Latenz-Seitenkanal** sowie 93 % erhaltene Textrekonstruktion selbst aus SQ8-Codes; MN-RU (Mutual Neighbor Replaced Update) repariert Kanten 2–4× schneller als volles 1-Hop-Rewiring, bedarf aber laut PRO-HNSW (ICDE '26) periodischer Rebuilds gegen kumulativen Zerfall. _Übertragbarkeit:_ Da Kanten zudem Nachbarschaftsbeziehungen gelöschter Personen widerspiegeln, erfordert Art. 17 sofortiges SQ8-Zeroizing + MN-RU-Kantenentfernung + Snapshot-Invalidierung (`D-98`) + sauberen Neuaufbau (ab 15 % Tombstones, in `Regulated` beim nächsten Flush).
    
3. **Gefilterte ANN — Patel et al. (ACORN, SIGMOD '24), Sehgal et al. (NaviX, PVLDB '25), RACORN (Naver), Filtered-DiskANN (WWW '23) & Qdrant Benchmark (Aug. 2026):** `https://qdrant.tech/articles/filtered-vector-search-acorn/`, `https://www.vldb.org/pvldb/vol18/p4438-sehgal.pdf`, `https://github.com/naver/racorn` und `https://harsha-simhadri.org/pubs/Filtered-DiskANN23.pdf`. _Aussage:_ Auf 1M Vektoren (`ef = 64`) bricht Plain-HNSW bei 1 % Selektivität auf **0,1 % Recall@10** ein, und alleiniges ACORN-1 fällt bei 1 % auf **67,7 %** bzw. bei 0,012 % (AND-Filter) auf **0,6 %**, während ACORN-γ 8,8×–33,1× Bauzeit kostet; erst Qdrants **Query-Planner mit Exact-Scan-Crossover** (`10.000 KiB` `f32`) plus ACORN hält **99,9 %–100 % Recall@10** (1,3–13,9 ms). NaviX `adaptive-local` wählt pro Kandidat anhand lokaler Selektivität und ist bis zu 1,7× schneller als globales Umschalten (40,67 vs. 69,13 ms bei 5 % antikorreliert) und ~9× schneller als Weaviates feste 40-%-Schwelle; Filtered-DiskANN scheitert an beliebigen Laufzeit-Bitmaps. _Übertragbarkeit:_ Bestätigt `5.000 · (384/d)` (konstant ~2 MiB SQ8-Scan, analytisch ~0,20 ms R1 / ~0,33 ms R2 / ~1,33 ms R0) plus NaviX `adaptive-local` auf Standard-`M=16`-HNSW.
    
4. **SQ8 + Disk-****`f32`****-Rescoring & NVMe/eMMC-****`O_DIRECT`****-p99:** `https://qdrant.tech/quantization/`, `https://towardsdatascience.com/649627-2/` und NVMe-Latenzmessungen. _Aussage:_ SQ8 spart 4× RAM (384d ohne Rescore: -1,46 % Recall) und erreicht mit **3× Oversampling +** **`f32`****-Rescore 0,985–0,995 Recall@10** (1,49 ms bei k=100 vs. 2,25 ms unquantisiert). Lokale NVMe-4-KiB-Random-Reads liegen bei 20–70 µs Median / 0,06–0,75 ms p99 unter Last (übertragen auf R1/R2-Consumer-NVMe: ~0,5–2 ms für 30 gebatchte Reads); für eMMC 5.1 liegen typische Random-Read-Latenzen bei 1–2 ms Median und bis 10 ms p99 (abgeleitet aus Embedded-Referenzen; reale R0-Messung ausstehend). _Übertragbarkeit:_ NVMe erlaubt Top-`3·k`-Rescoring, eMMC/L1 erzwingt reines SQ8-Scoring.
    
5. **ARM64** **`vdotq_u32`** **in Rust 1.89.0 vs.** **`vmull_u8`** **+** **`vpadalq_u16`****:** Rust 1.89.0 Release Notes (07.08.2025, `https://blog.rust-lang.org/2025/08/07/Rust-1.89.0/`), Tracking-Issue `#117224` (`https://github.com/rust-lang/rust/issues/117224`) und Rustdoc `core::arch::aarch64::vdotq_u32` (Stand 25.11.2026, `https://doc.rust-lang.org/core/arch/aarch64/fn.vdotq_u32.html`). _Aussage:_ `stdarch_neon_dotprod` (`vdotq_u32`) wurde erst am **3. Juni 2026** (`stdarch#2120`) geschlossen und in **Rust 1.98.0** (20.08.2026) stabilisiert — unter dem gepinnten **Rust 1.89.0** ist es **nicht stabil verfügbar**. Dagegen sind `vmull_u8` und `vpadalq_u16` Teil des stabilen `neon`-Basisfeatures und durch exakte `u32`-Ganzzahl-Arithmetik bis `d = 66.051` **bit-identisch** zur Skalar-Referenz. _Übertragbarkeit:_ Sofort einsetzbare Lösung für `B-250` ohne Toolchain-Bruch.
    

#### c) Optionenmatrix

|**Option**|**Korrektheit**|**Aufwand**|**Risiko**|**RAM / Latenz (100k × 384d)**|**Formatbruch**|
|---|---|---|---|---|---|
|**O0 · Nichts tun** (`hnsw_snapshot: None`, 3× RAM, ACORN-γ)|**Ungenügend** (Tail bis 500k bei 1M; kein ARM64-`u8`-SIMD; ACORN-1-Einbruch bei < 1 %)|0 PW|Hoch (OOM auf Edge, Sekunden-Latenz nach Neustart)|> 300 MiB Vektor-RAM / Neustart-Tail 100 % linear|Nein|
|**O1 · Persistierter Base-HNSW + Delta-HNSW + 4.096-Tail + alleiniges SQ8-RAM + NaviX** **`adaptive-local`** **+ MN-RU + NEON** **`vmull_u8`****/****`vpadalq_u16`** **(Empfohlen)**|**Hoch** (0 Ghost-Pointer, 100 % Recall ≤ K*, bit-identisches ARM64-SIMD in Rust 1.89)|~5 PW|Niedrig-Mittel (Delta-Merge sauber testen)|**51,9 MiB** (SQ8 38,1 + HNSW 13,7 MiB); < 1,5 ms L1/L2 NVMe|**Additiv** (`hnsw_snapshots` im Manifest bereits vorgesehen)|
|**O2 · Voll-inkrementeller mutabler Einzel-HNSW (Vespa-Stil) ohne Segmente**|**Mittel-Hoch** (komplexe nebenläufige Locks/RCU im HNSW-Schreibpfad)|~7–8 PW|Hoch (Lock-Komplexität in `contextra-vector`)|~55 MiB / gute Query-Latenz, teure Persistierung|**Additiv** (V4-Snapshot)|
|**O3 · Externe Bindung** **`usearch`** **v2.26.6 (C++ FFI)**|**Verletzt** **`INV-UNSAFE-1`** (C++-Code außerhalb Unsafe-Inseln, kein deterministisches `Rng`)|~3 PW|Hoch (C++-Supply-Chain, fehlende Art.-17-Kantenkontrolle)|~55 MiB / sehr schnell|**Formatwechsel**|

#### d) Empfehlung mit Begründung und Verwerfungsgründen

**Empfehlung: Option O1.**

  

Zuerst werden die bereits angelegten Schnittstellen `FusedFlushArtifacts::hnsw_snapshots` (`06`) und `HnswHeader::v4` / `MmapIndex::open_paged` (`03`) in `views.rs:626` (`07`) tatsächlich befüllt, sodass der Base-HNSW den Neustart überlebt. Neue Einfügungen landen in einem hart auf `MAX_EXACT_TAIL = 4_096` Slots begrenzten Flat-Tail (~1,6 MiB SQ8, < 0,2 ms Scan); ab 4.096 Slots baut der Hintergrund-`ComputePool` einen kleinen Delta-HNSW (< 200 ms), und ab `delta_slots >= 32_768` oder `tombstone_ratio >= 0,15` verschmilzt ein Hintergrund-`BuildJob` Base und Delta zu einem neuen Base-HNSW V4. Dadurch durchsucht jede Abfrage selbst bei 1M Vektoren und nach Neustart höchstens `Base + 1 Delta + ≤ 4.096 Flat`.

  

Gleichzeitig streicht `B-350` die doppelte `f32`-RAM-Kopie aus `FlatIndex` (`03`, `flat.rs`) und hält in `Micro`/`Edge` ausschließlich einen zentralen `Sq8VectorStore` (38,1 MiB bei 100k × 384d) als einzige Vektor-RAM-Wahrheit, auf die `HnswIndex` per `ChunkSlot(u32)` verweist (13,7 MiB). Vollpräzisions-`f32`-Rescoring der Top-`3·k` lädt per `O_DIRECT` + S3-FIFO aus `CSG2` (`Csg2Kind::Vector`) und schaltet sich auf eMMC (`Micro`) sowie im L1-Pfad automatisch ab. Die gefilterte Suche (`B-351`) wählt unterhalb von `2 MiB` SQ8-Scanvolumen (`5.000 · 384 / dim` Slots) den exakten SQ8-Bitmap-Scan (100 % Recall) und darüber **NaviX** **`adaptive-local`** auf dem Standard-`M=16`-Graphen — ohne den 8,8–33,1× Bauaufwand von ACORN-γ. Bei `erase(…, Purged)` werden der SQ8-Slot genullt, alle Kanten per **MN-RU** lokal repariert, der alte `hnsw_snapshot` invalidiert und ab 15 % Tombstones (in `Regulated` beim nächsten Flush) ein vollständig sauberer Graph neu aufgebaut. Für ARM64-SIMD (`B-250`, `03`, `kernels/neon.rs`) werden `dot_product_u8_neon`, `euclidean_distance_sq_u8_neon` und `cosine_similarity_parts_u8_neon` sofort auf stabilem `vmull_u8` + `vpadalq_u16` umgesetzt; `vdotq_u32` bleibt einem künftigen MSRV-Sprung auf **Rust ≥ 1.98.1** (1.98.0 hatte einen Vtable-Miscompile-Bug) vorbehalten.

  

**Verwerfungsgründe:** **O0** sprengt Edge-RAM und Neustart-Latenz. **O2** erhöht die Synchronisationskomplexität erheblich. **O3** bricht `INV-UNSAFE-1` und Determinismus.

  

#### e) Umsetzungsskizze für Rust

Betroffene Dateien: **03** (`contextra-simd/src/kernels/neon.rs`, `contextra-vector/src/{index.rs, acorn/, hnsw/}`), **07** (`contextra-engine/src/apply/views.rs:626`).

  

```rust
// Datei 03: crates/contextra-simd/src/kernels/neon.rs (Ring 0, Unsafe-Insel 2, Rust 1.89 stabil)
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
pub(crate) unsafe fn dot_product_u8_neon(a: &[u8], b: &[u8]) -> u32 {
    use core::arch::aarch64::*;
    let len = a.len().min(b.len());
    // SAFETY: Caller garantiert aarch64+neon; i + 16 <= len <= a.len(), b.len() in Schleife.
    unsafe {
        let mut acc = vdupq_n_u32(0);
        let mut i = 0usize;
        while i.saturating_add(16) <= len {
            let (va, vb) = (vld1q_u8(a.as_ptr().add(i)), vld1q_u8(b.as_ptr().add(i)));
            let prod_lo = vmull_u8(vget_low_u8(va), vget_low_u8(vb));
            let prod_hi = vmull_u8(vget_high_u8(va), vget_high_u8(vb));
            acc = vpadalq_u16(acc, prod_lo);
            acc = vpadalq_u16(acc, prod_hi);
            i = i.saturating_add(16);
        }
        let mut sum = vaddvq_u32(acc);
        while i < len {
            if let (Some(&x), Some(&y)) = (a.get(i), b.get(i)) {
                sum = sum.wrapping_add(u32::from(x).wrapping_mul(u32::from(y)));
            }
            i = i.saturating_add(1);
        }
        sum
    }
}

// Datei 03: crates/contextra-vector/src/index.rs — Byte-skalierter Crossover (Zero-Panic)
pub const MAX_EXACT_TAIL_SLOTS: usize = 4_096;
pub const EXACT_SQ8_SCAN_MAX_BYTES: usize = 2 * 1024 * 1024; // ~5.000 Slots bei 384d
pub fn exact_sq8_crossover(dim: usize) -> usize {
    let bytes_per_vec = dim.saturating_add(16).max(16);
    match EXACT_SQ8_SCAN_MAX_BYTES.checked_div(bytes_per_vec) { Some(n) => n, None => 5_000 }
}
```

#### f) Abnahmetests

1. **ARM64-Bit-Identität & Speedup (****`B-250`****, R2 Jetson Orin NX,** **`rustc 1.89.0`****):** 100.000 zufällige `u8`-Paare über `d ∈ {1, 15, 16, 128, 384, 385, 768, 1536}`: **exakt 0 Bit Abweichung** zu `dot_product_u8_scalar` / `euclidean_distance_sq_u8_scalar` / `cosine_similarity_parts_u8_scalar`; Durchsatz ≥ 4× schneller als Skalar.
    
2. **Neustart-Persistenz & Tail-Kappe:** 100.000 Vektoren (384d) einfügen → Flush → Neustart → 1.000 weitere Vektoren einfügen → `stats().tail_len <= 4_096`, Kaltstart-HNSW-Rebuild = `0 ms` (geladen aus `hnsw_snapshot`), p95-Suchlatenz auf R1/R2 ≤ 5 ms.
    
3. **Gefilterte Suche (Selektivitäts-Sweep, R1 & R2):** 100k × 384d reale `bge-m3`-Vektoren, 500 Queries je Selektivität `{0,1 %, 0,5 %, 1 %, 5 %, 10 %, 50 %}` (unkorreliert & antikorreliert): **Recall@10 ≥ 0,95** über alle Punkte (**1,00** unterhalb Crossover), p95 ≤ 15 ms.
    
4. **Art.-17-HNSW-Löschgate (****`INV-VEC-DEL-1`****):** 20 % zufällige + zusammenhängende Vektoren via `erase(…, Purged)` löschen → `0` Ghost-Pointer in allen Graph-Ebenen, `0` Non-Zero-Bytes in gelöschten SQ8-Slots, alter `hnsw_snapshot` entfernt, Recall@10 auf Restbestand ≥ 0,94 vor und ≥ 0,97 nach automatischem 15-%-Rebuild.
    

#### g) Risiken und Restunsicherheit

Die optimale Byte-Schwelle (`2 MiB`), der reale Speedup von `vmull_u8` + `vpadalq_u16` auf Jetson Orin NX (Cortex-A78AE) sowie die reale `O_DIRECT`-p99-Rescoring-Latenz bei paralleler Schreiblast auf R0 (eMMC) vs. R2 (NVMe) beruhen auf Modellrechnungen bzw. Server-Übertragungen und müssen über Experimente M3 und M4 (Teil C) kalibriert werden. Bei einem späteren Rust-Upgrade auf ≥ 1.98.1 kann `vdotq_u32` (4×8-Bit-MAC je Befehl) zusätzlich hinter Laufzeit-`dotprod`-Dispatch ergänzt werden.

  

#### h) Folgen für Backlog und Format

- **Betroffene Backlog-IDs:** Schließt `B-250` (P1, auf `vmull_u8` + `vpadalq_u16` für Rust 1.89 umformulieren), `B-350` (P1), `B-351` (P2). Neu anlegen: **`B-353`** **(P1: Persistenz von** **`hnsw_snapshot`** **V4 in** **`views.rs:626`** **+ Base/Delta-HNSW mit** **`MAX_EXACT_TAIL = 4.096`****)** und **`B-354`** **(P1: MN-RU-Kantenreparatur + 15-%-Rebuild + NaviX** **`adaptive-local`** **statt ACORN-γ)**.
    
- **Format-Bump:** Kein Bruch — `FusedFlushArtifacts::hnsw_snapshots` (`06`) und `HnswHeader::v4` (`03`) sind bereits angelegt; Manifest V3 ergänzt den 32-B-BLAKE3-Digest.
    
- **Reihenfolge:** `B-250` und `B-350` in **Welle 1** (senkt RAM sofort für das Stop-Loss-Gate), `B-353`/`B-354`/`B-351` in **Welle 2**.
    

---

### P5 · Nebenläufigkeit, Fristen und Abbruch (Priorität P1)

#### a) Kernaussage

Der Lese-Schreib-Konvoi auf `CollectionView::state` (`07`, `apply/views.rs`) wird behoben, indem Textanalyse (`analyze_text`) und SQ8-Quantisierung vollständig **vor** die Schreibsperre wandern und unveränderliche Such-Snapshots (`Arc<CollectionSnapshot>`) wait-free über **`arc-swap`** **v1.9.5** (`MIT OR Apache-2.0`, 0 `unsafe` in Ring 3, nur ~2–5 % RAM-Aufschlag) publiziert werden. Kooperativer Abbruch folgt Vespas zweistufigem Budgetmodell (`signal_deadline_ns` = 80 % von `deadline_ns` + `AtomicBool` im Stride 64 auf einem eigenen `ComputePool` mit getrennten `L1`/`L2`-Permits), wobei auf Nicht-RT-Linux (EEVDF) keine 2-ms-Garantie versprochen wird (1–50 ms Kernel-Jitter). Der sporadische `DocLocks`-Hang (Re-Entrancy-Deadlock durch schreiberbevorzugende `RwLock`-Stripes) wird über **dedupliziert aufsteigend sortierte Stripe-Sperren** plus **Shuttle-PCT auf 4 Stripes (≥ 2.000 Läufe)** geschlossen. WAL-`fsync` erhält **einen eigenen dedizierten OS-Thread** statt des Tokio-Blocking-Pools (`SW-07`) — ausdrücklich **ohne** **`io_uring`** wegen anhaltender CVEs und Docker-/RHEL-Seccomp-Sperren —, Backpressure nutzt `tokio::sync::Notify` statt 5-ms-Polling (`SW-13`), und `contextra-mcp/src/server.rs::run_io` wird auf nebenläufige Bearbeitung mit Einzelschreiber-Channel und `MCP 2026-07-28`-`notifications/cancelled`-Routing umgestellt.

  

#### b) Belege

1. **`arc-swap`** **v1.9.5 vs.** **`crossbeam-epoch`** **v0.9.21 vs.** **`left-right`** **v0.11.8:** `https://crates.io/crates/arc-swap/dependencies`, `https://docs.rs/crate/crossbeam-epoch/latest` und `https://crates.io/crates/left-right`. _Aussage:_ `arc-swap` v1.9.5 (aktiv gewartet 2026, `MIT OR Apache-2.0`) bietet wait-free Snapshot-Lesezugriffe ohne `unsafe` im Aufrufer; `crossbeam-epoch` v0.9.21 (05.09.2026) verlangt `unsafe`-Dereferenzierung (verstößt in `contextra-engine` gegen `INV-UNSAFE-1`); `left-right` v0.11.8 hält permanent zwei vollständige Datenkopien (+100 % RAM). _Übertragbarkeit:_ `arc-swap` über unveränderlichen Segmenten + kleinem CoW-Delta-Tail ist die einzig regel- und RAM-konforme Lösung für Ring 3.
    
2. **Vespa Graceful Degradation, Lucene** **`QueryTimeout`****, Elasticsearch** **`timeout`****, Tantivy & Linux EEVDF /** **`PREEMPT_RT`****:** `https://docs.vespa.ai/en/performance/graceful-degradation.html`, `https://lucene.apache.org/core/8_8_2/core/index.html?org/apache/lucene/index/QueryTimeout.html`, Elasticsearch-Timeout-Doku, `https://www.minzkn.com/linuxkernel/pages/eevdf.html` und `https://realtime-linux.org/getting-started-with-preempt_rt-guide/`. _Aussage:_ Vespa trennt `anntimeout` von `softtimeout` mit expliziten `degraded`-Flags, Lucene pollt `QueryTimeout::shouldExit()` kooperativ, Elasticsearch dokumentiert Shard-Timeouts ausdrücklich als „not guaranteed“, und Tantivy benötigt eigene Collector-Polls; auf Linux liegt Worst-Case-Scheduler-Jitter unter `PREEMPT_VOLUNTARY`/EEVDF bei **1–50 ms**, unter `PREEMPT_RT` (Mainline ab Linux 6.12) bei **20–100 µs** (Cortex-A53) bzw. **10–50 µs** mit `isolcpus` + IRQ-Affinität (`rtla timerlat`). _Übertragbarkeit:_ Widerlegt die pauschale 2-ms-Zusage in `B-45f` auf Standard-Linux und begründet Vespas zweistufiges Budgetmodell.
    
3. **AWS Shuttle (****`PctScheduler`****),** **`tracing-mutex`** **v0.3.3,** **`loom`****,** **`parking_lot::deadlock`** **& Writer-Preference-Deadlock:** `https://github.com/awslabs/shuttle`, `https://crates.io/crates/tracing-mutex` und `https://www.snoyman.com/blog/2024/01/best-worst-deadlock-rust/`. _Aussage:_ Schreiber-bevorzugende `RwLock`s deadlocken sofort bei verschachtelten Lesesperren auf demselben Stripe unter wartendem Schreiber; `tracing-mutex` erkennt synchrone Lock-Zyklen per Pearce-Kelly-DAG (ca. 60 % Overhead mit Backtraces → nur Test/Debug); `loom` explodiert oberhalb von ~3 Threads, während Shuttle PCT (Burckhardt et al., ASPLOS '10) für Bug-Tiefe $d \le 3$ eine Entdeckungswahrscheinlichkeit $p \ge 1 / (n \cdot k^{d-1})$ bietet. _Übertragbarkeit:_ Reduktion von `DocLocks::STRIPES` von `256` auf `4` im Shuttle-Test steigert Kollisionen um Faktor 64× und reproduziert Hangs deterministisch.
    
4. **`io_uring`** **Sicherheitslage (2025–2026) & Jetson L4T Kernel-Matrix:** `https://github.com/moby/moby/issues/54371`, `https://www.sentinelone.com/vulnerability-database/cve-2026-43174/` und `https://www.curvereality.com/docs/check-jetpack-version`. _Aussage:_ `io_uring` ist in Docker-Default-Seccomp, Android und RHEL 9/10 (`kernel.io_uring_disabled=2`) gesperrt, verzeichnet anhaltende Kernel-CVEs (2025–2026) und trifft auf Jetson Orin unter JetPack 6.2.x noch auf Linux 5.15 (erst JetPack 7.2.x / L4T 39.2 nutzt Linux 6.8). _Übertragbarkeit:_ Ein einzelner dedizierter OS-Thread mit Group-Commit (`pwrite` + `fdatasync`) schlägt `io_uring` in Portabilität, Sicherheit und Wartbarkeit ohne Durchsatznachteil auf sequenziellem WAL.
    
5. **Model Context Protocol (MCP) Spezifikation** **`2026-07-28`** **(****`stdio`****, Cancellation, Progress):** `https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/stdio`, `https://modelcontextprotocol.io/specification/2026-07-28/basic/patterns/cancellation` und `https://modelcontextprotocol.io/specification/2026-07-28/basic/patterns/progress`. _Aussage:_ Die aktuelle Revision **`2026-07-28`** (28.07.2026, zustandslos ohne `initialize`/`Mcp-Session-Id`; Dual-Era-Support für `2025-11-25` empfohlen) multiplext nebenläufige Anfragen über den geteilten `stdio`-Kanal (eine JSON-RPC-Nachricht pro Zeile), korreliert `notifications/progress` über `_meta.progressToken` und definiert `notifications/cancelled` exklusiv für `stdio` (Server SHOULD abbrechen und MUST NOT weitere Nachrichten für diese ID ausgeben). _Übertragbarkeit:_ Verbindliche Spezifikation für den Umbau von `contextra-mcp/src/server.rs::run_io`.
    

#### c) Optionenmatrix

|**Option**|**Korrektheit**|**Aufwand**|**Risiko**|**RAM / Latenz**|**Formatbruch**|
|---|---|---|---|---|---|
|**O0 · Nichts tun**|**Defekt** (Reader-Convoy, kein Abbruch, `DocLocks`-Hang-Risiko, WAL auf Blocking-Pool, serielles MCP)|0 PW|**Hoch** (L1-Fristverletzung, sporadische Hangs)|Hohe p99-Spitzen, 5-ms-Backpressure-Jitter|Nein|
|**O1 · Pre-Lock-Analyse +** **`arc-swap`****-Snapshots + dedizierter WAL-Thread +** **`Notify`** **+ sortierte** **`DocLocks`****/Shuttle + nebenläufiger MCP-****`2026-07-28`****-Dispatcher (Empfohlen)**|**Hoch** (lock-freie Leser, echter kooperativer Abbruch, deadlock-freie `DocLocks`, specconformes MCP)|~5 PW|Niedrig (`arc-swap` bewährt, kein `unsafe` in Engine)|+2–5 % Tail-RAM; 0 Konvoi; < 0,1 ms Backpressure-Wakeup|Nein|
|**O2 ·** **`left-right`** **+** **`io_uring`****-WAL**|**Verletzt RAM-Budget & Container-Portabilität** (2× Index-RAM; `io_uring` in Docker/RHEL gesperrt)|~7 PW|**Kritisch** (`EPERM` in Containern, OOM auf Edge)|+100 % RAM-Bedarf|Nein|
|**O3 · Nur** **`parking_lot::RwLock::read_recursive`** **+** **`tokio::time::timeout`**|**Schein-Fix** (behebt weder Writer-Starvation noch echte CPU-Abbruch-Leaks auf `ComputePool` noch `SW-07`/`SW-13`)|~1 PW|Hoch (CPU-Zombie-Tasks nach MCP-Timeout)|Weiterhin Konvoi & Thread-Starvation|Nein|

#### d) Empfehlung mit Begründung und Verwerfungsgründen

**Empfehlung: Option O1.**

  

In `contextra-engine/src/apply/views.rs` (`07`) werden Textanalyse (`analyze_text`) und SQ8-Quantisierung vor `state.write()` verschoben, sodass die Schreibsperre nur noch Mikrosekunden-Pointer-Mutationen schützt. Gleichzeitig publiziert `CollectionView` unveränderliche Segment-Snapshots (`Arc<CollectionSnapshot>`) über **`arc-swap`** **v1.9.5** (Ring 3, `MIT OR Apache-2.0`, 0 `unsafe` in `contextra-engine`): `run_text_signal`, `run_vector_signal` und `Flush::freeze` ziehen wait-free einen `Guard<Arc<CollectionSnapshot>>` und halten über BM25, HNSW und Flush-Kopien keinerlei Lock mehr.

  

Für kooperativen Abbruch (`B-45d..g`, `B-50b`) wird `SearchBudget` (`01`, `budget.rs`) vollständig in `FlatIndex::search_into`, `HnswIndex::search_acorn_into`, `contextra-text::search_stoppable` (`04`) und `relations/path.rs::find_paths` (`07`) durchgereicht. Alle 64 Schritte prüft der Suchpfad `budget.cancel.load(Ordering::Relaxed)` und alle 256 Schritte `clock.monotonic_nanos() >= budget.signal_deadline_ns`, ausgeführt auf einem eigenen `ComputePool` mit getrennten `L1_PERMITS`/`L2_PERMITS` abseits des Tokio-Executors (`B-704`). In `DocLocks` (`07`, `collection/doc_locks.rs`) schließt eine sortierte, deduplizierende Mehrfachsperre (`lock_many_sorted` über `BTreeSet<usize>`) sowohl Same-Stripe-Reentrancy als auch AB-BA-Deadlocks aus, verifiziert durch ein globales `LockRank`-Architektur-Gate (`B-518`/`B-950`) und 2.000 Shuttle-PCT-Läufe (`STRIPES = 4`). Für den WAL (`SW-07`) übernimmt ein einzelner dedizierter OS-Thread (`ctx-wal-io`) eine begrenzte `mpsc`-Group-Commit-Queue mit `pwrite` + einmaligem `fdatasync`, und `BudgetLedger` ersetzt das 5-ms-Backpressure-Polling (`SW-13`) durch `tokio::sync::Notify`. Schließlich spaltet `contextra-mcp/src/server.rs::run_io` (`09`) die serielle Schleife in einen Reader-Task (`stdin`), einen begrenzten Concurrent-Dispatcher (`Semaphore(32)` + `DetMap<RequestId, SearchBudget>`) und einen exklusiven **Single-Writer-Task (****`stdout`****,** **`mpsc::channel(256)`****)** mit Dual-Era-Unterstützung (`2026-07-28` + `2025-11-25`), `notifications/progress` und strikter Ausgabesperre nach `notifications/cancelled`.

  

**Verwerfungsgründe:** **O0** belässt Hangs und Konvois. **O2** bricht RAM-Budget und Container-Lauffähigkeit. **O3** lässt abgebrochene Suchen im Hintergrund weiterrechnen.

  

#### e) Umsetzungsskizze für Rust

Betroffene Dateien: **07** (`collection/doc_locks.rs`, `apply/views.rs`), **09** (`contextra-mcp/src/server.rs`).

  

```rust
// Datei 07: crates/contextra-engine/src/collection/doc_locks.rs (Zero-Panic, Deadlock-frei)
impl DocLocks {
    /// Sperrt beliebig viele Dokumente kollisions- und deadlockfrei in Stripe-Ordnung 0..N.
    pub(crate) async fn lock_many_sorted(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        docs: &[DocKey],
        exclusive: bool,
    ) -> DocLockSet {
        let mut idxs: std::collections::BTreeSet<usize> = std::collections::BTreeSet::new();
        for doc in docs {
            idxs.insert(self.stripe_index(tenant, col, doc));
        }
        let mut guards = Vec::with_capacity(idxs.len());
        for idx in idxs {
            if let Some(lock) = self.stripes.get(idx) {
                guards.push(if exclusive {
                    StripeGuard::Exclusive(std::sync::Arc::clone(lock).write_owned().await)
                } else {
                    StripeGuard::Shared(std::sync::Arc::clone(lock).read_owned().await)
                });
            }
        }
        DocLockSet { guards }
    }
}

// Datei 09: crates/contextra-mcp/src/server.rs (MCP 2026-07-28 nebenläufig + Einzelschreiber)
// Reader-Task (stdin):
//   - Bei "notifications/cancelled" -> inflight.cancel(req_id) (setzt SearchBudget::cancel = true)
//   - Sonst Semaphore::acquire_owned(32) -> tokio::spawn(handle_with_budget(req, budget, out_tx))
// Writer-Task (stdout, einziger Eigentümer von W):
//   - liest OutboundMsg aus mpsc::Receiver(256)
//   - falls !inflight.is_cancelled(msg.req_id): einzeiliges JSON + '\n' + flush()
```

#### f) Abnahmetests

1. **Shuttle-PCT-Gate (****`DocLocks`** **& Concurrent Erase):** **≥ 2.000 PCT-Läufe** (`d = 3`, `STRIPES = 4`) auf parallelem `upsert` + `bulk_upsert` + `erase` + `purge_retired` + `compact_collection`: **0 Hangs, 0 verlorene Upserts (****`B-706`****), 0 Lock-Ordnungsverstöße** (`p95 < 0,15 %`); zusätzlich **300 reale Async-Stressrunden** mit 20-s-Watchdog auf R1.
    
2. **Konvoi-Freiheit (****`arc-swap`****):** Parallele Schreiblast (500 docs/s inkl. Textanalyse) + 8 parallele BM25-Leser über 60 s auf R1: Lese-p99 steigt um ≤ 15 % gegenüber reinem Lesebetrieb; Tokio-Executor-Timer-Jitter ≤ 2 ms (`B-704`).
    
3. **Kooperativer Abbruch & MCP-Cancellation (****`B-45d..g`****):** Lange Suchanfrage über `run_io` starten, nach 5 ms `notifications/cancelled` senden → `ComputePool`-Task endet in ≤ 10 ms, auf `stdout` erscheinen **0 Byte** Antwort für die abgebrochene ID, parallele zweite Anfrage auf `stdin` wird verzögerungsfrei beantwortet.
    
4. **WAL-Thread &** **`Notify`****-Backpressure (****`SW-07`****/****`SW-13`****):** 100 % ausgelasteter Tokio-Blocking-Pool verzögert WAL-Group-Commit-p99 um ≤ 10 %; Backpressure-Aufwachlatenz nach Flush < 1 ms (statt 5 ms Polling).
    

#### g) Risiken und Restunsicherheit

Auf Standard-Linux-Kernen (EEVDF auf R1 sowie Linux 5.15/6.8 unter Jetson L4T auf R2) können GPU-/CUDA-Speicher-Reclaims oder Kernel-Softirqs die User-Space-Antwortzeit trotz Stride-64-Abbruch punktuell über 10 ms verschieben. Die real erreichbare L1-p99-Fristüberschreitung unter paralleler CUDA-Last (Standard-L4T vs. `isolcpus` vs. `PREEMPT_RT` + `rtla timerlat`) lässt sich erst durch Messung auf R2 bestimmen (Experiment M5 in Teil C).

  

#### h) Folgen für Backlog und Format

- **Betroffene Backlog-IDs:** Schließt `B-704` (P1), `B-706` (P0), `B-45d..g` (P3; 2-ms-Zusage in `B-45f` auf `PREEMPT_RT` einschränken), `B-50b` (P3), `B-518` (P2), `B-950` (P2). Neu anlegen: **`B-526`** **(P1: Dedizierter WAL-OS-Thread** **`SW-07`** **+** **`Notify`****-Backpressure** **`SW-13`****)**, **`B-712`** **(P1:** **`arc-swap`****-Snapshots + Analyse vor Schreibsperre in** **`apply/views.rs`****)** und **`B-802`** **(P1: Nebenläufiger** **`MCP 2026-07-28`****-Dispatcher +** **`notifications/cancelled`** **in** **`contextra-mcp/src/server.rs`****)**.
    
- **Format-Bump:** **Kein Formatbruch** (`STORE_FORMAT = 8` unberührt).
    
- **Reihenfolge:** `DocLocks`-Fix (`B-706`) und `SW-07`/`SW-13` in **Welle 1**; `arc-swap`/`ComputePool`/Abbruch/`MCP 2026-07-28` in **Welle 2**.
    

---

### P6 · Deutsche Retrievalqualität, Fusion und Evaluation (Priorität P1/P2)

#### a) Kernaussage

Das Umlautplural-Problem (`Vertrag` findet nicht `Verträge`) entsteht, weil `analyzer.rs` (`04`) heute `ä→ae` faltet und nicht stemmt; die Lösung ist eine deterministische, wörterbuchfreie Pipeline aus **`GermanCompoundSplitter`** **→** **`GermanNormalizationFilter`** **(****`ä/ae→a, ö/oe→o, ü/ue→u, ß→ss`****) → CISTEM-Stemmer** (ca. 60 Zeilen reines Rust, 0 neue Crates, `ANALYZER_VERSION = 3` + `analyzer_fingerprint` in `CSG2`). Im dreifachen Gewichts-Widerspruch (`search/fusion.rs`: Vektor 1,0 / Text 0,65 vs. `SPEC`: Text 0,65 / Vektor 0,35 vs. `saos.rs`: `(0.5, 0.325, 0.175)`) ist im deutschen Zero-Shot-Default die **SPEC-Gewichtung (Text 0,65 / Vektor 0,35)** anhand nicht-englischer Rechts-Retrieval-Evidenz (Louis et al. 2024) klar vorzuziehen; ab 1.1 ersetzt **TMM-normierte konvexe Kombination mit query-adaptivem** **`α`** (Bruch et al. TOIS '23) festes RRF. Die Power-Analyse zeigt, dass `N = 600` unter Benjamini-Hochberg-FDR (`α = 0,01`, `σ = 0,15`: 75,5 % Power) und je 200-Query-Säule (47,0 %) unterpowert ist — das Benchmark-Design wird auf **N ≥ 900 (3 × 300 Queries)** angehoben. Embedding-Modellwechsel (`B-26`) erfolgen unterbrechungsfrei über eine Schatten-`GenerationId` mit Dual-Write, Batch-Backfill und atomarem Cutover.

  

#### b) Belege

1. **Weißweiler & Fraser —** **_CISTEM_** **(GSCL 2017 / LNCS 2018), Savoy (ACM SAC 2006) & Apache Lucene** **`GermanNormalizationFilter`** **/** **`GermanLightStemFilter`** **/** **`GermanMinimalStemFilter`****:** `https://www.researchgate.net/publication/322280628_Developing_a_Stemmer_for_German_Based_on_a_Comparative_Analysis_of_Publicly_Available_Stemmers`, `https://www.researchgate.net/publication/40646150_Light_stemming_approach_for_the_French_Portuguese_German_and_Hungarian_languages` und `https://lucene.apache.org/core/6_6_1/analyzers-common/org/apache/lucene/analysis/de/GermanNormalizationFilter.html`. _Aussage:_ CISTEM erreichte unter sechs deutschen Stemmern (inkl. Snowball, Caumanns, UniNE/Lucene `GermanLightStemmer`) den besten F-Measure bei ~2× höherer Geschwindigkeit als Snowball (CLEF-MAP-Gewinn: Snowball +12,4 Pp, UniNE Light +8,4 Pp; `GermanMinimalStemFilter` entfernt nur einfache Plurale). Unser Algorithmus-Trace bestätigt, dass sowohl CISTEM als auch `GermanLightStemmer` nach `GermanNormalizationFilter` alle fünf Formen `Vertrag`/`Verträge`/`Vertrags`/`Verträgen`/`Vertrages` exakt auf **`vertrag`** abbilden, während CISTEM zusätzlich `Haus`/`Häuser`/`Häusern` konsistent auf `hau` vereint. _Übertragbarkeit:_ Da `rust-stemmers` v1.2.0 seit ~7 Jahren ungewartet ist, liefert eine ~60-LOC-Eigenimplementierung von `GermanNormalizationFilter` + CISTEM 100 % Determinismus ohne Abhängigkeitsrisiko.
    
2. *_Braschler & Ripplinger —_ __How Effective is Stemming and Decompounding for German Text Retrieval?___, IR Journal 2004 & Savoy (CLEF 2004):_* `https://www.researchgate.net/publication/220479830_How_Effective_is_Stemming_and_Decompounding_for_German_Text_Retrieval`. _Aussage:_ Sorgfältige Komposita-Zerlegung verbessert MAP auf deutschen Textsammlungen um **+9,6 % bis +10 %** gegenüber wortbasierter Indexierung. _Übertragbarkeit:_ Contextra besitzt bereits `GermanCompoundSplitter` (`FlatTrie` + DP + `domain-vocabs`, `04`; ein ausgereiftes externes Rust-Decompounding-Crate wurde auf crates.io nicht gefunden — `hyphenation` trennt nur Silben); entscheidend ist das Nachschalten von Normalization + CISTEM auf jeden zerlegten Bestandteil.
    
3. **Deutsche Benchmarks & Power-Analyse — Smucker et al. (CIKM 2007), Sakai (2016), GerDaLIR, GerLeRB (2025), MIRACL, GermanQuAD, mMARCO, German-STSB & RTEB(deu) (2026):** `https://ciir-publications.cs.umass.edu/getpdf.php?id=744`, `https://github.com/lavis-nlp/GerDaLIR`, `https://dl.gi.de/items/7700fa68-8937-43ff-acd6-6a6d3846cc95`, `https://project-miracl.github.io/`, `https://huggingface.co/datasets/deepset/germanquad`, `https://arxiv.org/html/2108.13897v5`, `https://huggingface.co/datasets/PhilipMay/stsb_multi_mt` und `https://mteb-leaderboard.hf.space/benchmark/RTEB(deu%2C%20beta)`. _Aussage:_ `GerDaLIR` (123k Queries / 131k Urteile), `GerLeRB` (367 juristische Experten-Queries / 90.798 Paragrafen), `MIRACL-de` (7.317 native Wikipedia-Bewertungen) und `RTEB(deu)` sind tragfähige Retrieval-Benchmarks; `mMARCO-de` (6.980 Dev-Queries) ist maschinell übersetzt, `GermanQuAD` umfasst im Testsplit nur 474 Absätze (braucht Voll-Wikipedia-Distraktoren), und `German-STSB` (1.379 Satzpaare) ist kein Retrieval-Benchmark. Der gepaarte Permutationstest (100.000 Ziehungen → p-Wert-Fehler ±0,001 bei `p = 0,05`) plus Benjamini-Hochberg-FDR ist Standard. _Übertragbarkeit:_ Bestimmt das 3-Säulen-Eval-Design mit `N ≥ 900` Queries.
    
4. **Fusion — Cormack et al. (SIGIR 2009), Bruch, Gai & Ingber (ACM TOIS 2023,** **`arXiv:2210.11934`****) & Louis et al. (****`arXiv:2409.01357`****, Sept. 2024):** `https://arxiv.org/abs/2210.11934` und `https://arxiv.org/pdf/2409.01357`. _Aussage:_ Cormack et al. etablierten RRF (`k = 60`) als tuning-freie Baseline; Bruch et al. zeigten, dass **TMM-normierte konvexe Kombination (CC)** RRF in-domain und out-of-domain übertrifft und stichprobeneffizient tunebar ist (DAT 2025 belegt zudem query-adaptives `α`). Louis et al. zeigten auf nicht-englischem Recht, dass **BM25 im Zero-Shot alle Dense-Modelle (mE5, BGE-M3) übertrifft** und ungewichtete Fusion bei in-domain feingetunten Modellen sogar schaden kann. _Übertragbarkeit:_ Stützt eindeutig die SPEC-Gewichtung (Text 0,65 > Vektor 0,35) für den deutschen Zero-Shot-Default und query-adaptives TMM-CC ab 1.1.
    
5. **Kalibrierung, Abstention & Cross-Encoder — Angelopoulos et al. (****_Conformal Risk Control_****, ICLR 2024) & empirische RAG-Audits (2025–2026):** `https://arxiv.org/html/2611.40954v1`, `https://research-archive.org/index.php/rars/preprint/download/4359/6000/5547` und `https://harshil.dev/writings/local-document-search-on-a-nas`. _Aussage:_ Rohsignal-Features + Platt-Scaling senken ECE auf 0,0267 und erreichen bis 0,858 AUROC auf OOD-Rauschen, fallen aber auf harten SQuAD-2.0-Unanswerables ohne Cross-Encoder bis auf AUROC 0,5475 / ECE 0,1144 ab. Für `cross-encoder/mmarco-mMiniLMv2-L12-H384-v1` (118M, Apache-2.0) meldet ein privater NAS-Blog 178–409 ms in FP32 — _keine unabhängige ONNX-INT8-Primärmessung für R1/R2 gefunden_. _Übertragbarkeit:_ Gate B-6 muss ehrlich in First-Stage vs. ONNX-INT8-Reranker (Top-20–25) geteilt und auf R1/R2 gemessen werden.
    
6. **Zero-Downtime Embedding-Migration — Qdrant v1.19, Vespa & pgvector:** `https://qdrant.tech/documentation/tutorials-operations/embedding-model-migration/` und `https://docs.vespa.ai/en/operations/reindexing.html`. _Aussage:_ Produktionsstandard ist Schatten-Index/-Spalte + Dual-Write für eingehende Mutationen + fortsetzbarer Batch-Backfill + atomarer Alias-Swap. _Übertragbarkeit:_ Passt direkt auf Contextras `GenerationId` und `cutover.rs` (`expected_mutation`).
    

#### c) Optionenmatrix

|**Option**|**Korrektheit / Retrieval-Qualität**|**Aufwand**|**Risiko**|**RAM / Latenz**|**Formatbruch**|
|---|---|---|---|---|---|
|**O0 · Nichts tun** (kein Stemming, widersprüchliche Gewichte `1,0/0,65`, keine DE-Eval)|**Mangelhaft** (`Vertrag`/`Verträge` missen; Code widerspricht SPEC & `saos.rs`)|0 PW|Hoch (Kern-B2B-Szenario Deutsch versagt ohne Embedder)|Unverändert|Nein|
|**O1 ·** **`GermanNormalizationFilter`** **+ CISTEM (eigen, 60 LOC) + SPEC-RRF (0,65/0,35) in 1.0 → TMM-CC (****`α`** **adaptiv) + N=900 Eval +** **`GenerationId`****-Reembed (Empfohlen)**|**Hoch** (löst Umlautplurale & Komposita-Teile deterministisch; konsistente Gewichte; belastbare Statistik)|~3–4 PW|Niedrig (0 neue Deps; `analyzer_fingerprint` erzwingt sauberes Re-Index)|+< 5 µs/Token, 0 RAM-Zuwachs|**Soft-Rebuild** (`ANALYZER_VERSION = 3`, automatischer Text-Rebuild)|
|**O2 · Externe Crate** **`rust-stemmers`** **v1.2.0 (Snowball)**|**Mittel** (over-stemmt teils bei Juradeutsch, **7 Jahre ungewartet**, 2,24 MiB Crate)|~1 PW|**Hoch** (`cargo deny` Maintenance-Risiko, 2× langsamer als CISTEM)|+2,2 MiB Binary|Soft-Rebuild|
|**O3 · Wörterbuch-Lemmatisierer / neuronales Token-Normalisieren**|**Verletzt Determinismus / RAM-Budget** (große Lexika, externe Modellabhängigkeit im Textpfad)|~5 PW|Hoch (Ring-0-Aufblähung, Micro-OOM)|+50–200 MiB RAM|Soft-Rebuild|

#### d) Empfehlung mit Begründung und Verwerfungsgründen

**Empfehlung: Option O1.**

  

In `contextra-text/src/analyzer.rs` (`04`) wird die deutsche Token-Pipeline umgestellt auf: (1) NFC + Kennungs-Tokenizer (`B-404`, schützt Aktenzeichen und ROS-Frame-Namen wie `E-4021`, `base_link`, `§ 823 BGB` unverändert _und_ emittiert Teil-Tokens), (2) `GermanCompoundSplitter` auf Kleinschreibung mit Original-Umlauten (damit das `FlatTrie`-Lexikon trifft) und (3) für das Vollwort sowie jeden Komposita-Bestandteil **`GermanNormalizationFilter`** (`ß→ss`, `ä/ae→a`, `ö/oe→o`, `ü/ue→u` außer `ue` nach Vokal/`q`) gefolgt von **CISTEM (****`case_insensitive = true`****)**. `ANALYZER_VERSION` steigt von `2` auf `3`, und der 128-Bit-`analyzer_fingerprint()` (`B-403`) wird in jedem `CSG2`-Textsegment geprüft (`B-43e`), sodass bestehende Postings beim Öffnen sauber neu aufgebaut werden.

  

Um den dreifachen Fusionswiderspruch (`R-14`) aufzulösen, definiert `contextra-types/src/saos.rs` (`01`) als einzige Wahrheitsquelle `DEFAULT_TEXT_WEIGHT = 0.65`, `DEFAULT_VECTOR_WEIGHT = 0.35`, `RRF_K = 60`, und `contextra-engine/src/search/fusion.rs:14-21` (`07`) entfernt seine abweichenden Literale (`1.0 / 0.65 / 0.35`). Ab Release 1.1 ergänzt `FusionMode::ConvexTmm { alpha_conceptual: 0.65, alpha_identifier: 0.30 }` das RRF, aktiviert erst nach bestandenem G3-Gate auf der **900-Query-Suite** (`10`, `contextra-bench`: 300 GerDaLIR/GerLeRB, 300 MIRACL-de, 300 Domäne/Kennungen + GermanQuAD-Vollkorpus sowie 200 Unanswerables mit `n_cal = 250` Split-Conformal-Kalibrierung, ausgewertet per 100k-Permutationstest + BH-FDR). Für unterbrechungsfreie Modellwechsel (`B-26`, `07`, `collection/mod.rs`) legt `reembed_bind_fingerprint` eine Schatten-`GenerationId` (`gen + 1`) an, schaltet Dual-Write für parallele Mutationen ein, bettet aktive Chunks in abbrechbaren 256er-Batches um und vollzieht den Cutover atomar über `cutover.rs`.

  

**Verwerfungsgründe:** **O0** bricht das deutsche Kern-Retrieval ohne Embedder. **O2** (`rust-stemmers`) verletzt die `cargo deny`-Wartungsanforderung. **O3** sprengt das `Micro`/`Edge`-RAM-Budget.

  

#### e) Umsetzungsskizze für Rust

Betroffene Dateien: **01** (`contextra-types/src/saos.rs`), **04** (`contextra-text/src/analyzer.rs`), **07** (`contextra-engine/src/search/fusion.rs`, `collection/mod.rs`).

  

```rust
// Datei 04: crates/contextra-text/src/analyzer.rs (Ring 0, Zero-Panic, 0 neue Crates, kein [])
pub const ANALYZER_VERSION: u16 = 3; // ändert analyzer_fingerprint -> sauberer CSG2-Rebuild

pub(crate) fn german_normalize_fold(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len());
    let mut i = 0usize;
    while let Some(&c) = chars.get(i) {
        let next = chars.get(i.saturating_add(1)).copied();
        let prev = out.chars().last();
        match (c, next) {
            ('ß', _) => out.push_str("ss"),
            ('ä', _) => out.push('a'),
            ('ö', _) => out.push('o'),
            ('ü', _) => out.push('u'),
            ('a', Some('e')) | ('o', Some('e')) => { out.push(c); i = i.saturating_add(1); }
            ('u', Some('e')) if !matches!(prev, Some('a' | 'e' | 'i' | 'o' | 'u' | 'q')) => {
                out.push('u'); i = i.saturating_add(1);
            }
            _ => out.push(c),
        }
        i = i.saturating_add(1);
    }
    out
}

pub(crate) fn cistem_stem_folded(folded: &str) -> String {
    let mut s = if folded.len() > 5 && folded.starts_with("ge") {
        match folded.get(2..) { Some(rest) => rest.to_owned(), None => folded.to_owned() }
    } else { folded.to_owned() };
    // Ersetze "sch"/"ei"/"ie" + Doppelkonsonanten durch Marker, strippe rekursiv
    // (>5: "em","er","nd"; >3: "t","e","s","n") und stelle Marker wieder her.
    strip_cistem_suffixes(&mut s);
    s
}
// Datei 07 (search/fusion.rs): Gewichte ausschließlich aus contextra_types::DEFAULT_TEXT_WEIGHT
// (0.65) und DEFAULT_VECTOR_WEIGHT (0.35) beziehen (schließt R-14-Verstoß).
```

#### f) Abnahmetests

1. **Umlautplural- & Komposita-Regression (****`04`** **Unit-/Golden-Tests):** `Vertrag`, `Verträge`, `Vertrags`, `Verträgen`, `Vertrages` liefern identisches Stamm-Token `vertrag`; `Mietverträge` trifft Suche nach `Vertrag` und `Miete`; `E-4021` und `/arm/joint_3` bleiben als Ganztoken erhalten.
    
2. **Deutscher Retrieval-Gate (****`contextra-bench`****, R1):** Auf der 900-Query-Suite (`3 × 300`) verbessert `ANALYZER_VERSION = 3` BM25-only nDCG@10 um **≥ +0,04** gegenüber Version 2 (`p < 0,01` im 100k-Permutationstest); Hybrid (`bge-m3` + BM25) schlägt das beste Einzelsignal um **≥ +0,02 nDCG@10** (BH-FDR `q < 0,05`).
    
3. **Abstention- & Reranker-Gate (Release 1.1, R1 & R2):** First-Stage-Rohfeature-Kalibrierung (Platt + Split-Conformal auf 250 Kalibrier-Queries): `ECE ≤ 0,06`, `AUROC ≥ 0,75`; mit optionalem ONNX-INT8-`mmarco-mMiniLMv2` (Top-25): `ECE ≤ 0,05`, `AUROC ≥ 0,82`, CPU-Latenz p95 ≤ 100 ms auf R1/R2.
    
4. **Zero-Downtime-Reembed-Test (****`B-26`****, R1):** 10.000 Dokumente unter 20 QPS Reads + 10 Writes/s von Dimension 384 auf 768 migrieren → **0** **`ModelMismatch`****-Fehler**, 0 verlorene parallele Writes, atomarer Wechsel auf `gen + 1`, Altgeneration vollständig bereinigt.
    

#### g) Risiken und Restunsicherheit

Ob CISTEM auf juristischem Deutsch (`GerDaLIR`/`GerLeRB`) durch das Entfernen von `-t`/`ge-` geringfügig stärker überstemmt als Savoy `GermanLightStemmer` (der Verben schont), lässt sich per A/B-Lauf auf der 900-Query-Suite direkt klären (beide Stemmer umfassen < 60 LOC). Ebenso sind die exakten ONNX-INT8-CPU-Latenzen von `mmarco-mMiniLMv2` auf R1 (Zen+ AVX2) und R2 (Cortex-A78AE NEON) sowie die empirische Varianz `σ_Δ` für das TMM-CC-`α`-Tuning erst durch Experiment M7 auf Referenzhardware geklärt.

  

#### h) Folgen für Backlog und Format

- **Betroffene Backlog-IDs:** Schließt `B-403` (P2), `B-404` (P3), `B-26` (P2), `B-710` (P3, zweistufiges Gate anpassen). Neu anlegen: **`B-405`** **(P1:** **`GermanNormalizationFilter`** **+ CISTEM in** **`analyzer.rs`****,** **`ANALYZER_VERSION = 3`****)** und **`B-713`** **(P1: Fusionsgewichte in** **`search/fusion.rs`** **&** **`saos.rs`** **auf SPEC 0,65/0,35 vereinheitlichen + 900-Query-DE-Eval in** **`contextra-bench`****)**.
    
- **Format-Bump:** **Kein** **`STORE_FORMAT`****-Bump** — `ANALYZER_VERSION = 3` ändert den 128-Bit-`analyzer_fingerprint` in `CSG2`-Textsegmenten (`B-403`/`B-43e`), was automatisch einen sauberen Neuaufbau alter Postings auslöst.
    
- **Reihenfolge:** `B-405` + `B-713` sofort in **Welle 1**, `B-26` + `B-710` in **Welle 2/3**.
    

---

### P7 · Abgeleitete Daten, Graph und Konsolidierung gegen Art. 17 DSGVO (Priorität P2)

#### a) Kernaussage

Gemäß EDPB Opinion 28/2024 (17. Dezember 2024) sowie den empirischen Inversionsangriffen _Vec2Text_ (EMNLP '23) und _Ghost Vectors_ (Juni 2026) gelten Embeddings (einschließlich SQ8-quantisierter Vektoren mit 93 % erhaltener Rekonstruktionsqualität), HNSW-Nachbarschaften, BM25-Postings, Relationen und konsolidierte Zusammenfassungen rechtlich als **personenbezogene Daten** und fallen vollumfänglich unter Art. 17 DSGVO. Produktionsreif sind nicht akademisches „Machine Unlearning“, sondern **subjekt-partitionierte Konsolidierung** (keine personenübergreifenden Zusammenfassungen in `Regulated`), explizite Provenienzketten (`derived_from`/`provenance_docs`) mit sofortiger **Kaskadenlöschung** sowie physische/kryptografische Index-Bereinigung. Für Release 1.1 ist **PathRAG auf strukturierten** **`_ctx.relations`** ohne automatische LLM-Entitätsextraktion gegenüber GraphRAG, LazyGraphRAG, LightRAG und HippoRAG die einzige offline-fähige und exakt Art.-17-löschbare Lösung. Der Katalog-Rest (`B-500`, Klartext-`doc_key` nach `Purged`) darf **nicht** lediglich gehasht werden (Wörterbuchangriff / Pseudonym nach WP216 und EuGH C-413/23 P), sondern wird durch Umstellung der Dokument-OCC auf die **global monotone** **`CommitSeq`** vollständig eliminiert (0 Bytes `doc_key` nach `Purged`).

  

#### b) Belege

1. **EDPB —** **_Opinion 28/2024 on certain data protection aspects related to the processing of personal data in the context of AI models_** **(17. Dezember 2024) & BfDI-Konsultation 2025:** `https://europeanlawblog.eu/zh4uxsfq/` und `https://www.bfdi.bund.de/EN/BfDI/Konsultationsverfahren/KI-Modelle-pbD/KI-Modelle-pbD_node.html`. _Aussage:_ Der EDSA stellt fest (Rn. 31, 37), dass auch maschinenlesbare Vektor- und Modellparameter personenbezogene Daten sind, sofern Extraktion, Rekonstruktion oder Aussonderung mit vernünftigerweise einzusetzenden Mitteln nicht ausgeschlossen werden können. _Übertragbarkeit:_ Bindende Auslegungsleitlinie für alle aus Personen-Texten abgeleiteten Contextra-Artefakte.
    
2. **Morris et al. (****_Vec2Text_****, EMNLP 2023), Chakraborttii et al. (****_Ghost Vectors_****,** **`arXiv:2606.18497`****, 16.06.2026) &** **_Artifact Residual Risk_** **(OpenReview 2026):** `https://aclanthology.org/2023.emnlp-main.765.pdf`, `https://arxiv.org/pdf/2606.18497` und `https://openreview.net/pdf?id=NwdxtFrYCK`. _Aussage:_ Vec2Text rekonstruiert 32-Token-Texte nahezu exakt aus Black-Box-Embeddings; Ghost Vectors demonstriert auf soft-gelöschten HNSW-Dateien **65,0 % Vornamen-, 49,9 % Nachnamen-, 73,4 % Geschlechts- und 99 % Gesichts-ID-Extraktion**, belegt **93 % erhaltene Textrekonstruktion selbst unter SQ8** (ROUGE-L 0,193 vs. 0,207) sowie das Scheitern von Differential Privacy (`ε = 10` zerstört Kosinusähnlichkeit auf 0,079), während Crypto-Erase die Wiederherstellung auf **0,000** senkt. _Übertragbarkeit:_ Beweist, dass weder Soft-Delete noch SQ8-Quantisierung noch DP-Rauschen Art. 17 erfüllen.
    
3. **Machine-Unlearning-Grenzen — Cooper et al. (NeurIPS 2025) & OpenReview (2026):** `https://memx.app/blog/machine-unlearning-can-ai-forget-you/` und `https://openreview.net/pdf?id=cLbTq27xwT`. _Aussage:_ Approximatives Machine Unlearning leidet unter „shallow forgetting“ mit extrahierbaren Merkmalsresten und ist akademisch geblieben; produktionsreif sind ausschließlich gefrorene Basismodelle, exakte Provenienz-Kaskaden, Partitionierung nach Betroffenen und deterministischer Neuaufbau. _Übertragbarkeit:_ Bestätigt Contextras Architektur ohne Nutzerdaten-Feintuning und begründet die Subjekt-Partitionierung der Konsolidierung.
    
4. **GraphRAG-Alternativen im Vergleich — PathRAG (****`arXiv:2502.14902`****), HippoRAG 2 (****`arXiv:2502.14802`****), LightRAG, Microsoft GraphRAG & LazyGraphRAG:** `https://arxiv.org/abs/2502.14902`, `https://arxiv.org/html/2502.14802v2`, `https://www.beri.net/article/graphrag-vs-vector-rag-indexing-query-cost-lightrag-lazygraphrag-2026` und `https://www.microsoft.com/en-us/research/blog/lazygraphrag-setting-a-new-standard-for-quality-and-cost/`. _Aussage:_ Microsoft GraphRAG verbraucht ~38k–331k Tokens/Query und scheitert an inkrementeller Löschung (erfordert Community-Neuaufbau); LazyGraphRAG senkt Indexkosten auf ~0,1 %, bleibt aber an Query-Zeit-LLMs und das Microsoft-Ökosystem gekoppelt; LightRAG (EMNLP '25) unterstützt inkrementelle Löschung, braucht aber LLM-Extraktion beim Ingest und erzeugt verrauschte 1-Hop-Kontexte; HippoRAG 2 (PPR) erzielt 87,9 %–90,9 % Multi-Hop-Evidence-Recall, erfordert aber ebenfalls OpenIE-LLM-Triples; PathRAG schlägt GraphRAG (59,9 % Win-Rate) und LightRAG (57,1 %) durch flussbasiertes Pfad-Pruning. _Übertragbarkeit:_ PathRAG auf strukturierten `_ctx.relations` (`07`, `relations/path.rs`) kombiniert 0 LLM-Kosten mit deterministischer Art.-17-Kaskadenlöschung und genügt für Release 1.1 vollständig.
    
5. **Art.-29-Datenschutzgruppe Opinion 05/2014 (WP216) & EuGH Urteil C-413/23 P (****_EDPS v SRB_****, 4. September 2025):** `https://curia.europa.eu/jcms/upload/docs/application/pdf/2025-09/cp250107en.pdf` und `https://viennalawreview.com/index.php/vlr/article/view/6134/6006`. _Aussage:_ Ungesalzene Hashes über begrenzte/strukturierte Schlüsselräume (Namen, E-Mails, Aktenzeichen) sind per Wörterbuchangriff trivial umkehrbar; selbst gepepperte Hashes bleiben nach EuGH C-413/23 P **aus Sicht des Verantwortlichen** (der Schlüssel oder Eingaberaum beherrscht) personenbezogene Pseudonyme. _Übertragbarkeit:_ Widerlegt das bloße Hashen von `doc_key` als Lösung für `B-500`.
    

#### c) Optionenmatrix

|**Option**|**Korrektheit (Art. 17 DSGVO)**|**Aufwand**|**Risiko**|**RAM / Latenz**|**Formatbruch**|
|---|---|---|---|---|---|
|**O0 · Nichts tun** (Katalog behält Klartext-`doc_key` `B-500`; `RelationIndex` ohne `ErasureLayer`)|**Unzureichend** (PII-Rest im Katalog & ungetesteter Relations-Layer)|0 PW|**Kritisch** (DSGVO-Risiko, `verify-erased`-Lücke)|Unverändert|Nein|
|**O1 · Katalog speichert gehashten** **`doc_key`** **+** **`contextra-graph`** **+ LLM-Extraktion**|**Unzureichend** (`doc_key`-Hash bleibt Pseudonym nach EuGH C-413/23 P; LLM-Extraktion sprengt Edge & Art.-17-Kaskade)|~6 PW|Hoch (Re-Identifikation über Katalog, unkontrollierte Entitäten)|Hoch (LLM-Kosten + CSR-Graph)|Nein|
|**O2 · Vollständige** **`doc_key`****-Löschung per** **`CommitSeq`****-OCC +** **`RelationIndex`** **auf** **`ErasureLayer`** **(****`c1–c7`****) + PathRAG 1.1 + subjekt-partitionierte Konsolidierung (Empfohlen)**|**Vollständig** (0 `doc_key`-Reste, 100 % Provenienz-Kaskade, 0 Kreuz-Subjekt-Kontamination)|~3 PW|**Niedrig** (baut auf bestehendem `_ctx.relations` + `CommitSeq` auf)|~2–5 MiB für `RelationIndex`; 0 Katalog-Wachstum nach Purge|**Keiner** (`PutManifest` nutzt `CommitSeq` als `u64`-Version)|
|**O3 · Voll-Neuberechnung aller Embeddings/Summaries bei jedem** **`erase`**|**Korrekt**, aber unbezahlbar bei hoher Löschfrequenz|~4 PW|Mittel (CPU-/TBW-Spitzen auf R0/R2)|Hohe Hintergrundlast|Nein|

#### d) Empfehlung mit Begründung und Verwerfungsgründen

**Empfehlung: Option O2.**

  

Um `B-500` ohne das Pseudonym-Risiko eines gehashten Katalogs zu lösen, wird der pro-`doc_key`-Versionszähler (`1, 2, 3, …`, der das Behalten gelöschter Schlüssel gemäß `D-83` erzwang) in `lsm/actor.rs` (`05`) und `collection/mod.rs` (`07`) durch die **global streng monotone** **`CommitSeq`** **als Dokumentversion** (`DocumentManifest::version = commit_seq.as_u64()`) ersetzt. Bei `MarkSourcePurged` wird der Eintrag restlos aus der Katalog-Map entfernt: weder Klartext noch Hash verbleiben. Ein verspätetes Update mit `ExpectedVersion::Exactly(old_v)` scheitert deterministisch mit `Conflict`, und eine spätere Neuanlage desselben `doc_key` erhält automatisch `new_commit_seq > old_v`, sodass Rücksprungsicherheit (`D-83`) mathematisch gewahrt bleibt.

  

Parallel wird `RelationIndex` (`07`, `relations/index.rs`) als vollwertige `ErasureLayer` + `LayerScanner` (`02`) an den `ErasureKernel` gebunden (`B-708`, Konformanzsuite `c1`–`c7`), und `relations/path.rs::find_paths` erhält kooperatives `should_stop` (Stride 64). Automatische LLM-Entitätsextraktion bleibt für Release 1.1 deaktiviert (in `Regulated` dauerhaft verboten, `E-5`), und `contextra-graph` bleibt hinter dem Feature-Flag `graph` zurückgestellt. Die für Release 1.1 geplante Stufe-1-Konsolidierung (`B-711`) partitioniert in `Regulated` (und als Default bei gesetztem `SubjectRef`) strikt pro `SubjectRef`, sodass `erase_subject` sämtliche abgeleiteten Zusammenfassungen über `by_source` / `derived_from` in $O(1)$ sofort kaskadiert sperrt (`Gated`) und vor Ausstellung des `DeletionProof` physisch entfernt (`Purged`, `INV-DELETE-1`).

  

**Verwerfungsgründe:** **O0** lässt PII-Reste zurück. **O1** behält ein prüfbares Hash-Orakel im Katalog und überlastet Edge-Geräte mit LLM-Extraktion. **O3** verschwendet CPU und Flash-TBW ohne Partitionierung.

  

#### e) Umsetzungsskizze für Rust

Betroffene Dateien: **05** (`contextra-store/src/lsm/actor.rs`), **07** (`contextra-engine/src/relations/index.rs`, `collection/mod.rs`).

  

```rust
// Datei 05/07: Katalog-Versionierung per globaler CommitSeq statt retained doc_key (löst B-500)
// Bei MarkSourcePurged wird der Katalog-Eintrag physisch entfernt (0 Bytes doc_key verbleiben):
pub(crate) fn purge_catalog_entry(
    catalog: &mut std::collections::BTreeMap<(TenantId, CatalogColId, DocKey), u64>,
    tenant: TenantId,
    col: CatalogColId,
    doc_key: &DocKey,
) {
    catalog.remove(&(tenant, col, doc_key.clone()));
}
// Beim nächsten PutManifest: new_version = commit_seq.as_u64() (streng monoton > jede Vorversion).
// ExpectedVersion::Exactly(v) prüft catalog.get(...) == Some(&v) -> nach Purge immer Conflict!

// Datei 07: crates/contextra-engine/src/relations/index.rs (Naht 3: ErasureLayer + LayerScanner)
pub struct RelationErasureLayer {
    views: std::sync::Arc<crate::apply::EngineApplier>,
}
// impl ErasureLayer for RelationErasureLayer:
//   - layer() -> WitnessLayer::Relations
//   - on_gate(scope): sperrt betroffene Slots + transitive derived_from-Kinder im ErasureGate
//   - purge(scope, cx): bereinigt by_slot/by_entity/by_source + persistiert Kaskade via submit_commit
//   - scanner(): prüft by_slot, by_entity, by_source + Positiv-Kontroll-Kanarienvogel (c1..c7 grün)
```

#### f) Abnahmetests

1. **`B-500`****-Null-Rest- & Rücksprung-Test (R1):** Dokument `doc_key = "mandant/anna.mueller@kanzlei.de"` anlegen (`v1 = seq_1`), updaten (`v2 = seq_2`), via `erase(…, Purged)` löschen → `verify-erased` inkl. Katalog- und `ACT7`-Snapshot-Scan findet **0 Treffer** für Klartext und `BLAKE3(doc_key)`; verspätetes `upsert` mit `ExpectedVersion::Exactly(v2)` liefert `Conflict`; Neuanlage desselben `doc_key` erhält `v3 > v2`.
    
2. **`RelationIndex`****-Konformanz-Gate (****`B-708`****/****`B-900`****,** **`09`****):** `contextra-testkit`-Suite `c1_idempotence` bis `c7_gate_respect` + `k1`/`k2` auf `RelationErasureLayer`: **9/9 grün**; Kaskaden-Tiefe 5 über 100 Dokumente entfernt alle transitiven Relationen und Ableitungen rückstandsfrei.
    
3. **Subjekt-Isolations-Gate (Konsolidierung 1.1):** 1.000 semantisch identische Chunks zweier Subjekte (`SubjectRef("A")`, `SubjectRef("B")`) in `Regulated` konsolidieren → **0 Cluster** vermischen A und B; `erase_subject("A")` löscht 100 % der A-Zusammenfassungen ohne Änderung an B.
    

#### g) Risiken und Restunsicherheit

Falls bestehende Aufrufer erwarten, dass `DocumentManifest::version` streng in 1er-Schritten (`1, 2, 3`) statt monotoner `CommitSeq`-Werte (`14, 29, 83`) zählt, muss diese Annahme vor 1.0 im API-Vertrag klargestellt werden (`ExpectedVersion::Exactly(u64)` benötigt ausschließlich opake Monotonie). Ob PathRAG auf strukturierten `_ctx.relations` ohne Auto-Extraktion das 1.1-Qualitätsgate (`Δ Richtigkeit ≥ +0,05` auf Ursache-Wirkung-Fragen) erreicht, muss auf dem 1.1-Evaluationskorpus gemessen werden.

  

#### h) Folgen für Backlog und Format

- **Betroffene Backlog-IDs:** Schließt `B-500` (P2, **ersetzt gehashten Katalog durch vollständige Entfernung per** **`CommitSeq`****-OCC**), `B-708` (P2), `B-900` (P2), `B-707` (P3), präzisiert `B-711` (P3, subjekt-partitionierte Konsolidierung); schreibt Entscheidung `D-83` fort.
    
- **Format-Bump:** **Kein Formatbruch** (`DocumentManifest::version` ist bereits `u64`, `ACT7` speichert Katalog-Maps ohne Schemawechsel).
    
- **Reihenfolge:** `B-500` und `B-708` in **Welle 2**, `B-711` in **Welle 3** (Release 1.1).
    

---

### P8 · Regulatorik, Lizenz und Offline-Zeitmodell (Priorität P2, Verifikation & Einordnung)

> **Zwingender rechtlicher Hinweis:** Die nachfolgende Prüfung stellt eine technische und normbezogene Quellenverifikation auf Basis öffentlich zugänglicher EU-Rechtstexte dar (Stand: 17. Dezember 2026). **Sie ist ausdrücklich keine Rechtsberatung** und ersetzt nicht die individuelle Prüfung durch eine Fachanwältin für IT-, Datenschutz-, Produkt- und Urheberrecht.
> 
>   

#### a) Kernaussage

Die Verifikation gegen EUR-Lex und Kommissionsdokumente am **17. Dezember 2026** bestätigt drei Fristen des Vorberichts, korrigiert jedoch zentrale Fehleinschätzungen: (1) Die **CRA-Meldepflicht (VO (EU) 2024/2847, Art. 14)** gilt tatsächlich seit **11. September 2026** — und trifft laut EU-Kommissions-Leitlinien `C(2026) 5252` (27.07.2026) **auch kommerziell dual-lizenzierte Bibliotheken als Hersteller**, während reine Open-Source-Stewards (Art. 24) erst ab **11. Dezember 2027** meldepflichtig werden und im Dezember 2026 noch **keine** harmonisierte CRA-Norm im Amtsblatt zitiert ist; (2) die **Maschinenverordnung (VO (EU) 2023/1230)** gilt ab **20. Januar 2027**, erfasst Contextra dank `INV-ROB-1` nicht als Sicherheitsbauteil, verlangt aber von Robotik-OEMs Schutz gegen Korrumpierung (Anhang III § 1.1.9) und 5-Jahres-/1-Jahres-Logs (§ 1.2.1); (3) die **Digital-Omnibus-Verordnung (EU) 2026/1744** existiert und gilt seit **27. Juli 2026**, verschiebt Hochrisiko-KI auf **2. Dezember 2027** (Anhang III) bzw. **2. August 2028** (Anhang I) und **nimmt MaschinenVO-Produkte von der direkten KI-VO-Hochrisiko-Anwendung aus**, lässt aber Art. 50 seit 2. August 2026 gelten; (4) für **`OFFLINE_PII_GRACE = 7 Tage`** **wurde keine Rechtsgrundlage gefunden** — sie muss durch Hardware-RTC + Pre-Open-Sweep + Fail-Closed-Sperre ersetzt werden.

  

#### b) Belege (Primärquellen-Verifikation, Stand 17. Dezember 2026)

1. **Cyber Resilience Act — VO (EU) 2024/2847, EU-Kommission Guidance** **`C(2026) 5252`** **(27.07.2026), CRA-Reporting (23.11.2026) & Normenstatus (04.12.2026):** `https://eur-lex.europa.eu/eli/reg/2024/2847/oj/eng`, `https://digital-strategy.ec.europa.eu/en/policies/cra-reporting`, `https://digital-strategy.ec.europa.eu/en/library/commission-publishes-new-guidance-support-timely-cyber-resilience-act-implementation` und `https://craevidence.com/cra-compliance/harmonised-standards-status`. _Aussage:_ Art. 14 CRA (24h Frühwarnung, 72h Meldung, 14d/1m Abschlussbericht via ENISA SRP) gilt seit **11.09.2026** für Hersteller (auch für Anbieter monetarisierter OEM-/Dual-Lizenzen; kostenlose FOSS-Ausgaben bleiben außerhalb, Open-Source-Stewards nach Art. 24 werden erst ab **11.12.2027** ohne Bußgeld meldepflichtig, Art. 71 Abs. 2 / Art. 64 Abs. 10). `EN 40000-1-1` und `EN 40000-1-2` (veröffentlicht 18.11.2026) erhalten keine OJEU-Zitierung; `FprEN 40000-1-3` (Vulnerability Handling) steht seit 19.11.2026 im Formal Vote (Frist 30.11.2026 verfehlt, Fertigstellung erst Anfang 2027) — aktuell besteht für keine CRA-Norm eine Konformitätsvermutung. _Übertragbarkeit:_ Vor dem ersten kommerziellen OEM-Vertrag muss der ENISA-SRP-Melde- und SBOM-Prozess produktiv stehen.
    
2. **Maschinenverordnung — VO (EU) 2023/1230:** `https://eur-lex.europa.eu/legal-content/EN/TXT/PDF/?uri=CELEX:32023R1230`. _Aussage:_ Gilt ab **20. Januar 2027** für jedes einzeln in Verkehr gebrachte Maschinenexemplar; Sicherheitsbauteile oder Maschinen mit selbstentwickelndem ML-Verhalten in Sicherheitsfunktionen fallen in **Anhang I Teil A** (Notified Body). Anhang III § 1.1.9 (Schutz gegen Korrumpierung; `FprEN 50742` Nov. 2026) und § 1.2.1 (5-Jahres-Eingriffs-/Software-Log; 1-Jahres-Entscheidungslog bei selbstentwickelndem Verhalten) binden Maschinenhersteller. _Übertragbarkeit:_ `INV-ROB-1` (keine Sicherheitsfunktion / keine Aktorik) hält Contextra aus Anhang I Teil A heraus, und `RetentionClass::StatutoryLog` muss OEM-Logs unterstützen; adaptive 1.2-Module dürfen nie in Sicherheitsfunktionen wirken.
    
3. **EU-KI-VO (VO (EU) 2024/1689) & Digital Omnibus VO (EU) 2026/1744:** `https://eur-lex.europa.eu/legal-content/DE/ALL/?uri=CELEX:32026R1744` und EU-Rat Pressemitteilung (29.06.2026). _Aussage:_ **VO (EU) 2026/1744** wurde am 08.07.2026 unterzeichnet, am 24.07.2026 im Amtsblatt veröffentlicht und trat am **27.07.2026** in Kraft: Art. 50 gilt seit 02.08.2026 (Legacy-Übergang endete 02.12.2026), neue Art.-5-Verbote (NCII/CSAM) seit 02.12.2026, Hochrisiko-Anhang III ab **02.12.2027**, Hochrisiko-Anhang I ab **02.08.2028**; **MaschinenVO-Produkte wurden von der direkten KI-VO-Hochrisiko-Anwendung ausgenommen** (Überführung per delegierte Rechtsakte bis 02.08.2028), und Art. 3 Nr. 14 verengt „Sicherheitsbauteil“ (reine Assistenz/Optimierung fällt heraus). _Übertragbarkeit:_ Korrigiert veraltete Dual-Regime-Annahmen in `SPEC.md` § 9.2 zugunsten einer klaren Ausrichtung an der MaschinenVO.
    
4. **Offline-Zeit (****`OFFLINE_PII_GRACE = 7 Tage`****) vs. DSGVO Art. 5 Abs. 1 lit. e / Art. 17 / Art. 12 Abs. 3:** `https://gdpr-info.eu/art-17-gdpr/`, EDPB CEF 2025 Report (10.02.2026) und Behörden-FAQs. _Aussage:_ In EUR-Lex, EDPB, DSK, CNIL, ICO und deutscher Rechtsprechung wurde **keine** Stütze für eine pauschale 7-Tage-Karenz gefunden; Art. 17 fordert Löschung „unverzüglich“ (_without undue delay_, max. 1 Monat Rückmeldung nach Art. 12 Abs. 3), und der EDPB kritisiert verschleppte Löschläufe. _Übertragbarkeit:_ `OFFLINE_PII_GRACE = 7 Tage` streichen und durch Hardware-RTC + sofortigen Pre-Open-Sweep ersetzen.
    
5. **Dual-Licensing (AGPLv3 + OEM), CLA &** **`deny.toml`****-Kompatibilität:** `https://opensource.org/education/whats-dual-licensing`, `https://www.osseva.io/resources/licence-change-options`, `https://www.kelviq.com/blog/monetize-open-source-dual-licensing/` sowie direkte Crates aus Dateien `01`–`09`. _Aussage:_ Dual-Licensing erfordert ein CLA **vor** dem ersten externen PR (im deutschen Urheberrecht nach §§ 29, 31 UrhG als ausschließliche, übertragbare Nutzungsrechtseinräumung statt unwirksamem US-Copyright-Assignment); frühere unter `MIT OR Apache-2.0` veröffentlichte Commits bleiben dauerhaft unter jenen Lizenzen nutzbar. Alle geprüften direkten Crates (`blake3`, `roaring`, `mail-parser`, `zip`, `quick-xml`, `lopdf`, `tokio`, `parking_lot`, `serde`, `aes-gcm-siv`, `argon2`, `arc-swap`) nutzen permissive Lizenzen (MIT/Apache-2.0/BSD); _Hinweis:_ `deny.toml` und `Cargo.lock` selbst waren im Archiv nicht zugänglich (`nicht gefunden`), `lopdf` enthält einen Hinweis auf die Montserrat-Font-Lizenz, und `CC-BY-NC`-Modelle (`jina-embeddings-v3/v5`) sind kommerziell ausgeschlossen. _Übertragbarkeit:_ Vollständiger `cargo deny check licenses`-Lauf über `Cargo.lock` und anwaltliche CLA-Erstellung vor 1.0 sind zwingend.
    

#### c) Optionenmatrix

|**Option**|**Rechtliche Tragfähigkeit**|**Aufwand**|**Risiko**|**Betriebliche Auswirkung**|**Formatbruch**|
|---|---|---|---|---|---|
|**O0 · Nichts tun** (`MIT OR Apache-2.0`, `OFFLINE_PII_GRACE = 7d`, kein CRA-Meldeprozess)|**Lückenhaft** (kein OEM-Hebel, 7-Tage-Karenz unbelegt, CRA-Frist 11.09.2026 bei Verkauf verpasst)|0 PW|**Hoch** (CRA-Bußgelder bis 15 Mio. € / 2,5 % Umsatz; Art.-5/17-Risiko)|Keine|Nein|
|**O1 · CRA-Triage + RTC/Pre-Open-Sweep ohne 7-Tage-Karenz + Dual-Licensing (AGPLv3 + OEM) mit deutschem UrhG-CLA ab 1.0 (Empfohlen)**|**Hoch** (entspricht Rechtslage Dez. 2026, vorbehaltlich anwaltlicher Prüfung)|~2 PW (+ Anwältin)|Niedrig-Mittel (CLA-Reibung; CRA-Herstellerpflicht ab erstem OEM-Verkauf)|`Regulated` erzwingt RTC/NTS; Boot löscht abgelaufene PII vor Open|Nein|
|**O2 · Reines Open-Core (MIT-Kern + proprietäre Enterprise-Crates)**|**Hoch** (geringere CLA-Reibung im Kern, klarere CRA-Trennung zwischen freiem Kern und kommerziellem Add-on)|~3 PW|Mittel (Wettbewerber nutzen MIT-Kern direkt kommerziell)|Saubere Crate-Grenze nötig|Nein|
|**O3 · Source-Available-Lizenz (SSPL / BSL 1.1)**|**Kontraproduktiv** (nicht OSI-konform, erschwert Behörden-/Kanzlei-Akzeptanz)|~1 PW|Hoch (Adoptionsverlust)|Wie O1|Nein|

#### d) Empfehlung mit Begründung und Verwerfungsgründen

**Empfehlung: Option O1** (mit bewusster Prüfung von **O2**, falls niederschwellige Community-Adoption ohne CLA höher gewichtet wird als AGPLv3-Kopplungsdruck).

  

Vor dem ersten kommerziellen OEM-Angebot sind drei operative Maßnahmen umzusetzen: Erstens richtet die Release-Pipeline den **CRA-Prozess** ein — CycloneDX-1.6-SBOM je Release (`R-7`), `SECURITY.md` + 24h-ENISA-SRP-Triage-Playbook, Ausrichtung des Schwachstellenprozesses an `FprEN 40000-1-3` und explizite vertragliche Festlegung der Support-Periode (Mindestdauer 5 Jahre bzw. erwartete Nutzungsdauer). Zweitens wird **`OFFLINE_PII_GRACE = 7 Tage`** **ersatzlos gestrichen**: `contextra doctor` prüft in `Regulated` eine batteriegepufferte Hardware-RTC (`/sys/class/rtc/rtc0/since_epoch`) oder NTS (`B-852`), `Engine::open()` führt **vor** Freigabe lesender APIs einen verpflichtenden **Pre-Open-Retention-Sweep** aus (sperrt kalendarisch abgelaufene `StandardPii` sofort in `Gated` und reiht `erase` ein), und bei unplausibler/zurückgesprungener Wanduhr (`< last_verified_wall_ms`) sperrt der Store `StandardPii`-Collections **fail-closed**, während `StatutoryLog` (MaschinenVO 1/5 Jahre) konservativ über akkumulierte `CLOCK_BOOTTIME` zählt. Drittens werden das nach deutschem Urheberrecht (§§ 29, 31 UrhG) erstellte CLA, der Lizenzwechsel von `MIT OR Apache-2.0` auf `AGPL-3.0-only OR Commercial` zum 1.0-Release und der transitive `cargo deny` + `cargo-about` `NOTICE`-Export automatisiert.

  

**Verwerfungsgründe:** **O0** birgt akute CRA- und DSGVO-Risiken. **O3** erschwert europäische B2B-/Behörden-Beschaffung.

  

#### e) Umsetzungsskizze für Rust

Betroffene Dateien: **01** (`contextra-types/src/profile.rs`), **07** (`contextra-engine/src/engine.rs`), **08** (`contextra-cli/src/lib.rs`).

  

```rust
// Datei 01/07: Asymmetrischer Offline-Konservatismus ohne unbelegte 7-Tage-Karenz
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WallClockTrust {
    VerifiedRtcOrNts { unix_ms: u64 },
    UnverifiedOrRegressed { last_known_unix_ms: u64 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreOpenRetentionAction {
    Proceed { expired_docs_gated: usize },
    /// Fail-Closed bei fehlender/zurückgesprungener RTC in Regulated (kein 7-Tage-Freilauf).
    LockPiiUntilTimeSync,
}

// Ablauf in Engine::open() (Datei 07) vor Freigabe von CollectionHandle::search/get:
// 1. Vergleiche Clock::now_unix_ms() mit Manifest::last_verified_wall_ms.
// 2. Falls Regulated && unverified/regressed -> PII-Collections in Restricted-Lock sperren.
// 3. Falls verified -> alle StandardPii mit expires_at_unix_ms <= now_unix_ms sofort über
//    ErasureKernel::publish_gate sperren und physischen Purge-Job einreihen.
// 4. StatutoryLog (MaschinenVO 1/5 Jahre) nutzt konservativ nur akkumulierte CLOCK_BOOTTIME.
```

#### f) Abnahmetests

1. **Pre-Open-Retention-Sweep-Test (R1/R2):** `StandardPii`-Dokumente mit `ttl_days = 30` schreiben, Store schließen, injizierte `Clock` um +31 Tage vorstellen, Store öffnen → **erste** **`search()`****/****`get()`** **nach Open liefert 0 Treffer**, `ErasureKernel::open_jobs()` enthält den aktiven Purge-Job.
    
2. **RTC-Ausfall-Fail-Closed-Test (****`Regulated`****):** `Clock` beim Reopen auf `1970-01-01` (`< last_verified_wall_ms`) setzen → `open()` sperrt `StandardPii`-Collections (`ErrorClass::Policy`), **0 Klartext-Ausgaben**; `StatutoryLog`-Mindestfristen werden nicht vorzeitig gelöscht.
    
3. **CRA- & Lizenz-CI-Gate (****`R-7`****):** `cargo deny check` über vollständiges `Cargo.lock` (0 Advisories, 0 verbotene Lizenzen inkl. `CC-BY-NC`/GPLv2-only) + `cargo cyclonedx` erzeugt valide CycloneDX-1.6-SBOM + `NOTICE`-Bündel.
    

#### g) Risiken und Restunsicherheit (zwingende Prüfungsliste für die Fachanwältin)

Folgende Rechtsfragen können technisch nicht entschieden werden und sind vor Release 1.0 zwingend anwaltlich zu klären:

  

1. **CRA-Herstellerstatus bei Dual-Licensing:** Exakte Auslegung von Kommissions-Guidance `C(2026) 5252` zur Grenze zwischen freier AGPLv3-Ausgabe und kommerzieller OEM-Lizenz (ab wann greift Art. 14 genau — ab erstem Pilotvertrag oder bereits ab öffentlicher Preisliste?) sowie Ausgestaltung der 5-Jahres-Supportpflicht.
    
2. **MaschinenVO 2023/1230 & VO (EU) 2026/1744:** Vertragliche Haftungsabgrenzung im OEM-Vertrag für den Fall, dass ein Robotik-Integrator Contextra entgegen `INV-ROB-1` in eine Sicherheitsfunktion einbindet oder adaptive 1.2-Module sicherheitsrelevant schaltet (Anhang I Teil A / Notified Body).
    
3. **DSGVO Art. 17 & Art. 5 Abs. 1 lit. e im Offline-Betrieb:** Rechtliche Bewertung länger stromloser Feldgeräte (z. B. eingelagerte Roboter ohne Netz), zulässiger Wiederanlauf-Löschfristen sowie des Beweiswerts operator-attestierter Ed25519-`DeletionProof`s + TPM2-NV-Crypto-Shredding gegenüber deutschen Landesdatenschutzbeauftragten.
    
4. **Deutsches Urheberrecht & Dual-Licensing-CLA:** Wirksame Formulierung eines deutschen/EU-CLA nach §§ 29, 31 UrhG für die kommerzielle Weiterlizenzierung, Bereinigung/Prüfung bisheriger `MIT OR Apache-2.0`-Commits, Bewertung der `lopdf`-Montserrat-Ausnahme sowie der AGPLv3-§-6-Wirkung auf eingebettete Robotik-OEMs.
    

#### h) Folgen für Backlog und Format

- **Betroffene Backlog-IDs:** Schärft `B-30` (Lizenzwechsel + UrhG-CLA), `B-100` (`RetentionClass` **ohne** `OFFLINE_PII_GRACE = 7 Tage`), `B-852` (`doctor` RTC-/NTS-Gate), `B-1002` (Compliance-E2E). Neu anlegen: **`B-1003`** **(P2: Pre-Open-Retention-Sweep + Fail-Closed-RTC-Sperre in** **`Engine::open`****)** und **`B-1004`** **(P2: CRA-Release-Pipeline mit CycloneDX-1.6-SBOM,** **`cargo-about`** **`NOTICE`****-Export und ENISA-SRP-Playbook)**.
    
- **Format-Bump:** **Keiner** (`last_verified_wall_ms: Option<u64>` passt in `compat_flags` des Manifest V3).
    
- **Reihenfolge:** `B-1004` + Fachanwältin-Mandat sofort parallel zu Welle 1 starten (vor erstem kommerziellen Vertrag); `B-1003` in **Welle 2**.
    

---

## Teil C: Querschnitt

### 1. Abhängigkeitsmatrix und Umsetzung in drei Wellen

|**Problem**|**Blockiert direkt**|**Harte Vorbedingung**|**Welle**|
|---|---|---|---|
|**P1 · Crash & Konsistenz**|P2, P3, P4 (Persistenz)|Keine (sofort starten)|**Welle 1**|
|**P2 (Teil 1) · Dateinamen-Bug (****`B-520`****)**|P2 (Teil 2), P3-Soak|Keine (Tag-1-Fix)|**Welle 1**|
|**P3 · Skalierung, Bloom, Leveled, Stop-Loss**|P2 (Crypto-Shred), P4 (Delta-HNSW), P7|P1 (`DurableFileWitness`), P4 (`B-350` SQ8-RAM)|**Welle 1** (→ **6-Wochen-Stop-Loss-Gate**)|
|**P4 (Teil 1) ·** **`B-250`** **NEON-****`u8`** **&** **`B-350`** **SQ8-RAM**|P3 (RAM-Gate ≤ 384 MiB), P4 (Teil 2)|Keine (parallel zu P1)|**Welle 1**|
|**P5 (Teil 1) ·** **`DocLocks`** **(****`B-706`****), WAL-Thread (****`SW-07`****)**|P1-Soak, P2-Bulk-Erase, P3-Gate|Keine (parallel zu P1)|**Welle 1**|
|**P6 (Teil 1) · CISTEM (****`B-405`****), Gewichte (****`B-713`****)**|P6-Eval, B2B-Beta|Keine (unabhängiger Ring-0/3-Fix)|**Welle 1**|
|**P2 (Teil 2) · FADE,** **`EpochKEK`****/TPM2, Proof, 2-Stufen-Verify**|P7 (Ableitungslöschung), Release 1.0 `Regulated`|Bestanden: **6-Wochen-Stop-Loss-Gate**|**Welle 2**|
|**P4 (Teil 2) · Base/Delta-HNSW-Persistenz, NaviX, MN-RU**|P5 (Anytime-Abbruch), Release 1.0|Stop-Loss-Gate + P4 Teil 1|**Welle 2**|
|**P5 (Teil 2) ·** **`arc-swap`****,** **`ComputePool`****, Abbruch, MCP** **`2026-07-28`**|Release 1.0/1.1 Latenz-Gates|P4 Teil 1 + P5 Teil 1|**Welle 2**|
|**P7 ·** **`B-500`** **`CommitSeq`****-OCC,** **`RelationIndex`** **`c1–c7`**|Release 1.0 Compliance & 1.1 PathRAG|P2 Teil 2 + P5 Teil 1|**Welle 2**|
|**P6 (Teil 2) · N=900 Eval, TMM-CC, Abstention,** **`B-26`** **Reembed**|Release 1.1 Gate B|P4 Teil 2 + P6 Teil 1|**Welle 3**|
|**P8 · Pre-Open-Sweep, CRA-SBOM, Anwältin/CLA**|Kommerzielle OEM-Auslieferung|Parallel Welle 1–2 (vor 1.0-GA)|**Welle 1–3**|

- **Welle 1 (Wochen 1–6 — Kern-Rettung & Stop-Loss-Gate):** P1 (`B-511`, Atomares Manifest V3, `DurableFileWitness`, `incompat_flags`, `B-514`), P2-Sofortfix (`B-520` feste Dateinamen), P3 (`B-522` paginiertes `reload_manifests`, `B-512` `TxBuffer` weg, `B-523` Blocked-Bloom, `B-524` Leveled L1+, `B-43d` Delta-CSG2), P4-RAM/SIMD (`B-250` NEON `vmull_u8`, `B-350` SQ8-only), P5-Kern (`B-706` sortierte `DocLocks` + Shuttle-PCT, `SW-07` WAL-Thread, `SW-13` `Notify`), P6-Sofortfix (`B-405` CISTEM, `B-713` Gewichte). **Hartes Tor am Ende von Woche 6:** Besteht der Eigenbau-LSM `0` LazyFS-Crash-Fehler (3.500 Commits), ≤ 384 MiB RSS und ≤ 1,5 s Kaltstart? Bei Nein: verbindlicher Schwenk des KV-Unterbaus auf `redb` v5.0.1.
    
- **Welle 2 (Wochen 7–12 — Gate A / Release 1.0):** P2-Compliance (`B-300` `EpochKEK`/TPM2-NV, `B-301` Ed25519-Proof + SMT, `B-521` FADE/Bulk-Erase, 2-Stufen-`verify-erased`), P4-Graph (`B-353` Base/Delta-HNSW-Persistenz, `B-354` NaviX + MN-RU), P5-Nebenläufigkeit (`B-712` `arc-swap`, `B-50b` `ComputePool`, `B-45d..g`, `B-802` MCP `2026-07-28`), P7-Compliance (`B-500` `CommitSeq`-OCC, `B-708` `RelationIndex` `c1–c7`), P8 (`B-1003` Pre-Open-Sweep, `B-1004` CRA-SBOM + Anwaltsfreigabe CLA).
    
- **Welle 3 (Release 1.1 — Retrieval-Qualität & Physical AI):** P6-Qualität (`N = 900` DE-Eval, TMM-CC mit query-adaptivem `α`, zweistufiges Abstention-Gate + optionales ONNX-INT8-Reranking, `B-26` Zero-Downtime-Reembed), P7-Kognition (subjekt-partitionierte Stufe-1-Konsolidierung, PathRAG-Freigabe), `contextra-ffi` + ROS-2-Actions.
    

### 2. Gebündelte Format-Erweiterung (P1 + P2 + P3 gemeinsam)

Ein harter Bruch weg von `STORE_FORMAT = 8` ist **nicht** nötig und würde Bestandsdaten unlesbar machen. Eine einzige gemeinsame **`incompat_flags`****-Erweiterung innerhalb von** **`STORE_FORMAT = 8`** bündelt P1, P2 und P3 abwärtslesbar (Altdateien mit `flags = 0` bleiben lesbar und migrieren bei Rollover/Compaction automatisch; ältere Binaries lehnen unbekannte `incompat`-Bits fail-closed mit `UnsupportedStoreVersion` ab):

  

|**Artefakt**|**Bit / Feld**|**Löst**|**Inhalt der Änderung**|
|---|---|---|---|
|**Manifest** **`MFMN`**|`incompat_flags` Bit 0 (`MANIFEST_V3_ATOMIC`)|P1 (`SW-01`, `B-511`), P2 (`B-520`), P3 (`B-524`)|Atomares Snapshot-File (`write→fsync→rename→sync_dir`), Trailer-BLAKE3-256, `compat_flags: u32`, `incompat_flags: u32`, persistente `next_file_id: u64`, `live`-Dateien mit `(level: u8, len: u64, blake3: [u8; 32], subject_bloom: [u8; 64], oldest_tombstone_seq: u64, tombstone_count: u64)`, `dead`-Menge (ersetzt `pending-delete.list`), `last_verified_wall_ms: Option<u64>`.|
|**SSTable V6**|`incompat_flags` Bit 1 (`SST_V6_INTEGRITY_FILTER`)|P1 (`SW-02`, `SW-03`), P3 (`SW-05`)|32-B-BLAKE3 über Trailer+Index+Filter+`max_seq` (`SW-02`), zwingende `KeyManager::seal(&Aad)`-Bindung je Block/Sektion (`SW-03`), dynamisch dimensionierter partitionierter 512-Bit-Blocked-Bloom (`SW-05`), CRC-32C je Datenblock.|
|**WAL** **`MFW5`**|`Mfw5Header::flags` Bits 1–3 (`incompat_flags` Bit 2)|P1 (`SW-11`, `B-515`)|Bit 1 = `CRC32C`, Bit 2 = `wal_segment_epoch: u64` im Header + Prüfsummen-Input (Segment-Recycling), Bit 3 = End-CRC-32C für Frames > 4 KiB.|
|**`CSG2`** **&** **`HNSW V4`**|`compat_flags` Bit 0 / `ANALYZER_VERSION = 3`|P3 (`B-43d`/`B-517`), P4 (`B-353`), P6 (`B-403`)|128-Bit-`analyzer_fingerprint` in Text-`CSG2`, mitpersistierte `MetadataIndex`/`VisTable`/`RelationIndex`-Blobs, aktiver `hnsw_snapshots`-Eintrag (V4 + BLAKE3) im Manifest V3.|

### 3. Liste aller Widersprüche zum Repository

1. **ARM64** **`vdotq_u32`** **unter Rust 1.89.0 (****`B-250`****, Vorbericht):** Das Backlog plant `vdotq_u32` unter gepinntem Rust 1.89.0. _Befund:_ `vdotq_u32` (`stdarch_neon_dotprod`, `#117224`) wurde erst in **Rust 1.98.0** (20.08.2026) stabilisiert; unter Rust 1.89.0 muss `vmull_u8` + `vpadalq_u16` genutzt werden.
    
2. **Dreifacher Fusionsgewichts-Widerspruch (****`SPEC.md`** **vs.** **`search/fusion.rs:14-21`** **vs.** **`contextra-types/src/saos.rs`****):** `SPEC.md` verlangt Text 0,65 / Vektor 0,35; `fusion.rs` setzt Vektor 1,0 / Text 0,65 / Tertiär 0,35; `saos.rs` definiert `DEFAULT_RRF_WEIGHTS = (0.5, 0.325, 0.175)` (verletzt `R-14`). Auflösung: SPEC (0,65 Text / 0,35 Vektor) als einzige Definition in `contextra-types`.
    
3. **Reines Tiered-LSM in** **`SPEC.md`** **§ 5.3 vs.** **`INV-ENOSPC-1`****:** `SPEC.md` § 5.3 legt ein reines Tiered-LSM (`min_sstables_per_tier = 4`, `size_ratio = 4,0`) fest. _Befund:_ Reines Tiered-LSM erzeugt bis zu `O(T)` temporäre Platzverstärkung; erst **L0-Tiered + L1+-Leveled** mit `MAX_FILE_BYTES` sichert `INV-ENOSPC-1` und schnelle Punkt-Reads bei 1M Schlüsseln.
    
4. **ACORN-γ in** **`SPEC.md`** **§ 6.1 vs. Baukosten:** `SPEC.md` plant ACORN-γ (`γ = 2, M_β = 32`) für `Standard`/`Regulated`. _Befund:_ ACORN-γ kostet 8,8×–33,1× Bauzeit; **NaviX** **`adaptive-local`** **+ SQ8-Exact-Crossover (****`2 MiB`** **≈** **`5.000 · 384/d`****)** liefert bessere Latenz ohne Graph-Aufblähung.
    
5. **`B-45f`** **(„Rückkehr spätestens 2 ms nach Frist“) vs. Linux-Scheduler-Realität:** `08_Fassade_Ingest_und_CLI.md` (`B-45f`) fordert ≤ 2 ms Rückkehr nach Fristablauf. _Befund:_ Auf Nicht-RT-Linux (EEVDF, `PREEMPT_VOLUNTARY`) beträgt der Kernel-Jitter 1–50 ms; ≤ 2 ms sind erst unter `PREEMPT_RT` + `isolcpus` seriös zusagbar.
    
6. **`B-500`** **/** **`D-83`** **(Gehashter** **`doc_key`** **im Katalog):** Ein gehashter `doc_key` nach `Purged` bleibt laut WP216 und EuGH C-413/23 P aus Sicht des Verantwortlichen ein Pseudonym. _Auflösung:_ `CommitSeq` als Dokumentversion ersetzt den retainten `doc_key` restlos.
    
7. **`OFFLINE_PII_GRACE = 7 Tage`** **(****`SPEC.md`** **§ 9.2 / Vorbericht):** Hat keine nachweisbare Grundlage in DSGVO, EDPB-Berichten oder Rechtsprechung und wird durch Hardware-RTC + Pre-Open-Sweep + Fail-Closed-Sperre ersetzt.
    
8. **`KdfParams::DEFAULT`** **in** **`contextra-crypto`** **vs.** **`SPEC.md`** **§ 9.1:** Code setzt `p_cost = 1`, SPEC fordert `p = 4` für `Edge`/`Standard`/`Regulated` (`B-302`).
    
9. **`Cargo.toml`****-Lizenz (****`MIT OR Apache-2.0`****) vs. Ziel-Lizenz (****`AGPLv3 + OEM`****) & EU-Regulatorik:** Kommerzielles OEM-Dual-Licensing löst laut Guidance `C(2026) 5252` bereits seit **11.09.2026** die CRA-Herstellerpflicht nach Art. 14 aus; gleichzeitig nimmt VO (EU) 2026/1744 MaschinenVO-Produkte von der direkten KI-VO-Hochrisiko-Anwendung aus (in `SPEC.md` § 9.2 noch nachzuziehen).
    
10. **Abstention-Gate** **`B-6`** **(****`ECE ≤ 0,05, AUROC ≥ 0,80`****) ohne Reranker:** Empirisch auf First-Stage-Signalen bei harten Distraktoren nicht zuverlässig erreichbar — muss in First-Stage- vs. Reranker-Pfad getrennt werden.
    
11. **Eval-Umfang** **`N = 600`** **(****`SPEC`** **/ Vorbericht):** Unter BH-FDR (`α = 0,01`, `σ = 0,15`) nur 75,5 % Power und je 200-Query-Säule nur 47,0 % Power → auf `N = 900` (`3 × 300`) erhöhen.
    

### 4. Offene Punkte, die nur durch Messung auf R0/R1/R2 zu klären sind

|**#**|**Offene Frage**|**Hardware**|**Experimentdesign (Last & Dauer)**|**Messgröße**|**Abbruchkriterium (Go / No-Go)**|
|---|---|---|---|---|---|
|**M1**|**6-Wochen-Stop-Loss-Gate Eigenbau-LSM vs.** **`redb`** **v5.0.1** (P1 + P3)|R1 (NVMe, 9 GB), R2 (Orin NX)|100.000 Chunks × 384d Ingest + 30 min Mix (80 % Search / 15 % Upsert / 5 % Erase) + 300 LazyFS-Crash-Zyklen (≥ 3.500 Commits)|`VmHWM`, `cgroup memory.current`, Kaltstartzeit (s), Crash-Verlustrate|**No-Go (→** **`redb`****):** RSS > 384 MiB oder Kaltstart > 1,5 s oder > 0 Crash-Fehler|
|**M2**|**Allokator-Profil auf ARM64 & x86_64** (`mimalloc` v0.1.52 vs. `glibc` Default vs. `glibc MALLOC_ARENA_MAX=2`) (P3)|R1, R2|3 × 30 min gemischte Multi-Thread-Last (8 Leser, 2 Schreiber, Compaction, fixierte CPU-Frequenz / `jetson_clocks`)|Peak-RSS, steady RSS, Such-p50/p99/p99.9, Minor Page Faults|**No-Go für** **`mimalloc`****:** p99 > +10 % oder RSS > +15 % gegenüber `glibc MALLOC_ARENA_MAX=2`|
|**M3**|**ARM64 NEON** **`vmull_u8`****+****`vpadalq_u16`** **Speedup & exakter SQ8-Crossover** **`K*`** (P4)|R0 (eMMC), R1, R2|100k × 384d + 100k × 768d `bge-m3`-Vektoren; 500 Queries × Selektivitäten `{0,1 %, 0,5 %, 1 %, 5 %, 10 %, 50 %}` (unkorreliert & antikorreliert)|QPS, p95/p99 Latenz, Recall@10, Bit-Identität vs. Skalar|**Go:** 0 Bit Abweichung, Speedup ≥ 4×, Recall@10 ≥ 0,95 überall (1,00 ≤ K*)|
|**M4**|**Reale** **`O_DIRECT`****-****`f32`****-Rescoring-p99 auf NVMe vs. eMMC** (P4)|R0 (eMMC), R1, R2 (NVMe)|5.000 Batches à `30 × 4 KiB` zufällige `O_DIRECT`-`pread`s aus 200-MiB-`CSG2` nach `POSIX_FADV_DONTNEED` bei 10 MB/s Hintergrund-Schreiblast|`HdrHistogram` Batch-p50/p95/p99 (ms)|**Regelbestätigung:** NVMe p99 ≤ 3 ms (Rescore an), eMMC p99 > 15 ms (Rescore auf R0/L1 aus)|
|**M5**|**Scheduler-Tail-Latenz &** **`DEADLINE_CHECK_STRIDE`** **unter CUDA-/I/O-Last** (P5)|R2 (Jetson Orin NX)|30 min (90.000 L1-Samples): 50 QPS L1 (20 ms) + 10 QPS L2 (100 ms) + 200 Hz `try_observe` + parallele GPU-/`stress-ng`-Last; Standard-L4T vs. `isolcpus` vs. `PREEMPT_RT`|`rtla timerlat` max µs, CO-korrigierte L1-Fristüberschreitung p99/p99.9|**Go (Standard-L4T):** p99-Überschreitung ≤ 5 ms; **Go (****`PREEMPT_RT`****):** ≤ 2 ms|
|**M6**|**TPM-2.0-NV- / eMMC-RPMB-****`EpochKEK`****-Rotationslatenz & FADE-WA** (P2)|R0 (RPMB), R1/R2 (TPM2)|1.000 `erase_subject`-Batches unter 100k-Korpus; 7-Tage-Stress-Replay mit 2 % Deletes|Rotations-p99 (ms), physische Bytes / logische Bytes (`WA`), NV-Zyklen/Tag|**Go:** `WA`-Aufschlag ≤ +25 %, Rotation ≤ 50 ms, hochgerechnete NV-Zyklen < 10 % Herstellerlimit über 5 Jahre|
|**M7**|**Deutsches 900-Query-Retrieval, CISTEM vs. Savoy, TMM-CC** **`α`** **& ONNX-INT8-Reranker** (P6)|R1, R2|900 Queries (`3 × 300`: GerDaLIR/GerLeRB, MIRACL-de, Domain/IDs) + 200 Unanswerables; BM25-only, Dense (`bge-m3`), RRF 0,65/0,35, TMM-CC, `mmarco-mMiniLMv2` INT8 Top-25|nDCG@10 (100k-Permutationstest + BH-FDR), ECE, Abstention-AUROC, CPU-Rerank p95 (ms)|**Go:** Hybrid +0,02 nDCG@10 (`q < 0,05`), First-Stage `AUROC ≥ 0,75`, Reranker `AUROC ≥ 0,82` & p95 ≤ 100 ms|

---

## Teil D: Quellenverzeichnis

Alle Web-Quellen wurden am **17. Dezember 2026** abgerufen bzw. auf ihren Stand zum 17. Dezember 2026 geprüft; die inline im Text angegebenen `[cite: n]`-Verweise ordnen jeden Beleg eindeutig dem zugehörigen Quellauszug zu.

1. Alagappan, R., Ganesan, A., Lee, E., Albarghouthi, A., Chidambaram, V., Arpaci-Dusseau, A. C., & Arpaci-Dusseau, R. H. (2018). _Protocol-Aware Recovery for Consensus-Based Storage_. USENIX FAST '18 (Best Paper). [https://www.usenix.org/conference/fast18/presentation/alagappan](https://www.usenix.org/conference/fast18/presentation/alagappan) (Abruf: 17.12.2026)
    
2. Meta / RocksDB Team. _WAL Recovery Modes & MANIFEST Documentation_. [https://github.com/meta/rocksdb/wiki/WAL-Recovery-Modes](https://github.com/meta/rocksdb/wiki/WAL-Recovery-Modes) und [https://github.com/facebook/rocksdb/wiki/MANIFEST/222c56172491b84d065db732d8699ad7a790deff](https://github.com/facebook/rocksdb/wiki/MANIFEST/222c56172491b84d065db732d8699ad7a790deff) (Abruf: 17.12.2026)
    
3. LevelDB Issue `#1315` (`db/log_reader.cc`) & SQLite Consortium (_Write-Ahead Logging_ & Release 3.55.0 Changelog, 07.12.2026). [https://github.com/google/leveldb/issues/1315](https://github.com/google/leveldb/issues/1315), [https://www.sqlite.org/wal.html](https://www.sqlite.org/wal.html) und [https://www.sqlite.org/changes.html](https://www.sqlite.org/changes.html) (Abruf: 17.12.2026)
    
4. etcd Data Corruption Guide & TigerBeetle (_Safety, Protocol-Aware DST 20.08.2026, VSR & VOPR_). [https://etcd.io/docs/v3.7/op-guide/data_corruption/](https://etcd.io/docs/v3.7/op-guide/data_corruption/), [https://docs.tigerbeetle.com/concepts/safety/](https://docs.tigerbeetle.com/concepts/safety/), [https://tigerbeetle.com/blog/2026-08-20-protocol-aware-dst](https://tigerbeetle.com/blog/2026-08-20-protocol-aware-dst) und [https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/internals/vsr.md](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/internals/vsr.md) (Abruf: 17.12.2026)
    
5. Pillai, T. S., Chidambaram, V., Alagappan, R., Al-Kiswany, S., Arpaci-Dusseau, A. C., & Arpaci-Dusseau, R. H. (2014). _All File Systems Are Not Created Equal: On the Complexity of Crafting Crash-Consistent Applications_. USENIX OSDI '14. [https://www.usenix.org/conference/osdi14/technical-sessions/presentation/pillai](https://www.usenix.org/conference/osdi14/technical-sessions/presentation/pillai) (Abruf: 17.12.2026)
    
6. Mohan, J., Martinez, A., Ponnapalli, S., Raju, P., & Chidambaram, V. (2018). _Finding Crash-Consistency Bugs with Bounded Black-Box Crash Testing (CrashMonkey & ACE)_. USENIX OSDI '18. [https://www.usenix.org/conference/osdi18/presentation/mohan](https://www.usenix.org/conference/osdi18/presentation/mohan) (Abruf: 17.12.2026)
    
7. Linux Kernel Documentation (`ext4`, `dm-flakey`, `dm-log-writes`, `errseq_t` bis 6.18/7.2). [https://www.kernel.org/doc/html/v5.4/admin-guide/ext4.html](https://www.kernel.org/doc/html/v5.4/admin-guide/ext4.html), [https://docs.kernel.org/admin-guide/device-mapper/dm-flakey.html](https://docs.kernel.org/admin-guide/device-mapper/dm-flakey.html), [https://docs.kernel.org/admin-guide/device-mapper/log-writes.html](https://docs.kernel.org/admin-guide/device-mapper/log-writes.html) und [https://www.kernel.org/pub/linux/kernel/v6.x/ChangeLog-6.18.50](https://www.kernel.org/pub/linux/kernel/v6.x/ChangeLog-6.18.50) (Abruf: 17.12.2026)
    
8. Rebello, A., Patel, Y., Alagappan, R., Arpaci-Dusseau, A. C., & Arpaci-Dusseau, R. H. (2020/2021). _Can Applications Recover from fsync Failures?_ USENIX ATC '20 / ACM TOS 17(2). [https://www.usenix.org/conference/atc20/presentation/rebello](https://www.usenix.org/conference/atc20/presentation/rebello) (Abruf: 17.12.2026)
    
9. Ramos, M., Azevedo, J., Kingsbury, K., Pereira, J., Esteves, T., Macedo, R., & Paulo, J. (2024). _When Amnesia Strikes: Understanding and Reproducing Data Loss Bugs with Fault Injection (LazyFS)_. PVLDB 17(11). [https://www.researchgate.net/publication/383578399_When_Amnesia_Strikes_Understanding_and_Reproducing_Data_Loss_Bugs_with_Fault_Injection](https://www.researchgate.net/publication/383578399_When_Amnesia_Strikes_Understanding_and_Reproducing_Data_Loss_Bugs_with_Fault_Injection) (Abruf: 17.12.2026)
    
10. Koopman, P. (2002). _32-Bit Cyclic Redundancy Codes for Internet Applications_. IEEE DSN '02. [https://users.ece.cmu.edu/~koopman/networks/dsn02/dsn02_koopman.pdf](https://users.ece.cmu.edu/~koopman/networks/dsn02/dsn02_koopman.pdf) sowie `crc-fast` v1.2.1, `crc32c`, BLAKE3, xxHash: [https://crates.io/crates/crc-fast/1.2.1](https://crates.io/crates/crc-fast/1.2.1), [https://github.com/zowens/crc32c](https://github.com/zowens/crc32c), [https://github.com/BLAKE3-team/BLAKE3](https://github.com/BLAKE3-team/BLAKE3), [https://github.com/cyan4973/xxhash](https://github.com/cyan4973/xxhash) (Abruf: 17.12.2026)
    
11. Sarkar, S., Papon, T. I., Staratzis, D., & Athanassoulis, M. (2020). _Lethe: A Tunable Delete-Aware LSM Engine_. ACM SIGMOD '20. [https://subhadeep.net/assets/fulltext/Lethe_A_Tunable_Delete-Aware_LSM_Engine.pdf](https://subhadeep.net/assets/fulltext/Lethe_A_Tunable_Delete-Aware_LSM_Engine.pdf) (Abruf: 17.12.2026)
    
12. RocksDB `CompactOnDeletionCollector`, TiKV, Cassandra, ScyllaDB & FoundationDB Compaction Docs. [https://github.com/facebook/rocksdb/blob/main/include/rocksdb/utilities/table_properties_collectors.h](https://github.com/facebook/rocksdb/blob/main/include/rocksdb/utilities/table_properties_collectors.h), [https://tikv.org/deep-dive/key-value-engine/rocksdb/](https://tikv.org/deep-dive/key-value-engine/rocksdb/), [https://cassandra.apache.org/doc/4.1/cassandra/operating/compaction/index.html](https://cassandra.apache.org/doc/4.1/cassandra/operating/compaction/index.html), [https://docs.scylladb.com/manual/branch-2026.4/cql/compaction.md](https://docs.scylladb.com/manual/branch-2026.4/cql/compaction.md) und [https://apple.github.io/foundationdb/configuration.html](https://apple.github.io/foundationdb/configuration.html) (Abruf: 17.12.2026)
    
13. Wei, M., Grupp, L. M., Spada, F. E., & Swanson, S. (2011). _Reliably Erasing Data From Flash-Based Solid State Drives_ (USENIX FAST '11) & Univ. Amsterdam _Experimental Evaluation of e.MMC Data Recovery_. [https://www.usenix.org/event/fast11/tech/full_papers/Wei.pdf](https://www.usenix.org/event/fast11/tech/full_papers/Wei.pdf) und [https://pure.uva.nl/ws/files/117732461/Experimental_Evaluation_of_e.MMC_Data_Recovery.pdf](https://pure.uva.nl/ws/files/117732461/Experimental_Evaluation_of_e.MMC_Data_Recovery.pdf) (Abruf: 17.12.2026)
    
14. NIST (26. September 2025). _Special Publication 800-88 Revision 2: Guidelines for Media Sanitization_ & NVMe/ATA Sanitize Referenz. [https://csrc.nist.gov/pubs/sp/800/88/r2/final](https://csrc.nist.gov/pubs/sp/800/88/r2/final) und [https://safeguard.sh/resources/blog/nvme-and-ata-sanitize-commands-explained-crypto-erase-block-erase-and-overwrite](https://safeguard.sh/resources/blog/nvme-and-ata-sanitize-commands-explained-crypto-erase-block-erase-and-overwrite) (Abruf: 17.12.2026)
    
15. Trusted Computing Group (Dez. 2024). _TPM 2.0 Library Specification v1.84_; SkyHigh Memory _eMMC RPMB_; EMFI-Studie (`arXiv:2511.22340`, Nov. 2025); Halderman et al. (_Cold Boot Attacks_, USENIX Security '08). [https://cdn.trustedcomputinggroup.org/production/Trusted_Platform_Module_2_0_Library_Part_3_Version_184_pub_2337d80b91.pdf](https://cdn.trustedcomputinggroup.org/production/Trusted_Platform_Module_2_0_Library_Part_3_Version_184_pub_2337d80b91.pdf), [http://www.skyhighmemory.com/download/applicationNotes/Understanding%20and%20Using%20eMMC%20RPMB.pdf](http://www.skyhighmemory.com/download/applicationNotes/Understanding%20and%20Using%20eMMC%20RPMB.pdf), [https://arxiv.org/html/2511.22340v1](https://arxiv.org/html/2511.22340v1) und [https://www.usenix.org/event/sec08/tech/full_papers/halderman/halderman.pdf](https://www.usenix.org/event/sec08/tech/full_papers/halderman/halderman.pdf) (Abruf: 17.12.2026)
    
16. EDPB (10. Februar 2026). _Coordinated Enforcement Action 2025 Report on the Right to Erasure_ (Audit-Zusammenfassung); BSI `CON.6`; RFC 9162 & Sparse Merkle Tree Proof-of-Absence. [https://jetico.com/blog/what-the-edpbs-right-to-erasure-report-reveals-about-where-organizations-still-struggle/](https://jetico.com/blog/what-the-edpbs-right-to-erasure-report-reveals-about-where-organizations-still-struggle/), [https://recyclwerk.de/datenloeschung-it-hardware](https://recyclwerk.de/datenloeschung-it-hardware) und [https://www.ndss-symposium.org/wp-content/uploads/2017/09/12_2_1.pdf](https://www.ndss-symposium.org/wp-content/uploads/2017/09/12_2_1.pdf) (Abruf: 17.12.2026)
    
17. Eingebettete Storage-Engines (Stand Dez. 2026): `redb` v5.0.1 ([https://crates.io/crates/redb](https://crates.io/crates/redb)), `Fjall` v3.1.13 ([https://fjall-rs.github.io/post/fjall-3/](https://fjall-rs.github.io/post/fjall-3/)), `sqlite-vec` v0.1.7 ([https://github.com/asg017/sqlite-vec/releases](https://github.com/asg017/sqlite-vec/releases)), SQLite FTS5 GHSA-gr85-mf7f-6pq7 ([https://github.com/advisories/GHSA-gr85-mf7f-6pq7](https://github.com/advisories/GHSA-gr85-mf7f-6pq7)), `rocksdb` v0.25.0 ([https://crates.io/crates/rocksdb](https://crates.io/crates/rocksdb)), `lancedb` v0.42.1 ([https://crates.io/categories/database-implementations?page=3](https://crates.io/categories/database-implementations?page=3)), `tantivy` v0.27.0 ([https://github.com/quickwit-oss/tantivy](https://github.com/quickwit-oss/tantivy)), `usearch` v2.26.6 ([https://crates.io/crates/usearch](https://crates.io/crates/usearch)) (Abruf: 17.12.2026)
    
18. Graf, T. M., & Lemire, D. (2022). _Binary Fuse Filters_ (ACM JEA 27); Dillinger, P., & Walzer, S. (2021). _Ribbon Filter_; `xorf` v0.13.0. [https://www.researchgate.net/publication/366724463_Binary_Fuse_Filters_Fast_and_Smaller_Than_Xor_Filters](https://www.researchgate.net/publication/366724463_Binary_Fuse_Filters_Fast_and_Smaller_Than_Xor_Filters), [https://rocksdb.org/blog/2021/12/29/ribbon-filter.html](https://rocksdb.org/blog/2021/12/29/ribbon-filter.html) und [https://crates.io/crates/xorf/versions](https://crates.io/crates/xorf/versions) (Abruf: 17.12.2026)
    
19. Leijen, D., Zorn, B., & de Moura, L. (2019/2026). _mimalloc_ (MSR-TR-2019-18; v3.7.2 am 30.11.2026; Crate v0.1.52) & Rust-Allokator-Analysen (2026). [https://github.com/microsoft/mimalloc](https://github.com/microsoft/mimalloc), [https://www.microsoft.com/en-us/research/blog/mimalloc-a-high-performance-scalable-memory-allocator-for-the-modern-era/](https://www.microsoft.com/en-us/research/blog/mimalloc-a-high-performance-scalable-memory-allocator-for-the-modern-era/) und [https://www.kunalganglani.com/blog/rust-allocator-jemalloc-mimalloc-tcmalloc](https://www.kunalganglani.com/blog/rust-allocator-jemalloc-mimalloc-tcmalloc) (Abruf: 17.12.2026)
    
20. Rust Release Notes & `stdarch`: Rust 1.89.0 (07.08.2025, [https://blog.rust-lang.org/2025/08/07/Rust-1.89.0/](https://blog.rust-lang.org/2025/08/07/Rust-1.89.0/)), Rust 1.98.0 / 1.98.1 (Aug./Sept. 2026, [https://releases.rs/docs/1.98.0/](https://releases.rs/docs/1.98.0/), [https://blog.rust-lang.org/2026/09/03/Rust-1.98.1/](https://blog.rust-lang.org/2026/09/03/Rust-1.98.1/)), `core::arch::aarch64::vdotq_u32` ([https://doc.rust-lang.org/core/arch/aarch64/fn.vdotq_u32.html](https://doc.rust-lang.org/core/arch/aarch64/fn.vdotq_u32.html)) & Issue `#117224` ([https://github.com/rust-lang/rust/issues/117224](https://github.com/rust-lang/rust/issues/117224)) (Abruf: 17.12.2026)
    
21. Gefilterte ANN & HNSW-Lebenszyklus: Patel et al. (_ACORN_, SIGMOD '24, [https://arxiv.org/html/2403.04871v1](https://arxiv.org/html/2403.04871v1)); Sehgal et al. (_NaviX_, PVLDB 18(11), 2025, [https://www.vldb.org/pvldb/vol18/p4438-sehgal.pdf](https://www.vldb.org/pvldb/vol18/p4438-sehgal.pdf)); RACORN ([https://github.com/naver/racorn](https://github.com/naver/racorn)); Filtered-DiskANN (WWW '23, [https://harsha-simhadri.org/pubs/Filtered-DiskANN23.pdf](https://harsha-simhadri.org/pubs/Filtered-DiskANN23.pdf)); Qdrant ACORN-Benchmark (v1.18.2, 07.08.2026, [https://qdrant.tech/articles/filtered-vector-search-acorn/](https://qdrant.tech/articles/filtered-vector-search-acorn/)) & Quantization ([https://qdrant.tech/quantization/](https://qdrant.tech/quantization/)); Xiao et al. (_MN-RU_, `arXiv:2407.07871`, 2024, [https://arxiv.org/abs/2407.07871](https://arxiv.org/abs/2407.07871)); PRO-HNSW (ICDE '26, [https://www.computer.org/csdl/proceedings-article/icde/2026/836500a405/2iThk8ndV6w](https://www.computer.org/csdl/proceedings-article/icde/2026/836500a405/2iThk8ndV6w)); Elastic HNSW Merging (06.04.2025, [https://www.elastic.co/search-labs/blog/hnsw-graphs-speed-up-merging](https://www.elastic.co/search-labs/blog/hnsw-graphs-speed-up-merging)); Vespa HNSW ([https://docs.vespa.ai/en/querying/approximate-nn-hnsw.html](https://docs.vespa.ai/en/querying/approximate-nn-hnsw.html)) (Abruf: 17.12.2026)
    
22. Nebenläufigkeit, Linux RT, `io_uring` & MCP `2026-07-28`: `arc-swap` v1.9.5 ([https://github.com/vorner/arc-swap](https://github.com/vorner/arc-swap)); AWS Shuttle ([https://github.com/awslabs/shuttle](https://github.com/awslabs/shuttle)); `tracing-mutex` v0.3.3 ([https://crates.io/crates/tracing-mutex](https://crates.io/crates/tracing-mutex)); Vespa Soft/ANN Timeout ([https://docs.vespa.ai/en/performance/graceful-degradation.html](https://docs.vespa.ai/en/performance/graceful-degradation.html)); Linux EEVDF / `PREEMPT_RT` ([https://realtime-linux.org/getting-started-with-preempt_rt-guide/](https://realtime-linux.org/getting-started-with-preempt_rt-guide/)); Jetson JetPack/L4T Matrix ([https://www.curvereality.com/docs/check-jetpack-version](https://www.curvereality.com/docs/check-jetpack-version)); Docker `io_uring` (`moby#54371`, [https://github.com/moby/moby/issues/54371](https://github.com/moby/moby/issues/54371)) & `CVE-2026-43174` ([https://www.sentinelone.com/vulnerability-database/cve-2026-43174/](https://www.sentinelone.com/vulnerability-database/cve-2026-43174/)); MCP Spec `2026-07-28` ([https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/stdio](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/stdio), [https://modelcontextprotocol.io/specification/2026-07-28/basic/patterns/cancellation](https://modelcontextprotocol.io/specification/2026-07-28/basic/patterns/cancellation), [https://modelcontextprotocol.io/specification/2026-07-28/basic/patterns/progress](https://modelcontextprotocol.io/specification/2026-07-28/basic/patterns/progress)) (Abruf: 17.12.2026)
    
23. Deutsches Retrieval, Fusion, Eval & Migration: Weißweiler & Fraser (_CISTEM_, 2018, [https://github.com/LeonieWeissweiler/CISTEM](https://github.com/LeonieWeissweiler/CISTEM)); Savoy (ACM SAC '06, [https://www.researchgate.net/publication/40646150_Light_stemming_approach_for_the_French_Portuguese_German_and_Hungarian_languages](https://www.researchgate.net/publication/40646150_Light_stemming_approach_for_the_French_Portuguese_German_and_Hungarian_languages)); Apache Lucene `GermanNormalizationFilter` ([https://lucene.apache.org/core/6_6_1/analyzers-common/org/apache/lucene/analysis/de/GermanNormalizationFilter.html](https://lucene.apache.org/core/6_6_1/analyzers-common/org/apache/lucene/analysis/de/GermanNormalizationFilter.html)); Braschler & Ripplinger (IR Journal 2004, [https://www.researchgate.net/publication/220479830_How_Effective_is_Stemming_and_Decompounding_for_German_Text_Retrieval](https://www.researchgate.net/publication/220479830_How_Effective_is_Stemming_and_Decompounding_for_German_Text_Retrieval)); Bruch, Gai & Ingber (ACM TOIS 2023, [https://arxiv.org/abs/2210.11934](https://arxiv.org/abs/2210.11934)); Louis et al. (`arXiv:2409.01357`, Sept. 2024, [https://arxiv.org/pdf/2409.01357](https://arxiv.org/pdf/2409.01357)); Smucker, Allan & Carterette (CIKM '07, [https://ciir-publications.cs.umass.edu/getpdf.php?id=744](https://ciir-publications.cs.umass.edu/getpdf.php?id=744)); GerDaLIR ([https://github.com/lavis-nlp/GerDaLIR](https://github.com/lavis-nlp/GerDaLIR)); GerLeRB (RVI 2025, [https://dl.gi.de/items/7700fa68-8937-43ff-acd6-6a6d3846cc95](https://dl.gi.de/items/7700fa68-8937-43ff-acd6-6a6d3846cc95)); MIRACL ([https://project-miracl.github.io/](https://project-miracl.github.io/)); GermanQuAD ([https://huggingface.co/datasets/deepset/germanquad](https://huggingface.co/datasets/deepset/germanquad)); Angelopoulos et al. (_Conformal Risk Control_, ICLR '24, [https://arxiv.org/html/2611.40954v1](https://arxiv.org/html/2611.40954v1)); Qdrant Zero-Downtime Migration ([https://qdrant.tech/documentation/tutorials-operations/embedding-model-migration/](https://qdrant.tech/documentation/tutorials-operations/embedding-model-migration/)) (Abruf: 17.12.2026)
    
24. Datenschutz, Abgeleitete Daten & GraphRAG: EDPB _Opinion 28/2024_ (17.12.2024, [https://europeanlawblog.eu/zh4uxsfq/](https://europeanlawblog.eu/zh4uxsfq/)); EuGH C-413/23 P _EDPS v SRB_ (04.09.2025, [https://curia.europa.eu/jcms/upload/docs/application/pdf/2025-09/cp250107en.pdf](https://curia.europa.eu/jcms/upload/docs/application/pdf/2025-09/cp250107en.pdf)); Morris et al. (_Vec2Text_, EMNLP '23, [https://aclanthology.org/2023.emnlp-main.765.pdf](https://aclanthology.org/2023.emnlp-main.765.pdf)); Chakraborttii et al. (_Ghost Vectors_, `arXiv:2606.18497`, 16.06.2026, [https://arxiv.org/pdf/2606.18497](https://arxiv.org/pdf/2606.18497)); PathRAG (`arXiv:2502.14902`, Feb. 2025, [https://arxiv.org/abs/2502.14902](https://arxiv.org/abs/2502.14902)); HippoRAG 2 (`arXiv:2502.14802`, 2025, [https://arxiv.org/html/2502.14802v2](https://arxiv.org/html/2502.14802v2)); GraphRAG vs. LightRAG vs. LazyGraphRAG Kostenanalyse (Okt. 2026, [https://www.beri.net/article/graphrag-vs-vector-rag-indexing-query-cost-lightrag-lazygraphrag-2026](https://www.beri.net/article/graphrag-vs-vector-rag-indexing-query-cost-lightrag-lazygraphrag-2026)) (Abruf: 17.12.2026)
    
25. EU-Regulatorik & Dual-Licensing (Primärtexte EUR-Lex & EU-Kommission, Stand 17.12.2026): Cyber Resilience Act VO (EU) 2024/2847 ([https://eur-lex.europa.eu/eli/reg/2024/2847/oj/eng](https://eur-lex.europa.eu/eli/reg/2024/2847/oj/eng)), CRA Reporting (23.11.2026, [https://digital-strategy.ec.europa.eu/en/policies/cra-reporting](https://digital-strategy.ec.europa.eu/en/policies/cra-reporting)), CRA Guidance `C(2026) 5252` (27.07.2026, [https://digital-strategy.ec.europa.eu/en/library/commission-publishes-new-guidance-support-timely-cyber-resilience-act-implementation](https://digital-strategy.ec.europa.eu/en/library/commission-publishes-new-guidance-support-timely-cyber-resilience-act-implementation)), CRA-Normenstatus `EN 40000-1-x` (04.12.2026, [https://craevidence.com/cra-compliance/harmonised-standards-status](https://craevidence.com/cra-compliance/harmonised-standards-status)), Maschinenverordnung VO (EU) 2023/1230 ([https://eur-lex.europa.eu/legal-content/EN/TXT/PDF/?uri=CELEX:32023R1230](https://eur-lex.europa.eu/legal-content/EN/TXT/PDF/?uri=CELEX:32023R1230)), Digital Omnibus on AI VO (EU) 2026/1744 (in Kraft 27.07.2026, [https://eur-lex.europa.eu/legal-content/DE/ALL/?uri=CELEX:32026R1744](https://eur-lex.europa.eu/legal-content/DE/ALL/?uri=CELEX:32026R1744)) & EU-Rat (29.06.2026, [https://www.consilium.europa.eu/en/press/press-releases/2026/06/29/artificial-intelligence-council-gives-final-green-light-to-simplify-and-streamline-rules/](https://www.consilium.europa.eu/en/press/press-releases/2026/06/29/artificial-intelligence-council-gives-final-green-light-to-simplify-and-streamline-rules/)), OSI Dual-Licensing ([https://opensource.org/education/whats-dual-licensing](https://opensource.org/education/whats-dual-licensing)) (Abruf: 17.12.2026)