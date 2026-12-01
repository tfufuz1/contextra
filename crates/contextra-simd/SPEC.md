# SPEC.md — `contextra-simd` (Interne Schnittstellen- & Design-Spezifikation)

> Stand: 2026-12-01 · Basis: `docs/SPEC.md` (MSA v3.1, HEAD `4769da7a0`) · Ring 0 / Klasse A / `beta`.
> Rangfolge bei Widerspruch: `docs/SPEC.md` → `docs/ENTSCHEIDUNGEN.md` → `capabilities.toml` → Code am HEAD → diese Datei → `API.md`/`PLAN.md`.

## 1. Architektur-Entscheidungen (`DEC-xx`, final gemäß MSA v3.1)

- **DEC-01 Isolierte Unsafe-Insel (`R-2`):** `contextra-simd` ist neben `contextra-sys` die einzige erlaubte `unsafe`-Insel im Workspace. `#![deny(unsafe_op_in_unsafe_fn)]` bleibt aktiv. Die temporären Suppress-Attribute `#![allow(clippy::missing_safety_doc)]` und `#![allow(unused_unsafe)]` (`src/lib.rs:28-29`) entfallen; jede `unsafe fn` erhält eine `# Safety`-Sektion und jeder `unsafe`-Block einen `// SAFETY:`-Kommentar.
- **DEC-02 Kapselung von `KernelTable` (`§7.3`):** `KernelTable` in `src/dispatch.rs:97` hält rohe Funktionszeiger auf `unsafe fn`-Kernels und wird von `pub` auf `pub(crate)` eingeschränkt. Externe Aufrufer nutzen ausschließlich `Dispatcher` oder die freien `dispatch::*`-/`lib::*`-Funktionen.
- **DEC-03 Fusionierte `all_finite`-Distanzschleife (`§7.3`, `§8.3`, `R2.3`):** `compute_distance` darf keinen separaten 2-Pass (`validate_vector(a)?; validate_vector(b)?; compute_distance_trusted(...)`) fahren. Stattdessen wird die NaN/Inf-Erkennung (`x * 0.0` bzw. Exponenten-Bitmaske `0x7F80_0000`) direkt in die SIMD-Akkumulationsschleife von Cosine, L2 (Euclidean) und DotProduct für Scalar, AVX2, AVX-512 und NEON integriert. Ziel: `compute_distance (untrusted) <= 1,2x simd_auto`.
- **DEC-04 Skalar-Referenz als normative Wahrheit:** `kernels/scalar.rs` bleibt frei von `unsafe` und dient als Referenz für Differential-Tests (`proptest`) sowie für die Miri-Verifikation (`§8.1`).
- **DEC-05 Laufzeit-Feature-Detection & Test-Override:** `KernelTable::for_target` prüft `is_x86_feature_detected!("avx2")`, `"fma"`, `"avx512f"` bzw. `is_aarch64_feature_detected!("neon")`. Ein explizites `SimdTarget` ohne Hardware-Support liefert `Err(SimdError::UnsupportedTarget)`.

## 2. Modul- & Abhängigkeitsgraph

```text
error (Blatt: SimdError, Result, Error)
metric (Blatt: DistanceMetric)
  ▲
  ├── kernels/scalar (safe Referenz: f32, f32_bytes, u8)
  ├── kernels/avx2   (#[target_feature(enable = "avx2,fma")])
  ├── kernels/avx512 (#[cfg(feature = "simd-avx512")], #[target_feature(enable = "avx512f")])
  ├── kernels/neon   (#[cfg(target_arch = "aarch64")])
  ▼
dispatch (KernelTable pub(crate), OnceLock<KernelTable>, Dispatcher, freie Dispatch-Funktionen)
  ▲
lib (validate_vector, compute_distance, compute_distance_trusted, compute_distance_f32_bytes_trusted)
```

