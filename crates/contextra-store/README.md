# contextra-store

> Beschreibend (Rang 6). Verbindlich sind [`docs/SPEC.md`](../../docs/SPEC.md) §5, [`D-211`](../../docs/entscheidungen/D-211-single-truth-8r-architekturentscheid.md), [`docs/SPEC-IMPL-8R.md`](../../docs/SPEC-IMPL-8R.md), [`D-207`](../../docs/entscheidungen/D-207-store-kern.md) §1.5 und [`capabilities.toml`](../../capabilities.toml). Offene Arbeit steht nur in [`BACKLOG.md`](BACKLOG.md).

Der Store-Kern (Format 8) ist gegen Prozessabsturz und Fehlerinjektion geprüft; Stromausfall-Festigkeit auf Blockgeräten und Dauerhaftigkeit bei 100.000 Dokumenten sind noch nicht nachgewiesen (Abnahme `B-539`). (Ring 1, Klasse B, `#![forbid(unsafe_code)]`, `C-01` in [`docs/CLAIMS.md`](../../docs/CLAIMS.md)).

## Architektur-Entwicklung (`D-211` `Single-Truth-8R`)

| | Ist-Stand am HEAD | Ziel 1.0 (`Single-Truth-8R`, `D-211`) | Bedingter Fallback `O2` (`Format 9S`, `D-207`) |
| --- | --- | --- | --- |
| Format | `STORE_FORMAT = 8` (`MANIFEST` v1/v2) | `STORE_FORMAT = 8` (`MANIFEST` v3) | Zielformat 9 (`store.sb`) |
| Wahrheit | `SSTable V5` **und** `CSG2`/`ACT7` | **`MFW5`-WAL + `SSTable V5`** (alleinige Wahrheit) | Wert-Log + `KeyRunShard`s |
| Veröffentlichung | Manifest + `pending-delete.list` | Atomares `MANIFEST` v3 (`BLAKE3` + `DurableFileWitness`) | 2×4-KiB-Ping-Pong-Superblock |
| Indizes | `CSG2`-Segmente fest gekoppelt | Ersetzbarer `IndexCache` (`Kind 4`, `Z-9`) | Ersetzbarer `IndexCache` (`Kind 4`, `Z-9`) |
| Threading & Deps | `tokio` (`spawn_blocking`) | Synchron (`ctx-commit`/`ctx-maint`, `0 tokio`, `0 unsafe`) | Synchron (`0 tokio`, `0 unsafe`) |
| Status | Aktiv im Arbeitsbaum | **Verbindliche 1.0-Umsetzung** (Phasen 0–4) | Nur bei Eskalation nach `D-207 §1.5` (0 Code) |

Alles Weitere auf dieser Seite beschreibt den aktuellen Arbeitsbaum vor Abschluss von Phase 3.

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
| Header genullt, dahinter Reste ohne Frame-Kopf | `WalTailPolicy` für das ganze Segment (`B-52`) |
| Nur der Anfang des letzten Frames | wird abgeschnitten und in `wal_torn_tail_total` gezählt |
| Schaden in der letzten Schreibgruppe | `WalTailPolicy`: `Quarantine` (Standard, sichert alles ab der Stelle) oder `Fail` |
| Schaden vor der bestätigten Grenze eines späteren Frames | Öffnen schlägt mit `WalCorruption` fehl (`B-551`) |

Das `MANIFEST` nennt, bis wohin das WAL beim letzten Flush dauerhaft war (`B-588`). Endet oder bricht das WAL davor, oder fehlt dieses Segment, ist das `WalCorruption` unter jeder `WalTailPolicy`.

In jedem früheren Segment ist Schaden immer `WalCorruption`, ebenso eine Lücke zwischen zwei Segmenten (`B-587`). Ein WAL anderer Version als 2 wird mit `UnsupportedStoreVersion` abgelehnt, bevor sich etwas ändert.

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
- Löschen: SPEC §9.2 beschreibt das Soll samt Garantiegrenze; Kryptolöschung ist nicht angeschlossen. Ist-Stand: [`docs/BETRIEB-LOESCHUNG.md`](../../docs/BETRIEB-LOESCHUNG.md). Stromausfall: [`D-183`](../../docs/entscheidungen/D-183-stromausfall-gate.md).

## Tests

```sh
tools/cc/iso.sh cargo test -p contextra-store --locked --test core -- <filter>
# Stromausfall-Gate, jeder Byte-Offset, je Variante einzeln:
tools/cc/iso.sh cargo test -p contextra-store --locked --test core -- --ignored p6_full_single_op
```
