# D-198 — Suche rechnet nicht auf dem Tokio-Executor

**Status:** Angenommen, 2026-12-15, Umsetzung `B-704` · **SPEC:** §5, §8.2

## Kontext
`CollectionHandle::search` baut den `QueryScope` vor `spawn_blocking`. Das prüft jeden Slot der Collection einzeln (`VisTable::visible_bitmap`), wertet den Filter aus und wartet dabei auf die Lesesperre der Sicht. Im Test hielt ein Schreiber diese Sperre 500 ms. Ein 10-ms-Timer auf demselben Executor lief in dieser Zeit einmal statt rund 50-mal (**Verifiziert**, 2026-12-15).

`get` und `explain` bauen denselben vollen Scope, um die wenigen Slots **eines** Dokuments zu prüfen (**Statisch geprüft**).

## Optionen
- **A: `block_in_place`.** Verworfen: bricht auf einem Executor mit einem Thread ab.
- **B: Alles in den vorhandenen Blocking-Task, Einzelzugriffe als Punktprüfung.** Gewählt.

## Entscheidung
1. `search` nimmt Pin und Sicht und baut den Scope **im** Blocking-Task. Auf dem Executor bleiben Eingabeprüfung, Mandantenprüfung und das Warten auf einen Platz.
2. **Begrenzung:** höchstens so viele Suchen gleichzeitig, wie `EngineConfig` vorgibt (Vorgabe: Zahl der Kerne). Der Platz gehört dem Blocking-Task und wird erst bei dessen Ende frei, auch wenn der Aufrufer schon aufgegeben hat.
3. Der Pin entsteht erst **nach** dem Platz. Eine wartende Suche hält so weder alte Stände fest noch läuft ihr Pin ab. Sie sieht dafür einen neueren Stand, was erlaubt ist.
4. `get` und `explain` prüfen nur die Slots des Dokuments, mit denselben Regeln wie der volle Scope: sichtbar, Rechte, Taint, Löschsperre. `QueryScope` bleibt der einzige Lese-Eingang (`I-ENG-2`). Beide brauchen keinen Platz.
5. Die öffentlichen Signaturen bleiben gleich.

## Konsequenzen
- Die Lesesperre wird nicht kürzer gehalten, nur der Executor ist frei.
- Die lineare Prüfung aller Slots bleibt. Ob sie stört, zeigt die Messung auf R1 (`B-34`).
- Die Frist aus `D-186` setzt auf diesem Umbau auf; in 1.1 erweitert `D-186` den `SearchLimiter` um getrennte L1-/L2-Permits.

## Abnahme
Die Testliste steht im Backlog der Engine. Pflicht: Der Executor läuft weiter, während ein Schreiber die Sicht sperrt, und die Punktprüfung liefert für jeden Slot dasselbe wie der volle Scope.
