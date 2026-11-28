---
title: "WP-VEC-01 Feature- und Abhängigkeitsmodell (FND-VEC-01, FND-VEC-10)"
kind: wp
status: offen
id: WP-VEC-01
verified_at: null
spec_basis: d9ebd1192
source: Vector-Spez.
---

# WP-VEC-01 — Feature- und Abhängigkeitsmodell (FND-VEC-01, FND-VEC-10)

**Ziel:** Der Crate ist wirklich autark. Die Workspace-Integration ist ein Adapter.

**Spezifikation**

1. Neuer eigener Fehlertyp `VecError` (siehe WP-VEC-06) und eigene Kern-Typen (`DocId`, `TxId`, `Clock`, `MetricsSink`-Traits liegen bereits in `types.rs`/`contract.rs`, prüfen, dass sie nicht aus `contextra_*` re-exportiert werden).
2. Alle `use contextra_*` verschwinden aus den Kernmodulen. Sie wandern nach `src/compat/` (`#[cfg(feature = "ports-compat")]`): `impl From<VecError> for ContextraError`, Adapter für `contextra_ports::{Clock, MetricsSink, VectorIndex}`, Anbindung an `contextra_mvcc::SequenceLog` (Der Index nutzt `SequenceLog` in `ColdState`. Entweder ersetzt durch Trait `SequenceSource` im Kern oder das Feld wird in `compat` gekapselt.)
3. Features:
   - `std` (default), `mmap` (aktiviert `memmap2` als optionale Dep und den mmap-Pfad), `serde` (optional Dep), `tracing` (optionale Dep, sonst No-op-Makro-Shim), `ports-compat`, `docid-128`, `experimental-*`, `partial-index-rebuild`.
   - Leere Features (`inspect`, `graph`) entfernen oder implementieren; `simd` in der Doku entfernen oder real an `contextra-simd` anbinden (Adapter `DistanceFn`, siehe README-Muster).
4. `default = ["std"]`. Der Workspace aktiviert `ports-compat` explizit in den abhängigen Crates (`contextra-db`, `contextra-engine`, …).
5. `#![doc = include_str!("../README.md")]`, damit README-Beispiele als Doctests laufen. `lib.rs`-Kopfkommentare korrigieren (RAM/mmap, SIMD).

**Akzeptanzkriterien**

- `cargo hack check -p contextra-vector --each-feature` und `--no-default-features --features std` sind grün.
- `grep -r "contextra_" src/ | grep -v compat/` liefert nichts (CI-Check).
- README-Doctest läuft mit `default-features = false`.
