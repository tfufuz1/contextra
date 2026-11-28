---
title: "WP-VEC-05 Concurrency (FND-VEC-05)"
kind: wp
status: offen
id: WP-VEC-05
verified_at: null
spec_basis: d9ebd1192
source: Vector-Spez.
---

# WP-VEC-05 — Concurrency (FND-VEC-05)

**5.1 Lock-Rangordnung kodieren.** Verbindliche Ordnung (Soll, Ist ist per Audit zu bestätigen und ggf. zu korrigieren):

`L0 rebuild_mutex → L1 save_mutex → L2 write_mutex → L3 nodes → L4 doc_to_node → L5 deleted_nodes → L6 erased_docs → L7 quantizer/sq8_bias/mmap_index → L8 seq_log → L9 clock/metrics_sink`

`entry_point`/Zähler sind Atomics und stehen außerhalb der Ordnung (dokumentierte Orderings: `Acquire/Release`, `SeqCst` nur wo begründet; die aktuellen `SeqCst`-Loads wie `last_tx_id` sind einzeln zu begründen oder zu lockern).

Umsetzung: Wrapper `Ordered<const LEVEL: u8, T>` für `Mutex`/`RwLock`. In `debug_assertions` pflegt ein Thread-Local den höchsten gehaltenen Level und `debug_assert!`et monoton steigende Level. In Release null Overhead. Verstöße sind damit in allen Tests sofort sichtbar.

**5.2 Save außerhalb des Schreib-Mutex.** `save()` nimmt kurz `write_mutex`, erzeugt einen konsistenten **Snapshot** (`Arc<CoreSnapshot>`, wie ihn Rebuild bereits per Swap nutzt, plus `last_tx_id`), gibt den Lock frei und schreibt dann via `AtomicFileWriter`. Parallele `save`-Aufrufe serialisiert ein eigener `save_mutex`. Nach Erfolg wird `last_saved_tx` gesetzt.

**5.3 Reader ohne lange Locks (entschieden: RCU, DEC-015).** Search klont den aktuellen `Arc<Core>` unter kurzem Lock (`RwLock<Arc<Core>>`, Muster DEC-025, ohne neue Abhängigkeit) und traversiert ohne `nodes`-Read-Guard. Der Benchmark `contention_bench` ist **Abnahme, nicht Entscheidung:** p50/p99-Suchlatenz bei 1/4/8 Writer-Threads vor/nach Änderung, Ziel p99 ≤ 1,5× Einzel-Writer-Wert; Spitzen-RAM während Rebuild ≤ 2× Dauerzustand (`ram_reduction`). Verfehlt die Speichergrenze, wird der Rebuild inkrementell gestaltet, nicht die Strategie gewechselt.

**5.4 Kein Guard über `.await`.** Die Kernlogik ist synchron (`insert_sync`, `search_sync`, `delete_sync`). Die `async`-Methoden sind dünne Wrapper ohne eigene Locks. Die `allow(await_holding_lock)` in `hnsw/tests.rs` und `persistence/tests.rs` werden entfernt, die betroffenen Tests angepasst.

**5.5 Loom/Shuttle-Modelle** (klein, begrenzte Knotenzahl): `insert ∥ search`, `rebuild-swap ∥ search`, `save ∥ insert`, `delete ∥ search`. Invarianten: Suche liefert nie einen gelöschten/erased Treffer nach Rückkehr von `delete`, nie einen Index außerhalb `nodes.len()`, und `save` schreibt einen Zustand, der einem Präfix der Transaktionsfolge entspricht.
