# Contextra Storage: Implementierungsspezifikation (v3)

| Feld | Inhalt |
| --- | --- |
| Gegenstand | Storage-Stack: `contextra-store` (WAL, Flusher, Commit-Pipeline, Recovery), Berührungspunkte in `contextra-durable-fs` und `contextra-mvcc`, Mess- und Gate-Kette |
| Code-Stand | `120e873be` (30.11.2026, geklont und gelesen) |
| Grundlage | Befundbericht `bench-20261129T200542Z-befunde-v4.1` (Lauf `bca05eadf`), Evidenzanalyse Rev. 4 (Lauf `ff2c2a41c`), `docs/ENTSCHEIDUNGEN.md`, `docs/contextra-stabilisierung-implementierungsspezifikation.md` (v2, endet nach WP-3) |
| Normrahmen | `AGENTS.md`, `CLAUDE.md`, `docs/SPEC.md`. **Kein Arbeitspaket dieser Spezifikation ändert WAL-, SSTable- oder Manifest-Format.** |
| Rolle | Principal Rust Engineer (Durability, Concurrency, Speicherkern) |

**Evidenzklassen.** **\[Q\]** Quelltext am Klon gelesen · **\[P\]** mit Python-Skript am Klon nachgerechnet (ausgeführt) · **\[L\]** aus Logs oder Berichten übernommen, nicht neu geprüft · **\[H\]** Hypothese mit Falsifikationstest · **\[O\]** Entscheidung offen.

**Grenze.** In der Analyseumgebung gibt es keine Rust-Toolchain (1 Kern, 3 GiB RAM). Nichts wurde gebaut oder getestet. Jede Laufzeitaussage ist ein Quelltextbeleg plus ein Reproduktionsschritt, der **vor** der Änderung rot sein muss (ST-0).

**Annahme zum Auftrag.** Ich lese „Storage“ als den Speicherkern `contextra-store` mit WAL-, Commit- und Recovery-Pfad sowie die Messkette, die ihn bewertet. Der Crate `contextra-text` (Analyzer, Inverted Index) ist nur über den Storage-Port berührt. Ist etwas anderes gemeint, ändert sich der Zuschnitt, nicht die Befunde.

---

## 1. Verifikationsergebnis

Ich habe die tragenden Aussagen beider Berichte am Quelltext nachgelesen. Die Durability-Befunde sind echt und teils schwerer als berichtet. Mehrere Mess- und Zählbefunde sind dagegen selbst fehlerhaft.

### 1.1 Bestätigt

| ID | Befund | Beleg | Kl. |
| --- | --- | --- | --- |
| **T-01** | Das Rust-Fsync-Gate speichert Millisekunden (`as_secs_f64() * 1_000.0`) in `median_us` und vergleicht sie mit einer Schwelle von 20 **Mikrosekunden**. Das „14,6 us“ im Log sind 14,6 ms. Abgelehnt wird jedes Medium mit Median unter 20 ms, also fast jede reale SSD. | `bench_support.rs:7, 37, 84` | Q |
| **N-1** | **Self-Deadlock bei jedem WAL-Append-Fehler im Commit-Pfad.** `Wal::truncate` nimmt `truncate_lock` (`tokio::sync::Mutex`, nicht reentrant). Einzelpfad und Gruppenpfad rufen `truncate` im Fehlerfall auf, während sie den Guard noch halten. Das ist **kein Testproblem**: Eine volle Platte, ein I/O-Fehler oder ein fsync-Fehler hängt die Pipeline, statt einen Fehler zu liefern (fail-closed verletzt). Der Flusher würde `Truncate` bei Poison zwar ablehnen (`flusher.rs:475-484`), erreicht wird er aber nie, weil der Aufrufer vorher am eigenen Lock wartet. | `write.rs:534→538→544`, `group_commit.rs:11→26→32`, `wal/io.rs:862` | Q |
| **D-05** | Der Group-Commit-Leader hält `commit_mutex` von `:829` bis `:969`, also über `prepare_batch`, Append mit fsync und Apply. `lsm/mod.rs:52-56` und der Test behaupten das Gegenteil. Beide Dokumente beschreiben ein Design, das nie implementiert wurde und das **ohne Reihungsmechanismus unsicher wäre** (Abschnitt 4.2). | `write.rs:829, 858, 881, 969` | Q |
| **D-06** | Sieben prozessglobale Fault-Statics: sechs in `wal/mod.rs:346-359`, eines (`FAIL_SYNC_ONCE`) in `wal/flusher.rs:14`. Drei davon sind ungated deklariert, ihre Auswertung liegt aber hinter `fault-injection` (`io.rs:484-503`): kein Produktionsverhalten, aber toter Zustand im Release. Interferenz zwischen parallelen Tests ist möglich, als Ursache der Fehlschläge **nicht belegt**. | s. o. | Q |
| **D-02** | `.wal_integrity_key` liegt neben dem WAL. Der Code dokumentiert selbst, dass das nicht gegen Manipulation schützt. | `hmac.rs:224-229` | Q |
| **Runner** | Der Fsync-Check wertet die Trace-Datei auch nach Abbruch des Bench-Prozesses aus: `rc not in (0, None) and not txt` wird nie wahr, weil `strace` die Datei immer anlegt. Das Muster `[\d.]+` scheitert an Dezimalkommas. `strace -c` liefert CPU-Zeit, keine Wanduhrzeit. | `contextra_bench_all.py:1580-1597` | Q |
| **INV-SEQ-1** | Recovery setzt `next_seq_no = max_seq + 1`, Replay filtert nur auf `seq > since`. Lücken in der Sequenz sind damit tolerant. Ein Test fehlt. | `recovery.rs:694-696`, `replay.rs:98` | Q |

### 1.2 Korrigiert oder neu

**K1: Die Panic-Fläche ist ein Zählfehler (P-01, P-02, P-04 entfallen).** `panic_surface()` (`contextra_bench_all.py:814-826`) schneidet nur am ersten `#[cfg(test)]` **innerhalb** einer Datei ab. Testmodule als eigene Dateien (`#[cfg(test)] mod tests;` mit `tests.rs`, `tests/*.rs`) zählen voll mit. `zero_panic_analyzer.py` behandelt `tests.rs` ebenfalls als Produktion (`is_test_or_mock_path` kennt nur `_tests.rs`): 47 der 60 „Produktionsfunde“ im Store liegen in `scanner/tests.rs`.

| Crate | Bericht | Nachgerechnet \[P\] |
| --- | --: | --: |
| `contextra-store` | 1 255 | **3** (Loom-Shims `sync.rs`, `loom_api.rs`) |
| `contextra-engine` | 445 | 6 |
| `contextra-graph` | 584 | 0 |
| `contextra-checkpoint` | 79 | 17 |
| `contextra-ports` | 0 | 40 (Testhilfen in `src`, prüfen) |
| übrige | 421 | 0 |
| **Summe** | **2 529** | **≈ 66** |

Im Store sind 1 370 von 1 492 Treffern Testcode. Das passt dazu, dass `lib.rs:35-43` `unwrap_used`, `expect_used`, `panic` und `indexing_slicing` crate-weit auf `deny` setzt und es im Store keine `allow`-Ausnahmen gibt. Meine Heuristik ist selbst nur ein Grobmaß. Verbindlich ist die compilerauflösende Zählung (ST-7). **Konsequenz:** Die Arbeit „Panics im WAL-, Flush- und Recovery-Pfad auf `Result` umstellen“ (O-06, WP-8 in v2) hat keine Evidenz und entfällt. Die Messung wird repariert.

**K2: R8 („LSM-Concurrency-Bench misst Setup“) ist am HEAD behoben.** Am Messcommit lag `TempDir::new()` und `LsmStorage::new` in der Messschleife. Am HEAD nutzt der Bench `iter_custom`, `Instant::now()` startet nach dem Setup (`lsm_concurrency_bench.rs:38-45`), und die ID heißt `commit_tps_writers` statt `tps_writers`. Folgen: Die 286 bis 307 ms der Evidenz sind verworfen und nicht fortzuschreiben. Baselines sind über die ID-Änderung nicht vergleichbar. Der TPS-Baseline-Kommentar (12 000 bis 180 000, ab `:159`) hat kein Gate. `wal_bench` hat das Setup-Problem weiterhin (`wal_bench.rs:24, 73, 121`).

**K3: Das Medium-Gate schützt die Store-Benches nicht.** `require_real_fsync` wird nur von `fs_bench` und `sys_bench` aufgerufen. WAL-, LSM- und `redb`-Benches laufen ohne Rust-Gate. Über den Runner landet `TempDir::new()` wegen `TMPDIR = data_dir` (`py:918`) auf dem Messmedium. Bei manuellem `cargo bench` landet es im System-Temp, oft `tmpfs`. Zusätzlich prüft der Probe `BENCH_DATA_DIR` oder `target/`, die Benches schreiben nach `TMPDIR`: Das validierte und das gemessene Verzeichnis sind nicht dasselbe.

