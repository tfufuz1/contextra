# Contextra: Implementierungsspezifikation zur Stabilisierung (v2, vertieft)

**Grundlage:** Befundbericht `bench-20261129T200542Z-befunde-v4.md` (Lauf `bca05eadf`), Evidenzanalyse `BENCHMARK_EVIDENCE_ANALYSE_2026-11-28_Rev4.md` (Lauf `ff2c2a41c`)
**Code-Stand:** `c7189b8d7` (HEAD, am 30.11.2026 geklont und gelesen)
**Rolle:** Principal Rust Engineer (Durability, Concurrency, Speicherkern)
**Normrahmen:** `AGENTS.md` (Regeln 1–10), `CLAUDE.md`, `docs/SPEC.md`. Persistenzformate und Normen ändern sich nur über Migration beziehungsweise Erratum.
**Ersetzt:** v1 dieser Spezifikation (Grundlage dort: Befundbericht v3).

**Legende:** **[V-Q]** am Quelltext gelesen, nicht ausgeführt · **[V-L]** an Logs/Evidenz verifiziert · **[V-A]** an externer Quelle verifiziert (Advisory-DB, crates.io-Index) · **[H]** Hypothese, mit Falsifikationstest · **[O]** offen, Entscheidung nötig.

**Grenze dieser Fassung.** In der Analyse-Sandbox fehlt `cargo` (1 Kern, 3 GiB RAM, 9 GiB Platz; ein Store-Build ist dort nicht vertretbar). Nichts wurde ausgeführt. Jede Aussage zum Laufverhalten ist ein Quelltextbeleg plus ein **Reproduktionsschritt, der vor der Änderung rot sein muss** (Abschnitt 3, WP-0).

---

## 0. Änderungen gegenüber v1

### 0.1 Neue, am Quelltext belegte Befunde

| ID | Schwere | Befund | Beleg |
| --- | --- | --- | --- |
| **N-1** | **Blocker** | **Self-Deadlock bei jedem WAL-Append-Fehler.** `Wal::truncate` nimmt `truncate_lock` (nicht reentrant, `tokio::sync::Mutex`). Beide Commit-Pfade rufen `truncate` im Fehlerfall auf, **während sie den `truncate_lock`-Guard noch halten**: Einzelpfad, Gruppenpfad und (über `truncate`) `recover_from_poison`. Der Leader hält dabei `commit_mutex`: alle weiteren Commits dieses Stores blockieren dauerhaft. | `wal/io.rs:861-862` (Lock in `truncate`); `lsm/ops/write.rs:534` (Guard) → `:538` (`truncate`) → `:544` (`recover_from_poison`); `lsm/group_commit.rs:11-26` (Guard als Parameter) → `:26` (`truncate`) → `:32` (`recover_from_poison`); `wal/mod.rs:986` |
| **N-2** | Blocker | **N-1 erklärt K-4 vollständig.** `test_lsm_commit_append_failure_restores_hmac` löst über `simulate_wal_append_failure_for_test` (`FAIL_APPEND_FOR_TX = u64::MAX`) genau diesen Pfad aus. libtest druckt Fehlerdetails (`panicked at`, `left/right`) und die Schlussausgabe erst nach Ende **aller** Tests; ein hängender Test verhindert beides. Im Einzelthread-Lauf `t1#2` endet das Log exakt bei diesem Test (Zeile 945, `… ... ` ohne Ergebnis). In den anderen Modi stehen er und zwei langsame Tests als „running for over 60 seconds“ am Logende. | `046_stress__store.log:712-714, 945, 1350-1352, 1761-1763` **[V-L]**; Mechanismus **[V-Q]**, Ausführung **[H]** (WP-0, H-A) |
| **N-3** | Hoch | **Evidenzlücke größer als berichtet.** Jeder Modus führt nur `Running unittests src/lib.rs` (240 Tests). Die rund 140 Integrationsbinaries (`crash_*`, `wal_*`, `group_commit_*`, `chaos_*`, `fsync_*`, `manifest_*`) liefen **in keinem Modus**, weil `cargo test` nach dem hängenden Lib-Binary nie zu ihnen kam. Genau die Durability-Tests des Stores sind ungeprüft. | `046_stress__store.log:472, 882, 1111, 1521` (je ein `Running`), Binary-Liste Zeile 2 und 307 |
| **N-4** | Hoch | **Fehlschläge, die kein Hänger sind.** Aus den Fehlschlägen in `par#1`, `t2n#3`, `par#4` lässt sich ohne Fehlertext nur ein Mechanismus ableiten, keine Ursache. Der Mechanismus ist konkret: Es existieren **sieben** prozessglobale Fault-Statics, nicht vier (v1 nannte `FAIL_APPEND_FOR_TX`, `DELAY_APPEND_FOR_TX`, `DELAY_APPEND_MS`, `FAIL_SYNC_ONCE`). Zusätzlich: `FAIL_TRUNCATE_ONCE`, `FAIL_APPEND_AFTER_PARTIAL_BYTES`, `FAIL_APPEND_PARTIAL_ONCE` (`wal/mod.rs:351-359`). 9 Quelldateien und 14 Integrationstest-Dateien nutzen sie. `test_fault_injection_recover_from_poison` ist ein **Torn-Write**-Test (Ursache `TornWrite`), kein fsync-Test, und `FAIL_APPEND_AFTER_PARTIAL_BYTES` wird dort nie zurückgesetzt. | `wal/mod.rs:346-359`, `wal/open_heal_tests.rs:310-361`; Nutzerliste per `rg` über `src` und `tests` |
| **N-5** | Hoch | **v1-Design für Option A (WP-2) war unvollständig.** Frühere Freigabe von `commit_mutex` verletzt fünf bisher implizite Invarianten (H1–H5 in Abschnitt 5.2), darunter Durability-Verlust bei WAL-Rotation und falsches Vergessen von SSI-Einträgen. v1 sah dafür keinen Mechanismus vor. | Abschnitt 5.2 |
| **N-6** | Mittel | **`INV-FSYNC-1` ist im Code definiert** (`contextra-durable-fs/src/health.rs:8-9`, `lib.rs:12`, `AGENTS.md` von `durable-fs` und `sys`), nicht in `docs/SPEC.md`. Der Code zitiert zusätzlich `SPEC §18.4` und `SPEC §12.1` (`health.rs`, `wal/mod.rs:994`); beide Verweise laufen ins Leere. Erratum statt Suche (WP-12). | `rg INV-FSYNC` |
| **N-7** | Mittel | **`recover_from_poison` setzt `INV-FSYNC-1` bereits um.** Nur `TornWrite` ist behebbar; `FsyncFailed`, `WriteFailed`, `TruncateFailed`, `HmacChainDiverged` sind irreversibel (`wal/mod.rs:30-41, 992-996`). v1 beschrieb Invariante 4 („Poison überlebt keinen Neustart“) unscharf: Poison ist reiner RAM-Zustand; relevant ist, dass der Neustart über Replay mit HMAC-Prüfung entscheidet. | `wal/mod.rs:30-41, 986-1043` |
| **N-8** | Mittel | **Der Runner hat bereits `finally`, Hang- und Speicher-Erkennung.** `try/except KeyboardInterrupt/Exception/finally` und die Schleife PENDING → ABGEBROCHEN existieren (`contextra_bench_all.py:2370-2396`), ebenso `run_proc(..., mem_limit_mb)` und `hangs`. Die 106 PENDING-Einträge ohne `abbruchgrund` sind nur erklärbar, wenn der Prozess **hart beendet** wurde (SIGKILL/Terminal-Ende; kein Handler für SIGTERM/SIGHUP). Die Zwischenstände werden bei jedem Schritt mit `write_reports(...)` geschrieben und sehen **final** aus (`duration_min` gesetzt, Zeile 2370). Das erklärt den vermeintlichen Widerspruch in v4 §4.1 vollständig. `TEST_TIMEOUT = 3600` s je Modus ist für einen Hänger viel zu hoch (Zeile 102, 1291). | `tools/contextra_bench_all.py:102, 1291, 2370-2396` |
| **N-9** | Mittel | **`.config/` steht in `.gitignore`.** Eine `nextest`-Konfiguration an dem Standardpfad `.config/nextest.toml` würde nie versioniert. Zudem existiert `.unwrap-baseline.json` (v1: „wiederverwenden“) **nicht**. | `.gitignore`, `ls .unwrap-baseline.json` |

