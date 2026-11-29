# AGENTS.md — `contextra-vector`

> Crate-spezifische Anweisungen. Ergänzen `/AGENTS.md` und `/CLAUDE.md`. Bei Widerspruch gilt die Rangfolge aus `docs/SPEC.md` §2: Norm → `capabilities.toml` → Code am HEAD → Detaildokumente.

| Merkmal | Wert |
| --- | --- |
| Pfad | `crates/contextra-vector` |
| Ring / Klasse | Ring 0 / A |
| Reife (Manifest) | beta |
| Unsafe | nein (Workspace-Lint `unsafe_code = deny`) |
| Interne Abhängigkeiten (Obergrenze, Manifest) | `contextra-crypto`, `contextra-mvcc`, `contextra-ports`, `contextra-simd`, `contextra-sync`, `contextra-sys`, `contextra-types` |
| Features (`Cargo.toml`) | `default`, `diskann`, `docid-128`, `experimental`, `experimental-diskann`, `experimental-predicate-augmented-search`, `experimental-rabitq`, `graph`, `inspect`, `mmap`, `partial-index-rebuild`, `ports-compat`, `quantize-rabitq`, `serde`, `std`, `tracing` |
| Detailspezifikation | `docs/contextra-vector – Spezifikation Ist- und Soll-Zustand.md` |
| Testbefehl | `cargo test -p contextra-vector --locked` |

## Zweck und Module
`hnsw` (inkl. `erasure`), `diskann` (experimentell), `distance`, `quantize` und `quantize_rabitq`, `persistence` (`HnswHeader`, `MmapIndex`), `acorn` (prädikat-gefilterte Suche), `candidate_stream`, `compute_pool`, `partial_rebuild`, `types`, `contract`.

## Harte Invarianten
- **INV-HNSW-SLOT-1:** Slots werden erst nach einem Rebuild wiederverwendet.
- **INV-VEC-ZEROIZE-1:** Gelöschte Vektoren werden sofort genullt.
- **INV-VEC-CONNECTIVITY-1:** Ein teilweiser Neuaufbau erhält die Konnektivität.
- **VETO-F02:** Das Feature `partial-index-rebuild` darf nicht Default werden, bevor `test_partial_rebuild_recall_regression()` über mehr als 30 Tage stabil grün war und ein ADR die Freigabe bestätigt.

## Pflichten
- Jede Änderung an Graph-Konstruktion oder Persistenz wird mit Recall-Messungen belegt. Baseline: `benchmarks/contextra-bench/baseline_recall.json`. Recall-Regressionen sind Blocker.
- Das Format von `HnswHeader` ist versioniert.
- Ports-Kompatibilität über das Feature `ports-compat`.

## Verifikation
- `cargo test -p contextra-vector --locked`
- `cargo test -p contextra-vector --features experimental --locked`
- `cargo bench -p contextra-vector` (11 Benchmark-Dateien)
- Recall-Vergleich gegen `benchmarks/contextra-bench/baseline_recall.json`

## Optimierungsfokus
Parameter `M`, `efConstruction`, `efSearch` nach der Recall-Latenz-Kurve; Speicherlayout für Cache-Lokalität; Quantisierung mit Rerank-Strategie.

## Bekannte Befunde
- Detailspezifikation ist `docs/contextra-vector – Spezifikation Ist- und Soll-Zustand.md`. Die ältere Implementierungsspezifikation vom 27.11. ist überholt.
- Das Manifest erlaubt zusätzlich `crypto`; SPEC §3.1 nicht (E-12, Drift).
