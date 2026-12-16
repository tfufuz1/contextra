# D-205 — Relationen, Ableitungskaskade und Pfadsuche in der Engine

**Status:** Angenommen, 2026-12-16 · **Ergänzt:** `D-180`, `D-197`, `D-200` (Naht 1), `D-202` (Ebene 1) · **SPEC:** §2, §7.1

## Kontext
Bitemporale Kanten, Hyperkanten, kaskadierende Invalidierung und PathRAG waren bis `d73cbe0c87` in `contextra-graph` vorhanden und hingen am alten Store mit eigenem Schreibpfad. Ein Rückimport hätte einen zweiten Persistenz- und Löschpfad neben `submit_commit` geschaffen.

## Entscheidung
1. Relationen und `derived_from` stehen validiert unter dem reservierten Schlüssel `_ctx.relations` in den Metadaten des Chunks, zu dem sie gehören. Sie werden mit dem Chunk committet, ersetzt, zurückgezogen und gelöscht. Kein neues Plattenformat (`STORE_FORMAT` bleibt 8), keine Kante `contextra-engine` → `contextra-graph`.
2. Der Index ist eine abgeleitete RAM-Sicht des `EngineApplier` und entsteht beim Öffnen aus den Datensätzen neu.
3. Lesewege (`relations_of`, `find_paths`) arbeiten auf sichtbaren Chunks und filtern nach `TimeScope` (Gültigkeitszeit und Kenntniszeit). Die Pfadsuche ist in Tiefe, Verzweigung und Ergebniszahl begrenzt.
4. `delete_cascade` und `erase_cascade` erfassen transitive Ableitungen über `derived_from`, bei `erase_cascade` auch bereits zurückgezogene. Die Kaskade ist eine Folge einzelner Commits mit der Wurzel zuletzt: nicht atomar, aber nach Abbruch durch Wiederholen abschließbar.

## Abnahme
`crates/contextra-engine/tests/relations.rs`, darunter Neustart, Verdichtung, Ersetzen und physisches Löschen.