**K4: Der LSM-Linger ist bereits adaptiv.** `leader_linger_until` kehrt bei `in_flight <= 1` sofort zurück (`write.rs:289`). Die Forderung aus D-04 („Einzel-Writer zahlt keinen Timer“) ist im LSM-Teil erfüllt. Offen ist das Fenster im Flusher.

**K5: Die `redb`-Lücke ist nicht belastbar.** `redb` braucht 0,56 ms pro `Immediate`-Commit inklusive fsync. Der Python-Probe desselben Hosts misst 4,6 ms pro fsync. Beides passt nicht zusammen, wenn beide auf demselben Medium liefen \[H\]. Der Faktor 20 bis 30 ist erst nach Re-Messung auf einem validierten Medium (ST-6, ST-8) eine Aussage.

### 1.3 Verhältnis zur Spezifikation v2 im Repo

v2 enthält die Befunde N-1 bis N-9 und die Arbeitspakete WP-0 bis WP-3. WP-4 bis WP-11 stehen nur in der Übersicht. Ich habe N-1, N-4, N-5 (H1 bis H3) und die Lock-Fakten selbst am Quelltext gegengelesen. N-6 bis N-9 sind übernommen, nicht neu geprüft. Diese Spezifikation ersetzt v2, schließt die fehlenden Pakete und weicht an zwei Stellen ab: **WP-8 (Panic-Umbau) entfällt** (K1), und die Schlüsselablage (WP-5) bekommt ein konkretes Design ohne Formatänderung (ST-5).

---

## 2. Normative Invarianten

| ID | Invariante | Wächter |
| --- | --- | --- |
| **INV-ORD-1** | Prepare-Reihenfolge = Append-Reihenfolge = HMAC-Ketten-Reihenfolge = Seq-Reihenfolge = Apply-Reihenfolge = Sichtbarkeits-Reihenfolge | Property-Test, Loom (ST-3) |
| **INV-LOCK-1** | Wer einen Lock hält, ruft nur Funktionen auf, die den Lock als Zeugen übernehmen (`&TruncateGuard`, `&CommitGuard`). Doppeltes Sperren desselben Mutex ist unkompilierbar. | Typsystem, `trybuild` (ST-1) |
| **INV-GATE-1** | Ein Turn-Inhaber erwirbt weder `commit_mutex` noch `pending_commit_queue`. | Loom (ST-3) |
| **INV-POISON-1** | Nach fsync-, Schreib- oder Truncate-Fehler berührt nichts mehr dasselbe Handle. Jeder betroffene Aufrufer erhält „Ausgang unbekannt“, kein Commit gilt als erfolgreich. | Fake-VFS zählt Aufrufe (ST-4) |
| **INV-POISON-2** | Nur `TornWrite` ist in-process behebbar, nur unter `TruncateGuard` und ohne poison-freies Fenster. | ST-1, ST-4 |
| **INV-SEQ-1** | WAL-Seqs sind streng monoton steigend, Lücken sind erlaubt. | `replay_accepts_seq_gaps` |
| **INV-VIS-1** | Sichtbarkeit richtet sich nach der Sequenznummer, nicht nach der `TxId` (ENTSCHEIDUNGEN D-07). | Property-Test |
| **INV-FAULT-1** | Fault-Injection ist Instanzzustand, nie Prozesszustand. Kein `static` mit `FAIL_`, `DELAY_`, `_ONCE` unter `src/`. | CI-Gate (ST-2) |
| **INV-KEY-1** | Kein Schlüsselmaterial im Repo oder in Evidenz. Ein lokaler Dateischlüssel ist ausdrücklich „nur Bitrot“. | Git-Gate, Config-Typ (ST-5, ST-9) |
| **INV-MEAS-1** | Durability-Zahlen zählen nur, wenn exakt das beschriebene Verzeichnis geprüft wurde und der fsync-Median dort ≥ Schwelle ist. Zeiten tragen ihre Einheit im Typ. | `BenchDir`, Typtest (ST-6) |
| **INV-EVID-1** | Ein Lauf ohne `test result` je Binary ist ABGEBROCHEN. Zählwerte aus Scannern müssen `cfg(test)` auflösen. | Runner, ST-4, ST-7 |

---

## 3. ST-0: Baseline und Falsifikation

**Ziel.** Bevor Code geändert wird, ist jede Hypothese widerlegbar getestet. Voraussetzung: Toolchain 1.89.0 (conda-forge, `CLAUDE.md` §3) oder dokumentiert `stable`, dazu `cargo-nextest`. Feature-Menge `F=fault-injection,inspect,legacy-wal-key,test-hooks`.

| ID | Hypothese | Experiment | Bestätigt, wenn | Widerlegt, wenn |
| --- | --- | --- | --- | --- |
| H-A | N-1: Self-Deadlock | `timeout 90 cargo test --release -p contextra-store --features $F --lib -- --test-threads=1 --nocapture test_lsm_commit_append_failure_restores_hmac` | `rc=124`; Backtrace zeigt Wartende in `Wal::truncate` | Test endet unter 5 s |
| H-B | D-06: Statics stören parallele Tests | die vier Poison-/Pressure-Tests je einmal mit `--test-threads=16`, einmal unter `cargo nextest` (ein Prozess je Test) | rot unter `cargo test`, grün unter nextest | auch unter nextest rot: **echter Defekt**, eigenes Ticket vor ST-4 |
| H-C | D-05 | `group_commit_leader_releases_commit_mutex…` einzeln, `timeout 60` | FAILED mit Meldung `commit_mutex must be released…` | grün |
| H-D | Die rund 140 Integrationsbinaries liefen nie | nach ST-1: `cargo nextest run -p contextra-store --features $F --no-fail-fast` | vollständiger Lauf mit Liste echter Rotfälle | alle grün |
| H-E | Die zwei Wanduhr-Tests sind lastabhängig | je 20 Läufe, leer und unter `stress-ng --cpu 8` | Fehlerrate steigt unter Last | gleich |
| **H-F** | K1: Die Store-Panic-Fläche ist ≈ 3 | `cargo clippy -p contextra-store --lib --keep-going -- --cap-lints warn`, Lints zählen | Zahl ≤ 10 | Zahl in der Größenordnung 1 000 |
| **H-G** | K5: Die Bench-Verzeichnisse lagen nicht auf dem 4,6-ms-Medium | `findmnt -T "$TMPDIR"`, `findmnt -T "$BENCH_DATA_DIR"`, `findmnt -T target` auf dem Messhost | verschiedene Dateisysteme | gleiches Dateisystem |

**Ablage.** `evidence/<datum>-baseline-store/README.md` mit Befehl, Exit-Code, Laufzeit, letzten 200 Zeilen je Experiment. Pfade relativ. **Akzeptanz:** jede Hypothese als bestätigt oder widerlegt markiert. Bei H-A bestätigt blockiert ST-1 alles Weitere.

---

## 4. ST-1: Append-Fehlerpfad ohne Self-Deadlock

### 4.1 Design

Der Fehler entsteht, weil Sperrbesitz Konvention ist. Das Muster `*_locked(&guard)` existiert für Append schon, fehlt aber für `truncate` und `recover_from_poison`. Neu: ein Zeugentyp mit Identität des Segments.

```rust
// wal/io.rs
pub struct TruncateGuard<'a> {
    wal_id: u64,                                  // neues Feld Wal::id, Zähler beim Konstruieren
    _g: tokio::sync::MutexGuard<'a, ()>,
}

impl Wal {
    pub async fn lock_truncate(&self) -> TruncateGuard<'_> {
        TruncateGuard { wal_id: self.id, _g: self.truncate_lock.lock().await }
    }
    fn check(&self, g: &TruncateGuard<'_>) -> Result<()> {
        if g.wal_id == self.id { Ok(()) } else { Err(ContextraError::Internal(FOREIGN_GUARD.into())) }
    }
    pub async fn append_batch_locked(&self, b: PreparedBatch, g: &TruncateGuard<'_>) -> Result<()>;
    pub async fn truncate_locked(&self, g: &TruncateGuard<'_>, off: u64, h: [u8; 32]) -> Result<()>;
    pub async fn recover_from_poison_locked(&self, g: &TruncateGuard<'_>) -> Result<()>;
}
```

- `Wal::truncate` und `Wal::recover_from_poison` (selbstlockend) werden `pub(in crate::wal)`. Externe Aufrufer nehmen `lock_truncate()` und rufen `_locked`. Damit ist das Verbot **compile-time** erzwungen, kein Lint nötig (`clippy.toml` kennt keine Modul-Scopes).
- `execute_group_commit_append` übernimmt `&TruncateGuard` statt `MutexGuard<'_, ()>`. Alle sechs Aufrufer von `truncate_lock.lock()` in `src` (`write.rs:534, 880`, `compaction.rs:249`, `purge_lsm.rs:521`, `io.rs:634, 699`) wechseln auf `lock_truncate()`.
- `Wal::id` ist ein Zähler aus einem `AtomicU64`, der nur Identität liefert (kein Fault-Static).

