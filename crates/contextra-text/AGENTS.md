# AGENTS.md — `contextra-text`

> Crate-spezifische Anweisungen. Ergänzen `/AGENTS.md` und `/CLAUDE.md`. Bei Widerspruch gilt die Rangfolge aus `docs/SPEC.md` §2: Norm → `capabilities.toml` → Code am HEAD → Detaildokumente.

| Merkmal | Wert |
| --- | --- |
| Pfad | `crates/contextra-text` |
| Ring / Klasse | Ring 0 / A |
| Reife (Manifest) | beta |
| Unsafe | nein (Workspace-Lint `unsafe_code = deny`) |
| Interne Abhängigkeiten (Obergrenze, Manifest) | `contextra-ports`, `contextra-types` |
| Features (`Cargo.toml`) | `bm25f`, `default`, `docid-128`, `experimental`, `inspect`, `ports-compat`, `serde`, `std`, `tracing`, `types-compat` |
| Detailspezifikation | `docs/contextra-text-SPEC.md` |
| Testbefehl | `cargo test -p contextra-text --locked` |

## Zweck und Module
`tokenizer`, `morphology` (`compound_splitter`, `trie`, `stopwords`, `passthrough`, `metrics`), `inverted` (mit `scanner`, `purge`, `morph_index`), `bm25`, `bm25f` (Feature), `wand`, `posting_list`, `memory_index`, `erasure`, `contract`, `domain` (`medical_de`, `legal_de`). Datendateien in `data/` und `src/data/` (per `include_str!` eingebunden).

## Fachliche Schwerpunkte
BM25-Referenzwerte, WAND-Korrektheit (Differenztests in `wand_differential.rs`), Kompositazerlegung mit Abwägung zwischen Precision und Recall, Umlaut-Behandlung (ä/ö/ü/ß, ae/oe/ue/ss).

## Harte Regeln
- **Snapshot-Isolation:** Leser sehen unveränderliche `IndexSnapshot`s. Schreiber blockieren Leser nicht länger als O(1).
- Löschung läuft über Tombstones. Physische Freigabe ausschließlich über `compact`.
- Jede Scoring-Änderung braucht Referenzwerte (`bm25_reference_values.rs`) und Property-Tests.
- Morphologie-Änderungen brauchen Qualitätstests (`domain_vocab_quality.rs`) mit Vorher-Nachher-Vergleich.
- Nach jeder Tokenizer-Änderung die Fuzz-Targets `fuzz_bm25_tokenize` und `fuzz_tokenizer_smoke` ausführen.

## Verifikation
- `cargo test -p contextra-text --locked`
- `cargo test -p contextra-text --all-features --locked`
- `cargo bench -p contextra-text`

## Optimierungsfokus
Posting-Kompression; Skip-Listen; Block-Größen für WAND; Stoppwort-Lookup per Hash oder Trie.

## Bekannte Befunde
- Detailspezifikation: `docs/contextra-text-SPEC.md`.
