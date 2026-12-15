# D-195 — Freigabe in zwei Stufen: 1.0 Kern, 1.1 Robotik-Profil

**Status:** Angenommen, 2026-12-15 · **SPEC:** §2, §8

## Kontext
Der Umfang von 1.0 war zu groß: Frist-Suche, Warteschlange, Herkunft, C-ABI und Profile sollten fertig sein, bevor der Kern einmal auf R1 gemessen ist. Verfehlt der Kern Kaltstart oder RSS, ändern sich genau die Schnittstellen, auf denen diese Teile aufbauen.

## Optionen
- **A: Alles in 1.0.** Verworfen: späte Nutzer, Umbau auf ungemessenem Grund.
- **B: Robotik streichen.** Verworfen: Der Einsatz bleibt gewollt.
- **C: Zwei Stufen auf demselben Kern.** Gewählt.

## Entscheidung
1. **1.0 (Kern, B2B):** Messung auf R1, Stromausfall-Gate, Publikation, Kaltstart, deterministisches Hashing, Schlüsselquelle (`D-191`), Löschung und deren Nachweis, deutsche Recall-Fixture, Windows.
2. **1.1 (Robotik-Profil):** Frist (`D-186`), Herkunft und Zeit (`D-188`, `D-189`), Warteschlange (`D-187`), Profile (`D-192`), zuletzt die C-ABI (`D-190`).
3. **Was 1.1 sonst brechen würde, kommt in 1.0:** Das Metadaten-Präfix `_ctx.` ist ab 1.0 gesperrt, und die öffentlichen Antworttypen sind `#[non_exhaustive]`.
4. Die Messung auf R1 steht vor jedem Umbau am Kaltstart.
5. Windows bleibt Pflicht für 1.0 (`D-179`). Der Aufwand ist erst nach dem ersten scharfen CI-Lauf bekannt (`B-33`), vorher wird das nicht neu entschieden.
6. Verlangt ein Pilotkunde die C-ABI früher, wird nur sie vorgezogen, mit dem dann vorhandenen Funktionsumfang.

## Konsequenzen
Im Backlog heißt P2 Pflicht für 1.0 und P3 Pflicht für 1.1. Bis 1.1 nennen Produkttexte den Robotik-Einsatz nicht als freigegeben.

## Abnahme
1.0: SPEC §7, kein Eintrag mit P0 bis P2. 1.1: SPEC §8.8, kein Eintrag mit P3.
