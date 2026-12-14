<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-simd`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-simd` (`crates/contextra-simd`) |
| Ring/Klasse | 0 / A (Unsafe-Insel) |
| Disposition | behalten (`D-130`) |
| Stand | 11.12.2026, `HEAD dd639cc` (Revision 2, ersetzt die Fassung vom 08.12.2026) |
| Reifegrad | stabil; Aufräumen offen (`bytemuck`, `types-compat`), AVX-512 und Bench-Gate ungemessen |
| Entscheidungen | D-130, D-117 |
| Befunde | Wurzel `RP-1`, `RP-4`; `capabilities.fragment.toml` führt `types-compat` als `transitional` |
| SPEC | §3.1, §4 R-1, R-2, R-3 |

## 2. Zweck und Abgrenzung

Distanz-Kernels für `f32` (Kosinus, Euklid, Skalarprodukt) und `u8`/SQ8 (`dot_product_u8`, `euclidean_distance_sq_u8`, `cosine_similarity_parts_u8`) mit einmaligem Laufzeit-Dispatch: AVX2+FMA, NEON, Skalar-Referenz; AVX-512 (`avx512f`, `avx512bw`, `avx512vnni`) hinter Feature `simd-avx512` (Default aus).

**Nicht Aufgabe dieses Crates:**

- Prüfung auf NaN/Inf in jedem Aufruf (macht `vector` beim Einfügen; Kernels setzen endliche Eingaben voraus)
- Index-Logik, Quantisierung, Speicherlayout (liegt in `vector`)
- I/O, Zeit, Zufall, Logging

## 3. Ist-Stand

Zählung am HEAD `dd639cc`: **9** Dateien unter `src/`, **3 955** Zeilen `src`, **2 354** Zeilen `tests/` (9 Testdateien), 1 Bench (`simd_bench`), kein Fuzz, **40** `pub fn` (Ziel ≤ 40 **erreicht**). Einziger Nutzer: `contextra-vector` (`distance.rs`, `distance_bench.rs`).

**Größte Dateien:** `dispatch.rs` (1 442), `kernels/avx2.rs` (884), `kernels/avx512.rs` (804), `kernels/scalar.rs` (427), `kernels/neon.rs` (174).

**`unsafe`:** 329 Treffer; `SAFETY`-Kommentare: `avx2` 154, `avx512` 114, `neon` 25, `dispatch` 21 (314 von 329 Treffern; die Differenz sind `unsafe fn`-Signaturen ohne eigenen Block). Verhältnis `unsafe {`-Blöcke zu `SAFETY`: avx2 143/154, avx512 101/114, neon 22/25, dispatch 21/21. Eine lückenlose Prüfung leistet das Arch-Gate (Schritt 4).

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| AVX2/NEON/Skalar | ✔ | ✔ | ✔ | ◐ | `kernels/*`, Tests `kernel_reference_tests`, `differential_tests`, `simd_cross_validation`; Bench vorhanden |
| SQ8-Kernels (`u8`) | ✔ | ✔ | ✔ | ✗ | `dispatch.rs:416…844`, Test `quantized_and_mixed_precision_tests` |
| AVX-512 Default aus | ✔ | ✔ | ◐ | ✗ | Bis 14.12.2026 war das Feature wirkungslos, AVX-512 lief auf jeder CPU mit `avx512f`; jetzt sind Modul, Dispatch und Erkennung daran gebunden. Test `avx512_nur_mit_feature` kann nur auf AVX-512-Geräten rot werden. Gate „≥ 1,2× AVX2“ ungemessen |
| NaN-Prüfung an der Einfügegrenze | ✔ | ✔ | ✔ | ✗ | Kernels prüfen nicht (Test `no_finite_check_in_kernels`); Prüfung in `vector` (`insert_nan_rejected`); Bench-Gate 384 d wegen Hostlast (≈ 7 auf 8 Kernen, Streuung Faktor 3–7) nicht belastbar |
| Dispatch einmalig, ohne globalen Mutable-State | ✔ | ✔ | ✔ | – | `OnceLock<SimdTarget>` (`dispatch.rs:83`); Override nur `#[cfg(test)]` und thread-lokal |
| ohne `bytemuck` | ✔ | ✔ | ✔ | – | Abhängigkeit entfernt; Byte-Ausrichtung durch `f32_bytes_unaligned_offsets` belegt (AVX-512 und NEON auf dem Prüfhost nicht ausgeführt) |
| Feature `types-compat` entfernt | ✔ | ✔ | ✔ | – | Abbildung `DistanceMetric`/`SimdError` liegt in `vector/src/distance.rs` |
| SAFETY-Lückenlosigkeit | ✔ | ✔ | ✔ | – | Gate `unsafe_blocks_haben_safety_kommentar`; es prüft das Vorhandensein, nicht den Inhalt. Viele Begründungen sind noch allgemein gehalten |

