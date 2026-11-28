---
title: "WP-STO-13 Löschnachweis im Store (FND-STO-17, INV-D1)"
kind: wp
status: offen
id: WP-STO-13
verified_at: null
spec_basis: d9ebd1192
source: Store-Spez. Teil 2
---

# WP-STO-13 — Löschnachweis im Store (FND-STO-17, INV-D1)

Der Store verspricht G3 (physisch nicht auffindbar) **nach `erase`**, nicht nach `delete` (DEC-023, F). Diese Zusage wird belegt, nicht der Tombstone-Pfad.

1. **Scanner mit Fundstellen** (`contextra-testkit`, ersetzt `count_canary_occurrences`-Stil): `canary_scan(dir, canary) -> Vec<Hit { path, offset, kind }>`, `kind` aus Dateiname: `Wal`, `WalSealed`, `Sst`, `Manifest`, `ErasureJournal`, `Tmp`, `Quarantine`, `PendingDelete`, `Other`. Gesucht werden Rohbytes und die JSON-escapte Form.
2. **Positivkontrolle.** Jeder Test beweist vor dem Löschen mindestens einen Treffer in WAL oder SST. Ohne ihn ist der Test ungültig (verhindert ein leeres „grün“ bei falschem Pfad).
3. **Szenarien** (`tests/erasure_canary_matrix.rs`): (a) Canary nur in MemTable und aktivem WAL; (b) nach Flush in SST, das **versiegelte WAL ist noch nicht gelöscht** (`pending_sealed_wals`, Löschen per Fault-Hook blockiert); (c) mehrere SST nach Compaction; (d) ältere Versionen desselben Schlüssels; (e) Tombstone vor `erase`; (f) Crash an **jeder** I/O-Operation des Erase-Jobs (`CrashVfs`, WP-STO-08), danach Recovery bis `Sealed`: null Treffer (I-3, I-12); (g) mit Feature `encryption-at-rest`: Klartext-Canary ist **nie** auf der Platte (auch nicht vor `erase`).
4. **Mutationsprobe.** Über `test-hooks` abschaltbare Schritte `skip_wal_cut` und `skip_sst_purge`; mit ihnen muss (a)–(d) rot werden. Aufnahme der Garantie in `mutants-guarantees.toml`.
5. **Vertrag dokumentieren.** Test `plain_delete_is_logical_only`: nach `delete` und `flush` liefert `get` `None`; **keine** Aussage über Dateiinhalt.
6. **Gate.** `erasure_kernel_e2e` und `erasure_canary_matrix` laufen in der PR-Pipeline; der Store-Stress-Schritt darf nicht `PENDING` sein (Plan WP-C).

**Akzeptanz:** Matrix (a)–(g) grün, Mutationsprobe rot, Scanner nennt Datei und Offset. Offene Abhängigkeit außerhalb des Stores: **X-1** (siehe 5.2).