### 0.2 Korrekturen an v1

| Nr. | v1-Aussage | Korrektur |
| --- | --- | --- |
| C-1 | Z. 868 `prepare_batch` | **Z. 858.** Z. 829, 881, 969 stimmen (`write.rs`). |
| C-2 | Neue Sperre `wal_append_gate` (Rang 210) unter `commit_mutex`, Sichtbarkeit nach erneutem `commit_mutex` | Zu wenig. Es braucht ein **Ticket-Gate** (Rang 250, Handoff-Warteschlange), das Prepare, Append, Apply und Sichtbarkeit gemeinsam ordnet, plus `quiesce` für vier weitere `commit_mutex`-Nutzer. Details Abschnitt 5. |
| C-3 | Poison-Rollback: „bei fsync-Fehler kein Rollback der Kette“ | Der `Drop`-Guard rollt die Kette bei **jedem** nicht committeten Pfad zurück (`write.rs:508-512, 747-753`). Das ist bei irreversiblem Poison harmlos. Spezifiziert wird stattdessen die Invariante „nach Poison keine Schreiboperation“. |
| C-4 | Fsync-Check mit `strace -c`, nur Regex und Locale korrigieren | `strace -c` misst CPU-Zeit (T-02). Neu: Rohzeilen mit `-T` (Wanduhrzeit je Aufruf). Abschnitt 8.2. |
| C-5 | `S-01` Hoch, Upgrade „zu prüfen“ | **[V-A]** Betroffen sind 4.0.0–4.1.3 **nur bei Nightly-Build und CPU mit `avx512ifma`+`avx512vl`**. Produktion (Pin 1.89.0 stable) ist nicht betroffen; Nightly-Deep-Schritte des Runners sind es auf AVX-512-Hosts. Upgrade ist verfügbar: `ed25519-dalek 3.0.0` verlangt `curve25519-dalek ^5.0.0`; `5.1.0` ist veröffentlicht. Abschnitt 11. |
| C-6 | Panic-Ratsche über Clippy-Zahlen | `contextra-store` hat crate-weit `#![deny(clippy::unwrap_used, expect_used, panic, …)]` (`lib.rs:35-43`). Clippy bricht dort hart ab; eine Zahl entsteht nur mit `--cap-lints warn` oder über `tools/zero_panic_analyzer.py`. Abschnitt 10. |
| C-7 | `fault_injection_recover_from_poison` als fsync-Poison-Test | Torn-Write-Test (N-4). |

---

## 1. Leitprinzipien

1. **Rot vor grün.** Jeder Fix beginnt mit einem Test, der den Fehler reproduziert; die rote Ausgabe steht im PR.
2. **Kein Abschwächen von Tests** (AGENTS Regel 9). Eine Änderung an Test-**Mechanik** (Sleep → Latch, global → Instanz) ist zulässig, wenn Assert-Text und Semantik wörtlich unverändert bleiben; der PR benennt das.
3. **Fail-closed.** Fehler führen zu typisiertem Abbruch, nie zu stillem Teilerfolg, `panic!` oder Hänger.
4. **Fault-Injection ist Instanzzustand, nie Prozesszustand.**
5. **Sperrbesitz ist Typ, nicht Konvention.** Jede Funktion, die unter einer Sperre laufen muss, nimmt einen Zeugen (`&TruncateGuard`, `&CommitGuard`). Doppeltes Sperren desselben Mutex wird damit unkompilierbar (Lehre aus N-1).
6. **Jede Garantie hat einen Wächter** (Test, Lint, CI-Schritt), jede Doku-Invariante einen benannten Test.
7. **Ein Arbeitspaket pro PR** (AGENTS Regel 10), Doku-HEAD im PR angeben.
8. **Persistenzformate bleiben stabil** (AGENTS Regel 3). Kein WP dieser Spezifikation ändert WAL-, SSTable- oder Manifest-Format.
9. **Evidenz vor Aussage.** Ein Lauf ohne `test result` je Binary ist rot („ABGEBROCHEN“), nie grün oder leer.

---

## 2. Arbeitspaket-Übersicht

| WP | Titel | Befunde | Schwere | Ort |
| --- | --- | --- | --- | --- |
| WP-0 | Baseline und Falsifikation der Hypothesen | N-2, N-3, K-3, K-4 | Voraussetzung | Umgebung |
| **WP-1A** | **Append-Fehlerpfad: Self-Deadlock beheben** | **N-1, N-2** | **Blocker** | `contextra-store` (`wal`, `lsm`) |
| WP-1 | Fault-Injection pro Instanz | D-04, D-06, N-4 | Blocker | `contextra-store` |
| WP-2 | Group-Commit: Ticket-Gate, `commit_mutex` nicht über I/O | D-05, N-5 | Blocker | `contextra-store`, `contextra-mvcc` |
| WP-3 | Fsync-/Poison-Semantik nachweisen | D-04 | Blocker | `contextra-store`, `durable-fs` |
| WP-4 | Test-Runner, Hänger, Evidenzlücke | L-01, N-3, N-8 | Hoch | Runner, nextest |
| WP-5 | WAL-Integritätsschlüssel | D-02, D-03 | Hoch | `contextra-store` |
| WP-6 | Mess- und Gate-Kette des Bench-Tools | Abschn. 2, B-01..03, D-01, L-04, L-05 | Hoch | `testkit`, `tools/` |
| WP-7 | Repository-Hygiene und Schlüsselmaterial | E-02, E-03, L-05 | Blocker | Repo |
| WP-8 | Panic-Oberfläche im Durability-Pfad | P-01..P-04, C-03 | Hoch | `contextra-store` u. a. |
| WP-9 | Statische Gates: Build, Clippy, fmt, CI | C-01..C-06 | Hoch | Workspace |
| WP-10 | Supply Chain | S-01..S-05 | Hoch/Mittel | `Cargo.lock`, `deny.toml` |
| WP-11 | Dokumentation, Errata, Aussagen | U-03, E-04..E-06, N-6 | Mittel | `docs/`, `CLAUDE.md` |

