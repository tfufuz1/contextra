> **Status: überholt.** Ersetzt durch `docs/contextra-store_Ist-Soll-Spezifikation.md`. Nur zur Nachvollziehbarkeit lesen. Übersicht: `docs/README.md`.

# contextra-store: Implementierungsspezifikation Teil 2 – evidenzbasierte Korrekturen

> **Entscheidungsregister (Rev. 3).** Offene Fachfragen dieses Dokuments sind in [`ENTSCHEIDUNGEN.md`](ENTSCHEIDUNGEN.md) entschieden (Verweise `D-xx`). Wo dieses Dokument noch „offen“ sagt, ist nur die *Ausführung* gemeint.

*Principal-Review (Rust, Durability, Concurrency, RAG-Speicherkern) · Stand HEAD `c93788a02` (Messstand `ff2c2a41c`) · 28.11.2026 · ergänzt `docs/contextra-store Implementierungsspezifikation.md` (F1–F12, WP-S1…S8) und ersetzt sie nicht. Neue IDs: Befunde **B1–B9**, Pakete **WP-S9…S15**, Invarianten **INV-W/D/V**.*

> **Verifikationsgrenze.** Rein statische Analyse. In der Analyseumgebung gibt es keine nutzbare Rust-Toolchain (1 CPU, `static.rust-lang.org` gesperrt); es wurde nichts kompiliert, gemessen oder ausgeführt. **✔** = Code am HEAD gelesen, Fundstelle genannt. **\[B\]** = Messwert aus `BENCHMARK_EVIDENCE_ANALYSE_2026-11-28.md`. **\[?\]** = plausibel, nicht bewiesen, mit Prüfauftrag. Alle Codeskizzen sind **nicht kompiliert** und gegen die echten Signaturen abzugleichen. **Gelesen:** `lsm/ops/write.rs` (Put, Commit, Leader-/Follower-/Single-Pfad), `lsm/commit.rs`, `lsm/group_commit.rs`, `lsm/config.rs`, `lsm/fence.rs`, `lsm/ops/compaction.rs` (Rotation), `lsm/recovery.rs` (Öffnen, Auszug), `wal/flusher.rs`, `wal/hmac.rs` (`prepare_batch`), `wal/io.rs` (Append), Aufrufstellen in `contextra-mvcc` (`tx_buffer.rs`, `ssi.rs`), `benches/{redb_comparative,lsm_concurrency,wal}_bench.rs`, `tests/loom_*.rs`, `tests/erasure_kernel_e2e.rs`, `docs/SPEC.md` §5.2. **Nicht gelesen:** `memtable.rs`, `sstable/reader.rs`, `block_cache.rs`, `scanner/*`, `wal/replay.rs`, `erasure/{gate,ledger,journal}.rs` im Detail, `contextra-mvcc` jenseits der Aufrufstellen.

## 1. Ergebnis in Kürze

Der Befund „Schreibpfad 20–30× hinter `redb`“ ist im Code **strukturell erklärbar, aber nicht vollständig**. Zwei Konstruktionsfehler im Commit-Pfad sind belegt:

1. **Wartezeiten ohne Gegenüber (B1).** Ein einzelner Writer wartet pro Commit zweimal auf einen Timer (LSM-Gruppenfenster 500 µs, WAL-Flusher-Fenster 100 µs). `tokio::time::sleep` arbeitet laut Dokumentation mit Millisekunden-Granularität; jede dieser Wartezeiten kostet daher real ≥ 1 ms. Das passt zu ≈ 2,9 ms je Commit-Runde in `lsm_concurrency` **\[B\]**.
2. **`commit_mutex` wird über WAL-Append und `fsync` gehalten (B2).** Gruppenbildung ist deshalb nur innerhalb des Timerfensters möglich; „natürliches“ Batching (während `fsync` N läuft, sammelt sich N+1) ist konstruktiv ausgeschlossen. Die Rotation im Flush nimmt denselben Mutex, das ist der Grund für den Aufbau und muss beim Umbau erhalten bleiben (INV-W4).

Die verbleibenden ≈ 8 von 10,9 ms je 100-Put-Commit (`sequential_write`) sind **nicht erklärt** (B3). Bevor dafür Code geändert wird, liefert WP-S9 Stufen-Telemetrie. Löschung (R1) ist im Store **kein belegter Produktdefekt**, sondern eine Nachweislücke (B5). Die Loom-Suite des Stores prüft **keinen** Produktionscode (B6).

### 1.1 Korrekturen an den Eingangsdokumenten

Beim Gegenlesen am Code stimmen sechs Aussagen der beiden Eingangsdokumente nicht oder nur eingeschränkt. Die Spezifikation folgt dem Code.

