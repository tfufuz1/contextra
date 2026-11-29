# `contextra-durable-fs` — Spezifikation Ist-/Soll-Zustand

| | |
|---|---|
| **Crate** | `contextra-durable-fs` 0.1.0 (Klasse A, Ring 0, Manifest-Reife `beta`) |
| **Basis** | `tfufuz1/contextra` @ `56f2fd43b` (HEAD beim Klonen), Stand 2026-11-29 |
| **Autor/Rolle** | Principal Rust Engineer (Durability, Concurrency, Speicherkerne) |
| **Status dieses Dokuments** | Entwurf zur Owner-Freigabe; enthält Entscheidungsvorschläge (§9), die noch nicht freigegeben sind |
| **Normative Wörter** | **MUSS / DARF NICHT** = zwingend · **SOLL** = Regel mit begründeter Ausnahme · **KANN** = optional |

---

## 0. Kurzfassung (Management Summary)

Der Crate ist klein (3 268 Zeilen inkl. Tests, ~1 900 Zeilen Produktivcode), sauber lesbar und ohne `unsafe`. Die 40 vorhandenen Tests laufen grün. **Er ist aber nicht „stabil / produktionsreif“**, wie die README behauptet. Ich habe **elf Befunde per Sondierungstest reproduziert** und weitere statisch aus dem Code abgeleitet. Die schwerwiegendsten:

| # | Befund (Kurzform) | Folge | Beleg |
|---|---|---|---|
| F-01 | `DirLock` sperrt nicht: zweites `acquire` gelingt, `Drop` löscht die Lockdatei des Erstbesitzers | Zwei Prozesse schreiben gleichzeitig in dasselbe Verzeichnis | reproduziert |
| F-02 | Journal-Recovery `TruncateCorruptTail` kürzt bei Korruption *mitten* im Log und vernichtet gültige Folge-Records (4 von 5 Records weg) | stiller Datenverlust bestätigter Records | reproduziert |
| F-03 | CRC deckt nur den Payload, nicht `seq`/`len`; Bit-Flip in `seq` wird nicht erkannt (`[1,2]` → `[127,2]`) | Verstoß gegen SPEC R-9 / INV-INTEGRITY-1 | reproduziert |
| F-04 | `AppendOnlyJournal::open()` schlägt nach dem *typischen* Crash (Torn Tail) fehl und setzt Health auf `Degraded` | Crash-Recovery erfordert Handarbeit | reproduziert |
| F-05 | Kein Rollback bei Teilschreibfehler im `append` | spätere bestätigte Records liegen hinter Müll und gehen bei Recovery verloren | statisch |
| F-06 | Zwei `AppendOnlyJournal` auf derselben Datei: beide vergeben `seq = 1` | doppelte Sequenznummern, verschränkte Frames | reproduziert |
| F-07 | `HealthState::ReadOnly` wird von nichts ausgelöst (`Enospc` nur in Tests) und blockiert `append` nicht | ENOSPC-Pfad ist toter Code | reproduziert + grep |
| F-08 | `atomic_replace`/`rename_durable`/`durable_remove` scheitern bei relativen Bare-Dateinamen (`"foo.txt"`) | `parent()` liefert `""`, `open("")` → ENOENT | reproduziert |
| F-09 | Temp-Name `.{name}.tmp.{pid}.{n}` kollidiert nach Crash bei PID-Wiederverwendung (Container: PID 1) → dauerhaft `EEXIST` beim ersten Schreiben | Schreiben schlägt nach Crash fehl; SPEC R-8(4) (Sweep) fehlt | reproduziert |
| F-10 | `PendingDeleteJournal::process(durable_remove)` bleibt bei bereits gelöschter Datei hängen (`Io(NotFound)` statt `NotFound`) | Lösch-Queue steckt dauerhaft fest | reproduziert |
| F-18 | Die „Crash-Matrix“ ist tautologisch: Fehler werden *vor* dem Aufruf der echten Implementierung zurückgegeben; Journal/Handle/Scrub sind nicht injizierbar | `INV-VFS-ATOMIC-1` ist faktisch **nicht** getestet | statisch |

**Gesamturteil:** Fundament ist gut, aber die Durability-Zusagen (Locking, Recovery-Semantik, Poison-Durchsetzung, Crash-Tests) sind nicht eingelöst. Dieses Dokument legt (a) den belegten Ist-Zustand, (b) einen widerspruchsfreien Soll-Zustand und (c) einen gestaffelten Umsetzungsplan mit Abnahmekriterien fest. Phase 1 (§8) behebt alle P0/P1-Befunde **ohne** Format-Bruch; Phase 2 führt Journal-Format v2 ein (kein Konsument im Workspace ⇒ Bruch ist kostenlos, siehe §1.2).

---

## 1. Scope, Rolle, Nicht-Ziele

### 1.1 Zweck
Crash-konsistente Dateisystem-Primitiven für Contextra: atomares Ersetzen (R-8), Append-only-Journal mit Prüfsummen, Lösch-Queue, Verzeichnissperre, Health-/Poison-Zustandsautomat, Scrubbing, Fault-Injection.

### 1.2 Rolle im Workspace (belegt)
- **Blatt ohne Abhängige:** Kein anderes Crate deklariert `contextra-durable-fs` als Abhängigkeit (`grep` über alle `Cargo.toml`). SPEC §3 E-04: „Blatt ohne Abhängige“.
- **Referenzimplementierung / Konformanz-Ziel** für SPEC R-8; `store` und `vector` duplizieren bewusst eigene Primitiven (ENTSCHEIDUNGEN D-12), die Verhaltensgleichheit sichert die Konformanzsuite (SPEC §8.3), **nicht** geteilter Code.
- Mögliche Zukunft: `engine`-Adapter für `MediaScrub` (D-25, **Freigabe steht aus**).
- **Folge:** Da es keine Konsumenten gibt, sind API- und On-Disk-Format-Brüche heute kostenlos. Das Fenster schließt sich, sobald D-25 umgesetzt wird. Format v2 (§5.8) SOLL daher **vor** dem ersten Konsumenten festgeschrieben werden.

### 1.3 Nicht-Ziele
- Kein Netzwerk-/Cloud-/FUSE-Dateisystem-Support (explizit abgewiesen, siehe `FsClass`).
- Kein asynchrones I/O (synchrone API bleibt; Aufrufer kapseln mit `spawn_blocking`, SPEC INV-NOAWAIT-1).
- Keine forensisch belastbare Löschung (SPEC K-61: „Unlink ≠ Löschung“); Scrub ist *best effort*.
- Kein `unsafe` (Workspace-Lint `unsafe_code = "deny"`, Crate `#![forbid(unsafe_code)]`, `unsafe_island = false`).
- Keine Laufzeit-Abhängigkeit zu höheren Crates (AGENTS.md: „Keine Abhängigkeit zu höheren Crates“).

### 1.4 Plattformmatrix (Soll)

| Plattform | Tier | Dir-Sync | Locking | Scrub | Bemerkung |
|---|---|---|---|---|---|
| Linux ext4/xfs/f2fs | 1 | ja | `flock` via `File::try_lock` | ja | Referenzplattform |
| Linux btrfs/zfs/bcachefs | 1 (Scrub verweigert) | ja | ja | **verweigert** (CoW) | |
| Linux tmpfs/overlay | 2 | ja | ja | nein | `Volatile`/Überlagerung, nur Tests/Container |
| macOS (APFS) | 2 | ja (`sync_all` ⇒ `F_FULLFSYNC`, in CI zu verifizieren) | ja | verweigert (`Unsupported`) | |
| Windows (NTFS) | 2 (SPEC E-16) | **No-op, `DirSyncUnavailable`** | ja (`LockFileEx` via std) | verweigert | `ErasureProfile::Regulated` abgelehnt |
| NFS/SMB/FUSE/Cloud-Sync | – | – | abgewiesen | – | `UnsupportedFilesystem` |

---

## 2. Methodik und Verifikationsumfang (was ich getan habe — und was nicht)

**Getan**
1. Repository geklont, alle 8 Quelldateien des Crates (plus Tests, Benchmark, Beispiel), Manifest, README/API.md/AGENTS.md, `capabilities.toml`, `clippy.toml`, Workspace-`Cargo.toml`, `docs/SPEC.md` (R-8, R-9, Invarianten, E-04/E-09/E-16), `docs/ENTSCHEIDUNGEN.md` (D-12, D-25) gelesen.
2. Toolchain über conda-forge beschafft (Rust **1.94.0**; `rustup` nicht verfügbar, daher wird `rust-toolchain.toml` = 1.89.0 hier ignoriert).
3. Baseline: `cargo test -p contextra-durable-fs --locked` → **alle Tests grün** (40 Tests in 11 Testbinaries, 0 fehlgeschlagen).
4. `cargo build --no-default-features` ✔, `cargo clippy --lib` ✔ sauber, `cargo clippy --all-targets` ✘ (14 × `expect_used`, siehe F-26).
5. **Sondierungstests** (temporär, nicht im Repo hinterlassen; `git status` sauber) zu F-01, F-02, F-03, F-04, F-06, F-07, F-08, F-09, F-10, F-11, F-22.

**Nicht getan / nicht verifizierbar (blinde Flecken der Analyse selbst)**
- **Keine Ausführung auf macOS/Windows**; Aussagen dazu sind aus Code/Doku abgeleitet.
- **Keine Ausführung mit Toolchain 1.89.0** (nur 1.94). `File::try_lock` ist laut Rust-Release-Notes ab 1.89 stabil — **vor Umsetzung in CI mit exakt 1.89.0 bestätigen**.
- **Kein echter Stromausfall/Medienfehler**: Alle Crash-Aussagen sind Modellaussagen (siehe §5.12). Echte Durability hängt zusätzlich von Controller-Cache, Mount-Optionen (`barrier`, `data=`), Firmware ab.
- Die Verweise im Code auf `§18.4`, `§23.4`, `§7.3.1`, `ADR-098`, `governance/clippy.toml`, `governance/determinism-allow.toml` sind **im Repository nicht auffindbar** (`docs/` und Wurzel durchsucht; das Verzeichnis `governance/` existiert nicht). Normative Herleitung dieser Stellen ist daher unbelegt (siehe W-07).

Kennzeichnung der Belege in §3: **[R]** = per Sondierungstest reproduziert · **[S]** = statisch aus Code abgeleitet · **[G]** = per grep/Build/Clippy belegt.

---

## 3. Ist-Zustand

### 3.1 Inventar

| Modul | Zeilen | Inhalt |
|---|---:|---|
| `lib.rs` | 455 | **Logik** (nicht nur Re-Exports): `FsClass`, `fs_class`, `DurableHandle`, `DirLock`, `atomic_replace*`, `durable_remove*`, `rename_durable`, `scrub_and_remove*`, `sync_dir*` |
| `journal.rs` | 436 | `AppendOnlyJournal` (Binärframes, CRC32), `PendingDeleteJournal` (Textzeilen) |
| `scrub.rs` | 318 | `scrub_if_safe*`, `scrub_file_with_rate_limit`, mountinfo-CoW-Erkennung |
| `fault_injector.rs` | 300 | `FaultInjector`-Trait, `NoFault`, `FaultInjectingVfs` |
| `health.rs` | 139 | `HealthState`, `HealthEvent`, `AtomicHealthState` (CAS-Loop) |
| `vfs.rs` | 141 | `Vfs`-Trait, `StdVfs`/`RealFs`, Temp-Namen, `TmpFileGuard` |
| `error.rs` | 73 | `DurableFsError` (7 Varianten, `#[non_exhaustive]`) |
| `platform.rs` | 48 | `sync_file`, `sync_dir_path` (Windows: No-op) |

Abhängigkeiten (Produktion): `thiserror`; optional `crc32fast`, `serde`, `tracing`. Dev: `tempfile`, `proptest`, `criterion`, `contextra-testkit`.
Features: `default = ["std","crc"]`, `std`, `crc`, `serde`, `tracing`, `inspect`.

### 3.2 Was heute gut ist (zu erhalten)
- `#![forbid(unsafe_code)]`, Lints `unwrap/expect/panic` verboten, `indexing_slicing` verboten (Lib clippy-sauber).
- Fail-closed `AtomicHealthState::load`: unbekannte Rohwerte ⇒ `Poisoned`. `Poisoned` ist absorbierend (CAS-Loop korrekt).
- `atomic_replace` hat die richtige Grundreihenfolge (tmp `create_new` → `write_all` → `fsync` → `rename` → Dir-Sync) und einen Cleanup-Guard.
- `DurableHandle::get_ref/get_mut` liefern bei Vergiftung `None`.
- Scrub: Symlink-/Nicht-Regulär-Prüfung, Hardlink-Verweigerung, CoW-Verweigerung (Linux), Zero-Readback.
- Kein Hintergrund-Thread, keine globalen Singletons außer dem Temp-Zähler.

### 3.3 Testinventar und Aussagekraft