### 4.2 Fehlerpfad-Semantik (verbindlich)

Nach `append_batch_locked = Err`, unter demselben Guard:

| Ursache | Aktion | Ergebnis |
| --- | --- | --- |
| `FsyncFailed`, `WriteFailed`, `TruncateFailed`, `HmacChainDiverged` | **kein** Truncate, kein Recover (Seitenzustand nach fsync-Fehler unbekannt) | Commit scheitert mit `WalPoisoned` (ST-4) |
| `TornWrite` | `truncate_locked(start_offset, start_hmac)` dann `recover_from_poison_locked` | Commit scheitert, Kette zurückgerollt, Handle wieder nutzbar |
| kein Poison (Fehler vor dem Schreiben) | Rollback der HMAC-Kette | Commit scheitert, Handle nutzbar |

### 4.3 `recover_from_poison_locked` ohne poison-freies Fenster

Heute setzt `recover_from_poison` das Poison auf 0, **bevor** es abschneidet (`wal/mod.rs:1025-1035`), weil der Flusher `Truncate` bei Poison ablehnt. In diesem Fenster kann ein Append durchrutschen. Neu: `WalCommand::Truncate` erhält `mode: TruncateMode::{Normal, RecoverTorn}`. Der Flusher lehnt bei `cause != 0` nur ab, wenn nicht (`mode == RecoverTorn && cause == TornWrite`). Nach erfolgreichem Truncate setzt er `compare_exchange(TornWrite, 0)`. Schlägt es fehl, bleibt der Zustand unverändert, und `TruncateFailed` bleibt irreversibel.

### 4.4 Tests (rot vor grün)

Neue Datei `tests/append_failure_no_deadlock.rs`, jede Zelle in `tokio::time::timeout(10 s)`:

| Dimension | Werte |
| --- | --- |
| Durability-Modus | `Full`, `WalNoHmac`, `MemoryOnly` |
| Pfad | Fenster 0 (Einzelpfad), Fenster 500 µs mit einem Leader, Fenster 500 µs mit 8 parallelen Committern |
| Fehlerart | Fehler vor dem Schreiben, Torn Write, fsync-Fehler |

Erwartung je Zelle: `Err`, **kein Timeout**. Außer bei fsync-Fehler gelingt danach ein weiterer Commit, `last_hmac` entspricht dem Stand vor dem Fehler. Bei fsync-Fehler scheitert jeder weitere Append sofort. Zusätzlich: `truncate_locked_rejects_foreign_guard`, `recover_has_no_unpoisoned_window` (paralleler Append scheitert, bis die Wiederherstellung fertig ist), `trybuild`-Test (`truncate_locked` ohne Guard kompiliert nicht), Crash-Test (Kill nach Truncate vor Ende von Recover, Replay liefert gültigen HMAC-Präfix).

**Akzeptanz.** `test_lsm_commit_append_failure_restores_hmac` endet grün in unter 1 s in allen drei Modi, 27 Matrixzellen grün, `rg 'truncate_lock\.lock\(' crates/contextra-store/src` zeigt nur `lock_truncate`.

---

## 5. ST-2: Fault-Injection pro Instanz

### 5.1 Inventar \[Q\]

| # | Static | Ort | Problem |
| --- | --- | --- | --- |
| 1 | `FAIL_APPEND_FOR_TX` | `wal/mod.rs:346` | `u64::MAX` wirkt als Wildcard auf jeden Append im Prozess (`io.rs:490`). Ein Einmal-Auslöser wird vom ersten Treffer irgendeines Tests verbraucht. |
| 2 | `DELAY_APPEND_FOR_TX` | `:347` | Match nur über `tx_id`. Test-TxIds wie 10 sind prozessweit nicht eindeutig. |
| 3 | `DELAY_APPEND_MS` | `:348` | Bleibt nach einem Assert-Fehler stehen (kein RAII). |
| 4 | `FAIL_TRUNCATE_ONCE` | `:351` | prozessweit verbraucht |
| 5 | `FAIL_APPEND_AFTER_PARTIAL_BYTES` | `:355` | Wird von `test_fault_injection_recover_from_poison` nie zurückgesetzt. |
| 6 | `FAIL_APPEND_PARTIAL_ONCE` | `:359` | prozessweit verbraucht |
| 7 | `FAIL_SYNC_ONCE` | `flusher.rs:14` | Jeder Flusher im Prozess kann ihn verbrauchen, auch der eines Seal im Nachbartest (Stellen `:415, :576, :763`). |

`test_fault_injection_recover_from_poison` ist ein **Torn-Write-Test**, kein fsync-Test (v2 N-4, \[Q\] bestätigt über die verwendeten Statics). Jede Integrationstest-Datei ist ein eigener Prozess: Interferenz gibt es dort nur zwischen Tests derselben Datei.

### 5.2 Design

```rust
// wal/fault.rs   #[cfg(feature = fault-injection)]
#[derive(Clone, Default)]
pub struct WalFaults(Arc<State>);

#[derive(Default)]
struct State {
    append: parking_lot::Mutex<Vec<Rule>>,   // Reihenfolge = Auslösepriorität
    sync_fail: AtomicU32,                    // ausstehende fsync-Fehler
    sync_errno: AtomicI32,
}
pub enum TxMatch { Any, Tx(u64), Nth(u32) }
pub enum Action {
    Fail(io::ErrorKind),                     // Fehler vor dem Schreiben
    PartialWrite { bytes: usize },           // Torn Write (ersetzt 5 und 6)
    FailTruncate,                            // ersetzt 4
    Block(Latch),                            // deterministisch statt Sleep (ersetzt 2 und 3)
}
impl WalFaults {
    pub fn arm(&self, m: TxMatch, a: Action) -> FaultGuard;        // RAII: Drop entfernt die Regel
    pub fn fail_next_syncs(&self, n: u32, errno: i32) -> FaultGuard;
}
pub struct Latch { /* entered: Notify, release: Notify */ }
```

- **Besitz.** `WalFaults` gehört zum `LsmStorage` (bei direkter Nutzung zu den `WalOptions`) und wird **jedem** `Wal` mitgegeben, das der Store öffnet, auch nach Rotation (`recovery.rs`, `compaction.rs`). `TxMatch::Any` wirkt nur in der eigenen Instanz. Die Magic Number `u64::MAX` entfällt.
- **Latch statt Sleep.** `test_group_commit_leader_releases_commit_mutex_during_disk_io` ersetzt `DELAY_APPEND_MS = 500` samt `sleep(50 ms)` und `sleep(100 ms)` durch `latch.entered().await` und `latch.release()`. Assert und Meldungstext bleiben **wörtlich**. Nur Injektion und Synchronisation ändern sich (AGENTS Regel 9: kein Abschwächen).
- **Release.** Ohne Feature enthält die Binärdatei keinen Fault-Code. Nachweis in CI: `nm -C` auf die Release-`rlib` findet weder `WalFaults` noch `FAIL_` noch `DELAY_`. Der vorhandene Test `no_test_hooks_in_release_api.rs` wird um `fault-injection` erweitert.
- **Umstellung ohne Zwischenzustand.** Alle Nutzer (9 Quelldateien, 14 Integrationstest-Dateien laut v2 \[L\]) werden in einem PR migriert, die sieben Statics gelöscht. Es gibt keine Phase mit beiden Mechanismen.
- **Gate.** `tools/check_no_global_faults.py`: Unter `crates/*/src/**` (ohne `tests/`, ohne `cfg(test)`-Module, aufgelöst wie in ST-7) sind `static` mit `FAIL_`, `DELAY_`, `INJECT_`, `SIMULATE_` oder `_ONCE` im Namen verboten. Allow-Liste leer.

### 5.3 Tests und Akzeptanz

- `faults_are_instance_local`: Zwei `Wal`-Instanzen, `fail_next_syncs(1)` auf A trifft B nicht.
- `any_match_does_not_leak_across_stores`: 16 parallele Stores, einer mit `TxMatch::Any`, genau ein Append schlägt fehl.
- `faults_survive_wal_rotation`, `fault_guard_removes_rule_on_panic`.
- Die vier Tests aus H-B laufen 50-mal parallel (`--test-threads=16`) ohne Fehlschlag.

Zu den zwei Wanduhr-Tests (H-E): `test_blocking_pool_load_triggers_pressure` (512 `spawn_blocking`, reales 2-s-Fenster) und `test_system_pressure_wal_queue_backpressure_transition` (600 Tasks, reales 5-s-Limit) hängen von Wanduhr und globalen Ressourcen ab. Maßnahme: nextest-Gruppe `heavy` mit `max-threads = 1` (ST-4). Bestätigt H-E die Lastabhängigkeit, kommt eine deterministische Variante hinzu: Fenster über die `ClockPort` statt `Instant`, `tokio::time::pause`, injizierter Pool-Zähler statt realer Threads. Der Test prüft weiter „Monitor reagiert auf Sättigung“.

