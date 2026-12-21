# D-201 — Hartes Speicherbudget, ENOSPC-Kopplung, fsyncgate und Flash-Schutz

**Status:** Angenommen, 2026-12-16, revidiert 2026-12-17 (`D-207`), 2026-12-18 (`D-208`) und 2026-12-21 (`D-211`), Umsetzung `B-202`, `B-204`, `B-250`, `B-350`, `B-534`, `B-546` · **Ergänzt:** `D-176`, `D-182`, `D-183`, `D-192`, `D-196`, `D-199` · **SPEC:** §4, §5, §9.1

## Kontext
Das technische Audit der Robotik-Spezifikation hat vier kritische Systemprogrammierungs-Blocker aufgedeckt, die sowohl im B2B-Einsatz als auch auf Embedded-/UMA-Hardware (z. B. NVIDIA Jetson Orin) zu OOM-Kills, Datenverlust oder Löschversagen führen:
1. **RAM-Überbuchung:** Im `HEAD` hält `FlatIndex::Page` sowohl `SQ8`-Codes als auch `f32`-Rohvektoren gleichzeitig im RAM (`146,5 MiB` Rohvektoren bei 100k×384d). Zusammen mit `TxBuffer` (`crates/contextra-store/src/txn/buffer.rs`, verschwindet mit dem alten Kern), ungedeckelter Compaction und Doppelpufferung sprengen Teilbudgets das 512-MiB-Edge- und 128-MiB-Micro-Limit.
2. **Unterdimensionierte `ENOSPC`-Reserve:** Ohne Kopplung zwischen maximaler Dateigröße (`MAX_FILE_BYTES`) und `erase_reserve_bytes` scheitert das Copy-on-Write-Umschreiben (`INV-RECOVER-2`) bei 100 % vollem Flash; CoW-Dateisysteme (`btrfs`, `ZFS`) lassen selbst `unlink()` scheitern.
3. **Linux `fsyncgate` (`errseq_t`) & Notabschaltung:** Bei einem Writeback-Fehler verwirft der Linux-Kernel Dirty-Pages als clean; ein In-Process-`recover_from_poison` riskiert stille RAM/Disk-Divergenz. Bei Spannungsabfall verstopft eine laufende Compaction die NVMe-/eMMC-Queue, wenn sie nicht *vor* dem finalen WAL-`fdatasync` gestoppt wird.
4. **ARM64-SQ8-Engpass:** `contextra-simd` bietet auf `aarch64` derzeit nur `f32`-NEON-Kerne, während `u8` (SQ8) und `f32_bytes` auf skalare Schleifen zurückfallen (**Statisch geprüft**).

## Entscheidung
1. **SQ8-in-RAM + `f32`-Nachbewertung & `MemoryGovernor`:**
   - In allen Profilen verbleiben für die Vektorsuche ausschließlich `SQ8`-Codes + 16 B Quantisierungsparameter (`38,1 MiB`) und HNSW-Topologie (`M = 16`, `~18,4 MiB` → **`56,5 MiB` real** bei 100k×384d, innerhalb der `Edge`-Vektor-Kappe `72 MiB` bzw. Phase-2-Gate `≤ 60 MiB`, `D-208`); exakte `f32`-Vektoren stehen genau einmal auf der Platte, im selben Log-Record wie der Text, und werden nur für die Top-`3·k` Kandidaten gelesen.
   - **Selektives `mlock`-Pinning (`B-202`, `D-208`):** Ausschließlich Schlüsselmaterial und Krypto-Scratchpads (`≤ 512 KiB`, passt sicher in `RLIMIT_MEMLOCK = 8 MiB`); niemals `mlockall`.
   - `contextra-simd` erhält ARM64-NEON-`u8`- und `f32_bytes`-Kerne mit Skalar-Differenztests.
   - Umlagern und Zusammenführen arbeiten streamend mit festen Budgets je Profil (`8 / 32 / 128 MiB`).
   - Ein zentraler `MemoryGovernor` (auf `BudgetLedger`) überwacht `Σ Teilbudgets ≤ 0,88 · max_ram_mb` und löst ab > 80 % Auslastung Cache-Verkleinerung und Reflexionspause aus.
2. **Streichung von `TxBuffer`, interaktivem SSI und WASM-Merge:**
   - `TxBuffer` (`contextra-store/src/txn/buffer.rs`) und alle SSI-Reste werden ersatzlos entfernt. Es gibt genau einen Schreibpfad (ein atomarer Log-Frame + `CommitSeq`), kombiniert mit Dokument-OCC (`ExpectedVersion`) und Konsolidierungs-OCC (`base_seq`). Leser nutzen MVCC über `Snapshot` mit Ablaufzeit.
   - Der WASM-Merge-Operator wird dauerhaft gestrichen; zulässig sind ausschließlich reine, fest kompilierte Rust-Merge-Operatoren (`Sum`, `Max`, `LastWriteWins`, `RepeatCounter`).
