# API.md — `contextra-simd` (Externe Schnittstellen-Spezifikation)

> **Rang 6 (`D-106`, `D-119`):** Diese Datei ist beschreibend und wird bei Bedarf neu erzeugt. Bei Widerspruch gelten `docs/SPEC.md`, das Register, `capabilities.toml` und die `PLAN.md` dieses Crates. Hinweise auf frühere Steuerdateien (`TASKS.md`, `AGENTS.md`) unten sind veraltet.

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.1, HEAD `4769da7a0`, `R-2`, `§7.3`, `§8.3`, `R2.3`) · Ring 0 / Klasse A / Reife `beta` (`capabilities.toml`).

## 1. Verantwortung & Non-Goals
- **Verantwortung:** Hardware-beschleunigte Vektor-Distanzkerne (`Cosine`, `Euclidean`/L2, `DotProduct` auf `f32`, `f32`-Bytes und `u8`-SQ8-Vektoren) für Scalar (Referenz), AVX2, AVX-512 und ARM NEON mit Laufzeit-CPU-Dispatch. Die Kernels prüfen nicht auf NaN/Inf; endliche Eingaben sind Vorbedingung (`D-130`).
- **Non-Goals:** HNSW-Graph-Verwaltung, SQ8-Quantisierungs-Codebooks, `mmap`/Persistenz (`contextra-vector`), Threading/`tokio` oder Fehler-Mapping außerhalb von `SimdError` (`types-compat` ist rein optional).

## 2. Cargo-Features (`Cargo.toml`)
| Feature | Wert | Wirkung |
| --- | --- | --- |
| `default` | `["std"]` | Standard-Build mit `std::arch` Laufzeit-Detection |
| `std` | `[]` | aktiviert Standard-Dispatch |
| `simd-avx512` | `[]` | schaltet AVX-512F-Kernels auf x86_64 frei (Laufzeit-Fallback auf AVX2/Scalar, falls CPU kein AVX-512 unterstützt) |
| `types-compat` | `["dep:contextra-types"]` | optionale Konvertierung `From<SimdError> for ContextraError` |

## 3. Exporte (Public Surface)
Workspace-Konsumenten (verifiziert per `rg`):
- **VEC** = `crates/contextra-vector/src/distance.rs` (`compute_distance_trusted`, `compute_distance_f32_bytes_trusted`, `cosine_distance`, `dot_product_distance`, `euclidean_distance`, `euclidean_distance_sq_u8`, `dot_product_u8`, `cosine_similarity_parts_u8`, `DistanceMetric`, `SimdError`).
- **VEC-BENCH** = `crates/contextra-vector/benches/distance_bench.rs` (`Dispatcher`, `SimdTarget`, `DistanceMetric`).

| Pfad | Signatur | Vor-/Nachbedingung · Fehler | Concurrency | Garantien | Konsument |
| --- | --- | --- | --- | --- | --- |
| `lib::{compute_distance_trusted, compute_distance_f32_bytes_trusted}` | `compute_distance_trusted(...)`; `compute_distance_f32_bytes_trusted(&[f32], &[u8], DistanceMetric) -> Result<f32>` | Die Kernels setzen endliche Eingaben voraus und prüfen nicht. Alle Distanzfunktionen: Längenungleichheit bzw. `b_bytes.len() < a.len() * 4` → `Err(SimdError::DimensionMismatch)`. | `Send + Sync`, lock-frei, reine Funktion | 0 Panics; Hardware-Pfad weicht vom Skalar-Pfad nur innerhalb definierter f32-Toleranz ab | **VEC** |
| `dispatch::{cosine_distance, euclidean_distance, dot_product_distance, cosine_distance_f32_bytes, euclidean_distance_f32_bytes, dot_product_distance_f32_bytes}` | `(&[f32], &[f32]) -> Result<f32>` bzw. `(&[f32], &[u8]) -> Result<f32>` | Längenprüfung vor Kernel-Aufruf (`b_bytes.len() >= a.len() * 4`); keine Ausrichtungsannahme | lock-frei (`OnceLock<KernelTable>`) | deterministischer Hardware-Dispatch | **VEC** |
| `dispatch::{dot_product_u8, euclidean_distance_sq_u8, cosine_similarity_parts_u8}` | `u8`-SQ8-Distanzfunktionen (`-> Result<u32>` / `Result<CosineSimilarityPartsU8>`) | `a.len() == b.len()`, sonst `DimensionMismatch` | lock-frei | kein Overflow (`u32`-Akkumulation) | **VEC** |
| `dispatch::{Dispatcher, SimdTarget, detect_best_target}` | `Dispatcher::auto()`, `Dispatcher::new(SimdTarget)`, Methoden je Metrik; `SimdTarget::{Auto, Scalar, Avx2, Avx512, Neon}` | Methoden prüfen den CPU-Support fail-closed (`Err`) | `Copy + Send + Sync` | Fallback-frei bei explizitem Target ohne CPU-Feature (`Err`) | **VEC-BENCH** |
| `dispatch::KernelTable` | **IST:** `pub struct KernelTable` → **SOLL (`§7.3`):** `pub(crate)` | interne Dispatch-Tabelle; nicht für externe Nutzung bestimmt | `Copy + Send + Sync` | – | – (0 Konsumenten) |
| `kernels::scalar::*` | `*_scalar`, `normalize_inplace`, `CosineSimilarityPartsU8`, `CosineSimilarityPartsF32U8` | Referenzimplementierung ohne `unsafe` | rein | Miri-verifizierbare Referenz | – (Tests) |
| `metric::DistanceMetric` | `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum DistanceMetric { Cosine, Euclidean, DotProduct }` | – | `Copy + Send + Sync` | – | **VEC**, **VEC-BENCH** |
| `error::{SimdError, Error, Result}` | `#[non_exhaustive] pub enum SimdError { InvalidInput(&'static str), DimensionMismatch { left: usize, right: usize }, UnsupportedMetric }` | – | `Send + Sync` | keine Heap-Allokation | **VEC** |

## 4. Importe (Externe Abhängigkeiten) & getroffene Annahmen
| Crate | Zweck | Annahmen |
| --- | --- | --- |
| `thiserror` | `SimdError`-Derive | `no_std`-kompatibel mit `std`-Default |
| `contextra-types` (optional, `types-compat`) | `From<SimdError> for ContextraError` | `ContextraError` ≤ 24 B (`R-6`) |

## 5. Stabilitäts- & Breaking-Change-Regeln
- **Vector-kritisch:** `compute_distance*`, `DistanceMetric`, `SimdError` und die `dispatch::{cosine_*, euclidean_*, dot_product_*}`-Signaturen dürfen nur gemeinsam mit `contextra-vector/src/distance.rs` geändert werden.
- **Sichtbarkeits-Änderung (`§7.3`):** `KernelTable` wird `pub(crate)` (0 externe Workspace-Konsumenten verifiziert).
- **Unsafe-Insel-Vertrag (`R-2`):** Öffentliche Funktionen sind ausnahmslos safe (`fn`, niemals `unsafe fn`); Längen- und CPU-Feature-Prüfungen erfolgen **immer** vor Eintritt in `unsafe`-Kernels.