**Bekannte Defekte und Abweichungen:**

- `dispatch.rs` (1 442 Zeilen) enthält neben dem Dispatcher je Kernel zwei Wrapper (Methode und freie Funktion). Das ist wiederholter Code (Kandidat für ein Makro oder Entfernen der freien Funktionen); nur mit Messung und ohne `pub`-Bruch, solange `vector` die freien Funktionen nutzt.
- Messungen: AVX-512-Gerät steht nicht zur Verfügung; 384-d-Bench ist unter Last unbrauchbar. Keine Zahl behaupten (`D-117`).

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | **keine** | **keine** | Ring-0-Klasse A: `may_depend_on = []` |
| Nutzer | `contextra-vector` | `contextra-vector` | – |
| extern | `thiserror` | nur `thiserror` | Wurzel `RP-1` |
| dev | `proptest`, `criterion`, `simsimd` | wie heute | Referenz- und Kreuzvalidierung |

## 5. Zielarchitektur

Kernels bleiben rein. `dispatch.rs` wählt einmal beim Start (`OnceLock`), kein globaler Mutable-State im Release. Die Eingabe-Vorbedingung („alle Werte endlich, gleiche Länge“) steht im Doc jeder öffentlichen Funktion; Längenfehler liefern `SimdError`, nie Panic.

```
contextra-simd/src/
  lib.rs        Re-Exports, compute_distance_trusted, compute_distance_f32_bytes_trusted
  metric.rs     DistanceMetric (eigener Typ, KEINE Abhängigkeit zu types)
  error.rs      SimdError
  dispatch.rs   SimdTarget, Dispatcher, KernelTable, detect_best_target
  kernels/      scalar (Referenz), avx2, avx512 (feature), neon
```

Keine Locks, keine Nebenläufigkeit außer dem einmaligen `OnceLock`. `unsafe` nur in `kernels/*` und `dispatch.rs` (Funktionszeiger-Aufruf, `target_feature`); jeder Block mit `// SAFETY:` und Test.

## 6. Datenformate und Persistenz

Keine. `*_f32_bytes` lesen `f32` aus Bytes in nativer Reihenfolge (Little Endian auf allen Zielplattformen); das ist **kein** Plattenformat des Crates, sondern der Vertrag mit `vector` (`vec_tail`, Segmentlayout `CSG2`).

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| NaN/Inf in Eingabe | `vector` lehnt beim Einfügen mit `InvalidInput` ab; Kernel sieht nie NaN | `insert_nan_rejected` (`vector`), `no_finite_check_in_kernels` |
| Längen ungleich, Byteanzahl nicht durch 4 teilbar | `SimdError`, kein Panic | `edge_cases_tests` |
| Leere Eingabe | definierte Distanz oder Fehler (je Metrik dokumentiert) | `edge_cases_tests` |
| Befehlssatz nicht von der CPU gemeldet | Dispatch wählt Skalar oder den nächstkleineren Pfad | `dispatch.rs` (`detect_best_target`); Testabdeckung in `building_block_conformance` zu prüfen (Schritt 5) |
| EIO, ENOSPC, Abbruch, Poison | nicht anwendbar | – |

## 8. Invarianten und Garantiegrenzen

