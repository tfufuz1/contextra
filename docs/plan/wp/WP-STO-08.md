---
title: "WP-STO-08 5. Teststrategie (WP-STO-08)"
kind: wp
status: offen
id: WP-STO-08
verified_at: null
spec_basis: d9ebd1192
source: Store-Spez.
---

# WP-STO-08 — 5. Teststrategie (WP-STO-08)

- **Crash-Matrix über allen I/O-Grenzen.** Mit `CrashVfs` (existiert in `contextra-testkit`) für **WAL und Manifest**: für jede Operationsnummer N einer festen Szenario-Sequenz (Puts, Flush, Compaction, Rollover, Rollback) bricht der VFS nach der N-ten Mutationsoperation ab, danach Recovery. Prüfung: (a) jeder bestätigte Commit ist vorhanden (Präfix-Eigenschaft), (b) kein gelöschter Schlüssel taucht auf, (c) Store öffnet immer, (d) `BootReport.orphans` ist leer, außer eine SST ist bewusst ungelistet. Erweitert `chaos_power_cut.rs`/`wal_lifecycle_crash_point_matrix.rs` um Manifest-Rollover und Katalog-Publish.
- **Referenzmodell.** `proptest_model_based.rs` um die Operationen `Rollover`, `CompactNow`, `FlushNow`, `Crash+Recover` in beliebiger Reihenfolge erweitern; Orakel ist eine einfache `BTreeMap`-Historie.
- **Deterministische Regressionstests je Befund:** `manifest_rollover_keeps_wal_hwm` (FND-STO-01), `manifest_rollover_concurrent_flush` (FND-STO-02, Barrier statt Sleep), `manifest_rollover_post_rename_fault_poisons` (FND-STO-04), `manifest_append_enospc_midframe` (FND-STO-05), `manifest_load_eacces_is_error` (FND-STO-06), `recovery_unmanifested_sst_quarantined` (FND-STO-07).
- **Loom:** `loom_catalog_publish` (WP-STO-04). Muster der vorhandenen `loom_*`-Tests.
- **Fuzz:** `cargo-fuzz`-Target für `Manifest::load` und für den WAL-Frame-Decoder (Eingabe: beliebige Bytes; Ziel: kein Panic, kein OOM, entweder `Ok` mit Präfix oder `Err`).
- **Mutation:** `mutants-guarantees.toml` um die neuen Garantien (INV-M1…M5, INV-C1) ergänzen.
