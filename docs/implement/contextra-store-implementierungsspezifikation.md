# contextra-store: Implementierungsspezifikation (Durability, Concurrency, Testbarkeit)

**Rolle:** Principal Rust Engineer (Systemprogrammierung, Durability, Concurrency, RAG-Speicherkern)
**Code-Stand:** `120e873be` (frisch geklont am 30.11.2026), Toolchain `1.89.0` (`rust-toolchain.toml`)
**Grundlage:** hochgeladene Stabilisierungsspezifikation, Befundbericht `bench-20261129T200542Z`, bestehende `docs/contextra-stabilisierung-implementierungsspezifikation.md` (v2)
**Scope:** `contextra-store` (WAL, LSM-Commit-Pfad, Group-Commit, Fault-Injection). Graph, Vector, Text, Runner und Supply Chain bleiben in der Stabilisierungsspezifikation.

**Legende:** **[V-Q]** am Quelltext gelesen, nicht ausgeführt · **[H]** Hypothese, muss gemessen werden.

**Verifikationsgrenze.** In der Sandbox ist kein `cargo` verfügbar. Nichts wurde kompiliert oder ausgeführt. Alle Befunde stammen aus Code-Lektüre. Code-Skizzen unten sind Entwurf, kein getesteter Code. Zielwerte sind Hypothesen, bis ein sauberer Lauf (Swap = 0) sie bestätigt.

---

## 1. Kurzfassung

1. **Blocker (bestätigt):** Jeder WAL-Append-Fehler im Commit-Pfad endet in einem Self-Deadlock, weil `truncate_lock` (`tokio::sync::Mutex`, nicht reentrant) gehalten wird und `Wal::truncate` ihn erneut nimmt. Das blockiert `stress__store` und damit alle Aussagen über den Store.
2. **Fix per Typ, nicht per Disziplin:** Ein `TruncateGuard` beweist, dass der Lock gehalten wird. Nur `*_locked`-Funktionen akzeptieren ihn. Doppeltes Locken wird nicht kompilierbar.
3. **Poison-Semantik wird zur Zustandsmaschine:** Nach irreversiblen Ursachen (`FsyncFailed` usw.) gibt es keinen Rollback und keinen Retry, nur `DurabilityOutcomeUnknown`.
4. **Fault-Injection wird instanzgebunden.** Sieben prozessglobale Statics verschwinden.
5. **Group-Commit-Entkopplung (WP-S4) ist riskant** und braucht drei Dinge, die die hochgeladene Spezifikation nicht oder falsch enthält: `forget_range` statt `forget_from`, eine Rotations-/Erasure-Barriere und ein Feature-Flag. Details in Abschnitt 6.

---

## 2. Verifizierte Befunde im Store [V-Q]

