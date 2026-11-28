---
title: "WP-STO-03 Orphan-Politik (FND-STO-07, INV-M5)"
kind: wp
status: offen
id: WP-STO-03
verified_at: null
spec_basis: d9ebd1192
source: Store-Spez.
---

# WP-STO-03 — Orphan-Politik (FND-STO-07, INV-M5)

`RecoveryPolicy::unmanifested_sst` mit Varianten `Quarantine` (Default), `Fail` (Profil Regulated), `Adopt`:

- **Quarantine:** Datei nach `<data>/quarantine/<name>.<ts>` verschieben (`rename`, `sync_dir`), Metrik `store_orphan_sst_total`, Eintrag in `BootReport.orphans`. Nie löschen.
- **Fail:** `StoreError::UnmanifestedSstable{names}` beim Öffnen.
- **Adopt (nur explizit, Reparaturwerkzeug):** Footer/CRC prüfen, `max_seq` gegen Manifest-Zustand plausibilisieren, dann per `Add` übernehmen.
- Dead-Set-Dateien dürfen weiter automatisch gelöscht werden (durch Manifest bewiesen).
- Gilt auch bei fehlendem Manifest, aber vorhandenen SSTables (heute: alle SSTs werden übernommen, dann `Add`-Batch; bleibt, wird aber im `BootReport` ausgewiesen).

**Akzeptanz:** Test, der eine SST ohne Manifest-Eintrag ablegt: Default ⇒ Quarantäne + Report; `Fail` ⇒ Fehler; Datei existiert danach in jedem Fall noch.
