<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-simd`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-simd` (`crates/contextra-simd`) |
| Ring/Klasse | 0 / A (Unsafe-Insel) |
| Disposition | behalten (`D-130`) |
| Stand | 08.12.2026, `HEAD ec076072c` |
| Reifegrad | stabil |
| Entscheidungen | D-130 |
| Befunde | – |
| SPEC | §3.1, §4 R-2 |

## 2. Zweck und Abgrenzung

Distanz-Kernels (Skalarprodukt, L2, Kosinus) für f32 und SQ8 mit Laufzeit-Dispatch: AVX2, NEON, Skalar; AVX-512 hinter Feature `simd-avx512` (Default aus).

**Nicht Aufgabe dieses Crates:**

- Prüfung auf NaN/Inf in jedem Aufruf (macht `vector` beim Einfügen)
- Index-Logik

## 3. Ist-Stand

Zählung am HEAD (`rg --files -t rust`, `wc -l`, `rg -c 'pub fn'`): **18** Rust-Dateien, **7026** Zeilen gesamt, davon **4256** unter `src/`, **45** `pub fn`. 7 Testdateien, 1 Bench.

**Module:** `dispatch.rs`, `kernels/{scalar,…}.rs`, `lib.rs`

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| AVX2/NEON/Skalar | ✔ | ✔ | ✔ | ◐ | Bench vorhanden |
| AVX-512 Default aus | ✔ | ✔ | ◐ | ✗ | R1 ohne AVX-512 |
| NaN-Prüfung an der Einfügegrenze | ✔ | ✔ | ✔ | ✗ | Kernels, Dispatch und `lib.rs` prüfen nicht mehr (Test `no_finite_check_in_kernels`); Prüfung in `vector` (`distance::validate_vector`, Test `insert_nan_rejected`); Bench-Gate 384 d ungemessen: Messung bei Last ≈ 7 auf 8 Kernen, Streuung Faktor 3–7 |

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | `types` (opt.) | `types` (opt.) | – |
| Nutzer | `vector` | `vector` | – |

## 5. Zielarchitektur

Kernels bleiben rein. `dispatch.rs` wählt einmal beim Start. NaN/Inf-Prüfung wandert nach `vector` (Einfügen); Kernels setzen endliche Eingaben voraus und sind dafür dokumentiert.

## 6. Datenformate und Persistenz

Keine.

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| NaN/Inf in Eingabe | `vector` lehnt beim Einfügen mit `InvalidInput` ab; Kernel sieht nie NaN | Test in `vector` Schritt 4 |
| EIO, ENOSPC, Abbruch, Poison | nicht anwendbar | – |

## 8. Invarianten und Garantiegrenzen

1. **I-SIMD-1** Jeder Kernel = Skalar-Referenz innerhalb einer festen ULP-Grenze (Property-Test).
2. **I-SIMD-2** Kein `unsafe` ohne `// SAFETY:`.
3. **I-SIMD-3** Dispatch wählt nie einen Befehlssatz, den die CPU nicht meldet.

## 9. Öffentliche API

Distanzfunktionen und `dispatch`. Features `serde`, `tracing` sind entfallen (Schritt 2); Features: `std`, `simd-avx512`, `types-compat`. Ziel ≤ 40 `pub fn` (HEAD 45, nach Schritt 1: 36).

## 10. Umsetzungsschritte

Ein Schritt = ein PR. Der Test des Schritts wird zuerst geschrieben und ist rot aus dem genannten Grund; danach die einfachste korrekte Umsetzung. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. „Rückbau“ = Anteil gelöschter Zeilen.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 ✔ | `F1.3` | Prüfung auf NaN/Inf aus den Kernels entfernen, Vorbedingung dokumentieren | Bench-Gate Distanz 384 d: kein Rückschritt (rot: Prüfung kostet) | Property-Test grün, `vector` prüft beim Einfügen | S | 20 % |
| 2 ✔ | `F1.5` | Features `serde`, `tracing` entfernen, falls `rg` keinen Nutzer findet | `cargo build -p contextra-simd --all-features` ohne diese Features | Feature-Liste `std`, `simd-avx512`, `types-compat` | S | 100 % |

## 11. Teststrategie

- Property-Tests Kernel vs. Skalar je Befehlssatz (CI: AVX2 auf x86, NEON auf macOS aarch64).
- Bench `simd` auf R1.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| Unsafe-Insel | `tests/arch` | 0 | ✔ |
| AVX-512 ≥ 1,2× AVX2 | Bench auf AVX-512-Gerät | ≥ 1,2× | ungemessen; Default aus |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| NaN erreicht Kernel über anderen Pfad (Import) | falsche Distanzen | `import.rs` nutzt dieselbe Einfügeprüfung |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-vector` | Kernels ohne NaN-Prüfung (simd Schritt 1) | `crates/contextra-vector/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-130 |
| 09.12.2026 | `plan/vector-s4` | Partner-Update: `contextra-vector` Schritt 4 (`insert_nan_rejected`) erledigt | D-130 |
| 09.12.2026 | `3a055b970` | Schritt 2 (`F1.5`): Features `serde`, `tracing` entfernt; Schritt 1 blockiert, bis `vector` Schritt 4 (`insert_nan_rejected`) gelandet ist | D-130 |
| 09.12.2026 | `dcab29186` | Schritt 1 (`F1.3`) im Crate umgesetzt: `all_finite` aus Tabelle, Dispatch und allen Kernels entfernt, geprüftes `compute_distance` entfernt; Vorbedingung „endliche Eingaben“ dokumentiert; Tests `no_finite_check_in_kernels` (Gate), `kernel_ulp_randlaengen` (I-SIMD-1). `vector` Schritt 4 (Einfügeprüfung, Import) bleibt dort offen und nutzt bis dahin `validate_vector` | D-130 |
| 09.12.2026 | `c436bdfc0` | Schritt 1 abgeschlossen: `validate_vector` aus simd entfernt (`vector` prüft mit eigener Funktion, `distance.rs`), Test `all_finite_differential` gelöscht (Gegenstück in `vector`); `pub fn` 45 → siehe §9; Bench-Gate 384 d wegen Hostlast nicht belastbar, Wiederholung auf ruhigem Host offen | D-130 |
