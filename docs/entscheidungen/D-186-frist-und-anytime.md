# D-186 — Frist und Anytime-Antwort an Lese-APIs

**Status:** Angenommen, Umsetzung `B-45` · **SPEC:** §8.2

## Kontext
`search_text` und `recall` kennen keine Frist. Die Suche läuft in `spawn_blocking` mit `rayon::join` (`crates/contextra-engine/src/collection/mod.rs`), danach folgt die Hydration (**Statisch geprüft**). Ein laufender Blocking-Task lässt sich **nicht** von außen abbrechen: Ein `tokio::time::timeout` gäbe nur den Aufrufer frei, die Rechenarbeit liefe weiter und belegte Kerne. Genau so arbeitet heute das Zeitlimit des MCP-Servers.

`CollectionHandle::search` ruft `build_scope` **vor** `spawn_blocking` auf. Sichtbarkeit, Rechte, Löschsperre und Metadatenfilter laufen damit auf dem Tokio-Executor. Eine Begrenzung gleichzeitiger Suchen fehlt, bei Überlast stauen sich die Threads (**Statisch geprüft**).

## Optionen
- **A: `tokio::time::timeout` um die Suche.** Verworfen: kein Teilergebnis, Arbeit läuft weiter, nicht mit `ManualClock` testbar.
- **B: Nur kooperative Prüfung.** Verworfen als alleiniges Mittel: Bei vollem Blocking-Pool beginnt die Suche erst nach der Frist.
- **C: Kooperatives Budget plus äußere Schranke.** Gewählt.

## Entscheidung
1. Neuer Typ `SearchBudget` in Ring 0: absoluter Zeitpunkt auf `Clock::monotonic_nanos` plus Abbruchflag. Die Wanduhr wird nie benutzt.
2. Geprüft wird vor jeder Phase und in den Signalschleifen nach einer festen Zahl Kandidaten (Startwert 256), dazu zwischen einzelnen Hydrationen.
3. Ein Anteil der Frist (Startwert 20 %) ist für Fusion und Hydration reserviert. Treffer ohne geladenen Text werden weggelassen, nicht leer geliefert. ACL- und Sichtbarkeitsprüfung entfallen **nie** aus Zeitgründen.
4. Die Fassade gibt spätestens mit Fristablauf plus Toleranz (Startwert 2 ms) zurück. Dafür dient ein Timer-Port, im Produkt auf Tokio, im Test auf `ManualClock`. Danach setzt sie das Abbruchflag.
5. Antworten tragen `deadline_hit` und `degraded_signals` (Text, Vektor, Embedder, Hydration). `degraded` bleibt als Zusammenfassung erhalten. Ein leeres Ergebnis mit `deadline_hit = true` heißt **unbekannt**, nicht „nichts vorhanden“.
6. Neue Methoden `search_within` und `recall_within`. Die bisherigen Methoden bleiben ohne Frist. Die C-ABI bietet nur Aufrufe mit Frist.
7. Der Embedding-Aufruf zählt in die Frist. Für schnelle Abfragen (Klasse L1) wird er übersprungen, es gilt reine Textsuche.

8. `build_scope` läuft im Blocking-Task. Das ist ein Fehler am vorhandenen Kern und kommt unabhängig von der Frist schon mit 1.0 (`B-704`).
9. Das Budget gilt ab Aufruf und wird auch in der Vorphase geprüft, je Schritt und je Knoten des Filterausdrucks. Läuft es dort ab, ist das Ergebnis leer mit `deadline_hit = true`. Mit halb gebautem Filter wird **nie** gesucht.
10. Eine Semaphore begrenzt laufende Suchen (Startwert: Zahl der Kerne). Sie gehört dem Blocking-Task und wird erst bei dessen echtem Ende frei, nicht bei der Rückkehr der Fassade. Das Warten darauf zählt in die Frist.
11. Ring 0 bleibt ohne Uhr und ohne `tokio`: `text` und `vector` bekommen nur `should_stop`. Die Prüfung darf bei p95 höchstens 1 % kosten, sonst wird der Abstand vergrößert.

## Konsequenzen
- Mit Frist hängt das Ergebnis von der Maschine ab. Determinismus gilt nur bei `deadline_hit = false` oder mit `ManualClock`.
- Weiche Frist: Auf einem normalen Linux-Scheduler gibt es keine harte Garantie.

## Abnahme
- Mit `ManualClock`: Ablauf in jeder Phase liefert ein gültiges Teilergebnis.
- Überschreitung p99 ≤ 5 ms unter parallelem Ingest und Compaction auf R1 (**Soll**).
- Nach Ablauf ist der Blocking-Task binnen 10 ms beendet.
- Überlast mit zehnmal so vielen Suchen wie Kernen: Die Zahl laufender Suchen bleibt unter der Grenze, nach Lastende ist binnen 10 ms keine mehr aktiv.
