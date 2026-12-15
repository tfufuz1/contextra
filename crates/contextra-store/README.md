# contextra-store

> Beschreibend (Rang 6). Verbindlich sind [`docs/SPEC.md`](../../docs/SPEC.md), [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) und [`capabilities.toml`](../../capabilities.toml). Offene Arbeit steht nur in [`BACKLOG.md`](../../BACKLOG.md).

Persistentes LSM-Speichertriebwerk (Ring 1, Klasse B, `#![forbid(unsafe_code)]`). Verträge: SPEC §5, Zusammenfassung im Rustdoc von `src/lib.rs`.

## Schreibpfad

Einziger Produktionsschreibpfad ist `LsmStorage::submit_commit(CommitRequest)`:

1. Der WAL-Writer-Aktor prüft die Anfrage und vergibt `CommitSeq` und `ChunkSlot`.
2. Ein `MFW5`-Frame je Commit wird geschrieben und per `fsync` bestätigt.
3. Der `CommitApplier` wendet den Commit auf die Sichten an, danach steigt `visible_seq`.

Flush schreibt unveränderliche SSTables und `CSG2`-Segmente, das Manifest veröffentlicht sie atomar (`STORE_FORMAT = 8`, andere Formate werden abgelehnt).

## Wiederherstellung nach Absturz

Beim Öffnen entscheidet `src/lsm/recovery.rs` je Befund am WAL-Ende:

| Befund im letzten Segment | Verhalten |
| --- | --- |
| Nur Nullen oder leer | Segment war vorbereitet und unbeschrieben, wird entfernt |
| Abgerissener Header, dahinter nur Nullen | kein bestätigter Commit möglich, wird entfernt und in `wal_torn_tail_total` gezählt (`D-183`) |
| Abgerissener letzter Frame | wird abgeschnitten und in `wal_torn_tail_total` gezählt |
| Mehrdeutiger Rest | `WalTailPolicy`: `Quarantine` (Standard) oder `Fail` |
| Schaden vor einem gültigen Frame | Öffnen schlägt mit `WalCorruption` fehl |

## Module

| Modul | Verantwortung |
| --- | --- |
| `lsm` | `LsmStorage`, Schreib-Aktor, Flush, Recovery, Segment-Merge |
| `wal` | `MFW5`-Format, Reparatur |
| `memtable`, `sstable` | Schlüssel-Wert-Pfad |
| `csg2`, `segments`, `vis_table` | Segmentcontainer und Sichtbarkeit je Slot |
| `manifest` | Veröffentlichung von Dateien, Formatprüfung |
| `erasure` | Löschkern mit Lesesperre und physischem Entfernen |
| `compaction` | Zusammenführen von SSTables |
| `txn`, `sync`, `tenant_codec`, `key_source` | Transaktionsschicht, Lock-Fassade, Mandantenpräfix, Schlüsselquelle |
| `io_seam` | Dateisystem-Naht für Absturztests |

## Features

`default = []`. `test-hooks`, `fault-injection` und `memory-only-storage` sind reine Testschalter und dürfen nicht in das Release gelangen.

## Grenzen

- Keine Vektor- oder Textlogik, keine Rechtsbegriffe, kein Netzwerk.
- Beschädigte Daten werden erkannt, nicht repariert.
- Garantien beim Löschen: SPEC §5.2. Stromausfall: `docs/entscheidungen/D-183-stromausfall-gate.md`.

## Tests

```sh
tools/cc/iso.sh cargo test -p contextra-store --locked --test core -- <filter>
# Stromausfall-Gate, jeder Byte-Offset, je Variante einzeln:
tools/cc/iso.sh cargo test -p contextra-store --locked --test core -- --ignored p6_full_single_op
```