| Datei | Tests | Aussage | Bewertung |
|---|---:|---|---|
| `inv_crash_matrix.rs` | 2 | „Crash“ vor Write/fsync/rename | **tautologisch** (F-18) |
| `fault_injector_tests.rs` | 8 | Injektor-Hooks einzeln | brauchbar, aber nur Einzel-Fehler |
| `journal_property_tests.rs` | 3 | Beispieltests; **`proptest` wird nicht verwendet** (F-19) | Name irreführend |
| `journal_crash_resume.rs` | 1 | Idempotenz PendingDelete | brauchbar |
| `scrub_*` | 14 | Refusal-Matrix, Readback | gut für Linux |
| `p03_health_state_tests.rs` | 6 | Zustandsübergänge | gut, aber kein Loom/Concurrency |
| übrige | 6 | Basis | Smoke |

**Nicht vorhanden:** Fuzzing, Loom-Modell, echte Property-Tests, Crash-Enumeration, Mutation-Tests für diesen Crate (`mutants-guarantees.toml` enthält keinen `durable`-Eintrag), Plattform-Matrix. **Der Crate wird in keinem CI-Workflow getestet:** `.github/workflows/erasure-gates.yml` führt `contextra-testkit` aus; `capabilities.toml` deklariert `ci_class = 'pr'` und einen Testbefehl, der Workflow ruft ihn nicht auf **[G]**.

---

## 4. Befunde

Schweregrade: **P0** = verletzt Durability-/Integritätszusage oder erlaubt Datenverlust · **P1** = Fehlfunktion/Vertragsbruch/Sicherheit · **P2** = Härtung/Wartbarkeit · **P3** = Hygiene.

### 4.1 P0

| ID | Ort | Befund | Beleg | Soll |
|---|---|---|---|---|
| **F-01** | `lib.rs` `DirLock` | `OpenOptions::create(true)` ohne Locking ⇒ kein gegenseitiger Ausschluss. Zweites `acquire` ⇒ `Ok`. `Drop` ruft `remove_file(.dirlock)` auch dann, wenn ein anderer Besitzer die Sperre hält; nach dem Drop des zweiten Handles existiert die Datei nicht mehr. Windows-`share_access(7)` erlaubt zusätzlich Löschen/Umbenennen. | [R] `first=Ok second=Ok`; Datei nach Drop weg | §5.9 |
| **F-02** | `journal.rs` `handle_recovery_corruption` | `TruncateCorruptTail` schneidet am **ersten** ungültigen Record ab, unabhängig davon, ob dahinter noch gültige, bestätigte Records liegen. Torn Tail (erwartet) und Mid-Log-Korruption (Bit-Rot) werden nicht unterschieden. | [R] 5 Records, Byte in Record 2 kaputt ⇒ 1 Record bleibt, Datei von 140 → 28 Bytes | §5.8.4 |
| **F-03** | `journal.rs` Frame | CRC32 nur über Payload. `seq` und `len` sind ungeschützt. | [R] Bit-Flip in `seq`: `Ok([127, 2])` | §5.8.2 |
| **F-04** | `journal.rs` `open_with_policy` | Öffnet mit `FailClosed`. Ein abgeschnittener letzter Record (Normalfall nach Crash) ⇒ `Err(Corruption)` + `HealthEvent::ReadChecksumWarning`. Der Standard-Weg kann sich also nach Crash nicht selbst heilen; Nutzer müssen `open_without_recovery` + `recover(Truncate…)` kennen. | [R] `Err("incomplete record header")` | §5.8.4 |
| **F-05** | `journal.rs` `append` | Zwei getrennte `write_all` (Header, Payload) ohne Rollback. Schlägt der zweite fehl (ENOSPC/EIO), bleibt ein Header-Torso im File; der nächste `append` hängt dahinter an. Alle danach bestätigten Records sind bei Recovery nicht erreichbar bzw. werden abgeschnitten. | [S] | §5.8.3 |
| **F-06** | `journal.rs` `open_*` | Keine Dateisperre, kein `O_APPEND` (stattdessen `seek(End)`+`write`). Zwei Handles/Prozesse verschränken Frames. | [R] beide `seq = 1` | §5.8.5 |

### 4.2 P1

| ID | Ort | Befund | Beleg | Soll |
|---|---|---|---|---|
| **F-07** | `health.rs`/`journal.rs` | `HealthEvent::Enospc` wird in **keinem** Produktivpfad ausgelöst; `append` prüft nur `is_poisoned()`, nicht `allows_writes()`. `ReadOnly` ⇒ `append` erfolgreich. Doku von `ReadOnly` verspricht Abweisung. | [R] `health=ReadOnly allows_writes=false append -> Ok(1)`; grep | §5.4 |
| **F-08** | `lib.rs` | `path.parent()` ist bei `"foo.txt"` `Some("")`; `flush_dir("")` ⇒ `File::open("")` ⇒ ENOENT. Betrifft `atomic_replace`, `rename_durable`, `durable_remove`, `scrub_*`. | [R] alle drei ⇒ `No such file or directory` | §5.5.2 |
| **F-09** | `vfs.rs` `generate_tmp_path` | Name `.{name}.tmp.{pid}.{zähler}`; Zähler startet je Prozess bei 0. Verwaiste Temp-Datei eines abgestürzten Prozesses mit gleicher PID (typisch: PID 1 im Container) ⇒ `create_new` ⇒ `EEXIST` ⇒ Schreiben schlägt fehl (der nächste Versuch klappt nur zufällig durch Zählererhöhung). SPEC R-8(4) (Sweep verwaister Temp-Dateien beim Start) ist nicht implementiert. | [R] 1. Versuch `File exists`, 2. `Ok` | §5.6.3 |
| **F-10** | `lib.rs`/`journal.rs` | `durable_remove`, `rename_durable`, `atomic_replace`, `scrub_and_remove` mappen `NotFound` auf `Io(NotFound)`; nur `StdVfs::read/list/len` liefern `NotFound{path}`. `PendingDeleteJournal::process` behandelt nur `DurableFsError::NotFound` als „bereits erledigt“. ⇒ Eintrag für bereits gelöschte Datei blockiert die Queue dauerhaft. | [R] `Err(No such file…)`, Eintrag bleibt | §5.3, §5.8.7 |
| **F-11** | `journal.rs` PendingDelete | Textformat mit `to_string_lossy`, zeilenweise: Nicht-UTF-8-Pfade werden verändert, Pfade mit `\n` zerfallen in zwei Einträge ⇒ **falsche Datei wird gelöscht/Eintrag geht verloren**. Keine Prüfsumme. | [R] roundtrip `false`; `["/tmp/a","b.seg"]` | §5.8.7 |
| **F-12** | `lib.rs` `atomic_replace_with_injector` | SPEC R-8(3): „`sync_dir` nach erfolgreichem `rename` fehlgeschlagen ⇒ `Poisoned`“. Ist: gewöhnlicher `Err(Io)`, kein Health-Ereignis; der Aufrufer kann „neuer Inhalt sichtbar, Durability unbekannt“ nicht von „nicht angewendet“ unterscheiden. Ebenso: `fsync(tmp)`-Fehler vergiftet nichts (SPEC R-8(2)). | [S] | §5.4, §5.6 |
| **F-13** | `journal.rs` `calculate_crc32` | Ohne Feature `crc` wird ein `sum*31+b`-Hash verwendet, **kein CRC**; das On-Disk-Format hängt vom Feature ab (Journal ist ohne Feature nicht lesbar). SPEC R-9 verlangt CRC-32 IEEE via `crc32fast`. | [S] | §5.8.2, §5.15 |
| **F-14** | `journal.rs` `recover` | `vec![0u8; payload_len]` mit ungeprüftem `u32` (bis 4 GiB) **vor** der CRC-Prüfung ⇒ Allokationsabbruch (Rust bricht bei OOM ab) durch ein einzelnes korruptes Headerfeld. | [S] | §5.8.2 |
| **F-15** | `journal.rs` `GroupCommit` | `max_delay` wird nirgends ausgewertet (nur `max_bytes`). `append` meldet `Ok(seq)` ohne zu sagen, ob der Record schon dauerhaft ist; es gibt kein `durable_seq`. | [S] | §5.8.6 |
| **F-16** | `journal.rs`, `vfs.rs` | Nach Erzeugen einer Journal-/Append-Datei wird das Elternverzeichnis nicht synchronisiert ⇒ die Datei kann nach Crash fehlen, obwohl `append` `Ok` meldete. | [S] | §5.8.3 |
| **F-17** | `lib.rs` `rename_durable` | Synchronisiert nur den Ziel-Parent. Bei Verschieben zwischen Verzeichnissen bleibt der Quell-Parent unsynchronisiert ⇒ nach Crash kann die Datei an **beiden** Orten erscheinen. | [S] | §5.7 |
| **F-18** | `fault_injector.rs`, `tests/inv_crash_matrix.rs` | `FaultInjectingVfs::write_atomic` gibt injizierte Fehler **vor** `inner.write_atomic` zurück ⇒ die echte Reihenfolge (tmp→fsync→rename→dir-sync) wird nie unterbrochen. `simulate_crash` stellt Schnappschüsse wieder her; `dirty_snapshots` wird **nie befüllt** (nur `remove/clear/keys`). Würde jemand `rename` vor `fsync` ziehen, bliebe der Test grün. Journal, `DurableHandle`, `scrub_*` laufen nicht über `Vfs` und sind nicht über `FaultInjectingVfs` testbar. `AGENTS.md` verlangt „Crash-Test über `fault_injector` für jede Änderung an Schreib-/Rename-Logik“ — diese Pflicht ist mit dem heutigen Werkzeug nicht erfüllbar. | [S] | §5.12 |
| **F-19** | `Cargo.toml`, `tests/` | `proptest` ist Dev-Dependency, wird aber in keiner Datei benutzt; „Property-Tests für Journal-Recovery“ (AGENTS.md) existieren nicht. | [G] | §6 |
| **F-20** | `lib.rs` `DurableHandle` | Doku: „bei fsync- **oder Schreibfehler** vergiftet“; Code vergiftet nur bei fsync. `get_mut()` gibt `&mut File` heraus ⇒ Aufrufer kann `file.sync_all()` selbst rufen und das Poisoning umgehen. Das Journal nutzt `DurableHandle` gar nicht, sondern `Arc<AtomicHealthState>` ⇒ **zwei konkurrierende Poison-Mechanismen** mit unterschiedlichem Scope. | [S] | §5.4 |
| **F-21** | `lib.rs`, `vfs.rs`, `journal.rs` | Fail-closed wird nur in `AppendOnlyJournal::append/flush` durchgesetzt. `atomic_replace`, `StdVfs::*`, `PendingDeleteJournal::record/process` prüfen `Health` nie. | [S] | §5.4 |
| **F-34** | `lib.rs` `atomic_replace` | Temp-Datei wird mit Standardrechten (`0666 & ~umask`) erzeugt; Rechte der Zieldatei werden nicht übernommen. Eine `0600`-Datei (Schlüssel, Journals) wird beim Ersetzen z. B. `0644`. **Sicherheitsrelevant.** | [S] | §5.6.4 |

### 4.3 P2

