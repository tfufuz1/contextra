---
title: "Folgearbeiten aus den Entscheidungen"
kind: plan
status: informativ
---

| Nr | Arbeit | Entscheidung | Abnahme |
| --- | --- | --- | --- |
| 1 | `erasure_gates_baseline.txt`: Eintrag `dek.rs` streichen | FND-QUA-01 | `python3 tools/erasure_gates.py` ⇒ 0 Verstöße |
| 2 | Crate `contextra-sync` anlegen, `capabilities.toml` | DEC-002 | Layering-Test grün |
| 3 | `deletion_e2e` umschreiben | DEC-001 | zwei Tests grün, Mutationsprobe rot |
| 4 | `tokio::fs` aus den fünf Produktivdateien entfernen | FND-STO-03 | `rg "tokio::fs" crates/contextra-store/src` ohne Produktivtreffer |
| 5 | Leerlauf-Timer im Commit/Flusher | DEC-004 | `lsm_commit_probe` vorher/nachher |
| 6 | `wal_bench` auf `iter_custom` | DEC-008 | Setup nicht in der Messung |
| 7 | `DirSyncUnavailable`, Vector-Dir-Sync | DEC-010, DEC-012 | Crash- und `cfg(windows)`-Test |
| 8 | RCU-Reader | DEC-015 | `contention_bench`, `ram_reduction` |
| 9 | Namenssperre bis `Completed` | DEC-006 | zwei Tests, Loom M11 |
| 10 | `RESERVE`-Datei, Degraded-Zustand | DEC-021 | ENOSPC-Fault-Injection-Test |
| 11 | WP-STO-16 Codereview der sechs ungelesenen Store-Module | Store Teil 2 | sechs Befundberichte, Befunde mit Test |
