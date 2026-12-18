# D-187 — Nicht blockierende Beobachtungs-Warteschlange

**Status:** Angenommen, revidiert 2026-12-16 (`D-204`), 2026-12-17 (`D-207`) und 2026-12-18 (`D-208`), Umsetzung `B-46`, `B-1070` · **SPEC:** §8.1, §8.2, §10.2 (Gate B-2)

## Kontext
Ein Schreibaufruf wartet heute auf Budget bis `write_deadline`, auf `fsync` und auf Sichtbarkeit. Die interne Writer-Queue fasst 1.024 Befehle (**Statisch geprüft**). Für einen Roboterprozess ist das zu lang.

Die v8 fordert, Ereignisse der Stufe P0 „nie zu verwerfen“. Mit endlichem Speicher ist das nicht erfüllbar.

## Entscheidung
1. **Typen in `contextra-types` / `contextra` (ohne neue `ContextraError`-Varianten, `R-6`):**
   - `ObservePriority`: `P0Safety = 0`, `P1TaskOutcome = 1`, `P2Observation = 2`, `P3Telemetry = 3`.
   - `ObserveAcceptance`: `Accepted(ObserveTicket)` | `Rejected(ObserveRejectReason)`.
   - `#[non_exhaustive] pub enum ObserveRejectReason { P0Overflow, QueueFull { priority: ObservePriority }, PayloadTooLarge { bytes: usize, limit: usize }, InvalidInput(Box<str>), StoreDegraded, StorePoisoned, ShuttingDown, Disabled }`.
   - `ObserveOutcome`: `Durable(CommitSeq)` | `Failed(ContextraError)`.
   - `ObserveTicket` über `oneshot::Receiver<ObserveOutcome>`: Verwerfen des Tickets durch den Aufrufer ist zulässig und darf den Drain-Task nie abbrechen; die Byte-Buchhaltung (`in_flight_bytes[prio]`) endet erst mit Commit-Abschluss, nicht beim Drop des Tickets.
2. **Synchrones, wait-freies `try_observe` (über `ObservationHandle<'_>`, `D-199`, `D-204`, `D-208`):**
   - Prüft `LifecycleState` (`D-199`), Store-Health (`AtomicU8`, lockfrei) sowie Payload- und Textgrenzen synchron ohne Lock und ohne Tokio-Betretung.
   - Der L0→L1-Übergang läuft über einen vorallokierten, lock- und allokationsfreien Ringpuffer (**`rtrb`-SPSC-Stripes + P0-Coalescing-Tabelle**, 0 Allokationen, kein blockierender Mutex) zwischen isolierten L0-`PREEMPT_RT`-Kernen und Housekeeping-Kernen (`ContextraBuilder::pin_housekeeping_cpus`). Kein blockierendes I/O oder `fsync` im `Drop` von Steuerebenen-Handles.
   - Der Leerungs-Task entnimmt Stapel bis zu 16 Einträgen (gruppiert nach `(TenantId, CollectionName)`, strikt `P0 -> P1 -> P2 -> P3`) bei beibehaltenen `in_flight_bytes`, führt `submit_commit` bzw. `Store::commit` aus, dekrementiert `in_flight_bytes` und bedient die Tickets.
   - Sofortiges Wecken bei `P0Safety`, `P1TaskOutcome` oder voller Stapelgröße (16) bei `P2`/`P3`; sonst 500-ms-Timer.
