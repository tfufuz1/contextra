# Evidence: WP-14 Rest, Aufgaben A und B (Distanz-Validierung)

- **HEAD (Referenz):** `868a64362` (Auftrag). Der Klon zeigte beim Start exakt diesen HEAD.
- **Pakete:** `contextra-simd` (Kernel, Dispatch), `contextra-vector` (Delegation von `validate_vector`).
- **Messumgebung:** Intel Xeon 2,10 GHz, Flags avx512f/bw/vnni, avx2, fma. Geteilte VM, 2 vCPUs, 8 GB RAM (D-03).
  Absolutwerte sind **orientierend**. Verhältnisse innerhalb derselben Sitzung gelten als **belastbar**.
  Streuung: Ergebnisse der Läufe unten, Sitzungsschwankung bis ±8 % bei Absolutwerten.

## Rot vorher

Befehl: `cargo bench -p contextra-vector --locked --bench distance_bench -- "dim_1536/.*cosine"`

| ID | Zeit (Mittel) | Klasse |
| --- | --- | --- |
| `Distances/dim_1536/vector_public/cosine` | 1,36 µs | orientierend |
| `Distances/dim_1536/vector_trusted/cosine` (neu) | 155 ns | orientierend |
| `Distances/dim_1536/simd_auto/cosine` | 172 ns | orientierend |
| `Distances/dim_1536/simd_scalar/cosine` | 1,11 µs | orientierend |

Verhältnis `vector_public / simd_auto` = **7,9x** (Auftrag: 8,8x; gleiche Größenordnung, andere Sitzung).

## Verlauf der Umsetzung (Verhältnisse, gleiche Sitzung)

| Stufe | vector_public | vector_trusted | simd_auto | public / auto | trusted / auto |
| --- | --- | --- | --- | --- | --- |
| Rot (HEAD) | 1,36 µs | 155 ns | 172 ns | 7,9x | 0,90x |
| A1: sicherer Skalarcode (4 OR-Akkumulatoren) | 742 ns | 151 ns | 151 ns | 4,9x | 1,00x |
| A2: AVX-512-FMA-Kernel, 4 Akkumulatoren | 240 ns | 148 ns | 156 ns | 1,54x | 0,95x |
| A3: AVX-512-FMA-Kernel, 8 Akkumulatoren (Endstand) | 244 ns | 150 ns | 170 ns | 1,44x | 0,89x |
| A3 Wiederholung 1 | 240 ns | 148 ns | 153 ns | 1,57x | 0,97x |
| A3 Wiederholung 2 | 238 ns | 144 ns | 150 ns | 1,59x | 0,96x |

Klasse aller Verhältnisse: **belastbar**; Absolutwerte: **orientierend**.

## Abnahme A

| Kriterium | Ergebnis | Status |
| --- | --- | --- |
| `compute_distance` (untrusted) bei 1536 d höchstens 1,5x `simd_auto/cosine` | 1,44x bis 1,59x (Median etwa 1,55x) | **NICHT erfüllt (knapp)** |
| `compute_distance_trusted` höchstens 1,2x `simd_auto/cosine` | 0,89x bis 0,97x (Endstand; 1,00x nur im Zwischenstand A1) | erfüllt |
| alle simd- und vector-Tests grün | siehe „Ausgeführt“ (vector: 2 vorbestehend rote Binaries, nicht durch diese Änderung verursacht) | teilweise |
| `rg unsafe crates/contextra-vector/src` liefert 0 Treffer | 7 Treffer, alle in Kommentaren oder im Attribut `#![forbid(unsafe_code)]`; **kein** `unsafe`-Block und keine `unsafe fn` | Wortsuche nicht erfüllt, Inhalt erfüllt |

**Ursache der Restlücke (Hypothese, nicht per Port-Zähler gemessen):** Die Prüfung über 3072 Elemente kostet
rund 85 bis 90 ns. Das entspricht etwa 192 FMA-Operationen mit einem 512-Bit-FMA pro Takt bei 2,1 GHz.
Ein separater Prüfdurchlauf kann auf dieser CPU daher kaum unter etwa 45 % der Distanzkosten fallen, was das
Ziel von 1,5x knapp verfehlt.

**Vorschlag (nicht umgesetzt, optional laut Auftrag, braucht Messnachweis):** Die Prüfung in den Distanzkernel
integrieren. Die Summen über Quadrate und Produkte sind genau dann endlich, wenn alle Eingaben endlich sind:
- Ein NaN- oder Inf-Eingabewert macht die Summe NaN oder Inf, weil Inf nie durch endliche Terme zu einem endlichen Wert wird.
- Endliche Eingaben können trotzdem einen überlaufenden Summenwert ergeben. Dann ist ein exakter Nachlauf
  über `validate` nötig, damit kein Fehlalarm entsteht.
Die Äquivalenz ist begründet, aber für Cosine, Euclidean und Dot in allen Backends noch nicht implementiert.

## Änderungen (je Datei ein Satz)

