---
title: "WP-STO-06 Typisierung und Format-Hygiene (FND-STO-11)"
kind: wp
status: offen
id: WP-STO-06
verified_at: null
spec_basis: d9ebd1192
source: Store-Spez.
---

# WP-STO-06 — Typisierung und Format-Hygiene (FND-STO-11)

`SstName(String)` (validiert: kein Separator, endet auf `.sst`), `SstId(u64)` für Metriken. Alle `as u32`/`as u64`-Konversionen im Format über `try_from`; Workspace-Lint `cast_possible_truncation` im Store-Crate auf `deny` anheben. Pfade werden nur an der Grenze zu `StoreIo` zusammengesetzt (`data_dir.join(name)`), nie im Manifest gespeichert.