**Akzeptanz.** `rg 'static .*(FAIL_|DELAY_)' crates/contextra-store/src` ist leer. Die H-B-Tests sind unter `cargo test` und `cargo nextest` grün. Das Gate läuft in CI.

---

## 6. ST-3: Commit-Pipeline (Group-Commit)

### 6.1 Ist-Zustand \[Q\]

| Zeile (`lsm/ops/write.rs`) | Schritt |
| --- | --- |
| 334 | `commit_mutex` nehmen. Validierung, Seq-Vergabe, Eintrag ins SSI-Log (`record_commit_keys_with_seq`). |
| 819 | `drop(commit_lock)` vor dem Linger |
| 829 | `commit_mutex` erneut nehmen |
| 853-858 | aktives WAL lesen, `prepare_batch` (setzt `last_hmac` bereits hier) |
| 880-881 | `truncate_lock`, `execute_group_commit_append` (Write und fsync) |
| 940-949 | `state.read()`, `apply_mem_updates`, `advance_visibility` je Tx |
| 969 | `drop(commit_lock)` |

Folge: Jeder andere Commit wartet auf den fsync. Batches bilden sich nur im Linger-Fenster, nicht während des fsync. Das ist der Group-Commit-Nutzen, der heute fehlt.

### 6.2 Warum „Mutex früher freigeben“ nicht genügt

Die Doku empfiehlt Freigabe vor dem I/O. Ohne zusätzlichen Mechanismus bricht das sieben Invarianten, die `commit_mutex` heute implizit hält:

| ID | Invariante | Verletzung bei früher Freigabe | Beleg |
| --- | --- | --- | --- |
| H1 | Append-Reihenfolge = Kettenreihenfolge | `prepare_batch` schreibt `last_hmac` beim Vorbereiten. Prepare A, Prepare B, Append B, Append A erzeugt eine Datei, deren Kette nicht zur Reihenfolge passt. Scheitert A, ist die Kette von B ungültig. | `hmac.rs:152-175` \[Q\] |
| H2 | SSI-Rollback trifft nur den eigenen Batch | `forget_from(first_seq)` löscht **alle** Einträge ab `first_seq` (`range(first_seq..)`). Rollt A zurück, verschwinden die Schlüssel von B. Spätere Validierungen übersehen Write-Skew. | `ssi.rs:413-438, 714-718` \[Q\] |
| H3 | Kein Commit-I/O während Rotation | Flush-Rotation tauscht Memtable und WAL unter `commit_mutex` und `state.write()`. Ein Batch mit Einträgen im **alten** WAL, der danach ins **neue** Memtable appliziert, hinterlässt Einträge, die nach SST-Flush und Löschen des alten WAL nur noch im RAM liegen: **Verlust bestätigter Commits**. | `compaction.rs:64-70, 249`, `purge_lsm.rs:409` \[Q\] |
| H4 | Sichtbarkeit in Seq-Reihenfolge | Bei umgeordneter Fertigstellung würde ein späterer Batch vor einem früheren sichtbar. | `fence.rs:94-102`, `commit.rs:70-80` \[Q\] |
| H5 | `up_to` des Erasure-Gates nur über applizierte Seqs | `next_seq_no - 1` würde nicht applizierte Seqs enthalten. | `erasure/mod.rs:1123` \[Q\] |
| H6 | `rollback_to_tx` ohne laufende Commits | `commit_mutex` ist die Barriere. | `recovery.rs:841` \[Q\] |
| H7 | WAL zwischen Lesen und Prepare stabil | Rotation könnte das aktive WAL dazwischen tauschen. | `write.rs:853-858` |

### 6.3 Design: `CommitOrderGate`

**Idee.** `commit_mutex` schützt nur noch die **Eintrittsphase**: Validierung, Seq-Vergabe, Queue-Beitritt, Batch schließen und **Reihung**. Ein Gate ordnet die **Ausführungsphase** (Prepare, Append mit fsync, Apply, Sichtbarkeit) strikt FIFO. Die Position in der Warteschlange wird **unter `commit_mutex`** festgelegt, das Warten geschieht **ohne** ihn. Ein einfaches `Mutex::lock().await` nach dem Freigeben würde die Reihenfolge verlieren.

```rust
// lsm/commit_order.rs   (Primitive über crate::sync-Shim, damit Loom sie sieht)
pub(super) struct CommitOrderGate { st: Mutex<GateState> }   // nie über .await gehalten
struct GateState { busy: bool, waiters: VecDeque<oneshot::Sender<()>> }

pub(super) struct Turn { gate: Arc<CommitOrderGate> }          // Besitz-Token, !Clone
impl Drop for Turn { fn drop(&mut self) { self.gate.pass_on(); } }

pub(super) enum TurnWait { Ready(Option<Turn>), Pending { rx: oneshot::Receiver<()>, gate: Arc<CommitOrderGate> }, Done }

impl CommitOrderGate {
    /// Nur unter commit_mutex (Zeuge &CommitGuard). Position = Aufrufreihenfolge.
    pub(super) fn enqueue(self: &Arc<Self>, _w: &CommitGuard<'_>) -> TurnWait {
        let mut st = self.st.lock();
        if st.busy {
            let (tx, rx) = oneshot::channel();
            st.waiters.push_back(tx);
            TurnWait::Pending { rx, gate: Arc::clone(self) }
        } else {
            st.busy = true;
            TurnWait::Ready(Some(Turn { gate: Arc::clone(self) }))
        }
    }
    fn pass_on(&self) {
        let mut st = self.st.lock();
        while let Some(tx) = st.waiters.pop_front() {
            if tx.send(()).is_ok() { return; }   // Besitz geht über, busy bleibt true
        }
        st.busy = false;
    }
}
// TurnWait::turn(self) -> Result<Turn>: wartet auf rx, setzt danach Done.
// Drop für TurnWait (Cancel-Sicherheit): bei Pending { rx, gate } erst rx.close(),
// dann if rx.try_recv().is_ok() { gate.pass_on() }. Entweder lag der Besitz schon im Kanal
// und wird weitergereicht, oder send() des Vorgängers scheitert und er nimmt den Nächsten.
```

**Warum so.** Das Token ist `()`: Der Besitz steckt im Flag `busy`. Der `close()`-dann-`try_recv()`-Schritt macht Abbruch eines Wartenden race-frei und ohne `mem::forget`. Ein Ticket-Zähler mit Überspringen abgebrochener Tickets wäre fehleranfälliger. `parking_lot` allein würde Loom nicht sehen, deshalb der `crate::sync`-Shim.

**`quiesce`.** `gate.enqueue(&commit_guard).turn().await` liefert einen Turn ohne Batch: die exklusive Phase für Rotation und Verwandte.

**Leader-Ablauf (neu)**

| # | Zustand | Aktion |
| --- | --- | --- |
| 1 | `commit_mutex` | Validierung, Seq-Vergabe, Queue anlegen wie heute (`write.rs:334-380`). `drop(commit_mutex)`. |
| 2 | – | Linger, unverändert und bereits adaptiv (`write.rs:289`). |
| 3 | `commit_mutex` | Queue **schließen**, `wait = gate.enqueue(&cg)`, `drop(commit_mutex)`. |
| 4 | – | `turn = wait.turn().await` (neue Metrik-Stufe `TurnWait`). |
| 5 | **Turn** | aktives WAL lesen, `lock_truncate()`, `prepare_batch`, `append_batch_locked`, Fehlerpfad nach 4.2, Guard freigeben. |
| 6 | **Turn**, `state.read()` | Observer, `apply_mem_updates`, `advance_visibility` in Queue-Reihenfolge. |
| 7 | **Turn** | Follower-Acks senden, Intent-Locks aufräumen. |
| 8 | – | `drop(turn)`: nächster Batch. |

**Sperrinvarianten (Loom-geprüft)**

- **INV-GATE-1:** Ein Turn-Inhaber erwirbt weder `commit_mutex` noch `pending_commit_queue`. Ein Quiesce-Aufrufer, der `commit_mutex` hält und auf den Turn wartet, kann damit nie auf einen Inhaber warten, der auf `commit_mutex` wartet.
- **INV-GATE-2:** Reihung nur unter `commit_mutex` (Zeuge `&CommitGuard`, vorhanden in `lsm/guard.rs:10`).
- **INV-GATE-3:** Prepare, Append, Apply und Sichtbarkeit eines Batches liegen vollständig unter **einem** Turn. Damit gilt INV-ORD-1 (löst H1, H4).
- **INV-GATE-4:** Rotation, Purge, `rollback_to_tx` und Erasure-Gate halten den Turn (löst H3, H5, H6, H7).

