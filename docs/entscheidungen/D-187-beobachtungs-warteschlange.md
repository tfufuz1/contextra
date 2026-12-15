# D-187 — Nicht blockierende Beobachtungs-Warteschlange

**Status:** Angenommen, Umsetzung `B-46` · **SPEC:** §8.3

## Kontext
Ein Schreibaufruf wartet heute auf Budget bis `write_deadline`, auf `fsync` und auf Sichtbarkeit. Die interne Writer-Queue fasst 1.024 Befehle (**Statisch geprüft**). Für einen Roboterprozess ist das zu lang.

Die v8 fordert, Ereignisse der Stufe P0 „nie zu verwerfen“. Mit endlichem Speicher ist das nicht erfüllbar.

## Entscheidung
1. `try_observe` ist synchron, macht keine I/O und wartet nicht. Ergebnis: `Accepted(ticket)` oder `Rejected(grund)`.
2. **`Accepted` heißt nur „im RAM angenommen“.** Dauerhaft ist die Beobachtung erst, wenn das Ticket `Durable(CommitSeq)` meldet oder `flush_observations(frist)` mit Erfolg endet. Doku, Rust- und C-Schnittstelle sagen das wörtlich.
3. Vier getrennte, feste Kapazitäten statt einer Verdrängungsliste: P0 Sicherheitsereignis, P1 Aufgabenergebnis, P2 Beobachtung, P3 Telemetrie. Niedrige Stufen können hohe so nie verdrängen, und einmal Angenommenes wird nicht nachträglich verworfen.
4. Ist auch P0 voll, bekommt der Aufrufer eine Ablehnung und **muss** reagieren. Es gibt keinen stillen Verlust. Jede Ablehnung zählt je Stufe und Grund über den vorhandenen Port `MetricsSink`.
5. Ein einzelner Task leert in Prioritätsfolge und bündelt: P2/P3 bis 16 Einträge oder 500 ms (Startwerte), P0 sofort.
6. Grenzen gelten für Anzahl **und** Bytes. Überlange Texte werden vor der Annahme abgelehnt.
7. Lehnt der Store ab (`ReadOnlyDegraded`, `Poisoned`), meldet das Ticket den Fehler. Bei `DurabilityOutcomeUnknown` wird nicht wiederholt.

8. Der Leerungs-Task ruft **nie** einen Embedder auf, sonst hielte ein langsames Netz auch P0 auf. `Observation` nimmt wahlweise einen fertigen Vektor. Ohne ihn ist sie sofort über Text auffindbar, der Vektor wird im Hintergrund nachgetragen (`B-36`).
9. Zusammen höchstens 8 MiB (Startwert: P0 1, P1 1, P2 4, P3 2), gezählt zum RAM-Ziel aus SPEC §7. Ein Eintrag zählt, bis sein Commit abgeschlossen ist.
10. P0 überholt. `CommitSeq` gibt deshalb die Reihenfolge der Speicherung an, nicht die des Eintreffens. Dafür gilt `mono_ns` (`D-188`). Über Neustarts hinweg gibt es keine Vertauschung, denn die Warteschlange überlebt keinen Prozess.

## Konsequenzen
Bei Stromausfall gehen angenommene, noch nicht dauerhafte Beobachtungen verloren. Wer das nicht duldet, nutzt `observe_durable` mit Frist. Habituation und Ratenbegrenzung kommen nach 1.0 (`D-180`).

## Abnahme
Loom-Modell ohne verlorenes Ticket. Dauerlast bei blockiertem `fsync`: Aufruf p99,9 ≤ 100 µs auf R1 (**Soll**), P0 bleibt annehmbar, solange seine Kapazität reicht. Antwortet der Embedder nie, wird P0 trotzdem dauerhaft. Volle Warteschlange: RSS steigt höchstens um die Obergrenze plus 10 %.