| ID | Befund | Beleg |
| --- | --- | --- |
| S-1 | Single-Commit hält `truncate_lock`, ruft im Fehlerfall `wal.truncate(..)` und `wal.recover_from_poison()` | `lsm/ops/write.rs:534` ff. |
| S-2 | `Wal::truncate` nimmt `truncate_lock` selbst | `wal/io.rs:862` |
| S-3 | Group-Commit: Leader nimmt `truncate_lock` (`write.rs:880`), reicht den Guard als Wert an `execute_group_commit_append`, Fehlerpfad ruft wieder `wal.truncate` und `recover_from_poison` | `lsm/group_commit.rs`, `write.rs:880` |
| S-4 | Der Guard-Parameter ist `&MutexGuard<'_, ()>` und wird nicht auf Zugehörigkeit zum WAL geprüft (`_guard` ungenutzt) | `wal/io.rs:~660, ~700` |
| S-5 | `recover_from_poison` setzt `poison_state` auf 0, bevor `truncate` läuft. In diesem Fenster sind Appends auf dem Handle erlaubt | `wal/mod.rs:1026-1028` |
| S-6 | Der Flusher weist `Truncate` bei vergiftetem Handle ab. Selbst ohne Deadlock scheitert das erste Aufräumen nach einem Torn Write | `wal/flusher.rs:~476-484` |
| S-7 | Sieben globale Statics: `FAIL_APPEND_FOR_TX`, `DELAY_APPEND_FOR_TX`, `DELAY_APPEND_MS` (**nicht** feature-gated) sowie `FAIL_TRUNCATE_ONCE`, `FAIL_APPEND_AFTER_PARTIAL_BYTES`, `FAIL_APPEND_PARTIAL_ONCE` (`fault-injection`) in `wal/mod.rs:346-359`, dazu `FAIL_SYNC_ONCE` in `wal/flusher.rs:14` | siehe Spalte |
| S-8 | `truncate_lock` ist `pub` und wird direkt gesperrt in Compaction und Purge (jeweils für mehrere WALs, ohne Ordnung) | `wal/mod.rs:441`, `lsm/ops/compaction.rs:249`, `erasure/purge_lsm.rs:521` |
| S-9 | Der Group-Commit-Leader hält `commit_mutex` von Zeile 829 bis `drop(commit_lock)` in Zeile 969, also über `prepare_batch` (858), Append und fsync | `write.rs:829-969` |
| S-10 | Die Fehlermeldung „WAL anchor rollback executed“ wird auch bei irreversiblen Ursachen erzeugt, obwohl dort kein Rollback möglich ist | `write.rs:~560` |
| S-11 | `forget_from(first_seq)` entfernt **alle** Commit-Registrierungen mit `commit_seq >= first_seq` | `contextra-mvcc/src/ssi.rs:714-718` |
| S-12 | Follower geben `commit_mutex` in Zeile 639 frei und warten danach. Spätere Follower haben höhere Seqs. Bricht ein früher Follower per Timeout oder Cancel ab und ruft `forget_from(first_seq)`, löscht er die SSI-Einträge der späteren | `write.rs:~639-700` |
| S-13 | `advance_visibility` publiziert per monotonem Maximum (CAS-Schleife) | `lsm/fence.rs:94-102` |

**S-12 ist ein latenter Logikfehler schon heute** (Write-Skew-Erkennung kann Einträge verlieren). Er fällt bisher nicht auf, weil er nur bei Follower-Timeout oder Cancel auftritt. WP-S4 würde ihn verschärfen. Deshalb wird er in WP-S2b vorab gefixt.

### Korrekturen an der hochgeladenen Spezifikation

| Nr. | Aussage dort | Korrektur |
| --- | --- | --- |
| K-1 | WP-2 Cancel-Sicherheit: „`forget_range` im SSI-Log; bestehende Hilfe `forget_from`“ | `forget_from` ist **nicht** begrenzt (S-11). Es braucht eine neue API `forget_range(first, last)`. Sonst löscht der Rollback von Batch A die Schlüssel von Batch B. |
| K-2 | WP-2 nennt nur `quiesce` für Rotation, Compaction und Purge | Zusätzlich betroffen: Erasure-Gate `up_to` (liest `next_seq_no - 1` unter `commit_mutex`, enthält mit laufenden Batches nicht applizierte Seqs) und Sichtbarkeitsreihenfolge (S-13). Siehe INV-S5 und INV-S6. |
| K-3 | `TruncateGuard` mit `wal_id` aus statischem Zähler | Ein weiteres Static ist unnötig. `Arc::ptr_eq` auf `truncate_lock` genügt als Identitätsbeweis und übersteht Klone. |
| K-4 | Guard-Typ genügt | Solange `truncate_lock` `pub` bleibt (S-8), lässt sich der Typ umgehen. Das Feld muss `pub(crate)` oder privat werden, Compaction und Purge gehen über `lock_truncate()`. |
| K-5 | „`ADR-002` existiert laut Messbericht in `docs/`“ | Im Repo steht **kein** Treffer für `ADR-002` unter `docs/` oder in `CLAUDE.md`. Die ADR muss angelegt werden. `docs/ENTSCHEIDUNGEN.md` existiert bereits, die Aufgabe „wiederherstellen“ entfällt. |
| K-6 | Nach `TornWrite`-Rollback bleibt der Fehlertext unverändert | Der Text suggeriert einen Rollback auch bei irreversiblen Ursachen (S-10). Siehe WP-S3. |

