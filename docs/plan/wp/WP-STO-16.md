---
title: "WP-STO-16 Codereview der bisher ungelesenen Module (neu, Rev. 3)"
kind: wp
status: offen
id: WP-STO-16
verified_at: null
spec_basis: d9ebd1192
source: Store-Spez. Teil 2
---

# WP-STO-16 — Codereview der bisher ungelesenen Module (neu, Rev. 3)

Je Modul ein Befundbericht mit Checkliste; jeder Befund erhält einen roten Test, bevor er korrigiert wird. Keine Funktionsänderung ohne Befund.

| Modul | Checkliste |
| --- | --- |
| `sstable/reader.rs` | Bounds bei Offsets und Längen, Bloom-FPR gegen Soll, Cache-Poisoning durch fehlerhafte Blöcke |
| `block_cache.rs` | Eviction unter Last gegen `get` (Loom-Modell M8), Speicherzählung |
| `memtable.rs` | Shard-Verteilung, Speicherzählung, Freeze/Rotation (Modell M7) |
| `tenant_codec.rs` | Präfix-Isolation zwischen Mandanten, Kollisionen bei `:` im Schlüssel |
| `wal/replay.rs` | HMAC-Ketten-Randfälle (leere Kette, Segmentgrenze, Teil-Frame) |
| `erasure/{gate,ledger,journal}.rs` | Fail-closed-Pfade (I-7), Journal-Wiederanlauf, Idempotenz (I-4) |

**Abnahme:** sechs Berichte, alle Befunde mit Test; keine Änderung an `docs/SPEC.md` §5.4 ohne Eintrag.