**Quiesce-Stellen.** Genau vier außerhalb des Commit-Pfads nehmen `commit_mutex`: `compaction.rs:66`, `purge_lsm.rs:409`, `erasure/mod.rs:1123`, `recovery.rs:841` \[Q\]. Jede wird zu `commit_mutex`, dann `quiesce`, dann die bisherige Arbeit. Dafür braucht `purge_lsm` und das Erasure-Gate Zugriff auf das Gate über ihre `deps`. Rotation hält dabei `commit_mutex` während sie auf den Turn wartet. Neue Commits warten also für die Dauer eines laufenden fsync. Das ist bei seltener Rotation vertretbar und wird in der Doku genannt.

### 6.4 Begleitende Änderungen

1. **Bounded Forget (löst H2).** Neu: `SequenceLogSsiValidator::forget_range(first_seq, last_seq)` in `contextra-mvcc`, `remove_from_seq` iteriert `range(first..=last)`. Der Schlüsselwert wird nur zurückgesetzt, wenn er noch auf einen entfernten Seq zeigt. Sonst gehört er einem späteren Batch und bleibt. Der Commit-Pfad ruft das **je Request** (jede Tx kennt ihre Seq-Spanne), nicht je Batch. `forget_from` bleibt für Recovery.
2. **Seq-Lücken.** Fehlgeschlagene Batches verbrauchen Seqs. INV-SEQ-1 gilt (Recovery nutzt `max_seq + 1`). Test `replay_accepts_seq_gaps` mit WAL-Seqs 1, 2, 9, 10 fixiert das.
3. **Spurious Abort.** B validiert gegen noch nicht durable Schlüssel von A. Scheitert A, ist B eventuell unnötig abgebrochen worden. Das ist konservativ und kein Safety-Verstoß. Es wird dokumentiert, nicht verhindert.
4. **Drop-Reihenfolge.** `Turn` wird **Feld** von `LeaderCancelGuard`, deklariert nach den Rollback-Daten. Felder werden nach `Drop::drop` freigegeben: Erst rollt der Guard zurück, dann gibt der Turn weiter. Ein lokaler `Turn` würde in der falschen Reihenfolge fallen.
5. **Rollback unter Turn.** Nur der Turn-Inhaber berührt `last_hmac`. `rollback_hmac_sync` (`try_lock`) darf nur an externen Lesern scheitern. \[H\] Prüfen, dass `last_hmac_snapshot()` nirgends über ein `.await` gehalten wird, sonst vergiftet `HmacChainDiverged` zu Unrecht.
6. **Einzelpfad** (Fenster 0) bleibt unter `commit_mutex` bis zum Ende und nutzt die Zeugen-API aus ST-1. Mischbetrieb pro Store ist ausgeschlossen (die Konfiguration ist konstant).
7. **Lock-Register.** `lsm/lock_order.rs` wird einzige Quelle. Neu eingetragen: `pending_commit_queue` (220, `write.rs:287` nennt fälschlich „Rang 300“), `commit_order_gate` (250), `wal` als `RwLock<Arc<Wal>>` (450) und `Wal::last_hmac` (550). `lsm/mod.rs:58-64` widerspricht dem Register heute und verweist künftig nur darauf. Ränge sind Vorschläge \[O\], maßgeblich ist die Akquisereihenfolge, die Loom bestätigt.

### 6.5 Optionen und Entscheidung \[O\]

| Option | Beschreibung | Bewertung |
| --- | --- | --- |
| **A (gewählt)** | Ticket-Gate wie 6.3 | Erfüllt Doku, Test und Lock-Tabelle. Batches bilden sich während des fsync. Erhält die Cancel-Semantik. Loom ist Pflicht. |
| B (Fallback) | Code bleibt. Doku und Test per Erratum an die Realität anpassen. | Nur zulässig, wenn Loom scheitert. Kosten: Latenz jedes Commits = fsync-Dauer. Der Test wird auf die gehaltene Invariante umgeschrieben, nicht gelöscht (Regel 9). |
| C (Folgeschritt) | Pipelining: Turn nur bis zum Enqueue an den Flusher halten | Höchster Durchsatz, aber der Rollback für Nachfolger (Kette auf A aufgebaut) wird komplex. Nur nach Messung (ST-8) und eigenem Review. |
| D (erwogen, verworfen) | Single-Writer-Sequencer als Actor: Seq-Vergabe unter `commit_mutex`, danach ein Kanal, eine Task bildet Batches natürlich ohne Linger | Sauberstes Modell, entfernt `LeaderCancelGuard`. Aber nach dem Enqueue ist kein Rollback mehr möglich: Ein abgebrochener Aufrufer hinterlässt einen durablen Commit. Das ändert die Cancel-Semantik und verlangt, bestehende Cancel-Tests semantisch umzuschreiben. Ohne Spec-Entscheid verboten (Regel 9). Als Folge-ADR nach ST-3 prüfenswert. |

Entscheidung durch eine zweite Person vor dem ersten Code-PR dieses Pakets.

### 6.6 Tests

| Test | Typ | Inhalt |
| --- | --- | --- |
| `test_group_commit_leader_releases_commit_mutex_during_disk_io` | bestehend | Assert wörtlich unverändert, Mechanik über `Latch` |
| `batches_form_during_fsync` | neu | A blockiert im Append. 20 Committer treten bei. Nach Freigabe von A entsteht genau **ein** zweiter Batch mit allen 20. |
| `hmac_chain_never_forks_under_concurrent_leaders` | Property | N Writer, zufällige Fehlerinjektion, Neustart: Kette lückenlos und linear |
| `visibility_is_monotone_in_seq_order` | neu | A (Seq 5) verzögert, B (Seq 6) schnell: Leser sieht 6 nie vor 5 |
| `rotation_waits_for_inflight_batch` | neu (H3) | Rotation wartet auf den Turn. Nach Neustart ist **jeder** bestätigte Commit vorhanden. |
| `rollback_of_a_keeps_ssi_keys_of_b` | neu (H2) | A scheitert, Write-Skew gegen B wird weiter erkannt |
| `forget_range_leaves_other_ranges` | Unit (mvcc) | A (5-7), B (8-9): `forget_range(5, 7)` lässt B unverändert |
| `erasure_gate_up_to_covers_only_applied` | neu (H5) |  |
| `replay_accepts_seq_gaps` | neu | INV-SEQ-1 |
| `cancel_leader_before_append` und `…_after_turn` | neu | Abbruch an jeder Stelle: kein Hänger, Kette zurückgerollt, Folgebatch gelingt |
| `gate_cancelled_waiter_passes_ownership` | Loom | Wartender wird abgebrochen, nachdem der Vorgänger gesendet hat: Besitz geht weiter, kein Hänger |
| Crash-Matrix (AGENTS Regel 4) | neu | Kill nach `prepare_batch`, nach `write`, nach fsync, vor Sichtbarkeit, **zwei** Batches in Flug: Recovery liefert einen Präfix bestätigter Commits |
| `tests/loom_group_commit.rs` | Loom | Kernmodell mit zwei Leadern, einem Quiesce, Cancel. Ziele: kein Deadlock (INV-GATE-1), FIFO, Monotonie. Aufruf `RUSTFLAGS="--cfg loom"` laut `CLAUDE.md` §4. |

`mutants-guarantees.toml` nimmt die Garantien „Turn-Reihenfolge“, „bounded forget“ und „Quiesce bei Rotation“ auf.

**Akzeptanz.** Alle Tests grün in drei Modi, Loom ohne Befund. `rg commit_mutex crates/contextra-store/src` zeigt nur Eintrittsphase und die vier Quiesce-Stellen. Doku und `lock_order.rs` sind identisch. Group-Commit-Durchsatz ist mit ST-6 und ST-8 auf einem validierten Medium gemessen und abgelegt.

---

## 7. ST-4: Poison, fsync, typisierte Fehler, vollständige Evidenz

### 7.1 Ist-Zustand \[Q\]

Ursachen und Behebbarkeit stehen in `wal/mod.rs:30-41`. Der Flusher vergiftet bei fsync-Fehler per `compare_exchange(0, FsyncFailed)` und quittiert alle wartenden Aufrufer mit Fehler (`flusher.rs:440-448`). Poison ist reiner RAM-Zustand: Nach Neustart entscheidet das Replay mit HMAC-Prüfung. `INV-FSYNC-1` ist im Code definiert (`durable-fs/src/health.rs:8-9`), nicht in `docs/SPEC.md`. Die zitierten `SPEC §12.1` und `§18.4` laufen ins Leere.

### 7.2 Änderungen