| # | Aussage im Eingangsdokument | Befund am Code ✔ | Folge |
| --- | --- | --- | --- |
| K1 | Analyse 5.1b / Plan D1: `lsm_concurrency` „misst den Setup“, Fixanteil ≈ 280 ms | Jeder Writer macht **100 sequentielle Commits** (`Throughput::Elements(n_writers*100)`). Konstante 286–307 ms über 1→32 Writer sind ebenso mit ≈ 2,9 ms je Commit-Runde erklärbar (Gruppenbildung fasst alle Writer in eine Runde). Setup-Anteil **nicht** belegt. | Umbau (`iter_custom`) bleibt richtig, die 280 ms sind **\[?\]**. Trennexperiment in WP-S9.4 |
| K2 | Analyse 5.1c: „Sammelfenster schadet bei ≤ 32 Producern“ | `wal_bench` variiert `WalFlusherConfig.batch_window_micros`, **nicht** `LsmConfig.group_commit_window_micros` (Default 500, nie isoliert gemessen). Beide Fenster existieren und stapeln sich. | Aussage gilt für das Flusher-Fenster; LSM-Fenster separat messen (WP-S9) |
| K3 | Analyse 5.1e / Plan E6: Hypothese „≈ 80 µs je `put` im Put-Pfad (WAL, Krypto, await)“ | `put` **stagt nur** im `TxBuffer` (`ops/write.rs` `put`: Validierung, `blake3` für `doc_id`, `stage_kv`). WAL, HMAC und fsync liegen im Commit. Pro `put` ≈ Mikrosekunden. | Hypothese widerlegt; Kosten liegen im Commit (B1–B3) |
| K4 | Plan §3.1 / WP-B: „`store` 9 Zeilen `unsafe` ⇒ Miri“ | `lib.rs` hat `#![forbid(unsafe_code)]`; `unsafe` kommt nur in `tests/recovery_fd_exhaustion_regression.rs` (`#![allow(unsafe_code)]`, `libc`) vor. | `store` gehört **nicht** in `miri-scope.toml`; Schutz ist der `forbid`-Lint (Gate in WP-S14) |
| K5 | Plan §6.2: ADR zur Löschsemantik „offen“ | `docs/SPEC.md` §5.2 **ADR A und F** sind entschieden: `delete` = Retire (Tombstone), physisch nur über `erase`. Der Store hat bereits `erasure_kernel_e2e.rs::test_e2e_erasure_lifecycle_and_canary_t_del_1` (Zeile 397). | Kein neuer ADR; `contextra::deletion_e2e::test_tdel_1…` widerspricht der Norm (Fix außerhalb des Stores, siehe X-1) |
| K6 | Plan §0.1: „6 von 11 Store-Loom-Dateien ohne Produktionsimport“ | Bestätigt und verschärft: **alle 6** `loom_*`-Tests im Store enthalten 0× `contextra_store`; `loom_guard_rollback.rs` definiert eigene Structs. | WP-S14 |

## 2. Befunde

Schwere: **P0** Datenverlust/Unrecoverability, **P1** Korrektheit/Latenz/Nachweis, **P2** Wartbarkeit/Messgüte, **P3** Beobachtung.

