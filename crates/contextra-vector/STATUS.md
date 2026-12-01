# STATUS.md — `contextra-vector` (Live-Board)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.0, HEAD `a4dfa1e79`).

## 1. Gesamtstand
- **Phase:** MSA v3.0 Abgleich abgeschlossen; **0/4 WPs** umgesetzt.
- **Aktive Blocker:** Compile-Fehler in `src/diskann/vector_index_impl.rs:184` (`E0308`) und 2 rote Mmap-Tests (`WP-01` / `R0.1`).

## 2. Work-Package-Board
| WP-ID | Titel | Status | Owner/Lock | Berührte Dateien | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|
| `WP-01` | `diskann` Compile-Fix, `mmap`-Kopplung, 2 Mmap-Tests (`R0.1`) | **TODO** | – | `Cargo.toml`, `diskann/vector_index_impl.rs`, Mmap-Tests | – | `:184` fixen + Mmap-Tests grün machen |
| `WP-02` | Erasure-Rückbau (`D-34`, `R1.4`) | **TODO** | – | `lib.rs`, `compat/`, `hnsw/` | `WP-01` | `HnswErasure`/`Purger`/`Scanner` raus |
| `WP-03` | HNSW-Read-Path & `RaBitQ` raus (`D-33`, `R2.5`) | **TODO** | – | `hnsw/core_search.rs`, −`quantize_rabitq.rs`, `Cargo.toml` | `WP-02` | Arena-Mutation raus, Scratch-Buffer |
| `WP-04` | 8-Kern-Contention-Messung (`D-35`, `R2.5`) | **TODO** | – | `benches/hnsw_bench.rs` | `WP-03` | Re-Messung auf ≥ 8 Kernen |

## 3. Offene Übergaben / Handoff-Notizen
- `[2026-12-01] [principal-eng] [MSA-v3.0]`: `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md`, `AGENTS.md` gemäß `docs/SPEC.md` erstellt/aktualisiert (tote Referenz `docs/contextra-vector – Spezifikation Ist- und Soll-Zustand.md` entfernt).