---

## 3. Systemdesign: Invarianten

Diese Invarianten sind die Abnahmegrundlage. Jede bekommt mindestens einen Test (Abschnitt 7).

- **INV-S1 (Lock-Wissen im Typ):** Jede Funktion, die `truncate_lock` voraussetzt, verlangt `&TruncateGuard` desselben WAL. Keine Funktion mit `&self`-Lock-Aufnahme wird aus einem `*_locked`-Pfad aufgerufen.
- **INV-S2 (Poison ist monoton):** `poison_state` wechselt nur `0 → Ursache` (erste Ursache gewinnt) und `TornWrite → 0` per `compare_exchange` nach erfolgreichem, verifiziertem Truncate. Es gibt kein vorübergehendes Zurücksetzen.
- **INV-S3 (Kein Retry nach fsync-Fehler, INV-FSYNC-1):** Nach `FsyncFailed` ist der Zustand der Seiten unbekannt. Kein erneutes fsync, kein Truncate, kein Rollback der HMAC-Kette im Prozess. Der einzige Weg zurück ist Reopen mit Recovery auf das HMAC-verifizierte Präfix.
- **INV-S4 (Ergebnis ist dreiwertig):** Ein Commit endet als `Committed`, `NotCommitted` (WAL nachweislich auf `start_offset` zurück) oder `DurabilityOutcomeUnknown`. Aufrufer wiederholen bei `Unknown` nicht.
- **INV-S5 (Ordnung):** Prepare-Reihenfolge = Append-Reihenfolge = Apply-Reihenfolge = Sichtbarkeitsreihenfolge = Seq-Reihenfolge. Lücken sind für Leser nie sichtbar.
- **INV-S6 (Strukturwechsel nur im Ruhezustand):** WAL-Rotation, Memtable-Tausch, Compaction-Truncate, Purge und Setzen des Erasure-Gates laufen nur, wenn kein Batch zwischen Ticket und Sichtbarkeit steht.
- **INV-S7 (Rollback ist begrenzt):** SSI-, Intent-Lock- und Seq-Rollback eines Batches berühren nur dessen eigenen Seq-Bereich.
- **INV-S8 (Keine globalen Testzustände):** Kein prozessglobaler veränderlicher Zustand außer reinen Zählern.

---

## 4. Paketreihenfolge

| Phase | Paket | Inhalt | Risiko | Abhängigkeit |
| --- | --- | --- | --- | --- |
| 0 | WP-S0 | Hypothesen-Check (Deadlock-Stack sichern) | gering | – |
| 1 | WP-S1 | `TruncateGuard`, Deadlock-Fix, `RecoveryTruncate` | mittel | S0 |
| 1 | WP-S2a | `WalFaults` statt Statics | mittel | – (parallel zu S1) |
| 1 | WP-S2b | `forget_range`, Fix S-12 | gering | – |
| 2 | WP-S3 | Poison-Zustandsmaschine, `ensure_writable`, `DurabilityOutcomeUnknown` | mittel | S1 |
| 3 | WP-S4 | Group-Commit-Entkopplung mit `CommitOrderGate` | **hoch** | S1, S2a, S2b, S3 |
| 3 | WP-S5 | Fsync-Anzahl und Vergleichbarkeit mit `redb` messen | gering | saubere Messung |

Jeder PR enthält einen Test, der ohne den Fix rot ist (roter Commit zuerst).

---

## 5. Pakete S0 bis S3 (Korrektheit)

### WP-S0 Hypothesen-Check (ca. 0,5 Tage)

1. `timeout 60 cargo test -p contextra-store --lib -- --exact <pfad zu test_lsm_commit_append_failure_restores_hmac> --test-threads=1`. Erwartung: Hänger.
2. `gdb -p <pid> -batch -ex 'thread apply all bt'`. Beleg: zwei Frames in `Mutex::lock`, einer unter `Wal::truncate`, der andere derselbe Task.
3. Trennung H-A (Deadlock) und H-B (globale Statics): ein Test, der allein grün, aber parallel rot ist, gehört zu H-B. Alles, was keine der beiden erklärt, bekommt ein eigenes Ticket.
4. Ergebnis in `docs/audit/wp0-hypothesen.md`.

