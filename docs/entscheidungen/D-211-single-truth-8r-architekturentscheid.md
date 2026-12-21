# D-211 — Speicherkern-Entscheidung: `O7 — Single-Truth-8R` mit VoI-gegatetem Stufenpfad

**Status:** Angenommen 2026-12-21 (finaler Architekturentscheid für Release 1.0) · **Code-Basis:** `HEAD 82611d4e0` (`STORE_FORMAT = 8`) · **Ergänzt / Revidiert:** `D-207` (§1.1, §1.5, §2.1), `D-208` (§2.2), `D-210` (§1), `D-196`, `D-203` · **Technische Implementierungsspezifikation:** [`docs/SPEC-IMPL-8R.md`](../SPEC-IMPL-8R.md) · **SPEC:** §1, §2.4, §2.5, §4, §5, §9, §10, Anhang A

## Kontext

Die bisherige Entscheidungsregel in `D-207 §1.5` stellte den Speicherkern vor eine künstliche binäre Wahl: unreduziertes Format 8 samt `CSG2`/`ACT7`-Doppelpersistenz härten (`O1` / `F1`) oder einen vollständigen Neubau als Format 9S (`O2` / `kern9`, 14.780 geplante Prod-LoC, heute 0 Zeilen gebaut) beginnen. Ein unabhängiges Architektur-Gutachten prüfte sieben Optionen (`O1`–`O7`) gegen elf normative Kill-Kriterien (`K-01` bis `K-11`), gewichtete Bewertungsachsen (Datensicherheit 25 %, Löschkonformität 20 %, Zielwerte 15 %, Solo-Aufwand 15 %, Wartbarkeit 10 %, Betrieb/ARM64 10 %, Lizenz 5 %) sowie Sensitivitäts- und Stressszenarien.

**Befund:**
1. Alle neun geprüften Fremd-Engines (`O4`: `fjall`/`lsm-tree`, `redb`, `SQLite`+FTS5+`sqlite-vec`, `RocksDB`, `LMDB`/`heed`, `libmdbx`, `SlateDB`, `sled`, `WiredTiger`) scheitern unheilbar an harten Kill-Kriterien (`K-01` Rust `1.89.0`, `K-03` `0 unsafe` im Store, `K-06` `O_DIRECT` ohne `mmap`, `K-07` `verify-erased` / Art. 17 DSGVO, `K-11` OEM-Dual-Licensing).
2. Rund 85 % der heute verfehlten Produktzielwerte (RAM `−146,5 MiB` via `FlatIndex::new_sq8_only`, Clean-Open via flache Index-Snapshots `B-43e`, HNSW-Settle via `SegmentedHnswCell` auf `ComputePool` L2, `subjects.kdb`) sind **formatunabhängig** (`D-208 §2.2`).
3. Die realen strukturellen Defekte von Format 8 (`B-511`-Manifest/Segment-Split-Brain, `O(N)`-`CSG2`-Rewrite in `purge_segments.rs::plan()`, Doppelflush-WA) stammen spezifisch aus der **Doppelpersistenz (`CSG2` + `ACT7` neben `SSTable V5`)**, nicht aus `MFW5` oder `SSTable V5` selbst.
4. `O2` (Neubau Format 9S) erfordert realistisch 28–47 Solo-Personenwochen (erwarteter Aufwand inkl. 40-%-Welle-1-Stop-Loss-Risiko `37,2 PW`), und Format-9S-Annahmen zu Linux-Kernel-Flags (`RWF_DONTCACHE` ≥ 6.14, `RWF_ATOMIC` ≥ 6.11, `FALLOC_FL_WRITE_ZEROES` ≥ 6.17) kollidieren mit JetPack 6.x (Linux 5.15) und JetPack 7.x (Linux 6.8) auf Jetson Orin NX (`R2`).

## Entscheidung

**Gewählte Zielarchitektur für Release 1.0: `O7 — Single-Truth-8R` mit VoI-gegatetem Stufenpfad** (Gesamtbewertung 83,8 % vor `O2` 78,6 %, robust gegen jede isolierte ±50-%-Gewichtsverschiebung; erwarteter Solo-Aufwand 15–24 PW, risikoadjustiert 19,8 PW statt 37,2–37,7 PW).

### 1. Kernarchitektur `Single-Truth-8R` (`STORE_FORMAT = 8`, `CURRENT_MANIFEST_VERSION = 3`)