| ID | Sev | Befund | Beleg |
| --- | --- | --- | --- |
| B1 | P1 | **Leerlauf-Wartezeiten im Commit.** (a) `leader_commit_path` wartet **unbedingt** `tokio::select!{ sleep(group_commit_window_micros), notify_full }`, auch wenn kein Follower existiert. Default **500 µs**. (b) Der Flusher wartet nach dem `try_recv`-Drain unbedingt `timeout_at(now+batch_window_micros, rx.recv())`, solange `pending_cmd.is_none()`. Default **100 µs**. Beide Timer haben ≥ 1 ms effektive Auflösung (tokio-Doku). Ein Einzel-Writer zahlt ≥ 2 Timerwartezeiten je Commit. | ✔ `lsm/ops/write.rs` (`leader_commit_path`), `lsm/config.rs` (Default 500), `wal/flusher.rs` (Fenster-Block), `WalFlusherConfig::default` (100). **\[B\]** `lsm_concurrency` 1 Writer ≈ 2,86 ms/Commit; `wal_bench` 32 Producer: Fenster 0 µs 0,75 ms vs 100/500 µs 2,3–2,5 ms (CV 2–22 %, belastbar) |
| B2 | P1 | **`commit_mutex` über Durability-I/O.** Single-Pfad (`window == 0`): `commit_lock` bleibt bis `commit_internal` endet gehalten, also über `append_batch_locked` samt `fsync`. Leader-Pfad: Mutex wird **nach** dem Fenster neu genommen und erst am Ende (nach Append, Apply, Follower-Benachrichtigung) gelöst. Follower müssen den Mutex **vor** dem Einreihen nehmen und können während des fsync des Leaders nicht einreihen. `window == 0` heißt damit „keine Gruppenbildung, volle Serialisierung“. | ✔ `lsm/ops/write.rs` (`commit_internal`, `single_commit_path`, `leader_commit_path`); Lock-Tabelle `lock_order.rs` weist `commit_mutex` mit „< 50 ms (Group Commit Batching)“ aus |
| B3 | P1 \[?\] | **Rest der Commit-Latenz unerklärt.** 100-Put-Commit = 10,9 ms **\[B\]**; B1 erklärt ≈ 2–4 ms. Kandidaten: echter `fsync`/`write` des Messmediums (R2), `spawn_blocking`-Hops je `write_all`/`flush`/`sync_all` im Flusher (`tokio::fs`, F3), Flush/WAL-Rotation im Lauf (`memtable_size_limit` im Bench nur **1 MiB**, 10 000×≈170 B ⇒ ≥ 1 Rotation), SSI-Registrierung je Schlüssel (B4). | ✔ Struktur, **\[?\]** Gewichtung. WP-S9 |
| B4 | P2 | **Vermeidbare Arbeit je Commit.** (a) `prepare_commit_ops` ruft `record_commit_key` **je Schlüssel** (je ein `committed_writes.write()`, `check_and_coarsen_if_needed`, Gauge-Aufruf); die Batch-Variante `record_commit_keys` existiert (`contextra-mvcc/src/ssi.rs:856`) und wird nicht genutzt. (b) Leader: `all_wal_ops.extend(r.wal_ops.clone())` und `batch_for_append = all_wal_entries.clone()` kopieren Operationen und Einträge tief, obwohl Follower-`wal_ops` danach nicht mehr gebraucht werden und Beobachter nur bei `has_observers()` Einträge brauchen. (c) Schlüssel/Wert werden je Put 4–5× kopiert (`stage_kv`, `track_key_stage`, `WalOp`, `mem_updates`, `Bytes::from(key.clone())`). | ✔ `lsm/ops/write.rs`, `lsm/commit.rs`, `contextra-mvcc/src/tx_buffer.rs` |
| B5 | P1 | **Löschnachweis im Store nicht belegt, aber kein Defekt belegt.** `delete` ist per Norm Retire. Der Store-Canary-Test (G3 nach `erase`) existiert, ist aber im Lauf nicht evident (`stress__store` PENDING). Lücken im Scanner: Dateiarten, versiegelte, noch nicht gelöschte WAL-Segmente (`pending_sealed_wals`), Journal-/Tmp-/Quarantäne-Dateien, Positivkontrolle. | ✔ `docs/SPEC.md` §5.2, `tests/erasure_kernel_e2e.rs:397–480`, `lsm/ops/compaction.rs` (`pending_sealed_wals`) |
| B6 | P1 | **Loom prüft Attrappen.** 6/6 `tests/loom_*.rs` ohne Import aus `contextra_store`. Produktion nutzt `tokio::sync::Mutex` (`commit_mutex`, `pending_commit_queue`, `truncate_lock`, `state`), die Loom nicht modelliert. | ✔ `grep contextra_store tests/loom_*.rs` ⇒ 0 |
| B7 | P2 | **Bench-Defekte im Store.** `lsm_concurrency`: Verzeichnis, `LsmStorage::new` und Drop in der Messschleife; `TxId::new(w*100+i)` erzeugt für `w=0,i=0` die **TxId 0**, die `advance_visibility` bewusst ignoriert; Baseline nur als Kommentar. `redb_comparative`: `memtable_size_limit = 1 MiB` (Default 64 MiB) erzwingt Rotationen im Messfenster; keine Modus-Matrix (`Full` vs `WalNoHmac`). `wal_bench`: Fenster ist das Flusher-Fenster (K2); ob `Wal::open_with_config` in der Schleife liegt, ist zu prüfen (Zeilen 75–83). | ✔ Benchquellen |
| B8 | P2 \[?\] | **Öffnen ≈ 280 ms und Drop.** Öffnen führt mehrere Verzeichnis-/Datei-Syncs aus (`sync_dir` ×2 allein in `recovery.rs`, SALT, Manifest, WAL-Header). Kandidat: Drop/`close` wartet auf Hintergrundtasks (Pressure-Monitor mit `spawn_blocking`-Probe, Timeout 100 ms). Zusätzlich `apply_backpressure`: ab 80 % von `max_ram_mb` schläft **jeder** Put/Commit ≥ 5 ms (Timer-Granularität); ob `budget` beim Flush wieder freigegeben wird, ist ungeprüft und könnte `scale_100k_smoke` erklären. | ✔ `lsm/recovery.rs`, `lsm/commit.rs:58`; **\[?\]** Gewichtung |
| B9 | P3 \[?\] | **SSTable-Build 71 MiB/s vs Scan 615 MiB/s** bei n = 5 000 (≈ 480 KB). Fixkosten (`sync_all`, `rename`, `sync_dir` je Build) dominieren vermutlich. | ✔ `sstable/builder.rs` (Sync-Folge); **\[B\]** |

## 3. Zielinvarianten (normativ)

- **INV-W1 (Kein Leerlaufwarten):** Ein Commit ohne nebenläufigen Commit wartet auf **keinen** Timer.
- **INV-W2 (Sperre nicht über Durability-I/O):** `commit_mutex` wird nie über `fsync`, Timer oder Ack-Warten gehalten.
- **INV-W3 (Eine Reihenfolge):** Sequenznummer = HMAC-Kettenreihenfolge = WAL-Byte-Reihenfolge = Apply-Reihenfolge = Sichtbarkeitsreihenfolge.
- **INV-W4 (Rotationssicherheit):** Jeder bestätigte Commit ist in genau der MemTable-Generation angewandt, deren WAL-Segment ihn enthält, **bevor** diese Generation eingefroren wird.
- **INV-W5 (Abbruchsicherheit):** Nach dem Einreihen läuft ein Commit unabhängig vom Abbruch des Aufrufers zu Ende (Apply oder Skip). Kein Phantom-Commit, keine Lücke in der HMAC-Kette.
- **INV-W6 (Fail-Stop der Pipeline):** Scheitert ein Batch, scheitern alle nachfolgend eingereihten; für sie wird nie bestätigt.
- **INV-D1 (Löschnachweis):** Nach `Sealed` enthält keine Datei des Datenverzeichnisses die Canary-Bytes (SST, aktive und versiegelte WAL, Manifest, Erase-Journal, `*.tmp`, `quarantine/`, `pending-delete.list`).
- **INV-V1 (Loom gegen Produktion):** Jedes Loom-Modell importiert und treibt echte Produktionstypen; jedes hat einen Seeded-Bug-Test, der rot wird.

## 4. Arbeitspakete

Reihenfolge: **WP-S9 (Messgrundlage) → WP-S10 (Stufe 1, risikoarm) → WP-S11 (Stufe 2, Pipelining)**; **S12–S15** laufen parallel. Jedes Paket kompiliert allein und erfüllt `deny(dead_code)`. Keine Änderung an Durability-Zusagen ohne grünes WP-S8-Crash-Gerüst.

