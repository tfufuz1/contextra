# PLAN.md — `contextra-simd` (Implementierungs- & Härtungsspezifikation)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis-HEAD:** `b792f7f32` · **Ring / Klasse / Status:** Ring 0 / Klasse A / `beta` (**Unsafe-Insel**, `capabilities.toml`)
> **Normative Basis (`docs/SPEC.md` §2):**
> 1. `docs/SPEC.md` (MSA v3.2 – Final, inkl. Erratum `E-34`: §3.1, §4 `R-2`/`R-9`, §7.3, §8.1, §8.3, §9 `F0.5`/`F3.4`/`F4.1`)
> 2. `docs/ENTSCHEIDUNGEN.md` (Rev. 6, `D-01`..`D-37`, insb. `D-05` Miri-Regel und `D-35` Hot-Path-Architektur)
> 3. `capabilities.toml` (`unsafe_island = true`, `may_depend_on = ['contextra-types']`)
> 4. Verifizierter Quellcode in `crates/contextra-simd/` am HEAD `b792f7f32` (Basis-Analyse `7c4f50b80`)
> 5. **Zerlegte Befund- & Stabilisierungsquellen (Rang 5, bei Widerspruch gewinnt `docs/SPEC.md` MSA v3.2):** `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` (`P-06`, `G-01`, `G-05`, `G-06`), `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md` (`B-05`, `G-01`, `G-05`, `P-03`, `WP-14`), `evidence/2026-12-01-wp14-distance-validation/README.md`, `evidence/bench-20261201T030735Z-868a64362/summary.md`
>
> **Master-Backlog-Zuordnung (`TASKS.md`):** **`F0.5`** (`cargo fmt` + Test-Konsolidierung) · **`F3.4`** (Unsafe-Insel-Härtung + fusioniertes `all_finite` + Fused-NaN/NEON/VNNI-Tests) · **`F4.1`** (validierte Benchmark- & Miri-Abnahme).
> **Strikte Regel:** Parallele WPs innerhalb dieses Crates berühren disjunkte Dateimengen; Status-Board → [`STATUS.md`](STATUS.md).

---

### Quellen- & Befund-Traceability (`SPEC.md` · `Fehlerinventar` · `Audit-Plan`)
| Quelle & ID | Befund / Vorgabe für `contextra-simd` | Ziel-WP | `TASKS.md` |
| --- | --- | --- | --- |
| Fehlerinventar `G-01` · `SPEC` §4 `R-9`, §8.1 | 4 `fmt`-Hunks bereinigen; 7 Test-Binaries per `autotests = false` auf ≤ 4 konsolidieren | `WP-01` | `F0.5` |
| Fehlerinventar `G-05`, `P-06` · Audit `G-05`, `P-03` · `SPEC` §4 `R-2`, §7.3 | `#![allow(clippy::missing_safety_doc, unused_unsafe)]` (`src/lib.rs:28-29`) entfernen; `KernelTable` (`dispatch.rs:97`) auf `pub(crate)`; `simd-avx512`-Feature-Gate schließen | `WP-02` | `F3.4` |
| Fehlerinventar `P-06` · Audit `P-03`, `WP-14` · `SPEC` §7.3, §8.3, `D-35` | `all_finite` in Distanz-Kernels (Scalar, AVX2, AVX-512, NEON) fusionieren → `compute_distance` (untrusted) von `1,44×–1,59×` auf `≤ 1,2× simd_auto`; `all_finite_neon` + VNNI + Miri/ASan-Nachweis | `WP-03`, `WP-04`, `WP-05` | `F3.4`, `F4.1` |

---

## 1. Baseline & verifizierte Evidenz (`HEAD b792f7f32`, Basis-Analyse `7c4f50b80`)

