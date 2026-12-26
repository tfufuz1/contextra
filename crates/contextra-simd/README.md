# contextra-simd

> Beschreibend (Rang 6). Verbindlich sind [`docs/SPEC.md`](../../docs/SPEC.md), [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) und [`capabilities.toml`](../../capabilities.toml). Offene Arbeit steht nur in [`BACKLOG.md`](../../BACKLOG.md).

SIMD-beschleunigte Distanzberechnungen und Vektor-Operationen.

Normativitätsklasse: **Klasse A (Autarker Baustein)** · Ring 0 Unsafe-Insel (`stable`; SPEC §5).

## Rolle in einem Satz
`contextra-simd` kapselt hardwarenahe SIMD-Vektordistanzberechnungen (AVX2, AVX-512, ARM NEON) und skalare Referenzpfade in einer genau auditierten, sicheren API-Insel mit injizierbarem Dispatcher.

## Baustein-Profil
- **Klasse:** A (Keine internen Pflicht-Dependencies; Standard- und Crate-eigene Typen).
- **Externe Dependencies:** `thiserror`.
- **MSRV:** 1.89.0
- **Lizenz:** `AGPL-3.0-only OR LicenseRef-Contextra-Commercial`

## Standalone-Entnahme (Copy-Paste / Export)
Um diesen Baustein völlig unabhängig in ein anderes Projekt zu übernehmen:
```bash
python3 tools/ctx.py kontext --crate contextra-simd --ebene voll --tests --out target/reports/kontext/contextra-simd.md
```

## Nicht-Ziele
- Keine Vektor-Indexierungsstrukturen (gehört in Vektorindizes wie HNSW).
- Keine Modell-Inferenz oder Generierung.
- Keine Persistenz, WAL oder Transaktionen.
- Keine Mandanten- oder DSGVO-/Löschlogik.

## Garantien & Invarianten
1. **Design by Contract & Safe Public API:** Sämtliche öffentlichen Methoden (`compute_distance_trusted`, `Dispatcher`) sind vollkommen sicher und frei von unkontrollierten Panics.
2. **INV-SIMD-DETERMINISM-1 (Determinismus):** Float-Reduktionen folgen einer festen Summationsordnung über Vektor-Lanes und deterministische Baumreduktion. Die schnellen `f32`-Kerne weichen vom Skalarpfad innerhalb der in den Tests festgelegten Toleranzen ab; bitgleich über alle Befehlssätze sind nur `validate_and_norm_sq`, die `canonical_*`-Funktionen und die Ganzzahl-Kerne (modulo 2³²). Test: `test_inv_simd_determinism_1`.
3. **INV-SIMD-FINITE-1 (Endlichkeit):** **Vorbedingung der Kernels:** Eingaben sind endlich. Die Kernels prüfen nicht selbst; die Prüfung macht `contextra-vector` einmal beim Einfügen. Test: `test_inv_simd_finite_1`.
4. **INV-SIMD-ALIGN-1 (Byte-Puffer-Alignment):** Byte-Puffer müssen mindestens `4 * a.len()` Bytes enthalten (Überzähliges bleibt ungelesen); es werden keine Annahmen über Speicherausrichtung getroffen. Test: `test_inv_simd_align_1`.
5. **Injizierbarer Dispatcher:** Ermöglicht zustandslose, thread-sichere Konfiguration (`Dispatcher::auto()`, `Dispatcher::scalar()`, `Dispatcher::new(SimdTarget)`), ohne auf globalen veränderlichen Zustand angewiesen zu sein.
6. **Skalares Orakel:** Differentialtests verifizieren jeden SIMD-Kernel kontinuierlich gegen die deterministische Skalar-Referenz.

## Minimalbeispiel

```rust
use contextra_simd::{compute_distance_trusted, KernelMetric};
use contextra_simd::dispatch::{Dispatcher, SimdTarget};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a = [1.0f32, 2.0, 3.0, 4.0];
    let b = [2.0f32, 3.0, 4.0, 5.0];

    // Einmalige Prüfung an der Einfügegrenze (Kernels setzen endliche Eingaben voraus)

    // Standard-Berechnung (Runtime-Dispatch auf schnellste verfügbare ISA)
    let dist = compute_distance_trusted(&a, &b, KernelMetric::Cosine)?;
    println!("Cosine distance: {dist}");

    // Injizierbarer Dispatcher (z.B. für Regressionstests gegen Skalarpfad)
    let dispatcher = Dispatcher::new(SimdTarget::Scalar);
    let euc = dispatcher.euclidean_distance(&a, &b)?;
    println!("Scalar Euclidean: {euc}");

    Ok(())
}
```
