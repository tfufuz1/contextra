# D-201 — Hartes Speicherbudget, ENOSPC-Kopplung, fsyncgate und Flash-Schutz

**Status:** Angenommen, 2026-12-16 · **Ergänzt:** `D-176`, `D-182`, `D-183`, `D-192`, `D-196`, `D-199` · **SPEC:** §4, §5

## Kontext
Das technische Audit der Robotik-Spezifikation hat vier kritische Systemprogrammierungs-Blocker aufgedeckt, die sowohl im B2B-Einsatz als auch auf Embedded-/UMA-Hardware (z. B. NVIDIA Jetson Orin) zu OOM-Kills, Datenverlust oder Löschversagen führen:
1. **RAM-Überbuchung:** Im `HEAD` hält `FlatIndex::Page` sowohl `SQ8`-Codes als auch `f32`-Rohvektoren gleichzeitig im RAM (`146,5 MiB` Rohvektoren bei 100k×384d). Zusammen mit `TxBuffer` (noch in `contextra-store/src/txn/buffer.rs` vorhanden), ungedeckelter Compaction und Doppelpufferung sprengen Teilbudgets das 512-MiB-Edge- und 128-MiB-Micro-Limit.
2. **Unterdimensionierte `ENOSPC`-Reserve:** Ohne Kopplung zwischen maximaler Dateigröße (`MAX_FILE_BYTES`) und `erase_reserve_bytes` scheitert das Copy-on-Write-Umschreiben (`INV-RECOVER-2`) bei 100 % vollem Flash; CoW-Dateisysteme (`btrfs`, `ZFS`) lassen selbst `unlink()` scheitern.
3. **Linux `fsyncgate` (`errseq_t`) & Notabschaltung:** Bei einem Writeback-Fehler verwirft der Linux-Kernel Dirty-Pages als clean; ein In-Process-`recover_from_poison` riskiert stille RAM/Disk-Divergenz. Bei Spannungsabfall verstopft eine laufende Compaction die NVMe-/eMMC-Queue, wenn sie nicht *vor* dem finalen WAL-`fdatasync` gestoppt wird.
4. **ARM64-SQ8-Engpass:** `contextra-simd` bietet auf `aarch64` derzeit nur `f32`-NEON-Kerne, während `u8` (SQ8) und `f32_bytes` auf skalare Schleifen zurückfallen (**Statisch geprüft**).

## Entscheidung
1. **SQ8-in-RAM + Disk-`f32`-Rescoring & `MemoryGovernor`:**
   - Im Profil `Micro` und `Edge` verbleiben für die Vektorsuche ausschließlich `SQ8`-Codes + 16 B Quantisierungsparameter (`~38,1 MiB` bei 100k×384d) und Graph-Adjazenzlisten im RAM (`≤ 72 MiB` Kappe); exakte `f32`-Vektoren liegen blockausgerichtet in `CSG2` auf Disk und werden nur für die Top-`3·k` Kandidaten nachbewertet.
   - `contextra-simd` erhält ARM64-NEON-`u8`- und `f32_bytes`-Kerne mit Skalar-Differenztests.
   - Compaction arbeitet streng k-way-streaming-basiert mit profilskalierten Peak-Budgets (`16 / 48 / 256 MiB`).
   - Ein zentraler `MemoryGovernor` (auf `BudgetLedger`) überwacht `Σ Teilbudgets ≤ 0,88 · max_ram_mb` und löst ab > 80 % Auslastung Cache-Verkleinerung und Reflexionspause aus.
2. **Streichung von `TxBuffer`, interaktivem SSI und WASM-Merge:**
   - `TxBuffer` (`contextra-store/src/txn/buffer.rs`) und alle SSI-Reste werden ersatzlos entfernt. Einziger Schreibpfad ist `LsmStorage::submit_commit` (atomarer `MFW5`-Einzel-Frame + `CommitSeq`), kombiniert mit Dokument-OCC (`ExpectedVersion`) und Konsolidierungs-OCC (`base_seq`). Leser nutzen lock-freie MVCC (`SnapshotGuard`).
   - Der WASM-Merge-Operator wird dauerhaft gestrichen; zulässig sind ausschließlich reine, fest kompilierte Rust-Merge-Operatoren (`Sum`, `Max`, `LastWriteWins`, `RepeatCounter`).