### WP-S9: Commit-Telemetrie und gültige Messung (B3, B7, B8)

**Ziel:** Jede weitere Optimierung wird gegen gemessene Stufenanteile entschieden, nicht gegen Hypothesen. Dieses Paket **blockiert** WP-S11.

1. **Stufen-Histogramme** über den vorhandenen `metrics_sink` (Zeit über den injizierten `Clock`, nicht `Instant::now`, siehe `clippy.toml`). Neue Namen `lsm_commit_stage_seconds{stage=…}` mit den Stufen `mutex_wait`, `validate`, `prepare` (Seq + HMAC), `linger` (Timer/Gruppenwarten), `wal_ack` (Enqueue bis Ack = Write + fsync + Flusher-Fenster), `apply`, `total`. Kosten bei `NoopMetricsSink`: eine Clock-Lesung je Stufe; Gate: Median `commit_cpu_100ops` (WP-S12) ändert sich < 3 %.
2. **Flusher-Stufen** (`wal/flusher.rs`): `flusher_window_wait`, `flusher_write`, `flusher_fsync`, `flusher_batch_size`. Damit ist B1(b) von `fsync` getrennt messbar.
3. **Bench `lsm_commit_probe`** (neu, `benches/`): ein Writer, 1 000 Commits à 1 Put, `iter_custom`, ein Kollektor-Sink liefert je Stufe Median/p99. Läuft in vier Zellen: Medium {validiert, `tmpfs`} × Konfiguration {Default, Fenster 0 + Flusher 0}. **Entscheidungsbaum:** `linger + flusher_window_wait` > 50 % von `total` ⇒ WP-S10 reicht für Etappenziel; `wal_ack − flusher_window_wait` dominiert ⇒ Medium/fsync bzw. `spawn_blocking`-Hops (WP-S1/F3); `mutex_wait` dominiert unter Mehr-Writer-Last ⇒ WP-S11; `apply`/`prepare` dominieren ⇒ WP-S12.
4. **Trennexperiment für K1** (30 Minuten): `T(n) = open + n·c` mit `lsm_concurrency` bei 1 Writer und n ∈ {1, 10, 100} Commits; Achsenabschnitt = Öffnen+Drop, Steigung = Commit. Ergebnis ins Dokument zurückschreiben.
5. **Bench-Korrekturen** (B7): `lsm_concurrency` nach `iter_custom` (Setup/Teardown außerhalb der Zeitnahme, Beispiel in Plan D1), TxId ab 1 vergeben, `lsm_open_close` als eigener Bench; `redb_comparative` mit Matrix {`Full`, `WalNoHmac`} × {Memtable 1 MiB, 64 MiB}, Ergebnis je Zelle getrennt ausgewiesen; Baselines als Datei `benchmarks/baselines/store_*.json` (Median, MAD), nicht als Kommentar.
6. **Mediengate:** Jeder Durability-Bench im Store ruft `require_real_fsync()` (Plan WP-C5) und schreibt Dateisystemtyp und `fsync`-Median in seine Ausgabe. Auf `tmpfs`/wirkungslosem fsync ist das Ergebnis `UNGÜLTIG`.

**Akzeptanz:** Stufenverteilung für Default und für `window 0` auf validiertem Medium liegt vor; K1-Experiment ausgewertet; Hypothese B3 ist entweder bestätigt oder widerlegt und im Dokument vermerkt.

### WP-S10: Stufe 1 – Wartezeiten entfernen, Lock-Struktur unverändert (B1, INV-W1)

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

**Tests:** (a) deterministisch mit `ManualClock`/`start_paused`: Einzel-Writer-Commit löst **keinen** Timer aus (Zähler am `Clock`-Port); (b) 8 gleichzeitige Commits bilden ≥ 2 Batches pro Runde und warten nie länger als `window`; (c) Cancel eines Followers im Fenster (bestehende Tests `wal_backpressure`, Leader-Cancel-Regression bleiben grün); (d) Crash-Matrix WP-S8 unverändert grün.

**Akzeptanz (auf validiertem Medium, Median):** Einzel-Writer-Commit-Latenz ≤ `fsync`-Median + 300 µs; `lsm_concurrency` zeigt TPS@8 ≥ 4 × TPS@1. Verfehlt ein Ziel die Messung, geht das Ergebnis zurück in WP-S9, nicht in neue Hypothesen.

### WP-S11: Stufe 2 – Commit-Pipeline, Sperre nicht über fsync (B2, INV-W2…W6)

**Ziel:** Gruppenbildung entsteht natürlich aus der FIFO-Warteschlange des Flushers: Während `fsync` N läuft, sammeln sich die Commits für N+1. Leader/Follower-Maschinerie (`PendingCommitQueue`, `LeaderCancelGuard`) entfällt. **Risiko hoch, daher erst nach WP-S9, S10, S14 und grünem WP-S8.**

#### 11.1 Protokoll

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

#### 11.2 Rotation (INV-W4)

Heute schließt `commit_mutex` die Rotation aus, weil Append und Apply unter demselben Mutex liegen (`ops/compaction.rs` Phase 2 nimmt `commit_mutex`, dann `state.write()`). In der Pipeline liegt zwischen Prepare und Apply ein Fenster. **Pflicht:** Die Rotation nimmt `commit_mutex` (sperrt neue Prepares) und wartet dann `apply_seq.drained().await` (alle ausgegebenen Tickets sind `done` oder `skip`), **bevor** sie `state.write()` nimmt. Andernfalls landet ein im alten WAL bestätigter Eintrag in der neuen MemTable und geht beim Löschen des alten WAL-Segments nach dem Flush verloren. `apply_seq` hält dabei keine Sperre über `.await`; neuer Eintrag in `lock_order.rs`: Rang 250 „ApplySequencer (nur Warten)“. Deadlock-Prüfung: Applier brauchen `state.read()`, nicht `commit_mutex`.

