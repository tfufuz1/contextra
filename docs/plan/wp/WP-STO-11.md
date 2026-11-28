---
title: "WP-STO-11 Stufe 2 – Commit-Pipeline, Sperre nicht über fsync (FND-STO-14, INV-W2…W6)"
kind: wp
status: offen
id: WP-STO-11
verified_at: null
spec_basis: d9ebd1192
source: Store-Spez. Teil 2
---

# WP-STO-11 — Stufe 2 – Commit-Pipeline, Sperre nicht über fsync (FND-STO-14, INV-W2…W6)

**Ziel:** Gruppenbildung entsteht natürlich aus der FIFO-Warteschlange des Flushers: Während `fsync` N läuft, sammeln sich die Commits für N+1. Leader/Follower-Maschinerie (`PendingCommitQueue`, `LeaderCancelGuard`) entfällt. **Risiko hoch, daher erst nach WP-STO-09, S10, S14 und grünem WP-STO-08.**

### 11.1 Protokoll

```
commit(tx)
  RESERVE   permit = flusher_tx.reserve().await          // Backpressure VOR dem Mutex
  PREPARE   (commit_mutex, Rang 200, nur RAM + Kanal-Send, nie fsync/Timer)
            drain_kv; SSI validate; Gate-Check;
            seq = next_seq_no…; batch = wal.prepare_batch(ops)   // HMAC-Kette in Seq-Reihenfolge
            ticket = apply_seq.issue(wal_generation)             // gleiche Reihenfolge
            ack_rx = permit.send(Append{ payload, last_hmac })   // FIFO-Reihenfolge = Kettenreihenfolge
  RELEASE   commit_mutex
  FINISH    (in detachtem Task, siehe 11.3) ack_rx.await                // Write + fsync, Flusher koalesziert
            apply_seq.wait_turn(ticket); state.read(); apply_mem_updates; advance_visibility;
            apply_seq.done(ticket)
  on Err    apply_seq.skip(ticket); ssi.forget_from(first_seq); cleanup_intent_locks(tx)
```

### 11.2 Rotation (INV-W4)

Heute schließt `commit_mutex` die Rotation aus, weil Append und Apply unter demselben Mutex liegen (`ops/compaction.rs` Phase 2 nimmt `commit_mutex`, dann `state.write()`). In der Pipeline liegt zwischen Prepare und Apply ein Fenster. **Pflicht:** Die Rotation nimmt `commit_mutex` (sperrt neue Prepares) und wartet dann `apply_seq.drained().await` (alle ausgegebenen Tickets sind `done` oder `skip`), **bevor** sie `state.write()` nimmt. Andernfalls landet ein im alten WAL bestätigter Eintrag in der neuen MemTable und geht beim Löschen des alten WAL-Segments nach dem Flush verloren. `apply_seq` hält dabei keine Sperre über `.await`; neuer Eintrag in `lock_order.rs`: Rang 250 „ApplySequencer (nur Warten)“. Deadlock-Prüfung: Applier brauchen `state.read()`, nicht `commit_mutex`.

### 11.3 Abbruch und Fehler (INV-W5, W6)

- **Abbruchsicher:** Der Teil ab `RESERVE`-Send läuft in einem `tokio::spawn`-Task; der Aufrufer wartet auf ein `oneshot`. Wird der Aufrufer abgebrochen oder läuft `tx_timeout` ab, **läuft der Task zu Ende** (Ergebnis „unbekannt“ wird als `CommitTimeout` gemeldet, wie heute beim Ack-Timeout). Pflicht, weil der Flusher heute Batches verwirft, deren **alle** Acks geschlossen sind (`acks.iter().all(|a| a.is_closed())`); in der Pipeline würde das eine Lücke in die HMAC-Kette reißen, auf der nachfolgende Batches aufbauen. Die Verwerfen-Regel entfällt für Pipeline-Batches.
- **Fail-Stop:** Der Flusher vergiftet das WAL beim ersten Schreib-/Sync-Fehler und weist **alle** nachfolgenden `Append` mit demselben Fehler ab (heute bereits so: `poison_state != 0` ⇒ Err an alle). Jeder betroffene Commit macht `skip(ticket)` und `forget_from(first_seq)`. Die Wiederherstellung (`truncate` auf Durable-Tail, `rollback_hmac`, `recover_from_poison`) führt **genau ein** „Recovery-Besitzer“ unter `commit_mutex` aus, nachdem `apply_seq.drained()` und alle Acks aufgelöst sind. `prepare_batch` schlägt bei vergiftetem WAL sofort fehl.
- **Schlüsselpunkte, die nicht geprüft wurden \[?\]:** Verhalten von `advance_visibility`/`publish_visibility` (Maximum über `TxId`, `fence.rs`) bei Ticket-Reihenfolge ≠ TxId-Reihenfolge; Snapshot-Semantik in `ops/read.rs`. Vor Umsetzung per Loom-Modell M3 (WP-STO-14) und Lesen von `read.rs` klären.

### 11.4 Umsetzungsschritte

1. `GroupCommitCore` entfällt; neu **`ApplySequencer`** als synchroner Kern ohne `tokio` (`issue`, `wait_turn`, `done`, `skip`, `drained`; Warten über `Notify`-Adapter außerhalb des Kerns). Er ist das Loom-Modell M3.
2. `Wal::enqueue_prepared(batch, permit)` (heute: `enqueue_append_batch_locked` unter `truncate_lock`). Die `truncate_lock`-Pflicht entfällt für Appends, bleibt für Truncate/Rotation (Rang 500 wird in der Rotation vor `apply_seq.drained()` **nicht** gehalten).
3. `single_commit_path` und `leader/follower` ersetzen; `group_commit_window_micros` wird zu einer reinen Obergrenze für ein **optionales** Linger im Flusher (Default aus).
4. Fault-Injection je Batch k ∈ {1,2,3} bei 3 gleichzeitig eingereihten Commits: Fehler bei k ⇒ alle ≥ k scheitern, alle < k bestätigt, Neustart liest genau die bestätigten.

**Akzeptanz:** Loom M2/M3/M9 gegen Produktionstypen grün (WP-STO-14); WP-STO-08-Crash-Matrix grün; neue Pipeline-Fault-Tests grün; auf validiertem Medium TPS@8 ≥ 4 × TPS@1 und kein `mutex_wait` > 10 % bei 8 Writern; `redb`-Faktor in `sequential_write` wird gemessen und **berichtet** (Ziel nach S10+S11+S12: ≤ 4×, nicht zugesagt, bis FND-STO-15 aufgelöst ist).