3. **`INV-ENOSPC-1`, profilskalierte Payload-Grenze und CoW-FS-Prüfung:**
   - Jede SSTable V5 und `CSG2`-Datei wird per Range-Partitioning hart bei `MAX_FILE_BYTES` gesplittet (`4 / 16 / 64 MiB`).
   - Profilabhängige Record-Grenze **`MAX_RECORD_BYTES <= 0,25 · WAL_SEGMENT_BYTES`**: `256 KiB` (`Micro`), `1 MiB` (`Edge`), `4 MiB` (`Standard`/`Regulated`). Größere Eingabedokumente (`MAX_INGEST_DOC_BYTES = 10 MiB`) werden vor `submit_commit` zwingend im Chunker zerlegt.
   - `erase_reserve_bytes ≥ ceil(1,33 · B_min)` mit `B_min = ceil(1,15 · (MAX_FILE_BYTES + WAL_SEGMENT_BYTES + 4 MiB))` (`16 / 64 / 192 MiB`), physisch über `fallocate(0)` (Fallback Zero-Fill + `fsync`) allokiert.
   - `contextra-sys` prüft beim `open()` via `statfs` die Dateisystemklasse und lehnt `btrfs`, `ZFS`, `FAT/exFAT`, `NFS/SMB` und `FUSE` in `Micro`, `Edge` und `Regulated` fail-closed mit `UnsupportedFilesystem` ab (zugelassen: `ext4` mit `data=ordered, barrier=1` sowie `XFS`).
   - **Zweiphasiges Boot-Budget (`Micro`):** Argon2id (`19 MiB`) läuft zwingend *vor* Allokation von Block-Cache, MemTable und Vektor-Index und gibt seinen zeroizten Arbeitsbereich vor dem Laden der Indizes frei (Steady-State `≤ 112 MiB`, Micro-Vektor-Ziel `≤ 50.000 × 384d ≈ 19,1 MiB ≤ 28 MiB`).
   - **Downgrade-Schutz innerhalb `STORE_FORMAT = 8`:** `Manifest` (`MFMN`), `MFW5` und `CSG2` führen `compat_flags: u32` und `incompat_flags: u32`; unbekannte `incompat_flags`-Bits führen fail-closed zu `UnsupportedStoreVersion`.
4. **Cold-Reload bei `Poisoned` & Notabschaltungs-Reihenfolge:**
   - `recover_from_poison` schließt zwingend alle offenen Dateideskriptoren, verwirft den gesamten In-Memory-Zustand, ruft best-effort `POSIX_FADV_DONTNEED` auf und durchläuft eine vollständige Cold-Start-Recovery aus WAL und Manifest.
   - `prepare_shutdown(budget)` führt zwingend diese Reihenfolge aus: (1) Reflexion, Compaction und HNSW-Rebuilds sofort per `CancellationToken` abbrechen, (2) Annahme neuer Beobachtungen schließen (laufende P0-Gruppe beenden), (3) aktive WAL-Gruppe schreiben und per `fdatasync` sichern, (4) Clean-Close-Marker schreiben und `DirLock` freigeben.
5. **WAL-Segment-Recycling, `CRC-32C`-Option & Hardware-`doctor`:**
   - `MFW5` unterstützt einen Pool recycelter WAL-Segmente mit streng monotoner `wal_segment_epoch: u64` im Frame-Prüfsummen-Input und vollständiger Anlage-Barriere (`create → pre-zero → fsync → sync_dir`).
   - `STORE_FORMAT = 8` bleibt unverändert; hardwarebeschleunigtes `CRC-32C` (SSE4.2 / ARMv8-A CRC) wird über ein `MFW5`-Header-Flag-Bit für neue/recycelte Segmente aktiviert (abwärtslesbar für bestehende CRC-32-IEEE-Segmente), ergänzt um eine End-Prüfsumme bei Frames > 4 KiB.
   - `contextra doctor` prüft `/proc/mounts` (`barrier=1`, `data=ordered`), `/sys/block/<dev>/queue/fua`, NVMe-VWC sowie eine `fsync`-Latenzprobe (Warnung bei `< 20 µs`).
   - Flash-Schutz: gestaffelte WA-Alarmgrenzen (`> 4` Micro, `> 6` Edge, `> 8` Standard/Regulated) plus explizites `max_physical_bytes_per_day`-TBW-Budget.

## Abnahme
100k×384d-Edge-RSS real ≤ 512 MiB (Ziel ≤ 400 MiB) auf R1/R2; ARM64-NEON-`u8`-Differenztests grün; `ENOSPC`-Test auf kleinem `ext4` grün; `prepare_shutdown`-Prioritätstest unter laufender Compaction grün; `TxBuffer` vollständig aus `contextra-store` entfernt.