#### 11.3 Abbruch und Fehler (INV-W5, W6)

- **Abbruchsicher:** Der Teil ab `RESERVE`-Send läuft in einem `tokio::spawn`-Task; der Aufrufer wartet auf ein `oneshot`. Wird der Aufrufer abgebrochen oder läuft `tx_timeout` ab, **läuft der Task zu Ende** (Ergebnis „unbekannt“ wird als `CommitTimeout` gemeldet, wie heute beim Ack-Timeout). Pflicht, weil der Flusher heute Batches verwirft, deren **alle** Acks geschlossen sind (`acks.iter().all(|a| a.is_closed())`); in der Pipeline würde das eine Lücke in die HMAC-Kette reißen, auf der nachfolgende Batches aufbauen. Die Verwerfen-Regel entfällt für Pipeline-Batches.
- **Fail-Stop:** Der Flusher vergiftet das WAL beim ersten Schreib-/Sync-Fehler und weist **alle** nachfolgenden `Append` mit demselben Fehler ab (heute bereits so: `poison_state != 0` ⇒ Err an alle). Jeder betroffene Commit macht `skip(ticket)` und `forget_from(first_seq)`. Die Wiederherstellung (`truncate` auf Durable-Tail, `rollback_hmac`, `recover_from_poison`) führt **genau ein** „Recovery-Besitzer“ unter `commit_mutex` aus, nachdem `apply_seq.drained()` und alle Acks aufgelöst sind. `prepare_batch` schlägt bei vergiftetem WAL sofort fehl.
- **Schlüsselpunkte, die nicht geprüft wurden \[?\]:** Verhalten von `advance_visibility`/`publish_visibility` (Maximum über `TxId`, `fence.rs`) bei Ticket-Reihenfolge ≠ TxId-Reihenfolge; Snapshot-Semantik in `ops/read.rs`. Vor Umsetzung per Loom-Modell M3 (WP-S14) und Lesen von `read.rs` klären.

#### 11.4 Umsetzungsschritte

1. `GroupCommitCore` entfällt; neu **`ApplySequencer`** als synchroner Kern ohne `tokio` (`issue`, `wait_turn`, `done`, `skip`, `drained`; Warten über `Notify`-Adapter außerhalb des Kerns). Er ist das Loom-Modell M3.
2. `Wal::enqueue_prepared(batch, permit)` (heute: `enqueue_append_batch_locked` unter `truncate_lock`). Die `truncate_lock`-Pflicht entfällt für Appends, bleibt für Truncate/Rotation (Rang 500 wird in der Rotation vor `apply_seq.drained()` **nicht** gehalten).
3. `single_commit_path` und `leader/follower` ersetzen; `group_commit_window_micros` wird zu einer reinen Obergrenze für ein **optionales** Linger im Flusher (Default aus).
4. Fault-Injection je Batch k ∈ {1,2,3} bei 3 gleichzeitig eingereihten Commits: Fehler bei k ⇒ alle ≥ k scheitern, alle < k bestätigt, Neustart liest genau die bestätigten.

**Akzeptanz:** Loom M2/M3/M9 gegen Produktionstypen grün (WP-S14); WP-S8-Crash-Matrix grün; neue Pipeline-Fault-Tests grün; auf validiertem Medium TPS@8 ≥ 4 × TPS@1 und kein `mutex_wait` > 10 % bei 8 Writern; `redb`-Faktor in `sequential_write` wird gemessen und **berichtet** (Ziel nach S10+S11+S12: ≤ 4×, nicht zugesagt, bis B3 aufgelöst ist).

### WP-S12: Arbeit je Commit senken (B4)

Reihenfolge nach Risiko. Jede Stufe hat eine Messung davor und danach; ohne gemessenen Gewinn wird sie nicht gemergt.

1. **SSI-Registrierung gebündelt.** `prepare_commit_ops` ruft `record_commit_key(key, raw_seq)` je Schlüssel. Die vorhandene Batch-Methode `record_commit_keys` (`contextra-mvcc/src/ssi.rs:856`) nimmt aber **eine** `commit_seq` für alle Schlüssel, der Store vergibt **je Schlüssel eine eigene** Sequenznummer. Ein blindes Ersetzen ändert daher die Semantik (konservativer, potenziell mehr Konflikte). **Vorgabe:** additive Methode `record_commit_keys_with_seq(impl IntoIterator<Item = (&[u8], u64)>)` in `contextra-mvcc`: ein `committed_writes.write()`, ein `check_and_coarsen_if_needed`, Einfügen mit der jeweils eigenen Sequenznummer. Der Gauge-Aufruf in `check_and_coarsen_if_needed` läuft heute bei **jedem** Aufruf; er wird auf Änderung des Auslastungs-Buckets gedrosselt (Cross-Crate, siehe X-2).
2. **Leader-Kopien** (`all_wal_ops.extend(r.wal_ops.clone())`, `all_wal_entries.clone()`): nur umsetzen, falls WP-S11 verschoben wird; mit WP-S11 entfällt der Code. Variante: `std::mem::take(&mut r.wal_ops)` und Klon der Einträge nur bei `has_observers()`.
3. **Kopien je Put (B4c).** Erst messen: neuer Bench `commit_cpu_100ops` (`DurabilityMode::MemoryOnly`, 100 Ops je Commit, ein Task, `iter_batched`) isoliert CPU-Kosten von I/O. Nur wenn Allokation und `memcpy` > 10 % der Zeit ausmachen (`perf`), wird die Staging-Nutzlast auf `Bytes` umgestellt. Das berührt `IndexOp<T>` in `contextra-mvcc` und `WalOp` und braucht einen eigenen ADR.