### WP-S1 `TruncateGuard` und Deadlock-Fix

**Entwurf** (Skizze):

```rust
/// Beweis, dass `truncate_lock` genau dieses WAL gesperrt ist.
pub struct TruncateGuard {
    owner: Arc<tokio::sync::Mutex<()>>,                // Identität
    _guard: tokio::sync::OwnedMutexGuard<()>,          // lock_owned() auf Arc-Klon
}

impl Wal {
    pub async fn lock_truncate(&self) -> TruncateGuard;

    // Selbst sperrende Varianten für externe Aufrufer bleiben:
    pub async fn truncate(&self, off: u64, hmac: [u8; 32]) -> Result<()> {
        let g = self.lock_truncate().await;
        self.truncate_locked(&g, off, hmac).await
    }

    pub async fn truncate_locked(&self, g: &TruncateGuard, off: u64, hmac: [u8; 32]) -> Result<()>;
    pub async fn append_batch_locked(&self, b: PreparedBatch, g: &TruncateGuard) -> Result<()>;
    pub async fn recover_from_poison_locked(&self, g: &TruncateGuard) -> Result<()>;

    fn check_guard(&self, g: &TruncateGuard) -> Result<()> {
        if Arc::ptr_eq(&g.owner, &self.truncate_lock) { Ok(()) }
        else { Err(/* WalError::ForeignGuard */) }
    }
}
```

**Änderungen**

1. `truncate_lock` wird `pub(crate)`/privat (S-8). Compaction und Purge benutzen `lock_truncate()`.
2. `enqueue_append_batch_locked`, `try_enqueue_append_batch_locked`, `append_batch_locked` nehmen `&TruncateGuard` statt `&MutexGuard`. Jede `*_locked`-Funktion ruft zuerst `check_guard`.
3. `write.rs:534` und `group_commit.rs`: der Guard wird als `TruncateGuard` gehalten. Fehlerpfad: `wal.truncate_locked(&g, start_offset, start_hmac)`, danach `wal.recover_from_poison_locked(&g)`, falls die Ursache `TornWrite` ist.
4. Neuer Flusher-Befehl `WalCommand::RecoveryTruncate`. Er überspringt die Poison-Prüfung (S-6) und wird **nur** von `recover_from_poison_locked` gesendet. `poison_state` wird nicht mehr auf 0 gesetzt (S-5). Nach erfolgreichem Truncate: `compare_exchange(TornWrite, 0)`. Schlägt das CAS fehl, bleibt das Handle vergiftet und die Funktion liefert einen Fehler.
5. Mehrere WALs gleichzeitig sperren (Compaction, Purge): in aufsteigender Reihenfolge der `Arc`-Adresse oder einer expliziten `wal_seq` sperren. `lsm/lock_order.rs` (Rang 500) um die Regel ergänzen.

**Abnahme**

- `test_lsm_commit_append_failure_restores_hmac` läuft in < 5 s in allen vier Modi.
- `trybuild`-Test: `truncate_locked` ohne Guard kompiliert nicht. Laufzeittest: Guard eines anderen WAL liefert `Err`.
- Neuer Test: Append-Fehler im Group-Commit mit 8 Followern. Alle erhalten `Err`, die WAL-Datei steht auf `start_offset`.
- Neuer Test: Zwei Tasks rufen gleichzeitig Truncate und Append. Kein Append sieht das Handle im Fenster „Poison = 0 während Recovery“.

### WP-S2a Instanzgebundene Fault-Injection

Die sieben Statics (S-7) werden durch einen Typ je `Wal` ersetzt.

```rust
#[cfg(any(test, feature = "fault-injection"))]
#[derive(Clone, Default)]
pub struct WalFaults(Arc<FaultState>);

#[cfg(any(test, feature = "fault-injection"))]
impl WalFaults {
    pub fn fail_append_for_tx(&self, tx: TxId) -> FaultGuard;   // RAII, Drop setzt zurück
    pub fn fail_fsync_once(&self) -> FaultGuard;
    pub fn fail_truncate_once(&self) -> FaultGuard;
    pub fn torn_write_after(&self, bytes: u64) -> FaultGuard;
    pub fn delay_append(&self, tx: TxId) -> (FaultGuard, Latch);
}

#[cfg(not(any(test, feature = "fault-injection")))]
pub(crate) struct WalFaults;                                    // ZST, No-op-Methoden #[inline(always)]
```