| ID | Ort | Befund | Soll |
|---|---|---|---|
| F-22 | `fs_class` | Reine Teilstring-Heuristik auf dem Pfad: `"/srv/dropbox-archive-legit-name"` ⇒ `CloudSync` **[R]** (False Positive); `/proc`, `/sys`, `/dev/shm` ⇒ `LocalSupported` **[R]**; `Network` und `Fuse` werden **nie** geliefert, obwohl dokumentiert. | §5.10 |
| F-23 | `vfs.rs` | `list()` verschweigt Nicht-UTF-8-Namen (Datei „verschwindet“); `exists()` verschluckt Fehler (Permission ⇒ `false`); `append()` synct kein Elternverzeichnis bei Neuanlage und nutzt `fsync` statt `fdatasync`; `create_dir_all` ist nicht durabel (kein Dir-Sync der neu angelegten Ebenen). | §5.7 |
| F-24 | `scrub.rs` | (a) `scrub_and_remove` (lib.rs) prüft weder Hardlinks noch CoW noch Dateisystemklasse, `scrub_if_safe` schon ⇒ zwei divergierende Semantiken; (b) TOCTOU zwischen `symlink_metadata` und `open`; (c) Readback liest aus dem Page-Cache ⇒ beweist nichts über das Medium; (d) Fehler nach dem ersten überschriebenen Chunk hinterlässt teilzerstörte, noch referenzierte Datei ohne eigenen Fehlertyp; (e) `/proc/self/mountinfo`-Parser dekodiert keine Oktal-Escapes (`\040`), wählt „bestes“ Mount per String-Länge statt Pfadkomponenten; (f) auf nicht-Linux liefert `scrub_if_safe` immer `Refused(Unsupported)`; (g) `scrub_file_with_rate_limit` verifiziert **keine** Prüfsumme (liest nur) — Name/Doku irreführend; (h) `reader_alive`/`not_obsolete` als nackte `bool`-Parameter sind verwechslungsanfällig. | §5.11 |
| F-25 | `lib.rs:1` | `#![allow(clippy::disallowed_types, clippy::disallowed_methods)]` crate-weit ⇒ P28-Verbot (`Instant::now`, `HashMap`, `env::var`) ist für diesen Crate vollständig ausgehebelt; Ausnahmenliste (`governance/determinism-allow.toml`) existiert nicht. | §5.15 |
| F-26 | Tests | `cargo clippy --all-targets` ⇒ 14 Fehler (`expect_used`) in `inv_crash_matrix.rs` u. a. Gate rot, sobald es erzwungen wird. | §8 Phase 0 |
| F-27 | `Cargo.toml` | Features `std`, `serde`, `tracing`, `inspect` haben **keine** `cfg`-Verwendung (nur `crc` wird benutzt) ⇒ tote Schalter; README/AGENTS.md versprechen Funktionen und Verifikation (`--features inspect`), die nichts bewirken. | §5.15 |
| F-28 | `Cargo.toml` | Dev-Dependency `contextra-testkit` (nur in `fs_bench.rs`) zieht `ports`/`types` in `cargo test`; README-„Entnahme-Rezept: keine weiteren Crates“ stimmt nur für Produktivbau. | §5.15 |
| F-29 | README/Manifest | README: „Stabil / Produktionsreif (P1–P6 erfüllt)“; `capabilities.toml`: `maturity = 'beta'`; AGENTS.md verlangt, den Reifegrad zu belegen oder zu korrigieren. | §7 |
| F-31 | `lib.rs` | 400 Zeilen Logik in `lib.rs`; `pub struct PoisonedHandle` ungenutzt; `calculate_crc32`, `JOURNAL_MAGIC`, `RECORD_HEADER_SIZE` öffentlich ⇒ interne Formatdetails sind SemVer-Oberfläche; viele öffentliche Enums ohne `#[non_exhaustive]`. | §5.14 |
| F-32 | `error.rs` | `Corruption(String)`/`ScrubRefused(String)` untypisiert; kein `ErrorClass` (SPEC R-6: `Retryable \| Permanent \| Poisoned \| …`); `From<DurableFsError> for io::Error` verliert Typinformation; kein „Outcome“ (angewendet / nicht angewendet / unbekannt). | §5.3 |
| F-33 | `vfs.rs` | Temp-Name weicht von SPEC R-8 „Soll“ (`.{ziel}.{pid}.{zähler}.tmp`) ab; „`stem`“ ist der volle Dateiname; Nicht-UTF-8-Name ⇒ Fallback `"tmp"`. | §5.6.3 |
| F-35 | `journal.rs` | `flush()` nutzt `fsync` (`DataAndMetadata`) statt `fdatasync`; für reine Appends genügt `DataOnly` (Größenänderung wird von `fdatasync` mitgeschrieben). Optimierungspotenzial. | §5.17 |
| F-36 | `journal.rs` | `recover()` materialisiert das gesamte Journal im RAM; `open_with_policy` liest alles und verwirft es (doppelte E/A). Kein Streaming-Leser. | §5.8.8 |
| F-37 | `journal.rs` | Kein `Drop`-Flush und kein `close()`: bei `Manual`/`GroupCommit` gehen ungeflushte Records beim Drop **still** verloren. `PendingDeleteJournal::Drop` schreibt die Datei neu und kann dabei Health-Ereignisse auslösen (Seiteneffekt im Destruktor). | §5.8.6 |
| F-38 | `journal.rs` | `PendingDeleteJournal::record` ändert den Speicherzustand **vor** der Persistenz; schlägt `flush` fehl, weicht Speicher von Platte ab. Jeder `record` = Komplettumschreibung (3 Sync-Operationen), O(n²) für n Einträge. | §5.8.7 |
| F-39 | `lib.rs` | Windows: `share_access(7)` bei allen Handles unterläuft Sperr-/Exklusivitätsannahmen. | §5.9 |
| F-41 | CI | Kein Job für diesen Crate (siehe §3.3). | §8 Phase 0 |

### 4.4 P3

| ID | Befund |
|---|---|
| F-30 | Tippfehler/Drift in Doku („Dateieretzungen“), `API.md` ist generiert, ohne Prüfgate gegen Quelle. |
| F-40 | `seq.saturating_add(1)` bei `u64::MAX` erzeugt Duplikate (praktisch unerreichbar; trotzdem `Err(SeqExhausted)` statt Sättigung). |
| F-42 | Toter Code: `n == 0`-Zweig in `recover`, `dirty_snapshots`, `InjectedFault` (Enum nirgends verwendet), `PoisonedHandle`. |

### 4.5 Widersprüche zwischen Dokumenten und Code

| ID | Aussage A | Aussage B | Auflösung (Soll) |
|---|---|---|---|
| W-01 | README: „Stabil / Produktionsreif (P1–P6 erfüllt)“ | `capabilities.toml`: `maturity = 'beta'`; Befunde F-01…F-21 | Reife bleibt `beta`, README wird korrigiert; Hochstufung nur nach Kriterien §7 |
| W-02 | `HealthState::ReadOnly`: „Schreib- und Commit-Operationen abgewiesen“ | `append` prüft nur `Poisoned`; `Enospc` wird nie ausgelöst | §5.4 INV-HEALTH-WRITE-1 |
| W-03 | `DurableHandle`-Doku: vergiftet bei „fsync- oder Schreibfehler“ | Code: nur fsync | Beides vergiften (Schreibfehler nur, wenn Rollback unmöglich), §5.4 |
| W-04 | SPEC R-8: Temp-Name `.{ziel}.{pid}.{zähler}.tmp`; (4) Sweep beim Start; (3) Dir-Sync-Fehler ⇒ `Poisoned` | Code: `.{name}.tmp.{pid}.{n}`, kein Sweep, kein Poison | §5.6 (vollständig nach R-8) |
| W-05 | SPEC R-9: CRC-32 IEEE via `crc32fast`, „✔ von `durable-fs` genutzt“ | Feature `crc` optional; ohne Feature Pseudo-Hash | `crc32fast` wird Pflicht-Abhängigkeit, Fallback entfällt (§5.15) |
| W-06 | SPEC §3.1 / `capabilities.toml`: `durable-fs` darf von `ports`, `sys`, `types` abhängen | README: „0 interne Abhängigkeiten“, „vollständig autark“ | Obergrenze ≠ Pflicht. **Soll: 0 interne Produktiv-Abhängigkeiten** (Entnehmbarkeit, INV-AUTARK-1); `sys` nur optional hinter Feature (D-DFS-06) |
| W-07 | Code/Docs zitieren `§18.4`, `§23.4`, `§7.3.1`, `ADR-098`, `governance/*.toml` | In `docs/` und Wurzel nicht vorhanden | Verweise ersetzen durch *dieses* Dokument (§5.4, §5.10, §5.9) bzw. Owner liefert fehlende Quelle (O-01) |
| W-08 | `lib.rs`: Crate-weites `allow(disallowed_*)` | `clippy.toml`/SPEC P28: Zeit/Zufall/Env/HashMap verboten | Lokale, begründete `#[allow]` je Stelle (§5.15) |
| W-09 | `AGENTS.md`: „Journal-Kompaktierung ohne Verlust der Recovery-Garantie“ als Optimierungsfokus | Keine Kompaktierung vorhanden | §5.8.9 |
| W-10 | `AGENTS.md`: „Crash-Test über `fault_injector` für jede Schreib-/Rename-Änderung“ | Werkzeug kann Zwischenzustände nicht erzeugen (F-18) | §5.12 |
| W-11 | `fs_class` doc/`FsClass`: unterscheidet Network/Fuse | Implementierung liefert nur `LocalSupported`/`CloudSync` | §5.10 |
| W-12 | `StdVfs::append` doc: „flusht synchron“ | Datei-Neuanlage ohne Dir-Sync | §5.7 |

---

## 5. Soll-Spezifikation

### 5.1 Leitprinzipien und Persistenzmodell

**Prinzipien (in Prioritätsreihenfolge):** (1) Nie still Daten verlieren oder verfälschen. (2) Im Zweifel fail-closed und laut. (3) Jeder Fehler sagt, ob die Operation *nicht*, *vollständig* oder *unbekannt* angewendet wurde. (4) Keine verborgene Nebenläufigkeit (kein Thread, keine Globals außer dem Temp-Zähler). (5) Jede Zusage ist testbar (Test-ID in §6).

**Annahmen über das Speichersystem** (gelten für alle Algorithmen; jede Abweichung ist ein Fehler dieses Dokuments):

| ID | Annahme |
|---|---|
| A1 | `write` ohne `fsync` kann in beliebiger Reihenfolge und nur teilweise (mindestens auf Sektorebene, 512 B) persistieren; die Dateigröße kann vor den Daten persistieren (Zero-Fill-Tail). |
| A2 | `fsync(datei)` macht Inhalt und für das Lesen nötige Metadaten der Datei dauerhaft — **nicht** zwingend deren Verzeichniseintrag. |
| A3 | `create`/`rename`/`unlink` sind erst nach `fsync(verzeichnis)` dauerhaft. |
| A4 | `rename` auf demselben Dateisystem ist bezüglich Sichtbarkeit atomar (alt oder neu), aber nicht vor A3 dauerhaft. |
| A5 | Nach fehlgeschlagenem `fsync` ist der Zustand der Seiten **unbestimmt**. Ein Wiederholen darf nie als Erfolg gewertet werden; ein *neu geöffneter* Deskriptor sieht den Fehler eventuell nicht mehr („fsyncgate“). ⇒ **Kein Retry, kein Reopen-and-sync**, sondern Poison. |
| A6 | Es wird **keine** dateisystemspezifische Heuristik (z. B. ext4 „replace-via-rename“) vorausgesetzt. |
| A7 | Medien können einzelne Bits kippen; jede persistierte Struktur ist geprüfsummt. |
| A8 | Power-Loss (Page-Cache verloren) ist das Referenzmodell; Prozess-Crash (Page-Cache bleibt) ist eine Teilmenge und damit abgedeckt. |

### 5.2 Konsolidierte Invarianten

| ID | Aussage | Prüfung (§6) |
|---|---|---|
| INV-FSYNC-1 *(SPEC)* | Jeder Fehler aus `fsync(datei)` oder `fsync(verzeichnis)` oder jede nach `rename` mehrdeutige Lage vergiftet die `DurabilityDomain`; danach läuft **keine** mutierende Operation mehr. Lesen bleibt erlaubt. | T-FSYNC-* |
| INV-VFS-ATOMIC-1 *(SPEC)* | Nach beliebigem Crash enthält das Ziel vollständig den alten **oder** den neuen Inhalt. Schrittreihenfolge ist fest (§5.6.2). | T-CRASH-*, Mutation |
| INV-POISON-1 | `Poisoned` ist absorbierend (kein Ausgang ohne Neustart/Neuöffnen). | Loom + Tabellentest |
| INV-HEALTH-WRITE-1 | Mutierende Operation läuft nur bei `allows_writes()`; sonst Fehler ohne Seiteneffekt. | T-HEALTH-* |
| INV-OUTCOME-1 | Jeder Fehler trägt `Outcome ∈ {NotApplied, Applied, Unknown}`. | Typ-/Tabellentest |
| INV-JOURNAL-PREFIX-1 | Recovery liefert exakt den Zustand des letzten Commit-Punkts; enthält alle Records mit `seq ≤ durable_seq`. | T-JRN-CRASH |
| INV-JOURNAL-INTEGRITY-1 | Jeder Einzelbit-Flip im committeten Bereich (Header, Frames) wird als `Corruption` erkannt, nie still toleriert. | T-JRN-BITFLIP (exhaustiv) |
| INV-JOURNAL-TAIL-1 | Nur ein Torn Tail *nach* dem letzten Commit wird automatisch entfernt; Mid-Log-Korruption **nie**. | T-JRN-TAIL |
| INV-LOCK-1 | Höchstens ein exklusiver Besitzer je Verzeichnis/Journal; Sperrdateien werden **nie** gelöscht. | T-LOCK-* (Multi-Prozess) |
| INV-NOPANIC-1 | Kein Panic für beliebige Bytes/Pfade/Dateiinhalte. | Fuzz |
| INV-PERM-1 | Ersetzen erhält Zugriffsrechte; neue Dateien sind nie offener als konfiguriert (Default `0o600`, Unix). | T-PERM |
| INV-DET-1 *(P28)* | Zeit nur über `MonotonicClock`; keine Zufallsquelle; Temp-Namen deterministisch. | clippy + Test |
| INV-AUTARK-1 | `--no-default-features` baut ohne Workspace-Crates. | CI-Build |

### 5.3 Fehlermodell

```rust
#[non_exhaustive]
pub enum DurableFsError {
    Io { op: Op, path: Option<PathBuf>, source: io::Error, outcome: Outcome },
    NotFound { path: PathBuf },
    NoSpace { op: Op, path: Option<PathBuf>, outcome: Outcome }, // StorageFull ⇒ Health ReadOnly
    ReadOnly,                                   // Health = ReadOnly (nicht Poison)
    Poisoned { cause: PoisonCause },            // INV-FSYNC-1
    AlreadyLocked { path: PathBuf },
    InvalidArgument { what: &'static str },
    Corruption(CorruptionKind),                 // typisiert, §5.8.4
    ScrubRefused(ScrubRefusal),
    ScrubPartial { bytes_overwritten: u64 },
    UnsupportedFilesystem { class: FsClass },
    SeqExhausted,
}
#[non_exhaustive] pub enum Outcome   { NotApplied, Applied, Unknown }
#[non_exhaustive] pub enum ErrorClass { Retryable, Permanent, Poisoned }
impl DurableFsError { pub fn class(&self) -> ErrorClass; pub fn outcome(&self) -> Outcome; pub fn kind(&self) -> io::ErrorKind; }
```

