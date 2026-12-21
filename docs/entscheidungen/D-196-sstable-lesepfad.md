# D-196 — Einheitlicher Lesepfad: `O_DIRECT` + S3-FIFO statt `mmap` und SIEVE

**Status:** Angenommen, bestätigt und geschärft 2026-12-17 (`D-207`), 2026-12-18 (`D-208`) und 2026-12-21 (`D-211`), Umsetzung `B-546` · **Ergänzt:** `D-174`, `D-201` · **SPEC:** §5.7

## Kontext
Am HEAD (`6a0c70380`) liest `SstableReader` noch gepuffert per `pread` (`use_mmap = false` ist Vorgabe) über `S3FifoCacheBackend` (bereits mit 128-B-`CachePadded`-Shards gegen False Sharing, `9af012a9d`); die `O_DIRECT`- und `RWF_DONTCACHE`-Wrapper in `contextra-sys` sind umgesetzt (`05c88d1f0`, `10573c085`), offen ist die Verdrahtung im `SstableReader` (`B-546`). Früher waren `mmap` und SIEVE aktiv. Drei Gründe sprechen gegen `mmap`, gepuffertes Lesen und SIEVE:
1. `mmap` führt bei I/O-Fehlern oder `ENOSPC` zu `SIGBUS` (Prozessabbruch), verhindert unter Windows das Löschen abgebildeter Dateien (`Purged`) und entzieht sich dem RSS-Budget.
2. Selbst reguläres gepuffertes `pread()` lädt jeden Block in den Linux Page Cache. In `cgroup v2` zählt der Page Cache voll gegen `memory.current`, und auf Unified-Memory-Systemen (NVIDIA Jetson Orin UMA) verdrängt Doppelpufferung (Kernel Page Cache + User-Space-Cache) unmittelbar GPU-Speicher von CUDA/TensorRT.
3. SIEVE (NSDI 2024) ist in Storage-Block-Cache-Workloads nicht scan-resistent: sequenzielle Compaction- oder `verify-erased`-Scans verdrängen heiße Blöcke. S3-FIFO (SOSP 2023) filtert One-Hit-Wonders und Scan-Bursts über eine kleine Eingangs-FIFO-Queue (~10 % Kapazität) ab.

## Optionen
- **A: `mmap` als Standard belassen.** Verworfen (`SIGBUS`, unkontrolliertes RSS, Windows-Löschfehler).
- **B: Gepuffertes `pread` + SIEVE.** Verworfen (UMA-/cgroup-Doppelpufferung, fehlende Scan-Resistenz).
- **C: `O_DIRECT` (4-KiB-aligned) + S3-FIFO als einziger Standard-Block-Cache + `POSIX_FADV_DONTNEED` nach sequenziellen Writes/Scans.** Gewählt.

## Entscheidung
1. **Standard-Lesepfad & Laufzeit-Kernel-Detection (`D-211`):** Alle versiegelten Dateien werden auf `ext4`/`XFS` mit **`O_DIRECT`** (4-KiB-ausgerichtete Blöcke und Puffer aus `contextra-sys`, `STATX_DIOALIGN` ab Linux 6.1, sonst `4096-B`-Fallback, **nie** `O_DIRECT|O_CREAT`) gelesen und über einen **S3-FIFO-Cache** mit **128-Byte-`CachePadded`-Shards** (`B-545`) bedient. `KernelCapabilities::probe(data_dir)` erkennt Kernel-Flags zur Laufzeit ohne `uname`-Parsing: `RWF_DONTCACHE` (Linux ≥ 6.14) fällt auf `POSIX_FADV_DONTNEED` zurück (zwingend für JetPack 6.x **Linux 5.15** und JetPack 7.x **Linux 6.8**), `RWF_ATOMIC` (≥ 6.11) auf Prüfsummen-Frames, `FALLOC_FL_WRITE_ZEROES` (≥ 6.17) auf `fallocate(0)`/Prezero; `ext4 data=journal` wird fail-closed abgelehnt. Top-`3·k`-Rerank nutzt **QD4-Batch-Prefetch** (`SstableReader::get_blocks_sync_with_qd`, `B-546`). Der Cache hält die Bytes wie auf der Platte, also bei Verschlüsselung das Chiffrat.
2. **Aktives Log (`IO_ALIGN = 4_096 [F]`, `INV-LOG-1`):** Entweder gepuffert mit `pwrite` + `fdatasync` und `POSIX_FADV_DONTNEED` nach Versiegelung (höchstens ein Segment im Page Cache) oder `O_DIRECT | pwritev2(RWF_DSYNC)` auf 4-KiB-Grenzen (dann Lesen aktiver Segmente ausschließlich aus dem Commit-Puffer oder per `O_DIRECT`) — entschieden durch `EXP-1`/`EXP-2`/`M5` (`D-207`, `D-208`).
3. **Gemeldeter Rückfall:** Fehlt `O_DIRECT` (Test-Dateisystem, Miri, besondere Dateisysteme in `Standard`), greift `pread` mit `POSIX_FADV_RANDOM`; `doctor` und `OpenReport` nennen es.
4. **`mmap` gibt es nicht**, auch nicht als Schalter; kein `io_uring` als Pflicht-WAL-Pfad (`SPEC §5.7`, `D-208`). `LsmConfig::use_mmap` wird in `Single-Truth-8R` (`C4.2`, `D-211`) vollständig entfernt.
5. **Große Records (> 64 KiB)** umgehen den Cache und landen direkt im Puffer des Aufrufers.
6. Derselbe Lesepfad dient dem kalten Neuladen nach einem Sync-Fehler, weil er am Page Cache vorbeigeht.

**Kippbedingung (M5 / `EXP-3`):** Ist das Lesen mit `O_DIRECT` auf NVMe **und** eMMC im Kalt-p99 mehr als 1,3-mal langsamer als gepuffert mit `fadvise`, wechselt der Lesepfad formatneutral auf **`BufferedNoCache`** (`pread` + `POSIX_FADV_DONTNEED` auf Kernel `< 6.14` bzw. `RWF_DONTCACHE` ab `≥ 6.14`). Das Format ändert sich in keinem Fall.

## Abnahme
`O_DIRECT` ist auf `ext4` für alle versiegelten Dateien aktiv; keine Datei ist per `mmap` abgebildet; S3-FIFO übersteht einen sequenziellen Vollscan ohne Verlust heißer Blöcke; 30 min Mischlast auf R2: `memory.stat` `file` ≤ 2 · `LOG_SEGMENT_BYTES` + 16 MiB; Messung auf R1 und R2 (p95, Kaltstart, RSS) liegt vor.