- `Wal` und `Flusher` halten je ein `faults`-Feld. Im Release-Build verschwinden die Pfade, auch die heute **nicht** gegateten (`FAIL_APPEND_FOR_TX`, `DELAY_*`).
- `Latch` (`Notify` plus Zähler) ersetzt `tokio::time::sleep` als Synchronisation in `lsm/tests/commit_tests.rs` und `wal/tests/flusher_tests.rs`.
- Migration in drei Schritten: Typ einführen, Tests Datei für Datei umstellen, Statics löschen. Ein CI-Grep verbietet neue `pub static .*Atomic` im Crate (Ausnahme: `WAL_SEAL_COUNTER`).

**Abnahme:** `rg 'static .*Atomic' crates/contextra-store/src/wal` liefert nur `WAL_SEAL_COUNTER`. Fünf bisher rote Tests laufen in `par`, `t1`, `t2n` grün, 20 Wiederholungen mit `--test-threads=16`.

### WP-S2b SSI-Rollback begrenzen (Fix für S-11 und S-12)

1. `SequenceLogSsiValidator::forget_range(first_seq, last_seq)` in `contextra-mvcc` einführen. `forget_from` bleibt für „alles ab hier“ (Recovery) und wird im Commit-Pfad nicht mehr aufgerufen.
2. Alle Aufrufstellen in `write.rs` (Follower-Timeout, Leader-Cancel, `SingleCommitGuard`, `leader_guard`) umstellen. Der Seq-Bereich des Batches ist dort bekannt (`first_seq` plus Anzahl der Einträge).
3. Test (rot vor dem Fix, schon im heutigen Code reproduzierbar): Einträge A (Seq 5–7) und B (Seq 8–9). `forget_range(5, 7)` lässt B unverändert. Zusätzlich ein Store-Test mit Follower-Timeout und einem späteren Follower, dessen Write-Skew weiterhin erkannt werden muss.

### WP-S3 Poison-Zustandsmaschine und Ergebnistypen

**Zustandsmaschine**

| Ursache | Rollback per Truncate | `recover_from_poison` | Ergebnis für den Commit |
| --- | --- | --- | --- |
| keine (Fehler vor dem Schreiben) | ja | nicht nötig | `NotCommitted` |
| `TornWrite` | ja (`RecoveryTruncate`) | ja, mit CAS am Ende | `NotCommitted`, wenn Truncate und CAS gelingen, sonst `Unknown` |
| `FsyncFailed` | **nein** | Fehler | `DurabilityOutcomeUnknown` |
| `WriteFailed` | nein | Fehler | `DurabilityOutcomeUnknown` |
| `TruncateFailed` | nein | Fehler | `DurabilityOutcomeUnknown` |
| `HmacChainDiverged` | nein | Fehler | `DurabilityOutcomeUnknown` |

**Maßnahmen**

- Alle Sync-Stellen (Flusher `sync_all`, Verzeichnis-fsync, Rewrite, Rotation) laufen über **eine** Funktion `sync_or_poison(what: SyncSite)`. Sie setzt bei Fehler `FsyncFailed` (erste Ursache gewinnt) und synchronisiert nie erneut.
- Zentrale Prüfung `ensure_writable()` am Eingang jedes Mutators. Heute ist die Prüfung verteilt (`enqueue_append_batch_locked`, `try_enqueue_…`, Flusher `Append`, `Truncate`).
- Typisierte Fehler: `WalError::Poisoned { cause }` und `WalError::DurabilityOutcomeUnknown { cause }`. Abbildung auf `ContextraError` genau einmal. Dafür ist eine neue Variante in `contextra-types` nötig (Änderung an einer geteilten Fehlertyp-Definition, daher eigener PR mit Review durch die Types-Maintainer).
- Fehlertext (S-10): „anchor rollback executed“ nur im Fall `NotCommitted`. Bei `Unknown` lautet die Meldung, dass das Ergebnis ungewiss ist und ein Reopen nötig ist.
- Verhalten des `Drop`-Guards (`SingleCommitGuard`, `leader_guard`) bei irreversiblen Ursachen prüfen: Die HMAC-Kette im Speicher darf dort nicht „zurückgerollt“ werden, wenn die Datei in unbekanntem Zustand ist. Das wurde hier nicht neu gelesen und ist Teil der Umsetzungsaufgabe.
- ADR-Notiz (neu anlegen, siehe K-5) zu INV-S3 und INV-S4, weil sich das Fehlerverhalten für Aufrufer ändert.