Nummerierung WP-1 bis WP-11 entspricht v1 (WP-1…WP-11 dort ebenfalls), neu ist nur **WP-1A**; dessen Reihenfolge steht vor WP-1.

**Abhängigkeiten**

```
WP-0 ─┬─> WP-1A ─┬─> WP-1 ─┬─> WP-3
      │          │         └─> WP-2 ──> (Stress-/Bench-Läufe gültig)
      │          └─> WP-4 (nextest sofort; Runner-Teil unabhängig)
      ├─> WP-7   (sofort, unabhängig)
      ├─> WP-6   (parallel; Voraussetzung für Messungen)
      └─> WP-9 (fmt-Commit zuerst) ─> WP-8 ─> WP-10, WP-11
             WP-5 nach WP-1 (gleicher Bereich `wal/`), vor WP-8 im Modul `wal/`
```

| Phase | Inhalt | Ausstiegskriterium |
| --- | --- | --- |
| **1 (sofort)** | WP-0, WP-7, WP-6 (Einheit, Parser, Signal), WP-4 (nextest), fmt-Commit | Baseline belegt H-A/H-B; Schlüssel aus Index; Bench-Gate rechnet in µs |
| **2 (Blocker)** | WP-1A, WP-1, WP-2, WP-3 | 140 Integrationsbinaries laufen; alle Tests aus N-1..N-4 grün in drei Modi |
| **3 (Gates)** | WP-9, WP-8, WP-5 | CI „required“; Durability-Pfad ohne Panic-Stellen |
| **4 (Hygiene)** | WP-10, WP-11 | `deny`/`audit` grün; Doku konsistent |
| **5 (Nachweis)** | Messlauf wiederholen (Swap frei, MEMLOCK), Deep-Schritte | Gültiger Bericht ohne PENDING |

---

## 3. WP-0: Baseline und Falsifikation der Hypothesen

**Ziel.** Bevor Code geändert wird, müssen die Hypothesen **widerlegbar** getestet sein. Jede hat eine erwartete Beobachtung, die sie bestätigt, und eine, die sie widerlegt.

**Voraussetzungen.** Toolchain 1.89.0 über conda-forge (`CLAUDE.md` §3: `micromamba create -p $HOME/rust189 -c conda-forge rust=1.89`). Weicht der Lauf auf `RUSTUP_TOOLCHAIN=stable` aus, benennt der PR das. `cargo-nextest` installieren (`cargo install cargo-nextest --locked`, `crates.io` ist erreichbar).

Gemeinsame Feature-Menge: `F=fault-injection,inspect,legacy-wal-key,test-hooks`.

| ID | Hypothese | Experiment | Bestätigt, wenn | Widerlegt, wenn |
| --- | --- | --- | --- | --- |
| **H-A** | N-1: Self-Deadlock im Fehlerpfad | `timeout 90 cargo test --release -p contextra-store --locked --features $F --lib -- --test-threads=1 --nocapture lsm::tests::commit_tests::test_lsm_commit_append_failure_restores_hmac` | `rc=124` (Timeout). Danach `gdb -p <pid> -batch -ex 'thread apply all bt'` oder `tokio-console` zeigt eine Task, die in `Wal::truncate` auf `Mutex::lock` wartet. | Test endet in <5 s (grün oder rot) |
| **H-B** | N-4: Cross-Test-Interferenz über Statics erklärt `par`/`t2n`-Fehlschläge | Dieselben vier Tests (`wal_fsync_failure_poisons_handle`, `fault_injection_recover_from_poison`, `system_pressure_wal_queue_backpressure_transition`, `blocking_pool_load_triggers_pressure`) einmal mit `cargo test … --test-threads=16`, einmal mit `cargo nextest run -p contextra-store --features $F --lib -E 'test(<name>)' --retries 0` (nextest startet **einen Prozess je Test**, Statics sind damit isoliert) | Fehlschläge unter `cargo test`, grün unter nextest | Auch unter nextest rot: **echter Defekt**, eigenes Ticket vor WP-3 |
| **H-C** | D-05: Leader hält `commit_mutex` über I/O | `… --lib -- --test-threads=1 group_commit_leader_releases_commit_mutex` (mit `timeout 60`) | `FAILED`, Meldung `commit_mutex must be released during group commit leader disk I/O` | Test grün |
| **H-D** | N-3: 140 Integrationsbinaries ungeprüft | Nach WP-1A: `cargo nextest run -p contextra-store --features $F --no-fail-fast` | Vollständiger Lauf, Liste echter Rotfälle | Alle grün |
| **H-E** | Wanduhr-Tests sind lastabhängig (`test_blocking_pool_load_triggers_pressure`, `…_wal_queue_backpressure_transition`) | 20 Wiederholungen: einmal leerer Host, einmal parallel zu `stress-ng --cpu 8` | Fehlerrate steigt unter Last | Rate gleich |

**Ablage.** `evidence/<datum>-baseline-store/README.md` mit Befehl, Exit-Code, Laufzeit und letzten 200 Zeilen je Experiment. Pfade relativ (kein `/home/…`).

**Akzeptanz.** Jede Hypothese ist als bestätigt oder widerlegt markiert. Bei H-A bestätigt gilt WP-1A als Blocker für alles Weitere; bei widerlegt: Ursache des Hängers neu suchen, WP-4 bleibt gültig.

---

## 4. WP-1A: Append-Fehlerpfad: Self-Deadlock beheben

### 4.1 Ist-Zustand [V-Q]

```text
Wal::truncate(&self, ..)                      // wal/io.rs:861
    let _g = self.truncate_lock.lock().await;  // :862  (tokio::sync::Mutex, nicht reentrant)

single_commit_path  (write.rs)
    let truncate_guard = wal.truncate_lock.lock().await;        // :534
    wal.append_batch_locked(..)  -> Err
    wal.truncate(start_offset, prev_hmac).await                  // :538  ← lockt erneut: Deadlock
    wal.recover_from_poison().await                              // :544  ← lockt über truncate erneut

execute_group_commit_append (group_commit.rs)
    fn(.., truncate_guard: MutexGuard<'_, ()>, ..)               // Guard gehalten
    wal.truncate(start_offset, start_hmac).await                 // :26   ← Deadlock
    wal.recover_from_poison().await                              // :32
    drop(truncate_guard)                                         // erst danach
```

Das Muster `*_locked(&guard)` existiert bereits für Append (`append_batch_locked`, `enqueue_append_batch_locked`), wurde aber für `truncate` und `recover_from_poison` nie angelegt.

Weitere Beobachtung in `recover_from_poison` (`wal/mod.rs:1025-1035`): Das Poison wird **vor** dem Truncate auf 0 zurückgesetzt („temporarily“), damit der Flusher den Befehl annimmt. In diesem Fenster kann ein nicht serialisierter Append durchrutschen. Heute schützt nur die Aufrufer-Disziplin (Guard gehalten, siehe oben), also dieselbe Konvention, die N-1 verursacht hat.

### 4.2 Zielbild

**Zeugentyp statt Konvention.**

