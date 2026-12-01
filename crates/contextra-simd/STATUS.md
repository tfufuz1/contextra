# STATUS.md — `contextra-simd` (Live-Board)

> **Stand:** 2026-12-01 · **Basis-HEAD:** `7c4f50b80` · **Ring / Klasse / Status:** Ring 0 / Klasse A / `beta` (**Unsafe-Insel**)
> **Normative Basis:** `docs/SPEC.md` (MSA v3.2 – Final, inkl. Erratum `E-34`), `docs/ENTSCHEIDUNGEN.md` (Rev. 6), `capabilities.toml`
> **Master-Backlog-Zuordnung (`TASKS.md`):** `R0.1` (`WP-01`) · `R2.3b` (`WP-02`..`WP-04`) · `R4.1` (`WP-05`)
> **Pflege-Regeln:** `AGENTS.md` §2 · Detail-Spezifikation → [`PLAN.md`](PLAN.md).

---

## 1. Gesamtstand
- **Phase:** MSA v3.2 Abgleich abgeschlossen; **0/5 WPs** umgesetzt.
- **Verifizierte Baseline (HEAD `7c4f50b80` + Evidenz):**
  - `stress__simd` (`evidence/bench-20261201T030735Z-868a64362/summary.md`): **PASS** (96 Tests × 7 Läufe, 0 rot, 0 flaky).
  - PR #6119 / WP-S1 (`evidence/2026-12-01-wp14-distance-validation/README.md`):
    - `compute_distance_trusted` (`vector_trusted/cosine`, 1536 d): **0,89×–0,97× `simd_auto`** (144–150 ns) — erfüllt `≤ 1,2×`.
    - `simd_bench` (`euclidean_f32` vs. `euclidean_f32_bytes`, 768 d): **1,03×–1,05×** (`56,7–61,1 ns` vs. `59,7–63,1 ns`).
    - `compute_distance` (`vector_public/cosine`, 1536 d, untrusted): **1,44×–1,59× `simd_auto`** (238–244 ns) — **verfehlt `≤ 1,2×`** (`P-06`) wegen separatem 85–90-ns-`all_finite`-Pass in `src/lib.rs:127-128`.
  - `cargo fmt -p contextra-simd -- --check` (am HEAD `7c4f50b80` geprüft): **FAIL** (4 Hunks in `src/dispatch.rs:1247,1265,1395` und `src/kernels/avx512.rs:452`; `G-01`).
  - Statischer Code-Audit am HEAD `7c4f50b80`: `src/lib.rs:28-29` enthält noch `#![allow(clippy::missing_safety_doc, unused_unsafe)]` (`G-05`), `src/dispatch.rs:97` exportiert `KernelTable` noch als `pub`, `Cargo.toml:21` `simd-avx512` wird in `avx512.rs`/`dispatch.rs` noch nicht per `#[cfg(feature = "simd-avx512")]` gegated, und `tests/` hat 7 separate Dateien ohne `autotests = false` (`R-9`).
- **Noch nicht ausgeführte / abgebrochene Prüfungen (ehrlich offen):**
  - `all_finite_neon` (`src/kernels/neon.rs:188`): auf x86_64 nicht kompiliert und nicht ausgeführt.
  - `bench__simd__simd_bench`, `miri__simd__{sb,tb}`, `san__asan__simd`: in `evidence/bench-20261201T030735Z-868a64362/summary.md` abgebrochen (Strg-C).
- **Aktive Blocker:**
  - `R2.3b` / `WP-03` (`P-06`): Fusionierte `all_finite`-Distanzschleife für Cosine/Euclidean/Dot erforderlich, um `compute_distance (untrusted) ≤ 1,2× simd_auto` (`docs/SPEC.md` §8.3) zu erreichen.

---

## 2. Work-Package-Board (1:1 synchron zu `PLAN.md` §5)