Regeln:
1. **Ein** Übersetzungspunkt `map_io(op, path, err)` für *alle* Funktionen: `NotFound` ⇒ `NotFound{path}`, `StorageFull` ⇒ `NoSpace`, sonst `Io`. (Behebt F-10.)
2. `class()`: `NoSpace`, `ReadOnly`, `AlreadyLocked` ⇒ `Retryable`; `Poisoned` ⇒ `Poisoned`; alles andere ⇒ `Permanent` (`Corruption` zusätzlich über `is_corruption()` erkennbar). Die Abbildung auf `ContextraError` (SPEC R-6) erfolgt an der Crate-Grenze des Konsumenten, nicht hier.
3. `From<DurableFsError> for io::Error` bleibt (Kompatibilität), wird aber als *verlustbehaftet* dokumentiert; die Quelle bleibt über `source()` erreichbar.
4. Fehlertexte sind stabil (werden von Tests geprüft) und enthalten Operation und Pfad.

### 5.4 Health- und Poison-Modell

**Scope.** Neu: `DurabilityDomain` (`Arc`-fähig) bündelt `AtomicHealthState`, `FaultInjector` und `MonotonicClock`. Eine Domain gehört zu **einer** Persistenzwurzel (z. B. einem DB-Verzeichnis). Poison einer Domain beeinflusst andere nicht. Dateisystem-Funktionen (`atomic_replace`, `rename`, `remove`, Journal, Handle, Scrub) sind Methoden der Domain bzw. nehmen `&DurabilityDomain`. Die heutigen freien Funktionen bleiben als dünne Wrapper mit **frischer, flüchtiger Domain** erhalten und dokumentieren „keine Poison-Erinnerung“.

**Zustandsautomat** (vollständig, 4 Zustände × 5 Ereignisse; `Poisoned` absorbierend):

| Zustand \ Ereignis | `FsyncFailure` | `WriteUnrecoverable` *(neu)* | `Enospc` | `ReadChecksumWarning` | `Recovered` |
|---|---|---|---|---|---|
| Healthy | Poisoned | Poisoned | ReadOnly | Degraded | Healthy |
| Degraded | Poisoned | Poisoned | ReadOnly | Degraded | Healthy |
| ReadOnly | Poisoned | Poisoned | ReadOnly | ReadOnly | Healthy |
| Poisoned | Poisoned | Poisoned | Poisoned | Poisoned | Poisoned |

- `FsyncFailure` deckt auch fehlgeschlagene **Verzeichnis**-Syncs und mehrdeutige Zustände nach `rename` ab (SPEC R-8(3)).
- `WriteUnrecoverable`: Schreibfehler **und** Rollback gescheitert (z. B. Journal-Torso nicht abschneidbar).
- `Recovered` darf nur nach Nachweis ausgelöst werden: aus `ReadOnly` nach erfolgreicher Probe (`domain.probe_writable(dir)`: Temp anlegen, 4 KiB schreiben, `fsync`, löschen, Dir-Sync); aus `Degraded` nach vollständiger Re-Verifikation durch den Besitzer. Es gibt **keinen** Pfad `Poisoned → …`.
- Erste Ursache bleibt abrufbar: `PoisonCause { op, path, kind }` in einem `OnceLock` neben dem 1-Byte-Atomic.

**Durchsetzung (INV-HEALTH-WRITE-1).** Jede mutierende Operation beginnt mit `domain.guard_write()?`: `Poisoned` ⇒ `Err(Poisoned{cause})`, `ReadOnly` ⇒ `Err(ReadOnly)`. Lesen ist in allen Zuständen erlaubt. Prüfpunkte: `atomic_replace`, `rename`, `remove`, `append`, `flush`, `compact`, `PendingDelete::{record,process}`, `scrub_*`, `DurableHandle::{write,flush}`.

**ENOSPC-Verdrahtung.** Jede Schreib-/Allokationsstelle meldet `StorageFull` als `Enospc` (⇒ `ReadOnly`, `Outcome::NotApplied` nach erfolgreichem Rollback). Erst damit ist `ReadOnly` erreichbar (F-07).

**`DurableHandle`.** Hält die Domain; Fehler bei `fsync` ⇒ Domain-Ereignis **und** Handle-lokales Flag. `get_mut()`/`get_ref()` entfallen (Umgehung, F-20); stattdessen `Write`, `Seek`, `set_len`, `metadata`, `sync(kind)` am Handle selbst. Der Marker `PoisonedHandle` entfällt.

**Nebenläufigkeit.** CAS-Schleife bleibt (korrekt, `AcqRel`/`Acquire`). Zusätzlich: reine `transition()` als totale Funktion mit Tabellentest (20 Zellen) und Loom-Modell mit ≥ 3 Threads: „`Poisoned` genau dann, wenn mindestens ein `FsyncFailure`/`WriteUnrecoverable` gebucht wurde“; „`Poisoned` wird nie verlassen“.

### 5.5 Plattformschicht

**5.5.1 Flush.** `FlushKind::DataOnly` ⇒ `sync_data`, `DataAndMetadata` ⇒ `sync_all`. Auf Apple-Plattformen ist das Verhalten von `std` (insbesondere `F_FULLFSYNC`) **in der CI zu verifizieren, nicht anzunehmen** (O-05).

**5.5.2 Pfadnormalisierung (behebt F-08).** Ein einziger Helfer `split_target(path) -> Result<(parent, file_name)>`:
- leerer Pfad ⇒ `InvalidArgument`;
- `file_name() == None` (endet auf `..`, ist Wurzel) ⇒ `InvalidArgument`;
- `parent() == Some("")` ⇒ `Path::new(".")`.
Alle Funktionen nutzen ausschließlich diesen Helfer. Test: jeder öffentliche Pfad-Eingang × {absolut, relativ-bare, relativ-mit-Verzeichnis}.

**5.5.3 Verzeichnis-Sync.** Unix: Verzeichnis read-only öffnen, `sync_all`. Windows: No-op, gemeldet als `DirSyncUnavailable` (SPEC E-16, Tier 2). `platform::capabilities() -> PlatformCaps { dir_sync, file_lock, fullfsync }` macht Zusagen maschinenlesbar, damit Konsumenten den `Guarantee`-Abschlag (SPEC R-8(5)) ableiten können. Optionales Experiment (D-DFS-07): Verzeichnis-Handle mit `FILE_FLAG_BACKUP_SEMANTICS` + `sync_all` (`FlushFileBuffers`) — nur übernehmen, wenn ein Windows-CI-Test einen Nutzen belegt.

### 5.6 Atomares Ersetzen (SPEC R-8)

**5.6.1 Vorbedingungen.** `guard_write`; `split_target`; Ziel darf kein Verzeichnis sein.

**5.6.2 Protokoll** (Reihenfolge ist normativ; Änderung ⇒ INV-VFS-ATOMIC-1-Test + Owner-Review):

| # | Schritt | Fehler ⇒ Zustand | Aufräumen | Health-Ereignis | Rückgabe |
|---|---|---|---|---|---|
| 1 | `open(tmp, create_new, mode)` | `AlreadyExists` ⇒ nächster Zähler (≤ 64×); sonst nichts angelegt | – | `StorageFull` ⇒ `Enospc` | `Err`, `NotApplied` |
| 2 | `write_all(bytes)` | Ziel unverändert | tmp löschen (best effort) | `StorageFull` ⇒ `Enospc` | `Err`, `NotApplied` |
| 3 | Rechte setzen (§5.6.4) | Ziel unverändert | tmp löschen | – | `Err`, `NotApplied` |
| 4 | `sync_all(tmp)` | Inhalt von tmp unbestimmt (A5) | tmp löschen | **`FsyncFailure`** | `Err(Poisoned)`, `NotApplied` |
| 5 | `close(tmp)` | – | – | – | – |
| 6 | `rename(tmp, ziel)` | atomar: Ziel alt (POSIX) | tmp löschen | – | `Err`, `NotApplied` |
| 7 | `sync_all(parent)` | Ziel **neu sichtbar**, Dauerhaftigkeit unbekannt | **nicht** löschen | **`FsyncFailure`** | `Err(Poisoned)`, **`Unknown`** |
| 8 | Erfolg | – | – | – | `Ok` |

Der Guard (`TmpFileGuard`) darf nur **vor** Schritt 6 löschen; nach Schritt 6 existiert `tmp` nicht mehr, ein Löschversuch wäre ein No-op, aber irreführend — der Code trennt die Phasen explizit statt `mem::forget`.

**5.6.3 Temp-Name, Retry, Sweep.**
- Name: `.{zieldatei}.{pid}.{zähler}.tmp` (SPEC E-09), zusammengesetzt als `OsString` (kein `"tmp"`-Fallback für Nicht-UTF-8). Zähler: prozessweiter `AtomicU64` (`Relaxed`). Kein Thread-ID, kein Zufall (INV-DET-1).
- Namenslänge: Überschreitet `len(name)+Overhead` das `NAME_MAX` des Dateisystems (255 Byte), wird der Zielanteil **deterministisch** gekürzt (erste 200 Byte + `~` + CRC32 des Vollnamens, hex).
- **Kollision (F-09):** `AlreadyExists` ⇒ Zähler erhöhen und erneut versuchen (max. 64), dann `Io(AlreadyExists)`.
- **Sweep (SPEC R-8(4)):** `sweep_orphan_temps(dir, &DirLockGuard)` erfordert einen **exklusiven** `DirLock` als Beweis, dass kein anderer Schreiber existiert (PID-Lebendigkeit wird bewusst *nicht* geprüft). Löscht nur reguläre Dateien, die dem neuen **oder** dem Legacy-Muster (`.{name}.tmp.{pid}.{n}`) entsprechen; folgt keinen Symlinks; ein Dir-Sync am Ende; Rückgabe = Anzahl.

**5.6.4 Zugriffsrechte (INV-PERM-1, behebt F-34).** Existiert das Ziel: dessen Berechtigungen auf `tmp` übertragen (vor Schritt 4, damit sie mitpersistiert werden); Besitzer/Gruppe werden **nicht** übernommen (dokumentiert). Existiert es nicht: Unix `0o600` (über `OpenOptionsExt::mode`), konfigurierbar per `AtomicWriteOptions { mode }`; Windows: ererbte ACL. *Verhaltensänderung gegenüber heute (umask-Default) ⇒ D-DFS-09.*

**5.6.5 Symlink als Ziel.** `rename` ersetzt den Link, nicht dessen Ziel. Option `symlink: Reject | ReplaceLink`, Default `Reject` (⇒ D-DFS-10). Verhalten wird getestet und dokumentiert.

### 5.7 Rename, Remove, `Vfs`

- **`rename_durable(from, to)`:** `guard_write`; `rename`; danach `sync(parent(to))` **und**, wenn `parent(from) != parent(to)` (nach Normalisierung; im Zweifel beide), `sync(parent(from))` (behebt F-17). Beide Fehler ⇒ `FsyncFailure`/`Outcome::Unknown`. `EXDEV` ⇒ `Io{kind: CrossesDevices}`, `NotApplied`.
- **`durable_remove(path)`:** `unlink`, dann `sync(parent)`. `NotFound` ⇒ `DurableFsError::NotFound`. Zusätzlich `remove_if_exists(path) -> Result<bool>` für idempotente Aufräumpfade.
- **`create_dir_all_durable(path)`:** nach dem Anlegen jeder *neu* entstandenen Ebene deren Elternverzeichnis synchronisieren.
- **`Vfs` (Kompatibilitätsfassade):** `list()` ⇒ als verlustbehaftet dokumentiert und ersetzt durch `read_dir() -> Vec<OsString>` (F-23); `exists()` ⇒ ergänzt um `try_exists() -> Result<bool>`; `append()` ⇒ deprecated zugunsten des Journals (synct sonst Verzeichnis bei Neuanlage, `DataOnly`); `sync_file(path)` ⇒ dokumentiert als **A5-unsicher** (neuer Deskriptor) und nur für Dateien ohne eigenes Handle zulässig. Die testbare Naht ist das neue Trait `DurableFs` (§5.12); `Vfs` wird für jedes `DurableFs` implementiert.

### 5.8 Journal v2

Kein Konsument im Workspace ⇒ **sauberer Formatbruch**. Ein v1-Leser (`import_v1`) bleibt für Migration erhalten (Lesen + Neuschreiben via Kompaktierung).

**5.8.1 Dateilayout.**

```
Datei  = FileHeader(24 B) · Frame*
FileHeader: magic[8]="CTXJRNL2" · version u16=2 · flags u16 · first_seq u64 · header_crc32 u32   (CRC über die ersten 20 B)
Frame:      rec_magic u32=0x4A585443 ("CTXJ" LE) · kind u8 · flags u8 · reserved u16=0 · seq u64 · len u32 · crc32 u32 · payload[len]
            (Frame-Header = 24 B; crc32 über Header-Bytes 0..20 ‖ payload)
kind:  0 = Data, 1 = Marker (len = 0)
flags: bit0 = COMMIT  (dieser Frame und alle früheren sind durch den unmittelbar folgenden Sync gedeckt)
alle Ganzzahlen little-endian
```

