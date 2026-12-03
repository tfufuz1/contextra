# TASKS.md — contextra-simd (Ring 0 / unsafe-Insel)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis-HEAD:** `ffd75a6b0` · **Evidenz:** `evidence/bench-20261202T011303Z-b792f7f32/` · Quelle: `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` · Normen: `docs/SPEC.md` §4/§9, `docs/ENTSCHEIDUNGEN.md` · **Detail-Spezifikation:** [`PLAN.md`](PLAN.md) §5 · Leseweg: `AGENTS.md` → `TASKS.md` → `PLAN.md` → `src/`.
>
> **Pflegeregeln:** ein Paket je Zyklus · nach grünem Gate Paket entfernen + `PROGRESS.log` · Rot-vor-Grün · neue Befunde zuerst hier eintragen.

---

## §1 Verifizierter Ist-Stand
| Befund | Status | Beleg |
| --- | --- | --- |
| Miri (18×2), ASan (101) | **PASS** | Inventar §1.3 |
| `P-06` fusioniertes `all_finite` | **OFFEN:** `compute_distance` = `validate_vector(a)?; validate_vector(b)?; compute_distance_trusted` (separate Pässe) ⇒ `vector_public` 1,68×–2,14× `simd_auto` | `src/lib.rs:126-130`, `src/dispatch.rs:328,484` |
| `KernelTable` | **OFFEN:** `pub struct` | `src/dispatch.rs:97` |
| `G-03` Lint-Unterdrückung | **OFFEN:** `#![allow(clippy::missing_safety_doc)]` (und `unused_unsafe`) | `src/lib.rs:28` |
| `all_finite_neon` | unkompiliert/ungetestet (kein aarch64-Target in CI) | `src/kernels/neon.rs:188` |
| AVX-512-VNNI | ungetestet | `src/kernels/avx512.rs` |

## §2 Offene Arbeitspakete

- [ ] **`WP-03` (`F3.4`) — Fusionierte Distanz mit `all_finite`-Check (`P-06`)**
  - **Scope:** `src/{lib,dispatch}.rs`, `src/kernels/{scalar,avx2,avx512,neon}.rs`, `benches/simd_bench.rs`, `tests/all_finite_differential.rs`
  - **Spezifikation:**
    1. Neue `pub fn compute_distance` (untrusted) ruft je Metrik einen **fusionierten Kernel** `*_checked(a,b) -> Result<f32>`: im selben Lade-Loop wird zusätzlich ein Finite-Akkumulator geführt (z. B. `acc_bad |= !(x - x == 0)` bzw. Exponentenmaske `(bits & 0x7F80_0000) == 0x7F80_0000` für beide Operanden, vektorisiert als OR-Reduktion; **kein** Branch je Element). Nach dem Loop: `if bad { Err(InvalidInput) } else { Ok(dist) }`.
    2. Ergebnis-Semantik identisch zu heute: NaN/±Inf in `a` **oder** `b` ⇒ `InvalidInput` (auch wenn die Distanz selbst NaN würde); Längenmismatch ⇒ `InvalidInput`; Subnormale sind endlich.
    3. Alle Pfade: Scalar, AVX2, AVX-512, NEON; Tail-Behandlung (Länge mod Lane-Breite) prüft Tail-Elemente ebenfalls.
    4. **Differentialtests:** fusioniert vs. `validate_vector` + `trusted` (Proptest: Längen 0,1,7,8,15,16,17,31,32,33,768,1536; NaN/Inf an jeder Position, Subnormale, ±0.0); Miri-Scalar-Lauf.
    5. Jede neue `unsafe`-Funktion: `// SAFETY:`-Block mit Invarianten (Alignment/Länge/Target-Feature), `#[target_feature]`-Dispatch nur nach Feature-Detection.
  - **Gate (Criterion, CV < 15 %):** `compute_distance` ≤ **1,2×** `simd_auto` (1536 d: Cosine/Dot/Euclid; 768 d); `compute_distance_trusted` ≤ 1,05× Ist.

- [ ] **`WP-02` (`F3.4`) — Insel-Härtung (`R-2`, `G-03`)**
  - **Spezifikation:** `KernelTable` → `pub(crate)` (Konsumenten per `rg` prüfen); `#![allow(clippy::missing_safety_doc)]`/`unused_unsafe` entfernen und jede `unsafe fn` mit `# Safety`-Abschnitt dokumentieren; `simd-avx512`-Feature-Gate.
  - **Gate:** `cargo clippy -p contextra-simd --all-targets -- -D warnings`; `tools/unsafe_boundary_auditor.py` ohne Befund.

- [ ] **`WP-04` (`F3.4`/`F4.1`) — Abdeckung `neon`/`VNNI`**
  - **Spezifikation:** `all_finite_neon` per `cargo check --target aarch64-unknown-linux-gnu` kompilieren (CI-Matrix) und per `qemu-user`/Miri-Scalar-Äquivalenz testen; AVX-512-VNNI-Pfad nur auf Hosts mit Feature (`is_x86_feature_detected!`) im Differentialtest, sonst `SKIPPED` mit Vermerk (nie still grün).

- [ ] **`WP-05` — Benchmark-Gate** · **Spezifikation:** `tools/bench_compare.py`-Schwelle `vector_public ≤ 1,2×` hinterlegen; `docs/SPEC.md` §10.2 Referenz.

- [ ] **Ergänzung `WP-03`/`WP-04` (`F3.4`, `E-43`)** — `INV-SIMD-FUSED-2` (Finitheit vor Clamp) als Differentialtest; Hot-Path-Aufrufer ausschließlich `*_trusted` (Abgleich mit `vector` `WP-06`). **Gate:** `vector_trusted_*` ≤ 1,05× `simd_auto`; `compute_distance` ≤ 1,2×.

## §3 Handoffs
- **Liefert an:** `contextra-vector` (`WP-05c`: `compute_distance` fusioniert).