- `crates/contextra-simd/src/kernels/scalar.rs`: verzweigungsfreies Bit-Prädikat `non_finite_bit` und `all_finite_scalar` mit vier OR-Akkumulatoren.
- `crates/contextra-simd/src/kernels/avx512.rs`: `all_finite_avx512` mit acht FMA-Akkumulatoren (`x * 0`), Masken-Rest ohne Speicherzugriff jenseits des Endes.
- `crates/contextra-simd/src/kernels/avx2.rs`: `all_finite_avx2` (AVX2+FMA), Rest über den Skalarpfad.
- `crates/contextra-simd/src/kernels/neon.rs`: `all_finite_neon` für aarch64, **nicht kompiliert** (keine aarch64-Standardbibliothek in der Sandbox).
- `crates/contextra-simd/src/dispatch.rs`: Feld `KernelTable::all_finite`, Zuweisung in allen Zielpfaden, `Dispatcher::all_finite`, freie Funktion `all_finite`.
- `crates/contextra-simd/src/lib.rs`: `validate_vector` nutzt `dispatch::all_finite`, Fehlertext unverändert, Doku angepasst.
- `crates/contextra-vector/src/distance.rs`: `validate_vector` delegiert an `contextra_simd::validate_vector` und erzeugt denselben Fehlertext direkt (ohne das Präfix aus `map_simd_err`).
- `crates/contextra-vector/tests/finite_validation_edge_cases.rs` (neu): Randfall-Matrix über alle Längen und Positionen, Fehlertext-Test, Ausrichtungsversätze 0..3.
- `crates/contextra-simd/tests/all_finite_differential.rs` (neu): Proptest gegen die alte Referenz, Dimensionen 1..=4097, unausgerichtete Slices, Pfade Scalar/AVX2/AVX-512, exhaustive Position-Matrix.
- `crates/contextra-vector/benches/distance_bench.rs`: neue Vergleichs-ID `vector_trusted/*`; bestehende IDs unverändert.

## Aufgabe B (Mess-Nachtrag): `simd_bench`, euclidean_f32 gegen euclidean_f32_bytes, Dimension 768

| Lauf | `euclidean_f32/own_simd` | `euclidean_f32_bytes/own_simd` | Verhältnis bytes / f32 |
| --- | --- | --- | --- |
| 1 | 56,7 ns | 59,7 ns | 1,05 |
| 2 | 61,1 ns | 63,1 ns | 1,03 |

Referenz: `euclidean_f32/scalar_autovec` 155 ns, `euclidean_f32/simsimd` 64 ns.
**Ergebnis:** Verhältnis innerhalb ±15 % der Parität. Nach den Regeln des Auftrags nur dokumentiert, kein Umbau.
**Befund:** Die Angabe „2,5 bis 3,5x Lücke“ aus der Spezifikation reproduziert sich nicht zwischen den beiden
f32-Pfaden. Die Größenordnung passt jedoch zu `scalar_autovec / own_simd` (155 / 57 ≈ 2,7x). Vermutung: Die
Spezifikation bezieht sich auf den Skalarvergleich. Vorschlag für ein Erratum (nicht ausgeführt): Vergleichspaar präzisieren.

## Ausgeführt

- `cargo test -p contextra-simd --locked`: alle Binaries grün (u. a. `all_finite_differential` mit 5 Tests, inkl. erzwungener Pfade Scalar, AVX2, AVX-512).
- `cargo test -p contextra-vector --locked --no-fail-fast`: 59 Test-Binaries grün, **2 Binaries rot**, beide auch auf unverändertem HEAD rot (siehe Befunde).
- `cargo clippy -p contextra-simd -p contextra-vector --all-targets -- -D warnings`: sauber.
- `cargo fmt --check` für alle geänderten Dateien: sauber. Die verbleibenden Hunks in `dispatch.rs` (Testmodul) und `avx512.rs:452` existieren auf HEAD und sind nicht von dieser Änderung.
- Release-Bench `distance_bench` (1536 d, Cosine): vier Läufe, Verhältnisse oben.
- Release-Bench `simd_bench` (768 d, Euclidean): zwei Läufe.

## Nicht ausgeführt (ehrlich getrennt)

- NEON-Kernel: nicht kompiliert, nicht ausgeführt. Muss auf aarch64 geprüft werden.
- Assembly-Inspektion per Symbol: `all_finite_scalar` wird inlined und hat im Bibliotheks-Assembly kein Symbol. Die Entscheidung für den expliziten Kernel stützt sich daher auf die Messung (SSE2-Codegen, 4,9x), nicht auf Disassembly.
- Miri: nicht ausgeführt.
- Loom: nicht betroffen (keine Synchronisation in dieser Änderung).

## Befunde (vorbestehend, nicht durch diese Änderung verursacht, nicht behoben)

- `contextra-vector/tests/mmap_malformed_data_test.rs::test_mmap_connection_len_overflow_returns_err`: rot auf HEAD, `Format(DocIdWidth)` beim `MmapIndex::open` (Header-Prüfung im Fixture). Liegt außerhalb dieses Auftrags.
- `contextra-vector/tests/mmap_neighbor_validation.rs::corrupt_neighbor_id_is_skipped`: rot auf HEAD, `Corrupt { section: Trailer, kind: Checksum }`. Liegt außerhalb dieses Auftrags.

Beide Tests wurden in einem Stash-Durchlauf auf dem unveränderten HEAD bestätigt.
