# Backlog: `contextra-store`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-store --locked --test core -- <filter>`, danach `cargo clippy` nur für dieses Crate (`-p contextra-store`).
- **Änderungen wirken auf:** `engine`, Fassade, `bench`.
- **Neue Kennungen:** `B-500` bis `B-549`.

## Richtung (`D-207`)

Der heutige Kern wird zuerst abgenommen (`B-539`, [`D-207`](../../docs/entscheidungen/D-207-store-kern.md) Abschnitt 1.5). Besteht er, wird er gehärtet, und `B-527`, `B-529` bis `B-538` entfallen. Führt die Abnahme zum Neubau, wächst der neue Kern hinter dem Feature `kern9` (Vorgabe aus) neben dem alten.

**Bis dahin entsteht kein Code für Format 9.** Im heutigen Kern sind Befund-Korrekturen der Abnahme sowie formatunabhängige Spur-A-Korrekturen (`D-208`: `B-546`, `B-547`, `B-549`) erlaubt, keine neuen Fachfunktionen und keine Format-9-Vorgriffe.

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-542` | P0 | Rest: Miri-Dauer SB/TB `--lib` messen (< 3 min). Eigene Module (`sstable`, `compaction`, `memtable`, `io_seam`) sind markiert, `miri_`-Tests (3) laufen grün. Noch ohne Miri-Markierung (`#[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]`), da fremdes Eigentum: Tests mit `TempDir`/`LsmStorage` in `src/lsm/**`, `wal`, `manifest`, `txn`, `erasure`; dort hängt `--lib` weiter. | — | `D-208` | Statisch geprüft |
| `B-546` | P1 | `SstableReader` (`src/sstable/reader.rs`) an echtes `O_DIRECT` (beendet Double Buffering), Linux-6.14-`RWF_DONTCACHE` für Streaming/Compaction und QD4-Batch-Prefetch für Top-`3·k`-Rerank anschließen. | — | `D-196`, `D-208` | Statisch geprüft |
| `B-549` | P1 | Zero-Copy-`BorrowingCursor` für Format 8 (`src/sstable/cursor.rs`, `advance() -> Result<Option<(&[u8], &[u8])>>`, exponentielles Auto-Readahead `8→256 KiB`, Prefix-Kompression `restart_interval = 16`): beseitigt `Vec<KvPair>`-Allokation (Ziel Range-Scan `≤ 80 µs`, 0 Allocs). | — | `D-208` | Soll |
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
| `B-543` | P1 | **Welle 0 (`D-209`):** Prüfsummen-Entlastung des Commit-Threads im Codec: `X`-Seed ohne Offset (`store_id ‖ segment_id`), `K` über `frame[0..64] ‖ X_1 ‖ … ‖ X_r` statt über die Rumpfbytes. Golden-Fixtures **vor** der Erzeugung auf die neue Herleitung ziehen; Negativ-Fixtures „alter Seed“ und „alte Kette“ mit erwartetem `ChecksumMismatch`. `EXP-2` führt den Prüfsummen-Anteil an der Commit-Latenz als eigene Messgröße. | `B-527`, `B-539` (Neubau) | `D-207`, `D-209` | Soll |
| `B-544` | P1 | **Welle 0 (`D-209`):** `ProfileId` (`From<DeploymentProfile>` / `TryFrom<u32>`) für `store.sb` Offset 12 — nie `as u32`, weil `DeploymentProfile` heute mit `Standard` beginnt (`contextra-types/src/profile.rs:5-13`) und `Micro` jede implizite Diskriminante verschiebt. Golden-Test `sb_profile_id_roundtrip` (alle vier Werte, `0` und `>= 5` → `UnsupportedProfile`). | `B-527`, `B-539` (Neubau) | `D-209` | Soll |
| `B-545` | P2 | Fehlerkontext im Löschpfad: `erasure/pending.rs:57,62,67` verliert die Ursache über `ErasureError::Io(e.to_string())`, `pending.rs:140-169` kodiert neun Befunde als freien Text. Auf `ContextraError::ErasureIo { stage, os_errno }` umstellen (`S-13`, `P08`; formatunabhängig, gilt für beide Kerne). | — | `D-203`, `D-208`, `D-209` | Statisch geprüft |
| `B-50c` | P2 | Test auf einem echten, kleinen, vollen `ext4`: Lesen und Löschen gehen, danach nimmt der Store wieder Schreibvorgänge an (RT-03; gilt für den nach `B-539` gewählten Kern). | `B-539` | `D-192`, `D-207` | Soll |
| `B-536` | P2 | **Welle 3:** Index-Cache: Dateien der Art 4 mit `covered_seq` und `fingerprint`, Umsetzung des Ports `IndexCache`, Öffnen trotz fehlender oder defekter Datei. | `B-152`, `B-532` | `D-184`, `D-207` | Soll |
| `B-537` | P2 | **Welle 3:** Umschalten, dann alten Kern, `StorageEngine`-Umsetzung, Feature `kern9` sowie `ahash`, `rand` und `tokio` entfernen. Im selben Commit `capabilities.toml`, `deny.toml`, `docs_consistency` (K8), `erasure_gates` und Workspace-Karte nachziehen. | `B-535`, `B-536`, `B-713` | `D-194`, `D-207` | Soll |
| `B-40` | P2 | Dauerlauf auf dem Kern, der nach `B-539` bleibt (bei Neubau nach `B-537`): 100.000 Dokumente, öffnen, `doctor`, zehnmal ohne Befund; `dm-log-writes`; 1.000 harte Stromtrennungen für die Feldfreigabe. | `B-539` | `D-195`, `D-207` | Soll |
| `B-538` | P3 | Latest-Value-Register: letzter Wert je Register ohne Verlauf, Teil des Checkpoints, Lesen ohne Plattenzugriff. | `B-532` | `D-207` | Soll |
| `B-53h` | P4 | `API.md` ist veraltet: entfernen und auf Rustdoc verweisen, sobald der neue Kern aktiv ist. | `B-537` | `D-119` | Statisch geprüft |
| `B-548` | P1 | `D-109`-Gate rot: `lsm/reserve.rs:82` ruft `file.sync_all()` außerhalb `contextra-sys` (`arch d109_kein_sync_all_ausserhalb_sys`). Roter Test: `cargo test -p contextra-arch-tests --test arch d109`. Fix: Sync über einen Port in `contextra-sys` bzw. `AppendFile` führen, Gate nicht lockern. | — | `D-109`, `B-540` | Verifiziert |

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
