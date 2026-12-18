# Backlog: `contextra-simd`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-simd --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-simd`).
- **Änderungen wirken auf:** `vector`.
- **Neue Kennungen:** `B-250` bis `B-299`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-250` | P1 | NEON-u8-/`f32_bytes`-Kerne sind implementiert und verdrahtet (`kernels/neon.rs`, `dispatch.rs`, `tests/neon_u8_differential.rs`). Offen: Differenztest auf aarch64-Hardware oder qemu ausführen (hier nur `clippy --target aarch64` grün, nicht ausgeführt); `udot` per Inline-Asm, weil `vdotq_u32` in 1.89 instabil ist. | — | `D-201`, `D-208` | Statisch geprüft |
| `B-252` | P1 | 4-Vektor-Batch-Kerne `batch_dot_u8_i8_x4` für AVX2 (`vpmaddubsw` mit `i16`-Sättigungsschutz), AVX-512-VNNI (`vpdpbusd`) und NEON, vektorisiertes `euclidean_distance_sq_f32_u8` sowie fused `validate_and_norm_sq_avx2`/`neon` (branchlose Bitmaske `0x7F80_0000` + L2-Norm in einem Durchlauf) implementieren (`E4`). | `B-250` | `D-208` | Statisch geprüft |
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

### `B-53c`: `API.md`

- Entfernen nach dem zentralen Vertrag `B-53` in der Wurzel-[`BACKLOG.md`](../../BACKLOG.md).
- **Hier zusätzlich zu beachten:** Dieses Crate ist eine der beiden `unsafe`-Inseln. Die Doku zu den Kernen gehört als `// SAFETY:`-Kommentar an den Block und als Rustdoc an die Funktion — nicht in eine separate Datei, die bei einer Änderung am Kern garantiert nicht mitgepflegt wird.

## Wissen für Änderungen

- Eine der Unsafe-Inseln (`INV-UNSAFE-1`): jeder `unsafe`-Block trägt einen `// SAFETY:`-Kommentar.
- Kernels prüfen bewusst nicht auf `NaN`/`Inf`, das sichert `tests/no_finite_check_in_kernels.rs`.