**Verbotene Abhängigkeiten:**
1. `kernels/scalar` → `unsafe` oder plattformspezifische Intrinsics.
2. `kernels/*` → `dispatch` oder `lib`.
3. Aufruf eines `#[target_feature]`-Kernels ohne vorherige `is_*_feature_detected!`-Prüfung in `KernelTable::for_target`.
4. Höhere Workspace-Ringe (`contextra-vector`, `tokio`, I/O).

## 3. Daten-Ownership & Zustandsmaschinen
- **Zustandslosigkeit:** Alle Kernel-Operationen arbeiten ausschließlich auf geliehenen Slices (`&[f32]`, `&[u8]`) ohne Heap-Allokation im Hot-Path.
- **Globale Dispatch-Tabelle:** `static KERNELS: OnceLock<KernelTable>` wird beim ersten Aufruf einmalig via `detect_best_target()` initialisiert und bleibt für die Prozesslebensdauer unveränderlich.
- **Byte-Reinterpretation:** `*_f32_bytes`-Pfade prüfen `b_bytes.len() == a.len() * 4` vor Eintritt in den Kernel und nutzen unaligned Loads (`_mm256_loadu_ps` / `_mm512_loadu_ps` / `vld1q_f32` / `bytemuck::pod_read_unaligned`).

## 4. Concurrency-, Safety- & Determinismus-Modell
- **Concurrency:** Vollständig lock-frei (`OnceLock` nach Initialisierung nur lesend); alle öffentlichen Typen sind `Send + Sync`.
- **Safety-Invarianten (Vorbedingungen jeder `unsafe fn` in `kernels/*`):**
  1. CPU-Feature-Gate: Die aufrufende CPU unterstützt das jeweilige Target-Feature (garantiert durch `KernelTable::for_target`).
  2. Längen-Invariante: `a.len() == b.len()` (bzw. `b_bytes.len() == a.len() * 4`), geprüft im safe Wrapper in `dispatch.rs` vor dem indirekten Funktionszeiger-Aufruf.
  3. Speicher-Bounds: SIMD-Schleifen verarbeiten `len / LANES` Vektoren via `.add(i * LANES)` innerhalb `0..len` und behandeln den Rest `len % LANES` im Tail.
- **NaN/Inf-Semantik:**
  - `compute_distance` (fusioniert): Erkennt NaN/±Inf in `a` oder `b` während der Schleife und liefert `Err(SimdError::InvalidInput)` (identisch zu `validate_vector`).
  - `compute_distance_trusted`: Setzt vorvalidierte endliche Eingaben voraus (kein Extra-Check im Hot-Path).

## 5. Interne Schnittstellen-Tabelle (SOLL)
| Komponente | Datei | Interne Funktion / Signatur | Invarianten | Aufrufer |
| --- | --- | --- | --- | --- |
| Dispatch-Tabelle | `dispatch.rs` | `pub(crate) struct KernelTable` + `for_target(SimdTarget) -> Result<Self>` | CPU-Feature-Check pro Target | `dispatch::{kernel_table, Dispatcher}` |
| Fused-Kernels | `kernels/{scalar,avx2,avx512,neon}.rs` | `*_checked` (bzw. fusionierte `all_finite`-Akkumulation) für Cosine, L2, Dot | `a.len() == b.len()`; NaN/Inf → `Err` | `dispatch::KernelTable` |
| Trusted-Kernels | `kernels/{scalar,avx2,avx512,neon}.rs` | `cosine_distance_*`, `euclidean_distance_*`, `dot_product_*` | `a.len() == b.len()`; unaligned-safe | `dispatch::KernelTable` |
| SQ8-Kernels | `kernels/{scalar,avx2,avx512,neon}.rs` | `dot_product_u8_*`, `euclidean_distance_sq_u8_*`, `cosine_similarity_parts_u8_*` | `u32`-Akkumulation ohne Overflow | `dispatch::KernelTable` |
