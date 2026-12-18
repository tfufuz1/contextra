# D-185 — Deterministisches Hashing

**Status:** Angenommen, ergänzt 2026-12-17 (`D-207`) und 2026-12-18 (`D-208`), Umsetzung `B-44`, `B-58` · **SPEC:** §4 R-3, §10.2 (Gate A-2, A-5)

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
1. `contextra-types` erhält `DetMap` und `DetSet` mit festem Seed. Sie ersetzen die doppelten Helfer in `crates/contextra-store/src/erasure/gate.rs` und `crates/contextra-vector/src/fixed_hasher.rs`. Im neuen Store-Kern entfallen `ahash`, `rand` und `TxBuffer` vollständig (`D-207`). `XxHash3_64` im MemTable-Sharding bleibt und wird nicht durch `foldhash` ersetzt (`D-208` §1.3).
2. Wer über eine Map iteriert und damit Ausgabe, Persistenz oder Auswahl beeinflusst, nutzt `BTreeMap` oder sortiert danach total.
3. `clippy.toml` verbietet die Konstruktoren mit Zufallsseed, sobald die Stellen umgestellt sind.
4. **Fester Seed heißt: kein Schutz gegen gezielte Kollisionen.** Maps mit fremdbestimmten, unbegrenzten Schlüsseln nutzen deshalb `BTreeMap`.
5. **Cross-ISA-Determinismus (`D-208`, `B-58`, Gate A-5):** SQ8-Bulk-Scans akkumulieren bit-exakt in `i32`; Top-`3·k`-`f32`-Rescoring nutzt feste, FMA-freie `f64`-Reduktion, sodass Rankings über AVX-512, AVX2, NEON und Scalar identische SHA-256-Digests liefern (`EXP-4`).

## Abnahme
Lint einmal absichtlich rot. Gleiche Eingabe ergibt in zwei Prozessen bytegleiche Suchergebnisse.
