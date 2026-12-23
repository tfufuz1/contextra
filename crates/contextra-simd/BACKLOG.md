# Backlog: `contextra-simd`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-simd --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-simd`).
- **Änderungen wirken auf:** `vector`.
- **Neue Kennungen:** `B-250` bis `B-299`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-250` | P1 | **Rest aus `WS-2` (DR2-03/04 umgesetzt):** (1) AVX-512-Kerne und Norm auf AVX-512-Hardware ausführen (`--features simd-avx512`, `--ignored`); (2) NEON und `udot` auf aarch64-Hardware oder QEMU ausführen. | Hardware bzw. `qemu-aarch64` | `D-201`, `D-208`, `D-211` | Statisch geprüft |
| `B-253` | P4 | **Skalarer Byte- und Slice-Pfad summieren verschieden:** `kernels/scalar.rs:{cosine,euclidean_distance,dot_product}_scalar` rechnen vier Bahnen plus Rest, die `*_f32_bytes_scalar`-Gegenstücke streng sequenziell. Mit `CONTEXTRA_SIMD_SCALAR=1` sind deshalb `contextra-vector` `distance::tests::test_compute_distance_f32_bytes_equivalence` (1,6e-5 bei 768d) und `golden_distance_oracle::test_bytes_kernel_equivalence_golden_table` rot (`B-362`). Lösung: die Byte-Pfade auf dieselben vier Bahnen mit demselben Endbaum bringen. | — | `B-362` (vector), `DR2-05` | Statisch geprüft |

## Wissen für Änderungen

- Eine der Unsafe-Inseln (`INV-UNSAFE-1`): jeder `unsafe`-Block trägt einen `// SAFETY:`-Kommentar.
- Kernels prüfen bewusst nicht auf `NaN`/`Inf`, das sichert `tests/no_finite_check_in_kernels.rs`.
- **Feste Normsumme (`DR2-04`):** `validate_and_norm_sq` rechnet auf allen Befehlssätzen acht Bahnen mit festem Endbaum (Moduldoku `src/validate.rs`), Golden-Digest im Modultest. Die Reihenfolge ist die des früheren AVX2-Pfads. Auf NEON und dem Skalarpfad (vorher vier Bahnen) ändert sich die Norm in den letzten Bits; neu quantisierte Kosinus-Codes können dort von früher geschriebenen abweichen. Gespeicherte Codes bleiben lesbar.
- `dispatch.rs`: Ohne AVX-512BW bleiben die Ganzzahl-Kerne auf AVX2 (Probe `avx512_table_never_skips_an_avx2_kernel`).
- Nicht ausführbare Pfade meldet die Suite als `UNGEPRÜFT` auf stderr; `CONTEXTRA_SIMD_PFLICHT=avx512vnni,neon` macht sie zum Fehler. `avx512_hardware_is_exercised` zählt ohne Hardware als `ignored`.
- Miri kann die aarch64-Kerne interpretieren, außer `vabdq_u8` (`euclidean_distance_sq_u8_neon`) und Inline-Assembler (`udot`).
- Das Gate `tests/arch/tests/safety_kommentare.rs` prüft Funktionszeigertypen `unsafe fn(…)` nicht.
