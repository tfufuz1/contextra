---
title: "Korrekturen und Errata"
kind: status
status: informativ
---

# Korrekturen und Errata

Errata der MSA v2.0 (Anhang A) und Korrekturen an den Eingangsdokumenten. Die Entscheidungen selbst stehen in [decisions/](../decisions/README.md).

## Anhang A (Errata MSA v2.0) – Entscheidungsregister und Errata


| ID | Typ | Kurzfassung | Status |
| --- | --- | --- | --- |
| [CHANGELOG.md](../CHANGELOG.md)–[CHANGELOG.md](../CHANGELOG.md) | Errata | Vector-`rand64`, Store-„CRC32C“, „neuer Rang 350“, `allow(unexpected_cfgs)`, doppelte Interface-Spezifikation, „keine Toolchain“ | erledigt oder gegenstandslos |

---


## 3. Korrekturen an den Eingangsdokumenten (aufgefallen beim Gegenlesen)

| # | Widerspruch | Auflösung |
| --- | --- | --- |
| W-1 | Plan §6.2/§12.1 und Analyse 0.3: Löschsemantik „offen“ ↔ DEC-023…DEC-029 DEC-023/F „entschieden“ | DEC-001 (Option A) |
| W-2 | Plan „Compliance“ ↔ SPEC „Regulated“ gleichgesetzt | getrennte Achsen, DEC-001, DEC-001 |
| W-3 | SPEC §5.1 nennt Profil *Embedded* ↔ Code hat nur `Standard`, `Regulated` | DEC-016, DEC-016 |
| W-4 | Store-Spec: CRC32C/`crc32c` ↔ SPEC DEC-009 und Code: `crc32fast`/IEEE | DEC-009 |
| W-6 | Vector §5.3/§7 „Entscheidung nach Benchmark“ ↔ SPEC DEC-012 | DEC-012, DEC-015 |
| W-7 | Store K5: „kein neuer ADR“ ↔ Plan §12.1 „offen“ | Plan zurückgeschrieben |
| W-9 | `DirSyncUnavailable` als Entscheidung geführt, im Code nicht vorhanden | DEC-010, Arbeitspaket V2 |
| W-10 | FND-QUA-01: Baseline `dek.rs` veraltet, Gate rot | FND-QUA-01, DEC-036 |

---


### 1.1 Korrekturen an den Eingangsdokumenten

Beim Gegenlesen am Code stimmen sechs Aussagen der beiden Eingangsdokumente nicht oder nur eingeschränkt. Die Spezifikation folgt dem Code.

| --- | --- | --- | --- |
| K1 | Analyse 5.1b / Plan D1: `lsm_concurrency` „misst den Setup“, Fixanteil ≈ 280 ms | Jeder Writer macht **100 sequentielle Commits** (`Throughput::Elements(n_writers*100)`). Konstante 286–307 ms über 1→32 Writer sind ebenso mit ≈ 2,9 ms je Commit-Runde erklärbar (Gruppenbildung fasst alle Writer in eine Runde). Setup-Anteil **nicht** belegt. | Umbau (`iter_custom`) bleibt richtig, die 280 ms sind **\[?\]**. Trennexperiment in WP-STO-09.4 |
| K2 | Analyse 5.1c: „Sammelfenster schadet bei ≤ 32 Producern“ | `wal_bench` variiert `WalFlusherConfig.batch_window_micros`, **nicht** `LsmConfig.group_commit_window_micros` (Default 500, nie isoliert gemessen). Beide Fenster existieren und stapeln sich. | Aussage gilt für das Flusher-Fenster; LSM-Fenster separat messen (WP-STO-09) |
| K3 | Analyse 5.1e / Plan E6: Hypothese „≈ 80 µs je `put` im Put-Pfad (WAL, Krypto, await)“ | `put` **stagt nur** im `TxBuffer` (`ops/write.rs` `put`: Validierung, `blake3` für `doc_id`, `stage_kv`). WAL, HMAC und fsync liegen im Commit. Pro `put` ≈ Mikrosekunden. | Hypothese widerlegt; Kosten liegen im Commit (FND-STO-13–FND-STO-15) |
| K4 | Plan §3.1 / WP-B: „`store` 9 Zeilen `unsafe` ⇒ Miri“ | `lib.rs` hat `#![forbid(unsafe_code)]`; `unsafe` kommt nur in `tests/recovery_fd_exhaustion_regression.rs` (`#![allow(unsafe_code)]`, `libc`) vor. | `store` gehört **nicht** in `miri-scope.toml`; Schutz ist der `forbid`-Lint (Gate in WP-STO-14) |
| K5 | Plan §6.2: ADR zur Löschsemantik „offen“ | `docs/SPEC.md` §5.2 **DEC-023 und F** sind entschieden: `delete` = Retire (Tombstone), physisch nur über `erase`. Der Store hat bereits `erasure_kernel_e2e.rs::test_e2e_erasure_lifecycle_and_canary_t_del_1` (Zeile 397). | Kein neuer ADR; `contextra::deletion_e2e::test_tdel_1…` widerspricht der Norm (Fix außerhalb des Stores, siehe X-1) |
| K6 | Plan §0.1: „6 von 11 Store-Loom-Dateien ohne Produktionsimport“ | Bestätigt und verschärft: **alle 6** `loom_*`-Tests im Store enthalten 0× `contextra_store`; `loom_guard_rollback.rs` definiert eigene Structs. | WP-STO-14 |