| WP-ID | Master-Ref | Titel | Status | Owner/Lock | Scope (Kurz) | Abhängigkeiten | Nächster Schritt / Gate |
|---|---|---|---|---|---|---|---|
| `WP-01` | `R0.1` | Formatierung (`G-01`) & Test-Konsolidierung (`R-9`) | **TODO** | – | `Cargo.toml` (`autotests = false`), `tests/` (7→4 Binaries), `dispatch.rs`, `avx512.rs` | – | `cargo fmt -p contextra-simd`; Tests auf 4 Binaries bündeln; `cargo test --locked` |
| `WP-02` | `R2.3b` | Unsafe-Insel-Härtung (`R-2`), `KernelTable` `pub(crate)` & `simd-avx512` | **TODO** | – | `src/lib.rs:28-29`, `src/dispatch.rs:97,168,244,267`, `src/kernels/{mod,avx2,avx512,neon}.rs` | `WP-01` | `#![allow(missing_safety_doc, unused_unsafe)]` raus; `# Safety` / `// SAFETY:`; `KernelTable` `pub(crate)`; `#[cfg(feature = "simd-avx512")]` |
| `WP-03` | `R2.3b` | Fusionierte `all_finite`-Distanzschleife (`§7.3`, `§8.3`, `P-06`) | **TODO** | – | `src/kernels/{scalar,avx2,avx512,neon}.rs`, `src/dispatch.rs`, `src/lib.rs:126-130` | `WP-02` | Fused `*_checked_*`-Kernels + `finish_non_finite_distance`-Slow-Path verdrahten |
| `WP-04` | `R2.3b` / `R4.1` | Fused-NaN/±Inf-Differentialtests, `all_finite_neon` & VNNI-Matrix | **TODO** | – | Konsolidierte `tests/`, `src/dispatch.rs` (`#[cfg(test)]`) | `WP-03` | Pos `0`/Mitte/Tail `1..64`, Zero-Norm/Overflow, `aarch64`-Compile, VNNI/Feature-Matrix |
| `WP-05` | `R2.3b` / `R4.1` | Benchmark-Gate (`≤ 1,2× simd_auto`), Miri-Scalar & Doku-Sync | **TODO** | – | `benches/simd_bench.rs`, `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md` | `WP-04` | `simd_bench` + `distance_bench` (`≤ 1,2×`), `cargo +nightly miri test --lib`, `./scripts/verify.sh -p contextra-simd` |

---

## 3. Offene Übergaben / Handoff-Notizen
- **`[2026-12-01] [PLAN/STATUS-Sync] [HEAD 7c4f50b80]`:** `PLAN.md` und `STATUS.md` vollständig auf `docs/SPEC.md` (MSA v3.2 – Final, inkl. `E-34`), `docs/ENTSCHEIDUNGEN.md` (Rev. 6), `TASKS.md` (`R0.1`, `R2.3b`, `R4.1`) und den verifizierten Code-Stand am HEAD `7c4f50b80` synchronisiert.
- **`[2026-12-01] [WP-02/WP-03 → contextra-vector (`R2.3b`)]`:**
  - `KernelTable` wird `pub(crate)` (0 externe Aufrufer im Workspace verifiziert).
  - Die öffentlichen Signaturen `validate_vector`, `compute_distance`, `compute_distance_trusted`, `compute_distance_f32_bytes_trusted` und `dispatch::{dot_product_u8, euclidean_distance_sq_u8, cosine_similarity_parts_u8}` bleiben für `contextra-vector/src/distance.rs` unverändert stabil.
  - **Pflicht-Gegenstück in `contextra-vector` (`R2.3b`, außerhalb `contextra-simd`-Scope):** Die fehlerhaften unfehlbaren Legacy-`u8`-Wrapper in `crates/contextra-vector/src/distance.rs:622-682` (stilles `.zip()`-Abschneiden bei ungleichen Längen) werden dort entfernt; nur `try_euclidean_distance_sq_u8`, `try_dot_product_u8` und `try_cosine_similarity_parts_u8` (`distance.rs:597-617`) bleiben erhalten (`P-06`, `SPEC.md` §7.3).
- **`[2026-12-01] [WP-02/WP-03 → Review & Zielhardware]`:**
  - Änderungen in `WP-02` und `WP-03` berühren die Ring-0-Unsafe-Insel (`contextra-simd`) und erfordern bei Umsetzung zwingend einen `contextra-adversarial-reviewer`-Durchlauf (`AGENTS.md` / Arbeitsprotokoll).
  - `neon.rs` (`all_finite_neon` + `*_checked_neon`) erfordert mindestens `cargo check --target aarch64-unknown-linux-gnu` im CI und eine explizite Laufzeit-Verifikation auf ARM-Hardware, bevor NEON als laufzeitgeprüft markiert wird.