```rust
// wal/io.rs  (neu)
pub struct TruncateGuard<'a> {
    wal_id: u64,                           // Identität des Wal (rotierte Segmente haben eigene IDs)
    _g: tokio::sync::MutexGuard<'a, ()>,
}
impl Wal {
    pub async fn lock_truncate(&self) -> TruncateGuard<'_>;               // einziger Konstruktor
    fn check(&self, g: &TruncateGuard<'_>) -> Result<()>;                 // wal_id == self.id, sonst Err(Internal)

    pub async fn truncate(&self, off: u64, hmac: [u8; 32]) -> Result<()> {
        let g = self.lock_truncate().await;
        self.truncate_locked(&g, off, hmac).await
    }
    pub async fn truncate_locked(&self, g: &TruncateGuard<'_>, off: u64, hmac: [u8; 32]) -> Result<()>;
    pub async fn recover_from_poison_locked(&self, g: &TruncateGuard<'_>) -> Result<()>;
    pub async fn append_batch_locked(&self, b: PreparedBatch, g: &TruncateGuard<'_>) -> Result<()>; // Signatur angleichen
}
```

- `execute_group_commit_append` und `single_commit_path` nehmen/halten `TruncateGuard` und rufen nur `*_locked`.
- `wal_id` verhindert den zweiten Fehlerfall: Guard von Segment A, Aufruf auf rotiertem Segment B.
- Die öffentlichen Nicht-`_locked`-Varianten bleiben für Aufrufer ohne Guard (Recovery, Tests).

**`recover_from_poison_locked` ohne Poison-Fenster.** Statt `poison_state.store(0)` vor dem Truncate: Der Flusher akzeptiert den Befehl `Truncate { allow_when_torn: true }` auch im Zustand `TornWrite`. Das Poison wird erst **nach** erfolgreichem Truncate per `compare_exchange(TornWrite → 0)` gelöscht. Schlägt Truncate fehl, bleibt der Zustand unverändert (der Flusher setzt bei Truncate-Fehler ohnehin `TruncateFailed`, irreversibel). **[O]** Vor Umsetzung den `Truncate`-Arm in `flusher.rs` lesen (dort ist die Poison-Prüfung für Befehle; `FAIL_SYNC_ONCE` an Zeile 763 gehört vermutlich zu diesem Pfad).

**Fehlerpfad-Semantik (verbindlich).** Nach `append_batch_locked` = `Err`:

1. Ursache `FsyncFailed`, `WriteFailed`, `TruncateFailed`, `HmacChainDiverged` (irreversibel): **kein** Truncate-Versuch, kein `recover_from_poison`. Aufrufer erhält typisierten Fehler (WP-3). Truncate nach fehlgeschlagenem fsync ist unsicher (Seitenzustand unbekannt).
2. Ursache `TornWrite`: `truncate_locked(start_offset, start_hmac)` und `recover_from_poison_locked` unter demselben Guard; Erfolg → Commit schlägt dennoch fehl (kein Teil-Ack), HMAC-Kette zurückgerollt, Handle wieder nutzbar.
3. Kein Poison (z. B. injizierter Fehler vor dem Schreiben): Rollback der HMAC-Kette, Commit schlägt fehl.

### 4.3 Tests (rot vor grün)

Neue Datei `tests/append_failure_no_deadlock.rs`, jede Variante in `tokio::time::timeout(10 s, …)`, bei Timeout `panic!` mit Task-Dump:

| Matrix | Werte |
| --- | --- |
| Durability-Modus | `Full`, `WalNoHmac`, `MemoryOnly` |
| Pfad | `group_commit_window_micros = 0` (Einzelpfad), `= 500` (Gruppenpfad, ein Leader), `= 500` mit 8 parallelen Committern |
| Fehlerart | Append-Fehler vor Schreiben, Torn Write, fsync-Fehler |

Erwartung je Zelle: Commit liefert `Err`, **kein Timeout**; danach (Fehlerart ≠ fsync) ist ein weiterer Commit auf demselben Store erfolgreich, `last_hmac` entspricht dem Zustand vor dem Fehler; bei fsync-Fehler schlägt jeder weitere Append mit dem Poison-Fehler fehl, ohne zu blockieren.

Zusätzlich:

- `truncate_locked_rejects_foreign_guard`: Guard eines anderen `Wal` → `Err(Internal)`.
- `recover_from_poison_has_no_unpoisoned_window`: parallel zu `recover_from_poison_locked` ein Append-Versuch; Erwartung: Append scheitert, bis die Wiederherstellung abgeschlossen ist.
- Compile-fail-Test (`trybuild`): `truncate()` (selbstlockend) unter gehaltenem `TruncateGuard` ist nicht verboten, aber `truncate_locked` ohne Guard kompiliert nicht. Zusätzlich Review-Regel: Im Modul `lsm/` ist `Wal::truncate` und `Wal::recover_from_poison` (Nicht-`_locked`) per `clippy.toml` `disallowed-methods` verboten.
- Crash-Test (AGENTS Regel 4): Prozess-Kill nach `truncate_locked`, vor `recover_from_poison_locked`-Ende; Recovery liefert gültigen HMAC-Präfix.

**Akzeptanz.** `test_lsm_commit_append_failure_restores_hmac` endet grün in <1 s in allen drei Modi; die 18 Matrixzellen sind grün; `rg "wal\.truncate\(|recover_from_poison\(\)" crates/contextra-store/src/lsm` liefert nichts.

---

## 5. WP-1: Fault-Injection pro Instanz

### 5.1 Inventar [V-Q]

| # | Static | Ort | Gating | Wirkung / Leck |
| --- | --- | --- | --- | --- |
| 1 | `FAIL_APPEND_FOR_TX: AtomicU64` | `wal/mod.rs:346` | **ungated** (Auswertung `io.rs:486` gated) | `u64::MAX` = jeder Append im Prozess (`io.rs:490`, `engine.rs:191`); Einmal-Auslöser wird vom ersten Treffer **irgendeines** Tests verbraucht |
| 2 | `DELAY_APPEND_FOR_TX` | `wal/mod.rs:347` | ungated | Match nur über `tx_id`; Test-TxIds (`10`, `2`) sind prozessweit nicht eindeutig |
| 3 | `DELAY_APPEND_MS` | `wal/mod.rs:348` | ungated | Wert bleibt nach Assert-Fehler stehen (kein RAII) |
| 4 | `FAIL_TRUNCATE_ONCE` | `wal/mod.rs:351` | `fault-injection` | prozessweit verbraucht |
| 5 | `FAIL_APPEND_AFTER_PARTIAL_BYTES` | `wal/mod.rs:355` | `fault-injection` | Wert `10` wird von `test_fault_injection_recover_from_poison` nie zurückgesetzt |
| 6 | `FAIL_APPEND_PARTIAL_ONCE` | `wal/mod.rs:359` | `fault-injection` | prozessweit verbraucht |
| 7 | `FAIL_SYNC_ONCE: AtomicBool` | `wal/flusher.rs:14` | Auswertung gated, Deklaration **prüfen** | `compare_exchange` an drei Stellen (`:415` Append, `:576` Seal, `:763`); jeder Flusher im Prozess kann ihn verbrauchen, auch der eines Seal im Nachbartest |