**Tests**

- `fail_fsync_once` → Handle `Poisoned`, `append` liefert `Poisoned`, `recover_from_poison` liefert Fehler, Reopen liest nur das HMAC-verifizierte Präfix.
- Für jede irreversible Ursache: kein Truncate-Aufruf (Zähler im Fault-VFS), Ergebnis `Unknown`.
- `proptest` mit Zufallsfolgen aus Append, Fehler, Truncate, Recovery gegen ein Referenzmodell (Datei = `Vec<Entry>`, Poison = Enum).

---

## 6. WP-S4 Group-Commit-Entkopplung

**Ziel:** Gruppen entstehen, weil sich während des fsync der vorherigen Gruppe eine Warteschlange bildet, nicht durch das 500-µs-Linger-Fenster (`lsm/config.rs`). Der Leader hält `commit_mutex` nicht mehr über Prepare und fsync (S-9).

**Ehrliche Wirkungsaussage:** Phase 2 bleibt streng seriell (INV-S5). Es gibt **kein** Überlappen von fsyncs. Der Gewinn entsteht, weil SSI-Validierung, Seq-Vergabe und Queue-Aufnahme der nächsten Gruppe während des fsync laufen. Ob der Flusher mehrere `Append`-Kommandos zu einem fsync zusammenfasst, wurde nicht geprüft und beeinflusst die erreichbare Gruppengröße [H].

### 6.1 Ablauf

1. **Eintrittsphase unter `commit_mutex` (kurz, ohne I/O):** SSI-Validierung, Seq-Vergabe, Queue übernehmen oder beitreten, `Ticket` aus dem `CommitOrderGate` ziehen. Danach `commit_mutex` freigeben.
2. **Ausführungsphase unter einem Turn:** Aktives WAL lesen, Prepare, Append plus fsync, Observer, Apply in die Memtable, `advance_visibility`, Follower benachrichtigen. Prepare gehört in den Turn, weil `prepare_batch` die HMAC-Kette bei der Vorbereitung fortschreibt (sonst H1 unten).

### 6.2 Gate

```rust
pub struct CommitOrderGate { state: std::sync::Mutex<GateState>, wake: tokio::sync::Notify }
struct GateState { next_ticket: u64, next_to_run: u64, abandoned: BTreeSet<u64>, failed: Option<GateFailure> }

impl CommitOrderGate {
    pub fn ticket(&self) -> Ticket;                          // in der Eintrittsphase
    pub async fn enter(&self, t: Ticket) -> Result<Turn>;    // wartet, bis next_to_run == t.n
    pub async fn quiesce(&self) -> Quiesced;                 // hält neue Tickets an, wartet auf laufende Turns
}
```

- `enter` erzeugt das `Notified`-Future **vor** dem Zustandscheck (kein verlorenes Wecken) und prüft nach dem Aufwachen `failed`.
- `Drop` für `Ticket` ohne `Turn` markiert die Nummer als `abandoned`, rückt `next_to_run` über Lücken vor und weckt alle.
- `Drop` für `Turn` rückt vor, auch im Fehler- und Panic-Pfad.
- Nach einem irreversiblen WAL-Fehler wechselt der Gate-Zustand auf `Failed { cause }`. Nachfolger brechen mit `DurabilityOutcomeUnknown` ab. Nach einem erfolgreichen Rollback (`TornWrite`) berechnen Nachfolger `prev_hmac` neu, weil Prepare ohnehin im Turn liegt.