3. **`Accepted` heißt nur „im RAM angenommen“.** Dauerhaft ist die Beobachtung erst, wenn das Ticket `Durable(CommitSeq)` meldet oder `flush` mit Erfolg endet. Doku, Rust- und C-Schnittstelle sagen das wörtlich.
4. Vier getrennte, feste Kapazitäten nach Anzahl **und** Bytes statt einer Verdrängungsliste: zusammen höchstens 8 MiB (Startwert: **P0 = 50 % / 4 MiB** gemäß `P0_QUEUE_RATIO = 0.5`, P1 = 1,5 MiB, P2 = 1,5 MiB, P3 = 1 MiB), beim Öffnen am `LsmStorage::budget_ledger()` vorab reserviert und zum RAM-Ziel gezählt. Die P0-Hälfte koalesziert identische Störungsfluten je `(source_id, event_code)` deterministisch (`repeat_count`, `last_seen_ns`, `D-204`). Niedrige Stufen können hohe nie verdrängen, und einmal Angenommenes wird nicht nachträglich verworfen.
5. Ist auch P0 durch *distinkte* Ereignisse voll, blockiert `try_observe` niemals (`INV-ROB-2`), sondern liefert sofort `Rejected(ObserveRejectReason::P0Overflow)` (C-ABI: `CTX_ERR_P0_OVERFLOW`), inkrementiert `p0_dropped_total` und feuert einen lock-freien Diagnose-Alarm. Es gibt keinen stillen Verlust. Jede Ablehnung zählt je Stufe und Grund über `MetricsSink`.
6. **Eindeutige `DocKey`-Ableitung:** Optional `observation_id: Option<String>` für idempotente Wiederholung; sonst opakes `obs:{hex32(blake3(source_id ‖ clock_id ‖ mono_ns_le ‖ local_seq_le))}` — kollisionsfrei auch bei gleichem `mono_ns` (z. B. `ManualClock`) und ohne Klartext-Leck im Katalog (`B-500`).
7. Lehnt der Store ab (`ReadOnlyDegraded`, `Poisoned`), meldet das Ticket `ObserveOutcome::Failed(...)`. Bei `DurabilityOutcomeUnknown` wird nicht wiederholt.
8. Der Leerungs-Task ruft **nie** einen Embedder auf, sonst hielte ein langsames Netz auch P0 auf. `Observation` nimmt wahlweise einen fertigen Vektor. Ohne ihn ist sie sofort über Text auffindbar, der Vektor wird im Hintergrund nachgetragen (`B-36`).
9. P0 überholt. `CommitSeq` gibt deshalb die Reihenfolge der Speicherung an, nicht die des Eintreffens. Dafür gilt `mono_ns` (`D-188`). Über Neustarts hinweg gibt es keine Vertauschung, denn die Warteschlange überlebt keinen Prozess.
10. Geordnetes Leeren beim Herunterfahren über `prepare_shutdown` regelt `D-199`.
11. **Schreibspuren im Store (`D-207`):** Der Leerungs-Task gibt die Stufe als `Lane` an den Store weiter. Dort wird P0 sofort geschrieben, P1 bis P3 werden gesammelt; ein Achtel jeder Gruppe ist für niedrigere Spuren reserviert. Jeder Stapel trägt einen `IdempotencyKey`. Nach `DurabilityOutcomeUnknown` darf der Task nach kaltem Neuladen **mit demselben Schlüssel** wiederholen; Nr. 7 gilt für den alten Kern weiter.

## Konsequenzen
Bei Stromausfall gehen angenommene, noch nicht dauerhafte Beobachtungen verloren. Wer das nicht duldet, nutzt `observe_durable` mit Frist. Habituation und Ratenbegrenzung kommen nach 1.0 (`D-180`).

## Abnahme
Loom-Modell ohne verlorenes Ticket. Dauerlast bei blockiertem `fsync`: Aufruf **`p99,9 ≤ 50 µs` (R1/R2) / `≤ 100 µs` (R0)**, **0 Allokationen** (**Soll**), P0 bleibt annehmbar, solange seine Kapazität reicht. `PREEMPT_RT`-Jitter-Gate (`EXP-7`, `B-1070`): 1 h `cyclictest` + `rtla timerlat` unter `scale-100k`-Last mit Max-Jitter `≤ 150 µs` (R2) / `≤ 250 µs` (R0) und 0 `minflt`/`majflt` im RT-Thread. Antwortet der Embedder nie, wird P0 trotzdem dauerhaft. Volle Warteschlange: RSS steigt höchstens um die Obergrenze plus 10 %.