Nutzer: 9 Quelldateien (`lsm/engine.rs`, `lsm/tests/commit_tests.rs`, `wal/flusher.rs`, `wal/io.rs`, `wal/mod.rs`, `wal/open_heal_tests.rs`, `wal/tests/{flusher,hmac,io}_tests.rs`) und 14 Integrationstest-Dateien (`commit_core_batch_rollback`, `commit_rollback_batch_scoped`, `disk_full_during_write`, `group_commit_{fault_injection,flush_race,overlapping_batch_rollback,test}`, `metrics_sink_test`, `wal_{flusher_rollback,hmac_rollback_race,lifecycle_crash_point_matrix,poison_causes,torn_write_fault_injection,truncate_ordering}`). Jede Integrationstest-Datei ist ein eigener Prozess; interferieren können dort nur Tests **derselben** Datei.

### 5.2 Zielbild

```rust
// crates/contextra-store/src/wal/fault.rs   (neu, #[cfg(feature = "fault-injection")])
#[derive(Clone, Default)]
pub struct WalFaults(Arc<State>);

#[derive(Default)]
struct State {
    append:   Mutex<Vec<Rule>>,        // Reihenfolge = Auslösepriorität
    sync_fail: AtomicU32,              // Anzahl ausstehender fsync-Fehler
    sync_errno: AtomicI32,
}
pub enum TxMatch { Any, Tx(u64), Nth(u32) }
pub enum Action {
    Fail(io::ErrorKind),               // Fehler vor dem Schreiben
    PartialWrite { bytes: usize },     // Torn Write (ersetzt Statics 5 und 6)
    FailTruncate,                      // ersetzt Static 4
    Block(Latch),                      // deterministisch statt Sleep (ersetzt 2 und 3)
}
impl WalFaults {
    pub fn arm(&self, m: TxMatch, a: Action) -> FaultGuard;      // RAII: Drop entfernt die Regel
    pub fn fail_next_syncs(&self, n: u32, errno: i32) -> FaultGuard;
}
pub struct Latch { /* entered: Notify, release: Notify */ }
impl Latch { pub async fn entered(&self); pub fn release(&self); }
```

- **Besitz.** `WalFaults` gehört zum `LsmStorage` (bzw. zu `WalOptions` bei direkter Nutzung von `Wal`) und wird **jedem** `Wal` übergeben, das der Store öffnet, auch nach Rotation (`recovery.rs`, `compaction.rs`). Zugriff: `LsmStorage::faults()`, `Wal::faults()`.
- **`TxMatch::Any`** wirkt nur innerhalb der eigenen Instanz. Die Magic Number `u64::MAX` entfällt.
- **`Latch` statt Sleep.** Der Test `test_group_commit_leader_releases_commit_mutex_during_disk_io` ersetzt `DELAY_APPEND_MS=500` samt `sleep(50 ms)`/`sleep(100 ms)` durch `latch.entered().await` (Leader ist nachweislich im Append) und `latch.release()`. Der Assert (`commit_mutex.try_lock().is_ok()`, Meldungstext) bleibt **wörtlich**; nur Injektion und Synchronisation ändern sich (Prinzip 2). Das beseitigt zugleich eine Lastabhängigkeit: Unter Last kann der 100-ms-Sleep enden, bevor der Leader den Append erreicht.
- **Produktionsbuild.** Ohne Feature enthält die Binärdatei keinen Fault-Code. Nachweis in CI: `cargo build --release -p contextra-store` (Default-Features) und `nm -C target/release/libcontextra_store.rlib | rg 'WalFaults|FAIL_|DELAY_'` leer; Feature-Matrix-Test `no_test_hooks_in_release_api.rs` (existiert bereits) um `fault-injection` erweitern.
- **`restore_wal_file_handle_for_test`** (`engine.rs:203-206`) und die zwei `simulate_*`-Funktionen (`:187-200`) werden zu dünnen Wrappern über `faults()` und danach entfernt, sobald alle Aufrufer migriert sind.

### 5.3 Vorgehen

1. `WalFaults`, `FaultGuard`, `Latch`, Durchreichen an Flusher und `Wal` (`flusher.rs` bekommt `faults.take_sync_failure()` an den drei Stellen **über `sync_or_poison()`**, siehe WP-3).
2. Alle 23 Nutzerdateien migrieren, Tests per `FaultGuard` statt `store(0)` am Ende.
3. Statics 1–7 löschen. Es gibt keinen Zwischenzustand mit beiden Mechanismen.
4. Gate `tools/check_no_global_faults.py` (CI): Unter `crates/*/src/**` (ohne `tests/`, ohne `#[cfg(test)]`-Module) sind `static … Atomic…` verboten, deren Name `FAIL_`, `DELAY_`, `INJECT_`, `SIMULATE_` oder `_ONCE` enthält. Allow-Liste leer.

### 5.4 Tests

- `faults_are_instance_local`: zwei `Wal`-Instanzen, `fail_next_syncs(1)` auf A trifft B nicht.
- `any_match_does_not_leak_across_stores`: 16 parallele Stores, einer mit `TxMatch::Any`; genau ein Append schlägt fehl.
- `faults_survive_wal_rotation`: Regel am Store, Rotation, Regel wirkt auf das neue Segment.
- `fault_guard_removes_rule_on_panic`: Regel wird beim Unwind entfernt.
- Die vier Tests aus H-B laufen 50-mal parallel (`--test-threads=16`) ohne Fehlschlag.

**Akzeptanz.** `rg "static .*(FAIL_|DELAY_)" crates/contextra-store/src` leer; H-B-Tests grün unter `cargo test` und `cargo nextest`; Gate in CI.

**Zusatz zu den zwei Wanduhr-Tests** (H-E): `test_blocking_pool_load_triggers_pressure` (`system_pressure.rs:349`, 512 `spawn_blocking`, reales 2-s-Fenster) und `test_system_pressure_wal_queue_backpressure_transition` (`commit_tests.rs:319`, 600 Tasks, reales 5-s-Limit) hängen von Wanduhr und globalen Ressourcen ab. Maßnahme: nextest-Gruppe `heavy` mit `max-threads = 1` (WP-4); Fenster aus der `ClockPort` des Stores statt `std::time::Instant`; bei H-E bestätigt zusätzlich deterministische Variante mit `tokio::time::pause` für den Monitor und einem injizierten Pool-Zähler statt realer Threads. Der Test wird dabei nicht abgeschwächt: Er prüft weiterhin „Monitor reagiert auf Sättigung“.

---

## 6. WP-2: Group-Commit: Ticket-Gate, `commit_mutex` nicht über I/O

### 6.1 Ist-Zustand [V-Q]

| Zeile (`lsm/ops/write.rs`) | Schritt |
| --- | --- |
| 334 | `commit_mutex.lock()`; Validierung, Seq-Vergabe (`prepare_commit_ops`), `record_commit_keys_with_seq` im SSI-Log |
| 819 | `drop(commit_lock)` vor dem Linger |
| 829 | `commit_mutex.lock()` erneut |
| 858 | `prepare_batch` (setzt `last_hmac`) |
| 880–881 | `truncate_lock` nehmen, `execute_group_commit_append` (Write + fsync) |
| 940–949 | `state.read()`, `apply_mem_updates`, `advance_visibility` je Tx |
| 969 | `drop(commit_lock)` |

`lsm/mod.rs:52-56` und der Test behaupten, der Mutex sei während des Disk-I/O frei. Der Code hält ihn. Folge: Jeder andere Commit wartet auf den fsync; Batches bilden sich nicht während des fsync, sondern nur im Linger-Fenster (Default 500 µs, `config.rs:174`).

