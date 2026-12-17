# D-206 — Angleichung von SPEC und `contextra-types` (DocId, Fehlerklassen, Fusionsgewichte, StepFloor)

**Status:** Angenommen, 2026-12-17 · **Ergänzt:** `D-202` · **SPEC:** §3.1, §6.1, `R-6`

## Kontext
Die Prüfung von `contextra-types` (Befunde S1–S12) zeigte vier Stellen, an denen SPEC und Code auseinanderlaufen.

## Entscheidung
1. **E1 DocId:** Maßgeblich ist der Code (`u64`, 64 Bit). Die SPEC-Angabe 128 Bit gilt nicht; das Feature `docid-128` ist entfernt.
2. **E2 Fusionsgewichte (§6.1):** Keine Änderung der Werte ohne Recall-Messung. Bis dahin gilt der Code (`FusionWeights` wird beim Erzeugen und Deserialisieren geprüft).
3. **E3 Fehlerklassen (`R-6`):** Maßgeblich ist die Abbildung im Code: `ErasureError::Busy` → `Overloaded` (retrybar), `InsufficientSpace` → `ReadOnlyDegraded`. JSON-Fehler tragen nur Klasse und Position, nie Eingabewerte (PII).
4. **E4 StepFloor (`D-202`):** `StepFloor` soll am Zugriffszähler hängen, nicht am `TxId`-Abstand: ab `access_count >= 50` fällt der Faktor nie unter 0,5, sonst gilt `0.5^(elapsed / h_proc)`. Heute misst der Code den `TxId`-Abstand. Die Umstellung braucht einen Zugriffszähler im Aufruf von `decay_factor` und damit Engine-Verdrahtung; sie bleibt als `B-100`/`B-102` offen, bis das Pub-Budget (150) durch Entfernen ungenutzter API Platz hat.

## Abnahme
`crates/contextra-types/tests` (Erasure-Abbildung, JSON-Fehler); Rest siehe `crates/contextra-types/BACKLOG.md`.