### 6.3 Fünf Pflichtinvarianten (Fehlerquellen der naiven Entkopplung)

| ID | Gefahr bei früher Freigabe von `commit_mutex` | Maßnahme |
| --- | --- | --- |
| H1 | Prepare A, Prepare B, Append B, Append A: Dateikette passt nicht zur Reihenfolge, Fehler in A ungültigt B | Prepare im Turn, Turn-Reihenfolge = Ticket-Reihenfolge |
| H2 | `forget_from` von A löscht SSI-Einträge von B (S-11) | `forget_range`, WP-S2b vorher |
| H3 | Rotation oder Purge tauscht WAL und Memtable unter `commit_mutex` und `state.write()`, ein Batch mit Einträgen im alten WAL appliziert danach ins neue Memtable und überlebt den SST-Flush nicht | `quiesce` vor jeder Rotation, jedem Purge und `rollback_to_tx` |
| H4 | Sichtbarkeit per Maximum (S-13): fertigstellende Umordnung macht spätere Batches vor früheren sichtbar | Apply und `advance_visibility` im Turn |
| H5 | Erasure-Gate `up_to` aus `next_seq_no - 1` enthält nicht applizierte Seqs | `up_to` nur unter `quiesce` lesen oder aus der Sichtbarkeitsmarke ableiten |

Die heutige K-15-Logik (`write.rs:~853`, WAL nach Linger neu lesen) wird durch `quiesce` ersetzt, weil zwischen Ticket und Ausführung sonst eine Rotation liegen kann.

### 6.4 Weitere Regeln

- **Cancel-Sicherheit:** Wird der Leader-Future nach dem Ticket abgebrochen, gibt `Drop` den Seq-Bereich über `forget_range` zurück, räumt Intent-Locks auf und gibt das Gate frei. Test: Leader-Task mitten in Phase 2 `abort()`en, der nächste Commit läuft innerhalb 1 s durch, die SSI-Einträge des nächsten Tickets bleiben erhalten.
- **Lock-Ordnung:** `commit_mutex` (Eintritt) → Gate-Turn → `truncate_lock` (Rang 500). Kein Halten von `commit_mutex` beim Warten auf das Gate. Kein `state.read()` über I/O-`await`.
- **Backpressure:** `pending_commit_queue` und `DEFAULT_WAL_QUEUE_CAPACITY` (1 024) bleiben. Zusätzlich eine Obergrenze offener Tickets (Start: 64), sonst wächst der Speicher bei langsamem fsync.
- **`MemoryOnly`** durchläuft dieselben Phasen ohne fsync.
- **Rollout:** Feature-Flag `commit_order_gate`, Default aus, bis Crash-, Loom- und Property-Tests grün sind. Ein Release im Parallelbetrieb beider Pfade.

### 6.5 Abnahme

| Test | Erwartung |
| --- | --- |
| `test_group_commit_leader_releases_commit_mutex_during_disk_io` (heute laut Bericht in 4/4 Modi rot) | grün: zweiter Commit erhält Seq, während der fsync des ersten per Latch blockiert |
| `rollback_of_a_keeps_ssi_keys_of_b` | grün (H2) |
| `rotation_waits_for_inflight_batch` | Rotation wartet auf den Turn, nach Freigabe ist jeder bestätigte Commit nach Neustart vorhanden (H3) |
| `erasure_gate_up_to_covers_only_applied` | grün (H5) |
| Loom-Modell des Gates (Ticket, Enter, Drop, Quiesce, Abandon) | keine Verklemmung, Sichtbarkeit monoton |
| Crash-Test: Kill zwischen Append und Apply | Reopen: alle fsync-bestätigten Commits sichtbar, kein Commit mit Lücke |
| Alle bestehenden `crash_*`-Binaries (ca. 140 laut Bericht) einmal komplett | grün vor Merge |
| `wal_bench`, Fenster 0 µs, 8 Produzenten | mittlere Gruppengröße > 1,5 [H] |