### 6.2 Warum „früher freigeben“ nicht genügt: sechs Invarianten, die `commit_mutex` heute implizit hält

| ID | Invariante | Verletzung bei früher Freigabe | Beleg |
| --- | --- | --- | --- |
| **H1** | Append-Reihenfolge = HMAC-Ketten-Reihenfolge | `prepare_batch` schreibt `last_hmac` bei der **Vorbereitung** (`hmac.rs:152-175`). Zwei Leader mit Prepare A, Prepare B, Append B, Append A erzeugen eine Datei, deren Kette nicht zur Reihenfolge passt; schlägt A fehl, ist die Kette von B ungültig. | `hmac.rs:152-192` |
| **H2** | SSI-Rollback betrifft nur den eigenen Batch | `forget_from(first_seq)` löscht **alle** Einträge `≥ first_seq` (`remove_from_seq` iteriert `range(first_seq..)`). Rollt Batch A zurück, verschwinden die Schlüssel von Batch B (höhere Seqs): spätere Validierungen übersehen Write-Skew. | `contextra-mvcc/src/ssi.rs:413-438, 714-718` |
| **H3** | Kein Commit-I/O während WAL-/Memtable-Rotation | Flush-Rotation (`compaction.rs:66`) und Purge (`purge_lsm.rs:409`) tauschen Memtable und WAL unter `commit_mutex` + `state.write()`. Ein Batch mit Einträgen im **alten** WAL, der danach ins **neue** Memtable appliziert, hinterlässt Einträge, die nach dem SST-Flush und der Löschung des alten WAL nur noch flüchtig im Memtable liegen: **Verlust bestätigter Commits**. | `compaction.rs:64-70, 249`, `purge_lsm.rs:409, 521` |
| **H4** | Sichtbarkeit in Seq-Reihenfolge | `advance_visibility` publiziert per monotonem Maximum (`fence.rs:94-102`). Bei umgeordneter Fertigstellung würde ein späterer Batch vor einem früheren sichtbar. | `commit.rs:70-80`, `fence.rs:94` |
| **H5** | `up_to` des Erasure-Gates nur über applizierte Seqs | `erasure/mod.rs:1123-1126` liest `next_seq_no - 1` unter `commit_mutex`. Mit laufenden Batches enthält der Wert nicht applizierte Seqs. | `erasure/mod.rs:1123` |
| **H6** | `rollback_to_tx` ohne laufende Commits | `recovery.rs:841-846` setzt `commit_mutex` als Barriere voraus. | `recovery.rs:841` |

Zusätzlich H7 (bereits bekannt, K-15): Das aktive WAL kann zwischen `storage.wal.read()` und `prepare_batch` rotieren (`write.rs:853-858`); heute verhindert nur `commit_mutex` das **nicht** vollständig (Rotation nimmt `commit_mutex` nur für den Swap). Mit dem Gate wird das WAL **unter dem Turn** gelesen, und Rotation braucht den Turn (siehe 6.3).

### 6.3 Design: `CommitOrderGate` (Handoff-Warteschlange)

**Idee.** `commit_mutex` schützt nur noch die **Eintrittsphase** (Validierung, Seq-Vergabe, Queue-Beitritt, Batch-Schließen, **Reihung**). Ein neues Gate ordnet die **Ausführungsphase** (Prepare, Append+fsync, Apply, Sichtbarkeit) strikt FIFO. Die Reihung (Position in der Warteschlange) wird **unter `commit_mutex`** festgelegt, das Warten darauf geschieht **ohne** `commit_mutex`. Ein gewöhnliches `Mutex::lock().await` nach dem Freigeben von `commit_mutex` würde die Reihenfolge verlieren; ein Ticket-Zähler mit Überspringen abgebrochener Tickets ist fehleranfälliger als eine Handoff-Queue.

```rust
// lsm/commit_order.rs  (neu; Kern runtime-unabhängig, loom-testbar)
pub(super) struct CommitOrderGate { st: parking_lot::Mutex<GateState> }   // nie über .await gehalten
struct GateState { busy: bool, waiters: VecDeque<oneshot::Sender<Turn>> }

pub(super) struct Turn { gate: Arc<CommitOrderGate> }      // Besitz-Token; Drop = Übergabe an Nachfolger
pub(super) struct TurnWait { /* Ready(Turn) | Pending(oneshot::Receiver<Turn>) */ }

impl CommitOrderGate {
    /// Reiht ein. Aufruf nur unter commit_mutex (Zeuge), Position = Aufrufreihenfolge.
    pub(super) fn enqueue(self: &Arc<Self>, _w: &CommitGuard<'_>) -> TurnWait;
}
impl TurnWait { pub(super) async fn turn(self) -> Turn; }
// Drop for Turn: unter st-Lock Nachfolger entnehmen; send(Turn) ohne gehaltenes Lock.
// Schlägt send fehl (Empfänger abgebrochen), wird das zurückgegebene Token mit mem::forget
// verworfen und der nächste Nachfolger versucht; keine Nachfolger -> busy = false.
```

Eigenschaften: FIFO nach Reihung unter `commit_mutex`; **cancel-sicher** (abgebrochener Wartender wird übersprungen, ein bereits zugestelltes, aber nicht abgeholtes Token wird mit der Nachricht verworfen und gibt weiter); kein `.await` unter dem internen Lock; `Turn` ist `!Clone`.

**`quiesce`.** `gate.enqueue(&commit_guard).turn().await` liefert den Turn ohne Batch: exklusive Phase für Rotation und Co.

**Leader-Ablauf (neu)**

| Schritt | Sperren/Zustand | Aktion |
| --- | --- | --- |
| 1 | `commit_mutex` | Validierung, Seq-Vergabe, Queue anlegen (Leader) wie heute (`write.rs:334-380, 715-722`); `drop(commit_mutex)` |
| 2 | – | Linger (unverändert, `leader_linger`) |
| 3 | `commit_mutex` | Queue **schließen** (`take()`), `wait = gate.enqueue(&commit_guard)`; `drop(commit_mutex)` |
| 4 | – | `turn = wait.turn().await` (Metrik `Stage::TurnWait`) |
| 5 | **Turn** | `active_wal = storage.wal.read()`; `tg = active_wal.lock_truncate()`; `prepare_batch`; `append_batch_locked(.., &tg)`; Fehlerpfad nach 4.2; `drop(tg)` |
| 6 | **Turn** + `state.read()` | Observer, `apply_mem_updates`, `advance_visibility` in Queue-Reihenfolge (Leader, dann Follower = Seq-Reihenfolge, weil Seqs unter `commit_mutex` vor dem Einreihen vergeben wurden) |
| 7 | **Turn** | Follower-Acks senden, Intent-Locks aufräumen |
| 8 | – | `drop(turn)` → nächster Batch |

**Sperrinvarianten (verbindlich, loom-geprüft)**

