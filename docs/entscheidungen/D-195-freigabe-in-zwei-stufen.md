# D-195 — Freigabe in zwei Stufen: 1.0 Kern, 1.1 Robotik-Profil

**Status:** Angenommen, 2026-12-15 · **SPEC:** §2, §8

## Kontext
Der Umfang von 1.0 war zu groß: Frist-Suche, Warteschlange, Herkunft, C-ABI und Profile sollten fertig sein, bevor der Kern einmal auf R1 gemessen ist. Verfehlt der Kern Kaltstart oder RSS, ändern sich genau die Schnittstellen, auf denen diese Teile aufbauen.

## Optionen
- **A: Alles in 1.0.** Verworfen: späte Nutzer, Umbau auf ungemessenem Grund.
- **B: Robotik streichen.** Verworfen: Der Einsatz bleibt gewollt.
- **C: Zwei Stufen auf demselben Kern.** Gewählt.

## Entscheidung
1. **1.0 (Kern, B2B & Edge-Ready Storage):** Messung auf R1 (`r1-measure`), Stromausfall-Gate, Publikation, Kaltstart, deterministisches Hashing, `pread` ohne `mmap`-Default (`D-196`), Schlüsselquelle (`D-191`), Einsatzprofile `Standard`/`Edge`/`Regulated` samt `prepare_shutdown` (ohne Warteschlange), Löschung und deren Nachweis, deutsche Recall-Fixture, schlanke Edge-Features (`ingest-office` in `contextra-ingest` für PDF/DOCX/RTF/LaTeX/E-Mail und `domain-vocabs` in `contextra-text` für Fachwortschätze, im CLI an, für Robotik-Builds abwählbar).
2. **1.1 (Robotik-Profil & C-ABI):** Frist (`D-186`) inkl. getrennter L1-/L2-Permits, Beobachtungs-Warteschlange (`D-187`) inkl. `BudgetLedger`-Reservierung und `prepare_shutdown`-Leerung (`D-199`), Herkunft und Zeit (`D-188`, `D-189`), zuletzt die C-ABI (`D-190`).
3. **Was 1.1 sonst brechen würde, kommt in 1.0:** Das Metadaten-Präfix `_ctx.` ist ab 1.0 gesperrt, und die öffentlichen Antworttypen sind `#[non_exhaustive]`.
4. **Mess-Regel:** Alle R1-Baseline-Werte (`r1-measure`) werden **vor Beginn der 1.1-Implementierung** real gemessen und protokolliert, vor jedem Umbau am Kaltstart.
5. **Plattform-Tiers (ändert `D-179`):** Tier 1 (Pflicht-Gate für 1.0 und 1.1) sind Linux `x86_64` und Linux `aarch64`. Tier 2 (Best-Effort in 1.0/1.1, Pflicht-Gate erst bei erstem Windows-Piloten oder 1.2) sind Windows `x86_64` und macOS `aarch64`.
6. **Lizenz-Ergänzung (`D-172`):** Vor 1.0 wird die Dual-Lizenz (AGPLv3 + kommerzielle OEM-Lizenz) um eine gebührenfreie, zeitlich/kommerziell begrenzte Startup- & Pilot-Evaluierungslizenz ergänzt (Umsetzung weiter nur auf ausdrückliche Anweisung des Besitzers, `B-30`).
7. Verlangt ein Pilotkunde die C-ABI früher, wird nur sie vorgezogen, mit dem dann vorhandenen Funktionsumfang.

## Konsequenzen
Im Backlog heißt P2 Pflicht für 1.0 und P3 Pflicht für 1.1. Bis 1.1 nennen Produkttexte den Robotik-Einsatz nicht als freigegeben. `B-33` (Windows-CI scharf schalten) rückt auf Tier 2 (`P4`).

## Abnahme
1.0: SPEC §7 und §8.8 Gate A, kein Eintrag mit P0 bis P2. 1.1: SPEC §8.8 Gate B, kein Eintrag mit P3.