**Akzeptanz:** `commit_cpu_100ops` je Stufe vorher/nachher mit Median und MAD berichtet; SSI-Differentialtest (neue Methode gegen die Schleife über `record_commit_key`, Proptest) und `ssi_write_skew_integration` unverändert grün.

### WP-S13: Löschnachweis im Store (B5, INV-D1)

Der Store verspricht G3 (physisch nicht auffindbar) **nach `erase`**, nicht nach `delete` (ADR A, F). Diese Zusage wird belegt, nicht der Tombstone-Pfad.

1. **Scanner mit Fundstellen** (`contextra-testkit`, ersetzt `count_canary_occurrences`-Stil): `canary_scan(dir, canary) -> Vec<Hit { path, offset, kind }>`, `kind` aus Dateiname: `Wal`, `WalSealed`, `Sst`, `Manifest`, `ErasureJournal`, `Tmp`, `Quarantine`, `PendingDelete`, `Other`. Gesucht werden Rohbytes und die JSON-escapte Form.
2. **Positivkontrolle.** Jeder Test beweist vor dem Löschen mindestens einen Treffer in WAL oder SST. Ohne ihn ist der Test ungültig (verhindert ein leeres „grün“ bei falschem Pfad).
3. **Szenarien** (`tests/erasure_canary_matrix.rs`): (a) Canary nur in MemTable und aktivem WAL; (b) nach Flush in SST, das **versiegelte WAL ist noch nicht gelöscht** (`pending_sealed_wals`, Löschen per Fault-Hook blockiert); (c) mehrere SST nach Compaction; (d) ältere Versionen desselben Schlüssels; (e) Tombstone vor `erase`; (f) Crash an **jeder** I/O-Operation des Erase-Jobs (`CrashVfs`, WP-S8), danach Recovery bis `Sealed`: null Treffer (I-3, I-12); (g) mit Feature `encryption-at-rest`: Klartext-Canary ist **nie** auf der Platte (auch nicht vor `erase`).
4. **Mutationsprobe.** Über `test-hooks` abschaltbare Schritte `skip_wal_cut` und `skip_sst_purge`; mit ihnen muss (a)–(d) rot werden. Aufnahme der Garantie in `mutants-guarantees.toml`.
5. **Vertrag dokumentieren.** Test `plain_delete_is_logical_only`: nach `delete` und `flush` liefert `get` `None`; **keine** Aussage über Dateiinhalt.
6. **Gate.** `erasure_kernel_e2e` und `erasure_canary_matrix` laufen in der PR-Pipeline; der Store-Stress-Schritt darf nicht `PENDING` sein (Plan WP-C).

**Akzeptanz:** Matrix (a)–(g) grün, Mutationsprobe rot, Scanner nennt Datei und Offset. Offene Abhängigkeit außerhalb des Stores: **X-1** (siehe 5.2).

### WP-S14: Loom gegen Produktionscode (B6, INV-V1)

Loom 0.7 modelliert kein `tokio`. Deshalb werden die Protokollkerne **synchron und ohne `tokio`** herausgelöst (Sans-IO); die async-Hülle bleibt dünn. Primitive kommen aus einem store-internen Modul `crate::sync` (Re-Export von `std`/`parking_lot`, unter `cfg(loom)` die Loom-Typen). Das ist kompatibel mit der projektweiten Entscheidung aus dem Plan (Crate `contextra-sync` vs Modul) und vermeidet bis dahin Änderungen an `capabilities.toml`.

| Modell | Kern | Zu prüfende Invariante |
| --- | --- | --- |
| M2 | `ApplySequencer` (WP-S11); bis dahin `GroupCommitCore` (Rollenvergabe, Ergebnis) | Jeder Wartende erhält genau ein Ergebnis; kein verlorenes Wecken; Reihenfolge |
| M3 | `ApplySequencer` + Rotationsbarriere | INV-W4: kein Apply in eine eingefrorene Generation |
| M9 | Commit-Guard (Rollback, `forget_from`, Intent-Cleanup) | Genau einmal, auch bei Abbruch an jeder Stelle |
| M4 | Erasure-Gate `set` ∥ `read` | Nach `set` liefert kein Leser Daten |
| M-cat | Katalog-Publish (WP-S4) | Manifest-Live-Set == RAM-Katalog nach jedem Interleaving |

1. Die sechs vorhandenen `tests/loom_*.rs` werden **ersetzt**, nicht ergänzt; Attrappen (`struct Mock*`) werden gelöscht.
2. `Cargo.toml`: `[target.'cfg(loom)'.dependencies] loom = "0.7"` (heute nur `dev-dependency`), `check-cfg` für `loom`.
3. **Gate** `tools/loom_gate.py` (Plan §2.5), für den Store: jede `tests/loom_*.rs` enthält `contextra_store::`, keine `struct Mock*`; je Modell ein Test `loom_…_detects_seeded_bug` mit Feature `seed-bug-<name>` (z. B. `Release`→`Relaxed`, Drain-Barriere weggelassen), der **fehlschlagen muss**.
4. Ausführung: `RUSTFLAGS="--cfg loom" CARGO_TARGET_DIR=target/loom LOOM_MAX_PREEMPTIONS=2 cargo test -p contextra-store --release --lib --test 'loom_*' -- loom`, höchstens 3 Threads je Modell; nachts `LOOM_MAX_PREEMPTIONS=3`.
5. **Kein Miri-Scope für den Store (K4).** Stattdessen Gate: `#![forbid(unsafe_code)]` in `lib.rs`, und `allow(unsafe_code)` kommt nur unter `tests/` vor.