1. **`sync_or_poison(site: SyncSite)`.** Die drei Fault-Stellen (`flusher.rs:415, 576, 763`) und die direkten `sync_all`-Aufrufe ohne Fault-Hook (`:529, 596`, beim Umsetzen lesen) werden eine Funktion: Fault-Regel prüfen (`WalFaults::take_sync_failure`), `sync_all`, Poison per CAS, typisierter Fehler. Heute sind fünf `sync_all`-Stellen ungleich behandelt, eine Fault-Regel würde nur drei treffen.
2. **Typisierter Fehler.** Heute `ContextraError::Storage(String)`, Tests prüfen Teilstrings. Neu `WalPoisoned { cause: PoisonCause }`. `ContextraError` liegt in `contextra-types` (Ring 0, öffentlich): additive Variante ist SemVer-minor, braucht Erratum (AGENTS Regel 1) und `#[non_exhaustive]`-Prüfung \[O\]. Der Text „WAL fsync failed, outcome unknown“ bleibt im `Display`.
3. **Verzeichnis-fsync** nach `create`, `rename`, Rotation und Manifest-Commit läuft über denselben Pfad, damit die Fault-Regel dort greift. D-10 (Windows: `DirSyncUnavailable`) bleibt unberührt.
4. **`durable-fs`.** Gleiche Disziplin für `AtomicHealthState` und Journal (`journal.rs:165-172`). Test: Ein fehlgeschlagenes fsync setzt `Poisoned` dauerhaft, die CAS verlässt `Poisoned` nie.

### 7.3 Vollständige Evidenz (INV-EVID-1)

Heute lieferte kein Store-Lauf eine Schlussausgabe. Der hängende Lib-Test verhinderte, dass `cargo test` die rund 140 Integrationsbinaries je erreichte \[L\]. Maßnahmen:

- **nextest** statt `cargo test` für Stress-Läufe: ein Prozess je Test (isoliert Statics, bis ST-2 abgeschlossen ist), `slow-timeout = { period = "30s", terminate-after = 4 }`, Testgruppe `heavy` mit `max-threads = 1` für die zwei Wanduhr-Tests, `--no-fail-fast`, JUnit-Ausgabe. Die Konfiguration liegt in `tools/nextest.toml` und wird mit `--config-file` übergeben. `.config/` steht in `.gitignore` (v2 N-9 \[L\]).
- **Runner.** Ein Binary ohne `test result` oder ohne JUnit-Eintrag ist `ABGEBROCHEN`, nie grün oder leer. `TEST_TIMEOUT = 3600` je Modus wird auf 900 s je Binary gesenkt. SIGTERM und SIGHUP lösen die Finalisierung aus (v2 N-8 \[L\]: ein harter Kill umging das `finally`). Zwischenstände tragen `final: false` und das Banner „UNVOLLSTÄNDIG“, damit sie nicht final aussehen.

### 7.4 Tests und Akzeptanz

- Bestehend, nach ST-2: `test_wal_fsync_failure_poisons_handle`, `test_fault_injection_recover_from_poison`, `tests/wal_poison_causes.rs`: je 100-mal in drei Modi.
- Neu: `poison_is_sticky_and_typed` (ohne Zeichenkettenprüfung), `no_ack_after_failed_fsync` (zählt Acks, erwartet 0), `no_write_after_poison` (Fake-VFS zählt Schreib- und Truncate-Aufrufe nach dem Fehler, erwartet 0), `recover_after_poison_yields_valid_prefix` (Property, zufällige Abbruchposition), `directory_fsync_failure_poisons` (Rotation).

**Akzeptanz.** Beide Poison-Tests aus D-04 sind grün und reihenfolgeunabhängig. Ein Stress-Lauf des Stores endet mit einer Ergebnisliste für **alle** Binaries. Bei widerlegtem H-B gibt es ein eigenes Ticket samt Regressionstest.

---

## 8. ST-5: Integritätsschlüssel des WAL (D-02, D-03)

**Problem.** Die HMAC-Kette beweist Manipulationsfreiheit nur, wenn der Schlüssel für den Angreifer unerreichbar ist. Liegt `.wal_integrity_key` neben dem WAL, kann ein Schreibzugriff auf das Verzeichnis Schlüssel und Log gemeinsam ersetzen (`hmac.rs:224-229`). Gegen Bitrot und Torn Writes schützt dagegen schon die CRC32. Ohne `KeyManager` liefert die Kette also keinen zusätzlichen Schutz, wird aber als Integritätsmechanismus geführt.

**Design ohne Formatänderung.**

1. **Explizite Quelle statt stillem Fallback.** `LsmConfig` bekommt `integrity_key: IntegrityKeySource` mit `KeyManager(Arc<KeyManager>)` und `LocalFile(NoTamperResistance)`. `LocalFile` muss ausdrücklich gewählt werden und trägt den Hinweis „erkennt Bitrot und Torn Writes, kein Manipulationsschutz“ im Typnamen des Bestätigungsarguments. Die bestehende Kette (`KeyManager`, sonst Datei, sonst Legacy) bleibt als Verhalten erhalten, wird aber sichtbar.
2. **Sichtbarkeit.** `StoreHealth` meldet `integrity: TamperEvident | BitrotOnly`. Der WAL-Header bleibt unverändert, die Aussage entsteht aus der Konfiguration.
3. **Profil \[O\].** `ErasureProfile::Regulated` verweigert `LocalFile` beim Start (fail-closed). Die Entscheidung gehört dem Produkt-Owner, sie entspricht dem Muster von D-24. `PerformanceProfile::Compliance` bleibt unberührt (D-01: getrennte Achsen).
4. **Dateihygiene.** Schon vorhanden: `create_new(true)` und `0o600` unter Unix (`hmac.rs:287-292` \[Q\]). Im gelesenen Ausschnitt `hmac.rs:236-295` ist **kein fsync** von Datei und Verzeichnis sichtbar. Vor der Umsetzung vollständig lesen. Fehlt es, gilt: Schlüssel schreiben, `sync_all`, Verzeichnis-fsync, **dann** erst das erste WAL-Byte. Sonst macht ein Crash dazwischen ein valides WAL unlesbar.
5. **Später \[O\], eigener ADR.** Eine ungeschlüsselte BLAKE3-Kette für den lokalen Modus würde die Schlüsseldatei überflüssig machen und ehrlich benennen, was sie leistet. Das ändert das Format und braucht Migration, Kompatibilitätstest und Fixture (AGENTS Regel 3). Nicht Teil dieses Zugs.

**Tests.** `local_file_requires_explicit_acknowledgement` (Compile- und Laufzeittest), `regulated_rejects_local_file_key` (falls entschieden), `key_persisted_before_first_append` (Crash-Test: Kill zwischen Schlüsselerzeugung und erstem Append, Neustart öffnet das WAL), `health_reports_bitrot_only`.

**Akzeptanz.** Es gibt keinen Pfad, der ohne `KeyManager` stumm eine Schlüsseldatei anlegt. `StoreHealth` zeigt den Modus.

---

## 9. ST-6: Mess- und Gate-Kette

### 9.1 Einheit im Typ (T-01)

Der Fehler ist ein Rechenfehler, den ein `f64` unsichtbar macht. Die Variable heißt `median_us`, der Wert sind Millisekunden. Die Reparatur macht die Einheit unmöglich zu verwechseln:

```rust
// crates/contextra-testkit/src/bench_support.rs
use std::time::{Duration, Instant};

/// Eine Quelle. Der Runner übergibt CONTEXTRA_FSYNC_MIN_US, ohne Env gilt dieser Wert.
pub const DEFAULT_MIN_FSYNC_MEDIAN: Duration = Duration::from_micros(20);

fn measure_with(mut sync: impl FnMut() -> io::Result<()>) -> io::Result<Duration> {
    let mut latencies: Vec<Duration> = Vec::with_capacity(PROBE_WRITES);
    for _ in 0..PROBE_WRITES {
        let start = Instant::now();
        sync()?;
        latencies.push(start.elapsed());           // Duration, keine f64-Umrechnung
    }
    latencies.sort();
    latencies.get(latencies.len() / 2).copied()
        .ok_or_else(|| io::Error::other(NO_MEASUREMENTS))
}

pub fn check_fsync_median(median: Duration, min: Duration, allow_fast: bool) -> Result<(), FsyncGateError> {
    if median < min && !allow_fast { return Err(FsyncGateError::TooFast { median, min }); }
    Ok(())
}
```

Die Meldung druckt `{median:?}` und `{min:?}` (Debug-Format einer `Duration` nennt die Einheit mit). **Tests:** `median_14_6ms_passes_gate` (Regressionstest zu T-01), `median_5us_is_rejected`, `median_exactly_min_passes`, `measure_with_sleep_2ms_reports_at_least_2ms` (prüft die Umrechnung mit einer künstlichen Sync-Funktion).

### 9.2 Ein Probe, ein Verzeichnis, eine Schwelle (K3)

