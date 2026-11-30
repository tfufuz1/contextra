# Contextra – Implementierungsspezifikation zur Stabilisierung (Repo-verifiziert)

Nov 30, 2026 · @fredd

## 1. Ziel, Scope und Priorisierung

Ziel ist ein Workspace, in dem `cargo nextest run --workspace` und der Bench-Runner deterministisch durchlaufen und Messwerte belastbar sind. Diese Spezifikation wurde gegen den geklonten Stand (HEAD `120e873`, Vorgänger `c7189b8`) geprüft; Zeilenangaben stammen aus dem Code, nicht aus den Messberichten.

Kernaussage: Der WAL-Self-Deadlock ist im Code bestätigt und blockiert \~140 Integrationsbinaries. Er hat Vorrang vor jeder Performance-Arbeit, weil ohne ihn keine Store-Aussage belastbar ist.

| Prio | Thema | Pakete | Abnahme in einem Satz |
| --- | --- | --- | --- |
| P0 | WAL-Deadlock, globale Fault-Statics, Schlüssel in Git | WP-1A, WP-1, WP-7 | `stress__store` erreicht alle Binaries, 0 Hänger in 4 Modi |
| P0 | Messvalidität (Einheiten, Gate, Locale, Swap) | WP-4, WP-6 | Ein sauberer Lauf ohne Swap, jeder Schritt mit Timeout |
| P1 | Group-Commit, Poison-Semantik, Löschgarantie | WP-2, WP-3, WP-12 | Gruppengröße > 1 ohne Linger-Abhängigkeit, 3 Rotfälle grün |
| P1 | Graph-Mutation O(E·(N+E)) | WP-13 | Einfügen skaliert ≤ O(n log n), 100k ohne OOM |
| P2 | Vector-Public-API, deutscher Analyzer, Store-Durchsatz | WP-14, WP-15, WP-16 | API ≤ 1,2× der besten internen Kernel |
| P3 | fmt, Clippy, Panics, Dependencies, Doku | WP-8 bis WP-11 | Clippy 0 Fehler, `cargo deny` grün |

**Nicht-Ziele:** keine Änderung des Wire-/Dateiformats des WAL, keine neuen Features, kein Austausch von `tokio`. Jede Änderung an Durability-Semantik braucht eine ADR-Notiz (ADR-002 wird referenziert, existiert laut Messbericht in `docs/`).

**Arbeitsregeln für alle Pakete:** ein PR je Paket, jeder PR enthält einen Test, der ohne den Fix rot ist; `unsafe` nur mit `SAFETY:`-Kommentar; kein `unwrap`/`expect` in neuem Produktionscode.

## 2. Repo-Verifikation der Befunde

Alle zehn in der Tabelle geprüften Befunde bestätigen sich im Code; bei Vector liefert der Code eine genauere Ursache als der Messbericht (siehe Tabelle, letzte Zeile).

| Befund | Beleg im Repo | Konsequenz |
| --- | --- | --- |
| Self-Deadlock Single-Commit | `lsm/ops/write.rs:534` hält `truncate_lock`, ruft dann `wal.truncate()` (`wal/io.rs:862` sperrt erneut); `tokio::sync::Mutex` ist nicht reentrant | WP-1A |
| Gleicher Fehler im Group-Commit | `lsm/group_commit.rs:15-32`: `truncate_guard` wird als Parameter gehalten, `wal.truncate()` und `recover_from_poison()` sperren erneut | WP-1A |
| Dritter Pfad | `recover_from_poison` (`wal/mod.rs:986`) setzt `poison_state` auf 0, **bevor** `truncate` läuft, und ruft `truncate` ohne Guard-Nachweis auf | WP-1A |
| Guard ist untypisiert | `append_batch_locked(…, &MutexGuard<'_, ()>)` (`wal/io.rs:~660`) prüft nicht, zu welchem `Wal` der Guard gehört | `TruncateGuard<'a>` |
| 7 globale Statics | `wal/mod.rs:346-359` (6 Stück, 3 davon hinter `fault-injection`) und `wal/flusher.rs:14` (`FAIL_SYNC_ONCE`); `FAIL_APPEND_FOR_TX`, `DELAY_*` sind **nicht** feature-gated | WP-1 |
| Commit-Mutex über I/O | `write.rs:~829-969`: `commit_mutex` (Z. 829) bleibt bis `drop(commit_lock)` am Ende gehalten, inkl. `prepare_batch` und Append mit fsync | WP-2 |
| Graph-Deep-Clone | `graph/src/csr/inner/mod.rs:~170`: `Drop for InnerWriteGuard` führt `arc_swap.store(Arc::new((*self.guard).clone()))` bei **jeder** Mutation aus | WP-13 |
| Einheitenfehler Probe | `testkit/src/bench_support.rs:~79`: `elapsed().as_secs_f64() * 1_000.0` (ms), Ergebnis heißt `median_us`, Schwelle `MIN_FSYNC_MEDIAN_MICROS = 20.0` | WP-6 |
| Compilefehler Bench | `vector/src/compat/ids.rs` implementiert nur `TryFrom<local::DocId> for contextra_types::DocId`; das Bench nutzt `From` | WP-8 |
| Vector-API langsam | `vector/src/distance.rs:~221`: `ScalarKernel::cosine_distance` nutzt **einen** f32-Akkumulator je Summe (dot, norm\_a, norm\_b) in einer Schleife; die öffentlichen Funktionen (`:~527ff`) delegieren ausschließlich an `ScalarKernel`, **nicht** an die SIMD-Kernel | WP-14 |

Zur Vector-Zeile: Ein einzelner f32-Akkumulator verhindert die Auto-Vektorisierung, weil Rust Gleitkomma-Addition nicht umordnen darf. Das erklärt 2,8–3,3× gegenüber dem Skalar-Referenzbench besser als „Wrapper-Overhead“; der Bench-Wrapper `compute_distance_no_nan_scan` ist daher kein Hinweis auf zusätzliche Kosten durch Validierung allein.