- **INV-GATE-1:** Ein Turn-Inhaber erwirbt weder `commit_mutex` noch `pending_commit_queue`. (Damit kann ein Quiesce-Aufrufer, der `commit_mutex` hält und auf den Turn wartet, nie auf den Inhaber warten, der auf `commit_mutex` wartet.)
- **INV-GATE-2:** Reihung nur unter `commit_mutex` (Zeugentyp `&CommitGuard`, existiert in `recovery.rs`).
- **INV-GATE-3:** Prepare, Append, Apply und `advance_visibility` eines Batches liegen vollständig unter **einem** Turn. Damit gilt: Turn-Reihenfolge = Prepare-Reihenfolge = Append-Reihenfolge = Apply-Reihenfolge = Sichtbarkeits-Reihenfolge (löst H1, H4).
- **INV-GATE-4:** WAL-Rotation, Purge, `rollback_to_tx` und Erasure-Gate-Setzen halten den Turn (`quiesce`) und damit den Zustand „kein Batch in Ausführung“ (löst H3, H5, H6, H7).

**Quiesce-Stellen (4, alle zu ändern)**

| Stelle | Heute | Neu |
| --- | --- | --- |
| `lsm/ops/compaction.rs:66` | `commit_mutex`, dann `state.write()` | `commit_mutex` → `quiesce` → `state.write()` |
| `erasure/purge_lsm.rs:409` | dto. | dto. (`deps` braucht Zugriff auf das Gate) |
| `erasure/mod.rs:1123` | `commit_mutex`, liest `next_seq_no` | `commit_mutex` → `quiesce` → lesen |
| `lsm/recovery.rs:841` | `rollback_to_tx` | `commit_mutex` → `quiesce` → `rollback_to_tx_locked` |

### 6.4 Fehler-, Abbruch- und Drop-Semantik

1. **Drop-Reihenfolge.** `Turn` wird Feld von `LeaderCancelGuard` (Felder werden nach `Drop::drop` in Deklarationsreihenfolge freigegeben; der Guard rollt zuerst zurück, der Turn gibt danach weiter). Ein vor dem Guard deklarierter lokaler `Turn` würde **nach** dem Rollback freigegeben, ein danach deklarierter **davor**, daher Feld.
2. **Rollback unter Turn.** Nur der Turn-Inhaber berührt `last_hmac`; `rollback_hmac_sync` kann dadurch nur an externen Lesern scheitern. **[H]** Prüfen, dass `last_hmac_snapshot()` nirgends über ein `.await` gehalten wird; sonst `HmacChainDiverged`-Poison zu Unrecht.
3. **Bounded SSI-Forget (löst H2).** Neue API `SequenceLogSsiValidator::forget_range(first_seq, last_seq)` in `contextra-mvcc`; `forget_from` bleibt für den Fall „alles ab hier“ (Recovery) und wird im Commit-Pfad nicht mehr verwendet. Unit-Test: Einträge A (5–7) und B (8–9); `forget_range(5, 7)` lässt B unverändert und stellt für gemeinsame Schlüssel den vorherigen Seq-Stand wieder her.
4. **Seq-Lücken.** Fehlgeschlagene Batches verbrauchen Seqs (`next_seq_no.fetch_add`, nie zurückgegeben). **INV-SEQ-1:** WAL-Seqs sind streng monoton steigend, **Lücken sind erlaubt**; Replay darf keine Dichte verlangen. **[V]** erforderlich vor Umsetzung: Test `replay_accepts_seq_gaps` (WAL mit Seq 1, 2, 9, 10). Ist Replay dichtebasiert, ist das ein eigener Befund und Option B (6.7) gilt, bis er behoben ist.
5. **Spurious Abort.** Batch B validiert SSI gegen noch nicht durable Schlüssel von A. Schlägt A fehl, kann B ohne Not abgebrochen worden sein. Das ist konservativ (kein Safety-Verstoß) und wird dokumentiert, nicht verhindert.
6. **Poison-Kaskade.** Nach fsync-Poison von A scheitert B im Turn sofort mit dem Poison-Fehler (kein Append-Versuch).
7. **`single_commit_path`** (`group_commit_window_micros == 0`) bleibt unter `commit_mutex` bis zum Ende; er verwendet die Zeugen-API aus WP-1A und **zusätzlich** `quiesce`-kompatibles Verhalten, weil `commit_mutex` hier weiterhin alles ausschließt. Mischbetrieb (Fenster 0 und >0) ist pro Store ausgeschlossen (`config` ist konstant).

### 6.5 Lock-Rang-Tabelle (Soll, `lsm/lock_order.rs` als **einzige** Quelle)

| Rang | Sperre | Anmerkung |
| --- | --- | --- |
| 100 | Intent-Locks | unverändert |
| 150 | Erasure-Kernel | unverändert |
| 200 | `commit_mutex` | Eintrittsphase, kurz |
| **220** | `pending_commit_queue` | **neu im Register.** Heute ohne Rang; `write.rs:287` nennt ihn fälschlich „Rang 300“ (300 = `flush_mutex`) |
| **250** | `commit_order_gate` | **neu**; hält die Ausführungsphase |
| 300 | `flush_mutex`, 350 `catalog_mutex` | unverändert |
| 400 | `state` | in Ausführungsphase als Read-Guard |
| **450** | `wal` (`RwLock<Arc<Wal>>`) | **neu im Register**; `lsm/mod.rs:58-64` führt es, `lock_order.rs` nicht |
| 500 | `truncate_lock` | unverändert; **innerhalb** des Turn |
| **550** | `Wal::last_hmac` | **neu im Register**; wird unter `truncate_lock` gelesen |
| 600+ | wie bisher | |

`lsm/mod.rs:58-64` und `lock_order.rs` widersprechen sich heute (Reihenfolge `pending_commit_queue`, `state`, `wal`, `truncate_lock` gegen Register). Beide werden auf dieselbe Tabelle gebracht, `lsm/mod.rs` verweist nur noch darauf. Die Ränge 220/450/550 sind Vorschläge **[O]**; maßgeblich ist die tatsächliche Akquisereihenfolge, die das Loom-Modell bestätigt.

### 6.6 Tests

| Test | Typ | Inhalt |
| --- | --- | --- |
| `test_group_commit_leader_releases_commit_mutex_during_disk_io` | bestehend | wörtlich unverändert; Mechanik via `Latch` (WP-1) |
| `batches_form_during_fsync` | neu | Leader A blockiert im Append (Latch); 20 Committer treten bei, A freigeben: genau **ein** zweiter Batch mit allen 20 |
| `hmac_chain_never_forks_under_concurrent_leaders` | Property | N Writer, zufällige Fehlerinjektion, danach Neustart/Recovery: Kette lückenlos und linear |
| `visibility_is_monotone_in_seq_order` | neu | A (Seq 5) verzögert, B (Seq 6) schnell: Leser sieht 6 nie vor 5 |
| `rotation_waits_for_inflight_batch` | neu (H3) | Batch blockiert im Append; Flush-Rotation startet; Erwartung: Rotation wartet auf den Turn, nach Freigabe ist **jeder** bestätigte Commit nach Neustart vorhanden |
| `rollback_of_a_keeps_ssi_keys_of_b` | neu (H2) | A scheitert, B bleibt; Write-Skew gegen B wird weiterhin erkannt |
| `erasure_gate_up_to_covers_only_applied` | neu (H5) | |
| `replay_accepts_seq_gaps` | neu (INV-SEQ-1) | |
| `cancel_leader_before_append` / `…_after_turn` | neu | Abbruch an jeder Stelle: kein Hänger, Kette zurückgerollt, nachfolgender Batch erfolgreich |
| Crash-Matrix (AGENTS Regel 4) | neu | Kill nach `prepare_batch`, nach `write`, nach fsync, vor Sichtbarkeit, **zwei** Batches in Flug; Recovery liefert einen Präfix bestätigter Commits |
| `tests/loom_group_commit.rs` | Loom | Kernmodell: `CommitOrderGate`-Kern (Mutex + Queue), zwei Leader, ein Quiesce, Cancel. Ziele: kein Deadlock (INV-GATE-1), FIFO, Monotonie. Aufruf nach `CLAUDE.md` §4 (`RUSTFLAGS="--cfg loom"`) |

