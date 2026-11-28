---
title: "WP-STO-12 Arbeit je Commit senken (FND-STO-16)"
kind: wp
status: offen
id: WP-STO-12
verified_at: null
spec_basis: d9ebd1192
source: Store-Spez. Teil 2
---

# WP-STO-12 — Arbeit je Commit senken (FND-STO-16)

Reihenfolge nach Risiko. Jede Stufe hat eine Messung davor und danach; ohne gemessenen Gewinn wird sie nicht gemergt.

1. **SSI-Registrierung gebündelt.** `prepare_commit_ops` ruft `record_commit_key(key, raw_seq)` je Schlüssel. Die vorhandene Batch-Methode `record_commit_keys` nimmt aber **eine** `commit_seq` für alle Schlüssel, der Store vergibt **je Schlüssel eine eigene** Sequenznummer. Ein blindes Ersetzen ändert daher die Semantik (konservativer, potenziell mehr Konflikte). **Vorgabe:** additive Methode `record_commit_keys_with_seq(impl IntoIterator<Item = (&[u8], u64)>)` in `contextra-mvcc`: ein `committed_writes.write()`, ein `check_and_coarsen_if_needed`, Einfügen mit der jeweils eigenen Sequenznummer. Der Gauge-Aufruf in `check_and_coarsen_if_needed` läuft heute bei **jedem** Aufruf; er wird auf Änderung des Auslastungs-Buckets gedrosselt (Cross-Crate, siehe X-2).
2. **Leader-Kopien** (`all_wal_ops.extend(r.wal_ops.clone())`, `all_wal_entries.clone()`): nur umsetzen, falls WP-STO-11 verschoben wird; mit WP-STO-11 entfällt der Code. Variante: `std::mem::take(&mut r.wal_ops)` und Klon der Einträge nur bei `has_observers()`.
3. **Kopien je Put (B4c).** Erst messen: neuer Bench `commit_cpu_100ops` (`DurabilityMode::MemoryOnly`, 100 Ops je Commit, ein Task, `iter_batched`) isoliert CPU-Kosten von I/O. Nur wenn Allokation und `memcpy` > 10 % der Zeit ausmachen (`perf`), wird die Staging-Nutzlast auf `Bytes` umgestellt. Das berührt `IndexOp<T>` in `contextra-mvcc` und `WalOp` und braucht einen eigenen ADR.

**Akzeptanz:** `commit_cpu_100ops` je Stufe vorher/nachher mit Median und MAD berichtet; SSI-Differentialtest (neue Methode gegen die Schleife über `record_commit_key`, Proptest) und `ssi_write_skew_integration` unverändert grün.