1. **I-SIMD-1** Jeder Kernel = Skalar-Referenz innerhalb einer festen ULP-Grenze (Property-Test `kernel_ulp_randlaengen`).
2. **I-SIMD-2** Kein `unsafe` ohne `// SAFETY:` (Gate Schritt 4).
3. **I-SIMD-3** Dispatch wählt nie einen Befehlssatz, den die CPU nicht meldet (`is_x86_feature_detected!`).
4. **I-SIMD-4** Kein Kernel liest oder schreibt außerhalb der übergebenen Slices (Tests mit Randlängen 0…2·Vektorbreite+1, Miri-Lauf für den Skalarpfad, Schritt 5).
5. **I-SIMD-5** Die Crate hat keine Abhängigkeit zu einem anderen Contextra-Crate (`capabilities.toml`).
6. **I-SIMD-6** Gleiche Eingabe liefert auf demselben Gerät dieselbe Ausgabe (kein Zufall, keine Zeit, R-3). Zwischen Befehlssätzen gilt nur I-SIMD-1, **nicht** Bitgleichheit (Folge für `T-13` in `vector`/`engine`: Neustart auf demselben Gerät).

**Garantiegrenze:** keine Bitgleichheit zwischen AVX2, AVX-512 und NEON; Ranglisten können sich bei fast gleichen Scores unterscheiden. Evaluationen und Golden-Tests fixieren den Pfad über das Testfeature im Dispatcher.

## 9. Öffentliche API

Distanzfunktionen (frei und als `Dispatcher`-Methoden), `DistanceMetric`, `SimdError`, `SimdTarget`, `detect_best_target`, `compute_distance_trusted`. Features: `std` (Default), `simd-avx512`; `types-compat` ist entfernt (Schritt 4). Ziel ≤ 40 `pub fn` (HEAD 40, erreicht; Zähltest sichert das).

## 10. Umsetzungsschritte

### Vorrang: Rev. 14 (Produktspezifikation, 13.12.2026)

Diese Schritte gehen den übrigen Schritten in §10 vor (`D-168`, SPEC §11). Test zuerst. Status: alle offen.

- **Phase 0.** Kein Beitrag zum MVP-Pfad (BM25); offene Schritte ruhen, nur Fehlerbehebungen.

Ein Schritt = ein PR, direkt auf `main`. Test zuerst, rot aus dem genannten Grund. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 ✔ | `F1.3` | NaN/Inf-Prüfung aus den Kernels entfernen | `no_finite_check_in_kernels` | erledigt (`c436bdfc0`); Bench-Gate 384 d offen (Hostlast) | S | 20 % |
| 2 ✔ | `F1.5` | Features `serde`, `tracing` entfernen | `--all-features`-Build | erledigt | S | 100 % |
| 3 ✔ | `RP-1` | **`bytemuck` entfernen** (zuvor prüfen, dass `*_f32_bytes` Ausrichtung ohne `bytemuck` sicher behandeln: Test mit unausgerichteten Byte-Slices, Offset 1…3) und Doku in `lib.rs` korrigieren | `RUSTFLAGS="-D unused_crate_dependencies" cargo check -p contextra-simd --lib` (rot: `bytemuck`); Test `f32_bytes_unaligned_offsets` | Lint grün, Test grün | S | 0 % |
| 4 ✔ | `F1.5` | **`types-compat` entfernen** (`From<…> for types::DistanceMetric` nach `vector/src/distance.rs` verlegen, falls dort noch gebraucht), `contextra-types`-Kante und `transitional` im `capabilities.fragment.toml` entfernen | `cargo tree -p contextra-simd -e normal \| rg contextra-types` leer (rot: Feature vorhanden); Arch-Gate `may_depend_on = []` | Feature-Liste `std`, `simd-avx512`; Fragment ohne `transitional` | S | ca. 20 Zeilen |
| 5 ✔ | `F0.5` | **SAFETY-Gate:** `tests/arch/tests/safety_kommentare.rs` verlangt `// SAFETY:` im zusammenhängenden Kommentarblock unmittelbar über jedem `unsafe`-Block, jeder `unsafe fn`-Definition und jedem `unsafe impl` in `sys` und `simd` (`unsafe fn` auch per `# Safety`). Funktionszeigertypen, Kommentare und Strings zählen nicht. Ersetzt die starre 3-Zeilen-Regel, die längere Begründungen fälschlich gemeldet hätte. Miri-Lauf für Lib- und Ausrichtungs-/Randlängen-Tests | `safety_gate_erkennt_verstoesse`, `safety_gate_ohne_fehlalarme` | Gate grün, Rot-Probe im Commit | M | 0 % |
| 6 | `RP-4` | Wiederholten Code in `dispatch.rs` (je Kernel Methode + freie Funktion) prüfen; nur zusammenlegen, wenn `vector` nicht die freien Funktionen braucht und Bench ≤ ±3 % bleibt | Bench-Vergleich vorher/nachher auf ruhigem Host | `dispatch.rs` kleiner, `pub fn` ≤ 40 | M | 15 bis 25 % von 1 442 (S, ungemessen) |
| 7 ◐ | `F4.1` | Messung: 384-d-Bench auf ruhigem Host (Last < 1 je Kern), AVX-512 auf einem Gerät mit `avx512f/bw/vnni`; Ergebnis in `evidence/`, Schwellen per Registereintrag (`D-117`). **Erledigt:** `simd_bench` meldet `INVALID` und endet mit Fehler, wenn die Last vor oder nach dem Lauf ≥ 1 je logischem Kern ist. **Offen:** die Messung selbst; der Entwicklungsrechner hat kein AVX-512 und belegten Swap (`D-38`) | `bench_lastpruefung`; Rot-Probe: unter Last 10 maß der alte Bench, der neue bricht ab | Messwerte `M` im Register | S | 0 % |