**5.8.2 Prüfsumme und Grenzen.** CRC-32 IEEE (`crc32fast`, Pflicht, SPEC R-9) über **Header ‖ Payload** (behebt F-03). `max_record_len` (Default 16 MiB, konfigurierbar ≤ 1 GiB) und `len ≤ verbleibende Dateibytes` werden **vor** jeder Allokation geprüft (behebt F-14). Ein Header-Bit-Flip kann nie zu einer unbeschränkten Allokation führen. *Anmerkung:* 32 Bit reichen für Torn-Write-/Bit-Rot-Erkennung auf Frame-Ebene; für Vollintegrität großer Dateien bleibt `blake3` Sache des Konsumenten (R-9).

**5.8.3 Append-Algorithmus** (`&mut self`, Einzelschreiber):
1. `guard_write`; `len ≤ max_record_len`; `next_seq` ohne Überlauf (`SeqExhausted`, F-40).
2. Frame **in einem Puffer** zusammensetzen (wiederverwendeter `Vec<u8>`); COMMIT-Bit setzen, wenn die Policy danach synct (`Always`: jeder Frame; `GroupCommit`: der Schwellen-Frame).
3. **Ein** `write_all` auf ein mit `O_APPEND` (`OpenOptions::append`) geöffnetes Handle; `pre_len` merken.
4. Fehler ⇒ **Rollback** `set_len(pre_len)`: gelingt er ⇒ `Err(NotApplied)` (bei `StorageFull` zusätzlich `Enospc`); gelingt er nicht ⇒ `WriteUnrecoverable` ⇒ `Poisoned` (behebt F-05).
5. Erfolg ⇒ `len += n`, `next_seq += 1`.
6. Falls COMMIT: `fdatasync` (`DataOnly`; F-35). Fehler ⇒ `FsyncFailure`, `Err(Poisoned)`, `Outcome::Unknown`. Erfolg ⇒ `durable_seq = seq`.
7. Rückgabe `Appended { seq, durable: bool }`.

**Neuanlage (behebt F-16):** Das Journal-Image (nur `FileHeader`) wird über §5.6 (`atomic_replace`) erzeugt ⇒ Datei und Verzeichniseintrag sind dauerhaft, bevor `open` zurückkehrt. Eine 0-Byte-Altdatei wird wie „neu“ behandelt; `0 < len < 24` ⇒ `Corruption::BadHeader`.

**5.8.4 Recovery (Kern der Korrektheit).**

```
lies FileHeader → prüfe magic/version/header_crc          (sonst Corruption::BadHeader)
erwartet = first_seq ; off = 24 ; letzter_commit_ende = 24
loop:
  frame = parse(off)     # Länge, rec_magic, len ≤ max_record_len ∧ ≤ Rest, CRC
  Ok(f):
      Data  ⇒ f.seq == erwartet   (sonst Corruption::SeqGap{erwartet, gefunden}); erwartet += 1
      Marker⇒ f.seq == erwartet-1
      off += größe(f) ; wenn f.COMMIT: letzter_commit_ende = off
  Err(e) ∧ Rest == 0:  Ende (sauber)
  Err(e):
      evidenz = scan_forward(off+1 ..)            # sucht rec_magic mit gültigem CRC UND COMMIT-Flag
      evidenz  ⇒ Corruption::MidLog{offset: off, cause: e}      # NIE abschneiden
      ¬evidenz ⇒ Tail::Torn{offset: off}                       # erwartetes Crash-Ende
      break
Ergebnis = alle Frames bis letzter_commit_ende   (gültige, aber unbestätigte Frames dahinter gelten als nicht durabel)
```

- **Policy `OpenRecovery`:** `TruncateTornTail` (**Default von `open`**): Torn Tail/unbestätigter Suffix ⇒ `set_len(letzter_commit_ende)` + `sync_all`; **MidLog ⇒ immer `Err(Corruption::MidLog)`**. `FailClosed`: auch Torn Tail ⇒ `Err(Corruption::TornTail)` (Diagnose). `Salvage`: liefert den gültigen Präfix + `RecoveryReport.skipped_ranges`, **ändert die Datei nicht** und markiert die Domain `Degraded`.
- **Zero-Fill-Tail** (A1) ⇒ `rec_magic`-Fehler, `scan_forward` findet nichts ⇒ Torn Tail ✔.
- **Konservativität:** Ein in Payload eingebettetes, gültig geprüfsummtes Fake-Frame kann `scan_forward` täuschen — Folge ist ausschließlich *fail-closed* (zusätzlicher `MidLog`-Fehler), nie Datenverlust.
- **Heilen der Health:** Erfolgreiches `TruncateTornTail` ist ein erwartetes Ereignis und löst **kein** `ReadChecksumWarning` aus (behebt F-04). `MidLog`/`BadHeader`/`SeqGap` ⇒ `ReadChecksumWarning`.
- Recovery ist **idempotent** und deterministisch (gleiche Bytes ⇒ gleiches Ergebnis; Fuzz-Eigenschaft).

**5.8.5 Exklusivität (behebt F-06).** Beim `open` wird eine **Sidecar-Sperrdatei** `.{name}.lock` mit `File::try_lock()` exklusiv erworben (std ≥ 1.89 = MSRV) und für die Lebensdauer des Journals gehalten; Fehlschlag ⇒ `AlreadyLocked`. Sidecar statt Sperre auf der Datendatei, damit die Sperre eine Kompaktierung (Dateitausch per `rename`) überlebt. Die Sperrdatei wird nie gelöscht (INV-LOCK-1). Advisory-Lock: schützt nicht gegen nicht-kooperierende Prozesse (dokumentiert).

**5.8.6 Sync-Policies und Dauerhaftigkeit.**
- `Always`: jeder Frame trägt COMMIT, `fdatasync` pro Append.
- `GroupCommit { max_bytes, max_delay }`: Flush, sobald `unflushed ≥ max_bytes` **oder** `jetzt − erster_ungeflushter ≥ max_delay`. Die Zeitprüfung läuft bei jedem `append` und in `poll()`; **kein Hintergrund-Thread** (bestehende Invariante). Zeit kommt aus `MonotonicClock` (INV-DET-1).
- `Manual`: Flush nur über `flush()`; fehlt am letzten Frame das COMMIT-Bit, schreibt `flush()` einen Marker-Frame.
- `durable_seq() -> Option<u64>`: einzige verbindliche Aussage, bis wohin Records dauerhaft sind. `append` liefert `durable: false` bei nicht synchronisierten Policies.
- `close(self) -> Result<()>` = `flush` + Sperre lösen. `Drop` führt **keine** E/A aus, loggt (Feature `tracing`) aber ungeflushte Bytes (behebt F-37).

**5.8.7 `PendingDeleteJournal` v2 (behebt F-10, F-11, F-38).** Auf dem Journal aufgebaut, nicht als Textdatei:
- Frames: `Add { id = seq, pfad_bytes }` und `Done { add_seq }`. Pfad verlustfrei: Unix `OsStrExt::as_bytes`, Windows UTF-16-LE über `encode_wide`/`from_wide` (Kennzeichen im `FileHeader.flags`; Format ist **nicht** plattformübergreifend portabel, dokumentiert). Keine Zeilentrennung, keine Lossy-Konvertierung.
- `record(path) -> EntryId`: ein `Add`-Frame + 1 Sync (statt Komplettumschreibung mit 3 Syncs). Speicherzustand wird **nach** erfolgreicher Persistenz übernommen.
- `process(remove_fn) -> ProcessReport { removed, already_gone, remaining }`: `Ok`, `NotFound` **und** `Io{kind: NotFound}` zählen als erledigt (idempotent). Pro Erfolg ein `Done`-Frame; ein Sync je Batch. Crash zwischen Entfernen und `Done` ⇒ Wiederholung ⇒ `NotFound` ⇒ erledigt ✔. Erster echter Fehler stoppt, Rest bleibt.
- Kompaktierung beim `open` und nach `process`, wenn `done × 2 > gesamt` (§5.8.9).
- Kein `Drop`-I/O.

**5.8.8 Streaming-Leser (behebt F-36).** `JournalReader` ist ein `Iterator<Item = Result<JournalRecord>>` über den committeten Bereich mit begrenztem Puffer (O(max_record_len)). `open` führt Recovery als Streaming-Scan aus und hält nur Zähler (`next_seq`, `len`, `durable_seq`), keine Record-Liste.

**5.8.9 Kompaktierung (SPEC/AGENTS: „ohne Verlust der Recovery-Garantie“).** `compact(keep_from_seq)`: committete Records `≥ keep_from_seq` streamend in ein neues Image schreiben (`FileHeader.first_seq = keep_from_seq`, **Sequenznummern unverändert**, letzter Frame mit COMMIT) → über §5.6 `rename` ersetzen → Handle neu öffnen (Sidecar-Sperre bleibt gehalten). Crash an jeder Stelle ⇒ altes **oder** neues vollständiges Journal (INV-VFS-ATOMIC-1). Danach ist `durable_seq` unverändert.

### 5.9 `DirLock` (Verzeichnissperre)

```rust
#[non_exhaustive] pub enum LockMode { Normal /* exklusiv */, Shared /* neu */, MemoryOnly }
```
`acquire(dir, mode)`:
1. `fs_info(dir)` (§5.10): `Normal`/`Shared` nur bei `LocalSupported` (oder `Volatile` per Opt-in); sonst `UnsupportedFilesystem{class}`.
2. `dir/.dirlock` öffnen (`read+write+create`). Windows: **Standard-Sharing**, nicht `share_access(7)` (behebt F-39).
3. `Normal`: `file.try_lock()`; `Shared`: `try_lock_shared()`. `WouldBlock` ⇒ `AlreadyLocked{path}`; sonstige Fehler ⇒ `Io`.
4. Best-effort Diagnose (PID in die Datei, kein `fsync`).
5. `Drop`: `unlock()` (best effort) und Schließen. **Die Datei bleibt bestehen** (INV-LOCK-1).

Eigenschaften und Grenzen:
- Der Kernel gibt die Sperre beim Prozess-Ende (auch `kill -9`) frei — das ist der Vorteil gegenüber PID-Dateien.
- `flock`-Sperren gehören zur *offenen Dateibeschreibung*: ein zweites `acquire` im **selben Prozess** kollidiert korrekt.
- Advisory: schützt nur kooperierende Prozesse. `fork` vererbt die Beschreibung (dokumentieren).
- Windows: `LockFileEx` sperrt die ganze Datei auch gegen fremde Lese-/Schreibzugriffe auf **diese** Datei ⇒ `.dirlock` dient ausschließlich als Sperrdatei; Datendateien werden nie über diesen Mechanismus gesperrt.
- `MemoryOnly`: keine Datei, **keine** Exklusivität; liefert einen Guard, dessen `mode()` das ausweist.
- `.dirlock` und Sidecar-Sperren (`.{name}.lock`) sind vom Sweep (§5.6.3) ausgenommen.

### 5.10 Dateisystemklassifikation

```rust
#[non_exhaustive] pub enum FsClass { LocalSupported, Volatile, Network, Fuse, CloudSync, PseudoFs, Unknown }
pub struct FsInfo { pub class: FsClass, pub fs_type: Option<String>, pub mount_point: Option<PathBuf>,
                    pub copy_on_write: Tri /* Yes|No|Unknown */, pub caveats: Vec<Caveat> }
pub fn fs_info(path: &Path) -> Result<FsInfo>;   // fs_class(path) == fs_info(path)?.class
```

**Linux.** Reiner, plattformunabhängig testbarer Parser `parse_mountinfo(&str) -> Vec<MountEntry>` (Feld 5 = Mount-Punkt mit Oktal-Escapes `\040 \011 \012 \134` dekodiert; nach dem Trenner `-`: Typ, Quelle). Pfad zuerst kanonisieren (bei nicht existierendem Pfad: nächster existierender Vorfahre); **längster Mount-Punkt nach Pfadkomponenten** (`Path::starts_with`), nicht nach String-Länge. Typabbildung:

| `fs_type` | Klasse | Anmerkung |
|---|---|---|
| ext2/3/4, xfs, f2fs, jfs, reiserfs | `LocalSupported` | `copy_on_write = No` |
| btrfs, zfs, bcachefs | `LocalSupported` | `copy_on_write = Yes` |
| tmpfs, ramfs | `Volatile` | nicht reboot-fest; Tests/Container |
| overlay, aufs | `LocalSupported` + `Caveat::Overlay` | Durability = die des Upper-Dateisystems (D-DFS-08) |
| nfs, nfs4, cifs, smb3, smbfs, afs, ceph, glusterfs, lustre, 9p | `Network` | abgewiesen |
| fuse, fuse.*, fuseblk | `Fuse` | abgewiesen (konservativ) |
| proc, sysfs, devtmpfs, devpts, cgroup, cgroup2, debugfs, securityfs | `PseudoFs` | abgewiesen |
| vfat, exfat, msdos, alles andere | `Unknown` | abgewiesen, außer `FsPolicy.allow_unknown` |

