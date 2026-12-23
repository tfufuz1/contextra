# contextra-vector

> Beschreibend (Rang 6). Verbindlich sind [`docs/SPEC.md`](../../docs/SPEC.md), [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) und [`capabilities.toml`](../../capabilities.toml). Offene Arbeit steht nur in [`BACKLOG.md`](../../BACKLOG.md).

Vektorsuche und Indexierung (HNSW, SQ8-Quantisierung, ACORN-Filtersuche).

Normativitätsklasse: **Klasse A – Autarker Baustein** (`capabilities.toml`, SPEC §4.3, §11.4).

## Rolle & Zweck
`contextra-vector` ist ein vollständig isolierter, kopierbarer Vektorindex-Baustein des Contextra-Ökosystems. Er bietet speichereffiziente Vektorsuche und Indexierung (Hierarchical Navigable Small World, HNSW) mit skalarer Quantisierung (SQ8) und konfigurierbaren Distanzmetriken (Kosinus, Euklidisch, Skalarprodukt).

## Baukasten-Profil (Klasse A)
- **Ring:** Ring 0 (autarkes Triebwerk)
- **Sicherheits-Invariante:** `#![forbid(unsafe_code)]`
- **Zero-Panic-Doktrin:** Kein `unwrap()`, `expect()`, `panic!` im Produktionscode.
- **Abhängigkeiten (Produktion):** `contextra-types`, `contextra-ports`, `contextra-simd`; extern `parking_lot`, `thiserror`, `blake3`, `zeroize`, `roaring`, `serde`, `tracing`.

## Features

- `default = []`
- `rabitq` (Opt-in, 1.2): RaBitQ-Quantisierer, noch ohne Messung.
- `adaptive-ef` (Opt-in, 1.2): adaptives `ef` für die Schattenmessung.

## Speicher und Persistenz

Der Index liegt im RAM und schreibt keine Dateien. Im SQ8-only-Betrieb liefert `VectorWriter::to_cache` die Nutzlast für den `IndexCache`-Port, `VectorWriter::from_cache` lädt sie ohne Neuaufbau; jede Abweichung ist ein `CacheMiss` (`B-43e`, noch ohne Aufrufer in der Engine).

**Soll (`D-207`, `B-350`):** Im RAM liegen nur SQ8-Codes und Graphtopologie. `f32` steht genau einmal auf der Platte, im Log-Record des Stores. Dateien schreibt nur der Store.

## Flat-Schwelle

Der Standardwert von `VectorConfig::flat_threshold` (`FLAT_THRESHOLD_BY_BUDGET`) leitet die Grenze
zwischen Flat-Scan und HNSW aus `DEFAULT_FLAT_BUDGET_BYTES` (30 720 000 Byte) ab:
Budget / (Dimension × 4). Das sind 20 000 Vektoren bei 384, 10 000 bei 768 und 5 000 bei
1536 Dimensionen. Ein expliziter Wert gilt weiterhin als Stückzahl.

Distanzen werden über `contextra-simd` berechnet; der Crate selbst enthält kein `unsafe`.

## Schnelleinstieg

Lauffähiges Minimalbeispiel: [`examples/standalone_vector.rs`](examples/standalone_vector.rs).