1. **Einzige Wahrheit:** `MFW5`-WAL und `SSTable V5` bilden die alleinige autoritative Datenwahrheit (`STORE_FORMAT = 8`, `MANIFEST` v3 mit Pflicht-Flag `INCOMPAT_SINGLE_TRUTH_8R = 0x0001`). `CSG2`-Segmente (`csg2.rs`, `segment_merge.rs`, `purge_segments.rs`, `segments.rs`) und `ACT7` (`catalog_state.rs`) werden im `D-194`-Dreischritt ersatzlos aus der Wahrheitsschicht entfernt.
2. **PII-freier SST-KV-Katalog (`B-500`):** Systemmetadaten, Collections, Quellenstatus, verschlüsselte `DocumentManifest`s (`keyed_doc_hash`, 0 Klartext-`DocKey`), `ChunkRecord`s und Sichtbarkeits-Einträge liegen als geordnete KV-Präfixe (`0x01`–`0x06`) direkt in `SSTable V5`.
3. **Atomares `MANIFEST` v3 & `DurableFileWitness`:** Atomarer Rollover über `MANIFEST.{gen:016x}.tmp -> pwrite -> fdatasync -> rename -> sync_dir`, `BLAKE3`-Digests je SSTable, Compile-Time-`DurableFileWitness` (`INV-PUB-1`) und striktes `fsyncgate` (`Poisoned` nach `EIO`, Heilung nur über `reload_cold()` mit verifiziertem `O_DIRECT`).
4. **Ersetzbarer `IndexCache` (`Kind 4`) mit `Z-9`-Sichtklassentrennung:** `MandatorySync` (`VisTable`, `MetadataIndex`, `RelationIndex`) wird bei Cache-Miss synchron vor dem ersten Treffer aus einem einzelnen `BorrowingScan` rekonstruiert; `RankingAsync` (`Text`, `Vector`) baut asynchron auf `ComputePool` L2 nach. Such-Snapshots klammern strikt auf `min(snapshot.seq(), engine_applied_seq)`.
5. **Zweistufiges Löschen (`K-07`, `D-203`):** `O(1)`-`Subject-DEK`-`CryptoShred` in `keys/subjects.kdb` (2-Slot-Ping-Pong, 3-Phasen-Epochen-Rotation, `Hold-DEK` für `LegalHold`, Ed25519-`DeletionProofV4`) **plus** Lethe/FADE-Tombstone-Compaction auf `SSTable V5` (`FADE1`-Trailer + 10-Bit-Blocked-`subject_bloom`, `MAX_FILE_BYTES = 4/16/64 MiB`, `ERASE_RESERVE_MIN = 20/72/264 MiB`) **plus** `IndexCache`-Abwurf und zweistufiges `verify-erased`.
6. **Synchroner `0-tokio`-Speicherkern (`K-04`, `K-05`, `K-06`):** Dedizierter `std::thread`-`CommitActor` (`ctx-commit`, Spuren `P0`–`P3`, `AdaptiveBatchPolicy`) mit `0-unsafe`-`CommitTicket` (`wait` + `core::future::Future`), gedrosselter `MaintActor` (`ctx-maint`), Compile-Time-`RankedMutex<T, RANK>` + `LockScope<HELD>`, synchrone Ports (`KvRead`, `KvCursor`, `CommitSink`, `IndexCache`, `BackupSource`), `0 tokio`/`tokio-util`/`futures`/`ahash`/`rand`/`memmap2` in Ring 0 und Ring 1 (schließt `TRANSITION E29` vor `2027-04-30`), Code-Budget `contextra-store/src`: `<= 30.000 Prod-LoC` / `<= 41.000 Gesamt-LoC`.
7. **Laufzeit-Kernel-Feature-Detection (`D-196`):** `KernelCapabilities::probe(data_dir)` erkennt Syscall-Fähigkeiten zur Laufzeit ohne `uname`-Parsing: `POSIX_FADV_DONTNEED` (`< 6.14`), Prüfsummen-Frames (`< 6.11` / `AWUPF = 0`), `fallocate(0)`/Prezero (`< 6.17`), `4096-B`-Align-Fallback (JetPack 6.x Linux 5.15 / JetPack 7.x Linux 6.8), fail-closed Ablehnung von `ext4 data=journal` und CoW-/Overlay-/Virtio-/Tmpfs-Dateisystemen.

### 2. Dreistufige Entscheidungs- und Eskalationsregel (ersetzt binäre `D-207 §1.5`-Regel)

Die `B-511`-Zählfrage wird sauber getrennt: **Prozessual** startet die Zählung struktureller Defekte am eingefrorenen `Single-Truth-8R`-Prüfling bei 0; **architektonisch** wird die Konsequenz aus den 5 historischen `CSG2`-Defektpfaden vorab vollzogen (Entfernung von `CSG2`/`ACT7`).

