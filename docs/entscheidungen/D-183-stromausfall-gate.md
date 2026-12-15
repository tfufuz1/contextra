# D-183 — Stromausfall-Gate mit Verlustprüfung

**Status:** Angenommen, Umsetzung `B-42` · **SPEC:** §4 R-11, §8.8

## Kontext
Am HEAD prüft `crates/contextra-store/tests/core/crash_prefix_enumeration.rs` fünf WAL-Varianten über `submit_commit`. Der CI-Lauf nimmt Stichproben und ist grün (**Verifiziert**), die Vollmatrix ist `#[ignore]` (**Ungeprüft**).

**Lücke im Orakel (Statisch geprüft):** `check_p6_oracle` prüft Vollständigkeit und lückenlose Folge der *vorhandenen* Commits. Ob ein bestätigter Commit **fehlt**, prüft es nur beim ungekürzten WAL. Eine Recovery, die nach jedem Schnitt alles verwirft, bestünde den Test. Auch ein Öffnungsfehler nach einem reinen Abschneiden gilt als bestanden.

## Entscheidung
1. Das Orakel kennt zu jedem Commit das Frame-Ende. Nach einem Schnitt bei `off` müssen **genau** die Commits mit Frame-Ende ≤ `off` sichtbar sein.
2. Ein reines Abschneiden mit `WalTailPolicy::Quarantine` muss den Store öffnen. Mit `Fail` ist nur der dokumentierte Fehler zulässig.
3. Ein gekipptes Byte darf nie still Commits vor der Schadstelle verlieren. Entweder sind sie sichtbar, oder das Öffnen meldet Korruption.
4. CI fährt die Stichprobe, die Release-Pipeline die Vollmatrix. Ohne grüne Vollmatrix gibt es kein Release.
5. Rot-Probe (R-12): eine Recovery, die den letzten vollständigen Frame verwirft, muss das Gate brechen.

## Grenzen
Abschneiden und Bitkipper bilden keine umgeordneten Sektor-Schreibvorgänge und kein Gerät ab, das `fsync` falsch bestätigt. Das deckt nur ein Test mit echter Stromtrennung auf Zielhardware ab (**Ungeprüft**).

## Abnahme
Vollmatrix grün, Rot-Probe belegt, Laufzeit der CI-Stichprobe höchstens verdoppelt (heute rund 38 s).
