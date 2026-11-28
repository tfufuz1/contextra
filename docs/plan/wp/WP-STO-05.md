---
title: "WP-STO-05 WAL-Fehlerpfade typisieren (FND-STO-08)"
kind: wp
status: offen
id: WP-STO-05
verified_at: null
spec_basis: d9ebd1192
source: Store-Spez.
---

# WP-STO-05 — WAL-Fehlerpfade typisieren (FND-STO-08)

- `PoisonCause` wird aus `IoFault` abgeleitet (`PartialWrite → TornWrite`, `SyncFailed → FsyncFailed`, …). `to_string().contains(...)` entfällt.
- Fault-Injection wandert vom globalen `static` in den `Vfs` (`FaultVfs { plan: FaultPlan }`, instanzgebunden, deterministisch, mit Seed). Features `fault-injection` bleibt nur für den `FaultVfs`-Export.
- WAL nutzt `AppendFile` (WP-STO-02.3); **\[?\]** Prüfauftrag: heutiges Verhalten bei Teilschreibung im WAL (Poison + Truncate auf letzten gültigen Frame beim nächsten Open?). `rg "TornWrite" crates/contextra-store/src/wal`; `wal_open_heal.rs` und `wal_torn_write_fault_injection.rs` sind die vorhandenen Referenztests.
- `let _ = remove_file(tmp)` in `wal/hmac.rs` wird zu `cleanup_tmp(path).await` mit `tracing::warn` bei Fehler (heute still).
