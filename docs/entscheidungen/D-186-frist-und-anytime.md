# D-186 — Frist und Anytime-Antwort an Lese-APIs

**Status:** Angenommen, Umsetzung `B-45` · **SPEC:** §8.2

## Kontext
`search_text` und `recall` kennen keine Frist. Die Suche läuft in `spawn_blocking` mit `rayon::join` (`crates/contextra-engine/src/collection/mod.rs`), danach folgt die Hydration (**Statisch geprüft**). Ein laufender Blocking-Task lässt sich **nicht** von außen abbrechen: Ein `tokio::time::timeout` gäbe nur den Aufrufer frei, die Rechenarbeit liefe weiter und belegte Kerne. Genau so arbeitet heute das Zeitlimit des MCP-Servers.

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

## Konsequenzen
- Mit Frist hängt das Ergebnis von der Maschine ab. Determinismus gilt nur bei `deadline_hit = false` oder mit `ManualClock`.
- Weiche Frist: Auf einem normalen Linux-Scheduler gibt es keine harte Garantie.

## Abnahme
- Mit `ManualClock`: Ablauf in jeder Phase liefert ein gültiges Teilergebnis.
- Überschreitung p99 ≤ 5 ms unter parallelem Ingest und Compaction auf R1 (**Soll**).
- Nach Ablauf ist der Blocking-Task binnen 10 ms beendet.