1. **Freigabe `Single-Truth-8R` für Release 1.0:** `AB-1` bis `AB-4` bestanden (max. ein einmalig behobener struktureller Defekt), `AB-6` bestanden (`0` Restbytes, 100 Erases @30k `≤ 5 s`, Bytes `≤ 3×` Zielformat) und `AB-5` bestanden (`Block-WA < 6,0×` bei `grp = 1`, 2–3 KiB, über `/sys/block/*/stat` + cgroup v2 `io.stat`).
2. **Escape-Hatch `Blob-V6` (Value-Separation auf `SSTable V5`):** `AB-1` bis `AB-4` und `AB-6` bestanden, jedoch `AB-5` verfehlt (`Block-WA ≥ 6,0×` bei `grp = 1`) → Auslagerung von Werten `≥ 1.024 B` in `.ctxb`-Blob-Dateien mit FADE-Blob-GC (`docs/SPEC-IMPL-8R.md §11.2`, Stop-Loss `≤ 9 PW`).
3. **Bedingter Fallback `O2` (`Format 9S` / `kern9`):** Ein **zweiter** struktureller Defekt in `AB-1` bis `AB-4` am eingefrorenen `Single-Truth-8R`-Prüfling **oder** gemeinsames Scheitern von `AB-5` **und** `AB-6` **oder** Überschreiten des Phase-3-Aufwandsbudgets (`> 10 PW`). Der Welle-1-Stop-Loss (`> 9.000` neue **Produktions**-LoC ohne Tests/Harness oder rotes Gate nach 3 Korrekturrunden) bleibt in Kraft; `F2` (`redb`-Zeigerindex) bleibt ausschließlich schlafender Notfall-Fallback.

### 3. VoI-gegateter Stufenpfad (Phase 0 bis Phase 4)

| Phase | Workstreams | Kerninhalt | Verbindliches Gate |
| --- | --- | --- | --- |
| **Phase 0** | `WS-0` | CI-Wiederherstellung (`check-doku`, `Cargo.lock` yanked, `arch_gate`), Messhygiene (`MemorySwapMax=0`, `/sys/block`, `repeat = 5`), `B-548`-Fixes, `M4`/`M7`/`EXP-1` (SST-only-Probe)/`EXP-2`/`EXP-3` | `6/6 ctx.py checks`, `0` Swap, valide Baselines |
| **Phase 1** | `WS-1`, `WS-2` | Spur A (formatunabhängig): `StoreRescoreReader` direkt auf `SSTable V5` + `FlatIndex::new_sq8_only` (`−146,5 MiB`), `SegmentedHnswCell` auf `ComputePool` L2, `IndexCache` (`Kind 4`, `Z-9`), `F-01`-Fix (`derived_rebuild_needed()`), Multi-Gen-`ViewSlot`, `B-950` `-F`-Clippy, AVX-512/NEON-SQ8-Parität (`EXP-4`) | Edge RAM `≤ 220 MiB`, Clean-Open `≤ 50 ms`, Settle @30k `≤ 10 s`, Cross-ISA SHA-256 bitgleich |
| **Phase 2** | `WS-3` | EU-Compliance & Krypto (formatunabhängig): `mlock`-Vault (`≤ 512 KiB`), `keys/subjects.kdb` (2-Slot Ping-Pong, `Hold-DEK`), Ed25519-`DeletionProofV4` (`ed25519-dalek 3.0.0`, `curve25519-dalek >= 5.1.0`), Argon2id `p = 4` (`Edge+`), `CMT-4`, `B-500`-Hash, alle 5 `B-55c`-Fixes | `D-203`-Suite grün, `verify_strict`, `0` Klartext-PII |
| **Phase 3** | `WS-4`, `WS-5` | `Single-Truth-8R`: `MANIFEST` v3 + `DurableFileWitness`, SST-KV-Katalog, FADE-Compaction, Löschung `CSG2`/`ACT7`/`use_mmap`, `KernelCapabilities`, `RESERVE 20/72/264 MiB`; `CommitActor`/`CommitTicket` (`0 unsafe`), `RankedMutex`, `0 tokio`/`futures`/`ahash`/`rand` in Ring 0/1 (`TRANSITION E29` schließen) | `contextra-store/src <= 30.000 Prod-LoC`, `0 tokio`, `0 unsafe`, 100 Erases @30k `≤ 5 s`, Block-WA `< 6,0×` |
| **Phase 4** | `WS-6`, `WS-7`, `WS-8` | Verifikation (`std`/`loom`/`shuttle`, sequenzielles `AB-2` mit cgroup `MemoryMax=6G`, Miri `< 180 s`, LazyFS `≥ 300` Zyklen, `dm-log-writes`, `dm-flakey`, Loopback-`ext4`), Gates (`B-952` `syn`-AST, `0` Test-`unsafe`), Edge-Security (`B-650`, `B-600`–`602`, `doctor`), Lizenz `B-30` & CDX 1.6, 1.1-Anker (`WS-8`) | Gate A (Release 1.0) vollständig grün |

## Abnahme

- Alle Normen-Diffs (`docs/SPEC.md`, `D-207`, `D-208`, `D-196`, `D-203`, `D-210`, `CLAUDE.md`, `README.md`, `BACKLOG.md` & Crate-Backlogs) sind widerspruchsfrei synchronisiert.
- `python3 tools/ctx.py checks` meldet **6/6 PASS** (`docs_consistency`: **0 Befunde**).
- Die vollständige technische Implementierungsspezifikation mit Binärlayouts, Modul-LoC-Bilanz, `tokio`-Entkopplungsmatrix, Commit-Slices und Rot-Proben (`R-12`) liegt in [`docs/SPEC-IMPL-8R.md`](../SPEC-IMPL-8R.md).