`mutants-guarantees.toml`: Garantien „Turn-Reihenfolge“, „bounded forget“, „Quiesce bei Rotation“ aufnehmen.

### 6.7 Optionen und Entscheidung **[O]**

| Option | Beschreibung | Wirkung |
| --- | --- | --- |
| **A (empfohlen)** | Ticket-Gate nach 6.3 | Erfüllt Doku/Test/Lock-Tabelle (`lock_order.rs:29`); Batches bilden sich während des fsync. Komplex; Loom Pflicht. |
| **B (Fallback)** | Code bleibt; Doku (`lsm/mod.rs:52-56`) und Test per Erratum an die Realität anpassen | Nur zulässig, wenn INV-SEQ-1 nicht herstellbar ist oder Loom scheitert. Das Erratum nennt Beleg und Kosten (Latenz = fsync-Dauer für alle Commits). Der Test wird dann **nicht** gelöscht, sondern auf die gehaltene Invariante umgeschrieben und der Wechsel in `ENTSCHEIDUNGEN.md`/Anhang A begründet (Regel 9). |
| C (Folgeschritt) | Pipelining: Turn nur bis zum **Enqueue** an den Flusher halten, auf Ack ohne Turn warten | Höchster Durchsatz; Flusher ist FIFO und vergiftet bei Fehler, aber Rollback-Semantik für Nachfolger (Kette auf A aufgebaut) wird komplex. Nur nach Messung (O-04) und eigenem Design-Review. |

Entscheidung durch zweite Person vor dem ersten Code-PR dieses WP.

**Akzeptanz.** Alle Tests oben grün in drei Modi; Loom ohne Befund; `rg commit_mutex crates/contextra-store/src` zeigt nur Eintrittsphase und die vier Quiesce-Stellen; Doku und `lock_order.rs` identisch; Baseline für Group-Commit-Durchsatz mit WP-6 (Abschnitt 8) gemessen und abgelegt.

---

## 7. WP-3: Fsync-/Poison-Semantik nachweisen

### 7.1 Ist-Zustand [V-Q]

- Ursachen (`wal/mod.rs:30-41`): `FsyncFailed`, `WriteFailed`, `TruncateFailed`, `HmacChainDiverged` irreversibel; `TornWrite` behebbar per Replay (`recover_from_poison`, `:992-996`).
- Der Flusher vergiftet bei fsync-Fehler per `compare_exchange(0 → FsyncFailed)` und quittiert alle wartenden Aufrufer mit Fehler (`flusher.rs:440-448`).
- `INV-FSYNC-1` definiert in `contextra-durable-fs/src/health.rs:8-9` und `lib.rs:12`. In `docs/SPEC.md` fehlt der Name, und die zitierten Abschnitte `§18.4`, `§12.1` existieren dort nicht (N-6).

### 7.2 Verbindliche Invarianten

| ID | Invariante |
| --- | --- |
| P-1 | Nach fsync-/Schreib-/Truncate-Fehler schreibt **nichts** mehr auf dasselbe Handle, auch kein Truncate, kein erneutes fsync als „Erfolgsnachweis“ (fsyncgate: Seitenzustand nach Fehler unbekannt). |
| P-2 | Jeder Aufrufer eines vom Fehler betroffenen Batches erhält einen Fehler „Ausgang unbekannt“; kein Commit wird als erfolgreich gemeldet. |
| P-3 | Folgende Appends scheitern sofort und typisiert, ohne zu blockieren. |
| P-4 | Poison ist RAM-Zustand. Der durable Zustand entscheidet beim Neustart (Replay mit HMAC-Prüfung); ein Teilbatch am Ende wird abgeschnitten und der Abschnitt durable gekürzt (Truncate, fsync Datei, fsync Verzeichnis). |
| P-5 | Nur `TornWrite` darf in-process wiederhergestellt werden, nur über `recover_from_poison_locked` (WP-1A) und ohne Poison-freies Fenster. |

### 7.3 Änderungen

1. **`sync_or_poison(site: SyncSite)`.** Die drei `FAIL_SYNC_ONCE`-Stellen (`flusher.rs:415` Append, `:576` Seal, `:763` Rewrite/Rotate; **[H]** Zuordnung beim Lesen bestätigen) werden eine Funktion. Sie prüft die Fault-Regel (`WalFaults::take_sync_failure`), ruft `sync_all`, setzt Poison (`FsyncFailed`) per CAS und liefert typisierten Fehler. `SyncSite` geht nur in Telemetrie und Fehlertext ein.
2. **Typisierter Fehler.** Heute `ContextraError::Storage(String)`; der Test prüft Teilstrings (`flusher_tests.rs:317-322`). Neu: `WalPoisoned { cause: PoisonCause }` und `DurabilityOutcomeUnknown`. `ContextraError` liegt in `contextra-types` (Ring 0, öffentlich): additive Varianten sind SemVer-minor, brauchen Erratum (AGENTS Regel 1) und `#[non_exhaustive]`-Prüfung **[O]**. Der Text „WAL fsync failed, outcome unknown“ bleibt im `Display`.
3. **Fehlerpfad der Commit-Pfade** nach 4.2 (kein Truncate bei irreversibler Ursache).
4. **Verzeichnis-fsync** nach `create`/`rename`/Rotation und Manifest-Commit laufen über denselben `sync_or_poison`-Pfad (Fault-Regel greift auch dort).
5. **`durable-fs`:** gleiche Disziplin für `AtomicHealthState` und Journal (`journal.rs:165-172`); Test, dass ein fehlgeschlagenes fsync `Poisoned` dauerhaft setzt (`health.rs`-CAS verlässt `Poisoned` nie).

### 7.4 Tests

- Bestehend, nach WP-1: `test_wal_fsync_failure_poisons_handle`, `test_fault_injection_recover_from_poison` (Torn-Write), `tests/wal_poison_causes.rs`: je 100-mal in drei Modi.
- Neu: `poison_is_sticky_and_typed`, `no_ack_after_failed_fsync` (zählt Acks, erwartet 0), `no_write_after_poison` (Fake-VFS zählt Schreib- und Truncate-Aufrufe nach dem Fehler, erwartet 0), `recover_after_poison_yields_valid_prefix` (Property, zufällige Abbruchposition), `directory_fsync_failure_poisons` (Rotation).
- Erweiterung `wal_rotate_seal_crash_mid_rename` um fsync-Fehlerfall.

**Akzeptanz.** Beide D-04-Poison-Tests grün und reihenfolgeunabhängig; Typtest ohne Zeichenkettenprüfung; ein echter Defekt (falls H-B widerlegt) hat Regressionstest.

---