Den Durchsatzfaktor nicht als Ziel festschreiben: Die Berichtswerte (ca. 7 700 Commits/s) stammen aus einem Lauf mit Swap und CV 45 % und sind nicht belastbar.

---

## 7. WP-S5 Store-Leistung: erst messen

Die Aussage „19,6× langsamer als `redb`“ ist nicht belastbar, solange beide Benches nicht auf demselben Medium laufen (die Probe misst 4,6–5,0 ms je fsync, `redb` angeblich 0,56 ms je Transaktion).

1. Beide Benches auf demselben `BENCH_DATA_DIR`, gleiche Parameter.
2. fsync-Anzahl je Commit zählen (`strace -f -T -e trace=fsync,fdatasync -o <datei>`, `LC_ALL=C`). Ziel: 1 je Commit für das WAL.
3. Erst danach: Manifest- und Verzeichnis-fsync nur bei Strukturänderung, Prepare-Kosten bündeln.
4. `LsmStorage::new` (≈ 280 ms) aus der Messschleife von `lsm_concurrency_bench` nehmen.

---

## 8. Teststrategie und Definition of Done

**Strategie**

- Deterministisch statt zeitbasiert: `Latch`/`Barrier` statt `sleep`, `tokio::time::pause()` für Zeit, Fehler nur über `WalFaults`.
- Vier Modi bleiben (`par`, `t1`, `t2n`, `par` wiederholt). Zusätzlich `cargo nextest` mit Prozess-Isolation als Gegenprobe. Ein Test, der nur isoliert grün ist, bleibt ein Befund.
- `trybuild` für den Guard-Typ, `proptest` für WAL-Rollback und SSI-Bereichsrollback, `loom` für das Gate. Die vorhandenen Loom-Targets laufen laut Bericht nie. Sie bekommen einen nächtlichen Job mit `RUSTFLAGS="--cfg loom"`.

**Definition of Done (Store)**

1. `stress__store`: 240 Unit-Tests und alle Integrationsbinaries laufen in allen vier Modi durch, 0 Hänger.
2. `rg 'static .*Atomic' crates/contextra-store/src/wal` zeigt nur reine Zähler.
3. Kein `unwrap`/`expect` in neuem Produktionscode (der Crate hat laut Repo `deny`-Lints dafür). `unsafe` nur mit `SAFETY:`.
4. Alle Invarianten INV-S1 bis INV-S8 haben mindestens einen Test, der ohne den jeweiligen Fix rot ist.
5. ADR (neu) für Poison-/Outcome-Semantik und, bei Aktivierung des Flags, für das Gate; `lsm/lock_order.rs` und `CLAUDE.md` sind aktualisiert.

---

## 9. Risiken

| Risiko | Wirkung | Gegenmaßnahme |
| --- | --- | --- |
| `RecoveryTruncate` öffnet eine Umgehung der Poison-Sperre | Schreiben auf vergiftetes WAL | Befehl nur aus `recover_from_poison_locked`, nur für `TornWrite`, CAS am Ende, Test je irreversibler Ursache |
| Gate verletzt Sichtbarkeits- oder HMAC-Reihenfolge | Lücken oder Datenverlust nach Crash | Feature-Flag, Crash- und Loom-Tests vor Aktivierung, Parallelbetrieb |
| `quiesce` blockiert Rotation oder Purge dauerhaft | Hänger bei langsamem fsync | Timeout mit Fehler, Metrik für Turn-Dauer |
| Neue Fehlervariante in `contextra-types` | API-Änderung für Aufrufer | Eigener PR, Migration der Match-Stellen, Changelog |
| Messwerte aus verrauschtem Lauf | falsche Prioritäten | Zielwerte als Hypothesen, Neumessung vor und nach jedem Paket |

**Offene Punkte**

1. Fasst der Flusher mehrere `Append`-Kommandos zu einem fsync zusammen? (beeinflusst die Gruppengröße in WP-S4)
2. Wie verhält sich der `Drop`-Guard des Commit-Pfads bei irreversiblen Ursachen genau? (WP-S3, nicht neu gelesen)
3. Wo liegt ADR-002 tatsächlich, oder ist die Referenz veraltet? (im Repo nicht auffindbar)