**Nicht verifiziert** (in der Sandbox ist kein \`cargo\` installiert, daher wurde nichts kompiliert oder ausgeführt; alle Aussagen beruhen auf Code-Lektüre): die absoluten Messwerte, die Lauf-Logs (`evidence/` im Repo vorhanden, nicht ausgewertet), und die Testfälle der Engine-Rotfälle im Detail. Diese Spezifikation formuliert dafür Abnahmetests statt Zahlenversprechen.

## 3. WP-0, WP-4, WP-6: Hypothesen-Check, Test-Runner, Mess-Tooling

Diese drei Pakete kommen zuerst, weil sie jede spätere Aussage prüfbar machen. WP-0 dauert ca. einen Tag, WP-4 und WP-6 je 1–2 Tage.

### WP-0 Hypothesen-Check (vor jedem Fix)

1. Test `test_lsm_commit_append_failure_restores_hmac` einzeln mit `timeout 60 cargo test -p contextra-store --lib -- --exact <pfad> --test-threads=1`; erwartet: Hänger. Mit `gdb -p <pid> -batch -ex 'thread apply all bt'` die Stacks sichern (Beleg: zwei Frames in `Mutex::lock` unter `Wal::truncate`).
2. `H-A` (Deadlock) gilt als bewiesen, wenn der Stack `truncate_lock` zweimal im selben Task zeigt. `H-B` (globale Statics) gilt als bewiesen, wenn `test_fault_injection_recover_from_poison` allein grün, aber im Paket parallel rot ist (`cargo nextest run -E 'test(poison)'` gegen vollen Lauf).
3. Ergebnis als Tabelle in `docs/audit/wp0-hypothesen.md` ablegen: Test, Modus, Hypothese, Beleg. Tests, die weder H-A noch H-B erklären, bekommen ein eigenes Ticket (kandidat: `test_blocking_pool_load_triggers_pressure`, plausibel Timing-abhängig).

### WP-4 Test-Runner

- `cargo nextest` mit Profil `ci` in `.config/nextest.toml`: `slow-timeout = { period = "30s", terminate-after = 4 }`, `retries = 0`, Prozess-Isolation je Test. Das beseitigt die Cross-Test-Wirkung der Statics schon vor WP-1 und ist damit bewusst nur Übergangsschutz.
- Runner (`tools/contextra_bench_all.py`): jeder Schritt läuft mit hartem Timeout und Prozessgruppen-Kill (`start_new_session=True`, `os.killpg`); `TEST_TIMEOUT = 3600` bleibt nur als Obergrenze, je Schritt kommt ein eigener Wert aus einer Tabelle.
- Ein `rc != 0` eines Vorstufen-Prozesses darf **nie** ausgewertet werden (siehe `make_fsync_check`): zuerst `if proc.returncode != 0: return Step.fail(...)`.
- Builds bündeln: ein `cargo build --workspace --benches --tests` statt 32 Einzelaufrufe (Messlauf zeigt 34,5 min Build-Zeit); gemeinsames `CARGO_TARGET_DIR`.
- `harness = false`-Benches (`acorn_vs_post_filter`, `overfetch_selectivity`) bekommen im Runner **keine** Criterion-Flags; Profil-Flags werden pro Target in einer Map `CRITERION_TARGETS` ausgegeben.
- `stress__db`: Feature `experimental-diskann` im Aufruf setzen oder das Target `diskann_collection_fallback` per `required-features` ausschließen (letzteres bevorzugt).

### WP-6 Mess-Gate und Fsync-Probe

Regel: Eine Messung gilt nur, wenn das Gate sie freigibt; ein Gate darf aber nicht den Lauf unbemerkt zu 100 % blockieren.

- `bench_support.rs`: Einheit korrigieren und typisieren. `latencies.push(start.elapsed().as_secs_f64() * 1_000_000.0)` und Rückgabewert als `Duration` (Median), Vergleich gegen `Duration::from_micros(20)`. Test: synthetische Dauer 14,6 ms muss **bestanden** werden, 5 µs abgelehnt.
- Python-Probe und Rust-Probe müssen auf demselben Pfad messen; Runner übergibt `BENCH_DATA_DIR` an beide und vergleicht beide Mediane (Abweichung > Faktor 3 = Warnung im Report).
- `strace -c`: mit `LC_ALL=C` starten, Spalten mit `strace -f -T -e trace=fsync,fdatasync -o <datei>` auswerten statt Tabellen-Regex; Parser akzeptiert `,` und `.`.
- Swap-Gate: bei aktivem Swap > 0 MiB **Preflight-Abbruch vor dem Build** (nicht nach 30 min), mit Kommando-Hinweis `swapoff -a` (nur nach Rückfrage, Host-Eingriff) und Exit-Code ≠ 0. Last-Gate (Load > Kerne/2) analog.
- `results.json`: Feld `abbruchgrund` pflichtig; PENDING nur mit Grund. Datum und Commit stempeln, bei `dirty: true` Patch nach `evidence/…/dirty.patch` ablegen.
- Auswertung: Median der Lauf-Mediane als einziger Aggregationswert in Bericht und Anhang; CV und M/Md beide ausweisen; Messwerte mit CV > 30 % werden als „nicht belastbar“ markiert und nur für Faktoren > 10× zitiert.
- Statisches Retrieval-Fixture (`harness/synthetic`): Zeitstempel zur Laufzeit setzen, `total_queries` ≥ 100, Reranking-Szenario mit realen Eingaben oder aus dem Bericht entfernen.

**Abnahme:** Runner-Selbsttest (`tools/tests/`) mit gefaktem `rc=101`-Prozess, deutscher `strace`-Ausgabe und Swap-Fake; alle drei müssen mit klarer Meldung enden.

## 4. WP-1A, WP-1, WP-3: WAL-Deadlock, Fault-Injection, Poison-Härtung

Der Fix besteht darin, das Lock-Wissen in den Typ zu legen: Wer `truncate_lock` hält, besitzt einen `TruncateGuard` und ruft nur noch `*_locked`-Varianten auf. Dann ist ein doppeltes Locken nicht mehr kompilierbar.

### WP-1A Deadlock-Fix mit Zeugentyp

Zusätzlicher Befund aus dem Code: Der Flusher weist `Truncate` bei vergiftetem Handle ab (`wal/flusher.rs:480-484`). Selbst ohne Deadlock würde das Aufräumen nach einem Torn-Write-Fehler also scheitern, und `recover_from_poison` (`wal/mod.rs:986`) umgeht das nur durch das vorübergehende Zurücksetzen von `poison_state` auf 0. In diesem Fenster akzeptiert das Handle fremde Appends.

```rust
/// Beweis, dass `truncate_lock` genau dieses WAL gesperrt ist.
pub struct TruncateGuard {
    wal_id: WalId,                          // u64 aus statischem Zähler, nur Identität
    _guard: tokio::sync::OwnedMutexGuard<()>, // via Arc::clone(&truncate_lock).lock_owned()
}

impl Wal {
    pub async fn lock_truncate(&self) -> TruncateGuard;

    // Öffentliche, selbst sperrende Varianten bleiben für externe Aufrufer:
    pub async fn truncate(&self, off: u64, hmac: [u8; 32]) -> Result<()> {
        let g = self.lock_truncate().await;
        self.truncate_locked(&g, off, hmac).await
    }
    pub async fn truncate_locked(&self, g: &TruncateGuard, off: u64, hmac: [u8; 32]) -> Result<()>;
    pub async fn append_batch_locked(&self, b: PreparedBatch, g: &TruncateGuard) -> Result<()>;
    pub async fn recover_from_poison_locked(&self, g: &TruncateGuard) -> Result<()>;
}
// jede *_locked-Funktion beginnt mit: debug_assert + Result-Fehler, wenn g.wal_id != self.wal_id
```

**Änderungen im Detail**

1. `Wal::new`/`open`-Varianten (`wal/mod.rs:658, 803, 1065`) vergeben `wal_id`; `rotate_and_seal` ändert sie nicht.
2. `lsm/ops/write.rs:534-558` und `lsm/group_commit.rs:15-45`: `truncate_guard` wird als `TruncateGuard` geführt; Fehlerpfad ruft `wal.truncate_locked(&g, …)` und `wal.recover_from_poison_locked(&g)`.
3. Neuer Flusher-Befehl `WalCommand::RecoveryTruncate`, der **nur** von `recover_from_poison_locked` gesendet wird und die Poison-Prüfung (Z. 480-484) bewusst überspringt. `poison_state` wird nicht mehr vorab auf 0 gesetzt; erst nach erfolgreichem Truncate: `compare_exchange(TornWrite, 0)`. Schlägt dieser CAS fehl (andere Ursache zwischenzeitlich), bleibt das Handle vergiftet und die Funktion liefert einen Fehler.
4. **Irreversible Ursachen** (`FsyncFailed`, `WriteFailed`, `TruncateFailed`, `HmacChainDiverged`): kein Truncate-Versuch. Der Fehlerpfad entscheidet über `wal.poison_cause()`: `None`/`TornWrite` → Rollback per Truncate; sonst Fehler `DurabilityOutcomeUnknown` hochreichen (WP-3). Das entspricht SPEC §12.1/INV-FSYNC-1: nach einem fehlgeschlagenen fsync ist der Zustand der Seiten unbekannt.
5. `lsm/ops/compaction.rs:249` und `erasure/purge_lsm.rs:521` (halten `truncate_lock` für mehrere WALs) auf `lock_truncate()` umstellen; Reihenfolge der Locks nach `wal_id` aufsteigend sortieren, sonst droht ein Lock-Zyklus bei zwei WALs. `lock_order.rs` (Rang 500) um diese Regel ergänzen.

**Abnahme:** `test_lsm_commit_append_failure_restores_hmac` läuft in < 5 s in allen vier Modi; Compile-fail-Test (`trybuild`), dass `truncate_locked` ohne Guard oder mit Guard eines anderen WAL nicht kompiliert bzw. mit Fehler endet; neuer Test: Append-Fehler im Group-Commit mit 8 Followern, alle erhalten `Err`, WAL-Datei wird auf `start_offset` zurückgeführt.

### WP-1 Instanzgebundene Fault-Injection

Sieben prozessglobale Statics beeinflussen sich in parallelen Tests: `FAIL_APPEND_FOR_TX`, `DELAY_APPEND_FOR_TX`, `DELAY_APPEND_MS`, `FAIL_TRUNCATE_ONCE`, `FAIL_APPEND_AFTER_PARTIAL_BYTES`, `FAIL_APPEND_PARTIAL_ONCE` (alle `wal/mod.rs`) und `FAIL_SYNC_ONCE` (`wal/flusher.rs:14`). Die drei erstgenannten sind **nicht** hinter `fault-injection` gegated und liegen damit auch im Release-Binary.

```rust
#[cfg(any(test, feature = "fault-injection"))]
#[derive(Clone, Default)]
pub struct WalFaults(Arc<FaultState>);

#[cfg(any(test, feature = "fault-injection"))]
impl WalFaults {
    pub fn fail_append_for_tx(&self, tx: TxId) -> FaultGuard;      // RAII: Drop setzt zurück
    pub fn fail_fsync_once(&self) -> FaultGuard;
    pub fn torn_write_after(&self, bytes: u64) -> FaultGuard;
    pub fn delay_append(&self, tx: TxId) -> (FaultGuard, Latch);    // Latch statt sleep
}
```

- `Wal` und `Flusher` halten `faults: WalFaults`; im Release-Build ist das Feld ein ZST (`()`), Aufrufe sind `#[inline(always)]`-No-ops. Damit verschwinden die Fault-Pfade aus dem Produktionscode.
- `Latch` ist ein `tokio::sync::Notify`/`Barrier`-Paar: Test ruft `latch.wait_reached().await` und `latch.release()`. Alle `tokio::time::sleep`-Synchronisationen in `lsm/tests/commit_tests.rs` und `wal/tests/flusher_tests.rs` entfallen.
- Zugriff über `LsmStorage::wal_faults()`; `#[cfg(feature)]` bleibt nur an der Konstruktion.
- Migrationsreihenfolge: (a) Typ einführen, (b) Tests Datei für Datei umstellen, (c) Statics löschen. Ein Clippy-Lint `disallowed_statics` (via `clippy.toml`) oder ein `grep`-Gate in CI verbietet neue `pub static … Atomic` in `contextra-store`.

**Abnahme:** `rg 'static .*Atomic' crates/contextra-store/src/wal` liefert 0 Treffer (außer `WAL_SEAL_COUNTER`, `wal_id`-Zähler); die fünf roten Tests laufen in `par`, `t1`, `t2n` identisch grün, 20 Wiederholungen mit `--test-threads=16`.

### WP-3 Fsync-/Poison-Härtung

- Alle Sync-Stellen (flusher: `sync_all`, Verzeichnis-fsync, Rewrite, Rotation) laufen über **eine** Funktion `sync_or_poison(&self, what: SyncSite) -> Result<()>`, die bei Fehler `FsyncFailed` setzt (CAS, erste Ursache gewinnt) und nie erneut synchronisiert (kein Retry nach fsync-Fehler).
- Nach Poison sind Schreiben, Append, Rewrite, Rotation verboten: zentrale Prüfung `ensure_writable()` am Eingang jedes Mutators, nicht verteilt in drei Funktionen (`enqueue_append_batch_locked`, `try_enqueue_…`, Flusher `Append`, `Truncate`).
- Typsichere Fehler statt `ContextraError::Storage(String)`: `WalError::Poisoned { cause }` und `WalError::DurabilityOutcomeUnknown { cause }`; Abbildung auf `ContextraError` genau einmal. Aufrufer dürfen **nicht** wiederholen; Commit-API dokumentiert, dass bei `DurabilityOutcomeUnknown` die Transaktion weder als committed noch als aborted gilt und ein Reopen mit Recovery nötig ist.
- Test: Fault-Injection `fail_fsync_once` → Handle poisoned, `append` liefert `Poisoned`, `recover_from_poison` liefert Fehler, Reopen liest nur das HMAC-verifizierte Präfix.

## 5. WP-2: Group-Commit-Entkopplung

Ziel: Gruppenbildung hängt nicht mehr vom 500-µs-Linger-Fenster (`lsm/config.rs:174`) ab, weil der Leader `commit_mutex` nicht mehr über Prepare und fsync hält. WP-2 beginnt erst nach WP-1A und WP-1, weil Fehlerpfade und Tests sonst nicht verlässlich sind. Risiko: hoch, da Sichtbarkeits- und SSI-Invarianten berührt werden.

**Ist-Ablauf** (`lsm/ops/write.rs`): Linger → `commit_mutex` sperren → Queue übernehmen → `prepare_batch` → `truncate_lock` → Append + fsync → Observer → Apply in Memtable + `advance_visibility` → Follower benachrichtigen → `drop(commit_lock)`. Während fsync (typisch 5 ms auf NVMe laut Python-Probe) kann kein zweiter Leader einsteigen und keine neue Seq vergeben werden.

**Soll-Ablauf** in zwei Phasen:

1. **Eintrittsphase unter `commit_mutex` (kurz, ohne I/O):** SSI-Validierung, Seq-Vergabe, Queue übernehmen, Ticket `CommitTicket { seq_range, epoch }` aus dem `CommitOrderGate` ziehen. Danach `commit_mutex` freigeben.
2. **Ausführungsphase in Ticket-Reihenfolge:** Prepare, Append + fsync, Apply, `advance_visibility`. Die Reihenfolge erzwingt das `CommitOrderGate`, damit Sichtbarkeit streng nach Seq steigt (keine Lücken für Leser) und die HMAC-Kette linear bleibt.

```rust
pub struct CommitOrderGate { next: AtomicU64, waiters: Mutex<BTreeMap<u64, oneshot::Sender<()>>> }

impl CommitOrderGate {
    pub fn ticket(&self) -> Ticket;                  // in Eintrittsphase, vergibt fortlaufende Nummer
    pub async fn enter(&self, t: &Ticket) -> Turn;   // wartet, bis alle kleineren Tickets Turn gedroppt haben
}
// Drop von Ticket OHNE Turn (Future abgebrochen) gibt die Nummer frei und weckt den Nachfolger;
// Drop von Turn rückt `next` vor, auch im Fehler- und Panic-Pfad.
```

**Pflichtregeln**

- **Cancel-Sicherheit:** Wird der Leader-Future abgebrochen, nachdem das Ticket gezogen wurde, muss `Drop` den Seq-Bereich zurückgeben (`forget_range` im SSI-Log; bestehende Hilfe `seq_val.forget_from(first_seq)` in `SingleCommitGuard`, `write.rs:~515`) und das Gate freigeben. Sonst blockiert ein Abbruch alle Folgenden. Test: Leader-Task mitten in Phase 2 `abort()`en, nächster Commit läuft innerhalb 1 s durch.
- **Fehlerpropagation:** Schlägt Append fehl, erhalten alle Follower dieser Gruppe denselben Fehler; Folgegruppen, deren Tickets bereits vergeben sind, **dürfen nicht** auf einer divergierten HMAC-Kette aufbauen. Der Gate-Zustand wechselt auf `Failed { cause }`, Nachfolger prüfen ihn nach `enter()` und brechen mit demselben Fehler ab (für irreversible Poison-Ursachen) bzw. berechnen `prev_hmac` neu (nach erfolgreichem Rollback, TornWrite).
- **`quiesce`-Barriere:** WAL-Rotation (`rotate_and_seal`), Compaction-Truncate (`compaction.rs:~249`), Purge (`erasure/purge_lsm.rs:~521`) und Manifest-Wechsel rufen vor ihrem kritischen Abschnitt `gate.quiesce().await` auf: neue Tickets werden angehalten, vergebene Turns laufen aus, erst dann wird `storage.wal` ausgetauscht. Der heutige Code liest `active_wal` nach Linger neu (K-15, `write.rs:~852`); dieser Mechanismus wird durch die Barriere ersetzt, weil zwischen Ticket und Ausführung sonst eine Rotation liegen kann.
- **Lock-Ordnung** (`lock_order.rs`): `commit_mutex` (Eintritt) → Gate-Turn → `truncate_lock` (Rang 500). Kein Halten von `commit_mutex` beim Warten auf das Gate. Kein `state.read()` über `await` von I/O.
- **Backpressure:** `pending_commit_queue` und `WAL_QUEUE_CAPACITY` (1 024) bleiben; zusätzlich Obergrenze offener Tickets (z. B. 64), sonst wächst der Speicher bei langsamem fsync unbegrenzt.
- **Durability-Modus `MemoryOnly`** durchläuft dieselben Phasen ohne fsync, damit Tests denselben Pfad prüfen.

**Abnahme** (Bench und Test):

| Test | Erwartung |
| --- | --- |
| `test_group_commit_leader_releases_commit_mutex_during_disk_io` (heute rot in 4/4 Modi) | grün; zweiter Commit erhält Seq, während fsync des ersten per Latch blockiert ist |
| Loom-Modell Gate (Ticket, Enter, Drop, Quiesce) | keine Verklemmung, Sichtbarkeit monoton in 100 000 Interleavings |
| Crash-Test: Kill zwischen Append und Apply | Reopen: alle fsync-bestätigten Commits sichtbar, kein Commit mit Lücke |
| `wal_bench` mit Fenster 0 µs, 8 Produzenten | Gruppengröße im Mittel > 1,5; Durchsatz ≥ heutiger Wert × 1,5 (Messung im sauberen Lauf, Basis vor WP-2 neu messen) |

Den letzten Zielwert bewusst als Hypothese führen: Der Bericht (`window_0us_producers_8`, ca. 7 700 Commits/s) ist wegen Swap und Last mit CV 45 % nicht belastbar.

## 6. Performance-Pakete WP-13 bis WP-16

Reihenfolge nach Hebel: Graph (Größenordnungen), Vector-API (Faktor 3, kleiner Eingriff), Store-Messung vor Store-Optimierung, Text zuletzt. Jedes Paket beginnt mit einer Messung im sauberen Lauf (WP-6), weil die Berichtswerte bei Swap nur für Faktoren > 10× und Skalierungsordnungen taugen.

### WP-13 Graph: Schreibpfad von O(E·(N+E)) auf amortisiert O(1) je Kante

**Ursache (Code):** `Drop for InnerWriteGuard` klont bei jeder Mutation das gesamte `GraphInner` (`csr/inner/mod.rs:~170`): `id_map`, `entities`, `offsets`/`targets`/`weights`, vier Validity-Vektoren, `doc_to_edges`, alle `staged_*`- und `pending_edges`-Maps. 23 Aufrufstellen von `inner_write()` im Crate. Messung: 17,5 s für 15 000 Kanten, Skalierungsexponent ≈ 2,4.

**Entwurf:** Trennung in unveränderliche Basis und kleines Delta.

```rust
pub struct GraphSnapshot {
    base: Arc<CsrBase>,      // offsets, targets, weights, validity, out_weight_sums, id_map, entities
    delta: Arc<GraphDelta>,  // pending_edges, neue Entities, Löschmarken; klein, wird je Mutation geklont
}
```

- Lesepfad: Basis und Delta gemeinsam traversieren (das `pending`-Muster existiert bereits: `bfs_2hop_with_pending`, 90–280 ns, bleibt unverändert).
- Schreibpfad: `inner_write()` hält `Mutex<GraphDelta>`; `Drop` publiziert nur `Arc::new(delta.clone())`. Kosten O(|Delta|), begrenzt durch die Schwelle unten.
- **Compaction** (`merge_delta`): bei `|Delta| > max(1 024, E/16)` oder explizit nach einem Bulk-Load wird eine neue `CsrBase` im Hintergrund gebaut (O(E)) und atomar ausgetauscht; währenddessen laufende Schreibvorgänge landen im neuen Delta. Amortisiert O(1)–O(log) je Kante.
- `staged_*`-Maps gehören nicht in den publizierten Snapshot (Leser sehen nur committeten Zustand); sie wandern in einen reinen Writer-Zustand ohne Clone.
- Alternative bei Zeitdruck (Stufe 1, 1–2 Tage): `inner_write_batch(|g| …)`, das genau einmal publiziert; Aufrufer mit Schleifen (Bulk-Insert, Commit eines TX) umstellen. Beseitigt nur den Faktor der Batchlänge und ist für Einzel-Inserts unwirksam, daher nur Zwischenschritt.

**Abnahme:** `binary_edge_insert` 5 000/15 000: Zeitverhältnis ≤ 4,5× bei 5× Daten (heute 48×); Property-Test (`proptest`): beliebige Folge aus Insert/Delete/Compaction liefert dasselbe Leseergebnis wie das heutige Modell; `scale_100k_smoke` und `harness_scale__100000` ohne SIGKILL bei ≤ 4 GiB RSS.

### WP-14 Vector: öffentliche Distanz-API auf SIMD-Kernel

**Ursache (Code):** `distance.rs:~527ff` delegiert `cosine_distance`, `dot_product_distance`, `euclidean_distance` und `compute_distance` an `ScalarKernel`, dessen Schleifen (`:~221`) mit je einem f32-Akkumulator arbeiten. Strikte Gleitkomma-Reihenfolge verhindert Vektorisierung; `contextra-simd` liegt dagegen bei 2–5× über Auto-Vektorisierung.

- Die öffentlichen Funktionen rufen `contextra_simd` über einen zur Laufzeit gewählten Kernel (`is_x86_feature_detected!`, einmal in `OnceLock<fn>` aufgelöst, kein Branch je Aufruf); `ScalarKernel` bleibt Fallback und Referenz.
- Dimensionsprüfung bleibt (`Err` bei ungleicher Länge), NaN-/Inf-Scan nur im „untrusted“-Pfad (`compute_distance`); die `_trusted`-Varianten nutzen ihn nicht. Dokumentiere den Unterschied in den Rustdocs.
- Reihenfolge der Summation ändert sich, damit sind Ergebnisse nicht mehr bitgleich zum Skalar. Tests vergleichen mit relativer Toleranz 1e-5 und mit `proptest` über Dimensionen 1–4 097 (Tail-Behandlung).
- Skalarvariante bekommt 4 Akkumulatoren (`chunks_exact(4)`), damit auch der Fallback ohne SIMD-Feature schneller wird.

**Abnahme:** `distance_bench` (1 536 d): `cosine_distance` ≤ 1,2× `cosine_f32_own_simd`; Ergebnisse gegen Skalarreferenz innerhalb Toleranz; Miri/ASan-Lauf für die `simd`-Aufrufstellen (siehe WP-9). Zusatz: `acorn_vs_post_filter` und `overfetch_selectivity` im Runner ohne Criterion-Flags (WP-4) und `filtered_search_selectivity_bench` auf `try_from(...)?` (WP-8).

### WP-15 Text: deutscher Analyzer

Der Faktor 6–48× zum englischen Analyzer ist bei CV bis 71 % nur als Größenordnung belegt. Daher zuerst Profil, dann Fix:

1. Flamegraph (`cargo flamegraph --bench text_bench -- analyzer_pipeline_short_de`) und Allokationszähler (`dhat`) für DE und EN.
2. Prüfhypothesen in dieser Reihenfolge: (a) Wörterbücher/Stopwortlisten (`morphology/stopwords.rs`) werden je Aufruf aufgebaut statt einmal in `OnceLock`; (b) Compound-Splitting (`compound_splitter.rs`) erzeugt je Token mehrere `String`/`Vec`; (c) Unicode-Normalisierung je Token statt je Text.
3. Fix an der gemessenen Stelle; Ziel: DE ≤ 5× EN für kurze Texte (Erwartung: Compound-Splitting ist inhärent teurer). Kein Qualitätsverlust: Golden-Tests für Tokenisierung/Stemming vor und nach der Änderung identisch.

### WP-16 Store: erst messen, dann optimieren

Sequentielles Schreiben ist laut Bericht 19,6× und gemischte Last 29,7× langsamer als `redb`, Random-Read gleichauf. Dem Bericht widerspricht eine Plausibilitätsprüfung: `redb` braucht 0,56 ms je 100-Put-Transaktion bei `Durability::Immediate`, während die Python-Probe 4,6–5,0 ms je fsync misst. Beide können nicht auf demselben Medium gemessen haben.

1. **Vergleichbarkeit herstellen:** beide Benches auf `BENCH_DATA_DIR` (ext4/NVMe), identische Parameter; `strace -f -c -e trace=fsync,fdatasync` je Transaktion zählt fsyncs (Ziel: 1 je Commit für WAL, nicht 2–3).
2. Erst wenn die Lücke danach bleibt: Fsync-Anzahl senken (Manifest-/Verzeichnis-fsync nur bei Strukturänderung), Group-Commit (WP-2) nutzen, Prepare-Kosten (`WAL_Encryption/batch_preparation`, 0,6–2,1 ms bei 8–128 Ops, auf `spawn_blocking` laufend) auf Batch-Ebene bündeln.
3. `lsm_concurrency_bench`: `LsmStorage::new` (≈ 280 ms) aus der Messschleife nehmen (`iter_batched` mit Setup außerhalb); der heutige Wert misst nur Fixkosten. `LSM_Compaction_Extreme_Load` (75 s je Iteration) in eine nur nachts laufende Gruppe verschieben.
4. Range-Scan (6,4× langsamer): Block-Cache-Readahead und Iterator-Allokationen prüfen, erst nach Punkt 1.

**Abnahme:** Report weist je Commit gemessene fsync-Zahl aus; `sequential_write` ≤ 3× `redb` im selben Verzeichnis (Zielwert hypothetisch, nach Punkt 1 neu festlegen).

## 7. WP-12: Engine und Löschgarantie

Von den drei Rotfällen des Messberichts ist einer im aktuellen Stand schon behoben, einer ist ein Produktentscheid und einer ein Test-Vertrag. Der Bericht bezog sich auf Commit `ff2c2a41c`; der Repo-Stand (`120e873`) ist neuer.

| Rotfall (Bericht) | Stand im Repo | Maßnahme |
| --- | --- | --- |
| `test_tdel_1_canary_bytes_erased_after_compaction` | Bereits ersetzt durch `test_tdel_1_canary_bytes_erased_after_erase_purged` (`contextra/tests/deletion_e2e.rs:~58`): Gegenprobe vor `erase`, dann `erase(…, AwaitLevel::Purged)`, Status `Sealed`, Canary-Scan. Das entspricht der Produktgarantie (G3 nur nach Purge) | Kein Code-Fix. Nachweis im nächsten Lauf; alten Testnamen aus Berichten und `mutants-guarantees.toml` streichen |
| `test_tdel_3_proof_verification_fails_with_invalid_key` | Test erzeugt nur eine Collection (`deletion_e2e.rs:141ff`) und prüft keinen Proof | Test umbenennen oder echt umsetzen: Proof erzeugen, mit falschem Schlüssel verifizieren, `Err` erwarten (Krypto-Baustein existiert: `deletion_proof_verification_latency`) |
| `open_compliance_profile_succeeds_without_license` | Test-Kommentar (`wiring_matrix.rs:80`) behauptet „Lizenz-Gate entfernt“, aber `PerformanceProfile::Compliance` setzt weiter `FeatureRing::Sovereign` (`performance_profile.rs:152`); Fehler kommt aus `contextra-ports/src/license.rs:57` | **Entscheidung nötig** (Option A/B unten) |
| `test_tenant_drop_collection_invalidates_cache_and_clears_data` (`Error: Erased`) | `drop_collection` ruft `erase(Collection, Gated)` (`engine/contextra_impl/collections.rs:~325`); danach `collection_for_tenant` mit **demselben Namen** läuft in das Gate und liefert `ContextraError::Erased` | Entscheidung zur Semantik nötig (Option C/D unten) |

### Entscheidungen (vor Umsetzung als ADR festhalten)

- **Lizenz, Option A:** Compliance-Profil ist lizenzfrei; `Sovereign` wird für dieses Profil nicht gegen die Aktivierung geprüft, Test grün. Option B: Gate bleibt, Test wird `#[ignore]` mit Begründung und neuer Test „Compliance ohne Lizenz → `LicenseError::NotActivated`“. Empfehlung: **A**, weil der Test-Kommentar und die Wiring-Matrix den Entfernungsbeschluss dokumentieren; vor Umsetzung bei Produktverantwortlichen bestätigen, weil das lizenzrechtlich wirkt.
- **Löschung, Option C (Tombstone):** Ein gelöschter Collection-Name bleibt bis `Sealed` gesperrt (`Err(Erased)`), das ist eine bewusste Löschgarantie (verhindert Lesen/Schreiben in halb gelöschten Bereich). Test: nach `drop_collection` zuerst `erase_status` abwarten (`wait_completed`), dann neu anlegen. Option D: Namen sofort wiederverwendbar machen, indem Gate-Schlüssel eine `generation` tragen. Empfehlung: **C** für Release, D als Folgeaufgabe, weil D das Gate-Modell (`store/erasure/gate.rs`) und Registry-Schlüssel (`LayerRegistry::collection_key`) berührt.

### Weitere Arbeiten

- `consolidation_enabled: false` (Tests `deletion_e2e.rs`) dokumentieren: Garantie gilt nach `erase(Purged)`, nicht nach `delete`. Die Produktdoku (`docs/erasure/`) bekommt einen eigenen Abschnitt „Unterschied delete vs. erase“.
- `docs/erasure/13-contextra-testkit.md` fehlt laut Bericht: anlegen (Inhalt: Fault-VFS, `ManualClock`, `bench_support`, neue `WalFaults` aus WP-1).
- `INV-FSYNC-1` aus `contextra-durable-fs/src/health.rs:8-9` nach `docs/SPEC.md` verschieben und im Code nur noch referenzieren.
- `ENTSCHEIDUNGEN.md` (D-01) im Repo prüfen/wiederherstellen; der Test verweist auf „D-01“.

**Abnahme:** `stress__engine` und `stress__contextra` in allen vier Modi 0 rot; kein `#[ignore]` ohne Ticket-Referenz im Kommentar.

## 8. WP-5, WP-7 bis WP-11: Hygiene, Lints, Supply Chain, Doku

Das Schlüssel-Thema ist kleiner als im Bericht dargestellt: Am Stand `120e873` liegen die 10 `.wal_integrity_key`-Dateien unter `evidence/bench-20261129T200542Z-bca05eadf/tmp/.tmp*/` (Temp-Verzeichnisse der Benches), nicht im Wurzel-`tmp/` (dort 0 getrackte Dateien). Es sind zufällig erzeugte Test-Schlüssel, aber sie zeigen, dass `evidence/` (5 076 Dateien, 32 MiB) vollständig im Index liegt. Priorität daher P1 statt P0.

### WP-7 Evidenz aus Git entfernen

1. Bestätigen, dass kein Schlüssel zu Produktivdaten gehört (Schlüssel stammen aus `TempDir`, Pfad `…/tmp/.tmpXXXX/`). Trifft das zu: **keine History-Umschreibung**, Aufwand und Risiko stehen in keinem Verhältnis. Trifft es nicht zu: Schlüssel rotieren, dann `git filter-repo`.
2. `git rm -r --cached evidence/*/tmp evidence/*/criterion` und `.gitignore`: `evidence/**/tmp/`, `**/.wal_integrity_key`, `evidence/**/criterion/`. Nur `summary.md`, `results.json`, `results.csv`, `env.txt` bleiben versioniert (Dateigröße < 1 MiB je Lauf).
3. Pre-Commit-/CI-Gate: `git ls-files | rg -q 'wal_integrity_key|/tmp/'` → Fehler.
4. Absolute Pfade (`/home/freddy/…`) im Runner beim Schreiben der Reports auf Repo-relative Pfade normalisieren.

### WP-5 WAL-Schlüsselablage

Der WAL-Integritätsschlüssel liegt als Datei `.wal_integrity_key` (32 Byte) neben den Daten. Das ist für Entwicklung vertretbar, für Produktion nicht. Maßnahmen: Dateirechte `0600` beim Anlegen erzwingen und beim Öffnen prüfen (Warnung/Fehler bei weiteren Bits); Schlüssel im Speicher in `Zeroizing<[u8; 32]>` halten; Produktionspfad über `KeyManager` (bereits im `Wal`-Konstruktor vorhanden) als Standard, Dateifallback nur mit explizitem `allow_legacy_integrity_key_fallback`. Test: Datei mit Rechten `0644` wird abgelehnt oder korrigiert.

### WP-8 Format, Compile, Clippy

- `cargo fmt --all` als eigener Commit (284 Diff-Blöcke, 102 Dateien laut Bericht), danach `cargo fmt --check` in CI. Eigenen Commit nutzen, damit `git blame --ignore-rev` greift.
- `filtered_search_selectivity_bench.rs:42,47`: `contextra_ports::DocId::try_from(…)` mit `?`/`expect` im Bench (dort erlaubt).
- Clippy: **nicht** pro Crate mit `-D warnings` abbrechen. Lauf mit `cargo clippy --workspace --all-targets --keep-going --message-format=json` und Auswertung pro Crate, damit `contextra-store` (laut Bericht 1 255 der 2 529 Panics) überhaupt geprüft wird. Danach Abbau in dieser Reihenfolge: `vector` (295), `graph` (100), `text` (76), `crypto` (34), `testkit` (5), `rank` (3).
- Die Lints `indexing_slicing` (218 + 55) und `cast_possible_truncation` (166) per Crate-Ebene `#![deny]` erst setzen, wenn der Bestand abgebaut ist; bis dahin gilt ein **Ratchet**: Anzahl je Crate in `.clippy-baseline.json`, CI schlägt bei Anstieg fehl.
- Kleine Funde: `duplicated_attributes` in `text/src/erasure.rs:2`, leere Zeile nach Doc-Kommentar in `text/src/inverted/index_struct.rs:401`, veraltete Variante `ContextraError::GraphRepairFailed` (`types/src/error.rs:34, 360`).

### WP-9 Panic-Fläche, unsafe, Tiefenprüfungen

- Panic-Fläche (2 529 Stellen im Bericht; `store` 1 255, `graph` 584, `engine` 445): Ratchet wie oben; neue Produktionscodepfade ohne `unwrap`/`expect`. Abbau zuerst auf I/O- und Recovery-Pfaden (`wal/`, `lsm/recovery.rs`, `manifest/`), weil dort ein Panic den Datenbestand gefährdet. Mechanische Fälle (`expect("mutex poisoned")`) per `parking_lot` oder Hilfsfunktion `lock_or_recover`.
- `unsafe`: 269 Stellen in `simd`, 24 in `sys`, jeweils mit `SAFETY:`-Kommentar. Miri (für `simd` nur die skalaren Pfade, Intrinsics laufen unter Miri nicht) und ASan als nächtlicher Job; `#![allow(unsafe_code)]` in `store/tests/recovery_fd_exhaustion_regression.rs:1` auf Testmodul beschränken.
- `loom` für `CommitOrderGate` (WP-2), Snapshot-Registry und SSI-Log: sechs Loom-Targets existieren laut Audit-Gruppe 5, wurden nie ausgeführt. Als eigener nächtlicher Job mit `RUSTFLAGS="--cfg loom"`.
- Fuzzing (21 Targets): in ein nächtliches Budget von 5 min je Target (ca. 100 min gesamt, wie im Bericht), außerhalb des Standardlaufs.

### WP-10 Abhängigkeiten

| Advisory | Betroffen | Maßnahme |
| --- | --- | --- |
| `RUSTSEC-2026-0253` (unsound, `pop()`) | `lru 0.16.4` (`crypto/Cargo.toml:34`) | auf gepatchte Version heben; steht keine bereit, Nutzung von `pop()` im Crate prüfen und `deny.toml`-Ausnahme mit Ablaufdatum |
| `RUSTSEC-2026-0386` (unsound, `AsyncFd::new`) | `tokio 1.53.1` (Workspace `Cargo.toml:65`) | auf gepatchte Version; `AsyncFd` im Workspace per `rg` auf Nutzung prüfen |
| `RUSTSEC-2026-0620` | `curve25519-dalek 4.1.3` via `ed25519-dalek 2` | `ed25519-dalek` auf 3.0.0 heben (API-Änderungen prüfen: `crypto/Cargo.toml:36`); betrifft nur Nightly + AVX-512, Dringlichkeit niedrig |
| `RUSTSEC-2025-0141`, `-0057` (unmaintained) | `bincode 1.3.3`, `fxhash 0.2.1` | Ersatz durch `bincode 2`/`postcard` bzw. `rustc-hash`/`ahash` (letzteres im Graph schon im Einsatz); als P3-Ticket |
| Ausnahmen `deny.toml:9-12` | `instant` statt `number_prefix` (0384), `paste` und `rustls` nicht im `Cargo.lock`, `scc` ohne Begründung | Einträge korrigieren oder löschen; jede Ausnahme mit Grund und `expires` |

Duplikat `cpufeatures` (0.2.17/0.3.1) per `[bans] skip` mit Kommentar akzeptieren. Neue Versionsnummern nicht aus dem Bericht übernehmen, sondern mit `cargo update --dry-run` und `cargo audit` am Umsetzungstag bestimmen.

### WP-11 Dokumentation

`CLAUDE.md:69` und `docs/README.md:3` nennen HEAD `d5fa77f`; stattdessen den Commit nicht mehr hart eintragen, sondern über `git describe` im Build-Skript erzeugen. `CLAUDE.md §3` (Rust 1.89 „nicht erreichbar“) ist durch `rust-toolchain.toml` (1.89.0) überholt und wird korrigiert. Lock-Reihenfolge (`lsm/lock_order.rs`, Rang 500) um `TruncateGuard`, `CommitOrderGate` und die `wal_id`-Regel (WP-1A/WP-2) ergänzen.

**Abnahme:** `cargo fmt --check`, `cargo clippy --workspace --all-targets` (Ratchet), `cargo deny check`, `cargo audit` grün; `git ls-files` enthält keine Schlüsseldateien.

## 9. Reihenfolge, Teststrategie, Abnahme und Risiken

Die Pakete laufen in vier Phasen; innerhalb einer Phase sind sie parallelisierbar, zwischen Phasen gelten harte Abhängigkeiten.

| Phase | Pakete | Abhängig von | Ergebnis | Aufwand (Schätzung, 1 Entwickler) |
| --- | --- | --- | --- | --- |
| 1 Grundlage | WP-0, WP-4, WP-6, WP-7 | – | Reproduzierbarer Lauf, Hypothesen belegt, Evidenz aus Git | 3–5 Tage |
| 2 Korrektheit | WP-1A, WP-1, WP-3, WP-12 | Phase 1 | `stress__store` vollständig, Rotfälle entschieden, Poison-Semantik typisiert | 6–9 Tage |
| 3 Architektur und Leistung | WP-2, WP-13, WP-14, WP-16 | Phase 2 (WP-2 braucht WP-1A/1) | Group-Commit entkoppelt, Graph skaliert, Vector-API schnell | 12–18 Tage |
| 4 Qualität | WP-5, WP-8 bis WP-11, WP-15 | parallel ab Phase 2 | Lints, Supply Chain, Doku, Analyzer | 8–12 Tage |

Die Aufwandswerte sind Schätzungen ohne Messung der tatsächlichen Codegröße und dienen nur zur Planung der Reihenfolge.

### Teststrategie

- **Pro Paket ein Regressionstest, der ohne den Fix rot ist** (im PR als roter Commit zuerst belegen).
- **Deterministisch statt zeitbasiert:** Latch/Barrier statt `sleep`; `tokio::time::pause()` für Zeit; Fault-Injection nur über `WalFaults`.
- **Vier Modi bleiben** (`par`, `t1`, `t2n`, `par` wiederholt), dazu `cargo nextest` mit Prozess-Isolation als Gegenprobe: Ein Test, der nur isoliert grün ist, bleibt ein Befund.
- **Property- und Modelltests:** `proptest` für Graph-Snapshot (WP-13), Vector-Kernel (WP-14) und WAL-Rollback (Zufallsfolgen aus Append/Fehler/Truncate gegen ein einfaches Referenzmodell); `loom` für Gate und Registry.
- **Crash-Konsistenz:** bestehende `crash_*`-Tests (laut Bericht ca. 140 Binaries) sind das Sicherheitsnetz für WP-1A, WP-2 und WP-3 und müssen vor Merge einmal komplett laufen.
- **Benchmarks als Gate nur mit Validität:** Ein Performance-Ziel gilt nur, wenn der Lauf Swap = 0, Load < Kerne/2 und CV < 15 % für die betroffene ID zeigt (WP-6); sonst „nicht belastbar“, kein Merge-Blocker.

### Gesamtabnahme (Definition of Done)

1. `stress__store`: 240 Unit-Tests und alle Integrationsbinaries laufen in allen Modi durch; Laufzeit < 30 min.
2. Kein Test mit globalem veränderlichem Zustand (`rg 'static .*Atomic'` im WAL: nur Zähler).
3. Ein vollständiger Bench-Lauf ohne Swap mit 0 PENDING ohne `abbruchgrund`; Fsync-Probe in Python und Rust stimmen auf ±3× überein.
4. Kennzahlen im sauberen Lauf: Graph-Insert-Skalierung ≤ 4,5× bei 5× Daten, Vector-API ≤ 1,2× bester Kernel, Group-Commit-Gruppengröße > 1,5 bei Fenster 0 µs.
5. `fmt`, `clippy` (Ratchet), `deny`, `audit` grün; keine Evidenz-Schlüssel im Index.

### Risiken

| Risiko | Wirkung | Gegenmaßnahme |
| --- | --- | --- |
| WP-2 verletzt Sichtbarkeits- oder HMAC-Reihenfolge | Datenverlust oder Lücken nach Crash | Eigener Feature-Flag `commit_order_gate` (Default aus) bis Crash- und Loom-Tests grün; ein Release Parallelbetrieb |
| `RecoveryTruncate` (WP-1A) öffnet Umgehung der Poison-Sperre | Schreiben auf vergiftetes WAL | Befehl nur aus `recover_from_poison_locked`, nur für `TornWrite`, CAS beim Abschluss; Test für jede irreversible Ursache |
| Graph-Umbau (WP-13) ändert Leseergebnisse | falsche Traversierung | Modelltest gegen die heutige Implementierung vor Löschen des Altpfads |
| SIMD-Summationsreihenfolge (WP-14) ändert Ränge bei Gleichstand | andere ANN-Ergebnisse bei Ties | Toleranztests, Recall-Vergleich auf `harness_ann` (Recall@10 heute 1,0 synthetisch, mit echten Daten neu messen) |
| Produktentscheide (Lizenz, Namensreuse) bleiben offen | WP-12 blockiert | Entscheidung in Phase 1 einholen, Empfehlungen A und C als Default |
| Messwerte des Berichts sind verrauscht | falsche Prioritäten | Alle Zielwerte als Hypothesen geführt, Neumessung vor und nach jedem Paket |

**Offene Fragen:** (1) Ist `evidence/` bewusst versioniert (Audit-Trail) oder Versehen? (2) Gehört das Compliance-Profil ins lizenzpflichtige Angebot? (3) Soll ein gelöschter Collection-Name wiederverwendbar sein (Option C oder D, Abschnitt 7)?
