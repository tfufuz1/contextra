---
title: "Systemüberblick"
kind: spec
status: normativ
source: MSA v2.0 §1
---

## 1. Systemüberblick

Contextra ist eine eingebettete Speicher- und Abrufmaschine für RAG-Agenten. Rust, Edition 2021, MSRV 1.89, `MIT OR Apache-2.0`, Workspace-Version 0.1.0, 18 Crates plus `benchmarks/contextra-bench` (19 Mitglieder, `default-members` ohne Bench), rund 173 000 Zeilen in `crates/*/src`.

**Produktziele (messbar, gelten für jedes WP).**

- (a) Kein Datenverlust bei Crash an irgendeiner Stelle der Crash-Matrix (§6.6, §5.8).
- (b) Gelöschte Daten sind nach `Gated` in allen Schichten nicht lesbar (G1) und nach `Sealed` physisch nicht auffindbar (G3, Canary `T-DEL-1`).
- (c) Kein Panic im Produktionspfad.
- (d) Deterministische Testbarkeit: Zeit, Zufall und I/O sind injiziert.

---
