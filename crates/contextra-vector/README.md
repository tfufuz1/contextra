# contextra-vector

> **Rev. 13:** Disposition: umbauen (`D-132`). Umsetzungsschritte in [`PLAN.md`](PLAN.md); bei Widerspruch gilt der Plan (Rang 4) vor dieser Datei (Rang 6).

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

- `default = ["mmap", "ports-compat"]`
- `mmap`: Snapshot-Zugriff per Memory-Mapping über `contextra-sys`.
- `ports-compat`: Anbindung an `contextra-ports`/`contextra-types` (`VectorIndex`, Erasure-Adapter).
- `docid-128`: 128-Bit-Dokument-IDs.
- `partial-index-rebuild`: Partieller Rebuild, opt-in (VETO-F02).

Distanzen werden über `contextra-simd` berechnet; der Crate selbst enthält kein `unsafe`.

## Schnelleinstieg

Lauffähiges Minimalbeispiel: [`examples/standalone_vector.rs`](examples/standalone_vector.rs).
