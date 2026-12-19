# Backlog: `contextra-store`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-store --locked --test core -- <filter>`, danach `cargo clippy` nur für dieses Crate (`-p contextra-store`).
- **Änderungen wirken auf:** `engine`, Fassade, `bench`.
- **Neue Kennungen:** `B-500` bis `B-549`.

## Richtung (`D-207`)

Der heutige Kern wird zuerst abgenommen (`B-539`, [`D-207`](../../docs/entscheidungen/D-207-store-kern.md) Abschnitt 1.5). Besteht er, wird er gehärtet, und `B-527`, `B-529` bis `B-538` entfallen. Führt die Abnahme zum Neubau, wächst der neue Kern hinter dem Feature `kern9` (Vorgabe aus) neben dem alten.

**Bis dahin entsteht kein Code für Format 9.** Im heutigen Kern sind Befund-Korrekturen der Abnahme sowie formatunabhängige Spur-A-Korrekturen (`D-208`: `B-546`, `B-547`, `B-549`) erlaubt, keine neuen Fachfunktionen und keine Format-9-Vorgriffe.

Zu den startbaren Einträgen (`B-542`, `B-545` bis `B-549`, `B-528`) steht die ausführbare Spezifikation unter [Implementierungsspezifikation je Aufgabe](#implementierungsspezifikation-je-aufgabe).

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-542` | P0 | Rest: Miri-Dauer SB/TB `--lib` messen (< 3 min). Eigene Module (`sstable`, `compaction`, `memtable`, `io_seam`) sind markiert, `miri_`-Tests (3) laufen grün. Noch ohne Miri-Markierung (`#[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]`), da fremdes Eigentum: Tests mit `TempDir`/`LsmStorage` in `src/lsm/**`, `wal`, `manifest`, `txn`, `erasure`; dort hängt `--lib` weiter. | — | `D-208` | Statisch geprüft |
| `B-546` | P1 | `SstableReader` (`src/sstable/reader.rs`) an echtes `O_DIRECT` (beendet Double Buffering), Linux-6.14-`RWF_DONTCACHE` für Streaming/Compaction und QD4-Batch-Prefetch für Top-`3·k`-Rerank anschließen. | — | `D-196`, `D-208` | Statisch geprüft |
| `B-549` | P1 | Leihender Scan ohne `Vec<KvPair>` für Format 8 (Ziel Range-Scan `≤ 80 µs`, 0 Allocs). **Präzisiert:** `SstableCursor` und `MergeScan` sind bereits zero-copy und synchron; die Allokation entsteht erst in `merge_visible` (`ScanPage::entries`) und `scan_prefix_blocks`. Zu tun ist das Durchreichen des vorhandenen Merge-Iterators, kein Neubau. Spez. unten. | — | `D-208`, `D-209` | Statisch geprüft |
| `B-547` | P1 | Kaltstart Crash-Open (`≤ 500 ms` bei 10k Frames): profilabhängiges `WAL_CHECKPOINT_MAX_FRAMES` (`Micro 1_000`, `Edge 2_000`, `Standard 4_000`), `INSTANT_REPLAY_FRAME_LIMIT = 2_000` und parallele `rayon`-Batch-Pipeline (`REPLAY_BATCH_FRAMES = 256`) für Analyse/Quantisierung bei strikt sequenzieller `CommitSeq`-Apply-Reihenfolge. | — | `D-184`, `D-208` | Soll |
| `B-539` | P1 | **Abnahme des heutigen Kerns:** AB-1 bis AB-6 aus `D-207` Abschnitt 1.5 auf einem festen Commit mit Release-Binary und echtem `fsync` (inkl. `EXP-1`/`EXP-2` Hardware-WA und vollständiger ASan/TSan-Abdeckung über **alle** 13 Store-Targets ohne Früh-Abbruch). Reihenfolge: AB-1, AB-2, AB-3, AB-4, dann AB-5 und AB-6. Das Ergebnis je Prüfung und die daraus folgende Zeile der Entscheidungsregel kommen in `D-207`. | `B-528`, `B-1060`, `B-542`, `B-752` | `D-183`, `D-207`, `D-208` | Ungeprüft |
| `B-527` | P1 | **Welle 0:** Codecs ohne I/O für Superblock, Segmentkopf, Frame, Record, Schlüssellauf und Checkpoint; Golden-Dateien; je Format ein Fuzzer. | `B-539` (Neubau) | `D-207` | Soll |
| `B-528` | P1 | **Stufe S0, für beide Wege:** Absturz-Testrahmen: LazyFS-Läufer mit Bestätigungsprotokoll (M2) und `FaultFs` mit Sektor- und Reihenfolgemodell, zuerst für den heutigen Kern; Byte-Enumeration über Superblock nur bei Neubau. Einmal rot zeigen (`R-12`). | `B-901` | `D-183`, `D-207` | Soll |
| `B-529` | P1 | **Welle 1:** Log-Segmente, Commit-Thread, Schreibspuren P0–P3, `CommitTicket`, Dokument-OCC, Idempotenztabelle. | `B-527`, `B-528`, `B-539` (Neubau) | `D-187`, `D-207` | Soll |
| `B-530` | P1 | **Welle 1:** Zeigertabelle, Schlüssel-Läufe (höchstens vier Deltas und eine Basis), leihender Cursor, `log_scan`. Die Zeigertabelle ist **strukturteilend** (kopierpfad-B-Baum, `PT_FANOUT = 32`, `PointerEntry` 48 B): eine Publikation kostet `O(k · log32 n)`, nie `O(n)` (`INV-VIEW-2`). Drei Gates: `pt_commit_is_logarithmic` (über `CountingAlloc`), `pt_reader_sees_no_torn_view` (Loom, 1 Schreiber + 2 Leser), `pt_resident_bytes_matches_ledger` (`Pool::PointerTable`). | `B-529` | `D-207`, `D-209` | Soll |
| `B-531` | P1 | **Welle 1:** `StoreView`, Snapshots mit Ablaufzeit, Lesepfad mit `O_DIRECT` über S3-FIFO, große Records am Cache vorbei. `StoreView` trägt `pointer_table`, `key_runs` und `segments` — ein Leser berührt nach `ViewCell::load_full()` keinen weiteren gemeinsamen Zustand (`INV-VIEW-2`). Das Löschgate liegt **nicht** in der Sicht, sondern wird je Zugriff live über `ReadGate` geprüft (eine `Relaxed`-Last), damit `erase` auch für laufende Snapshots sofort wirkt (`INV-DELETE-2`). `get_many_sorted` nimmt einen Aufrufer-Puffer `&mut [Option<RecordRef>]` (0 Allocs im Rerank-Pfad). | `B-530` | `D-196`, `D-207`, `D-209` | Soll |
| `B-532` | P1 | **Welle 1:** Checkpoint und Superblock, `DurableFileWitness`, Öffnen, Regel für das Log-Ende, kaltes Neuladen nach Sync-Fehlern, Herunterfahren. | `B-530` | `D-183`, `D-199`, `D-207` | Soll |
| `B-533` | P1 | **Welle 1:** `RankedMutex` und `LockScope` mit Prüfung zur Übersetzungszeit, Compile-Fail-Tests. | `B-539` (Neubau) | `D-207` | Soll |
| `B-534` | P2 | **Welle 2:** Umlagern, Zusammenführen, Aufteilen bei `MAX_FILE_BYTES`, `RESERVE`, CoW-Ablehnung, `BudgetLedger` mit Reservierungstyp, I/O-Grenze, Zähler und Tagesbudget für physisch geschriebene Bytes. | `B-531`, `B-532`, `B-100` | `D-192`, `D-201`, `D-207` | Soll |
| `B-535` | P2 | **Welle 2:** Ein Löschlauf mit Löschsatz, DEK-Widerruf, Umlagern, zwei Checkpoints, Abschluss und Nachweis; Löschfrist; zweistufiges `verify-erased`; Record-Verschlüsselung mit 32-B-Key-Commitment (CMT-4). | `B-300`, `B-303`, `B-534` | `D-193`, `D-197`, `D-203`, `D-207` | Soll |
| `B-541` | P1 | **Welle 0 (Vorgriff auf Format 9S, `D-209`):** `CommitSink` auf `submit_opaque(lane, ops) -> Box<dyn CommitHandle>` umstellen (nicht-blockierend, wie `D-207` §3.2 es vorsah); `commit_opaque_blocking` nur als Standard-Impl für Verwaltungs-/CLI-Pfade. `tests/arch`-Gate verbietet Aufrufe der blockierenden Form aus Ring 3 (`INV-ASYNC-1`); einmal absichtlich rot zeigen (`R-12`). | `B-527`, `B-539` (Neubau) | `D-207`, `D-209` | Soll |
| `B-543` | P1 | **Welle 0 (`D-209`):** Prüfsummen-Entlastung des Commit-Threads im Codec: `X`-Seed ohne Offset (`store_id`), `K` über `frame[0..64] ‖ X_1 ‖ … ‖ X_r` statt über die Rumpfbytes. Golden-Fixtures **vor** der Erzeugung auf die neue Herleitung ziehen; Negativ-Fixtures „alter Seed“ und „alte Kette“ mit erwartetem `ChecksumMismatch`. `EXP-2` führt den Prüfsummen-Anteil an der Commit-Latenz als eigene Messgröße. | `B-527`, `B-539` (Neubau) | `D-207`, `D-209` | Soll |
| `B-544` | P1 | **Welle 0 (`D-209`):** `ProfileId` (`From<DeploymentProfile>` / `TryFrom<u32>`) für `store.sb` Offset 12 — nie `as u32`, weil `DeploymentProfile` heute mit `Standard` beginnt (`contextra-types/src/profile.rs:5-13`) und `Micro` jede implizite Diskriminante verschiebt. Golden-Test `sb_profile_id_roundtrip` (alle vier Werte, `0` und `>= 5` → `UnsupportedProfile`). | `B-527`, `B-539` (Neubau) | `D-209` | Soll |
| `B-545` | P2 | Fehlerkontext im Löschpfad: `erasure/pending.rs:57,62,67` verliert die Ursache über `ErasureError::Io(e.to_string())`, `pending.rs:140-169` kodiert neun Befunde als freien Text. Auf `ContextraError::ErasureIo { stage, os_errno }` umstellen (`S-13`, `P08`; formatunabhängig, gilt für beide Kerne). | — | `D-203`, `D-208`, `D-209` | Statisch geprüft |
| `B-50c` | P2 | Test auf einem echten, kleinen, vollen `ext4`: Lesen und Löschen gehen, danach nimmt der Store wieder Schreibvorgänge an (RT-03; gilt für den nach `B-539` gewählten Kern). | `B-539` | `D-192`, `D-207` | Soll |
| `B-536` | P2 | **Welle 3:** Index-Cache: Dateien der Art 4 mit `covered_seq` und `fingerprint`, Umsetzung des Ports `IndexCache`, Öffnen trotz fehlender oder defekter Datei. | `B-152`, `B-532` | `D-184`, `D-207` | Soll |
| `B-537` | P2 | **Welle 3:** Umschalten, dann alten Kern, `StorageEngine`-Umsetzung, Feature `kern9` sowie `ahash`, `rand` und `tokio` entfernen. Im selben Commit `capabilities.toml`, `deny.toml`, `docs_consistency` (K8), `erasure_gates` und Workspace-Karte nachziehen. | `B-535`, `B-536`, `B-713` | `D-194`, `D-207` | Soll |
| `B-40` | P2 | Dauerlauf auf dem Kern, der nach `B-539` bleibt (bei Neubau nach `B-537`): 100.000 Dokumente, öffnen, `doctor`, zehnmal ohne Befund; `dm-log-writes`; 1.000 harte Stromtrennungen für die Feldfreigabe. | `B-539` | `D-195`, `D-207` | Soll |
| `B-538` | P3 | Latest-Value-Register: letzter Wert je Register ohne Verlauf, Teil des Checkpoints, Lesen ohne Plattenzugriff. | `B-532` | `D-207` | Soll |
| `B-53h` | P4 | `API.md` ist veraltet: entfernen und auf Rustdoc verweisen, sobald der neue Kern aktiv ist. | `B-537` | `D-119` | Statisch geprüft |
| `B-548` | P1 | `D-109`-Gate rot: `lsm/reserve.rs:82` ruft `file.sync_all()` außerhalb `contextra-sys` (`arch d109_kein_sync_all_ausserhalb_sys`). Roter Test: `cargo test -p contextra-arch-tests --test arch d109`. Fix: Sync über einen Port in `contextra-sys` bzw. `AppendFile` führen, Gate nicht lockern. | — | `D-109`, `B-540` | Verifiziert |
| `B-55c` | P1 | Löschpfad und I/O-Fehler härten (Deep-Research-Audit, am Code belegt): Quarantänefrist nur im RAM, `sync_dir`-Fehler nur gewarnt, `write_atomic` nach `rename`, `PendingDelete`-Retry ohne Backoff, Recovery-`sync_dir` ohne Zähler. Siehe Abschnitt `B-55c`. | — | `D-01`, `D-209` | Verifiziert |

## Abhängig vom Ergebnis der Abnahme

Diese Kennungen sind nicht erledigt. Bei Neubau löst sie der neue Kern. Bei Härten werden sie wieder als Aufgaben des heutigen Kerns aufgenommen; `B-511` wird schon in der Abnahme bearbeitet.

- **B-511** (Manifest nennt eine fehlende Datei, 100.000 Dokumente) → `B-532`, Nachweis `B-40`. **Der Fehler besteht im alten Kern weiter** und ist nicht vollständig reproduziert. Zwei Wege sind geschlossen: Aufräumen vor `attach_manifest` (Tests `b511_boot_drain_*`) und ein vor dem `flush_mutex` gelesener Namensstand (Test `b511_commit_window_reads_pending_names_under_flush_mutex`). Folge ist ein verweigertes Öffnen, kein stiller Verlust.
- **B-501** (`O_DIRECT`-Rest) → `B-531`. **B-513**, **B-516** (Dateigrenze, Reserve, Budget, Schreibverstärkung) → `B-534`. **B-514** (Poison, Herunterfahren) → `B-532`.
- **B-517**, **B-43d** (Fingerabdruck, Segmente mit Log-Rest) → `B-536`. **B-518** → `B-533` (Lock-Ränge) und `B-535` (`verify-erased`). **B-500** (Klartext-`doc_key` im Katalog) → `B-535`.
- **B-512**, **B-503** bis **B-508**, **B-510**, **B-44b** (`TxBuffer`, `u64::MAX`-Stellen, `DetMap`) → entfallen mit dem alten Kern in `B-537`. Der neue Kern führt keine davon ein; `B-951` prüft das.
- **B-515** (WAL-Recycling, CRC-32C, `prev_tag`) und **B-22** (zwei Manifest-Generationen) sind gestrichen: Kette und Superblock ersetzen sie.

## Spezifikationen

Reihenfolge, Umfang, Gates und Abbruchregeln je Welle: `D-207` Abschnitt 6.1. Rote Tests zuerst. Regeln für alle Einträge:

1. **Kein Formatfeld nur im Code.** Layouts stehen in `D-207` Abschnitt 3.6. Wer abweicht, ändert zuerst die Entscheidung.
2. **Jede RT-Zeile** aus `D-207` Abschnitt 4.1 wird ein Test mit dem Präfix `rt01_` bis `rt12_`.
3. **Differenztests:** gleiche Operationen gegen alten Kern und `redb`, 10^6 je Lauf, fester Seed.
4. **Nicht tun:** ein zweites Log für Metadaten, `rename` zur Veröffentlichung, Wiederverwendung von Segmenten, ein Bloom-Filter ohne Befund aus M3, `async` im Store, Klartext-`doc_key` außerhalb des Records.

## Implementierungsspezifikation je Aufgabe

Je Eintrag: Befund am Code (Datei:Zeile, Stand `f1627896c`), Ziel, Umsetzungsschritte, roter Test zuerst, Abnahme, Fallstricke. Die Tabelle oben bleibt die Übersicht; hier steht, was zu tun ist. Zeilenangaben sind Stand des genannten Commits — verbindlich ist das Symbol (`D-209` Abschnitt 7).

### `B-548` — `sync_all` außerhalb `contextra-sys` (`D-109`-Gate rot)

**Befund (verifiziert).** `crates/contextra-store/src/lsm/reserve.rs:82` ruft im `fallocate`-Schnellpfad `file.sync_all()` direkt auf `dyn VfsFile` auf. Der Aufruf kam mit `B-540` hinzu; `crates/contextra-store/src/lsm/reserve.rs` steht **nicht** in `SYNC_AUSNAHMEN` (`tests/arch/src/lib.rs:939 ff.`), daher zählt `check_sync_ausserhalb_sys` einen Verstoß und `d109_kein_sync_all_ausserhalb_sys` (`tests/arch/tests/arch.rs:250`) schlägt fehl. Der langsame Pfad derselben Funktion ist bereits konform: Er geht über `AppendFile::append_durable` (`io_seam/append_file.rs`, Ausnahme mit `max` in der Liste).

**Ziel.** Gate grün ohne Lockerung der Ausnahmeliste (die Liste darf nur sinken, `tests/arch/src/lib.rs`).

**Umsetzung.**
1. In `EraseReserve::fill` den `Ok(())`-Zweig von `preallocate` auf denselben Durability-Pfad legen wie den Nullschreib-Zweig: `AppendFile::new(file, self.bytes)` erzeugen und dessen `sync_all()` (`io_seam/append_file.rs:134`) aufrufen, statt `file.sync_all()`. `AppendFile::new` nimmt `Box<dyn VfsFile>` und eine bereits festgeschriebene Länge — nach `preallocate` ist das `self.bytes`, es wird nichts angehängt.
2. Fehler weiter über `fault_to_error` abbilden, damit `IoFault` nicht verschluckt wird (kein `let _ =`, kein `.ok()`).
3. `sync_dir` bleibt unverändert über `self.io.vfs().sync_dir(...)`.

**Roter Test zuerst.** `cargo test -p contextra-arch-tests --locked --test arch d109` muss **vor** der Änderung rot sein (Befund bestätigen, `R-12` ist hier bereits erfüllt, da das Gate real rot steht). Danach grün, ohne neue Zeile in `SYNC_AUSNAHMEN`.

**Abnahme.** `d109_kein_sync_all_ausserhalb_sys` grün; `cargo test -p contextra-store --locked --test core wal_reserve` grün (die Reserve-Tests setzen 4 KiB, `wal_reserve.rs`); `SYNC_AUSNAHMEN` unverändert.

**Fallstricke.** Nicht den `preallocate`-Zweig entfernen — er ist der `B-540`-Schnellpfad (< 5 ms für 128 MiB). Nicht `sync_data` statt `sync_all` nehmen: Nach `fallocate` muss auch die Größenänderung dauerhaft sein. Die Ausnahmeliste nicht erweitern, sonst steigt sie statt zu sinken.

### `B-542` — Miri-Markierung für fremde Testmodule (P0-Rest)

**Befund.** Eigene Module (`sstable`, `compaction`, `memtable`, `io_seam`) sind markiert, die drei `miri_`-Tests laufen grün. `--lib` hängt weiter an Tests mit `TempDir`/`LsmStorage` unter `src/lsm/**`, `wal`, `manifest`, `txn`, `erasure`, die echtes `fsync` brauchen.

**Ziel.** `cargo +nightly miri test -p contextra-store --lib` terminiert unter 3 Minuten je Backend (Stacked und Tree Borrows); die Dauer ist gemessen und im Backlog notiert.

**Umsetzung.**
1. Betroffene Tests mit `#[cfg_attr(miri, ignore = "requires OS fsync")]` versehen — Wortlaut wie im Bestand (`io_seam/real_fs.rs:326`, `compaction/tests/basic.rs:25`; die dort zitierte Altkennung ist im Register nicht mehr definiert und wird nicht fortgeschrieben) — ausschließlich dort, wo ein echtes Dateisystem gebraucht wird. Kriterium: Der Test konstruiert `TempDir` oder `LsmStorage`.
2. Tests, die nur Reinlogik prüfen, **nicht** markieren; sie sind der eigentliche Nutzen von Miri.
3. Dauer beider Backends messen (`MIRIFLAGS="-Zmiri-tree-borrows"` bzw. ohne) und das Ergebnis in `B-542` eintragen; bei > 3 min die teuersten Tests einzeln ausweisen statt pauschal zu ignorieren.

**Abnahme.** Beide Backends terminieren < 3 min; die Zahl der markierten Tests und die gemessene Dauer stehen im Backlog. Kein `#[ignore]` ohne Begründungstext.

**Fallstricke.** `#[ignore]` ohne `cfg_attr(miri, ...)` schaltet den Test auch im Normallauf ab — das wäre ein Testverlust, kein Miri-Fix.

### `B-546` — `SstableReader` an echtes `O_DIRECT` (beendet Double Buffering)

**Befund.** `BlockSource` (`sstable/reader.rs:239`) kennt genau zwei Varianten: `Mapped { bytes, map }` (echtes FS, ganze Datei gemappt) und `File(Arc<dyn VfsFile>)` (gepuffertes `read_at`). `BlockSource::open` (Z. 247–264) wählt zwischen beiden; `open_direct_readonly` (`contextra-sys/src/direct_io.rs:160`) hat workspace-weit **0** Prod-Aufrufer. Jeder Blocklesevorgang läuft damit entweder über `mmap` (gegen `D-196`) oder doppelt gepuffert (Page-Cache **und** `BlockCache`). `-sys` stellt bereits alles Nötige bereit: `AlignedBuffer` (Z. 20), `pread_aligned` (Z. 188), `round_up_align` (Z. 146), `fadvise_dontneed` (Z. 216), `fadvise_random` (Z. 242), `pwritev2_dontcache` (Z. 365).

**Ziel.** Versiegelte SSTables lesen 4-KiB-aligned über `O_DIRECT`; der `BlockCache` ist der einzige Puffer. Streaming/Compaction nutzt `RWF_DONTCACHE`. Der Top-`3·k`-Rerank holt seine Blöcke als QD4-Stapel.

**Umsetzung.**
1. **Dritte Variante** `BlockSource::Direct { file: Arc<File>, len: u64 }` einführen und in `BlockSource::open` **vor** dem `mmap`-Zweig versuchen; `use_mmap` bleibt nur als expliziter Notschalter (`D-196`, `B-501`). Rückfall auf `File(..)`, wenn `open_direct_readonly` `EINVAL` liefert (Dateisystem ohne `O_DIRECT`, etwa `tmpfs` — in Tests der Normalfall).
2. **Ausrichtung** in `read_block_from` (Z. 812): Blockgrenzen sind **nicht** 4-KiB-aligned. Für `Direct` auf `floor(offset / 4096) * 4096` lesen, `round_up_align(len + offset % 4096)` Bytes holen und den Ausschnitt zurückgeben. Der zusätzliche Rand ist der Preis für `O_DIRECT`; er landet im `BlockCache`, nicht doppelt im Page-Cache.
3. **QD4-Prefetch:** `SstableReader::get_blocks_sync(&self, ranges: &[(u64, u64)], out: &mut [Option<Bytes>])` ergänzen, das Cache-Treffer sofort füllt und höchstens 4 offene `pread_aligned`-Anforderungen hält. Aufrufer ist der Rerank-Pfad; `out` kommt vom Aufrufer (0 Allocs).
4. **`fadvise`:** Nach dem Versiegeln einer Datei `fadvise_dontneed` über den geschriebenen Bereich; beim Öffnen einer `Direct`-Quelle `fadvise_random` entfällt (ohne Page-Cache wirkungslos).
5. **Profilkopplung:** Auf `Micro`/`Edge` bleibt der QD4-Stapel abschaltbar (eMMC ist halbduplex, `EXP-3`/`M5`).

**Roter Test zuerst.** `sstable_direct_io_hat_keinen_page_cache_zuwachs`: Datei schreiben, versiegeln, `fadvise_dontneed`, 200 Punktlesevorgänge, danach `cgroup v2 memory.stat file` prüfen (Schranke `2 · LOG_SEGMENT_BYTES + 16 MiB`, `rt08`). Vor der Änderung rot, da der Page-Cache mitwächst.

**Abnahme.** `M5`/`EXP-3` entscheidet die Beibehaltung: Liegt `O_DIRECT` im Kalt-p99 über `1,3×` von `pread + RWF_DONTCACHE` auf NVMe **und** eMMC, schaltet der Lesepfad formatneutral auf `BufferedNoCache` (`D-209`, §6.8 des Entwurfs). Warm-Punktlesen `≤ 0,8 µs` (`Standard`). Kein `mmap` im Standardpfad.

**Fallstricke.** Gepuffertes und direktes I/O nie gleichzeitig auf derselben Datei (`open(2)`): Erst nach `fsync` + `fadvise(DONTNEED)` + Schließen des Writer-FDs auf `Direct` wechseln. `tmpfs` kann kein `O_DIRECT` — der Rückfall muss lautlos funktionieren, sonst fallen alle Tests mit `TempDir` aus. Die bestehenden Messzahlen (`o_direct_point_read_4k` 103 µs vs. `buffered_fadvise_point_read_4k` 1,03 µs) sind **warm** erhoben und belegen nichts für diese Entscheidung.

### `B-549` — Leihender Scan ohne `Vec<KvPair>`

**Befund (präzisiert).** Der `SstableCursor` ist bereits weitgehend zero-copy: `next_with` (`sstable/cursor.rs:114`) reicht `&Bytes` + `EntryRef { key: Range, value: Range }` an den Aufrufer, `next_raw` (Z. 100) erzeugt nur `Bytes::slice` (zwei atomare Operationen, kein Memcpy). Auch der k-Wege-Merge ist schon synchron und leihfähig: `MergeScan::new` (`lsm/merge.rs:164`) und `next_version` (Z. 197) sind beide **nicht** `async`, und `Source::Sst` besitzt seinen `SstableCursor<Arc<SstableReader>>` (Z. 76). Die Allokation entsteht erst in der Hülle: `merge_visible` (`lsm/scan.rs:115`) sammelt in `ScanPage::entries: Vec<(Bytes, Bytes)>` (Z. 54) und `scan_prefix_blocks` (`lsm/ops/read.rs:266`) paginiert in `SCAN_BLOCK_SIZE = 2_048`-Blöcken (`read.rs:264`) über einen `Option<Bytes>`-Fortsetzungsschlüssel. Die Aufgabe ist daher **kein Neubau eines Cursors**, sondern das Durchreichen des vorhandenen Merge-Iterators.

**Ziel.** Range-Scan `≤ 80 µs` bei 0 Heap-Allocs im Heißpfad (`redb` zero-copy liegt bei 80 µs, Contextra heute bei 119 µs, `P15`), ohne 100k-Sammelgrenze.

**Umsetzung.**
1. **Besitzende Bereichsgrenzen:** `MergeScan<'a>` trägt `range: KeyRange<'a>` (`merge.rs:156`). Für eine herausreichbare API die Grenzen als `Bytes` besitzen (`OwnedKeyRange { start: Bound<Bytes>, end: Bound<Bytes> }`), sonst entsteht ein Selbstbezug zwischen Cursor und Bereich. Das ist die einzige strukturelle Änderung an `MergeScan`.
2. **Hülle** `pub(crate) struct BorrowingScan` in `lsm/scan.rs`, die die vorab gezogenen `Arc`-Handles (Memtables, SSTables — `merge_visible` zieht sie bereits unter kurzen Leseschlössern, Z. 158–176) **besitzt** und `advance(&mut self) -> Result<Option<(&[u8], &[u8])>>` sowie `seek(&mut self, target: &[u8]) -> Result<()>` anbietet. Die Signatur ist identisch zum Zielport `KvCursor` (`D-207` §3.2), damit Format 9 sie unverändert übernimmt.
3. **Async-Grenze:** `merge_visible` bleibt für bestehende Aufrufer erhalten; neu ist ein synchroner Einstieg, der die Handles zieht (einziger `.await`) und danach rein synchron iteriert. Der kooperative Abbruch über `tokio::task::consume_budget().await` alle `KEYS_PER_BUDGET = 128` Schritte (`scan.rs:18`) entfällt im synchronen Pfad und wird durch das `stop`-Prädikat ersetzt (Prüfung alle 64 Schritte, wie der Zielport es vorsieht).
4. **Gate-Prüfung** bleibt je Zugriff live über `erasure.gate_ref()` (`scan.rs:124`) — nicht in den Cursor einfrieren (`INV-DELETE-2`, `D-209`).
5. Prefix-Kompression mit `restart_interval = 16` nur, falls `M3` sie fordert; das Blockformat ist Format 8 und wird **nicht** geändert (`B-537` löst es ab).

**Roter Test zuerst.** `scan_10k_ohne_allokation`: 10.000 Schlüssel scannen und über `contextra_sys::CountingAlloc` (`AllocSnapshot { live, peak, allocs }`) 0 Allokationen nach dem Aufbau des Cursors nachweisen. Vor der Änderung rot (`Vec` + `Bytes::slice` je Eintrag).

**Abnahme.** `redb_comparative_bench` `range_scan` `≤ 1,0× redb` (`≤ 80 µs`) unter Swap-freien Bedingungen (`B-1071`: `MemorySwapMax=0`, `n ≥ 10`); `CountingAlloc` 0 Allocs; Ergebnisgleichheit gegen `merge_visible` über `10⁶` Operationen mit festem Seed (Differenztest).

**Fallstricke.** Die alte Messung `competitive_kv` ist `INVALID` (8.589 Swap-Seiten) und darf nicht als Vergleich dienen. Den `ScanPage`-Pfad nicht entfernen, solange Aufrufer ihn nutzen (`D-194`: ergänzen → umstellen → entfernen). Kein `async` im neuen Cursor.

### `B-547` — Kaltstart Crash-Open `≤ 500 ms` bei 10k Frames

**Befund.** `replay_segment_streaming` (`wal/mfw5.rs:1199`) ist bereits streamend und synchron: Es nimmt ein `on_batch: FnMut(DurableBatch) -> Result<()>`. Die Kosten liegen nicht im Dekodieren, sondern im Callback: `Engine::open` reicht den vollen `EngineApplier` durch (Tokenisierung, Index-Insert je Frame) → gemessen 2.758 ms für 10.002 Frames ≈ 245 µs/Frame (`P04`). Zusätzlich begrenzt nichts die WAL-Länge; das vorgenullte 22-MiB-Segment bleibt bis `close` bestehen.

**Ziel.** Crash-Open `≤ 500 ms` (`Standard`) bei 10k Frames, Clean-Open `≤ 50 ms`, bei strikt sequenzieller `CommitSeq`-Apply-Reihenfolge.

**Umsetzung (zwei Crates, `D-194`-Vertrag — Store-Anteil hier, Engine-Anteil in `contextra-engine`).**
1. **Store:** profilabhängiges `WAL_CHECKPOINT_MAX_FRAMES` (`Micro 1_000`, `Edge 2_000`, `Standard 4_000`) begrenzt den Replay-Tail; der Checkpoint-Takt läuft auf dem Wartungspfad, nicht im Commit.
2. **Store:** `INSTANT_REPLAY_FRAME_LIMIT = 2_000` — bis dahin sofort im Öffnungsthread, darüber Batch-Pipeline.
3. **Store:** Batch-Schnittstelle `REPLAY_BATCH_FRAMES = 256`: `replay_segment_streaming` liefert Batches statt Einzelframes an den Aufrufer; Dekodierung und Prüfsummen laufen parallel, **Apply bleibt sequenziell** nach `CommitSeq`.
4. **Engine:** Analyse/Quantisierung (Tokenisierung, SQ8) je Batch über `rayon` vorberechnen, danach sequenziell einspielen. Die Parallelität liegt in der Vorbereitung, nie in der Reihenfolge.
5. `open_report.frames_replayed` (`lsm/recovery.rs:882`) um `batches_replayed` und die reine Dekodierzeit erweitern, damit die Messung Dekodieren von Anwenden trennt.

**Roter Test zuerst.** `crash_open_10k_frames_unter_500ms`: 10.002 Frames erzeugen, hart abbrechen, öffnen, Dauer messen. Vor der Änderung rot (2.758 ms).

**Abnahme.** `r1_measure` Crash-Open `≤ 500 ms` bei 10k Frames und Kaltcache; Clean-Open Kern `≤ 15 ms` / Produkt `≤ 50 ms`; keine Umordnung (Differenztest gegen sequenziellen Replay, fester Seed).

**Fallstricke.** `rayon` innerhalb einer Tokio-Aufgabe ist der bekannte Interferenzfall (`P14`, `B-50b`): Die Vorbereitung gehört auf den `ComputePool`, nicht auf den Executor (`D-198`). Apply niemals parallelisieren — die `CommitSeq`-Ordnung ist die Korrektheitsgrundlage.

### `B-528` — Absturz-Testrahmen (Stufe S0, für beide Wege)

**Befund.** `contextra-testkit` bringt bereits `CrashVfs` (flüchtig/durabel, `sync_dir`, `write_atomic`), `CrashPolicy::{DropUnsynced, TornTail, PartialNamespace, KeepAll, BitFlip, ReorderSectors}`, `AckLog`, `SimClock` und `tests/fault_fs.rs` mit (`B-901`, Commit `7a1203b58`). Es fehlt der Läufer, der daraus ein Gate macht.

**Ziel.** Ein LazyFS-Läufer mit Bestätigungsprotokoll (`M2`) und ein `FaultFs`-Sektor-/Reihenfolgemodell, zuerst gegen den **heutigen** Kern. Byte-Enumeration über den Superblock nur bei Neubau.

**Umsetzung.**
1. LazyFS-Läufer: ≥ 300 Zyklen, ≥ 3.500 quittierte Writes; jede Quittung aus dem `AckLog` muss nach dem Neustart wiederauffindbar sein, sonst Testabbruch mit der verlorenen `CommitSeq`.
2. `dm-log-writes` mit `--check fua` ergänzen (prüft, dass Barrieren wirklich beim Gerät ankommen).
3. Sektor-/Reihenfolgemodell: 512-B-Shorn-Writes und Multi-Sektor-Umordnung über die vorhandene `CrashPolicy::ReorderSectors` fahren.
4. **Positivkontrolle:** Das Gate einmal absichtlich rot zeigen (`R-12`) — eine künstlich verschluckte Quittung muss es finden.

**Abnahme.** `M2`: 0 verlorene und 0 halbe Commits, 0 geöffnete Inkonsistenzen; Positivkontrolle dokumentiert.

**Fallstricke.** Kein Parallel-Framework neben `CrashVfs`/`AckLog`/`SimClock` aufbauen — darauf aufsetzen. Läufe auf `tmpfs` sind wertlos (`require_real_fsync_in`, `B-1071`).

### `B-545` — Fehlerkontext im Löschpfad

**Befund.** `ErasureError::IoStage { stage, os_errno }` existiert bereits (`contextra-types/src/erasure.rs:733`, `ErasureIoStage` mit `Scan | Rewrite | Sync | Swap | Unlink | Reserve` ab Z. 647). `erasure/pending.rs` nutzt sie nicht: Z. 57, 62, 67, 215 und 343 verlieren die Ursache (5 × `map_err(|e| ErasureError::Io(e.to_string()))`) über `ErasureError::Io(e.to_string())`, und `decode` (Z. 135–186) kodiert neun Befunde als freien Text (Z. 140, 143, 148, 152, 155, 161, 169, 172, 179) (`"pending-delete.list truncated"`, `"… crc mismatch"`, `"invalid utf-8 in pending-delete"` …). `From<ErasureError> for ContextraError` (Z. 776) bildet beide Formen auf `ContextraError::Storage(String)` ab — daher der nichtssagende Text `Storage("erasure io error")` im `scale-100k`-Abbruch (`P08`).

**Ziel.** Jeder I/O-Fehler des Löschpfads trägt Stufe und `raw_os_error`, PII-frei, ohne Pfadbytes.

**Umsetzung.**
1. Die fünf `map_err(|e| ErasureError::Io(e.to_string()))`-Stellen auf `IoStage { stage, os_errno: e.raw_os_error() }` umstellen; Stufe je Aufrufstelle: `open`/Lesen → `Scan`, Schreiben der Liste → `Rewrite`, Sync → `Sync`, `remove_after_commit` → `Unlink`.
2. Die neun Textbefunde in `decode` auf eine eigene, strukturierte Variante führen — **nicht** auf `IoStage`, denn es sind Formatbefunde, keine I/O-Fehler. Kandidat: `ErasureError::InvalidTarget` ist belegt; sauberer ist eine neue Variante am Ende des Enums (`#[non_exhaustive]` erlaubt das) mit einem `PendingListDefect`-Code statt freiem Text.
3. `From<ErasureError> for ContextraError` (Z. 783–788) so lassen, bis `ContextraError::ErasureIo { stage, os_errno }` existiert — das ist Arbeit in `contextra-types` (`B-101`); danach projiziert `IoStage` verlustfrei statt über `Storage(String)`.

**Roter Test zuerst.** `pending_io_fehler_traegt_stufe_und_errno`: über `CrashVfs` ein `ENOSPC` beim Schreiben der Liste erzwingen und prüfen, dass der Fehler `IoStage { stage: Rewrite, os_errno: Some(28) }` ist, nicht `Io(_)`.

**Abnahme.** `cargo test -p contextra-store --features fault-injection --test fault --locked` grün; kein `ErasureError::Io(` mehr in `erasure/pending.rs`; `scale-100k` meldet im Abbruchfall Stufe und `errno`.

**Fallstricke.** Keine Pfadnamen und keine Schlüsselbytes in den Fehler (`R-6`, 0 PII). `ErasureError::Io` nicht entfernen, solange andere Module es nutzen — erst ergänzen, dann umstellen (`D-194`).

### `B-55c` — Löschpfad und I/O-Fehler härten (Befund-Korrekturen der Abnahme)

**Befund (am Code belegt, Deep-Research-Audit, Stand `b8a03fcca`).**
1. `erasure/mod.rs:297` `quarantine_first_seen` liegt nur im RAM und nutzt `clock.now_unix_nanos()` (Z. 1922, 1942); die Frist startet nach Neustart neu.
2. `erasure/mod.rs:1877–1912` `discard_quarantine` loggt einen `sync_dir`-Fehler nur (`tracing::warn!`) und meldet `Ok`; `scan_and_prune_quarantine` (Z. 1915–1957) ruft nach `remove_file` kein `sync_dir` auf.
3. `io_seam/real_fs.rs:96–104` `write_atomic_with` und `io_seam.rs:85–93` `copy_durable_blocking` geben nach erfolgreichem `rename` einen `sync_dir`-Fehler undifferenziert zurück (Aufrufer kann „Datei ersetzt, Namensdauer unbekannt“ nicht erkennen).
4. `erasure/pending.rs:308–337`: Nach `retry_limit` wird nur geloggt, `notify_one()` feuert unbegrenzt ohne Backoff weiter.
5. `lsm/recovery.rs:117–119` `remove_stale_wal_segments`: `sync_dir`-Fehler nur `warn!`, kein Zähler im `OpenReport`.
6. `io_seam/append_file.rs:120–126` `rollback_error` und `:110–118` `truncate_durable` vergiften den Dateideskriptor nur bei Fehlschlag von `set_len`/`sync_data`; nach einem `EIO` kann ein später erfolgreiches `sync_data` Schreibfehler verdecken (fsyncgate).
7. `lsm/recovery.rs:306–309`: Eltern-`sync_dir` existiert, aber nicht für von `create_dir_all` neu angelegte Zwischenverzeichnisse; bei relativen Pfaden ist `parent()` `Some("")` statt `"."`.

**Ziel.** Kein Erfolg vor Dauerhaftigkeit: Fehler beim Namenssync sind sichtbar (Zähler, Fehlerklasse), Fristen überleben den Neustart, Retries haben Backoff und Obergrenze.

**Umsetzung.** (1) Quarantäne-Erstzeitpunkt dauerhaft ablegen (BootClock-fähig) oder konservativ beim Start neu setzen und dokumentieren. (2) `sync_dir` nach `remove_file` und Fehler fail-closed (`Quarantäne bleibt`, Zähler). (3) Eigene Ergebnisklasse „ersetzt, Sync offen“. (4) Exponentielles Backoff, Obergrenze. (5) Zähler im `OpenReport` (nur Ende anhängen). (6) Deskriptor nach `EIO` sofort vergiften. (7) Zwischenverzeichnisse bis zur Wurzel syncen, `parent_dir` normalisieren.

**Stand 2026-12-19 (Code geprüft).** Umgesetzt im Arbeitsbaum: Punkt 2 (`discard_quarantine` liefert `Err`, `scan_and_prune_quarantine` synct je Verzeichnis nach `remove_file`), Punkt 3 (`real_fs.rs` nennt „ersetzt, Sync offen“ im Fehlertext; eigene Fehlerklasse fehlt noch), Punkt 4 teilweise (`pending.rs` zählt nur bestätigte Einträge, Backoff fehlt), Punkt 6 (`rollback_error` vergiftet außer bei `NoSpace`). Offen: Punkt 1 (Frist dauerhaft), 5 (Zähler `OpenReport`), 7 (Zwischenverzeichnisse), Backoff aus 4, `tmpfs` weiter als `Local` zugelassen (nur Warnung), `SysFsClass::OverlayFs` nicht als eigene Klasse. Rote Tests je Punkt fehlen noch. `B-548` ist im Arbeitsbaum behoben (`reserve.rs` über `sync_written`), Gate-Lauf steht aus.

**Roter Test zuerst.** Je Punkt ein `CrashVfs`-Test mit injiziertem `sync_dir`-Fehler (`--features fault-injection`).

**Abnahme.** `cargo test -p contextra-store --features fault-injection --test fault --locked` grün, Zero-Panic-Clippy grün. Nur Format 8, kein Vorgriff auf Format 9; Grundlage der Format-9S-Gegenstücke ist `D-209`.

**Fallstricke.** Punkt 6 prüfen, ob ein Poisonen zusätzliche Fehlerpfade im `CommitHandle` erzeugt. Zahlen des Audits (`N-01`: 77.596 / 311.068 / 1.244.956 Schlüssel je KeyRun, 64 B je Eintrag) gelten für 9S und sind in `B-543` zu übernehmen, nicht hier.

## Wissen für Änderungen

Alles Folgende beschreibt den **alten Kern** (Format 8) und entfällt mit `B-537`.

**Stromausfall-Gate (`D-183`)**

- Jede Änderung an WAL oder Recovery: `p6_ci_*`, vor einer Freigabe zusätzlich `p6_full_*`, je Variante einzeln (`-- --ignored p6_full_single_op`). Laufzeit 1 bis 3 Minuten, `aead` rund 10 Minuten wegen der Schlüsselableitung je Öffnen.

**Platzreserve (`D-98`, `D-176`)**

- `LsmConfig::erase_reserve_bytes` ist Default `0` (aus). Nur `ContextraBuilder::with_erase_reserve(true)` schaltet 128 MiB ein; die CLI (`commands.rs`, `mcp.rs`) tut das. Neue Einstiegspunkte des Produkt-Binarys müssen es ebenfalls aufrufen. Tests setzen kleine Werte (`wal_reserve.rs`: 4 KiB).
- Der Writer-Aktor sichert den Platz **vor** `admit_request` (`ensure_wal_space`): So gibt es bei ENOSPC nichts zurückzurollen und die Absage `Rejected(ReadOnlyDegraded)` ist wahr. Nicht hinter die Zulassung verschieben.
- `prepare_segment_rotation` behält ein vorgefülltes Segment ohne Header bei. Sonst bliebe ein unbeschriebenes, nicht letztes Segment zurück, das die Recovery als Korruption wertet.
- `RESERVE` wird über `AppendFile` geschrieben (`D-109`: kein `sync_all` außerhalb `contextra-sys`). Flush-/Compaction-ENOSPC und WAL-ENOSPC geben sie frei; `run_space_recovery` legt sie vor dem Aufheben von `ReadOnlyDegraded` neu an.
- Bekannte Grenze: ENOSPC beim Überschreiben bereits belegter Blöcke (Copy-on-Write-Dateisysteme) vergiftet weiter (`Poisoned`, ehrlich dokumentiert).
- **Ungeprüft:** echte volle Platte (Tests simulieren über `CrashVfs` und einen Wrapper), Windows/macOS, `E2E-0`…`E2E-3` mit eingeschalteter Reserve (gehört zu `B-33`).

**Quellendatensatz und versiegelte SST-Metadaten (`D-158`, `D-175`)**

- **Format 7 → 8:** Katalog-Snapshot `ACT6` → `ACT7` (je Quelle Zustand `Active | Retired | Purged`, Generation, Slots); SST-Index und Bloom bei aktiver Verschlüsselung in `CSB1`-Hülle (`BlobClass::SstIndex`/`SstBloom`, Trailer bleibt V5); Text-Codec `format8` (`B-03`). Format-7-Bestände werden mit `UnsupportedStoreVersion` abgelehnt. Format 8 wird nicht mehr geändert; es folgt Format 9.
- **API:** `LsmStorage::source_record` und `mark_source_purged` (`crates/contextra-store/src/lsm/engine.rs`). Der Zustand wird beim WAL-Replay aus `PutManifest`/`KvDelete` neu aufgebaut; `Retired` behält die Slots. `erase` in `contextra-engine` nutzt beides (`6d0283b73`).
- **Grenze:** `source_record` kennt nur die Slots einer Generation. Nach `compact_collection` fehlen die der alten, deren Datensätze aber auf der Platte bleiben (`D-197`).
- **Fail-safe-Grenze:** `Purged` wird erst mit dem nächsten Snapshot dauerhaft; nach einem Absturz davor erscheint die Quelle wieder als `Retired` (erneutes `erase` ist idempotent). Eine WAL-feste Markierung bräuchte ein neues `WalOp` in `contextra-ports` (Haltepunkt).
- **Fixtures:** Die SST-Dateischlüssel werden aus dem **Dateinamen** abgeleitet. `sst_mfsx_v5_sealed.sst` muss beim Lesen unter genau diesem Namen liegen. Neue Golden-Fixtures brauchen eine Zeile in `tests/fixtures/golden/CHECKSUMS.blake3` (sortiert nach Name).
- **Ungeprüft:** Messung der Auswirkung auf Bereichs-Pruning/Bloom-Pfad (Index und Bloom werden einmal beim `open` entschlüsselt); Nebenläufigkeitstests 20× wiederholt; Windows.

- 2026-12-18 `scale-100k` Erase: Ersatz-SSTable-Name wuchs je Purge um `.erase.NNNNNN.sst` bis `ENAMETOOLONG` (Fehlertext war durch `From<ErasureError>` verloren und trägt jetzt die Ursache). `erase_replacement_name` hält den Namen beschränkt, Kollision per `io.exists`. Verifiziert: scale-100k 2000 Docs inkl. Erase/Reopen; 10000/30000 ungemessen.
