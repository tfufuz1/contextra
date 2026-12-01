# STATUS.md — `contextra-simd` (Live-Board)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.1, HEAD `4769da7a0`).
> Pflege-Regeln → `AGENTS.md` §2. Erledigte Details werden zu einer Zeile verdichtet.

## 1. Gesamtstand
- **Phase:** MSA v3.1 Abgleich abgeschlossen; **0/4 WPs** umgesetzt.
- **Letzter verifizierter Build-/Test-Stand:** Statischer Audit dokumentiert (`docs/SPEC.md` §4 `R-2`, §7.3, §8.3, §9 `R2.3`); `lib.rs:28-29` enthält noch `#![allow(clippy::missing_safety_doc, unused_unsafe)]`, `KernelTable` ist noch `pub`, und `compute_distance` führt `validate_vector` noch als zwei separate Passes vor `compute_distance_trusted` aus.
- **Aktive Blocker:**
  - `R2.3` / `WP-02`: Fusionierte `all_finite`-Distanzschleife erforderlich für Schwelle `compute_distance (untrusted) <= 1,2x simd_auto` (`docs/SPEC.md` §8.3).

## 2. Work-Package-Board
| WP-ID | Titel | Status | Owner/Lock | Berührte Dateien (Kurz) | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|
| `WP-01` | `SAFETY`-Doku (`R-2`) & `KernelTable` auf `pub(crate)` (`§7.3`) | **TODO** | – | `src/lib.rs`, `src/dispatch.rs`, `src/kernels/{avx2,avx512,neon}.rs` | – | `#![allow(missing_safety_doc, unused_unsafe)]` raus, `// SAFETY:` ergänzen |
| `WP-02` | Fusionierte `all_finite`-Distanzschleife (`§7.3`, `R2.3`) | **TODO** | – | `src/kernels/{scalar,avx2,avx512,neon}.rs`, `src/dispatch.rs`, `src/lib.rs` | `WP-01` | Fused-Bitcheck in Cosine/L2/Dot-Loops |
| `WP-03` | Test-Konsolidierung (`R-9`) & Differential-/NaN-Tests | **TODO** | – | `Cargo.toml`, `tests/` | `WP-02` | Fused-NaN-Differentialtests gegen Scalar |
| `WP-04` | Benchmark-Gate (`<= 1,2x simd_auto`) & Miri-Scalar-Check (`§8.1`) | **TODO** | – | `benches/simd_bench.rs`, `*.md` | `WP-03` | `simd_bench` ausführen + Doku-Sync |

## 3. Offene Übergaben / Handoff-Notizen
- `[2026-12-01] [principal-eng] [MSA-v3.1]`: Dokumentationssuite (`API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md`, `AGENTS.md`) gemäß `docs/SPEC.md` (MSA v3.1, `R-2`, `§7.3`, `§8.3`, `R2.3`) neu erstellt.
- `[2026-12-01] [principal-eng] [WP-01/WP-02 → contextra-vector]`: `KernelTable` wird `pub(crate)` (0 externe Aufrufer); `contextra-vector/src/distance.rs` nutzt weiterhin `validate_vector` / `compute_distance_trusted` / `compute_distance_f32_bytes_trusted` ohne Signaturbruch.
