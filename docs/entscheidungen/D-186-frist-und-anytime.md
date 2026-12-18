# D-186 — Frist und Anytime-Antwort an Lese-APIs

**Status:** Angenommen, präzisiert 2026-12-18 (`D-204`, `D-208`) · Umsetzung `B-45`, `B-50b` · **SPEC:** §6.1, §8.1, §10.2 (Gate B-1)

## Kontext
`search_text` und `recall` kennen keine Frist. Die Suche läuft in `spawn_blocking` mit `rayon::join` (`crates/contextra-engine/src/collection/mod.rs`), danach folgt die Hydration (**Statisch geprüft**). Ein laufender Blocking-Task lässt sich **nicht** von außen abbrechen: Ein `tokio::time::timeout` gäbe nur den Aufrufer frei, die Rechenarbeit liefe weiter und belegte Kerne. Genau so arbeitet heute das Zeitlimit des MCP-Servers.

Die Vorphase der Suche läuft heute auf dem Tokio-Executor, und gleichzeitige Suchen sind nicht begrenzt. Das regelt `D-198`.

## Optionen
- **A: `tokio::time::timeout` um die Suche.** Verworfen: kein Teilergebnis, Arbeit läuft weiter, nicht mit `ManualClock` testbar.
- **B: Nur kooperative Prüfung.** Verworfen als alleiniges Mittel: Bei vollem Blocking-Pool beginnt die Suche erst nach der Frist.
- **C: Kooperatives Budget plus äußere Schranke.** Gewählt.

## Entscheidung
1. **Typen in `contextra-types` (Ring 0, ohne Uhr und ohne `tokio`):**
   - `SearchBudget { start_ns: u64, deadline_ns: u64, signal_deadline_ns: u64, cancel: Arc<AtomicBool> }`, wobei `deadline_ns` per `saturating_add` (`R-9`) aus `start_ns` und dem Gesamtbudget berechnet wird. `signal_deadline_ns` reserviert standardmäßig 20 % des Budgets für Fusion und Hydration (80 % für die Signalsuche).
   - Methoden auf `SearchBudget`: `new(start_ns, total_ns, reserve_pct)`, `expired(now_ns) -> bool`, `signal_expired(now_ns) -> bool`, `remaining_ns(now_ns) -> u64`, `cancel()`, `is_cancelled() -> bool`.
   - `#[non_exhaustive] pub enum DegradedSignal { AdmissionQueue, Scope, Text, Vector, Graph, Embedder, Hydration, IndexCatchingUp }`, gespeichert als `BTreeSet<DegradedSignal>` in `SearchResponse` und `RecallContext`, ergänzt um `underfilled: bool` (wahr, wenn `hits.len() < k` wegen Fristabbruch). Invariante: `degraded == (deadline_hit || !degraded_signals.is_empty())`.
2. **Timer-Port in `contextra-ports` (Ring 0, ohne `tokio`):**
   - `pub trait DeadlineTimer: Send + Sync + 'static { fn sleep_until_mono_ns(&self, deadline_ns: u64) -> BoxFuture<'_, ()>; }`.
   - `TokioDeadlineTimer` in `contextra` berechnet `delta_ns = deadline_ns.saturating_sub(clock.monotonic_nanos())` (vermeidet Epochen-Versatz zwischen `SystemClock` und `tokio::time::Instant`). `ManualTimer` in `contextra-testkit` weckt registrierte `Waker` bei `ManualClock::advance`.
3. Geprüft wird vor jeder Phase, in der Vorphase je Schritt und Filterknoten sowie in den Signalschleifen alle **`DEADLINE_CHECK_STRIDE = 64` [P]** Kandidaten (`SPEC Anhang A`), dazu zwischen einzelnen Hydrationen. Läuft die Frist in der Vorphase ab, ist das Ergebnis leer mit `deadline_hit = true`, `degraded = true` und `DegradedSignal::Scope`. Mit halb gebautem Filter wird **nie** gesucht.
4. Treffer ohne geladenen Text werden bei abgelaufener Hydration weggelassen (`DegradedSignal::Hydration`), nicht leer geliefert. ACL- und Sichtbarkeitsprüfung entfallen **nie** aus Zeitgründen.
5. **Äußere Schranke:** Die Fassade gibt spätestens mit `deadline + 2 ms` (Startwert) über `DeadlineTimer` zurück und setzt danach `budget.cancel()`. Kam der `ComputePool`-Task noch nicht bis zum Pin, ist `seq = CommitSeq(0)`, `hits = vec![]`, `deadline_hit = true`, `degraded = true`. Der `ComputePool`-Task behält sein `OwnedSemaphorePermit` bis zum echten Ende (`D-198`, `B-50b`).
6. **Ring-0-Signaturen:** `contextra-text::search::search`, `contextra-vector` (`VectorReader::search_into`, `FlatIndex::search_into`, `HnswIndex`, `FilteredIndex`) und `relations`/`graph` erhalten Varianten mit `should_stop: &dyn Fn() -> bool` (alle **`DEADLINE_CHECK_STRIDE = 64` [P]** Kandidaten geprüft) und liefern `(Vec<...>, bool /* truncated */)`. Die Prüfung darf bei p95 höchstens 1 % kosten, sonst wird der Abstand vergrößert.
7. **Fassaden- und L1-Steuerung:** Neue Methoden `search_within` und `recall_within` mit `SearchWithinOptions` / `RecallWithinOptions` (enthalten `skip_embedder: bool` für L1 ≤ 20 ms sowie `time_window: Option<TimeWindow>`). Die bisherigen Methoden bleiben ohne Frist. Die C-ABI bietet nur Aufrufe mit Frist.
8. Der Embedding-Aufruf zählt in die Frist; bei `skip_embedder = true` wird er übersprungen und es gilt reine Textsuche. Es werden keine neuen `ContextraError`-Varianten eingeführt (`R-6`).
9. Grundlage ist `D-198`: Der Scope entsteht auf dem dedizierten **`ComputePool`** (`ComputePool::run(class, f)` mit `tokio::sync::oneshot` und 1-Core-`rayon::join`-Bypass, `B-50b`), und die Zahl laufender Suchen ist begrenzt. In 1.1 trennt der `SearchLimiter` zusätzlich **L1-Permits** (schnelle Text-/SQ8-Suche ohne Embedder) von **L2-Permits** (volle Hybridsuche), damit langsame L2-Abfragen keine L1-Abfragen aushungern. Das Warten auf einen Semaphore-Platz zählt in die Frist; läuft sie dort ab, gilt `DegradedSignal::AdmissionQueue`.
10. Ein leeres Ergebnis mit `deadline_hit = true` heißt **unbekannt**, nicht „nichts vorhanden“. `degraded` bleibt als Zusammenfassung erhalten.

## Konsequenzen
- Mit Frist hängt das Ergebnis von der Maschine ab. Determinismus gilt nur bei `deadline_hit = false` oder mit `ManualClock`.
- Weiche Frist: Auf einem normalen Linux-Scheduler gibt es keine harte Garantie.

## Abnahme
- Mit `ManualClock`: Ablauf in jeder Phase liefert ein gültiges Teilergebnis.
- Überschreitung p99 ≤ 5 ms unter parallelem Ingest und Compaction auf R1 (**Soll**).
- Nach Ablauf ist der Blocking-Task binnen 10 ms beendet.
- Überlast mit zehnmal so vielen Suchen wie Kernen: Die Zahl laufender Suchen bleibt unter der Grenze, nach Lastende ist binnen 10 ms keine mehr aktiv.