**Akzeptanz:** `loom_gate.py` grün, M2/M3/M9 und M4 gegen Produktionstypen, alle Seeded-Bug-Tests rot.

### WP-S15: Öffnen, Backpressure, SSTable-Build (B8, B9)

1. **Öffnen/Drop instrumentieren** (`lsm_open_close`): Spans `dir_lock`, `salt`, `manifest_open`, `wal_open`, `recovery_scan`, `spawn_tasks` sowie `close`/Drop, je Schritt Dauer und Anzahl `fsync`/`sync_dir`. Ziel < 50 ms auf validiertem Medium oder dokumentierte Begründung je Schritt. Regel: Schritt > 20 ms ohne `fsync`-Begründung ist ein Fix-Kandidat. Verdacht **\[?\]**: Drop wartet auf den Pressure-Monitor (`spawn_blocking`-Probe, Timeout 100 ms); Abhilfe wäre, die Probe an das `CancellationToken` zu binden.
2. **Backpressure-Klippe.** (a) Test `budget_released_after_flush`: nach Flush sinkt `memory_used` unter die 80-%-Schwelle (belegt die Freigabe). (b) Statt `sleep(5 ms)` je Put/Commit: Warten auf `budget_released.notified()` mit Obergrenze und Hysterese (an bei 80 %, aus bei 70 %), damit ein Dauerzustand nicht O(n × 5 ms) kostet. (c) Test mit kleinem `max_ram_mb` zählt die Backpressure-Treffer und verlangt Obergrenze je 1 000 Puts. Prüft zugleich die `scale_100k_smoke`-Vermutung.
3. **SSTable-Build.** Bench `sstable_build` bei n ∈ {5 k, 50 k, 500 k}, Anpassung `T = a + b·Bytes`; Fixkosten `a` (`sync_all`, `rename`, `sync_dir`) getrennt von der Rate `1/b` ausweisen. Nur wenn die Rate bei 500 k unter ca. 200 MiB/s liegt, wird der Builder profiliert (Bloom-`blake3` je Schlüssel, CRC je Block, Block-Allokation). Kein Codeeingriff vor diesen Daten.

### WP-S16: Codereview der bisher ungelesenen Module (neu, Rev. 3)

Je Modul ein Befundbericht mit Checkliste; jeder Befund erhält einen roten Test, bevor er korrigiert wird. Keine Funktionsänderung ohne Befund.

| Modul | Checkliste |
| --- | --- |
| `sstable/reader.rs` | Bounds bei Offsets und Längen, Bloom-FPR gegen Soll, Cache-Poisoning durch fehlerhafte Blöcke |
| `block_cache.rs` | Eviction unter Last gegen `get` (Loom-Modell M8), Speicherzählung |
| `memtable.rs` | Shard-Verteilung, Speicherzählung, Freeze/Rotation (Modell M7) |
| `tenant_codec.rs` | Präfix-Isolation zwischen Mandanten, Kollisionen bei `:` im Schlüssel |
| `wal/replay.rs` | HMAC-Ketten-Randfälle (leere Kette, Segmentgrenze, Teil-Frame) |
| `erasure/{gate,ledger,journal}.rs` | Fail-closed-Pfade (I-7), Journal-Wiederanlauf, Idempotenz (I-4) |

**Abnahme:** sechs Berichte, alle Befunde mit Test; keine Änderung an `docs/SPEC.md` §5.4 ohne Eintrag.

## 5. Reihenfolge, Gates, Abnahme

### 5.1 Reihenfolge

| Phase | Inhalt | Abhängigkeit |
| --- | --- | --- |
| 0 (≤ 1 Tag, ohne Codeänderung) | Store-Tests und `erasure_kernel_e2e` auf einem Toolchain-Host ausführen; K1-Trennexperiment; `strace -c -f -e trace=fsync,fdatasync` auf `lsm_concurrency` mit 1 Writer (erwartet: ein `fsync` je Commit, mehr ⇒ doppelte Syncs) | Messmedium validiert (Plan WP-C5) |
| 1 (Woche 1) | WP-S9, Scanner und Matrix aus WP-S13, `crate::sync` aus WP-S14 | – |
| 2 (Woche 2) | WP-S10, WP-S12.1, WP-S15 | S9 |
| 3 (Woche 3–5) | WP-S14 (M2/M3/M9/M4), WP-S11 hinter Feature-Flag `commit_pipeline` | S9, S10, S14, grünes WP-S8 |
| 4 | Flag-Default an, wenn 20 Nachtläufe ohne Rot; Baselines festschreiben | S11 |

Parallel ohne Abhängigkeit: S12, S13, S15, S16.

### 5.2 Abhängigkeiten außerhalb des Stores

- **X-1** (`contextra`): `deletion_e2e::test_tdel_1_canary_bytes_erased_after_compaction` widerspricht ADR A/F und wird durch eine `erase`-Variante ersetzt; `test_tdel_3_proof_verification_fails_with_invalid_key` prüft nichts Zugehöriges (echter Test oder löschen). `wiring_matrix` und Mandanten-Drop bleiben bei Plan E3/E4.
- **X-2** (`contextra-mvcc`): additive Methode `record_commit_keys_with_seq`, Drosselung des Gauge in `check_and_coarsen_if_needed`.
- **X-3** (`contextra-testkit`): `canary_scan`, `require_real_fsync`, Kollektor-`MetricsSink` für die Stufenmessung.

