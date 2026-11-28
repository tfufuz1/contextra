---
title: "Vector: Migration und Meilensteine"
kind: plan
status: informativ
---

# Vector: Migration und Meilensteine

## 5. Migration und Kompatibilität

- Reader behält v1/v2 bis 0.3 mit Warnung (wie bisher `tracing::warn!` bei v1). Writer schreibt nur v3. `HnswIndex::migrate(path)` liest v1/v2 und schreibt v3 über `AtomicFileWriter`.
- Public-API-Änderungen (private `MmapIndex`-Felder, `open_async`, `VecError`) laufen über ein Release mit Deprecation, `compat` hält die alten Signaturen bereit. API-Diff per `cargo semver-checks`.

## 6. Meilensteine

| Meilenstein | Inhalt | Exit-Kriterium |
| --- | --- | --- |
| M1 | WP-VEC-01, WP-VEC-02, CI-Gates 1–3 | `no-default-features` grün, genau ein Durable-Write-Pfad, Fault-Tests grün |
| M2 | WP-VEC-06, WP-VEC-03 (Writer + Reader) | Typisierte Fehler, v3 mit Fixtures, Bitflip-/Truncation-Matrix grün |
| M3 | WP-VEC-04, WP-VEC-05.1, 5.4 | Private mmap-API, Lock-Rangprüfung aktiv, keine Guards über `.await` |
| M4 | WP-VEC-05.2, 5.3, 5.5 | Save ohne Writer-Stall, Contention-Bench dokumentiert, Loom-Modelle grün |
| M5 | WP-VEC-07, WP-VEC-08 Abschluss | Erasure-Receipt, Tests umbenannt und konsolidiert, alle CI-Gates blockierend |
