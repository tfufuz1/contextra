# Backlog: `contextra-simd`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-simd --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-simd`).
- **Änderungen wirken auf:** `vector`.
- **Neue Kennungen:** `B-250` bis `B-299`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-251` | P0 | `tests/kernel_ulp_randlaengen.rs`: fehlerhaftes `1e-4`-Orakel bei Auslöschung (`dot n = 385`) auf exaktes `f64`-Orakel mit Higham-/Higham-Mary-Schranke ($\propto \sqrt{n} \cdot u \cdot \sum |a_i b_i|$) sowie expliziten 0-ULP-Tail-Test für `n - 1` umstellen. | — | `D-208` | Verifiziert |
| `B-250` | P1 | ARM64-NEON-Kerne für `u8` (SQ8: `dot_product_u8`, `euclidean_distance_sq_u8`, `cosine_similarity_parts_u8` via `sdot`/`udot` ab ARMv8.2+ Orin NX und `vmull_u8`+`vpadalq_u16` für ARMv8.0 Cortex-A53) und `f32_bytes` inkl. Skalar-Differenztests ergänzen. | — | `D-201`, `D-208` | Statisch geprüft |
| `B-252` | P1 | 4-Vektor-Batch-Kerne (`u8 × i8`) für AVX2 (`vpmaddubsw`), AVX-512-VNNI (`vpdpbusd`) und NEON, vektorisiertes `euclidean_distance_sq_f32_u8` sowie branchlose SIMD-Finite-Prüfung per Bitmaske (`0x7F80_0000`) implementieren. | `B-250` | `D-208` | Statisch geprüft |
| `B-58a` | P1 | Cross-ISA-Determinismus (`x86_64 == aarch64`): bit-exakte `i32`-Akkumulation für SQ8-Bulk-Scans sowie feste, FMA-freie `f64`-Reduktion für Top-`3·k`-`f32`-Rescoring bereitstellen. Vertrag: Wurzel, `B-58`. | `B-250` | `D-208` | Soll |
| `B-53c` | P4 | `API.md` ist veraltet: aus dem Code neu schreiben oder entfernen und auf Rustdoc verweisen. | — | `D-119` | Statisch geprüft |

## Spezifikationen

### `B-250`: ARM64-NEON-`u8` (SQ8) & `f32_bytes`-Kerne

- **Befund (Statisch geprüft):** In `src/kernels/neon.rs` und `src/dispatch.rs:200-203` existieren auf `aarch64` derzeit nur `f32`-NEON-Kerne; `u8` (SQ8) und `f32_bytes` fallen auf `scalar::*` zurück.
- **Zieldateien:** `src/kernels/neon.rs`, `src/dispatch.rs`.
- **Umsetzung:**
  1. `dot_product_u8_neon`, `euclidean_distance_sq_u8_neon`, `cosine_similarity_parts_u8_neon` mittels `core::arch::aarch64::*` (`vld1q_u8`, `vmull_u8` / `vpadalq_u16` bzw. `vdotq_u32` unter Feature `dotprod` mit Runtime-Check `is_aarch64_feature_detected!("dotprod")`, sonst NEON-Baseline).
  2. `*_f32_bytes_neon` (unaligned byte-slice `f32` loads via `vld1q_u8` + `vreinterpretq_f32_u8`).
  3. In `dispatch.rs` für `aarch64` alle `KernelTable`-Slots auf die NEON-Kerne verdrahten.
- **Tests:** Differenztests (proptest / feste Dimensionen `1..512`, inkl. `384`, `768`, `1536`) gegen `scalar::*` mit exakt gleicher Summe für `u8` (keine Rundungsabweichung bei Ganzzahlen) und `≤ 1e-5` bei `f32_bytes`. `tests/no_finite_check_in_kernels.rs` bleibt grün.

## Wissen für Änderungen

- Eine der Unsafe-Inseln (`INV-UNSAFE-1`): jeder `unsafe`-Block trägt einen `// SAFETY:`-Kommentar.
- Kernels prüfen bewusst nicht auf `NaN`/`Inf`, das sichert `tests/no_finite_check_in_kernels.rs`.
