# D-199 — Lebenszyklus, geordnetes Herunterfahren und Fassaden-Schnitt

**Status:** Angenommen, 2026-12-15, revidiert 2026-12-17 (`D-207`), Umsetzung `B-46` · **Ergänzt:** `D-187`, `D-192` · **SPEC:** §5.5, §8.2, §9.3

## Kontext
`prepare_shutdown` ist in `SPEC §5.5` / `Gate B-3`, `D-190` (`ctx_prepare_shutdown`) und `B-46` gefordert, aber die Zustandsmaschine beim Herunterfahren, das Verhalten laufender Compaction- und HNSW-Läufe, der Abschluss offener Tickets bei `close()` sowie der Rückgabetyp sind nicht festgelegt.

Zugleich begrenzt `crates/contextra/tests/api_surface.rs` die Zahl öffentlicher Methoden auf `Contextra` in `crates/contextra/src/lib.rs` auf höchstens 20 (`I-FAS-2`; am HEAD sind 16 Methoden + 2 freie Funktionen belegt, `SPEC §9.3`). Ein flaches Hinzufügen von `search_within`, `recall_within`, `try_observe`, `observe_durable`, `flush_observations`, `erase_source`, `set_retention_pin`, `prepare_shutdown`, `change_passphrase` und `compact_now` würde dieses Gate überschreiten.

## Optionen
- **A: Methode-Limit auf `Contextra` anheben.** Verworfen: bläht die Hauptfassade und erschwert die C-ABI-Abbildung.
- **B: Monotone Zustandsmaschine mit `ShutdownReport` und Bündelung der Beobachtungs-API in `ObservationHandle<'_>`.** Gewählt.

## Entscheidung
1. **Monotone Lebenszyklus-Zustandsmaschine (`LifecycleState`):**
   - `AtomicU8` mit genau drei Zuständen: `Running (0) -> Draining (1) -> Closed (2)`.
   - Eine Rückkehr zu `Running` ist ausgeschlossen.
2. **`Contextra::prepare_shutdown(&self, budget: Duration) -> Result<ShutdownReport, ContextraError>`:**
   - Schaltet `LifecycleState` atomar von `Running` auf `Draining`. In `Draining` ist der Aufruf idempotent; in `Closed` liefert er `Err(ContextraError::Closed)`.
   - Stoppt **zuerst** per kooperativem Abbruchflag Hintergrund-Compaction (`CompactionEngine` prüft am `yield_threshold`) und den HNSW-Hintergrundbau (`SPEC §5.5`, `D-201`); unfertige Dateien sind unveröffentlicht und werden beim nächsten Öffnen folgenlos entfernt (`D-207`).
   - Lehnt neue `try_observe`-Aufrufe sofort mit `Rejected(ObserveRejectReason::ShuttingDown)` ab.
   - Leert die Beobachtungs-Warteschlange in strikter Prioritätsfolge `P0 -> P1 -> P2 -> P3`, sichert die letzte Gruppe per `fdatasync` und schreibt bei ausreichendem Budget einen Checkpoint, bis die Queue leer ist oder `budget` (auf `Clock::monotonic_nanos`) abläuft.
   - Liefert `#[non_exhaustive] pub struct ShutdownReport { pub drained: u64, pub remaining_by_priority: [u64; 4], pub background_stopped: bool, pub deadline_hit: bool }`.
3. **`Contextra::close(self) -> Result<(), ContextraError>`:**
   - Steht `LifecycleState` noch auf `Running`, schaltet `close` auf `Draining` und stoppt Hintergrundarbeit.
   - Alle noch nicht dauerhaften Einträge in der Beobachtungs-Warteschlange werden mit `ObserveOutcome::Failed(ContextraError::Closed)` am Ticket abgeschlossen, sodass kein wartendes Ticket hängt.
   - Der Leerungs-Task wird vollständig beendet (`join`), **bevor** `Engine::close().await` aufgerufen wird (kein Race auf `LsmStorage` oder `DirLock`). Danach wechselt `LifecycleState` auf `Closed`.
4. **Fassaden-Aufteilung (`ObservationHandle<'_>` in `crates/contextra/src/observations.rs`):**
   - `Contextra` erhält eine einzige Methode `pub fn observations(&self) -> ObservationHandle<'_>`.
   - `ObservationHandle<'_>` bündelt `try_observe`, `observe_durable`, `flush`, `erase_source` und `set_retention_pin`.
   - Domänen-APIs werden über geborgte Sub-Handles (`observations()`, `relations()`/`graph()`, `maintenance()`, `compliance()`) gebündelt, sodass `Contextra` sicher `≤ 20` öffentliche Methoden (`I-FAS-2`) einhält. `wal_repair` wird wie `wal_inspect` als freie Funktion in `crates/contextra/src/wal.rs` exportiert (nur für Format 8).

5. **Anteil des Stores (`D-211` / `D-207`):** Der Store hat zwei eigene OS-Threads (`ctx-commit`, `ctx-maint`) statt Tokio-Tasks. Er stoppt `MaintActor`, leert die Commit-Queue, sichert die letzte Gruppe per `fdatasync` und schreibt `MANIFEST` v3 (bzw. im bedingten 9S-Fallback Checkpoint + `store.sb` als sauber geschlossen). Läuft das Budget ab, spielt das nächste Öffnen das Log nach. `close()` wartet auf beide Threads, bevor `.dirlock` (`INV-LOCK-2`) freigegeben wird.

## Konsequenzen
- `api_surface.rs` bleibt unter der 20-Methoden-Schranke ohne Aufweichung von `I-FAS-2`.
- Ein Roboterprozess kann vor dem Abschalten gezielt `prepare_shutdown` mit engem Zeitbudget rufen und erhält mit `ShutdownReport` einen eindeutigen Nachweis, welche Prioritäten dauerhaft geschrieben wurden.

## Abnahme
- Zustandsübergangs-Tests (`Running -> Draining -> Closed`, Idempotenz von `prepare_shutdown` in `Draining`, `Closed`-Fehler danach).
- `prepare_shutdown` mit gefüllter P0..P3-Warteschlange und laufender Compaction unter `ManualClock`: strikte Leerung nach Priorität, sauberer Abbruch bei Ablauf des Budgets.
- `close()` bei gefüllter Warteschlange hinterlässt kein hängendes Ticket und beendet den Drain-Task vor `Engine::close()`.
- `crates/contextra/tests/api_surface.rs` bleibt mit ≤ 20 Methoden auf `Contextra` grün.
