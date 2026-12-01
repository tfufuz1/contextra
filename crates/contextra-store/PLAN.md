# PLAN.md — `contextra-store` · Implementierungsspezifikation „Wurzelbehebung & Leistung“

> Stand 2026-12-01 · ersetzt PLAN vom 2026-11-30 (WP-01…WP-12, Abbildung in §7) · Rolle: Principal Rust Engineer (Durability, Concurrency, Storage-Kern).
> Norm-Rangfolge: `docs/SPEC.md` → `capabilities.toml` → Code am HEAD → `SPEC.md` (Crate) → dieses Dokument. Neue Entscheidungen stehen hier als `DEC-23…DEC-40`. Sie wandern **mit Abschluss** des jeweiligen WP nach `SPEC.md` §1 (dort Verweis, siehe SPEC §1 Kopf).
> **Verifikationsgrenze:** Alle IST-Belege stammen aus Quelltext-Lektüre am 01.12.2026. Gelesen wurden `rg`, `sed` und die Testquellen. In dieser Sitzung ist nur `crates/contextra-store` eingehängt, ohne Workspace-Root, `docs/`, Geschwister-Crates und `Cargo.lock`. Deshalb lief **kein** `cargo`-Befehl. Messwerte (Build-Zeit, Benchmarks, 17 rote Tests) stammen aus dem Lauf vom 01.12.2026 (STATUS §3, Evidenz `evidence/2026-12-01-store-commit-durchsatz/`). `[H]` = Hypothese, die das WP vor der Änderung messen oder belegen muss.
> Befehle setzen `export RUSTUP_TOOLCHAIN=stable` oder die conda-forge-Toolchain 1.89 voraus (CLAUDE.md §3).

---

## 0. Leitprinzipien (gelten für jedes WP)

1. **Ursache vor Symptom.** Jeder rote Test wird einer von vier Klassen zugeordnet: *Produktionsdefekt*, *Testdefekt*, *Umgebungsabhängigkeit*, *Vertragsdefekt* (Doku/Test ≠ Code). Kein `#[ignore]`, kein Lockern einer Toleranz, kein Umbenennen ohne Ursachenbeleg (Repo-Regel 9).
2. **Determinismus statt Zeit.** In Tests wird nie mit `sleep` synchronisiert. Synchronisiert wird nur über `Latch`/`Notify`/`Barrier` und beobachtbare Zustände (`wait_until(pred, deadline)`). Zeitgrenzen sind ausschließlich **Liveness-Obergrenzen** (≥ 5 s) und nie Teil der Korrektheitsaussage.
3. **Fail-closed in der Löschkette.** Ein Zeuge, der nicht lesen kann, meldet „unbekannt“ und nie „sauber“. Kein Encoder bildet einen unbekannten Wert auf einen anderen ab.
4. **Messen vor Optimieren.** Jede Leistungsänderung hat eine Benchmark-Abnahme (§5). Ohne belegten Gewinn wird sie zurückgenommen, und die Entscheidung wird dokumentiert.
5. **Disjunkte Dateimengen je Welle** (§3). Ein WP = ein PR. Am Ende jedes WP werden `STATUS.md` (Pflicht) sowie `API.md`/`SPEC.md` (falls berührt) aktualisiert.

---

## 1. Ursachenanalyse (Befund → Wurzel → Entscheidung)

