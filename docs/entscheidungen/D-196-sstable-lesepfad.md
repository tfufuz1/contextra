# D-196 — Einheitlicher Lesepfad: `O_DIRECT` + S3-FIFO statt `mmap` und SIEVE

**Status:** Angenommen, revidiert 2026-12-16, Umsetzung `B-501` · **Ergänzt:** `D-174`, `D-201` · **SPEC:** §5.1, §5.4

## Kontext
Im aktuellen `HEAD` bildet `BlockSource::open` (`crates/contextra-store/src/sstable/reader.rs`) SSTables auf dem echten Dateisystem immer per `mmap` ab (`BlockSource::Mapped`), während `BlockCacheShard` den nicht scan-resistenten Algorithmus `SieveCacheBackend` nutzt (**Statisch geprüft**). Zwei Linux-Spezifika machen sowohl `mmap` als auch gepuffertes `pread` problematisch:
1. `mmap` führt bei I/O-Fehlern oder `ENOSPC` zu `SIGBUS` (Prozessabbruch), verhindert unter Windows das Löschen abgebildeter Dateien (`Purged`) und entzieht sich dem RSS-Budget.
2. Selbst reguläres gepuffertes `pread()` lädt jeden Block in den Linux Page Cache. In `cgroup v2` zählt der Page Cache voll gegen `memory.current`, und auf Unified-Memory-Systemen (NVIDIA Jetson Orin UMA) verdrängt Doppelpufferung (Kernel Page Cache + User-Space-Cache) unmittelbar GPU-Speicher von CUDA/TensorRT.
3. SIEVE (NSDI 2024) ist in Storage-Block-Cache-Workloads nicht scan-resistent: sequenzielle Compaction- oder `verify-erased`-Scans verdrängen heiße Blöcke. S3-FIFO (SOSP 2023) filtert One-Hit-Wonders und Scan-Bursts über eine kleine Eingangs-FIFO-Queue (~10 % Kapazität) ab.

## Optionen
- **A: `mmap` als Standard belassen.** Verworfen (`SIGBUS`, unkontrolliertes RSS, Windows-Löschfehler).
- **B: Gepuffertes `pread` + SIEVE.** Verworfen (UMA-/cgroup-Doppelpufferung, fehlende Scan-Resistenz).
- **C: `O_DIRECT` (4-KiB-aligned) + S3-FIFO als einziger Standard-Block-Cache + `POSIX_FADV_DONTNEED` nach sequenziellen Writes/Scans.** Gewählt.

## Entscheidung
1. **Standard-Lesepfad:** SSTables und `CSG2`-Segmente werden auf `ext4`/`XFS` standardmäßig mit **`O_DIRECT`** (4-KiB-ausgerichtete Blöcke und Puffer in `contextra-sys`) geöffnet und über einen **S3-FIFO-Block-Cache** bedient (`SieveCacheBackend` wird durch S3-FIFO ersetzt).
2. **Expliziter Fallback:** Fehlt `O_DIRECT`-Unterstützung (z. B. Test-VFS, Miri, spezielle Dateisysteme in `Standard`), greift ein explizit gemeldeter Fallback auf `pread` (`read_at`) mit `POSIX_FADV_RANDOM`.
3. **Page-Cache-Hygiene:** Nach jedem `fsync`/`fdatasync` einer neuen SSTable/`CSG2` (Flush/Compaction) sowie nach sequenziellen `verify-erased`-Scans werden saubere, seitenausgerichtete Bereiche per `posix_fadvise(..., POSIX_FADV_DONTNEED)` sofort freigegeben.
4. **`mmap` nur als Opt-in-Schalter:** `LsmConfig::use_mmap` hat Vorgabe `false` und ist in `Micro`, `Regulated` und unter Windows fail-closed verboten (`INV-CFG-1`, `D-192`).

## Abnahme
Test: Mit Vorgabe ist keine SSTable/`CSG2` per `mmap` abgebildet; `O_DIRECT` ist auf `ext4` aktiv; S3-FIFO widersteht einem sequenziellen Vollscan ohne Verlust heißer Blöcke (Differenz-/Regressionstest); R1/R2-Vorher/Nachher-Messung (p95, Kaltstart, RSS) liegt vor.