**CloudSync** ausschließlich als *Pfadkomponenten*-Vergleich (case-insensitiv, exakt oder Präfix vor `" - "`): `Dropbox`, `OneDrive`, `iCloud Drive`, `Mobile Documents`, `Google Drive`, `GoogleDrive`, `Box Sync`, `ownCloud`, `Nextcloud`. **Nie** Teilstring innerhalb einer Komponente (F-22: `dropbox-archive-legit-name`). Explizite Konfiguration übersteuert: `FsPolicy { overrides: Vec<(PathBuf, FsClass)>, allow_unknown: bool }`.

**Nicht-Linux.** Ohne `contextra-sys` ist keine verlässliche Erkennung ohne `unsafe` möglich. Default: `LocalSupported` mit `Caveat::Unverified` (entspricht dem heutigen Verhalten, aber **explizit**); Feature `sys-fsinfo` (nutzt `contextra-sys`, D-DFS-06) liefert echte Erkennung. `/proc/self/mountinfo` nicht lesbar ⇒ `Unknown` (nicht still `LocalSupported`).

### 5.11 Scrubbing (eine Pipeline)

Ziel: *best-effort-Überschreiben vor dem Entfernen* — ausdrücklich **keine** forensische Löschgarantie (SPEC K-61). Eine Pipeline ersetzt `scrub_and_remove*` und `scrub_if_safe*`:

```rust
pub struct ScrubRequest { pub policy: ScrubPolicy, pub no_active_reader: bool, pub marked_obsolete: bool, pub rate_limit_bytes_per_sec: Option<u64> }
pub fn scrub_remove(domain: &DurabilityDomain, path: &Path, req: &ScrubRequest) -> Result<ScrubOutcome>;
```
(Die nackten `bool`-Argumente `reader_alive`/`not_obsolete` mit gegenläufiger Semantik entfallen, F-24h.)

Schritte (jeder Schritt vor dem ersten Überschreiben ist **seiteneffektfrei**):
1. `guard_write`. `Disabled` ⇒ nur `durable_remove` ⇒ `RemovedUnscrubbed`.
2. Vorbedingungen ⇒ `Refused(ReaderAlive | NotObsolete)`.
3. Öffnen **ohne TOCTOU**: `symlink_metadata`, Datei öffnen, `(dev, ino)` des Deskriptors mit dem `lstat` vergleichen; Symlink/Nicht-Regulär ⇒ `InvalidArgument`.
4. `nlink > 1` ⇒ `Refused(MultipleHardlinks)` (Unix; Windows ⇒ `Refused(Unsupported)`).
5. `fs_info`: `copy_on_write != No` ⇒ `Refused(CopyOnWriteFilesystem)` / `Unknown` ⇒ `Refused(Unsupported)`; Klasse `Network|Fuse|CloudSync|PseudoFs` ⇒ `Refused(Unsupported)`.
6. In-place-Überschreiben mit Nullen (64 KiB-Chunks) über die **aktuelle** Länge (nach dem Öffnen neu ermittelt; Wachstum bis EOF mitnehmen); Ratenbegrenzung über `MonotonicClock`.
7. `sync_all` ⇒ Fehler ⇒ `FsyncFailure` (Poison).
8. Readback-Prüfung auf Null. `ScrubReceipt.verified = ReadbackLevel::PageCache` — **ehrlich dokumentiert:** beweist nichts über das Medium.
9. `durable_remove` (inkl. Dir-Sync).

Fehler ab Schritt 6 ⇒ `ScrubPartial{bytes_overwritten}`, Datei bleibt bestehen, **nie** `Scrubbed` (behebt F-24d). Aufrufer (PendingDelete) wiederholt.
`scrub_file_with_rate_limit` ⇒ umbenannt in `read_verify_with_rate_limit(path, rate, on_progress, verify: impl FnMut(&[u8]) -> Result<()>)` (verifiziert tatsächlich), alter Name `#[deprecated]` (F-24g).
Dokumentierte Grenzen: SSD-Wear-Leveling/FTL, Journaling-Dateisysteme mit Datenjournal, Snapshots, Backups, Swap, Hardlink-/Reflink-Kopien.

### 5.12 Test- und Fault-Injection-Architektur (löst F-18, W-10)

**Problem:** Die Algorithmen rufen `std::fs` direkt; Fehler lassen sich nur vor/nach ganzen Funktionen einspielen, Zwischenzustände (z. B. „`rename` ausgeführt, Dir-Sync nicht“) sind nicht herstellbar.

**Lösung: eine Naht, ein Modell.**
1. **Trait `DurableFs`** (mit `type File: DurableFile`): `open(path, OpenSpec)`, `rename`, `remove_file`, `sync_dir`, `metadata`, `read_dir`, `create_dir`; `DurableFile`: `Read+Write+Seek`, `sync(kind)`, `set_len`, `len`, `try_lock(kind)`. Alle Kernalgorithmen (§5.6–5.8, 5.11) sind generisch über `DurableFs`; `StdFs` ist eine Null-Kosten-Monomorphisierung. Das bestehende `Vfs` wird Fassade darüber.
2. **`FaultFs<F: DurableFs>`** (Dekorator, Feature `test-utils`): setzt die `FaultInjector`-Hooks (`on_open/on_write/on_set_len/on_fsync/on_rename/on_remove/on_dir_fsync/on_lock`) **an jedem** Syscall um — auch für Journal, Handle, Scrub. Fehlerarten: `Err(kind)`, *partieller* Write (n Bytes), *Fehler nach Wirkung* („Schritt ausgeführt, trotzdem `Err`“).
3. **`SimFs`** (Feature `test-utils`): in-memory Modell des Persistenzmodells §5.1:
   - je Inode `volatile` und `durable` Inhalt, geführt in 512-B-Sektoren; je Verzeichnis `volatile` und `durable` Einträge.
   - `write/set_len` ⇒ nur `volatile`; `sync(file)` ⇒ `durable := volatile` für diese Inode (außer injizierter Fehler); `sync_dir(d)` ⇒ Einträge von `d`; `rename` ⇒ nur `volatile` (bei Quell≠Ziel-Verzeichnis unabhängig je Verzeichnis ⇒ „beide Namen“ möglich); `unlink` analog.
   - `crash_states(limit)`: erzeugt **alle** zulässigen Nach-Crash-Images (je ungesyncte Sektor/Verzeichnisoperation unabhängig persistiert oder nicht; Größe alt/neu/zero-gefüllt) bzw. bei Überschreiten von `limit` deterministisch gesampelt (Seed, INV-DET-1).
   - `run_crash_points(scenario)`: führt ein Szenario aus, bricht **nach jedem Syscall** ab, exploriert alle Crash-Images, führt Recovery aus und prüft die Invarianten.
4. **Eigenschaftskatalog** (Auszug, vollständig in §6): `INV-VFS-ATOMIC-1` (Ziel ∈ {alt, neu}), `INV-JOURNAL-PREFIX-1`, `INV-JOURNAL-TAIL-1`, „kein verwaister Temp außer Muster“, „Rename-Quelle/Ziel nie beide verloren“.
5. **Reihenfolge-Empfindlichkeit** ist Pflicht: Ein Mutationstest (Schritt 4 und 6 vertauschen; Dir-Sync weglassen) **muss** rot werden (Abnahmekriterium von Phase 2).

### 5.13 Nebenläufigkeitsvertrag

| Typ | `Send` | `Sync` | Regel |
|---|:-:|:-:|---|
| `DurabilityDomain` | ✔ | ✔ | geteilt per `Arc`; lock-frei (Atomic + `OnceLock`) |
| `AtomicHealthState` | ✔ | ✔ | CAS-Schleife; `Poisoned` absorbierend |
| `AppendOnlyJournal` | ✔ | ✘ | genau ein Schreiber (`&mut self`); Teilen nur über `Mutex<…>`; prozessübergreifend über Sidecar-Sperre |
| `DurableHandle` | ✔ | ✘ | wie `File` |
| `DirLock` | ✔ | ✔ | RAII; hält `File` |
| freie Funktionen | – | – | threadsicher; parallele `atomic_replace` auf **dasselbe** Ziel: last-rename-wins, jeweils atomar; Temp-Namen eindeutig (Zähler) |

Zusätzlich: Kein Mutex wird über blockierende E/A gehalten; kein Blockieren oder E/A in `Drop`; `EINTR` behandelt `std` (`write_all`, `sync_*`); Mehrfach-Schreiber-Journals (Leader/Follower-Group-Commit) sind **nicht** Teil dieser Spezifikation (O-08).

### 5.14 API-Struktur und SemVer

- **Module:** `domain`, `atomic`, `handle`, `lock`, `fsinfo`, `journal` (`format`, `recovery`, `pending_delete`), `scrub`, `health`, `error`, `platform`, `testing` (Feature `test-utils`). `lib.rs` enthält nur Re-Exports (F-31).
- **Oberfläche:** Alle öffentlichen Enums und Konfigurationsstrukturen `#[non_exhaustive]` (Konfiguration per Builder). Formatkonstanten (`JOURNAL_MAGIC`, `RECORD_HEADER_SIZE`) und `calculate_crc32` werden `pub(crate)`; das Format steht in `docs/FORMAT.md` (versioniert, normativ).
- **Versionierung:** Phase 1 ⇒ `0.2.0` (Fehler-/Health-Typen ändern sich); Phase 3 ⇒ `0.3.0` (Journal v2). Ab `0.2.0` läuft `cargo-semver-checks` in der CI. Neue Verhaltensänderungen (Dateimodus, Symlink-Default) stehen in einem `CHANGELOG`-Abschnitt „Verhalten“.
- **Dokumentation:** `API.md` wird generiert und per CI gegen die Quelle geprüft (kein handgepflegtes Duplikat); Rustdoc-Beispiele sind `doctest`s.

### 5.15 Features, Lints, Build

| Feature | Heute | Soll |
|---|---|---|
| `crc` | optional, Fallback ohne CRC (F-13) | `crc32fast` wird Pflicht; `crc = []` bleibt bis `0.3` als No-op-Alias, Fallback entfällt |
| `std` | No-op | entfernen (Crate ist `std`-only; verhindert falsches `no_std`-Versprechen) — D-DFS-05 |
| `serde` | tot | implementieren für reine Datentypen (`HealthState`, `HealthEvent`, `FsClass`, `RecoveryReport`, `ScrubReceipt`) |
| `tracing` | tot | implementieren (§5.16) |
| `inspect` | tot | implementieren: `journal::inspect(path) -> InspectReport` (rein lesend: Header, Frames, Tail-Zustand, kein Schreiben) |
| `test-utils` | – | neu: `SimFs`, `FaultFs`, `ManualClock`, Crash-Enumerator (der Name ist im Workspace-`check-cfg` bereits zugelassen) |
| `sys-fsinfo` | – | neu, optional: `contextra-sys` für Nicht-Linux (D-DFS-06); Standard **aus** |

- **MSRV** 1.89 (nötig für `File::try_lock`); CI testet exakt `1.89.0` **und** `stable`.
- **Lints:** crate-weites `allow(clippy::disallowed_*)` entfällt (W-08). Einzige Ausnahme: `StdClock::new` (`Instant::now`) mit `#[allow(..., reason = "…")]` und Verweis auf die Entscheidung. `HashMap` in Test-Hilfen durch `BTreeMap` ersetzen (Determinismus). Tests: `allow-expect-in-tests`/`allow-unwrap-in-tests` in `clippy.toml` (workspace-weit, D-DFS-11; Wirkung auf Integrationstest-Hilfsfunktionen prüfen) **oder** `Result`-Rückgaben.
- **Abhängigkeiten:** Produktion = `thiserror`, `crc32fast` (+ optional `serde`, `tracing`, `contextra-sys`). Dev-Dependency `contextra-testkit` entfällt oder wird im Bench begründet (F-28); `proptest` wird tatsächlich genutzt (F-19). `cargo-deny` (vorhandenes `deny.toml`) in der CI.

### 5.16 Beobachtbarkeit

- Feature `tracing`: Ereignisse bei **Poison** (`error`, mit `PoisonCause`), **Enospc** (`warn`), **Recovery-Truncation** (`warn`: Offset, Bytes), **Lock** erworben/verweigert (`debug`), **Sweep** (`info`: Anzahl), **ungeflushter Drop** (`warn`). Keine Spans in Hot-Paths.
- `DurabilityDomain::stats() -> DomainStats` (Atomics: `fsyncs`, `dir_syncs`, `bytes_written`, `truncations`, `retries`, `poison_events`) ohne externe Metrik-Abhängigkeit.

### 5.17 Performance und Batching

Keine absoluten Zahlen (medienabhängig); stattdessen **zählbare Sollwerte** (über `SimFs`-Zähler prüfbar):

| Operation | Sync-Aufrufe (Soll) |
|---|---|
| `atomic_replace` | 1× `sync_all(tmp)` + 1× `sync(parent)` |
| `rename_durable` | 1× (gleiches Verzeichnis) / 2× (verschieden) |
| Journal `Always` | 1× `fdatasync` pro Append |
| Journal `GroupCommit` | ≤ 1× pro Batch |
| `PendingDelete::record` | 1× (heute 3×) |
| `sweep_orphan_temps` / `compact` | 1× Dir-Sync je Batch |