**Reihenfolge:** 3 und 4 sofort; 5 danach (verhindert Rückfall); 6 nur mit Messung (7 zuerst); 7 braucht Hardware.

## 11. Teststrategie

- Property-Tests Kernel vs. Skalar je Befehlssatz (CI: AVX2 auf x86, NEON auf macOS aarch64).
- Randlängen 0…2·Vektorbreite+1, unausgerichtete Byte-Slices, Extremwerte (Subnormale, große Beträge; nur endliche).
- Kreuzvalidierung gegen `simsimd` (dev-Abhängigkeit) in `simd_cross_validation`.
- Differenzialtest alt/neu bei jeder Änderung an `dispatch.rs` (Schritt 6).
- Miri für Skalarpfad (Schritt 5); die Intrinsics-Pfade sind unter Miri nicht ausführbar und stehen deshalb unter dem SAFETY-Gate.
- Bench `simd_bench` auf R1; kein Wert wird als Gate behauptet, bevor er ruhig gemessen ist.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| Unsafe-Insel | `tests/arch` `unsafe_nur_in_inseln` | 0 Verstöße | ✔ |
| SAFETY je Block | `tests/arch` `unsafe_blocks_haben_safety_kommentar` | 0 Stellen ohne Kommentar | ✔ (Rot-Probe `neon.rs`) |
| Ungenutzte Abhängigkeiten | `RUSTFLAGS="-D unused_crate_dependencies" cargo check -p contextra-simd --lib` | kein Fehler | ✔  |
| Keine interne Kante | `tests/arch` Kantenprüfung | `may_depend_on = []` | ✔ |
| AVX-512 ≥ 1,2× AVX2 | Bench auf AVX-512-Gerät | ≥ 1,2× | ungemessen; Default aus |
| Distanz 384 d, kein Rückschritt nach Schritt 1 | `simd_bench` auf ruhigem Host | ± 3 % | ungemessen |
| Rot-Probe | jedes neue Gate einmal absichtlich verletzen (R-12) | Bericht im PR | je Schritt |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| NaN erreicht Kernel über anderen Pfad (Import, Restore) | falsche Distanzen | `import.rs` und `restore` nutzen dieselbe Einfügeprüfung (`vector`); Test dort |
| `bytemuck` entfernt, Ausrichtung falsch | UB oder Panic bei `*_f32_bytes` | Test `f32_bytes_unaligned_offsets` vor dem Entfernen; Lesen per `from_le_bytes`/`chunks_exact` statt Cast, falls nötig |
| Kernels liefern zwischen Geräten abweichende Ranglisten | Evaluation nicht reproduzierbar | Pfad fixierbar im Test; Garantiegrenze dokumentiert (Kap. 8) |
| Aufräumen von `dispatch.rs` verändert Hot-Path | Latenz | Schritt 6 nur mit Bench ±3 % |
| AVX-512-Takt-Drosselung | Gesamtlast langsamer | Default aus bleibt; Aktivierung nur mit Messung (`D-117`) |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-vector` | Kernels ohne NaN-Prüfung; übernimmt `DistanceMetric`-Abbildung (Schritt 4) | `crates/contextra-vector/PLAN.md` §14 |
| `contextra-arch-tests` | SAFETY-Gate (Schritt 5), Kantenprüfung (Schritt 4) | `tests/arch/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-130 |
| 09.12.2026 | `plan/vector-s4` | Partner-Update: `contextra-vector` Schritt 4 (`insert_nan_rejected`) erledigt | D-130 |
| 09.12.2026 | `3a055b970` | Schritt 2 (`F1.5`): Features `serde`, `tracing` entfernt | D-130 |
| 09.12.2026 | `dcab29186` | Schritt 1 (`F1.3`) im Crate: `all_finite` aus Tabelle, Dispatch und Kernels entfernt; Tests `no_finite_check_in_kernels`, `kernel_ulp_randlaengen` | D-130 |
| 09.12.2026 | `c436bdfc0` | Schritt 1 abgeschlossen: `validate_vector` aus simd entfernt; Bench-Gate 384 d wegen Hostlast nicht belastbar | D-130 |
| 11.12.2026 | `dd639cc` | **Revision 2:** Ist-Stand neu gezählt (3 955 Zeilen, 40 `pub fn`, Ziel erreicht); `bytemuck` ungenutzt (`RP-1`, Schritt 3); `types-compat` ohne Nutzer, Entfernung statt „Welle 6“ (Schritt 4); SAFETY-Gate (Schritt 5), `dispatch.rs`-Aufräumen mit Messvorbehalt (Schritt 6), Messschritt (Schritt 7); Garantiegrenze „keine Bitgleichheit zwischen Befehlssätzen“ aufgenommen | D-130, Wurzel-PLAN Rev. 2 |
| 2026-12-13 | c66c4cdf1 | Abschnitt „Vorrang: Rev. 14“ in §10 ergänzt (`docs/PRODUKTSPEZIFIKATION.md`); nur Planänderung, kein Code. | `D-168` |
| 14.12.2026 | `55fa03c27` | Schritt 3 (`RP-1`): `bytemuck` entfernt; Test `f32_bytes_unaligned_offsets` ersetzt `test_unaligned_f32_bytes_slice_windows` (dessen Slices waren immer 4-Byte-ausgerichtet). Auf ausdrücklichen Auftrag trotz Rev.-14-Ruhe (§10) | D-130 |
| 14.12.2026 | `e47b91c19` | Schritt 4 (`F1.5`): Feature `types-compat` und Kante zu `contextra-types` entfernt; Wurzel-`capabilities.toml` auf `may_depend_on = []`. SPEC §3.1 nennt weiter `types (opt.)` als erlaubt (geschützt, nicht geändert) | D-130 |
| 14.12.2026 | `683d038c1` | Schritt 5 (`F0.5`): SAFETY-Gate und CI-Schritt „Miri (contextra-simd)“; Begründungsblock statt 3-Zeilen-Regel; `allow(clippy::missing_safety_doc)` entfernt | D-130 |
| 14.12.2026 | `3d334701f` | Fehlerbehebung zu D-130: `simd-avx512` bindet Modul, Dispatch und Erkennung; CI-Job mit Feature | D-130 |
| 14.12.2026 | `c3c183a25` | Schritt 7, erster Teil (`F4.1`): Lastprüfung in `simd_bench`; keine Messwerte, Schritt 6 deshalb nicht begonnen | D-38, D-117 |
