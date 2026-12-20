# contextra-store

> Beschreibend (Rang 6). Verbindlich sind [`docs/SPEC.md`](../../docs/SPEC.md) §5, [`D-207`](../../docs/entscheidungen/D-207-store-kern.md) und [`capabilities.toml`](../../capabilities.toml). Offene Arbeit steht nur in [`BACKLOG.md`](BACKLOG.md).

Der Store-Kern (Format 8) ist gegen Prozessabsturz und Fehlerinjektion geprüft; Stromausfall-Festigkeit auf Blockgeräten und Dauerhaftigkeit bei 100.000 Dokumenten sind noch nicht nachgewiesen (Abnahme `B-539`). (Ring 1, Klasse B, `#![forbid(unsafe_code)]`, `C-01` in [`docs/CLAIMS.md`](../../docs/CLAIMS.md)).

## Zwei Kerne, ein Crate

| | Alter Kern (heute aktiv) | Neuer Kern (Entwurf, `D-207`) |
| --- | --- | --- |
| Format | `STORE_FORMAT = 8` | Zielformat 9 |
| Wahrheit | SSTables **und** `CSG2`-Segmente | ein anfügendes Wert-Log |
| Veröffentlichung | Manifest und mehrere Dateien | Superblock mit zwei Plätzen |
| Indizes | Teil der Wahrheit | ersetzbarer Cache |
| Pflege | Abnahme `B-539`, Korrekturen für deren Befunde | nur falls die Abnahme zum Neubau führt: Wellen 0 bis 3, `B-527` bis `B-538` |

Vom neuen Kern ist noch **kein Code** vorhanden. Alles Weitere auf dieser Seite beschreibt den alten Kern.

## Schreibpfad (alter Kern)

Einziger Produktionsschreibpfad ist `LsmStorage::submit_commit(CommitRequest)`:

1. Der Writer-Aktor prüft die Anfrage und vergibt `CommitSeq` und `ChunkSlot`.
2. Ein `MFW5`-Frame je Commit wird geschrieben und je Gruppe per `fdatasync` bestätigt.
3. Der `CommitApplier` wendet den Commit auf die Sichten an, danach steigt `visible_seq`.

Flush schreibt unveränderliche SSTables und `CSG2`-Segmente, das Manifest verweist auf sie. Andere Formate als 8 werden abgelehnt.

## Wiederherstellung nach Absturz (alter Kern)

Beim Öffnen entscheidet `src/lsm/recovery.rs` je Befund am WAL-Ende:

| Befund im letzten Segment | Verhalten |
| --- | --- |
| Nur Nullen oder leer | Segment war vorbereitet und unbeschrieben, wird entfernt |
| Abgerissener Header, dahinter nur Nullen | kein bestätigter Commit möglich, wird entfernt und in `wal_torn_tail_total` gezählt (`D-183`) |
| Abgerissener letzter Frame | wird abgeschnitten und in `wal_torn_tail_total` gezählt |
| Mehrdeutiger Rest | `WalTailPolicy`: `Quarantine` (Standard) oder `Fail` |
| Schaden vor einem gültigen Frame | Öffnen schlägt mit `WalCorruption` fehl |

## Module (alter Kern)

| Modul | Verantwortung | Im neuen Kern |
| --- | --- | --- |
| `lsm` | `LsmStorage`, Schreib-Aktor, Flush, Recovery, Segment-Merge | ersetzt |
| `wal` | `MFW5`-Format, Reparatur | ersetzt |
| `memtable`, `sstable` | Schlüssel-Wert-Pfad | ersetzt, S3-FIFO-Cache bleibt |
| `csg2`, `segments`, `vis_table`, `time_index` | Segmentcontainer, Sichtbarkeit, Zeitindex | Index-Cache |
| `manifest` | Veröffentlichung von Dateien, Formatprüfung | Superblock und Checkpoint |
| `erasure` | Löschkern mit Lesesperre und physischem Entfernen | ein Löschlauf, Lesesperre bleibt |
| `compaction` | Zusammenführen von SSTables | Umlagern |
| `txn`, `tenant_codec` | Transaktionsschicht, Mandantenpräfix | entfällt |
| `io_seam`, `budget`, `key_source`, `sync` | Dateisystem-Naht, Budget, Schlüsselquelle, Lock-Fassade | bleibt |

## Features

`default = []`. `test-hooks`, `fault-injection` und `memory-only-storage` sind reine Testschalter und dürfen nicht in das Release gelangen.

## Grenzen

- Keine Vektor- oder Textlogik, keine Rechtsbegriffe, kein Netzwerk.
- Beschädigte Daten werden erkannt, nicht repariert.
- Bekannte Schwäche: Das Manifest kann nach einem Absturz auf eine fehlende Datei zeigen; das Öffnen schlägt dann fehl (`B-511`, wird in der Abnahme `B-539` gesucht).
- 100.000 Dokumente überschreiten derzeit das RAM-Budget.
- Garantien beim Löschen: SPEC §9.2. Stromausfall: [`D-183`](../../docs/entscheidungen/D-183-stromausfall-gate.md).

## Tests

```sh
tools/cc/iso.sh cargo test -p contextra-store --locked --test core -- <filter>
# Stromausfall-Gate, jeder Byte-Offset, je Variante einzeln:
tools/cc/iso.sh cargo test -p contextra-store --locked --test core -- --ignored p6_full_single_op
```
