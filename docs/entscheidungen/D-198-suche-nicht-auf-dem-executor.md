# D-198 — Suche rechnet nicht auf dem Tokio-Executor

**Status:** Angenommen, 2026-12-15 (`B-704` erledigt), erweitert 2026-12-16 (`D-204`) und 2026-12-18 (`D-208`, `B-50b`, `B-714`) · **SPEC:** §6.1, §8.1, §10.2 (Gate A-6)

## Kontext
`CollectionHandle::search` baut den `QueryScope` vor `spawn_blocking`. Das prüft jeden Slot der Collection einzeln (`VisTable::visible_bitmap`), wertet den Filter aus und wartet dabei auf die Lesesperre der Sicht. Im Test hielt ein Schreiber diese Sperre 500 ms. Ein 10-ms-Timer auf demselben Executor lief in dieser Zeit einmal statt rund 50-mal (**Verifiziert**, 2026-12-15).

`get` und `explain` bauen denselben vollen Scope, um die wenigen Slots **eines** Dokuments zu prüfen (**Statisch geprüft**).

## Optionen
- **A: `block_in_place`.** Verworfen: bricht auf einem Executor mit einem Thread ab.
- **B: Alles in den vorhandenen Blocking-Task, Einzelzugriffe als Punktprüfung.** Gewählt.

## Entscheidung
1. `search` nimmt Pin und Sicht und baut den Scope auf dem dedizierten **`ComputePool`** (`ComputePool::run(class, f)` via `tokio::sync::oneshot`, 1-Core-`rayon::join`-Bypass, kein `rayon` auf Tokio-Workern, kein `block_on` auf Compute-Threads, `B-50b`). Auf dem Executor bleiben Eingabeprüfung, Mandantenprüfung und das Warten auf einen Permit.
2. **Begrenzung:** höchstens so viele Suchen gleichzeitig, wie `EngineConfig` vorgibt (getrennte `L1_PERMITS`/`L2_PERMITS`; `Micro`: 1, `Edge`/`Regulated`: ≤ 2, `D-204`, `D-208`). Das Permit gehört dem Compute-Task und wird erst bei dessen Ende frei, auch wenn der Aufrufer schon aufgegeben hat.
3. Der Pin entsteht erst **nach** dem Permit. Eine wartende Suche hält so weder alte Stände fest noch läuft ihr Pin ab. Gegen Cutover-Races zwischen Pin und Sicht sichert `acquire_consistent_snapshot()` über `ViewSlot { current, previous }` (`MAX_CUTOVER_RETRIES = 64` → `Err(Conflict)`, `INV-CUTOVER-1`, `B-714`) gemeinsam für `build_scope()`, `explain()` und `get()`.
4. `get` und `explain` prüfen nur die Slots des Dokuments, mit denselben Regeln wie der volle Scope: sichtbar, Rechte, Taint, Löschsperre. `QueryScope` bleibt der einzige Lese-Eingang (`I-ENG-2`). Beide brauchen keinen Permit.
5. Die öffentlichen Signaturen bleiben gleich.

## Konsequenzen
- Die Lesesperre wird nicht kürzer gehalten, nur der Executor ist frei.
- Die lineare Prüfung aller Slots bleibt. Ob sie stört, zeigt die Messung auf R1 (`B-34`).
- Die Frist aus `D-186` setzt auf diesem Umbau auf; in 1.1 erweitert `D-186` den `SearchLimiter` um getrennte L1-/L2-Permits.

## Abnahme
Die Testliste steht im Backlog der Engine. Pflicht: Der Executor läuft weiter, während ein Schreiber die Sicht sperrt, und die Punktprüfung liefert für jeden Slot dasselbe wie der volle Scope.