| ID | Befund (Meldung) | Klasse | Wurzel (Beleg am HEAD) | Entscheidung | WP |
|---|---|---|---|---|---|
| B-02 | Stress-Build > 3600 s, 2,3 GiB RSS | Build-Architektur | 141 Integrationstest-Dateien = **141 Binaries**; jedes linkt Crate + tokio + redb + proptest statisch. `Cargo.toml` hat nur 7 `[[test]]`-Einträge, alles andere ist `autotests` | Konsolidierung auf ≤ 9 Harness-Binaries (DEC-23) | WP-B1 |
| D-01a | `shard_for` nicht monoton (`__meta:0001` → Shard 2 nach 15) | **Vertragsdefekt** + Risikocode | `memtable.rs:164-174`: Das reservierte Band `__*` wird bewusst gehasht (FNV über den Rest), alle anderen Schlüssel werden range-partitioniert. Doku (`:150-152`) und Test behaupten **globale** Monotonie. Kein falsches Scan-Ergebnis nachweisbar, weil `shard_range_for_prefix`/`_for_bounds` bei `_` auf alle Shards ausweiten. Die Band-Erkennung ist aber **dreifach verschieden** kodiert: `starts_with("__")` in `:97`, `first()==Some('_')` in `:179/:200` und `s <= "__" && e >= "__"` in `:207` | Zwei-Band-Invariante `INV-MT-SHARD-1` mit einer einzigen Band-Funktion (DEC-24) | WP-M1 |
| D-01b | 2 Fixtures kaputt | Testdefekt | `recovery_fd_exhaustion_regression.rs:24-46`: `Put` und `TxEnd` mit **derselben** Seq `i`, verletzt die dichte Seq-Vergabe (INV-SEQ-1, WP-FIX-1). `wal_recovery_runtime_stall.rs:58`: Das Fixture signiert mit `[0u8;32]`, `Wal::open_read_only` nutzt `.wal_integrity_key` | Fixtures über den Produktionspfad erzeugen (DEC-29) | WP-T1 |
| D-01c | 5 Timing-Flakes | Testdefekt | Synchronisation über `sleep(2ms/20ms)` und Wanduhr-Latenzschwellen (`wal_backpressure.rs:140`, `group_commit_follower_timeout_chain.rs:45`, `wal_observer_integration.rs:229-233`, `commit_tests.rs:352` 5-s-Lastschleife) | Latch- und zustandsbasierte Synchronisation (DEC-29) | WP-T1 |
| D-01d | 3 Dir-Lock-Kollisionen | **Produktionsdefekt (Lebenszyklus)** | `DirLock` liegt in `Manifest::_dir_lock` (`manifest/core.rs:211`). Hintergrundtasks halten `Arc<Manifest>`. `Drop for LsmStorage` ruft nur `cancel()` auf (`engine.rs:89-93`). WAL-Flusher, Observer, Pressure-Monitor und Ledger laufen per **untracktem** `tokio::spawn` (`wal/flusher.rs:328`, `observer.rs:213`, `system_pressure.rs:297/321/356`, `erasure/ledger.rs:271`). `open` versucht es nur mit 10× `yield_now` erneut (`recovery.rs:159-178`). Folge: `drop`→`new` kollidiert nichtdeterministisch | `StoreLifetime`: Lock-Lebensdauer = Lebensdauer **aller** Tasks; gebundenes Warten beim Öffnen (DEC-25) | WP-L1 |
| D-01e | FD-Leak-Test `23 → 11` | Testdefekt, deckt D-01d auf | Die Baseline wird nach einer Warm-up-Instanz **ohne** `close()` gemessen, daher zählt sie noch lebende Task-FDs mit. Die Prüfung ist zweiseitig (`abs()`, `resource_leaks.rs:50`), ein *Rückgang* schlägt also fehl | Warm-up mit `close()`, einseitige Prüfung, zusätzlich Drop-ohne-Close-Test | WP-L1 |
| D-01f | 3 Root-Effekte | Umgebungsabhängigkeit | Fehler werden per `chmod` erzeugt, Root umgeht POSIX-Rechte | Fehler über Fault-VFS (`EACCES`/`EIO`) erzeugen statt über Rechte (DEC-29) | WP-T1 |
| D-01g | 3 Guards rot | gemischt | (1) `io_seam.rs` 24 > 20: `RealFs` **ist** der Adapter, die Obergrenze misst das Falsche. Zusätzlich liegt `secure_fs` in `wal/mod.rs:70-200` mit FS-Zugriffen außerhalb der Seam (inkl. Probe-Dateien in `cwd`). (2) Feature `encryption-at-rest` gated nur Tests (`wal/tests*.rs`). (3) `wal/mod.rs:975 legacy_key_used_for_test` und `engine.rs:353 next_seq_no_for_test` ungated | Strukturregel statt Zählobergrenze (DEC-26), Feature entfernen, Hooks gaten | WP-G1, WP-L1 |
| E-09 | Temp-Namen uneinheitlich | **Produktionsdefekt (Verfügbarkeit)** | `io_seam.rs:48`: `{name}.tmp.{pid}` + `create_new`. Zwei gleichzeitige `write_atomic` auf dieselbe Datei kollidieren. Im Container (PID 1 bei jedem Start) blockiert ein Crash-Rest **dauerhaft** mit `EEXIST` | Ein Temp-Namensschema + Sweep beim Öffnen (DEC-26) | WP-G1 |
| K-33/64, A-2 | Ledger-/Log-Schlüssel nach Neustart anders | **Produktionsdefekt (Löschkette)** | `erasure/mod.rs:391-401`: PRK = `key_source.fill_key_bytes()` = **neuer Zufall je Öffnen** (`recovery.rs:228` `OsKeyMaterialSource`). Folge: Ledger-MAC unverifizierbar → `LedgerCorrupt`, `erasure_id_hmac` nicht korrelierbar | Persistenter `StoreKeyring` (DEC-27) | WP-K1 |
| D-06 | WAL-Schlüssel-Hygiene | Sicherheitsdefekt | `wal/hmac.rs:231-330`: `0600` nur beim Anlegen, beim Lesen keine Rechteprüfung, Schlüssel als `[u8;32]` ohne Zeroize, `KeyManager` nicht Default | in `StoreKeyring` (DEC-27) | WP-K1 |
| K-50 | `_ =>`-Fallbacks in Encodern | **Produktionsdefekt (Persistenz)** | `journal.rs:100` (`encode_reason`: unbekannt → `UserRequest`, also wird z. B. ein **Rechtsgrund verfälscht**), `:111` (Decoder dito), `:155` (TargetKind → `Subject`), `:234` (Exception → Tag 1). Ursache: `#[non_exhaustive]`-Enums aus `contextra-ports` | Fallible Encoder, totale Decoder, Exhaustivitäts-Test (DEC-28) | WP-E1 |
| K-51 | WAL-Zeuge unvollständig, Manifest-Zeuge fehlt | **Produktionsdefekt (Löschkette)** | `purge_lsm.rs:781-797`: liest nur das **aktive** WAL, `if let Ok` verschluckt Lesefehler (→ „sauber“), Byte-Suche auf Rohdaten (versagt bei Verschlüsselung), `_ => Ok(())` für alle übrigen Schichten | Segment-vollständiger, dekodierender, fail-closed Zeuge und Manifest-Zeuge (DEC-30) | WP-E2 |
| K-61 | G3 nur `remove_file` | Funktionslücke | `pending.rs:216`, `purge_lsm.rs:247/255/343`: nur Unlink, keine Medienebene | `Vfs::scrub_file` mit ehrlicher `ScrubLevel`-Meldung (DEC-31) | WP-E3 |
| D-02 | Leader hält `commit_mutex` über I/O; Test-Normverstoß | Leistung + Vertragsdefekt | `ops/write.rs:812-960`: `commit_lock` über `prepare_batch` → `execute_group_commit_append` (fsync) → Apply. `commit_tests.rs:391`: Name `…_releases_…` vs. Assertion `is_err()` | Test sofort ehrlich benennen (WP-T1); `CommitOrderGate` mit Bench-Abnahme (DEC-33) | WP-T1, WP-C1 |
| D-03 | Flusher-Hygiene | Produktionsdefekt (Latenz) | `flusher.rs:396-400`: `guards_len == 0 ⇒ true` → **jedes** ungeschützte Append öffnet das Fenster. Drain-Schleife 3× dupliziert (`:352`, `:368`, `:423`). `batch_payload.extend_from_slice` = memcpy je Append | `InFlightAppend` nicht optional; `BatchAccumulator`; vektorisiertes Schreiben `[H]` (DEC-32) | WP-W1 |
| D-04 | Poison untypisiert | Fehlersemantik | `PoisonCause` → `ContextraError::Storage(String)`; Follower erhalten `err_msg.clone()` (`write.rs:944-950`) | Crate-internes `WalError` (typisiert, `Clone`), eine Grenzabbildung; H-1 für die Außenvariante (DEC-34) | WP-W1 |
| D-05 | Range-Scan 3,15× redb | **Produktionsdefekt (Algorithmus)**, API nur Teilursache | (1) `sstable/reader_ext.rs:170`: `scan_range` liest **jeden Block ab Block 0**, kein Index-Seek. (2) `lsm/scan.rs:90`: `_per_source_limit` **ignoriert**, daher wird je Quelle der ganze Bereich materialisiert. (3) Merge über `BTreeMap<Bytes,…>` (1 Knoten-Allokation je Eintrag). (4) `state.read()` + `sstables.read()` werden **über SST-I/O gehalten** (`scan.rs:108-109`) und blockieren Flush-Rotation. (5) Zwei `to_vec()` wegen der Port-Signatur (H-4) | Index-Seek, Limit-Pushdown, k-Wege-Merge über Snapshot, Locks vor I/O freigeben, `Bytes`-API (DEC-35) | WP-R1 |
| G-04 | „1 256 Panic-Stellen“ | **Messdefekt** | Textzählung inkl. Inline-`#[cfg(test)] mod`. `lib.rs:35-43` hat bereits `deny(unwrap_used, expect_used, panic, indexing_slicing)`; außerhalb von `*tests*.rs` stehen 93/26/3 Treffer, überwiegend in Inline-Testmodulen. Der reale Wert ist **unbekannt**, weil Clippy nie lief (G-02) | Clippy auf dem Lib-Target ist die maßgebliche Messung und gleichzeitig der Ratchet (DEC-37) | WP-A1 |
| G-02 | Clippy erreicht Store nicht | Werkzeugaufruf | Workspace-weiter Aufruf bricht in fremden Crates ab | `cargo clippy -p contextra-store --no-deps …` (DEC-37) | WP-A1 |
| §6.2 | `tokio::fs` außerhalb der Seam | Architektur | `lsm/engine.rs:399,464,480`, `scanner/wal.rs:71,92`, `scanner/sstable.rs:80,148`, `wal/mod.rs:71 pub use tokio::fs::*` | Migration auf `StoreIo` (DEC-26) | WP-G1 |
| `unsafe=1` | Inventar meldet `store=1` | **Falsch-Positiv** | Textsuche trifft den String `"…unsafe path"` (`erasure/pending.rs:151`) und `#![allow(unsafe_code)]` in `tests/recovery_fd_exhaustion_regression.rs:1` | Test-Attribut entfernen; Scanner-Handoff H-7 | WP-T1 |
| D-21 | ENOSPC ohne Degraded-Modus | Funktionslücke | keine `RESERVE`-Datei | DEC-38 | WP-D1 |
| WP-S7 | kein `RankedMutex` | Concurrency-Absicherung | `lock_order.rs` nur Konstanten | DEC-39 | WP-X1 |
| API | 11 Lecks, 143/149 Items extern ungenutzt | Kopplung | Glob-Re-Exports, `pub`-Interna für Tests | Tiering (DEC-03) + `unreachable_pub` (DEC-40) | WP-A1 |

**Zusatzbefunde aus dieser Analyse (neu, nicht in der Meldung):**
- **N-1** `lsm/scan.rs:108-109`: Leselocks über `await` auf SST-I/O, widerspricht `SPEC.md` §5 („`sstables` geklont, Lock frei“). → WP-R1.
- **N-2** `ops/write.rs:930`: `all_wal_entries.clone()` kopiert den kompletten vorbereiteten Batch je Gruppen-Commit. → WP-W1.
- **N-3** `memtable.rs:474-491`: `iter()` sortiert per `O(n log n)`, obwohl 15 von 16 Shards schon in Schlüsselreihenfolge vorliegen. Flush nutzt `iter()` (`ops/compaction.rs:117`). → WP-M1.
- **N-4** `[H]` Gruppen-Commit benachrichtigt Observer **vor** MemTable-Apply/Sichtbarkeit (`write.rs:955-985`). Zu prüfen gegen `INV-COMMIT-1` (Observer darf nichts melden, was ein Leser noch nicht sieht). → WP-C1, Schritt 1.

---

## 2. Architekturentscheidungen (`DEC-23…DEC-40`)

Format: **Problem → Entscheidung → Verworfen → Invariante/Abnahme.**

**DEC-23 Test-Harness-Konsolidierung (B-02).** *Problem:* 141 Link-Vorgänge mit voller Abhängigkeitsmenge. → *Entscheidung:* `autotests = false`, Integrationstests werden zu Modulen weniger Harness-Binaries:

| Binary | Pfad | `required-features` | Inhalt |
|---|---|---|---|
| `core` | `tests/core/main.rs` | — | alle Default-Tests |
| `fault` | `tests/fault/main.rs` | `fault-injection,test-hooks` | Fault-/Crash-Tests |
| `legacy` | `tests/legacy/main.rs` | `legacy-wal-key` | die 6 bisherigen Legacy-Tests |
| `inspect` | `tests/inspect/main.rs` | `inspect` | Scanner/Inspector |
| `differential` | `tests/differential/main.rs` | — | redb-Vergleich, Proptest-Modelle |
| `stress` | `tests/stress/main.rs` | `fault-injection,test-hooks` | Chaos-Matrix, Langläufer, Durchsatz-Ratio-Tests |
| `proc_*` | `tests/proc_<name>.rs` (≤ 3) | je Test | **prozessglobale** Zustände (`setrlimit`, FD-Zählung) |

