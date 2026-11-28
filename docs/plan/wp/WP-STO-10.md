---
title: "WP-STO-10 Stufe 1 – Wartezeiten entfernen, Lock-Struktur unverändert (FND-STO-13, INV-W1)"
kind: wp
status: offen
id: WP-STO-10
verified_at: null
spec_basis: d9ebd1192
source: Store-Spez. Teil 2
---

# WP-STO-10 — Stufe 1 – Wartezeiten entfernen, Lock-Struktur unverändert (FND-STO-13, INV-W1)

**Ziel:** Ein Einzel-Writer-Commit kostet Write + fsync + Mikrosekunden, ohne Umbau der Sperren. Kein Format-, kein Durability-Vertrag ändert sich.

1. **Zähler `in_flight_commits`** (`AtomicUsize` in `LsmStorage`). Ein RAII-Guard erhöht ihn beim Eintritt in `commit_internal` (**vor** `commit_mutex.lock()`), senkt ihn beim Verlassen (jeder Pfad, auch Fehler) und weckt dabei `commit_join_notify`.
2. **Leader wartet nur bei Gegenüber und nur bis alle zugestiegen sind.** Ersetzt den unbedingten `select!`:

```rust
// leader_commit_path, nachdem commit_lock gelöst wurde (nicht kompiliert)
let deadline = clock_deadline(storage.config.group_commit_window_micros); // obere Schranke
loop {
    let notified = storage.commit_join_notify.notified();
    tokio::pin!(notified);
    notified.as_mut().enable();                      // Lost-Wakeup vermeiden: erst registrieren, dann prüfen
    let joined = pending_len_now() + 1;               // Leader zählt mit
    let target = storage.in_flight_commits.load(Ordering::Acquire);
    if target <= 1 || joined >= target { break; }     // lone writer oder alle da: sofort weiter
    tokio::select! { _ = &mut notified => {}, _ = notify_full.notified() => break,
                     _ = sleep_until(deadline) => break }
}
```

Follower rufen nach dem Einreihen `commit_join_notify.notify_waiters()`. Der Timer ist nur noch **obere Schranke**; im Normalfall endet das Warten, sobald alle gleichzeitig laufenden Commits zugestiegen sind. Zusätzlich erhält `LsmConfig` die Dokumentation: effektive Mindestauflösung 1 ms. 3. **Flusher-Fenster im LSM-Pfad auf 0.** `LsmStorage` baut das WAL mit `WalFlusherConfig { batch_window_micros: 0, .. }`, abschaltbar über neues Feld `LsmConfig.wal_flusher_window_micros: Option<u64>` (Default `Some(0)`). Begründung: Der Flusher drainiert bereits per `try_recv`; ein weiteres Warten auf einen leeren Kanal kostet nur Latenz. `WalFlusherConfig::default()` (100 µs) bleibt für Direktnutzer des `Wal` unverändert, damit bestehende Flusher-Tests gültig bleiben. 4. **`window == 0` behält seine Bedeutung** („Gruppenbildung aus, `single_commit_path`“), ist aber nicht mehr der schnellste Pfad für Einzel-Writer; Default bleibt 500 und wirkt nur noch als obere Schranke aus Punkt 2. Doku-Text in `config.rs` wird korrigiert.

**Tests:** (a) deterministisch mit `ManualClock`/`start_paused`: Einzel-Writer-Commit löst **keinen** Timer aus (Zähler am `Clock`-Port); (b) 8 gleichzeitige Commits bilden ≥ 2 Batches pro Runde und warten nie länger als `window`; (c) Cancel eines Followers im Fenster (bestehende Tests `wal_backpressure`, Leader-Cancel-Regression bleiben grün); (d) Crash-Matrix WP-STO-08 unverändert grün.

**Akzeptanz (auf validiertem Medium, Median):** Einzel-Writer-Commit-Latenz ≤ `fsync`-Median + 300 µs; `lsm_concurrency` zeigt TPS@8 ≥ 4 × TPS@1. Verfehlt ein Ziel die Messung, geht das Ergebnis zurück in WP-STO-09, nicht in neue Hypothesen.
