# PLAN — `contextra-simd`

> Rev. 9 · Stand 2026-12-05 · HEAD `ad9f3cd99` · Ring 0/A · **Unsafe-Insel**
> Norm: `docs/SPEC.md` §7.3, §8.3; `D-43`, `D-70`.
> Alte Fassung (`WP-01`…`WP-05`, `INV-SIMD-FUSED-1/2`, Kernel-Tabelle): `git show ad9f3cd99:crates/contextra-simd/PLAN.md`.

## Auftrag

Distanz-Kernels mit Laufzeit-Dispatch (Scalar, AVX2, AVX-512, NEON) und NaN/Inf-Prüfung. Mit Rev. 9 trägt das Crate den Flat-Grundpfad. Seine Scan-Kernels bestimmen die Suchlatenz unter 20 000 Chunks.

## Kernels

| Kernel | Zweck | Paket |
| --- | --- | --- |
| `dot/l2/cosine_f32` (`*_trusted`) | Rescoring, HNSW | bestehend |
| `sq8_scan(query_adc, codes, stride, out)` | Flat-Scan: viele Zeilen je Aufruf, ein Akkumulator je Lane, Query-Vorberechnung einmal | `V1` |
| `sq8_scan_masked(…, allowed)` | Flat mit Bitmap: überspringt 64er-Blöcke ohne gesetztes Bit | `V1` |
| `all_finite` fusioniert | Finitheit im selben Durchlauf wie die Distanz (`INV-SIMD-FUSED-1`), vor Clamp (`-2`) | `WP-03` |

## Invarianten

- **SI-1** `unsafe` nur hier und in `contextra-sys`; jeder Block mit `// SAFETY:` vor dem Block.
- **SI-2** Jeder SIMD-Kernel hat einen Differentialtest gegen Scalar, auch für NaN/±Inf und für Längen, die nicht durch die Lane-Breite teilbar sind.
- **SI-3** `KernelTable` ist `pub(crate)`; Hot-Path-Aufrufer nutzen nur `*_trusted` nach einmaliger Validierung an der Grenze.
- **SI-4** Miri prüft den Scalar-Pfad.

## Arbeit

| ID | Inhalt | Gate |
| --- | --- | --- |
| `V1-SI` | `sq8_scan`, `sq8_scan_masked` + Differentialtests | B-8 Flat 20k×384 p50 ≤ 1 ms |
| `WP-03` | Fusionierte `all_finite`-Distanz (`P-06`) | ≤ 1,2× `simd_auto` |
| `WP-02` | Insel-Härtung (`R-2`, `G-03`), `simd-avx512`-Feature | `tests/arch` |
| `WP-04` | `all_finite_neon`, AVX-512-VNNI-Abdeckung | Differentialtests |
| `WP-05` | Bench-Gate `vector_public ≤ 1,2×`, Miri-Smoke | `tools/bench_compare.py` |