`tests/support/` wird einmal je Binary als `mod support;` eingebunden. Stress und CI laufen über `cargo nextest` (Prozess je Test, daher prozessglobal sicher). Root-Profil `[profile.stress]` als Handoff H-6, weil Profile in Member-`Cargo.toml` wirkungslos sind. → *Verworfen:* Profil-Tuning allein (linkt weiter 141×); Löschen von Tests (Regel 9); ein einziges Binary (Feature-Kombinationen und prozessglobale Tests kollidieren). → *Abnahme:* identische Testanzahl (`cargo nextest list` vor/nach, Diff = 0), Stress-Build ≤ 900 s Wand und ≤ 1,5 GiB RSS auf derselben Maschine, `cargo test -p contextra-store --locked` grün in der Zusammensetzung von §6.

**DEC-24 MemTable-Zwei-Band-Partitionierung (D-01a).** *Problem:* Doku/Test behaupten globale Monotonie, der Code hasht das System-Band. Drei unterschiedliche Band-Prädikate. → *Entscheidung:* Das Hash-Band bleibt: Alle Engine-Systemschlüssel (`__col:`, `__idx:`, `__txt:` …) teilen das Präfix `0x5F5F`, Range-Sharding würde sie **alle in Shard 5** legen (Schreib-Hotspot unter dem 8-fach-Embed-Pipeline-Profil). Neu und normativ:
- `INV-MT-SHARD-1`: Für Schlüssel **außerhalb** des Bands `B = [b"__", b"_\x60")` gilt `a ≤ b ⇒ shard(a) ≤ shard(b)`. Schlüssel in `B` werden per Hash verteilt. Jede Bereichs- oder Präfixabfrage, die `B` **schneidet**, liest alle Shards, alle anderen nur `shard(start)..=shard(end)`.
- Eine einzige Funktion `fn band_overlap(start: Bound<&[u8]>, end: Bound<&[u8]>) -> bool` (exakter Intervallschnitt mit `B`) wird von `shard_for`, `shard_range_for_prefix` und `shard_range_for_bounds` genutzt. Das ist enger als heute (`"_a".."_z"` schneidet `B` nicht und liest künftig nur einen Shard).
- `iter()`/`iter_latest()`: Konkatenation der monotonen Shards + k-Wege-Merge nur des Band-Anteils (`O(n log 16)` statt `O(n log n)`, N-3).

