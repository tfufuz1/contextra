# contextra-vector

> Beschreibend (Rang 6). Verbindlich sind [`docs/SPEC.md`](../../docs/SPEC.md), [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) und [`capabilities.toml`](../../capabilities.toml). Offene Arbeit steht nur in [`BACKLOG.md`](../../BACKLOG.md).

Vektorsuche und Indexierung (HNSW, SQ8-Quantisierung, ACORN-Filtersuche).

Normativitätsklasse: **Klasse A – Autarker Baustein** (`capabilities.toml`, SPEC §4.3, §11.4).

## Rolle & Zweck
`contextra-vector` ist ein vollständig isolierter, kopierbarer Vektorindex-Baustein des Contextra-Ökosystems. Er bietet speichereffiziente Vektorsuche und Indexierung (Hierarchical Navigable Small World, HNSW) mit skalarer Quantisierung (SQ8) und konfigurierbaren Distanzmetriken (Kosinus, Euklidisch, Skalarprodukt).

Der Baustein kann isoliert in beliebigen Rust-Systemen als eigenständige Vektor-Engine betrieben werden.

## Baukasten-Profil (Klasse A)
- **Ring:** Ring 0 (autarkes Triebwerk)
- **Status:** 🟡 Autarkie in Arbeit: `contextra-types`/`-sys` werden im Kern noch ungegatet genutzt (siehe Implementierungsspezifikation WP-1); `cargo check --no-default-features --features std` ist noch nicht grün.
- **Sicherheits-Invariante:** `#![forbid(unsafe_code)]`
- **Zero-Panic-Doktrin:** Kein `unwrap()`, `expect()`, `panic!` im Produktionscode.
- **Abhängigkeiten (Produktion):** Reine Standard- und Third-Party-Bibliotheken (`ahash`, `parking_lot`, `thiserror`, `blake3`, `zeroize`, `roaring`). Interne Abhängigkeiten sind als optional deklariert, im Kern aber noch nicht vollständig hinter `ports-compat` gekapselt (WP-1).

## Features

- `default = []`
- `mmap` (Opt-in): Snapshot-Zugriff per Memory-Mapping über `contextra-sys`. Entfällt mit dem neuen Store-Kern (`B-356`, `D-207`).
- `rabitq` (Opt-in, 1.2): RaBitQ-Quantisierer, noch ohne Messung.

## Lesepfad und Speichergrenzen (`D-174`)

Ohne `mmap` liest `MmapIndex` die HNSW-Datei per `pread` über einen Block-Cache (4-KiB-Blöcke,
S3-FIFO). Das Byte-Budget je geladener Datei steht in `HnswConfig::block_cache_bytes`
(Standard 64 MiB, `0` schaltet den Cache ab); jeder Block wird mit 128 Byte Verwaltung angerechnet.
`MmapIndex::cache_stats()` meldet Belegung, Treffer und Verdrängungen. Lesefehler werden
weitergereicht und nicht gecacht.

**Soll (`D-207`, `B-350`, `B-356`):** Im RAM liegen nur SQ8-Codes und Graphtopologie. `f32` steht genau einmal auf der Platte, im Log-Record des Stores. Dateien schreibt nur noch der Store.

## Flat-Schwelle

Der Standardwert von `VectorConfig::flat_threshold` (`FLAT_THRESHOLD_BY_BUDGET`) leitet die Grenze
zwischen Flat-Scan und HNSW aus `DEFAULT_FLAT_BUDGET_BYTES` (30 720 000 Byte) ab:
Budget / (Dimension × 4). Das sind 20 000 Vektoren bei 384, 10 000 bei 768 und 5 000 bei
1536 Dimensionen. Ein expliziter Wert gilt weiterhin als Stückzahl.

Distanzen werden über `contextra-simd` berechnet; der Crate selbst enthält kein `unsafe`.

## Schnelleinstieg

Lauffähiges Minimalbeispiel: [`examples/standalone_vector.rs`](examples/standalone_vector.rs).