- **`BenchDir`.** Neues Hilfsobjekt in `bench_support`: legt das temporäre Verzeichnis unter `BENCH_DATA_DIR` oder `TMPDIR` an und prüft Dateisystemtyp **und** fsync-Median für genau dieses Verzeichnis. Das Ergebnis (`fs`, Gerät, Median) wird je Bench-Lauf als `medium.json` neben die Criterion-Daten geschrieben. Jeder durability-relevante Bench (`wal_bench`, `lsm_concurrency_bench`, `lsm_commit_probe_bench`, `redb_comparative_bench`, `fs_bench`, `sys_bench`) nutzt `BenchDir::new_validated()` statt `TempDir::new()`.
- **Python-Probe entfällt.** Der Runner ruft einen neuen Subcommand `contextra-bench probe-fsync --dir <D> --json` auf. Es gibt eine Implementierung statt zwei verschiedener Verfahren (zufällige gegen konstante Daten, `os.fsync` gegen `sync_all`, anderer Pfad). Ein Test in `tools/tests` vergleicht `FSYNC_MIN_US` im Runner mit `DEFAULT_MIN_FSYNC_MEDIAN`.
- **`CONTEXTRA_BENCH_ALLOW_FAST_FS`.** Der Runner setzt es **nicht** mehr selbst (`py:958`, D-01 im Befundbericht). Ist das Medium unwirksam, sind die Durability-Schritte `UNGUELTIG` und werden übersprungen. Ein manueller Override markiert alle Ergebnisse mit `medium_validated=false`.

### 9.3 Fsync-Check im Runner neu

| Fehler | Neu |
| --- | --- |
| Auswertung auch nach Abbruch des Bench-Prozesses | Nur bei `rc == 0`. Sonst `ABGEBROCHEN` mit rc und den letzten 200 Zeilen. Ein „P0-Defekt“ wird nie gemeldet, ohne dass `rc == 0` **und** Aufrufzahl 0 vorliegen. |
| Regex `[\d.]+` scheitert an Dezimalkommas | `LC_ALL=C` für `strace`, Parser mit Fixtures für die Locale `de` |
| `strace -c` meldet CPU-Zeit, kein Latenzmaß | `strace -f -T -e trace=fsync,fdatasync,sync_file_range -o <trace>`, Rohzeilen (`fsync(3) = 0 <0.004512>`) parsen. Der Check prüft Aufrufzahl und Plausibilität der Wanduhrzeit. Die maßgebliche Latenz bleibt die Rust-Probe, weil `strace` selbst Zeit kostet. |

### 9.4 Umgebung

- **Swap** (B-01): Der Preflight bleibt blockierend. `--prepare` des Runners druckt den Befehl `swapoff -a`, führt ihn nicht selbst aus.
- **Speicher** (B-03): `CARGO_BUILD_JOBS = max(1, floor(0,6 × MemAvailable_GiB / 3,2))`, weil `competitive_kv` rund 3 GB je Job belegt \[L\]. Der Build läuft gebündelt (`cargo bench --workspace --no-run`) statt in 32 Aufrufen (O-01).
- **MEMLOCK** (B-02): hartes Limit 8 MiB \[L\]. Die Entscheidung `FailClosed` bleibt (ENTSCHEIDUNGEN D-05). Der Runner startet unter `systemd-run --user -p LimitMEMLOCK=infinity` oder `prlimit`. Die Fehlermeldung des Stores nennt Limit, aktuellen Wert und den Hinweis auf `ulimit -l`.
- **Evidenz** (L-05): Absolute Pfade werden zu `<repo>` und `<data>` ersetzt. `env.txt` enthält `findmnt -T` für `TMPDIR`, `BENCH_DATA_DIR` und `target/`, Governor und Blockgerät.
- **Zeitbudget:** `competitive_kv` bekommt ein Cap von 20 min und speichert Teilergebnisse, damit 3 Stunden nicht ohne Daten verbrennen \[L, Rev. 4 §8.1\].

**Akzeptanz.** Der Einheitentest und der Parser-Test sind grün. Ein Messlauf legt `medium.json` je Bench ab. `findmnt` zeigt, dass Probe-Verzeichnis und Messverzeichnis identisch sind (schließt H-G). Der Runner setzt `ALLOW_FAST_FS` nirgends.

---

## 10. ST-7: Panic-Messung statt Panic-Umbau (K1)

**Verbindliche Zählung.** Der Compiler löst `cfg(test)` korrekt auf, ein Skript nicht:

```sh
cargo clippy -p <crate> --lib --keep-going --message-format=json -- \
  --cap-lints warn -W clippy::unwrap_used -W clippy::expect_used -W clippy::panic \
  -W clippy::todo -W clippy::unimplemented -W clippy::unreachable -W clippy::indexing_slicing
```

`--lib` ohne `--tests` schließt Testcode aus. `--cap-lints warn` senkt die crate-weiten `deny`-Attribute, damit gezählt statt abgebrochen wird. Gezählt wird je Crate und Lint-Code.

**Fallback ohne Toolchain.** `tools/panic_prod_count.py` zählt `.unwrap()`, `.expect(`, `panic!(`, `todo!(`, `unimplemented!(` und `unreachable!(` nach zwei Schritten: Dateien, die über `#[cfg(test)] mod x;` eingebunden sind, samt Unterverzeichnis fallen rekursiv heraus, ebenso `#[cfg(test)] mod x { … }`-Blöcke (Klammerzählung). Kommentarzeilen zählen nicht. Genau diese Auflösung fehlt in `panic_surface()`.

**Reparatur der bestehenden Skripte.** `zero_panic_analyzer.is_test_or_mock_path` erkennt den Dateinamen `tests.rs` und `#[tokio::test]`. `panic_surface()` im Runner wird durch die Fallback-Zählung ersetzt. Fixtures: `tests.rs` unter `cfg(test) mod`, Inline-Modul, `tests/`-Verzeichnis, Kommentarzeile.

**Ratsche.** `tools/baseline/panic_prod.json` hält je Crate die Zahl. Das Gate schlägt bei jeder Erhöhung an und senkt nie stillschweigend. Zielwert `contextra-store` = 0 (die drei Treffer sind Loom-Shims hinter `cfg(loom)`).

**Folgen für die Berichte.** P-01, P-02, P-04, O-06 und C-03 sind als **Messfehler** zu schließen. Die 513 echten Clippy-Fehler (C-02) in `vector`, `graph`, `text`, `crypto` bleiben ein eigener, real vorhandener Befund: Dort fehlt das crate-weite `deny`, und `--keep-going` macht ihn vollständig sichtbar. Offen bleibt die Herkunft der 40 Treffer in `contextra-ports` (Testhilfen in `src/`, \[H\]).

**Akzeptanz.** H-F ist entschieden, die Ratsche läuft in CI, die Fixture-Tests sind grün.

---

## 11. ST-8: Bench-Design der Store-Benches

Bis diese Punkte erledigt sind, werden aus Durability-Benches **keine** absoluten Zahlen oder Faktoren zitiert.

| Bench | Befund | Maßnahme |
| --- | --- | --- |
| `wal_bench` (`:24, 73, 121`) | `TempDir` und `Wal::open_with_config` in jeder Iteration, also Öffnungs- und Verzeichniskosten in jeder Zelle (D-08). | `iter_custom`, Setup außerhalb, ein `Wal` je Sample-Gruppe, `BenchDir` |
| `lsm_concurrency_bench` | Setup-Fehler am HEAD behoben (K2). Der TPS-Baseline-Kommentar (`:159`) hat kein Gate. Das Gate „TPS@16 ≥ 0,6·16·TPS@1“ war mit dem alten Fixanteil künstlich erfüllt. | Kommentar entfernen oder als `benches/baselines.toml` mit Gate führen. Skalierungsgate nur auf Medianen der setup-freien Messung, je Messklasse getrennt (M-PLP, M-CONSUMER), nie gemittelt (D-03). ID-Umbenennung in der Historie vermerken. |
| `redb_comparative_bench` | Faktor 20 bis 30 ohne belegte Äquivalenz (K5). | Vor jeder Aussage prüfen und in der Ausgabe ausweisen: Durability-Modus, HMAC und Verschlüsselung aktiv, Group-Fenster, Batchgröße, Medium. Zusätzliche Varianten (`WalNoHmac`, Fenster 0) trennen Software- von Sync-Kosten. |
| `lsm_commit_probe_bench` | existiert, Rolle laut D-04 (WP-S9) | 1 Writer × 1 000 Commits vor und nach ST-3. Bei 32 Writern darf die Gruppenbildung nicht schlechter werden. |
| `append_manual_sync` schneller 3-4× langsamer als `append_always_sync` | Messartefakt, kein Befund (Rev. 4 §5.1a \[L\]) | Erst nach ST-6 auf validiertem Medium neu bewerten |

