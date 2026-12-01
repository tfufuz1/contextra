# PLAN.md — `contextra-simd` (Disjunkte Arbeitspakete)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.1, §4 `R-2`, §7.3, §8.1, §8.3, §9 `R2.3`).
> Strikte Regel: Parallele `WP`s berühren disjunkte Dateimengen.

## 1. Schwachstellen- & Optimierungsmatrix
| Komponente | IST-Schwachstelle | Konkrete Maßnahme & Trade-off | Prio | WP |
| --- | --- | --- | --- | --- |
| Unsafe-Dokumentation (`R-2`) | `lib.rs:28-29` unterdrückt `missing_safety_doc` und `unused_unsafe` | Attribute entfernen, `# Safety` + `// SAFETY:` in allen Kernels/`dispatch.rs` ergänzen | **P0** | `WP-01` |
| Sichtbarkeit `KernelTable` (`§7.3`) | `dispatch.rs:97` exportiert `KernelTable` (mit `unsafe fn`-Feldern) als `pub` | Auf `pub(crate)` einschränken (0 externe Aufrufer) | **P1** | `WP-01` |
| `compute_distance` Overhead (`§7.3`) | 2-Pass (`validate_vector` ×2 + `compute_distance_trusted`) überschreitet `1,2x simd_auto` | `all_finite`-Bitcheck (`x * 0.0` / Exponentenmaske) in Cosine/L2/Dot-Loops fusionieren | **P0** | `WP-02` |
| Test-Suite (`R-9`) | 7 Testdateien ohne Fused-NaN-Differentialtests | Fused-NaN-Tests ergänzen & ggf. auf ≤ 6 Test-Binaries konsolidieren | **P1** | `WP-03` |
| Benchmark- & Miri-Gate (`§8.1`, `§8.3`) | Schwellwert `compute_distance <= 1,2x simd_auto` noch nicht gegen fusionierten Pfad belegt | `simd_bench` + Miri auf `scalar`-Pfad ausführen, Doku-Sync | **P1** | `WP-04` |

## 2. Disjunkte Arbeitspakete (DAG)

### `WP-01` — `SAFETY`-Doku (`R-2`) & `KernelTable` auf `pub(crate)` (`§7.3`)
1. **Ziel & DEC:** `docs/SPEC.md` §4 `R-2`, §7.3, `DEC-01`, `DEC-02`.
2. **Scope:** Modify `src/lib.rs` (Zeilen 28-29 entfernen), `src/dispatch.rs` (`KernelTable` → `pub(crate)`), `src/kernels/{avx2,avx512,neon}.rs` (`# Safety` und `// SAFETY:` vervollständigen, `unused_unsafe` beseitigen).
3. **Abhängigkeiten:** Depends on: `–` | Unblocks: `WP-02`.
4. **Schritte:** `#![allow(clippy::missing_safety_doc, unused_unsafe)]` entfernen; `cargo clippy --all-targets -- -D warnings` als Arbeitsliste abarbeiten; `KernelTable` auf `pub(crate)` setzen.
5. **Gate:** `cargo clippy -p contextra-simd --all-targets --all-features -- -D warnings`.

### `WP-02` — Fusionierte `all_finite`-Distanzschleife (`§7.3`, `R2.3`)
1. **Ziel & DEC:** `docs/SPEC.md` §7.3, §8.3, §9 `R2.3`, `DEC-03`.
2. **Scope:** Modify `src/kernels/{scalar,avx2,avx512,neon}.rs`, `src/dispatch.rs`, `src/lib.rs`.
3. **Abhängigkeiten:** Depends on: `WP-01` | Unblocks: `WP-03`.
4. **Schritte:**
   - In `scalar.rs`, `avx2.rs`, `avx512.rs` (`#[cfg(feature = "simd-avx512")]`) und `neon.rs`: Cosine-, L2- und DotProduct-Schleifen um akkumulierte Endlichkeits-Prüfung (`finite_mask` / `x * 0.0`) erweitern, ohne zusätzlichen Speicherdurchlauf.
   - `dispatch.rs` & `lib.rs::compute_distance` auf die fusionierten Kernels verdrahten; `compute_distance_trusted` bleibt unberührt.
5. **Gate:** `cargo test -p contextra-simd --all-features --locked`, `cargo test -p contextra-vector --locked`.

### `WP-03` — Fused-NaN-Differentialtests & Test-Konsolidierung (`R-9`)
1. **Ziel & DEC:** `docs/SPEC.md` §4 `R-9`, `DEC-04`.
2. **Scope:** Modify `Cargo.toml` (`autotests = false` falls > 5 Binaries), `tests/`.
3. **Abhängigkeiten:** Depends on: `WP-02` | Unblocks: `WP-04`.
4. **Schritte:** Property- und Differentialtests für alle Metriken und Längen (inkl. Tail-Elemente `1..64` mit NaN/±Inf an Position `0`, Mitte, Tail) über `SimdTarget::{Scalar, Avx2, Avx512, Neon}` verifizieren.
5. **Gate:** `cargo test -p contextra-simd --all-features --locked`.

### `WP-04` — Benchmark-Gate (`<= 1,2x simd_auto`), Miri-Check & Doku-Sync
1. **Ziel & DEC:** `docs/SPEC.md` §8.1, §8.3, §9 `R2.3`.
2. **Scope:** Modify `benches/simd_bench.rs`, `crates/contextra-simd/*.md`.
3. **Abhängigkeiten:** Depends on: `WP-03` | Unblocks: `–`.
4. **Schritte:** `simd_bench` (Dimensionen 384, 768, 1536) ausführen und Verhältnis `compute_distance / simd_auto <= 1,2` dokumentieren; Miri-Lauf auf `scalar`-Tests (`§8.1`); Markdown-Suite synchronisieren.
5. **Gate:** `cargo fmt --all --check`, `cargo clippy -p contextra-simd --all-targets -- -D warnings`, `cargo test -p contextra-simd --locked`, `cargo bench -p contextra-simd` (Schwelle `<= 1,2x`).
