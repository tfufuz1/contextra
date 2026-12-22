# D-220 — PDF-Objektströme: Prüfung im Ladefilter, vollständige Grenze nur im getrennten Prozess

**Status:** Angenommen 2026-12-22 · **SPEC:** §6.2 · **Backlog:** `B-604`, `B-606` (`contextra-ingest`)

## Kontext

`lopdf` 0.48 legt alle Objekte eines Objektstroms an, während das Dokument geladen wird. Viele Verzeichniseinträge auf dasselbe Objekt vervielfachen den Speicher, obwohl der Strom unter der Grenze von 16 MiB bleibt.

Am Code belegt (`reader.rs`, `object_stream.rs`): `load_objects_raw` und `load_encrypted_document` rufen den Ladefilter **vor** `ObjectStream::new_with_limit` auf. Das Verzeichnis lässt sich dort also lesen und begrenzen. `Reader::object_stream` ruft den Filter dagegen nicht auf. Diesen Weg nimmt `lopdf`, wenn beim Lesen eines Stroms `/Length` auf ein Objekt in einem Objektstrom verweist.

## Festlegung

1. Der Ladefilter zählt die Einträge aller Objektströme (höchstens 500 000) und verwirft Ströme, in denen zwei Einträge am selben Objekt beginnen. Leerraum und Kommentare vor einem Objekt zählen dabei nicht.
2. Eine harte Speichergrenze für PDF gibt es nur in einem getrennten Prozess mit Speicherlimit. Er wird nicht gebaut, solange PDF nur aus Ordnern eingelesen wird, die der Betreiber selbst wählt.

## Restrisiko

- **Weg am Filter vorbei.** Ein Strom mit `/Length n 0 R`, dessen Objekt `n` laut Querverweisstrom in einem Objektstrom liegt, lässt diesen Strom ungeprüft anlegen. Je Strom gilt nur die Bytegrenze. Verweist dessen Verzeichnis oft auf ein großes Objekt, kann der Speicher ausgehen, bevor der Filter den Strom später verwirft. Statisch gelesen, nicht mit einer Datei nachgestellt.
- **Geschachtelte Objekte.** Einträge, die auf die Ebenen einer Schachtelung zeigen, beginnen an verschiedenen Stellen und lesen den inneren Inhalt je Ebene erneut. Die Schachtelungsgrenze des Parsers (`MAX_BRACKET = 100`) begrenzt den Faktor.

## Abnahme

`tests/angriffe.rs`: `pdf_objektstrom_mit_geteiltem_objekt_wird_abgewiesen`, `pdf_objektstrom_mit_zu_vielen_eintraegen_ist_limit`.
