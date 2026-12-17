# D-196 — Einheitlicher Lesepfad: `O_DIRECT` + S3-FIFO statt `mmap` und SIEVE

**Status:** Angenommen, bestätigt und geschärft 2026-12-17 (`D-207`), Umsetzung `B-531` · **Ergänzt:** `D-174`, `D-201` · **SPEC:** §5.7

## Kontext
Am HEAD liest der Store gepuffert per `pread` (`use_mmap = false` ist Vorgabe) über `S3FifoCacheBackend`; `O_DIRECT` fehlt (**Statisch geprüft**). Früher waren `mmap` und SIEVE aktiv. Drei Gründe sprechen gegen `mmap`, gepuffertes Lesen und SIEVE:
1. `mmap` führt bei I/O-Fehlern oder `ENOSPC` zu `SIGBUS` (Prozessabbruch), verhindert unter Windows das Löschen abgebildeter Dateien (`Purged`) und entzieht sich dem RSS-Budget.
2. Selbst reguläres gepuffertes `pread()` lädt jeden Block in den Linux Page Cache. In `cgroup v2` zählt der Page Cache voll gegen `memory.current`, und auf Unified-Memory-Systemen (NVIDIA Jetson Orin UMA) verdrängt Doppelpufferung (Kernel Page Cache + User-Space-Cache) unmittelbar GPU-Speicher von CUDA/TensorRT.
3. SIEVE (NSDI 2024) ist in Storage-Block-Cache-Workloads nicht scan-resistent: sequenzielle Compaction- oder `verify-erased`-Scans verdrängen heiße Blöcke. S3-FIFO (SOSP 2023) filtert One-Hit-Wonders und Scan-Bursts über eine kleine Eingangs-FIFO-Queue (~10 % Kapazität) ab.

## Optionen
- **A: `mmap` als Standard belassen.** Verworfen (`SIGBUS`, unkontrolliertes RSS, Windows-Löschfehler).
- **B: Gepuffertes `pread` + SIEVE.** Verworfen (UMA-/cgroup-Doppelpufferung, fehlende Scan-Resistenz).
- **C: `O_DIRECT` (4-KiB-aligned) + S3-FIFO als einziger Standard-Block-Cache + `POSIX_FADV_DONTNEED` nach sequenziellen Writes/Scans.** Gewählt.

## Entscheidung
1. **Standard-Lesepfad:** Alle versiegelten Dateien werden auf `ext4`/`XFS` mit **`O_DIRECT`** (4-KiB-ausgerichtete Blöcke und Puffer aus `contextra-sys`) gelesen und über einen **S3-FIFO-Cache** bedient. Der Cache hält die Bytes wie auf der Platte, also bei Verschlüsselung das Chiffrat.
2. **Aktives Log:** Es wird gepuffert mit `pwrite` geschrieben und mit `fdatasync` gesichert. Nach dem Versiegeln gibt `POSIX_FADV_DONTNEED` den Bereich frei. Höchstens ein Segment liegt damit im Page Cache.
3. **Gemeldeter Rückfall:** Fehlt `O_DIRECT` (Test-Dateisystem, Miri, besondere Dateisysteme in `Standard`), greift `pread` mit `POSIX_FADV_RANDOM`; `doctor` und `OpenReport` nennen es.
4. **`mmap` gibt es nicht**, auch nicht als Schalter. `LsmConfig::use_mmap` verschwindet mit dem alten Kern.
5. **Große Records (> 64 KiB)** umgehen den Cache und landen direkt im Puffer des Aufrufers.
6. Derselbe Lesepfad dient dem kalten Neuladen nach einem Sync-Fehler, weil er am Page Cache vorbeigeht.

**Kippbedingung (M5):** Ist das Lesen mit `O_DIRECT` auf NVMe **und** eMMC im p99 mehr als 1,3-mal langsamer als gepuffert mit `fadvise`, wird der Lesepfad neu entschieden. Ist `O_DIRECT` beim Anhängen nicht langsamer, wechselt auch das Log. Das Format ändert sich in keinem Fall.

## Abnahme
`O_DIRECT` ist auf `ext4` für alle versiegelten Dateien aktiv; keine Datei ist per `mmap` abgebildet; S3-FIFO übersteht einen sequenziellen Vollscan ohne Verlust heißer Blöcke; 30 min Mischlast auf R2: `memory.stat` `file` ≤ 2 · `LOG_SEGMENT_BYTES` + 16 MiB; Messung auf R1 und R2 (p95, Kaltstart, RSS) liegt vor.
