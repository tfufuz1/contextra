# D-196 — `mmap` im SSTable-Lesepfad

**Status:** Angenommen, 2026-12-15, Umsetzung `B-501` · **Ergänzt:** `D-174` · **SPEC:** §5.1

## Kontext
Die SPEC nannte `pread` mit Block-Cache als Standard. Das stimmt für SSTables nicht: `BlockSource::open` in `crates/contextra-store/src/sstable/reader.rs` bildet die Datei auf dem echten Dateisystem **immer** ab und liest nur im Fehlerfall und mit Test-Dateisystemen per `read_at` (**Statisch geprüft**). Die Fehlertests laufen somit auf einem anderen Lesepfad als das Produkt. Ein Schalter fehlt.

## Optionen
- **A: `mmap` als Standard anerkennen.** Verworfen: Unter Windows lässt sich eine abgebildete Datei nicht löschen, das trifft `Purged` direkt. Ein Lesefehler beendet den Prozess mit `SIGBUS`, statt einen Fehler zu liefern.
- **B: `read_at` als Standard, `mmap` als Schalter.** Gewählt.

## Entscheidung
1. `LsmConfig` bekommt einen Schalter für `mmap`, Vorgabe aus. Produkt und Fehlertests nutzen dann denselben Lesepfad.
2. Vorher und nachher wird auf R1 gemessen: Punktzugriff p95, Kaltstart, RSS. Wird ein Pflichtwert aus SPEC §7 erst durch die Umstellung verfehlt, entscheidet eine neue Entscheidung, nicht ein stiller Verbleib.
3. Unter Windows ist der Schalter wirkungslos und meldet das beim Öffnen als Fehler.

## Abnahme
Test: Mit Vorgabe ist keine SSTable abgebildet. Messwerte vorher und nachher liegen vor.