→ *Verworfen:* globales Range-Sharding (Hotspot); globales Hashing (jeder Scan liest 16 Shards); Test nur anpassen, ohne die Prädikate zu vereinheitlichen (das Risiko bleibt). → *Abnahme:* Proptest „MemTable-Scan ≡ `BTreeMap`-Modell“ für zufällige Schlüssel an Bandgrenzen (`"_"`, `"__"`, `"_\x60"`, `"^"`, `"`"`), Monotonie-Test außerhalb `B`, `memtable_bench` ohne Regression, Flush-Phase „sort“ messbar kürzer.

**DEC-25 `StoreLifetime` — zweiphasiger deterministischer Lebenszyklus (D-01d/e, alt DEC-21).** *Problem:* Lock und FDs überleben `drop` unkontrolliert, Tasks sind teilweise untrackt, Schreiben nach `close` ist möglich. → *Entscheidung:*
1. `struct StoreLifetime { dir_lock: DirLock, tracker: TaskTracker, cancel: CancellationToken }` in `Arc`. `DirLock` wandert **aus `Manifest` heraus** in diese Struktur.
2. Hintergrundtasks (Compaction, Observer, Pressure-Monitor, Ledger-Anker) werden über `StoreSpawner` (Wrapper um `TaskTracker` + `Arc<StoreLifetime>`-Token) gestartet. Der WAL-Flusher wird über einen eigenen Kanal-Drop / Flusher-Handle erst in Phase 2 beendet.
3. `DirLock` wird frei, wenn das letzte Token fällt, also erst nach Ende aller Tasks.
4. **Zweiphasiges `close(&self)` (korrigiert gegen Shutdown-Race):**
   - *Phase 1 (Drain & Flush bei aktiver Infrastruktur):* `closed.swap(true, AcqRel)` (idempotent; Schreib-APIs prüfen `closed` mit `Acquire` und lehnen ab, Lesen bleibt erlaubt) → laufende In-Flight-Commits abschließen lassen → finaler `flush()` mit Purge-Warteschleife (Clock-Obergrenze 30 s, sonst Fehler statt falschem `Ok`). WAL-Flusher läuft dabei noch!
   - *Phase 2 (Task-Shutdown & Lock-Freigabe):* `cancel()` → `tracker.close(); tracker.wait().await` → bei Drop von `LsmStorage` fällt das letzte `StoreLifetime`-Token und gibt `DirLock` frei.
5. `open`: Bei `WouldBlock` wird gebunden mit exponentiellem Backoff gewartet bis `LsmConfig::dir_lock_wait` (Default 2 s, über `Clock`), danach Fehler „Datenverzeichnis bereits in Benutzung“.

→ *Verworfen:* Cancel vor Flush (bricht In-Flight-Commits und finalen Flush ab); blockierender Flush im `Drop` (Deadlock unter Runtime-Shutdown). → *Invariante `INV-LIFE-1`:* Zwischen zwei Instanzen auf demselben Verzeichnis gibt es keinen Zeitpunkt mit gleichzeitig aktiven Schreibtasks.

**DEC-26 I/O-Seam ohne Breaking Change an `contextra-ports` + einheitliche Temp-Namen (D-01g, E-09, §6.2).** *Entscheidung:* `RealFs` wird nach `src/io_seam/real_fs.rs` ausgelagert (einzige Produktionsdatei mit `std::fs`/`tokio::fs`). Keine Breaking-Methoden an `contextra_ports::Vfs` ohne Handoff (alle neuen Vfs-Methoden bräuchten Default-Impls in `contextra-ports` oder bleiben in `StoreIo`). Temp-Namen: `io_seam::temp_path_for(target)` = `{name}.ctx-tmp.{pid}.{counter}` (behebt Container-PID-1-`EEXIST`-Bug). **Feature `encryption-at-rest` bleibt in `Cargo.toml`** (normativ in `docs/SPEC.md` §6.5 `E-14` und Root-`check-cfg`); `no_encryption_feature.rs` prüft nur noch die entfernten Alt-Features `deletion-proof` und `wal-integrity`.

**DEC-27 (EINGEFROREN — Normabgleich `docs/SPEC.md` §5.5 A-2).** *Korrektur Rev. 2:* Das früher vorgeschlagene Eigenformat `StoreKeyring`/`CKR1` ist **zurückgezogen**, da es `docs/SPEC.md` §5.5 (`A-2`) widerspricht. Maßgeblich für `K-33`/`K-64` ist ausschließlich `ErasureRootProvider` (`FileErasureRoot` in `<erasure_dir>/root.key`, `DerivedErasureRoot`, `is_external()`-Prüfung für *Regulated*, `ErasureRoot::derive()` aus `contextra-crypto`). WAL-Integritätsschlüssel bleibt separat (mit `0600` + `Zeroizing`). Umsetzung erst bei expliziter Freigabe für Erasure-Arbeitspaket `E1`.

**DEC-28 Total kodierte Journal-Codecs (K-50).** *Entscheidung:* Alle `encode_*` liefern `Result<_, ErasureError>`, ein unbekannter Variant ergibt `ErasureError::UnsupportedVariant(&'static str)`. Ein Commit eines Plans mit unkodierbarem Wert scheitert **vor** dem Journal-Append. `decode_reason` wird fallibel (unbekannter Tag → Fehler → Journal fail-closed, `I-7`). `#![deny(clippy::wildcard_enum_match_arm)]` auf Modulebene `journal.rs`; das notwendige `_` bei `#[non_exhaustive]` wird ausschließlich als `_ => Err(UnsupportedVariant(..))` geschrieben (per `#[expect]` mit Begründung). Exhaustivitäts-Test: Round-Trip über eine Konstantenliste aller bekannten Varianten + Tag-Eindeutigkeit. → *Verworfen:* Fallback-Tag (das ist eine stille Datenverfälschung). → *Format:* Tags unverändert, kein Migrationsbedarf. Golden-Test der bisherigen Tags (WP-F1).

**DEC-29 Deterministische Testinfrastruktur (D-01b/c/f).** *Entscheidung:* `tests/support/sync.rs` mit `wait_until(pred, Duration::from_secs(5))` (pollt `yield_now` + `Notify`, Zeit nur als Obergrenze). Neue Test-Hooks hinter `test-hooks`: `Wal::queue_depth()`, `Wal::flusher_parked() -> impl Future`. Fehlerinjektion erfolgt über Fault-VFS-Aktionen `FailOpen(errno)`, `FailWrite(errno)`, `FailRename(errno)` statt `chmod`. Fixtures werden nur über Produktions-APIs erzeugt (`Wal::open_with_key_manager` + `prepare_batch`, oder Schlüssel per `integrity_key_for_test`). Wanduhr-Durchsatzverhältnisse (`wal_recovery_runtime_stall`) wandern ins `stress`-Binary und laufen nur im Release-Profil.

**DEC-30 Fail-closed-Zeugen für WAL und Manifest (K-51, Datenort-Matrix Zeile 7).** *Entscheidung:*
- **WAL-Zeuge:** Er zählt **alle** Segmente auf: Verzeichnis-Listing `wal-*.log` (inkl. `.bak`), `pending_sealed_wals` und das aktive WAL (Snapshot unter `wal.read`, danach freigeben). Jedes Segment wird über den **Replay-Decoder** gelesen (HMAC-Kette, Entschlüsselung via Keyring/KeyManager), gematcht wird auf **dekodierte** Schlüssel gegen das Ziel-Präfix/-Dokument. Lese-, HMAC- oder Dekodierfehler ⇒ `Err` ⇒ Verdict `Unknown` (nie `Clean`). Torn-Tail des aktiven Segments gilt als Ende, nicht als Fehler (gleiche Regel wie Open-Heal).
- **Manifest-Zeuge (neu, `erasure/witness_manifest.rs`):** Das Manifest trägt nur Pfade und `max_tx`, keine Nutzdaten (`manifest/entry.rs:383-398`). Geprüft wird daher die **Referenz-Vollständigkeit**: Jede SSTable, die vor dem Purge das Ziel überlappte (Liste aus dem Journal-Plan), ist (a) in Manifest-Live-Set nicht mehr enthalten, (b) physisch abwesend oder als `PendingDelete` mit Restversuchen geführt (→ Verdict `Pending`, nicht `Clean`), und (c) es existieren keine verwaisten `*.sst`/`*.erase.tmp`/`*.ctx-tmp.*` im Datenverzeichnis.
- `_ => Ok(())` entfällt: nicht unterstützte Schichten melden explizit `NotApplicable(layer)`.

→ *Verworfen:* Rohbyte-Suche (versagt bei Verschlüsselung und erzeugt bei kurzen Präfixen Falsch-Positive). → *Abnahme:* Tests „Treffer in versiegeltem Segment“, „verschlüsseltes WAL“, „Lesefehler ⇒ Unknown“ (Fault-VFS), „verwaiste SST ⇒ nicht Clean“.

**DEC-31 (EINGEFROREN — Normabgleich `docs/ENTSCHEIDUNGEN.md` D-23/D-25).** Medienebene G3 erfolgt **nicht** über `Vfs::scrub_file`, sondern über den eigenständigen Port `MediaScrub` + `ErasureStatus.media` (E10, Owner-Freigabe ausstehend).

**DEC-32 Flusher-Akkumulator (D-03).** *Entscheidung:* `WalCommand::Append.in_flight: InFlightAppend` (nicht mehr `Option`). Konstruktion nur in `Wal::enqueue_*`. Fensterbedingung: `in_flight_appends.load(Acquire) > acc.len()`. `BatchAccumulator` eliminiert die 3× duplizierte Drain-Schleife (ohne Breaking Change an `VfsFile`).

**DEC-33 (EINGEFROREN — `CommitOrderGate`, D-26 Stufe 2).** *Korrektur Rev. 2:* `WP-C1` ist bis auf Weiteres **eingefroren** (DEC-11 bleibt aktiv). Begründung: Bei `JoinHandle::abort()` eines Tasks mit Ticket `n` nach Freigabe von `commit_mutex` und vor `advance_visibility` entsteht entweder ein dauerhafter Deadlock (niemand erhöht `visible_ticket` auf `n`) oder bei Drop-Freigabe eine stille RAM/Disk-Divergenz; zudem ist `TornWrite`-Recovery bei gepipelineten Tickets nicht ohne vollständigen Gate-Drain + `forget_range` möglich. Bei bereits 25,6 Commits/fsync steht das Risiko in keinem Verhältnis zum Nutzen.

**DEC-34 Typisierte WAL-Fehler (D-04, H-1).** *Entscheidung:* `src/wal/error.rs`: `#[derive(Debug, Clone, thiserror::Error)] #[non_exhaustive] pub(crate) enum WalError { Poisoned(PoisonCause), DurabilityOutcomeUnknown { cause: PoisonCause }, Backpressure, Closed, Io(Arc<std::io::Error>), Corrupt(&'static str) }`. Flusher-Acks, Gruppen-Commit-Follower und Rollback-Entscheidung matchen auf den Typ (kein `poison_cause()`-Nachlesen, keine Strings). **Eine** Grenzabbildung `impl From<WalError> for ContextraError`: bis H-1 → `Storage(msg)` mit unveränderten Texten (Tests, die Texte prüfen, bleiben grün). Nach H-1 → `ContextraError::DurabilityOutcomeUnknown`. Damit ist WP-06 (alt) nur noch in der Außenabbildung blockiert.

**DEC-35 Scan-Pfad: Seek, Pushdown, Merge, Zero-Copy (D-05, N-1).** *Entscheidung:*
1. `SstableReader::seek_block(start)`: `partition_point` über `index` (erster Schlüssel je Block), danach Binärsuche im Block. Liest nie Blöcke vor `start`.
2. `SstableCursor` (lazy, blockweise über `BlockCache`, liefert `Bytes`-Slices **ohne Kopie** aus dem Block). Ersetzt `scan_range`/`scan_prefix` im Lesepfad, die alten Methoden bleiben für Scanner/Tests (Tier B).
3. `MemTableCursor`: holt gepufferte Chunks (≤ 256 Einträge) je Shard-Bereich unter kurzem `parking_lot`-Read-Guard, nie über `await`.
4. `collect_visible_entries` → `MergeScan`: Snapshot (`Arc`-Klone von MemTables und SST-Liste), **Locks vor jeglichem I/O frei** (N-1), Min-Heap über Quellen (neueste Quelle gewinnt bei gleichem Schlüssel, Seq-Sichtbarkeit `≤ snapshot`, Tombstone-Skip, Erasure-Gate-Filter), Abbruch bei `limit + 1` (für `next_cursor`). `MAX_SCAN_MERGE_ACCUMULATOR` entfällt für begrenzte Scans und bleibt nur für unbegrenzte.
5. Inhärente API `LsmStorage::scan_bytes(start, end, limit) -> Vec<(Bytes, Bytes)>` (Tier A, `API.md`). Der Port-Adapter `StorageEngine::scan` kopiert genau einmal (`Bytes → Vec`) bis H-4.

→ *Abnahme:* §5. Differential-Test gegen redb, Proptest `campaign_prop_lsm_ops`, Golden-SST-V4 (WP-F1), neuer Test „Flush-Rotation nicht durch laufenden Scan blockiert“ (Latch in Fault-VFS-Read).

**DEC-36 Golden-Fixtures vor jeder Pfadänderung (alt DEC-04).** WAL V3 (`MFW3`, inkl. Torn-Tail), Manifest `CMAN` v2 + `MFMN`, SST V4 (Multi-Block + Bloom), Journal-Tags, `KEYRING` (`CKR1`). Erzeugung deterministisch per `#[ignore]`-Generator, Prüfsummen (`blake3`) im Test.

**DEC-37 Panic- und Lint-Messung (G-02, G-04).** Maßgeblich: `cargo clippy -p contextra-store --no-deps --lib --features <Matrixzeile> -- -D warnings`. Die vorhandenen `deny`-Lints in `lib.rs` machen das Ergebnis selbst zum Ratchet: Toleranz 0 im Produktionscode. Danach `--all-targets` mit den Test-Allow-Attributen. Textzählung entfällt als Kennzahl. Fremd-Crate-Befunde (crypto/testkit) gehen als Handoff H-9 hinaus und werden nicht hier behoben.

**DEC-38 ENOSPC-Degraded-Modus (D-21).** `RESERVE`-Datei (Default 64 MiB, `LsmConfig::reserve_bytes`), beim Öffnen angelegt per `fallocate` `[H: contextra-sys-Unterstützung]`, sonst Schreiben von Nullen + fsync. `ENOSPC` in WAL-/Flush-Pfad ⇒ `StorageHealth::DiskFull` (neue Variante, API-Änderung in `API.md`). Schreib-APIs lehnen dann mit typisiertem Fehler ab, Lesen bleibt erlaubt. `RESERVE` wird freigegeben, um Flush + Compaction (Platz-Rückgewinnung) abzuschließen, danach wird sie neu angelegt. Kein Datenverlust, kein Poison bei reinem `ENOSPC` vor dem Write (Fault-Test `FailWrite(ENOSPC)`).

**DEC-39 (EINGEFROREN — `RankedMutex`, WP-S7).** *Korrektur Rev. 2:* Ein `tokio::task_local!`-Rangstapel geht bei `spawn_blocking` verloren und versagt bei verschobenen Lock-Guards; außerdem ist `RANK_ERASURE_KERNEL (150) → RANK_FLUSH_MUTEX (190)` noch ungeprüft. Eingefroren im Backlog; statische Registry-Prüfung hat Vorrang.

**DEC-40 Öffentliche Oberfläche.** `#![warn(unreachable_pub)]`, `cargo public-api`-Snapshot als Test-Artefakt. Tier-Regeln aus DEC-03. Demotion nur mit workspace-weitem `rg`-Nachweis (der Workspace muss dafür eingehängt sein). Die 11 Lecks (private Typen in `pub`-Signaturen) werden durch Re-Export oder `pub(crate)` der Signatur behoben.

---

## 3. Wellen, Abhängigkeiten, Dateibesitz

```
W0: WP-B1 (allein, mechanisch, berührt alle tests/**)
W1: WP-T1  WP-L1  WP-M1  WP-G1  WP-F1  WP-T2           (je disjunkt, alle ← WP-B1)
W2: WP-K1 (←L1,G1,F1)  WP-E1 (←F1)  WP-W1 (←L1,G1,T1)  WP-R1 (←M1,F1)
W3: WP-E2 (←K1,E1,W1)  WP-E3 (←G1,E1)  WP-C1 (←W1,T2)
W4: WP-D1 (←C1,W1)  WP-X1 (←C1)
W5: WP-A1 (←alle)
```
Azyklisch. **Merge-Reihenfolge innerhalb einer Welle beliebig.** Zwischen Wellen gilt die DAG-Reihenfolge. Pfade unter `tests/` beziehen sich auf die Struktur **nach** WP-B1 (`tests/<binary>/<modul>.rs`).

| WP | W | Modify / Create / Delete (exklusiv in der Welle) |
|---|---|---|
| WP-B1 | 0 | M `Cargo.toml` (`autotests=false`, `[[test]]`-Tabelle), Move `tests/*.rs` → `tests/{core,fault,legacy,inspect,differential,stress}/`, C `tests/*/main.rs`, C `tests/proc_*.rs`, M `tests/support/mod.rs` |
| WP-T1 | 1 | M Tests: `core/recovery_fd_exhaustion_regression.rs`→`proc_fd_exhaustion.rs`, `stress/wal_recovery_runtime_stall.rs`, `core/wal_backpressure.rs`, `fault/group_commit_follower_timeout_chain.rs`, `core/wal_observer_integration.rs`, `fault/flush_durability.rs`, `fault/chaos_dropped_write.rs`; M `src/lsm/tests/commit_tests.rs`, `src/wal/tests/io_tests.rs`; C `tests/support/sync.rs`; M `src/wal/fault.rs` (VFS-Aktionen, `queue_depth`/`flusher_parked`-Hooks) |
| WP-L1 | 1 | C `src/lsm/lifetime.rs`; M `src/lsm/engine.rs`, `src/lsm/recovery.rs`, `src/lsm/ops.rs` (Closed-Guard), `src/manifest/core.rs` (`_dir_lock` raus), `src/util.rs` (`DirLock`), `src/lsm/observer.rs`, `src/system_pressure.rs`, `src/erasure/ledger.rs` (Spawn-Stellen), `src/lsm/config.rs` (`dir_lock_wait`); M Tests `core/resource_leaks.rs`, `differential/redb_operation_sequence.rs`, `differential/proptest_model_based.rs`; C `core/lsm_lifecycle.rs`, `core/no_untracked_spawn.rs` |
| WP-M1 | 1 | M `src/memtable.rs`, `src/lsm/ops/compaction.rs` (nur Flush-Iteration :117), `core/memtable_shard_prefix_distribution.rs`, `benches/memtable_bench.rs`; C `core/memtable_band_model.rs` |
| WP-G1 | 1 | M `src/lib.rs`, `src/io_seam.rs`, C `src/io_seam/real_fs.rs`, M `src/wal/mod.rs` (`secure_fs` raus, Hook-Gate), `src/wal/hmac.rs` (nur Aufrufe auf Seam umstellen), `src/scanner/{wal,sstable}.rs`, `Cargo.toml` (Feature `encryption-at-rest` raus), `src/wal/tests*.rs` (Gate entfernen), `core/no_direct_fs_in_production.rs`, `core/no_encryption_feature.rs`; C `core/io_seam_temp_names.rs` |
| WP-F1 | 1 | C `tests/fixtures/{wal_v3_*.wal,manifest_cman_v2.bin,manifest_mfmn_legacy.bin,sst_v4_multi_block.sst,journal_tags_v1.bin}`, C `core/format_golden_{wal_v3,manifest,sstable_v4,journal}.rs` |
| WP-T2 | 1 | M `fault/chaos_task_massacre.rs`; M `src/lsm/ops/write.rs` **nur** Cancel-Safety (`LeaderCancelGuard`, Follower-Abbruch) |
| WP-K1 | 2 | C `src/keyring.rs`; M `src/wal/hmac.rs`, `src/erasure/mod.rs` (`open_early`-Signatur), `src/lsm/recovery.rs`, `src/lsm/config.rs` (Secret-Hygiene), `src/lib.rs` (`mod keyring`); C `fault/keyring_crash.rs`, `core/keyring_migration.rs`, `core/erasure_ledger_restart.rs`, `tests/fixtures/keyring_ckr1.bin` |
| WP-E1 | 2 | M `src/erasure/journal.rs`; C `core/journal_codec_exhaustive.rs` |
| WP-W1 | 2 | C `src/wal/error.rs`; M `src/wal/flusher.rs`, `src/wal/io.rs`, `src/wal/mod.rs`, `src/lsm/group_commit.rs`, `src/lsm/ops/write.rs` (Fehlerabbildung, N-2); C `fault/durability_outcome_typed.rs`, `core/flusher_window_unguarded.rs` |
| WP-R1 | 2 | M `src/sstable/reader_ext.rs`, `src/sstable/stream.rs`, `src/sstable/reader.rs`, `src/lsm/scan.rs`, `src/lsm/ops/read.rs`, `src/lsm/ops.rs` (Adapter), `src/memtable.rs` (Cursor), `benches/redb_comparative_bench.rs`, `benches/sstable_bench.rs`; C `core/scan_seek_pushdown.rs`, `fault/scan_does_not_block_flush.rs` |
| WP-E2 | 3 | C `src/erasure/witness_manifest.rs`; M `src/erasure/purge_lsm.rs` (Scanner), `src/wal/replay.rs` (Segment-Enumerator `pub(crate)`), `src/erasure/mod.rs` (Registrierung); C `fault/erasure_witness_failclosed.rs` |
| WP-E3 | 3 | M `src/io_seam.rs`, `src/io_seam/real_fs.rs` (`scrub_file`), `src/erasure/pending.rs`, `src/erasure/gate.rs` (Verdict-Stufe); C `fault/scrub_crash.rs` |
| WP-C1 | 3 | C `src/lsm/commit_gate.rs`; M `src/lsm/ops/write.rs`, `src/lsm/ops/compaction.rs` (Rotationsbarriere), `src/erasure/purge_lsm.rs` (Purge-Barriere), `src/lib.rs` (`cfg(loom)`-Block), `src/loom_api.rs`; C `tests/loom_commit_gate.rs`, `tests/loom_fence.rs`, `tests/loom_visibility.rs` |
| WP-D1 | 4 | C `src/reserve.rs`; M `src/lsm/recovery.rs`, `src/lsm/engine.rs` (`StorageHealth::DiskFull`), `src/wal/io.rs`, `src/lsm/ops/compaction.rs`; C `fault/enospc_degraded.rs` |
| WP-X1 | 4 | M `src/lsm/lock_order.rs`, `src/sync.rs` + alle Akquisitionsstellen (nur Typ-/Aufrufumstellung); C `core/lock_order_registry.rs` |
| WP-A1 | 5 | Lint-Funde (keine Logik), `src/lib.rs` Re-Exports, `API.md`, `SPEC.md`, `STATUS.md`; C `tests/public_api.txt` |

Konfliktprüfung W2: `src/erasure/mod.rs` gehört nur K1 (E2 erst W3). `src/memtable.rs` gehört nur R1. `src/lsm/ops/write.rs` gehört nur W1. `src/wal/hmac.rs` gehört nur K1. `src/lsm/recovery.rs` gehört nur K1. W3: `src/erasure/purge_lsm.rs` → E2 **und** C1 berühren ihn. **Regel:** E2 merged zuerst, C1 rebased (C1 ändert nur die Barriere-Zeilen). Das ist die einzige Ausnahme und hier dokumentiert.

---

## 4. Arbeitspakete

Jedes WP: **Ziel · Ursache · Schritte · Tests · Gate.** Zum Gate gehört immer `cargo check -p contextra-store --all-targets --locked` in den betroffenen Matrixzeilen (§6), `cargo clippy -p contextra-store --no-deps --all-targets -- -D warnings` auf den geänderten Dateien und die Aktualisierung von `STATUS.md`.

### WP-B1 — Build-Konsolidierung (P0, B-02) · DEC-23
1. Baseline messen: `/usr/bin/time -v cargo test -p contextra-store --release --features fault-injection,inspect,legacy-wal-key,test-hooks --no-run`, `cargo nextest list … | wc -l`. Beides in `STATUS.md`.
2. Zuordnung jeder Testdatei zu einem Binary. Kriterien: aktivierte `cfg(feature)`, prozessglobaler Zustand (`setrlimit`, FD-Zählung, Env), Laufzeit > 10 s → `stress`.
3. Mechanische Umstellung: `mod support;` → `use crate::support;`; Datei-Inner-Attribute `#![cfg(...)]`/`#![allow(...)]` bleiben als Modul-Attribute gültig. `#![allow(unsafe_code)]` entfällt (WP-T1 prüft).
4. Keine Logikänderung. Namenskollisionen über Modulpfade lösen.
5. Gate: Testanzahl identisch. Build-Zeit/RSS nach DEC-23. Rote Tests bleiben **genau dieselben 17** (Regressionsbeweis der Umstellung).

### WP-T1 — Testdefekte & Determinismus (P0, D-01b/c/f) · DEC-29
1. `recovery_fd_exhaustion_regression`: Seqs `2i-1` (Put) / `2i` (TxEnd), segmentübergreifend monoton (Zähler über alle 100 WALs). `setrlimit` bleibt, daher eigenes Binary `proc_fd_exhaustion`. `#![allow(unsafe_code)]` entfernen.
2. `wal_recovery_runtime_stall`: Fixture über `Wal::open_with_key_manager` erzeugen **oder** Schlüssel per `integrity_key_for_test` (`required-features = test-hooks`). Mit dem echten Schlüssel signieren. Die Verhältnisprüfung (≥ 50 %) bleibt unverändert, läuft aber nur noch im `stress`-Release-Lauf.
3. `wal_backpressure` (beide): Die `sleep(20ms)` wird durch `wait_until(|| wal.queue_depth() == cap)` ersetzt, der Flusher wird per `flusher_parked()` statt per Scan-Callback-Seiteneffekt geparkt.
4. `follower_timeout_chain`: Der Leader wird per `faults().arm(Tx(leader), Action::Block(latch))` blockiert. Der Follower startet **nach** `latch.entered()`. Die Assertion „Follower-Timeout + HMAC-Kette intakt nach Neustart“ bleibt.
5. `observer_fail_open_timeout`: Die Wanduhr-Latenzschwelle wird durch einen Strukturbeweis ersetzt: Der Observer blockiert auf einem Latch, `commit` muss **abschließen, während** der Observer noch blockiert ist, dann gilt Circuit-Breaker-Zähler +1. Das ist strenger als die alte Zeitschwelle.
6. `system_pressure_wal_queue_backpressure_transition`: Flusher per Latch blockieren, `> WAL_QUEUE_CRITICAL_THRESHOLD` Appends einreihen, `wait_until(pressure == Critical)`, freigeben.
7. Root-Tests (`wal_rotate_and_seal_readonly_guarantee`, `chaos_dropped_write…`, `flush_durability_on_failure`): `chmod` durch Fault-VFS `FailOpen(EACCES)`/`FailWrite(EIO)` ersetzen. Laufen dann unter Root und Nicht-Root gleich.
8. `commit_tests.rs:391`: Umbenennen in `test_group_commit_leader_holds_commit_mutex_during_disk_io_d26`, Kommentar korrigieren. WP-C1 invertiert den Test mit Begründung.
9. Gate: Alle Tests aus 1–8 laufen 50× grün (`nextest --retries 0`, `-j` Standard und `-j 1`) und unter Root.

### WP-L1 — Lebenszyklus `StoreLifetime` (P0, D-01d/e) · DEC-25
1. `lifetime.rs`: `StoreLifetime`, `StoreSpawner::spawn(fut)` (Token-Klon in den Task verschoben).
2. `DirLock` aus `Manifest` entfernen und in `StoreLifetime` legen. `Manifest::open` verliert den Parameter (`pub(crate)`-Signatur, kein API-Bruch laut `API.md` `[H prüfen]`).
3. Spawn-Stellen umstellen: Observer, Pressure-Monitor, Ledger, Recovery-Tasks. Der WAL-Flusher erhält den Spawner über `WalConfig` (Feld `spawner: Option<StoreSpawner>`; `None` bleibt nur für Standalone-`Wal` in Tests, dann `tokio::spawn` + `JoinHandle` im `Wal`, das beim `Drop` abbricht).
4. `closed: AtomicBool`, Guard in allen Schreib-Ops (`ops.rs`). `close()` gemäß DEC-25 (4). `next_seq_no_for_test` gaten.
5. `open`: gebundenes Warten (DEC-25 (5)).
6. Tests: `lsm_lifecycle.rs` (Schreiben nach `close` → Fehler; `close` idempotent; `close` parallel zu `commit`; drop+open innerhalb `dir_lock_wait`; zwei gleichzeitige `open` → genau einer gewinnt), FD-Leak-Test (Warm-up mit `close()`, einseitig `final ≤ baseline + 2`, zusätzlicher Fall „drop ohne close ⇒ nach `wait_until(lock frei)` keine FDs übrig“), Differential/Proptest: Reopen über `close().await`, der `drop`-Pfad wird separat geprüft. `no_untracked_spawn.rs`: Textguard `tokio::spawn(` in `src/` = 0 außerhalb `lifetime.rs` und Standalone-WAL-Fallback.
7. Gate: die 3 Dir-Lock-Tests + FD-Test 50× grün; `crash_kill_durability` 30×.

### WP-M1 — MemTable-Band-Invariante (P0, D-01a, N-3) · DEC-24
1. `const BAND_START = b"__"`, `BAND_END = b"_\x60"`; `fn in_band(key)`, `fn band_overlap(start,end)`.
2. `shard_for`: `in_band` → Hash (FNV über den Rest **ab** `__`, damit nicht registrierte `__x`-Schlüssel ebenfalls verteilt werden; bisheriges Verhalten bei registrierten Präfixen bleibt bitgleich, weil `RESERVED_PREFIXES` nur Shard-Wahl, keine Persistenz betreffen). Sonst Range.
3. `shard_range_for_prefix/bounds`: `band_overlap` → alle, sonst `shard(start)..=shard(end_effective)`.
4. Doku in `memtable.rs` und `SPEC.md` §3 (`INV-MT-SHARD-1`) korrigieren.
5. `iter()`/`iter_latest()`: Nicht-Band-Anteil per Shard-Konkatenation, Band-Anteil per k-Wege-Merge. Stabile Versionsreihenfolge je Schlüssel unverändert. Flush (`ops/compaction.rs:117`) profitiert ohne Codeänderung, nur die Iteration bleibt dieselbe.
6. Test neu fassen: Monotonie **außerhalb** des Bands (Proptest), Model-Equivalence für Scans (Proptest, 10 000 Fälle, Bandgrenzen-Generator), Verteilungstest des Bands (keine Shard > 2× Mittel bei 10 000 Systemschlüsseln).
7. Gate: `memtable_bench` (`iter`, `scan_prefix`, `put` parallel) ohne Regression, `iter` ≥ 20 % schneller `[H]`.

### WP-G1 — Seam, Temp-Namen, Guards (P0/P1, D-01g, E-09, §6.2) · DEC-26
1. `RealFs` nach `io_seam/real_fs.rs`. Neue Vfs-Methoden: `write_atomic_with_mode`, `hard_link`, `read_dir` (async-Variante existiert), `metadata_mode`.
2. `temp_path_for`/`is_store_temp`. Alle Temp-Erzeuger (`write_atomic`, Manifest-Rollover, Integritätsschlüssel, Erasure-Temp) umstellen. Sweep beim Öffnen. `MANIFEST.new.*` und `.erase.tmp` behalten ihre eigene Recovery-Semantik (vorher prüfen, ob Sweep sie anfassen darf: **nein** für `.erase.tmp`, denn die gehören dem Journal (`collect_temp_file_paths`)).
3. `lsm/engine.rs:399,464,480`, `scanner/*` auf `StoreIo` umstellen. `secure_fs` löschen. `wal/hmac.rs`-Schlüsselpfad nutzt die Seam (wird in K1 ohnehin ersetzt; hier nur Aufrufe tauschen).
4. Feature `encryption-at-rest` aus `Cargo.toml` entfernen, die Test-`cfg` dazu entfernen. Die so gegateten Tests (KeyManager-Verschlüsselung) laufen danach **immer** und müssen grün sein. Rot ⇒ Befund melden, nicht wieder gaten.
5. `legacy_key_used_for_test` gaten. Guard-Test `no_direct_fs` strukturell (DEC-26).
6. Gate: die drei Guards grün, `io_seam_temp_names.rs`, Fault-Crash-Test „Abbruch zwischen tmp-write und rename“ (Repo-Regel 4).

### WP-F1 — Golden-Fixtures (P1, Voraussetzung für K1/E1/R1) · DEC-36
Wie alt WP-08 plus Journal-Tags. Kein Produktionscode.

### WP-T2 — `chaos_task_massacre` & Cancel-Safety (P0, alt WP-FIX-2)
1. Reproduktion: fester Seed, `CHAOS_ITERS=200`, `nextest -j 1` und Standard. Bei jedem Fehler werden Seed, Trace (`RUST_LOG=contextra_store=trace`) und Abbruchpunkt gesichert.
2. Audit der Abbruchpunkte in `leader_commit_path`/`follower_commit_path`: jedes `.await` nach `prepare_batch` (HMAC-Kette vorgerückt) und vor dem Ack. Soll: Der Abbruch eines Leaders darf weder Follower hängen lassen (Sender-Drop ⇒ Fehler) noch die HMAC-Kette unrückgebaut lassen (`LeaderCancelGuard::drop` → `rollback_hmac_sync`) oder Intent-Locks liegen lassen.
3. Ein Fix kommt nur zusammen mit einem Regressionstest, der den Abbruch an genau diesem Punkt per `Action::Block` + `JoinHandle::abort()` erzwingt.
4. Gate: 200/200 grün.

### WP-K1 — `StoreKeyring` (P0, K-33/64, A-2, D-06) · DEC-27
1. Format `CKR1` spezifizieren (Bytes-Layout im Moduldoc + `SPEC.md` §4.3), Fixture.
2. `StoreKeyring::open_or_create(io, dir, key_manager, source)`: Reihenfolge (DirLock gehalten) → `KEYRING` lesen → sonst Migration `.wal_integrity_key` → sonst neu erzeugen → durable schreiben (tmp+fsync+rename+dir-fsync).
3. `recovery.rs`: Keyring **vor** `open_early` öffnen (nach DirLock, vor `drain_pending` ist nicht nötig, da `KEYRING` nicht in `PendingDelete` geführt wird). `open_early(…, &keyring, …)`.
4. `Wal` erhält den Integritätsschlüssel aus dem Keyring. `load_or_create_integrity_key` bleibt nur als Migrationsleser.
5. `LsmConfig`: Passphrase redigieren (alt WP-05). `KeyManager` ist Default-Quelle, sobald konfiguriert. Ohne `KeyManager` gilt der Datei-Keyring mit SECURITY NOTE (Bit-Rot-Schutz, kein Manipulationsschutz bei Schreibrecht auf das Verzeichnis).
6. Tests: Neustart → Ledger `verify()` ok, `erasure_id_hmac` identisch; Migration mit bestehendem WAL (alte Kette lesbar); Rechte `0644` ⇒ Fehler; Crash an jeder Stelle von Schritt 2 (Fault-VFS) ⇒ nach Neustart konsistent (entweder alt oder neu, nie leer).
7. Gate: + `legacy-wal-key`-Matrixzeile, `crash_kill_durability` 30×.

### WP-E1 — Journal-Codecs (P0, K-50) · DEC-28
Schritte gemäß DEC. Aufrufer von `encode_reason`/`encode_target_kind` propagieren `?`. Golden-Test aus F1 muss grün bleiben (Tags unverändert).

### WP-W1 — Flusher & typisierte Fehler (P1, D-03, D-04, N-2) · DEC-32, DEC-34
1. `wal/error.rs`, Ack-Typ `Result<(), WalError>`.
2. `InFlightAppend` Pflichtfeld. `BatchAccumulator`. Die drei Drain-Schleifen werden zu einer.
3. Commit-Pfad: Rollback-Entscheidung per `match WalError`. Follower erhalten `err.clone()`.
4. N-2: `execute_group_commit_append` nimmt `&PreparedBatch` bzw. `Arc<PreparedBatch>`. Observer-Einträge werden als Slice-Referenz weitergegeben.
5. `writev`-Variante hinter Messung.
6. Tests: `flusher_window_unguarded.rs` (direktes Low-Level-Append öffnet **kein** Fenster bei Einzel-Writer; war rot vor Fix), `durability_outcome_typed.rs` (`fail_next_syncs` ⇒ alle Follower `Poisoned(FsyncFailed)`, kein Truncate, Neustart entscheidet per Replay), `commit_flusher_window_single_writer` bleibt grün.
7. Gate: `wal_bench`, `lsm_commit_probe_bench` ±Rauschen oder besser; `crash_kill_durability` 30×.

### WP-R1 — Scan-Pfad (P1, D-05, N-1) · DEC-35
1. Messen (DHAT + Criterion `range_scan`) als Ausgangswert.
2. `seek_block` + `SstableCursor`. Zuerst V4, Fallback-Zweige für V1/V3 über die bestehende Blocklogik. Golden-SST-V1/V3/V4 lesen identisch.
3. `MemTableCursor` (Band-bewusst nach DEC-24).
4. `MergeScan` in `lsm/scan.rs`, Snapshot-Erfassung, Locks frei vor erstem `await` auf I/O.
5. `scan`, `scan_bounded`, `scan_prefix*` auf `MergeScan` umstellen. `scan_bytes` neu (Tier A, `API.md`).
6. Tests: `scan_seek_pushdown.rs` (Zähler gelesener Blöcke über `BlockCache`-Statistik: Scan am Dateiende liest ≤ 2 Blöcke; Limit 10 auf 1 Mio. Einträge liest ≤ 2 Blöcke je SST), `scan_does_not_block_flush.rs`, Differential redb, Proptest-Kampagnen, Tombstone-über-Quellen-Fälle, Erasure-Gate-Filter im Scan.
7. Gate: §5-Ziele `range_scan`. `random_read` und `mixed_workload` ohne Regression.

### WP-E2 — Zeugen (P0, K-51) · DEC-30
1. `wal/replay.rs`: `pub(crate) fn enumerate_segments(io, dir, active, sealed) -> Vec<SegmentRef>` und `pub(crate) fn decode_keys(segment, keyring) -> Result<impl Iterator<Item = Result<Key>>>`.
2. WAL-Zeuge neu, fail-closed. Manifest-Zeuge neu. `NotApplicable` explizit.
3. Unit-Hashing: Segment-Hash = `blake3(path ‖ header ‖ last_hmac)` (stabil über Lesevorgänge, keine Rohdaten im Ledger).
4. Tests laut DEC-30, plus „Ziel nur im versiegelten Segment vor Flush“ ⇒ `found`.
5. Gate: Erasure-Gesamtsuite + `fault-injection`-Zeile.

### WP-E3 — Medienebene G3 (P1, K-61) · DEC-31
1. `scrub_file` in `RealFs` + Fault-VFS-Abbildung (überschreibbar, für Crash-Tests).
2. CoW-Erkennung `[H]`: `contextra_sys::fs_kind(path)`, falls vorhanden, sonst konservativ `UnlinkOnly`. Fehlt die Funktion, Handoff H-10 an `contextra-sys`.
3. `PendingDelete::remove_after_commit` → `scrub_file` für Datendateien. Das Verdict trägt `ScrubLevel`.
4. Tests: Inhalt nach Scrub auf ext4/tmpfs nicht mehr lesbar (vor Unlink per offenem FD geprüft), Crash nach Overwrite vor Unlink ⇒ `drain_pending` vollendet, Verdict-Stufe korrekt durchgereicht.
5. `SPEC.md`/`API.md`: Aussage zur Medienebene exakt so eng wie die Stufe.

### WP-C1 — `CommitOrderGate` (P1, D-02/D-26 Stufe 2) · DEC-33
1. N-4 prüfen (Observer-Reihenfolge). Bei Verstoß: zuerst separat beheben (Observer nach `advance_visibility`), mit eigenem Test.
2. `commit_gate.rs` (Ticket, `wait_turn`, `drain`, `close_with(err)`) über `crate::sync` (Loom-fähig). Loom-Modelle (Gate + Fence + Visibility, alt WP-09).
3. Commit-Pfad nach DEC-33 umbauen. Single- und Gruppenpfad nutzen denselben Gate.
4. Rotations- und Purge-Barriere.
5. Test aus T1-8 invertieren und umbenennen: `…_releases_commit_mutex_during_disk_io` mit Begründung DEC-33 (Repo-Regel 9: Wechsel ist im PR beschrieben).
6. Messung nach §5. **Entscheidungsregel:** Schwelle erreicht ⇒ Merge, `SPEC.md` DEC-11 als „ersetzt durch DEC-33“ markieren. Schwelle verfehlt ⇒ kein Merge, Evidenz ablegen, DEC-11 bleibt.

### WP-D1 — ENOSPC (P2, D-21) · DEC-38
Fault-Test `FailWrite(ENOSPC)` auf WAL-Append, SST-Write und Manifest-Append ⇒ `DiskFull`, keine Poison bei Fehler vor Write, Lesen ok, Erholung nach Platzfreigabe ohne Neustart.

### WP-X1 — `RankedMutex` (P2, WP-S7) · DEC-39
Wie alt WP-02/WP-07 zusammengelegt. Registry-Test + Debug-Lauf aller Suiten ohne Rangverletzung. Release-Bench ±Rauschen.

### WP-A1 — Lint, Panic, API (P2, G-02, G-04, API) · DEC-37, DEC-40
1. Clippy-Matrix nach DEC-37. Befunde einzeln beheben, `#[allow]` nur mit Begründungskommentar.
2. `unreachable_pub`, `cargo public-api`-Snapshot.
3. Tier-Demotion (DEC-03), nur mit eingehängtem Workspace (`rg` über `crates/*`, `benchmarks/*`).
4. Modulschichtung (alt WP-12: `limits.rs`, `health.rs`, `layering_guard.rs`).
5. `API.md`/`SPEC.md`-Verifikationsstatus auf real gelaufenen Stand setzen.

---

## 5. Leistungsziele & Messprotokoll

**Protokoll (Pflicht für R1, W1, M1, C1, X1):** `BENCH_DATA_DIR` auf validiertem ext4-Blockgerät (`require_real_fsync`). Release, `cargo bench -p contextra-store --bench <b> -- --save-baseline before|after`, 3 Läufe, Median, CPU-Governor `performance`, keine Parallellast. Ergebnis mit Hardware/Kernel/FS in `evidence/<datum>-<wp>/README.md`. Baselines werden nur bei belegter Verbesserung aktualisiert (Repo-Regel 6). Eine Recall- oder Korrektheitsregression blockiert den Merge.

| Szenario (`redb_comparative_bench`) | IST 01.12. (× redb, < 1 = schneller) | Ziel | Träger |
|---|---|---|---|
| `range_scan` (500er) | 3,15× | **≤ 1,5×** über `scan_bytes`; ≤ 2,0× über Port bis H-4 | WP-R1 |
| `mixed_workload` | 1,68× | ≤ 1,3× | WP-R1 (Lesen), WP-C1 (Schreiben) |
| `sequential_write` (Einzel-Commit, fsync-gebunden) | 1,26× | ≤ 1,15×; physische Grenze = 1 fsync/Commit | WP-W1 |
| `random_read` | 0,81× | ≤ 0,85× (keine Regression) | — |
| Concurrency 8/32 Writer (`lsm_concurrency_bench`) | Basis | ≥ +15 % (Merge-Schwelle) | WP-C1 |
| Allokationen je 500er-Scan (DHAT) | 1 089,8 Blöcke / 242 623 B | ≤ 120 Blöcke über `scan_bytes` | WP-R1 |
| Allokationen je Commit (DHAT) | 45,7 Blöcke / 7,98 KB | ≤ 30 Blöcke ohne H-5; ≤ 20 mit H-5 | WP-W1, H-5 |
| Stress-Build | > 3 600 s / 2,3 GiB | ≤ 900 s / ≤ 1,5 GiB | WP-B1 |

---

## 6. Verifikationsmatrix & Definition of Done

**Matrix (DEC-17, real fahren):** `default` · `fault-injection,test-hooks` · `fault-injection,inspect,legacy-wal-key,test-hooks` (= Stress) · `legacy-wal-key` · `block-cache-v2` · `docid-128` · `memory-only-storage` · `RUSTFLAGS="--cfg loom"` (Loom-Tests, `--release`).

**DoD je WP:** (1) Gate grün in den betroffenen Matrixzeilen; (2) neue/geänderte Schreibpfade mit Crash-/Fault-Test; (3) `STATUS.md` mit ausgeführten **und nicht ausgeführten** Befehlen und Ergebnissen; (4) `API.md`/`SPEC.md` synchron; (5) DEC nach `SPEC.md` §1 übertragen; (6) kein neuer `#[ignore]`.

**DoD des Plans (Auslieferungsstopp S1 aufheben):** 0 rote Tests in `cargo nextest run -p contextra-store --locked` und in der Stress-Zeile (unter Root und Nicht-Root). WP-K1, WP-E1, WP-E2, WP-E3 abgeschlossen. Stress-Build innerhalb des CI-Timeouts. §5-Ziele `range_scan` und `mixed_workload` erreicht oder mit Messbeleg begründet verfehlt.

---

## 7. Abbildung alter Pakete & Handoffs

| Alt | Neu |
|---|---|
| WP-01 (Basis/Doku) | WP-G1 (Features/Seam) + WP-A1 (Doku, Deps `uuid`/`memmap2`, `kv/`, Sealer) |
| WP-02, WP-07 (Lock-Registry, Lockdep) | WP-X1 |
| WP-03 / WP-FIX-2 (Chaos) | WP-T2 |
| WP-04 (Lifecycle/Closed) | WP-L1 |
| WP-05 (Config-Secret) | WP-K1 |
| WP-06 (DurabilityOutcomeUnknown) | WP-W1 (intern) + H-1 (Außenvariante) |
| WP-08 (Golden) | WP-F1 |
| WP-09 (Loom) | WP-C1 |
| WP-10 (Allokation) | WP-M1 + WP-R1 |
| WP-11, WP-12 (Lint, Schichtung) | WP-A1 |
| WP-IO-1, WP-HYGIENE-1 | WP-G1 |
| WP-2B-S2 | WP-C1 |
| WP-16 (Durchsatz) | §5 + WP-R1/W1/C1 |

| ID | Ziel | Inhalt | Blockiert |
|---|---|---|---|
| H-1 | `contextra-types` | `ContextraError::DurabilityOutcomeUnknown` | nur Außenabbildung in WP-W1 |
| H-2 | `capabilities.toml`, `docs/SPEC.md` §3.1 + Anhang A | `contextra-sync` aus `may_depend_on` (Erratum) | — |
| H-3 | `contextra-engine` | `storage.snapshot_registry()` statt Feldzugriff | Feld-Demotion WP-A1 |
| H-4 | `contextra-ports` | `StorageEngine::scan` → `Bytes`/Callback | Port-Ziel ≤ 1,5× |
| H-5 | `contextra-ports` | `BoxFuture` aus `commit`/`put` (RPITIT/`async fn` in Trait) | Commit-Allokationsziel ≤ 20 |
| H-6 | Workspace-`Cargo.toml` | `[profile.stress] inherits="release", debug=0, lto=false, codegen-units=64, incremental=false`; CI-Job `stress__store` auf `nextest` + 6 Binaries | Build-Ziel |
| H-7 | Unsafe-Inventar-Skript (`037_unsafe_inventar`) | Token-basiert zählen (`unsafe {`, `unsafe fn`, `unsafe impl`), Strings/Kommentare ausnehmen | Falsch-Positiv |
| H-8 | `contextra-durable-fs` (optional) | Scrub-Primitive konsolidieren (Erratum + 3-fach-Änderung) | — |
| H-9 | `contextra-crypto`, `contextra-testkit` | eigene Clippy-Befunde | Workspace-Clippy |
| H-10 | `contextra-sys` | `fs_kind(path)` (CoW-Erkennung), ggf. `fallocate` | genaue `ScrubLevel`, RESERVE-Effizienz |
| H-11 | `docs/SPEC.md` Anhang A | Errata für `INV-MT-SHARD-1`, `INV-LIFE-1`, `CKR1`-Format, DEC-33 (falls gemergt) | Normkonsistenz (Repo-Regel 1) |