3. **`INV-ENOSPC-1`, profilskalierte Payload-Grenze und CoW-FS-Prüfung:**
   - Jede Datei wird hart bei `MAX_FILE_BYTES` geteilt (`4 / 16 / 64 MiB`).
   - Profilabhängige Record-Grenze **`MAX_RECORD_BYTES <= 0,25 · LOG_SEGMENT_BYTES`**: `256 KiB` (`Micro`), `1 MiB` (`Edge`), `4 MiB` (`Standard`/`Regulated`). Größere Eingabedokumente (`MAX_INGEST_DOC_BYTES = 10 MiB`) werden vor dem Commit zwingend im Chunker zerlegt.
   - `erase_reserve_bytes ≥ ceil(1,33 · B_min)` mit `B_min = ceil(1,15 · (2 · MAX_FILE_BYTES + LOG_SEGMENT_BYTES + 2 · C_max))` (**`20 / 72 / 264 MiB`**, korrigiert `B-8`, verbindlich für `Single-Truth-8R` und `Format 9S`), physisch über `fallocate(0)` (Fallback Zero-Fill + `fsync`) allokiert.
   - `contextra-sys` prüft beim `open()` via `statfs` + `/proc/mounts` die Dateisystemklasse und lehnt `btrfs`, `ZFS`, `bcachefs`, `overlayfs`, `virtiofs`, `tmpfs`, `FAT/exFAT`, `NFS/SMB`, `FUSE` und `ext4 data=journal` in allen Profilen fail-closed mit `UnsupportedFilesystem` ab (`INV-LOCK-2`). Nur `Standard` kennt die ausdrückliche Ausnahme `allow_cow_fs`, dann ohne `INV-ENOSPC-1` (zugelassen: `ext4` mit `data=ordered, barrier=1` sowie `XFS`).
   - **Zweiphasiges Boot-Budget (`Micro`):** Argon2id (`19 MiB`) läuft zwingend *vor* Allokation von Block-Cache, Zeigertabelle und Vektor-Index und gibt seinen zeroizten Arbeitsbereich vor dem Laden der Indizes frei (Steady-State `≤ 112 MiB`, Micro-Vektor-Ziel `≤ 50.000 × 384d ≈ 18,3 MiB ≤ 28 MiB`).
   - **Downgrade-Schutz:** `MANIFEST` v3 (bzw. `store.sb` im 9S-Fallback) führt `incompat_flags: u32`; unbekannte `incompat_flags`-Bits führen fail-closed zu `UnsupportedStoreVersion`.
4. **Kaltes Neuladen und Notabschaltung:**
   - Nach einem Sync-Fehler wird nie auf demselben Handle wiederholt. `reload_cold` schließt alle Dateideskriptoren, verwirft den gesamten RAM-Zustand, ruft `POSIX_FADV_DONTNEED` und liest `MANIFEST` v3 (bzw. Superblock/Checkpoint im 9S-Fallback) und Log-Ende mit verifiziertem `O_DIRECT`. Gelingt das nicht, bleibt der Store fail-closed `Poisoned` (`INV-RECOVER-3`).
   - `prepare_shutdown(budget)` hält diese Reihenfolge ein: (1) Reflexion, Compaction und Indexbau abbrechen, (2) Annahme neuer Beobachtungen schließen (laufende P0-Gruppe beenden), (3) letzte Gruppe schreiben und per `fdatasync` sichern, (4) `MANIFEST` v3 bzw. Checkpoint bei ausreichendem Budget schreiben, (5) beide Store-Threads beenden und `.dirlock` (`INV-LOCK-2`) freigeben.
5. **Log-Segmente, Prüfsummen und `doctor`:**
   - Log-Segmente werden standardmäßig vorab genullt (4-KiB-Prezero + Hintergrund-Pre-Warming `9f7752f15` zur Vermeidung der Linux-≥-6.16-Large-Folio-Verzerrung; Kippbedingung `M1` für `fallocate` in `Micro`/`Edge`) und **nie wiederverwendet**. Der aktive WAL-Schreibmodus (`pwrite + fdatasync` 4 KiB vs. `O_DIRECT | pwritev2(RWF_DSYNC)` 4 KiB) wird durch `EXP-1`/`EXP-2`/`M5` entschieden (`D-207`, `D-208`).
   - Eine BLAKE3-128-Kette über Vorgänger, `store_id`, `segment_id`, Offset und Inhalt ersetzt Segment-Epoche, End-Prüfsumme und `prev_tag`. CRC-32C wird nicht eingeführt; für kurze Köpfe genügt CRC-32.
   - `contextra doctor` prüft `/proc/mounts` (`barrier=1`, `data=ordered`), `/sys/block/<dev>/queue/fua`, NVMe-VWC sowie eine `fsync`-Latenzprobe (Warnung bei `< 20 µs`).
   - Flash-Schutz: gestaffelte WA-Alarmgrenzen (`> 4` Micro, `> 6` Edge, `> 8` Standard/Regulated) plus explizites `max_physical_bytes_per_day`-TBW-Budget. Das Schreibziel liegt darunter: ≤ 4× (`Micro`), ≤ 3,5× (`Edge`, `Standard`), gemessen ausschließlich über `/sys/block/*/stat`, cgroup v2 `io.stat` und SMART/EXT_CSD (`M1` / `EXP-1`).

## Abnahme
100k×384d-Edge-RSS **`≤ 220 MiB` Ziel (`≤ 250 MiB` Hard-Gate, Vektor-RAM `≤ 60 MiB`, `Edge`-Pool-Grenze `450 MiB` / `max_ram_mb 512 MiB`)** auf R1/R2; ARM64-NEON-`u8`-Differenztests grün; `ENOSPC`-Test auf kleinem `ext4` grün; `prepare_shutdown`-Prioritätstest unter laufender Umlagerung grün; `TxBuffer` vollständig aus `contextra-store` entfernt.