Maßnahmen: `fdatasync` für Appends; einmal gebauter Frame-Puffer; Streaming-Recovery ohne Record-Liste; Dir-Syncs bündeln. **Erst nach Messung** und nur mit Tail-Klassifikation für Zero-Regionen: Vorallokation (`set_len` in Blöcken). Bench-Ergänzungen zu `journal_append`: `atomic_replace` (4 KiB/1 MiB), Recovery (Streaming, große Journale), `PendingDelete` (record/process bei 1 000 Einträgen), `GroupCommit` hinter `Mutex`. Regressionsgate **relativ** zu einem Basislauf (vorhandenes Muster `tools/bench_inventory_gate.py`/`evidence/`); `require_real_fsync()` (testkit) verhindert Messung auf tmpfs. Schwelle legt der Owner fest (O-12).

---

## 6. Verifikationsplan

### 6.1 Testkatalog

| ID | Prüft | Technik | Ersetzt/ergänzt |
|---|---|---|---|
| T-CRASH-ATOMIC | INV-VFS-ATOMIC-1 an **jedem** Syscall-Punkt von `atomic_replace` | `SimFs::run_crash_points` | ersetzt `inv_crash_matrix` |
| T-CRASH-MUT | Reihenfolge-Empfindlichkeit | Mutationstest (Schritte vertauschen / Dir-Sync entfernen ⇒ rot) | neu |
| T-FSYNC-* | INV-FSYNC-1 je Sync-Punkt (Datei, Dir, Journal, Scrub) | `FaultFs` | erweitert `fault_injector_tests` |
| T-HEALTH-TABLE | 20-Zellen-Übergangstabelle | Tabellentest | erweitert `p03` |
| T-HEALTH-LOOM | INV-POISON-1 unter Nebenläufigkeit | Loom (`cfg(loom)` ist im Workspace erlaubt) | neu |
| T-HEALTH-GUARD | INV-HEALTH-WRITE-1 für **jede** mutierende Funktion | generischer Test über Liste der Operationen | neu |
| T-PATH | relative/absolute/Bare-Pfade je öffentlicher Eingang | Tabelle | behebt F-08 |
| T-NOTFOUND | `NotFound`-Mapping überall; `process` idempotent | Tabelle + Szenario | behebt F-10 |
| T-TMP-* | Kollision (Stale-Temp), Retry-Obergrenze, Sweep (neu+Legacy-Muster), NAME_MAX-Kürzung, Nicht-UTF-8 | Szenario | behebt F-09 |
| T-PERM | Modus-Übernahme, Default `0o600`, Symlink-Policy | Unix-Test (als Nicht-Root; vgl. SPEC PA-01) | F-34 |
| T-LOCK-PROC | genau ein Gewinner bei N Prozessen; Freigabe bei `kill -9`; Datei bleibt | Mehrprozess-Test (Child per `Command`) | behebt F-01 |
| T-LOCK-THREAD | Doppel-`acquire` im selben Prozess ⇒ `AlreadyLocked` | Unit | F-01 |
| T-JRN-CRASH | INV-JOURNAL-PREFIX-1 je Syscall und Policy | `SimFs` | neu |
| T-JRN-TRUNC | Datei an **jedem** Byte-Offset abschneiden ⇒ nie Fehler (Torn Tail), Ergebnis = Präfix bis letzter Commit (Offset < 24 ⇒ `BadHeader`) | exhaustiv | F-04 |
| T-JRN-ZERO | Zero-Fill-Tail beliebiger Länge ⇒ Torn Tail | exhaustiv | A1 |
| T-JRN-BITFLIP | **jedes** Bit eines 5-Record-Journals gekippt ⇒ `Err(Corruption)` oder identische Records, nie stille Änderung | exhaustiv | INV-JOURNAL-INTEGRITY-1, F-03 |
| T-JRN-TAIL | Korruption mitten im Log + gültiger Commit danach ⇒ `MidLog`, Datei **unverändert** | Szenario | F-02 |
| T-JRN-ROLLBACK | Teilschreibfehler ⇒ Datei auf `pre_len` zurück; nächster Append gültig; Rollback-Fehler ⇒ Poison | `FaultFs` (partieller Write) | F-05 |
| T-JRN-LOCK | zweiter Öffner ⇒ `AlreadyLocked`; Sperre überlebt `compact` | Mehrprozess | F-06 |
| T-JRN-ENOSPC | `StorageFull` ⇒ `ReadOnly`, Rollback, nach `probe_writable` wieder `Healthy` | `FaultFs` | F-07 |
| T-JRN-GC | `max_delay` greift (ManualClock), `durable_seq` korrekt, `close()` flusht | Unit | F-15, F-37 |
| T-JRN-COMPACT | Crash an jedem Syscall der Kompaktierung ⇒ altes oder neues vollständig; Seq unverändert | `SimFs` | §5.8.9 |
| T-PD-* | Pfade mit `\n`, Nicht-UTF-8, Crash zwischen Remove und `Done`, Kompaktierung | `SimFs` + Unit | F-10/11/38 |
| T-FSCLASS | `parse_mountinfo` mit Fixtures (Docker-Overlay, btrfs-Subvolume, NFS, FUSE, tmpfs, Bind-Mounts, Leerzeichen `\040`, verschachtelt); CloudSync-Komponenten-Match inkl. False-Positive | reine Funktion (läuft auf jedem OS) | F-22, F-24e |
| T-SCRUB-* | TOCTOU (Symlink-Tausch), Partial, Wachstum während Scrub, Refusal-Matrix | Unit/`FaultFs` | F-24 |
| T-FORMAT | `docs/FORMAT.md` ↔ Code: Golden-Files (Bytes) je Version | Golden-Test | §5.8.1 |
| T-DOC | `API.md`/README/Features gegen Quelle | CI-Gate | F-27, F-30 |

### 6.2 Property-/Fuzz-/Mutationsprogramm
- **proptest** (echt genutzt): zufällige Operationsfolgen {append, flush, crash, reopen, compact} gegen ein Referenzmodell (Liste bestätigter Records); Shrinking aktiv; Seeds in CI protokolliert.
- **Fuzz** (`cargo-fuzz`, nightly-Job): `journal_recover(bytes)`, `pending_delete_decode(bytes)`, `parse_mountinfo(str)`. Orakel: kein Panic, kein OOM (Allokationsgrenze testen), deterministisches Ergebnis, Idempotenz von Recovery.
- **Mutation** (`cargo-mutants`; `mutants-guarantees.toml` um `durable-fs` erweitern): Mutanten in `atomic.rs`, `recovery.rs`, `health.rs`, `lock.rs` müssen gefangen werden; Überlebende nur mit begründeter Ausnahme.
- **Loom:** `AtomicHealthState`/`DurabilityDomain` (≥ 3 Threads).

### 6.3 CI-Matrix (neu; behebt F-41)

| Job | Inhalt |
|---|---|
| `dfs-test` | `ubuntu`/`macos`/`windows` × Toolchain `1.89.0` + `stable`: `cargo test -p contextra-durable-fs --locked` (+ `--no-default-features`, `--all-features`) |
| `dfs-lint` | `cargo clippy -p contextra-durable-fs --all-targets -- -D warnings`; `cargo doc`; `cargo deny`; `cargo semver-checks` (ab 0.2) |
| `dfs-loom` | `RUSTFLAGS="--cfg loom" cargo test -p contextra-durable-fs --release --lib loom_` |
| `dfs-fuzz` | nächtlich 15 min je Ziel; wöchentlich ≥ 1 h; Korpus-Cache |
| `dfs-mutants` | nächtlich/Release |
| `dfs-fs-matrix` | Linux mit ext4, xfs, btrfs, tmpfs (Loop-Mounts) für Locking, Dir-Sync, `fs_info`, Scrub-Refusal |
| `dfs-bench` | Basislauf-Vergleich (relativ), `require_real_fsync()` |

---

## 7. Reifegrad-Kriterien (beta → stable)

`stable` darf (README **und** Manifest) erst gesetzt werden, wenn **alle** gelten:
1. Alle P0/P1-Befunde (§4) geschlossen, jeder mit Regressionstest (die Sondierungstests aus Anhang A werden dauerhafte Tests).
2. INV-Tests aus §5.2 grün auf Linux-CI (1.89.0 + stable); macOS/Windows-Teilmengen grün (Locking, Pfade, Atomic, Journal ohne Dir-Sync-Zusagen).
3. T-CRASH-MUT bestanden (Reihenfolgemutanten werden gefangen).
4. Fuzz: ≥ 24 h je Ziel ohne Fund (Owner legt Ressourcen fest, O-12); Mutation: keine unbegründeten Überlebenden in den vier Kernmodulen.
5. Doku-Wahrheit: README, `API.md`, `docs/FORMAT.md`, Feature-Liste automatisch gegen Quelle geprüft.
6. Entscheidungen D-DFS-01…14 vom Owner freigegeben; Verweise aus W-07 aufgelöst.
7. Zwei unabhängige Reviews der Kernalgorithmen (§5.6, §5.8.3–5.8.5).

---

## 8. Umsetzungsplan

Aufwand grob: **S** (≤ 2 Tage) · **M** (≈ 1 Woche) · **L** (> 1 Woche). Abhängigkeiten sind verbindlich; Phase 1 und 2 können parallel laufen.

### Phase 0 — Gates und Wahrheit *(kein Verhaltenswechsel)*
| WP | Inhalt | Aufwand | Abnahme |
|---|---|---|---|
| D0.1 | CI-Jobs §6.3 (zunächst `dfs-test`, `dfs-lint`) | S | Jobs laufen auf PRs |
| D0.2 | Clippy `--all-targets` grün (F-26) | S | 0 Fehler |
| D0.3 | README/Manifest-Reife angleichen, tote Verweise markieren (W-01, W-07), Doku-Gate | S | README = `beta`, Verweise zeigen auf dieses Dokument |
| D0.4 | **Sondierungstests als Regressionstests übernehmen**, solange rot mit `#[ignore = "F-xx"]`; je Fix `ignore` entfernen | S | jeder reproduzierte Befund hat einen benannten Test |
| D0.5 | `docs/FORMAT.md` (v1-Ist, damit `import_v1` definiert ist) | S | Golden-Files für v1 |

### Phase 1 — Korrektheit ohne Formatbruch
| WP | Inhalt | Befunde | Aufwand | Abhängig |
|---|---|---|---|---|
| D1.1 | `split_target` | F-08 | S | D0.4 |
| D1.2 | `map_io` + `Outcome` + typisierte Fehler | F-10, F-32 | M | – |
| D1.3 | `DirLock` auf `try_lock`, `Shared`, Datei bleibt | F-01, F-39 | S | – |
| D1.4 | `DurabilityDomain`, `guard_write`, ENOSPC-Verdrahtung, Handle ohne `get_mut`, `WriteUnrecoverable` | F-07, F-12, F-20, F-21 | M | D1.2 |
| D1.5 | Temp-Name nach SPEC, Retry, `sweep_orphan_temps` | F-09, F-33 | S | D1.3, D1.4 |
| D1.6 | Dateimodus, Symlink-Policy | F-34 | S | D-DFS-09/10 |
| D1.7 | `rename_durable` beide Parents, `remove_if_exists`, `create_dir_all_durable`, `Vfs`-Korrekturen | F-17, F-23 | S | D1.2 |
| D1.8 | `fs_info`/`parse_mountinfo`/CloudSync-Komponentenmatch | F-22 | M | – |
| D1.9 | Scrub-Pipeline (TOCTOU, Partial, Vereinheitlichung) | F-24 | M | D1.4, D1.8 |
| D1.10 | `crc32fast` Pflicht, Feature-Aufräumen, Lint-Ausnahmen lokal | F-13, F-25, F-27 | S | D-DFS-05 |

*Abnahme Phase 1:* alle P1-Regressionstests grün; Journal-Bytes unverändert; `0.2.0`.

### Phase 2 — Test-Fundament
| WP | Inhalt | Aufwand | Abnahme |
|---|---|---|---|
| D2.1 | `DurableFs`/`DurableFile`, `StdFs`; Kernalgorithmen generisch | M | Benchmarks ohne Regression |
| D2.2 | `FaultFs` (alle Hooks, partieller Write, Fehler-nach-Wirkung) | M | T-FSYNC-* |
| D2.3 | `SimFs` + Crash-Enumerator | L | T-CRASH-ATOMIC grün |
| D2.4 | T-CRASH-MUT: Mutanten werden gefangen; `inv_crash_matrix` ersetzt | S | Mutanten rot |
| D2.5 | Loom-Modell Health, proptest-Gerüst | M | T-HEALTH-LOOM |

### Phase 3 — Journal v2 und PendingDelete v2 *(benötigt Phase 2)*
| WP | Inhalt | Befunde | Aufwand |
|---|---|---|---|
| D3.1 | Format v2, `FORMAT.md`, Golden-Files, `import_v1` | F-03, F-13, F-14 | M |
| D3.2 | Recovery (Torn vs. MidLog, Policies, `RecoveryReport`, Streaming) | F-02, F-04, F-36 | L |
| D3.3 | Append mit Einzelpuffer, Rollback, COMMIT/`durable_seq`, Neuanlage über `atomic_replace` | F-05, F-16, F-35, F-40 | M |
| D3.4 | Sidecar-Sperre | F-06 | S |
| D3.5 | `MonotonicClock`, `GroupCommit.max_delay`, `poll`, `close` | F-15, F-37 | M |
| D3.6 | Kompaktierung | W-09 | M |
| D3.7 | PendingDelete v2 | F-10, F-11, F-38 | M |
| D3.8 | Fuzz-Ziele, exhaustive Bitflip-/Truncation-Tests | – | M |