### 1.1 Gemessene Ist-Baseline (Evidenz-Stand)
| Quelle / Lauf | Messgegenstand | Verifiziertes Ergebnis | Bewertung gegen Ziel (`docs/SPEC.md` §10.1 / §8.3) |
|---|---|---|---|
| `evidence/bench-20261201T030735Z-868a64362/summary.md` | `stress__simd` | **PASS**: 96 Tests × 7 Läufe (0 rot, 0 flaky, 0 Hang/Crash) | Erfüllt (Stabilität) |
| `evidence/bench-20261201T030735Z-868a64362/summary.md` | `build__simd__simd_bench` | **PASS** (34,5 s) | Kompiliert sauber |
| `evidence/bench-20261201T030735Z-868a64362/summary.md` | `bench__simd__simd_bench`, `miri__simd__{sb,tb}`, `san__asan__simd` | **ABGEBROCHEN** (Strg-C durch Benutzer) | **Offen** (noch nicht verifiziert, §8.2) |
| `evidence/bench-20261201T030735Z-868a64362/summary.md` | `unsafe_inventar` / `fmt` | `unsafe`: 326 Treffer in `contextra-simd`; `fmt`: **FAIL** (`rc=1`, `G-01`) | `fmt`-Check am HEAD `7c4f50b80` reproduziert: 4 Hunks (`src/dispatch.rs:1247,1265,1395`, `src/kernels/avx512.rs:452`) |
| `evidence/2026-12-01-wp14-distance-validation/README.md` (PR #6119 / WP-S1, HEAD `868a64362`, Xeon 2,10 GHz) | `compute_distance_trusted` (`vector_trusted/cosine`, 1536 d) | 144–150 ns vs. `simd_auto` 150–170 ns → **0,89×–0,97× `simd_auto`** | **Erfüllt** (`≤ 1,2×`) |
| `evidence/2026-12-01-wp14-distance-validation/README.md` | `compute_distance` (`vector_public/cosine`, 1536 d, untrusted) | 238–244 ns → **1,44×–1,59× `simd_auto`** (Median ~1,55×) | **NICHT erfüllt** (`> 1,2×`, Defekt `P-06`) wegen separatem 2-Pass-`all_finite` (~85–90 ns für 3072 `f32`) |
| `evidence/2026-12-01-wp14-distance-validation/README.md` | `simd_bench` (`euclidean_f32` vs. `euclidean_f32_bytes`, 768 d) | `56,7–61,1 ns` vs. `59,7–63,1 ns` → **1,03×–1,05×** (`scalar_autovec` 155 ns, `simsimd` 64 ns) | Erfüllt (innerhalb ±15 % Parität) |
| `evidence/2026-12-01-wp14-distance-validation/README.md` | `all_finite_differential` & `all_finite_neon` | `all_finite_differential` (5 Tests) grün auf Scalar/AVX2/AVX-512; `all_finite_neon` (`src/kernels/neon.rs:188`) auf x86_64 **nicht kompiliert/getestet** | **Offen** (`aarch64`-Nachweis fehlt) |

### 1.2 Verifizierter Code-Befund am HEAD `7c4f50b80`
- **Suppress-Attribute (`G-05` / `R-2`):** `src/lib.rs:26-29` aktiviert `#![allow(unsafe_code)]` und `#![deny(unsafe_op_in_unsafe_fn)]`, unterdrückt aber weiterhin `#![allow(clippy::missing_safety_doc)]` (`:28`) und `#![allow(unused_unsafe)]` (`:29`).
- **Exponierte Dispatch-Interna (`§7.3`):** `src/dispatch.rs:97-110` exportiert `pub struct KernelTable` samt zehn öffentlichen `unsafe fn`-Funktionszeiger-Feldern (`cosine_f32`, `euclidean_f32`, `dot_f32`, `*_f32_bytes`, `*_u8`, `all_finite`). Ein Workspace-`rg` bestätigt **0** externe Konsumenten.
- **2-Pass-Bottleneck (`P-06`):** `src/lib.rs:126-130` ruft in `compute_distance` nacheinander `validate_vector(a)?; validate_vector(b)?; compute_distance_trusted(a, b, metric)` auf (zwei zusätzliche Speicher-Passes über `a` und `b`).
- **Feature-Gate-Drift `simd-avx512`:** `Cargo.toml:21` definiert `simd-avx512 = []`, jedoch tragen weder `src/kernels/avx512.rs` noch `src/dispatch.rs:168,244,267` ein `#[cfg(feature = "simd-avx512")]`.
- **Test-Binaries (`R-9`):** `Cargo.toml` hat kein `autotests = false`; unter `crates/contextra-simd/tests/` liegen **7** separate Integrations-Testdateien (`all_finite_differential.rs`, `building_block_conformance.rs`, `differential_tests.rs`, `edge_cases_tests.rs`, `kernel_reference_tests.rs`, `quantized_and_mixed_precision_tests.rs`, `simd_cross_validation.rs`) — Schwelle `> 5` aus `SPEC.md` §4 (`R-9`) ist überschritten.
- **Cross-Crate-Restdefekt (`P-06`):** In `crates/contextra-simd` prüfen alle öffentlichen `u8`-Funktionen in `dispatch.rs:435-477,794-899` bereits `a.len() != b.len()` (`Result<...>`). Die fehlerhaften unfehlbaren Legacy-`u8`-Wrapper mit stillem `.zip()`-Abschneiden liegen in `crates/contextra-vector/src/distance.rs:622-682` (neben `try_*_u8` `:597-617`) und werden in `F3.4` gemeinsam abgelöst (siehe §4.2).

---

## 2. Schwachstellen- & Optimierungsmatrix

| ID | Komponente (`Datei:Zeile`) | IST-Schwachstelle (verifiziert) | Konkrete Maßnahme & Trade-off | Prio | Norm-Ref | WP |
|---|---|---|---|---|---|---|
| **SIMD-01** | `dispatch.rs:1247,1265,1395`, `kernels/avx512.rs:452` | `cargo fmt --check` schlägt mit 4 Formatierungs-Hunks fehl (`G-01`) | `cargo fmt -p contextra-simd` anwenden; keine Logikänderung | **P0** | §4 `R-9`, §8.1, `F0.5` | `WP-01` |
| **SIMD-02** | `Cargo.toml`, `tests/*.rs` (7 Dateien) | 7 separate Integrationstest-Binaries (> 5 Schwelle) erhöhen Link-Zeit | `autotests = false` in `Cargo.toml` + Konsolidierung auf **4** `[[test]]`-Binaries (0 Testfälle gestrichen) | **P2** | §4 `R-9`, `F0.5` | `WP-01` |
| **SIMD-03** | `src/lib.rs:28-29`, `dispatch.rs`, `kernels/{avx2,avx512,neon}.rs` | `#![allow(clippy::missing_safety_doc, unused_unsafe)]` maskiert fehlende/redundante Safety-Markierungen (`G-05`) | Attribute `:28-29` entfernen; fehlende `# Safety`-/`// SAFETY:`-Nachweise ergänzen, redundante `unsafe`-Blöcke entfernen | **P0** | §4 `R-2`, `F3.4` | `WP-02` |
| **SIMD-04** | `src/dispatch.rs:97-110` | `pub struct KernelTable` exponiert rohe `unsafe fn`-Felder außerhalb des Crates | `KernelTable` und ihre Funktionszeiger-Felder auf `pub(crate)` einschränken (0 externe Aufrufer) | **P1** | §7.3, `F3.4` | `WP-02` |
| **SIMD-05** | `Cargo.toml:21`, `dispatch.rs:168,244,267`, `kernels/avx512.rs` | Feature `simd-avx512` existiert in `Cargo.toml`, ist aber nicht konsequent in `dispatch.rs`/`avx512.rs` verdrahtet | `#[cfg(feature = "simd-avx512")]` konsistent auf `kernels::avx512` und `SimdTarget::Avx512`-Dispatch setzen (`--all-features` aktiviert AVX-512) | **P1** | `SPEC.md` §2/§5, `F3.4` | `WP-02` |
| **SIMD-06** | `src/lib.rs:126-130`, `dispatch.rs`, `kernels/{scalar,avx2,avx512,neon}.rs` | `compute_distance` fährt 2-Pass (`validate_vector` ×2 + `compute_distance_trusted`) → `1,44×–1,59× simd_auto` (`P-06`) | Fused `all_finite`-Akkumulation + Overflow-Slow-Path direkt in Cosine/Euclidean/Dot-Kernels auf Scalar, AVX2, AVX-512, NEON → `≤ 1,2× simd_auto` | **P0** | §7.3, §8.3, `D-35`, `F3.4` | `WP-03` |
| **SIMD-07** | `tests/`, `kernels/neon.rs:188`, `dispatch.rs:1371` | Keine Fused-NaN/±Inf-Differentialtests (Pos `0`/Mitte/Tail `1..64`, Zero-Norm/Overflow); `all_finite_neon` unkompiliert auf x86_64; VNNI-Lauf auf VNNI-losem Host geskippt | Fused-Differentialmatrix + `aarch64`-Compile/Test für `neon.rs` + AVX-512-VNNI- & `--features simd-avx512`-Matrix | **P1** | §8.1, `F3.4`, `F4.1` | `WP-04` |
| **SIMD-08** | `benches/simd_bench.rs`, Miri/ASan-Nachweis | `bench__simd__simd_bench`, `miri__simd__*` und `san__asan__simd` in `bench-20261201T030735Z` abgebrochen; `compute_distance` (untrusted) fehlt in `simd_bench` | `compute_distance` vs. `compute_distance_trusted` vs. `simd_auto` in `simd_bench`; Miri auf `scalar`-Fallback (`D-05`) + gültige Release-Bench-Abnahme `≤ 1,2×` | **P1** | §8.1, §8.2, §8.3, `D-05`, `F4.1` | `WP-05` |

---

## 3. Kapselung & Invarianten

### 3.1 Unsafe-Insel-Grenzen (`R-2`, `capabilities.toml`)
- **Öffentliche API ist ausnahmslos safe (`fn`):** Kein öffentlicher Export in `lib.rs`, `dispatch.rs`, `metric.rs`, `error.rs` oder `kernels::scalar` darf `unsafe fn` sein.
- **Kapselung der Hardware-Kernels:** `kernels::{avx2, avx512, neon}` bleiben `pub(crate)`; `KernelTable` (`dispatch.rs:97`) wird `pub(crate)`.
- **Strikte Guard-Invarianten vor Eintritt in `unsafe`:**
  1. **CPU-Feature-Gate:** `KernelTable::for_target` prüft `is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma")`, `is_x86_feature_detected!("avx512f")` (unter `#[cfg(feature = "simd-avx512")]`, für `u8` zusätzlich `"avx512bw"` und `"avx512vnni"`) bzw. `std::arch::is_aarch64_feature_detected!("neon")`. Fehlt das explizit geforderte Feature (oder ist `simd-avx512` deaktiviert), liefert `for_target` fail-closed `Err(SimdError::InvalidInput(...))`.
  2. **Längen- & Byte-Bounds-Check:** Alle safe Wrapper in `dispatch.rs` prüfen **vor** dem Funktionszeiger-Aufruf:
     - `f32`/`f32` und `u8`/`u8`: `a.len() != b.len()` ⇒ `Err(SimdError::DimensionMismatch { left: a.len(), right: b.len() })`.
     - `f32`/`f32_bytes`: `a.len().checked_mul(4)` und `b_bytes.len() < required_bytes` (bzw. in `lib::compute_distance_f32_bytes_trusted` kompatibel zu `contextra-vector`) ⇒ `Err(SimdError::DimensionMismatch { ... })`.
  3. **In-Kernel-Bounds:** SIMD-Schleifen laden ausschließlich innerhalb `0..len` (`i + LANES <= len`) mit unaligned Loads (`_mm256_loadu_ps`, `_mm512_loadu_ps`, `vld1q_f32`) und verarbeiten den Rest über skalaren Tail bzw. maskierten Load (`_mm512_maskz_loadu_ps` mit `remaining = len - i` in `1..=15`).
- **Miri-Grenze (`D-05`):** `kernels/scalar.rs` bleibt 100 % safe (`unsafe`-frei) und ist die normative Referenz unter Miri; x86/ARM-Intrinsics-Tests erhalten wo nötig `#[cfg(not(miri))]`.

### 3.2 Fused-`all_finite`-Invariante (`INV-SIMD-FUSED-1`, `§7.3`, `P-06`)
Für `compute_distance(a, b, metric)` (untrusted) gilt ohne zweiten Speicherdurchlauf im Normalbetrieb:
1. **IEEE-754-Vergiftungsäquivalenz:**
   - **Cosine:** Akkumuliert `(dot, norm_a, norm_b)`. Enthält `a` oder `b` mindestens ein `NaN` oder `±Inf`, wird `norm_a` bzw. `norm_b` (`x * x` → `NaN` oder `+Inf`) und/oder `dot` (`Inf * 0.0 = NaN`, `NaN * y = NaN`, `Inf * y = ±Inf`) irreversibel nicht-endlich (`!v.is_finite()`). Ein `Inf` kann durch addierte endliche Quadrate/Produkte nie wieder endlich werden.
   - **Euclidean (L2):** Akkumuliert `sum = Σ (a_i - b_i)^2`. Enthält `a_i` oder `b_i` `NaN` oder `±Inf`, ist `diff = a_i - b_i` entweder `NaN` (`Inf - Inf` / `NaN - x`) oder `±Inf` (`Inf - finite`), folglich `diff * diff` nicht-endlich (`NaN` oder `+Inf`), und `sum` bleibt irreversibel nicht-endlich.
   - **DotProduct:** Akkumuliert `dot = Σ (a_i * b_i)`. Enthält `a_i` oder `b_i` `NaN` oder `±Inf`, ist `a_i * b_i` für jeden endlichen Gegenwert `NaN` (insb. `±Inf * 0.0 == NaN` in IEEE-754!) oder `±Inf`; durch Addition endlicher Terme bleibt `dot` nicht-endlich (und `(+Inf) + (-Inf) = NaN`, ebenfalls nicht-endlich).
2. **Kritische Guard-Reihenfolge bei Cosine (Zero-Norm vs. NaN/Inf):**
   - **Zuerst** Finitheit der Roh-Akkumulatoren prüfen: `if !(dot.is_finite() && norm_a.is_finite() && norm_b.is_finite()) { ... }`.
   - **Erst danach** Zero-Norm-Check: `if norm_a == 0.0 || norm_b == 0.0 { return Ok(1.0); }`.
   - Begründung: Bei `a = [0.0, NaN]`, `b = [0.0, 0.0]` ist `norm_b == 0.0`, aber `dot = NaN` und `norm_a = NaN`. Die Prüfung *vor* dem Zero-Norm-Return erzwingt fail-closed `Err(SimdError::InvalidInput("NaN or Infinity detected in vector"))`, exakt identisch zum 2-Pass-`validate_vector`.
3. **Overflow-Slow-Path (kein Fehlalarm bei großen endlichen Eingaben):**
   - Endliche Eingaben (z. B. `f32 = 1e20`) können in Zwischensummen `x^2` / `(x - y)^2` / `x * y` zu `±Inf` überlaufen.
   - **Regel:** Sind alle Akkumulatoren am Schleifenende `is_finite()`, sind **alle** Elemente von `a` und `b` garantiert endlich → Fast-Path gibt direkt `Ok(distance)` zurück (0 Extra-Memory-Pass).
   - Ist mindestens ein Akkumulator `!is_finite()`, wird `#[cold]`/`#[inline(never)]` der Slow-Path aufgerufen:
     ```rust
     crate::validate_vector(a)?;
     crate::validate_vector(b)?;
     ```
     - War mindestens ein Element `NaN`/`±Inf`, bricht `validate_vector` exakt mit `Err(SimdError::InvalidInput("NaN or Infinity detected in vector"))` ab.
     - Waren alle Eingaben endlich (reiner Overflow der Zwischensumme), liefert der Slow-Path exakt das Resultat des bisherigen `compute_distance_trusted`-Pfads (z. B. `f32::INFINITY` bei L2-Overflow, `-f32::INFINITY` / `1.0 - (dot/denom)`-Semantik identisch zur Referenz).

---

## 4. DAG & Cross-Crate-Schnittstellen

### 4.1 Interner Abhängigkeitsgraph (DAG) & Datei-Ownership
```text
WP-01 (F0.5: cargo fmt + Cargo.toml autotests=false + tests/ Konsolidierung)
  │
  ▼
WP-02 (F3.4: R-2 Unsafe-Härtung + KernelTable pub(crate) + simd-avx512 Feature-Gate)
  │
  ▼
WP-03 (F3.4: Fusionierte all_finite-Distanzschleifen in scalar/avx2/avx512/neon + dispatch/lib)
  │
  ▼
WP-04 (F3.4: Fused-NaN/±Inf-Differentialtests, NEON-Compile/Test, AVX-512-VNNI-Abdeckung)
  │
  ▼
WP-05 (F3.4 / F4.1: simd_bench + Miri-Scalar-Check + contextra-vector Cross-Abnahme + Doku-Sync)
```
- **Datei-Disjunktheit:** `WP-01` schließt `Cargo.toml` / Formatierung / Test-Layout ab, bevor `WP-02` die `unsafe`-Attribute und Feature-Gates härtet und `WP-03` die fusionierten Kernel-Pfade einzieht. Kein paralleler Schreibzugriff auf dieselbe Datei.

### 4.2 Cross-Crate-Schnittstellen (Vertrag mit `contextra-vector` innerhalb `F3.4`)
Verifiziert über `rg` in `crates/contextra-vector/`:
1. **Unveränderte Hot-Path-Signaturen für `contextra-vector`:**
   - `validate_vector(&[f32]) -> Result<()>` (`src/lib.rs:87`) — unverändert für Ingest-Validierung (`distance.rs:validate_vector`).
   - `compute_distance(&[f32], &[f32], DistanceMetric) -> Result<f32>` (`src/lib.rs:126`) — Signatur unverändert; innen auf fusionierten Single-Pass umgestellt (`≤ 1,2× simd_auto`).
   - `compute_distance_trusted(&[f32], &[f32], DistanceMetric) -> Result<f32>` (`src/lib.rs:149`) und `compute_distance_f32_bytes_trusted(&[f32], &[u8], DistanceMetric) -> Result<f32>` (`src/lib.rs:176`) — bleiben unberührt ohne Finitheitsprüfung für vorvalidierte Speicher-Vektoren.
   - `dispatch::{dot_product_u8, euclidean_distance_sq_u8, cosine_similarity_parts_u8}` — behalten fail-closed `Result<...>`-Signaturen bei Längenungleichheit.
2. **Sichtbarkeits-Änderung:** `KernelTable` (`dispatch.rs:97`) wird `pub(crate)`. `rg KernelTable crates/` bestätigt **0** Aufrufer außerhalb von `contextra-simd`.
3. **Koordiniertes `F3.4`-Gegenstück in `contextra-vector` (außerhalb `contextra-simd`-Datei-Scope!):**
   - `crates/contextra-vector/src/distance.rs:622-682` enthält noch drei unfehlbare Legacy-`u8`-Wrapper (`euclidean_distance_sq_u8`, `dot_product_u8`, `cosine_similarity_parts_u8`), die bei ungleichen Längen still auf `ScalarKernel` (`.zip()`-Abschneiden) zurückfallen (`P-06`).
   - Diese Legacy-Wrapper werden im `contextra-vector`-Teil von `F3.4` entfernt; es bleiben ausschließlich `try_euclidean_distance_sq_u8`, `try_dot_product_u8` und `try_cosine_similarity_parts_u8` (`distance.rs:597-617`, die an `contextra_simd::*` delegieren).
   - `crates/contextra-vector/benches/distance_bench.rs` dient im `WP-05`-Gate als End-to-End-Messbeleg für `vector_public/cosine` (`compute_distance`) vs. `simd_auto/cosine` (`≤ 1,2×`).

---

## 5. Detail-Arbeitspakete (`WP-01` bis `WP-05`)

### `WP-01` — Formatierung (`G-01`) & Test-Konsolidierung (`R-9`) [`F0.5`]
1. **Ziel & Norm-Ref:** `docs/SPEC.md` §4 (`R-9`), §8.1 (`cargo fmt`), §9 (`F0.5`), `G-01`.
2. **Scope:**
   - **Modify:** `crates/contextra-simd/Cargo.toml` (`autotests = false` + explizite `[[test]]`-Einträge), `crates/contextra-simd/src/dispatch.rs:1247,1265,1395`, `crates/contextra-simd/src/kernels/avx512.rs:452`.
   - **Consolidate (`crates/contextra-simd/tests/`):** Aktuell 7 Dateien → konsolidiert auf **4** Test-Binaries (`≤ 5` Schwelle nach `R-9`):
     1. `tests/differential_and_finite.rs` (aus `all_finite_differential.rs` + `differential_tests.rs`)
     2. `tests/edge_cases_and_conformance.rs` (aus `edge_cases_tests.rs` + `building_block_conformance.rs`)
     3. `tests/kernel_and_cross_validation.rs` (aus `kernel_reference_tests.rs` + `simd_cross_validation.rs`)
     4. `tests/quantized_and_mixed_precision_tests.rs` (eigenständig behalten)
   - **Out-of-Scope:** Änderungen an Produktionslogik oder Signaturen in `src/`.
3. **Abhängigkeiten:** Depends on: `–` | Unblocks: `WP-02`.
4. **Implementierungsschritte:**
   - `cargo fmt -p contextra-simd` ausführen, um die 4 Hunks in `dispatch.rs` und `avx512.rs` zu bereinigen.
   - `autotests = false` in `Cargo.toml` unter `[package]` setzen und genau 4 `[[test]]`-Deklarationen pflegen; alle bestehenden Testfunktionen 1:1 ohne Assertions-Verlust übernehmen.
5. **Pflicht-Tests & Gate:**
   - `cargo fmt -p contextra-simd -- --check` (Exit 0)
   - `cargo test -p contextra-simd --locked` (alle Tests grün, ≤ 4 Integrationstest-Binaries)

---

### `WP-02` — Unsafe-Insel-Härtung (`R-2`), `KernelTable` `pub(crate)` & `simd-avx512`-Feature-Gate [`F3.4`]
1. **Ziel & Norm-Ref:** `docs/SPEC.md` §4 (`R-2`), §7.3, §9 (`F3.4`), `G-05`.
2. **Scope:**
   - **Modify:** `src/lib.rs:28-29`, `src/dispatch.rs:97-110,168,244,267`, `src/kernels/mod.rs:33`, `src/kernels/avx2.rs`, `src/kernels/avx512.rs`, `src/kernels/neon.rs`.
   - **Out-of-Scope:** Fusionierte Distanzschleifen (`WP-03`).
3. **Abhängigkeiten:** Depends on: `WP-01` | Unblocks: `WP-03`.
4. **Implementierungsschritte:**
   - In `src/lib.rs:28-29` `#![allow(clippy::missing_safety_doc)]` und `#![allow(unused_unsafe)]` entfernen (`#![deny(unsafe_op_in_unsafe_fn)]` bleibt aktiv).
   - `cargo clippy -p contextra-simd --all-targets --all-features -- -D warnings` ausführen und jede gemeldete `missing_safety_doc` bzw. `unused_unsafe`-Stelle in `kernels/{avx2,avx512,neon}.rs` und `dispatch.rs` mit vollständiger `# Safety`-Sektion (CPU-Feature-Garantie + `a.len() == b.len()` / Byte-Bounds) und `// SAFETY:`-Kommentaren beheben.
   - In `src/dispatch.rs:97-110`: `pub struct KernelTable` und alle 10 Funktionszeiger-Felder auf `pub(crate)` einschränken.
   - Feature `simd-avx512` (`Cargo.toml:21`) konsequent verdrahten:
     - `src/kernels/mod.rs:33`: `#[cfg(feature = "simd-avx512")] pub(crate) mod avx512;`
     - `src/dispatch.rs:168`: `#[cfg(all(target_arch = "x86_64", feature = "simd-avx512"))]` vor dem `SimdTarget::Avx512`-Arm in `KernelTable::for_target` (ohne Feature liefert `SimdTarget::Avx512` fail-closed `Err(SimdError::InvalidInput(...))`).
     - `src/dispatch.rs:244,267`: `if is_x86_feature_detected!("avx512f")` in `detect_best_target()` mit `#[cfg(feature = "simd-avx512")]` schützen, sodass Default-Builds (`default = ["std"]`) sauber auf AVX2/Scalar laufen und `--features simd-avx512` / `--all-features` AVX-512F/BW/VNNI freischaltet. (Hinweis: Prüfen, ob `contextra-vector` oder Tests `SimdTarget::Avx512` im Default-Build erzwingen → entsprechende Tests mit `#[cfg(feature = "simd-avx512")]` oder `match` für `Err` absichern.)
5. **Pflicht-Tests & Gate:**
   - `cargo clippy -p contextra-simd --all-targets -- -D warnings` (Default-Features)
   - `cargo clippy -p contextra-simd --all-targets --all-features -- -D warnings`
   - `cargo test -p contextra-simd --locked` und `cargo test -p contextra-simd --all-features --locked`
   - `rg -n "missing_safety_doc|unused_unsafe|pub struct KernelTable" crates/contextra-simd/src/` = 0 Treffer

---

### `WP-03` — Fusionierte `all_finite`-Distanzschleife (`§7.3`, `§8.3`, `P-06`) [`F3.4`]
1. **Ziel & Norm-Ref:** `docs/SPEC.md` §8.3, §8.3, `D-35`, §9 (`F3.4`), `P-06`. Ziel: `compute_distance` (untrusted, 1536 d) von `1,44×–1,59×` auf **≤ `1,2× simd_auto`** senken.
2. **Scope:**
   - **Modify:** `src/kernels/scalar.rs`, `src/kernels/avx2.rs`, `src/kernels/avx512.rs`, `src/kernels/neon.rs`, `src/dispatch.rs`, `src/lib.rs:126-130`.
   - **Out-of-Scope:** `compute_distance_trusted` (`lib.rs:149`), `compute_distance_f32_bytes_trusted` (`lib.rs:176`), `u8`-Kernels.
3. **Abhängigkeiten:** Depends on: `WP-02` | Unblocks: `WP-04`.
4. **Exakte Signaturen & Implementierungsschritte:**
   - **Zentraler Slow-Path-Helfer** in `src/lib.rs` (oder `src/dispatch.rs`, `#[cold] #[inline(never)]`):
     ```rust
     #[cold]
     #[inline(never)]
     pub(crate) fn finish_non_finite_distance(
         a: &[f32],
         b: &[f32],
         fallback_distance: f32,
     ) -> crate::Result<f32> {
         crate::validate_vector(a)?;
         crate::validate_vector(b)?;
         Ok(fallback_distance)
     }
     ```
     *Semantik:* Falls `a` oder `b` `NaN`/`±Inf` enthält, liefert `validate_vector` exakt `Err(SimdError::InvalidInput("NaN or Infinity detected in vector"))`. Waren alle Eingaben endlich (Overflow in Zwischensumme), bleibt `fallback_distance` exakt erhaltungsidentisch zum `*_trusted`-Pfad.
   - **1. `src/kernels/scalar.rs` (safe Referenz):**
     - `pub fn cosine_distance_checked_scalar(a: &[f32], b: &[f32]) -> crate::Result<f32>`
     - `pub fn euclidean_distance_checked_scalar(a: &[f32], b: &[f32]) -> crate::Result<f32>`
     - `pub fn dot_product_checked_scalar(a: &[f32], b: &[f32]) -> crate::Result<f32>`
     - Akkumulieren identisch zu `*_scalar` in 4-Element-Chunks + Tail; **vor** Cosine-Zero-Norm-Guard (`if total_norm_a == 0.0 || total_norm_b == 0.0`) wird `!total_dot.is_finite() || !total_norm_a.is_finite() || !total_norm_b.is_finite()` geprüft und bei `true` an `finish_non_finite_distance` delegiert (mit korrekter `fallback_distance` inkl. Zero-Norm-Guard danach). Analog `!sum.is_finite()` bei Euclidean und `!dot.is_finite()` bei DotProduct.
   - **2. `src/kernels/avx2.rs` (`#[target_feature(enable = "avx2", enable = "fma")]`):**
     - `pub(crate) unsafe fn cosine_distance_checked_avx2(a: &[f32], b: &[f32]) -> crate::Result<f32>`
     - `pub(crate) unsafe fn euclidean_distance_checked_avx2(a: &[f32], b: &[f32]) -> crate::Result<f32>`
     - `pub(crate) unsafe fn dot_product_checked_avx2(a: &[f32], b: &[f32]) -> crate::Result<f32>`
     - Nutzen exakt dieselbe unrollte AVX2+FMA-Schleife (`16`/`32` Lanes + `8`-Lane + Scalar-Tail) wie die Trusted-Kernels; Endlichkeitsprüfung erfolgt einmalig auf den reduzierten Skalar-Akkumulatoren (`dot`, `norm_a`, `norm_b` bzw. `sum` bzw. `dot`) **vor** Zero-Norm-Guard / `sqrt()` bzw. Negation, ohne einen einzigen zusätzlichen Vektor-Load oder `x * 0.0` in der inneren Schleife!
   - **3. `src/kernels/avx512.rs` (`#[cfg(feature = "simd-avx512")]`, `#[target_feature(enable = "avx512f")]`):**
     - `pub(crate) unsafe fn cosine_distance_checked_avx512(a: &[f32], b: &[f32]) -> crate::Result<f32>`
     - `pub(crate) unsafe fn euclidean_distance_checked_avx512(a: &[f32], b: &[f32]) -> crate::Result<f32>`
     - `pub(crate) unsafe fn dot_product_checked_avx512(a: &[f32], b: &[f32]) -> crate::Result<f32>`
     - Hinweis: Für 1536 d Cosine/L2/Dot auf AVX-512 ggf. 2×- bzw. 4×-Unrolling in den AVX-512-Hot-Loops auf Basis von `hsum512_ps_avx` halten, damit FMA-Latenz verborgen bleibt; Finitheitsprüfung einmalig auf den reduzierten Skalar-Akkumulatoren vor Zero-Norm-Check.
   - **4. `src/kernels/neon.rs` (`#[cfg(target_arch = "aarch64")]`, `#[target_feature(enable = "neon")]`):**
     - `pub(crate) unsafe fn cosine_distance_checked_neon(a: &[f32], b: &[f32]) -> crate::Result<f32>`
     - `pub(crate) unsafe fn euclidean_distance_checked_neon(a: &[f32], b: &[f32]) -> crate::Result<f32>`
     - `pub(crate) unsafe fn dot_product_checked_neon(a: &[f32], b: &[f32]) -> crate::Result<f32>`
     - Gleiche Ein-Pass-Akkumulation + Skalar-Tail + Finitheitsprüfung vor Zero-Norm-Guard.
   - **5. `src/dispatch.rs` & `src/lib.rs`:**
     - `KernelTable` erhält drei `pub(crate)`-Funktionszeiger-Felder:
       - `pub(crate) cosine_checked_f32: unsafe fn(&[f32], &[f32]) -> Result<f32>`
       - `pub(crate) euclidean_checked_f32: unsafe fn(&[f32], &[f32]) -> Result<f32>`
       - `pub(crate) dot_checked_f32: unsafe fn(&[f32], &[f32]) -> Result<f32>`
     - `KernelTable::scalar()` und `KernelTable::for_target(...)` (Avx2, Avx512 unter `#[cfg(feature = "simd-avx512")]`, Neon) belegen alle drei Felder.
     - `Dispatcher` erhält `cosine_distance_checked`, `euclidean_distance_checked`, `dot_product_distance_checked` (`-> Result<f32>`); freie Funktionen `dispatch::{cosine_distance_checked, euclidean_distance_checked, dot_product_distance_checked}` (inkl. `#[cfg(test)] get_dispatch_override()`).
     - `src/lib.rs:126`: `pub fn compute_distance(a: &[f32], b: &[f32], metric: DistanceMetric) -> Result<f32>` ruft direkt den passenden `dispatch::*_checked(a, b)`-Pfad auf (kein `validate_vector(a)?; validate_vector(b)?;`).
5. **Pflicht-Tests & Gate:**
   - `cargo test -p contextra-simd --all-features --locked`
   - `cargo test -p contextra-vector --locked` (inkl. Prüfung der Verbund-Kompatibilität)
   - `rg -n "validate_vector\(a\)\?" crates/contextra-simd/src/lib.rs` = 0 Treffer in `compute_distance`

---

### `WP-04` — Fused-NaN/±Inf-Differentialtests, `all_finite_neon` & AVX-512-VNNI-Abdeckung [`F3.4`, `F4.1`]
1. **Ziel & Norm-Ref:** `docs/SPEC.md` §4 `DEC-04`, §8.1, §9 (`F3.4`, `F4.1`), `P-06`.
2. **Scope:**
   - **Modify:** Konsolidierte Tests unter `crates/contextra-simd/tests/` (`differential_and_finite.rs`, `edge_cases_and_conformance.rs`, `kernel_and_cross_validation.rs`), `src/dispatch.rs` (`#[cfg(test)]`).
3. **Abhängigkeiten:** Depends on: `WP-03` | Unblocks: `WP-05`.
4. **Implementierungsschritte:**
   - **Fused-NaN/±Inf-Differentialmatrix** (für alle 3 Metriken `Cosine`, `Euclidean`, `DotProduct`, gegen `validate_vector(a)?; validate_vector(b)?; compute_distance_trusted(a, b, metric)`):
     - Position `0`, Mitte (`len / 2`), Tail (`len - 1` sowie alle Positionen in Längen `1..=65`, plus Blockgrenzen `127, 128, 129, 768, 1536, 1537, 4097`).
     - Injektion in `a` allein, `b` allein, und **beide** mit entgegengesetzten Infinities (`a[0] = +Inf, b[0] = +Inf, a[1] = -Inf, b[1] = +Inf` bzw. `(Inf) + (-Inf) -> NaN`).
     - Zero-Norm-Kante: `a = [0.0, NaN, 0.0]`, `b = [0.0, 0.0, 0.0]` → muss `Err(SimdError::InvalidInput("NaN or Infinity detected in vector"))` liefern (nicht `Ok(1.0)`!).
     - Overflow ohne Fehlalarm: Endliche große Werte (`1e20f32`, `1e38f32`), bei denen `x^2` / `x*y` zu `Inf` überläuft, müssen `Ok(...)` exakt wie `compute_distance_trusted` liefern.
     - Unausgerichtete Slices (Offset `0..8`) über `SimdTarget::{Scalar, Avx2, Avx512, Neon}`.
   - **NEON-Nachweis (`all_finite_neon` + `*_checked_neon`):**
     - `cargo check --target aarch64-unknown-linux-gnu -p contextra-simd` (bzw. `cross`/`qemu-aarch64` falls im Runner verfügbar) als fester Gate-Befehl im CI/Protokoll; auf x86_64 ehrlich als Cross-Compile ohne Laufzeit-Hardware trennen, bis ARM-Runner läuft.
   - **AVX-512-VNNI- & Feature-Abdeckung:**
     - Tests sowohl mit `--no-default-features --features std` als auch `--all-features` (`simd-avx512`, `types-compat`, `serde`) ausführen; `test_direct_avx512vnni_u8_kernels_vs_scalar` + `test_vnni_dpbusd_bias_correction_algebraic_model` auf AVX-512-VNNI-fähiger CPU explizit im Prüfbericht als ausgeführt vs. übersprungen dokumentieren.
5. **Pflicht-Tests & Gate:**
   - `cargo test -p contextra-simd --locked`
   - `cargo test -p contextra-simd --all-features --locked`
   - `cargo test -p contextra-simd --no-default-features --features std --locked`

---

### `WP-05` — Benchmark-Gate (`≤ 1,2× simd_auto`), Miri-Scalar-Check & Doku-Sync [`F3.4`, `F4.1`]
1. **Ziel & Norm-Ref:** `docs/SPEC.md` §10.1, §8.2, §8.3, §9 (`F3.4`, `F4.1`), `D-05`.
2. **Scope:**
   - **Modify:** `crates/contextra-simd/benches/simd_bench.rs` (`compute_distance` untrusted vs. `compute_distance_trusted` vs. `simd_auto` für Dimensionen `384`, `768`, `1536`), `crates/contextra-simd/{API.md, SPEC.md, PLAN.md, STATUS.md}`.
   - **Verify (Cross-Crate):** `crates/contextra-vector` Tests & `distance_bench` (nach Entfernung der Legacy-`u8`-Wrapper in `contextra-vector/src/distance.rs:622-682`).
3. **Abhängigkeiten:** Depends on: `WP-04` | Unblocks: `F3.1/F3.3` / `F4.1`.
4. **Implementierungsschritte:**
   - `simd_bench.rs` um Vergleichsgruppe `untrusted_vs_trusted` (1536 d Cosine, Euclidean, DotProduct) ergänzen.
   - Release-Messung auf validiertem Host (Swap = 0, CV < 15 %, §8.3):
     - `cargo bench -p contextra-simd --all-features --locked --bench simd_bench`
     - `cargo bench -p contextra-vector --locked --bench distance_bench -- "dim_1536/"`
     - Nachweis: `compute_distance (untrusted) / simd_auto <= 1,2×` und `compute_distance_trusted / simd_auto <= 1,2×`.
   - Miri-Check (`D-05`, §8.1):
     - `cargo +nightly miri test -p contextra-simd --lib` und skalarer Referenzpfad (`Dispatcher::scalar()` / `kernels::scalar`) mit `0` UB-Funden.
   - Markdown-Suite (`API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md`) gemäß `AGENTS.md` §2 synchronisieren (u. a. `DEC-01..05` auf MSA v3.2 / `F3.4` und Ist-Werte aus dem finalen Lauf).
5. **Pflicht-Tests & Gate:**
   - `./scripts/verify.sh -p contextra-simd` (`fmt`, `clippy`, `test`, `doc`)
   - `cargo test -p contextra-simd --all-features --locked`
   - `cargo +nightly miri test -p contextra-simd --lib`
   - Release-Benchmarks `compute_distance <= 1,2× simd_auto` protokolliert

---

### Ergänzung Rev. 7 — Validierung an der Grenze & NaN-sichere Nachbearbeitung (`D-43`, Erratum `E-43`)
- **Abgrenzung:** `WP-03` (fusioniertes `all_finite`) betrifft ausschließlich die **öffentliche untrusted** API (`compute_distance`). Interne Hot Paths (`contextra-vector` Traversierung, Rescoring, Flat-Filter-Scan) rufen **nur** `*_trusted`-Kernels auf, nachdem Query (einmal je Suche) und gespeicherte Vektoren (einmal beim Insert) validiert wurden — 0 Validierungskosten je Distanzpaar.
- **Neue Invariante `INV-SIMD-FUSED-2`:** Die Endlichkeitsprüfung erfolgt auf den **rohen** Akkumulatoren, bevor irgendein `min`/`max`/`clamp` angewandt wird — `f32::min(NaN, 1.0) == 1.0` würde eine NaN-Vergiftung sonst still maskieren (z. B. Cosine-Clamp auf `[-1, 1]`). Differentialtest: `a = [NaN, …]` mit Cosine-Clamp ⇒ `Err`.
- **Gate:** unverändert `compute_distance ≤ 1,2× simd_auto` (`WP-05`); zusätzlich `vector_trusted_*` ≤ **1,05×** `simd_auto` (heute bereits erfüllt, Regressionsschutz).

## 6. Definition of Done (DoD) für `contextra-simd`

1. **Architektur & Unsafe-Insel (`R-2`, `capabilities.toml`):** `#![allow(clippy::missing_safety_doc, unused_unsafe)]` aus `src/lib.rs:28-29` entfernt; `KernelTable` in `src/dispatch.rs:97` ist `pub(crate)`; alle `unsafe fn` und `unsafe`-Blöcke tragen vollständige `# Safety`-/`// SAFETY:`-Dokumentation; `#[cfg(feature = "simd-avx512")]` konsistent verdrahtet.
2. **Performance & Korrektheit (`§7.3`, `§8.3`, `P-06`):** `compute_distance` nutzt die fusionierte `all_finite`-Schleife über Scalar, AVX2, AVX-512 und NEON ohne separaten Pass und erreicht **`≤ 1,2× simd_auto`** bei 1536 d (neben `compute_distance_trusted ≤ 1,2×`).
3. **Hygiene & Test-Suite (`R-9`, `G-01`):** `cargo fmt --all --check` grün (0 Diffs); `autotests = false` mit ≤ 4 Test-Binaries unter `tests/`; Fused-NaN/±Inf-Differentialtests (Pos 0/Mitte/Tail `1..64`, Zero-Norm, Overflow), `all_finite_neon` (aarch64-kompilierbar/getestet) und AVX-512-VNNI-Matrix grün.
4. **Miri & CI-Gates (`§8.1`, `F4.1`):** `./scripts/verify.sh -p contextra-simd`, `cargo test -p contextra-simd --all-features --locked`, `cargo test -p contextra-vector --locked` und `cargo +nightly miri test -p contextra-simd --lib` grün; `contextra-adversarial-reviewer` für Ring-0-Unsafe-Insel-Änderungen eingeholt.
5. **Dokumentations-Sync (`AGENTS.md` §2):** `API.md`, `SPEC.md`, `PLAN.md` und `STATUS.md` enthalten ausschließlich verifizierte `Datei:Zeile`-Belege, ehrliche ausgeführte vs. nicht-ausgeführte Checks und sind 1:1 synchron.

---

## Nachtrag Rev. 9 (2026-12-03) — Ist-Abgleich und neue Befunde

> Basis: HEAD 7cf9fa82f + uncommitteter Arbeitsbaum. Messwerte aus `evidence/bench-20261202T011303Z-b792f7f32` stammen vom älteren HEAD `b792f7f32` und sind vor einer Optimierung neu zu messen. Befunde unten sind **aus dem Code gelesen**, nicht per Test belegt; jeder beginnt mit dem roten Test. Bei Widerspruch zu den Abschnitten oben gilt für den Ist-Stand dieser Nachtrag, für Normen `docs/SPEC.md`.

### Messlage

- `own_simd` schlägt `simsimd` bei den belastbaren Werten (z. B. dot 384 d 39 ns vs. 69 ns). Mehrere Werte nur wegen Ausreißern nicht belastbar (siehe `bench`-Nachtrag).
- Umfang: ≈2 404 Zeilen, `avx2.rs` 661; 9× verengende Casts.
- Clippy 1.89.0 (2026-12-03, `--all-targets -D warnings`): keine Fehler gemeldet.
- Tests und Zeilenabdeckung am aktuellen Stand: **offen** (Messlauf bei Redaktionsschluss nicht beendet).

### Neue Befunde

- Stichprobe per Muster-Suche ergab keinen neuen Befund. Das ist kein Fehlerfreiheitsnachweis; es fand kein vollständiges Code-Review statt.

### Testabdeckung

- Differentialtest je Kernel gegen Skalar über Längen 0..=129 und unausgerichtete Eingaben, auf Abdeckung prüfen.

### Testergebnisse 2026-12-03 (Nachtrag)

- Lauf 2026-12-03: ohne Befund. Abdeckung Zeilen 71,0 %. Niedrige Abdeckung; Differentialtests je Kernel fehlen (siehe Nachtrag).