**Statistik.** Bericht mit Median, Minimum und MAD, der Mittelwert nur ergänzend. Wiederholungen auf 5 erhöhen, wo der CV über 30 % liegt. Rangaussagen nur bei nicht überlappenden Konfidenzintervallen. Drei Läufe reichen für einen CV nicht, der als Entscheidungsgrundlage taugt.

**Akzeptanz.** Alle genannten Benches nutzen `BenchDir`. Der Group-Commit-Vorher-Nachher-Vergleich liegt für beide Messklassen vor. Nach D-03 darf p50 nicht schlechter und p99 höchstens 10 % schlechter werden.

---

## 12. ST-9: Repository-Hygiene und Randbefunde

| ID | Stand am HEAD | Maßnahme |
| --- | --- | --- |
| **E-02** | **Bestätigt \[Q\].** 10 Dateien `.wal_integrity_key` und 59 Dateien unter `evidence/…/tmp/` sind getrackt. Die Schlüssel stammen aus Wegwerf-Testverzeichnissen (pro Verzeichnis verschieden). `.gitignore` enthält `target/evidence`, aber nichts für `evidence/**/tmp/`. | `git rm -r --cached evidence/*/tmp`. `.gitignore`: `evidence/**/tmp/` und `**/.wal_integrity_key`. CI-Gate: `git ls-files` darf keines der Muster enthalten. Der Runner legt `tmp/` nie in die Evidenz. Rotation ist nicht nötig. Historienbereinigung nur, wenn die Policy sie verlangt \[O\]. |
| C-01 | `filtered_search_selectivity_bench` konvertiert mit `From` statt `TryFrom` \[L\] | `try_from` mit Fehlerbehandlung |
| C-02 | Clippy bricht je Crate ab, `contextra-store` wurde nie erreicht \[L\] | `cargo clippy --workspace --keep-going`. H-F liefert die Store-Zahl. |
| C-06 | 284 fmt-Diff-Blöcke in 102 Dateien \[L\] | `cargo fmt --all` als **erster, eigener** Commit |
| S-01 | `curve25519-dalek` 4.1.3 (RUSTSEC-2026-0620). Laut v2 nur bei Nightly-Build mit `avx512ifma` und `avx512vl` betroffen, Produktion (stable 1.89) nicht \[L, nicht neu geprüft\]. | Upgrade über `ed25519-dalek` 3.0.0 (`curve25519-dalek ^5`) \[L\]. Bis dahin Nightly-Deep-Schritte auf AVX-512-Hosts ohne diese Features. |
| S-02, S-04 | `lru` 0.16.4 und `tokio` 1.53.1 sind unsound, in `deny.toml` nicht ignoriert. Die Ausnahmen für `paste` und `rustls` sind tot. \[L\] | Aktualisieren oder mit Begründung und Ablaufdatum ignorieren. Tote Ausnahmen entfernen. |
| E-04 bis E-06, N-6 | Doku-Drift (HEAD-Angabe in `CLAUDE.md`), `INV-FSYNC-1` fehlt in `SPEC.md`, `docs/erasure/13-contextra-testkit.md` fehlt \[L\] | Errata in `SPEC.md` Anhang A statt stiller Korrektur (CLAUDE.md §1) |
| U-03 | Der Inventartext behauptet „alle erhalten Miri/ASan“, alle Schritte sind PENDING \[L\] | Aussage streichen oder belegen. Der Store gehört nicht in den Miri-Scope (`forbid(unsafe_code)`, ENTSCHEIDUNGEN D-05). |

---

## 13. Reihenfolge und Gesamtabnahme

```
ST-0 ─┬─> ST-1 ─> ST-2 ─┬─> ST-3 ─> (Messläufe gültig)
      │                 └─> ST-4
      ├─> ST-9 (E-02, fmt-Commit)         sofort, unabhängig
      ├─> ST-6 (9.1 bis 9.3)              parallel, Voraussetzung für Messungen
      ├─> ST-7                            sofort, unabhängig
      └─> ST-5, ST-8                      nach ST-1/ST-2 bzw. ST-6
```

| Phase | Inhalt | Ausstieg |
| --- | --- | --- |
| 1 | ST-0, E-02, fmt-Commit, ST-6 (Einheit, Parser, Signale), ST-7, nextest | H-A bis H-G entschieden, Schlüssel aus dem Index, Gate rechnet in µs |
| 2 | ST-1, ST-2, ST-3, ST-4 | Alle rund 140 Integrationsbinaries laufen. N-1-Matrix und die fünf Tests aus D-04 grün in drei Modi. |
| 3 | ST-5, ST-8, `BenchDir` in allen Store-Benches | `medium.json` je Bench |
| 4 | Randbefunde (ST-9), Errata | `deny`, `audit`, `fmt` grün, Doku konsistent |
| 5 | Messlauf wiederholen: Swap 0, MEMLOCK gesetzt, Deep-Schritte | Gültiger Bericht ohne PENDING |

**Gesamtabnahme vor der nächsten Evidenzrunde**

1. Alle Hypothesen H-A bis H-G sind als bestätigt oder widerlegt belegt.
2. `rg 'truncate_lock\.lock\(' crates/contextra-store/src` zeigt nur `lock_truncate`. `rg 'static .*(FAIL_|DELAY_)'` ist leer. `rg commit_mutex` zeigt nur Eintrittsphase und die vier Quiesce-Stellen.
3. Loom-Modell (`loom_group_commit`) ohne Befund, Crash-Matrix mit zwei Batches in Flug grün.
4. Ein Store-Stress-Lauf endet mit einer Ergebnisliste für jedes Binary (INV-EVID-1).
5. Der Einheitentest für das Fsync-Gate und der Parser-Test sind grün. Kein Skript setzt `ALLOW_FAST_FS`.
6. Panic-Ratsche läuft, `contextra-store` steht bei 0.
7. Lauf vollständig: 0 PENDING, 0 TIMEOUT, Logs und Lock-Hash abgelegt, Arbeitsbaum sauber, Pfade relativ.

---

## 14. Offene Entscheidungen \[O\]

1. **ST-3: Option A oder B**, durch eine zweite Person vor dem ersten Code-PR. Option D (Actor) als Folge-ADR.
2. **`ContextraError::WalPoisoned`** in `contextra-types` (Ring 0): SemVer-minor, Erratum, `#[non_exhaustive]`-Prüfung.
3. **`Regulated` verweigert `LocalFile`-Schlüssel** (ST-5). Entscheidung des Produkt-Owners, vgl. D-24.
4. **Lock-Ränge** 220, 250, 450, 550 als Vorschlag. Maßgeblich ist die Akquisereihenfolge laut Loom.
5. **Historienbereinigung** für E-02, falls die Policy sie verlangt.
6. **Herkunft der 40 Treffer in `contextra-ports`**, bevor die Ratsche dort eingeführt wird.
7. **Baseline-Historie der Bench-IDs** (`tps_writers` zu `commit_tps_writers`): vergleichbar machen oder neu beginnen.

---

## 15. Anhang: Nachprüfbarkeit meiner Nachrechnungen

Alles Folgende lässt sich ohne Toolchain am Klon wiederholen (HEAD `120e873be`):

- **T-01:** `sed -n 82,86p crates/contextra-testkit/src/bench_support.rs` zeigt `as_secs_f64() * 1_000.0`. Zeile 7 definiert die Schwelle in Mikrosekunden.
- **N-1:** `sed -n 530,545p crates/contextra-store/src/lsm/ops/write.rs` (Guard `:534`, `truncate` `:538`) und `sed -n 861,863p crates/contextra-store/src/wal/io.rs` (zweites `lock().await`).
- **D-05:** `sed -n 829p` und `sed -n 969p` auf `write.rs`, dazu `sed -n 52,56p crates/contextra-store/src/lsm/mod.rs`.
- **K1:** Beide Zählskripte (`tools/zero_panic_analyzer.py --crate contextra-store --json`, `panic_surface()` in `contextra_bench_all.py:814-826`) zeigen die Klassifikationslücke. Die Neuzählung folgt dem Algorithmus aus ST-7.
- **K2:** `sed -n 36,46p crates/contextra-store/benches/lsm_concurrency_bench.rs` (`Instant::now()` nach `LsmStorage::new`) gegen `git show ff2c2a41c:crates/contextra-store/benches/lsm_concurrency_bench.rs` (Setup in `iter`).
- **K3:** `rg -l require_real_fsync crates tools benchmarks` nennt nur `fs_bench`, `sys_bench`, `bench_support` und den Runner.
- **K4:** `sed -n 286,291p crates/contextra-store/src/lsm/ops/write.rs`.
- **E-02:** `git ls-files | rg wal_integrity_key | wc -l` ergibt 10.

Nicht nachgeprüft sind die als \[L\] markierten Aussagen aus den Berichten (Logzeilen, Clippy-Zahlen, Advisory-Details). Jede Laufzeitaussage dieser Spezifikation hat ihren Reproduktionsschritt in ST-0 und bleibt bis dahin eine Quelltextaussage.