*Abnahme Phase 3:* T-JRN-* und T-PD-* grün; Fuzz 1 h sauber; `0.3.0`; **Format-Freeze** (Zeitpunkt vor Umsetzung von D-25, O-02).

### Phase 4 — Plattform- und Scrub-Vollausbau
`sys-fsinfo` (falls D-DFS-06), Windows-Dir-Sync-Experiment (D-DFS-07), macOS-`F_FULLFSYNC`-Verifikation (O-05), FS-Matrix-CI (btrfs/xfs/tmpfs). *Aufwand M.*

### Phase 5 — Performance und Beobachtbarkeit
`tracing`, `DomainStats`, `inspect`, Bench-Ergänzungen und relatives Regressionsgate, Messung der Preallocation. *Aufwand M.*

### Phase 6 — Release-Härtung
Fuzz ≥ 24 h, Mutations-Gate, `semver-checks`, Doku-Gate, Reviews, Owner-Freigaben ⇒ Entscheidung über `maturity = 'stable'` (§7). *Aufwand M.*

**Definition of Done (jedes WP):** Test auf `SimFs` **und** echtem Dateisystem; `clippy --all-targets` ohne neue `allow`; INV-Traceability (Anhang B) aktualisiert; Doku/FORMAT/CHANGELOG angepasst; Bench ohne Regression über Owner-Schwelle; Befund-ID im Commit.

---

## 9. Entscheidungsregister (Vorschläge, Owner-Freigabe offen)

| ID | Frage | Optionen | Empfehlung | Begründung |
|---|---|---|---|---|
| D-DFS-01 | Rolle des Crates | (a) Referenz-only · (b) produktiv über Port-Adapter (D-25) | (b) vorbereiten, Format vorher einfrieren | D-25 braucht `scrub`; bis dahin bleibt Blatt |
| D-DFS-02 | Poison-Scope | global · pro Handle · **pro `DurabilityDomain`** | Domain | Isolation zwischen Stores, trotzdem gemeinsamer Zustand je Wurzel |
| D-DFS-03 | Journal-Format | v1 erhalten · **v2 + `import_v1`** | v2 | Kein Konsument ⇒ Bruch kostenlos; v1 kann Header nicht schützen |
| D-DFS-04 | Commit-Semantik | **COMMIT-Flag im Frame** · nur Marker-Frames · Footer | Flag | kein Zusatz-Frame bei `Always`, trotzdem eindeutige Commit-Punkte |
| D-DFS-05 | Feature `std`/`crc` | behalten · **`std` entfernen, `crc` als No-op-Alias** | wie genannt | Keine toten Versprechen |
| D-DFS-06 | Dateisystemerkennung Nicht-Linux | Unknown/`Unverified` · **optional `contextra-sys`** | optional hinter `sys-fsinfo` | erhält Entnehmbarkeit; Kante nur auf Opt-in (SPEC §3.2 Regel 3 beachten) |
| D-DFS-07 | Windows-Dir-Sync | No-op (E-16) · Experiment `FlushFileBuffers` | No-op beibehalten, Experiment messen | SPEC E-16 entschieden; Nutzen unbelegt |
| D-DFS-08 | Unbekanntes/Overlay-Dateisystem | verweigern · erlauben | Linux-`Unknown` verweigern (`allow_unknown` opt-in); Overlay erlauben mit Caveat | Container sind Realität; Unbekanntes ist fail-closed |
| D-DFS-09 | Default-Dateimodus neuer Dateien | umask-Default · **`0o600`** | `0o600` | Secure-by-default; **Verhaltensänderung** |
| D-DFS-10 | Symlink als `atomic_replace`-Ziel | ersetzt Link · **ablehnen** | ablehnen, `ReplaceLink` opt-in | Verhindert überraschendes Umlenken |
| D-DFS-11 | Test-Lints | `allow-*-in-tests` in `clippy.toml` · `Result`-Tests | `clippy.toml` (workspace-weit) | betrifft andere Crates ⇒ Owner |
| D-DFS-12 | Zeitquelle | `contextra-ports::Clock` (Kante) · **lokales `MonotonicClock`** | lokal, Adapter im Konsumenten | Autarkie; P28 bleibt erfüllt |
| D-DFS-13 | Vorallokation | sofort · **nach Messung** | nach Messung | Interaktion mit Zero-Fill-Recovery |
| D-DFS-14 | Journal-Sperre | Sperre auf Datendatei · **Sidecar-Datei** | Sidecar | überlebt Kompaktierung |

---

## 10. Offene Fragen und blinde Flecken

| ID | Punkt | Wirkung | Vorschlag |
|---|---|---|---|
| O-01 | Normquellen `§18.4`, `§23.4`, `§7.3.1`, `ADR-098`, `governance/*.toml` fehlen im Repo | Herleitung von Health-/FsClass-/Lock-Regeln und Lint-Ausnahmen unbelegt | Owner liefert Quellen **oder** dieses Dokument wird normative Referenz |
| O-02 | Wann/ob Konsument entsteht (D-25-Freigabe) | bestimmt Zeitpunkt des Format-Freezes | Freeze nach Phase 3 |
| O-03 | Konformanzsuite SPEC §8.3 („dieselbe R-8-Semantik für `store`, `vector`, `durable-fs`“) — `store`/`vector`-Interna nicht analysiert | Gefahr divergierender Semantik (z. B. `vector` verschluckt Dir-Sync-Fehler laut D-12) | Gemeinsame Testvektoren aus T-CRASH-ATOMIC in `testkit` exportieren |
| O-04 | Reale Hardware (Schreib-Cache, Barrieren, `data=`-Mount-Optionen) | Modellaussagen ≠ Medienverhalten | dokumentierte Betriebsvoraussetzung; Power-Fail-Tests extern |
| O-05 | `std`-Verhalten auf Apple (`F_FULLFSYNC` bei `sync_data`/`sync_all`, Verzeichnis-Sync) | Durability-Zusage macOS | CI-Verifikation/Quelltextprüfung der std |
| O-06 | MSRV-Realität: `try_lock` ≥ 1.89 (hier nur mit 1.94 getestet); `StorageFull`/`CrossesDevices` stabil seit < 1.89 | Build-Bruch möglich | CI mit exakt 1.89.0 |
| O-07 | `docs/…Erasure….md` und `store/src/erasure/pending.rs` nicht ausgewertet | `PendingDelete`-Semantik muss zur Löschkette passen (D-25: persistieren ⇒ Scrub ⇒ fsync ⇒ remove ⇒ sync_dir) | Abgleich vor D3.7 |
| O-08 | Bedarf an Mehrschreiber-/Leader-Follower-Group-Commit | heute `&mut self` | bewusst out of scope bis Bedarf belegt |
| O-09 | Journal-Rotation/Segmentierung | nicht vorhanden; `store` hat eigenes WAL | nur Kompaktierung spezifiziert |
| O-10 | Mount-Namespaces/chroot bei `mountinfo` | falsche Klassifikation möglich | in Doku als Grenze |
| O-11 | Root-Effekt bei Rechtetests (vgl. SPEC PA-01) | Tests T-PERM unter Root wertlos | als Nicht-Root laufen lassen / überspringen mit Hinweis |
| O-12 | Schwellen (Bench-Regression, Fuzz-Dauer, Mutationsziel) | Abnahmekriterien §7 | Owner legt Zahlen fest |

---

## Anhang A — Reproduktionsbelege (Sondierungstests, Toolchain 1.94.0, Linux)

Ausgabe der temporär ausgeführten Tests (im Repo **nicht** hinterlassen; Übernahme als Regressionstests = WP D0.4):

```
F-08  atomic_replace("foo.txt")     = Err("I/O error: No such file or directory (os error 2)")
      rename_durable("a.txt","b.txt")= Err("… No such file or directory")
      durable_remove("b.txt")        = Err("… No such file or directory")
F-09  stale tmp ".data.bin.tmp.<pid>.0" vorhanden:
      1. atomic_replace = Err("I/O error: File exists (os error 17)")   2. Versuch = Ok(())
F-10  PendingDeleteJournal::process(durable_remove) auf fehlende Datei
      = Err("I/O error: No such file or directory"); pending().len() == 1
F-11  Nicht-UTF-8-Pfad Roundtrip gleich = false
      Pfad "/tmp/a\nb.seg" nach Reload = ["/tmp/a", "b.seg"]
F-04  Torn Tail, AppendOnlyJournal::open = Err("checksum or corruption error: incomplete record header")
F-03  seq-Byte gekippt, recover(FailClosed) = Ok([127, 2])          (erwartet: Err)
F-02  5 Records, Byte in Record 2 kaputt, TruncateCorruptTail
      = Ok(1 Record), Dateilänge 140 → 28 Bytes                      (4 gültige/bestätigte Records verloren)
F-07  Health=ReadOnly (allows_writes=false), append = Ok(1)
F-06  zwei Handles auf derselben Datei: seq a = Ok(1), seq b = Ok(1)
F-01  DirLock::acquire ×2 = Ok, Ok; nach Drop des zweiten (erster lebt): .dirlock existiert nicht mehr
F-22  fs_class("/proc") = LocalSupported ; fs_class("/sys") = LocalSupported
      fs_class("/srv/dropbox-archive-legit-name") = CloudSync        (False Positive)
```
Baseline: `cargo test -p contextra-durable-fs --locked` ⇒ 40 Tests grün · `cargo clippy --lib` sauber · `cargo clippy --all-targets` ⇒ 14 × `expect_used`.

## Anhang B — Traceability (Norm ⇒ Soll ⇒ Test)

| Norm/Quelle | Soll-Abschnitt | Test |
|---|---|---|
| SPEC R-8(1) Temp mit `create_new` | §5.6.2 Schritt 1 | T-TMP-*, T-CRASH-ATOMIC |
| SPEC R-8(2) Fehler ⇒ Temp löschen, `Err`, vergiftet | §5.6.2 Schritte 2–4, §5.4 | T-FSYNC-*, T-CRASH-ATOMIC |
| SPEC R-8(3) `rename`, dann Dir-Sync; Dir-Sync-Fehler ⇒ `Poisoned` | §5.6.2 Schritte 6–7 | T-FSYNC-* |
| SPEC R-8(4) Sweep verwaister Temp-Dateien | §5.6.3 | T-TMP-SWEEP |
| SPEC R-8(5) Windows Tier 2 / `DirSyncUnavailable` | §5.5.3, §1.4 | T-PLATFORM-CAPS |
| SPEC E-09 Temp-Name | §5.6.3 | T-TMP-NAME |
| SPEC R-9 CRC-32 IEEE | §5.8.2, §5.15 | T-FORMAT, T-JRN-BITFLIP |
| SPEC E-16 Windows Tier 2 | §1.4, §5.5.3 | CI-Windows |
| SPEC E-04 / D-12 Blatt, Duplikation | §1.2 | `cargo tree` ohne Rückwärtskanten |
| SPEC K-61 Unlink ≠ Löschung | §5.11 | T-SCRUB-* |
| D-25 `MediaScrub`-Adapter | §1.2, §5.11, O-02 | (Folgearbeit) |
| INV-FSYNC-1 / -ATOMIC-1 / -POISON-1 | §5.2 | siehe §5.2 |
| INV-INTEGRITY-1 (SPEC-Liste) | INV-JOURNAL-INTEGRITY-1 | T-JRN-BITFLIP |
| INV-LOCK-1 / -NOPANIC-1 / -AUTARK-1 | §5.2, §5.9 | T-LOCK-*, Fuzz, CI-Build |
| P28 (`clippy.toml`) | §5.15, §5.8.6 | clippy `--all-targets` |
| AGENTS.md „Crash-Test über `fault_injector`“ | §5.12 | T-CRASH-* |
| AGENTS.md „Journal-Kompaktierung“ | §5.8.9 | T-JRN-COMPACT |

## Anhang C — PR-Checkliste für diesen Crate

- [ ] Betroffener Befund/WP/Entscheidung referenziert (`F-xx`, `D1.x`, `D-DFS-xx`).
- [ ] Änderung an Schreib-/Rename-/Sync-Reihenfolge ⇒ `T-CRASH-ATOMIC` **und** `T-CRASH-MUT` angepasst und grün.
- [ ] Neue mutierende Operation ⇒ `guard_write` + Eintrag in `T-HEALTH-GUARD`-Liste + `Outcome`-Tabelle.
- [ ] Neue Fehlerquelle ⇒ läuft über `map_io`; `NotFound`/`StorageFull` korrekt abgebildet.
- [ ] Format berührt ⇒ `docs/FORMAT.md` + Golden-File + `import_*` + Versionsnummer.
- [ ] Kein neues `unwrap/expect/panic/indexing`, kein neues `allow` ohne `reason`.
- [ ] `cargo test` (Default, `--no-default-features`, `--all-features`) und `clippy --all-targets` lokal grün.
- [ ] README/`API.md`/Feature-Liste stimmen mit der Änderung überein.
