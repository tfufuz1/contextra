# D-185 — Deterministisches Hashing

**Status:** Angenommen, Umsetzung `B-44` · **SPEC:** §4 R-3

## Kontext
`clippy.toml` verbietet `std`-`HashMap`/`HashSet`, nicht aber `ahash` mit Zufallsseed. Genutzt wird das in `contextra-graph` und an zwei Stellen von `contextra-store` (**Statisch geprüft**):

| Stelle | Wird iteriert? | Bewertung |
| --- | --- | --- |
| `crates/contextra-graph/src/csr/graph_index/traversal.rs` | ja, danach totale Sortierung (Score, `EntityId`) | Ergebnis deterministisch |
| `crates/contextra-store/src/txn/buffer.rs` | keine Iteration über die Maps gefunden; `to_discard` nur zum Entfernen | unkritisch |
| `crates/contextra-store/src/sstable/block_cache.rs` | keine Iteration über die Map gefunden | unkritisch |
| `crates/contextra-graph/src/csr/graph_read/pagerank.rs` | gibt die Map an Aufrufer zurück | vor Nutzung prüfen |
| weitere in `contextra-graph`: `csr/inner/cow.rs`, `csr/inner/estimate.rs`, `csr/graph_index/mutations.rs`, `csr/graph_read/mod.rs`, `ppr/types.rs`, `ppr/dense.rs` | nicht geprüft | nachgetragen 2026-12-15, Crate nicht im Produkt, Prüfung mit `B-44d` |

Ein falsches Ergebnis ist damit nicht nachgewiesen. Die Regel R-3 ist aber nicht maschinell gesichert.

## Optionen
- **A: `ahash` ganz verbieten.** Verworfen: kostet Laufzeit auf heißen Pfaden ohne Korrektheitsgewinn.
- **B: Fester Seed über einen gemeinsamen Typ, `BTreeMap` bei relevanter Reihenfolge.** Gewählt.

## Entscheidung
1. `contextra-types` erhält `DetMap` und `DetSet` mit festem Seed. Sie ersetzen die doppelten Helfer in `crates/contextra-store/src/erasure/gate.rs` und `crates/contextra-vector/src/fixed_hasher.rs`.
2. Wer über eine Map iteriert und damit Ausgabe, Persistenz oder Auswahl beeinflusst, nutzt `BTreeMap` oder sortiert danach total.
3. `clippy.toml` verbietet die Konstruktoren mit Zufallsseed, sobald die Stellen umgestellt sind.
4. **Fester Seed heißt: kein Schutz gegen gezielte Kollisionen.** Maps mit fremdbestimmten, unbegrenzten Schlüsseln nutzen deshalb `BTreeMap`. Der Transaktionspuffer (`staged`, Nutzerschlüssel) ist so ein Fall und wird beim Umstieg gemessen.

## Abnahme
Lint einmal absichtlich rot. Gleiche Eingabe ergibt in zwei Prozessen bytegleiche Suchergebnisse.