### 5.3 Definition of Done

| # | Kriterium | Prüfung |
| --- | --- | --- |
| 1 | Stufenverteilung für Default und Fenster 0 veröffentlicht, B3 aufgelöst | Bericht WP-S9 |
| 2 | Einzel-Writer-Commit p50 ≤ `fsync`-Median + 300 µs | `lsm_commit_probe`, validiertes Medium |
| 3 | TPS@8 ≥ 4 × TPS@1 | `lsm_concurrency` (neu) |
| 4 | Kein Timer bei Commit ohne Gegenüber | deterministischer Test (`Clock`-Zähler) |
| 5 | INV-W4 (Rotation) und INV-W5/W6 (Abbruch, Fail-Stop) | Loom M3/M9, Pipeline-Fault-Tests k = 1…3 |
| 6 | Canary-Matrix (a)–(g) grün, Mutationsprobe rot | `erasure_canary_matrix` |
| 7 | Alle Store-Loom-Tests importieren Produktionscode, Seeded-Bug rot | `loom_gate.py` |
| 8 | Store-Stress `par`/`t1`/`t2n`: 0 rot, nicht `PENDING` | Runner |
| 9 | `commit_cpu_100ops` ohne Regression (± 3 %), Gewinne berichtet | Bench-Gate (Median, MAD) |
| 10 | `sequential_write` gegen `redb` je Matrixzelle berichtet (Ziel ≤ 4×, nicht zugesagt) | Bericht |
| 11 | Öffnen < 50 ms oder je Schritt begründet | `lsm_open_close` |

## 6. Risiken

| Risiko | Wirkung | Gegenmaßnahme |
| --- | --- | --- |
| Pipeline verliert Daten über die Rotation (INV-W4) | **P0** | Drain-Barriere, Loom M3, Fault-Test; Feature-Flag `commit_pipeline`, Default aus bis 20 Nachtläufe grün |
| Abbruch nach Einreihen reißt Lücke in die HMAC-Kette (INV-W5) | **P0** | detachter Commit-Task; Test mit Drop des Aufrufers an jeder `await`-Stelle (Fault-Hook) |
| Sichtbarkeit: `publish_visibility` bildet das Maximum über `TxId`, Ticket-Reihenfolge kann abweichen | Snapshot-Anomalien **\[?\]** | `ops/read.rs` lesen und Modell M3 erweitern, **vor** WP-S11 |
| Fenster wird zur reinen Obergrenze | Latenzverhalten für Nutzer ändert sich | Release-Note, `config.rs`-Doku, alte Baselines verwerfen (WP-S9.5) |
| Loom-Zustandsexplosion | Läufe terminieren nicht | ≤ 3 Threads, kleine Kerne, Preemption-Bound, Modell je Invariante |
| Messhost verrauscht (Swap, CV > 30 %) | Fehlentscheidung | Entscheidungen nur auf validiertem Medium, Median und MAD (Plan WP-C5/C7) |
| Messstand `ff2c2a41c` war dirty | Befunde gelten für unbekannten Baum | Alle \[B\]-Werte vor Abnahme auf sauberem Stand wiederholen |

## 7. Prüfaufträge und blinde Flecken (Rev. 3: geklärt oder mit festgelegter Folge)

- **Sichtbarkeitsmodell – geklärt (D-07).** Lesen nutzt `last_applied_seq` (`lsm/ops/read.rs:20`); `last_committed_tx` ist Konfliktdomäne, `get_tx_snapshot` und Purge-Snapshot (`erasure/purge_lsm.rs:573,634`) nutzen ihn. Entscheidung: **Sequenznummer ist das Sichtbarkeitskriterium.** Die Blockade von WP-S11 ist aufgehoben (Terminierung bleibt Phase 3); Pflichttest: Purge- und Lese-Snapshot sehen dieselbe Schlüsselmenge.
- **`spawn_blocking`-Hops im Flusher – entschieden (D-08).** WP-S1 (`AppendFile`) führt Write und Sync in **einem** blockierenden Block je Batch aus; Kosten in WP-S9 (`flusher_write`, `flusher_fsync`) messen.
- **Verschlüsselter Append-Pfad (D-08).** Anteil an `prepare`/`wal_ack` messen, vorher keine Änderung.
- **`wal_bench` – bestätigt (D-08).** `Wal::open_with_config` und `TempDir::new()` liegen in der Messschleife (`wal_bench.rs:75–83`); Umbau auf `iter_custom`.
- **Medium (R2) – entschieden (D-03).** Zwei Messklassen **M-PLP** und **M-CONSUMER**, getrennt berichtet; gilt auch für `journal_append` in `contextra-durable-fs`.
- **Nicht gelesene Module** → WP-S16 (Codereview) mit Checkliste je Modul, siehe Store-Spec Teil 1 §7.
- **Rückschreiben – erledigt.** K1–K6 sind in `BENCHMARK_EVIDENCE_ANALYSE` und `IMPLEMENTIERUNGSPLAN` zurückgeschrieben (K5 ⇒ D-01; Plan §12.1 war veraltet).
- **Leerlauf-Timer (D-04).** Leader und Flusher warten nicht ohne Mitbewerber; beide Fenster getrennt messen (K2).
