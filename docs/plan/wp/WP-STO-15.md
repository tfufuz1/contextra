---
title: "WP-STO-15 Öffnen, Backpressure, SSTable-Build (FND-STO-20, FND-STO-21)"
kind: wp
status: offen
id: WP-STO-15
verified_at: null
spec_basis: d9ebd1192
source: Store-Spez. Teil 2
---

# WP-STO-15 — Öffnen, Backpressure, SSTable-Build (FND-STO-20, FND-STO-21)

1. **Öffnen/Drop instrumentieren** (`lsm_open_close`): Spans `dir_lock`, `salt`, `manifest_open`, `wal_open`, `recovery_scan`, `spawn_tasks` sowie `close`/Drop, je Schritt Dauer und Anzahl `fsync`/`sync_dir`. Ziel < 50 ms auf validiertem Medium oder dokumentierte Begründung je Schritt. Regel: Schritt > 20 ms ohne `fsync`-Begründung ist ein Fix-Kandidat. Verdacht **\[?\]**: Drop wartet auf den Pressure-Monitor (`spawn_blocking`-Probe, Timeout 100 ms); Abhilfe wäre, die Probe an das `CancellationToken` zu binden.
2. **Backpressure-Klippe.** (a) Test `budget_released_after_flush`: nach Flush sinkt `memory_used` unter die 80-%-Schwelle (belegt die Freigabe). (b) Statt `sleep(5 ms)` je Put/Commit: Warten auf `budget_released.notified()` mit Obergrenze und Hysterese (an bei 80 %, aus bei 70 %), damit ein Dauerzustand nicht O(n × 5 ms) kostet. (c) Test mit kleinem `max_ram_mb` zählt die Backpressure-Treffer und verlangt Obergrenze je 1 000 Puts. Prüft zugleich die `scale_100k_smoke`-Vermutung.
3. **SSTable-Build.** Bench `sstable_build` bei n ∈ {5 k, 50 k, 500 k}, Anpassung `T = a + b·Bytes`; Fixkosten `a` (`sync_all`, `rename`, `sync_dir`) getrennt von der Rate `1/b` ausweisen. Nur wenn die Rate bei 500 k unter ca. 200 MiB/s liegt, wird der Builder profiliert (Bloom-`blake3` je Schlüssel, CRC je Block, Block-Allokation). Kein Codeeingriff vor diesen Daten.
