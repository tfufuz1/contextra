# AGENTS.md — `contextra-simd`

> Crate-spezifische Anweisungen. Ergänzen `/AGENTS.md` und `/CLAUDE.md`. Bei Widerspruch gilt die Rangfolge aus `docs/SPEC.md` §2: Norm → `capabilities.toml` → Code am HEAD → Detaildokumente.

| Merkmal | Wert |
| --- | --- |
| Pfad | `crates/contextra-simd` |
| Ring / Klasse | Ring 0 / A |
| Reife (Manifest) | beta |
| Unsafe | ja (Insel, `// SAFETY:` Pflicht) |
| Interne Abhängigkeiten (Obergrenze, Manifest) | `contextra-types` |
| Features (`Cargo.toml`) | `default`, `serde`, `simd-avx512`, `std`, `types-compat` |
| Detailspezifikation | – |
| Testbefehl | `cargo test -p contextra-simd --locked` |

## Zweck und Module
Kernel: `kernels/scalar.rs` (Referenz), `kernels/neon.rs` (ARM), AVX2 und AVX-512 (Feature `simd-avx512`). Der Dispatcher wählt zur Laufzeit den schnellsten verfügbaren Pfad.

## Fachliche Schwerpunkte
Vektorisierung von Dot-Product und Cosinus, Speicherausrichtung, Tail-Behandlung, FMA, Differenztests gegen den Skalarpfad. Benchmarks auf produktionsnahen Dimensionen (typisch 384 bis 1536).

## Harte Regeln
- Der skalare Pfad ist die Wahrheit. Jeder SIMD-Kernel wird differenziell gegen ihn getestet, mit definierten Toleranzen.
- Jeder `unsafe`-Block und jede `unsafe fn` braucht `// SAFETY:` mit den vorausgesetzten CPU-Features und der Längenprüfung.
- Feature-Detection darf nicht übersprungen werden. Ein Kernel läuft nie auf einer CPU ohne das Feature.
- `types-compat` bleibt eine reine Konvertierungsschicht.
- Keine Panics bei Längenunterschieden. Typisierter Fehler oder definiertes Verhalten.

## Verifikation
- `cargo test -p contextra-simd --locked`
- `cargo bench -p contextra-simd` (Regressionen)
- Tests auf ARM und x86, sofern verfügbar.

## Optimierungsfokus
Loop-Unrolling mit mehreren Akkumulatoren; weniger Horizontal-Operationen; Prefetching nur, wenn gemessen sinnvoll.

## Bekannte Befunde
- Keine am HEAD offen.
