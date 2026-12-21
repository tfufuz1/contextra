# Backlog: `contextra-ports`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-ports --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-ports`).
- **Änderungen wirken auf:** `store`, `engine`, `vector`, `text`, `crypto`, `infer-http`, `mcp`, Fassade.
- **Neue Kennungen:** `B-150` bis `B-199`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-150` | P2 | Veraltete SSI-Dokukommentare in `src/storage.rs` (Zeilen 64–105) bereinigen (`TxBuffer`/SSI gestrichen, `D-201`) und `Vfs` um `open_direct` / `fadvise_dontneed` / `fadvise_random` / `RWF_DONTCACHE`-Hinweis erweitern (FB-15: Cargo zuletzt durch `iso.sh`-RAM-Schranke blockiert). | — | `D-196`, `D-201`, `D-207`, `D-208` | Statisch geprüft |
| `B-151` | P3 | `BootClock` um `boot_uuid() -> Option<[u8; 16]>` erweitern (`CLOCK_BOOTTIME` + `/proc/sys/kernel/random/boot_id` für `boot_epoch`-Persistierung im Superblock). Default + `Arc<T>`-Weiterleitung + Unit-Tests umgesetzt; Cargo-Verifikation offen (`iso.sh` Exit 75). | — | `D-202` | Statisch geprüft |
| `B-152` | P1 | Neue synchrone Ports für `Single-Truth-8R` (Phase 3 `WS-5` `C5.2`, `D-211`): **Teil A umgesetzt** (`KvRead`, `KvCursor`, `IndexCache`, `IndexCacheMeta`, `Vfs::fs_class`, `DurableView`, `CommitApplier::apply_view`, Tests in `tests/port_vertraege.rs`; Cargo-Verifikation offen wegen `iso.sh` Exit 75). **Teil B offen** (`CommitSink` + `CommitHandle`, wartet auf `enum CommitLane` in `contextra-types`, `B-103`). `Vfs9` bewusst nicht angelegt (Widerspruch `SPEC.md:128` ↔ `SPEC-IMPL-8R.md §8.4`). | `B-103` (`CommitLane` für Teil B) | `D-207`, `D-209`, `D-211` | Statisch geprüft |
| `B-153` | P2 | `StorageEngine` (27 `BoxFuture`-Methoden), `KvPair`, `MAX_SCAN_MERGE_ACCUMULATOR`, `FrozenViews` und `FrozenCollectionView` entfernen, sobald kein Aufrufer mehr existiert (`Single-Truth-8R` Phase 3 `C5.4`). | `B-537` | `D-194`, `D-207`, `D-211` | Soll |

## Spezifikationen

### `B-150`: `Vfs`-I/O-Erweiterungen & SSI-Bereinigung

- **Übergabe (Stand 2026-12-21).** Alle Code-Änderungen (`src/vfs.rs:230,241,245`, Weiterleitung `src/vfs.rs:460-469`, `src/storage.rs:67,102`, `tests/vfs_io_hinweise.rs`) liegen bereits getrackt im Repository. Die `*_tracked`-Methoden und `supports_ssi_tracking` bleiben bis `B-153`.
- **Offen für den Nachfolger:** (1) Roten Test zeigen (`open_direct`-Default kurz auskommentieren, `tools/cc/iso.sh cargo test -p contextra-ports --locked --test vfs_io_hinweise`, zurücksetzen). (2) `cargo test -p contextra-ports --locked`, `cargo test -p contextra-arch-tests --locked`, beide Clippy-Läufe. (3) Bei grün diesen Eintrag samt Tabellenzeile entfernen. **Blocker:** `tools/cc/iso.sh` verweigerte jeden Cargo-Lauf mit Exit 75 (`nur 1075–1093 MiB verfügbar (< 2500)`).
- **Nicht in `B-150`:** Implementierung der Methoden in `contextra-store` (eigener Auftrag).

- **Zieldateien:** `src/vfs.rs` (bzw. `Vfs`-Trait), `src/storage.rs`.
- **Umsetzung:**
  1. `Vfs` erhält optionale Standard-Methoden `open_direct(&self, path: &Path) -> Result<Box<dyn VfsFile>>` (Default: `Unsupported` / Fallback-Signal) sowie `advise_dontneed(&self, file: &dyn VfsFile, offset: u64, len: u64)` und `advise_random(&self, file: &dyn VfsFile)` (No-Op im Test-VFS).
  2. Alle Verweise auf `TxBuffer`, `ReadSet` und Write-Skew-SSI in `src/storage.rs` entfernen.
- **Nicht tun:** Kein `tokio` in `contextra-ports` aufnehmen (`INV-LAYER-2`).

### `B-152`: Synchrone Ports des Zielkerns (`SPEC` §5.9 ist verbindlich)

- **Übergabe (Stand 2026-12-21, Teil A umgesetzt, nicht durch Cargo geprüft).**
  - Neu: `src/kv_read.rs` (`KvRead`, `KvCursor`, `impl<T: KvRead + ?Sized> KvRead for Arc<T>` — `advance(&mut self) -> Result<Option<(&[u8], &[u8])>>` identisch zu `BorrowingScan::advance` in `contextra-store/src/lsm/scan.rs:336`).
  - Neu: `src/index_cache.rs` (`IndexCache`, `IndexCacheMeta`, `impl<T: IndexCache + ?Sized> IndexCache for Arc<T>`, fail-soft `Ok(None)` bei fehlender/defekter/veralteter Datei).
  - Ergänzt: `Vfs::fs_class(&self, _path: &Path) -> Result<FsClass>` (Default `Ok(FsClass::Unknown)`, Weiterleitung in `Arc<T>`) in `src/vfs.rs`; `DurableView<'a>` und `CommitApplier::apply_view` (Default delegiert an `apply_batch`) in `src/commit_applier.rs`; Re-Exports und `dyn_safety`-Assertions in `src/lib.rs`; Tests in `tests/port_vertraege.rs`.
  - **Übersprungen (Teil B):** `CommitSink` / `CommitHandle` nicht umgesetzt, weil `enum CommitLane` in `crates/contextra-types/src` noch fehlt (`grep` → 0 Treffer).
  - **Nicht angelegt:** `Vfs9` (Widerspruch `docs/SPEC.md:128` nennt `Vfs9`, `docs/SPEC-IMPL-8R.md §8.4` nennt nur `Vfs::fs_class`).
  - **Offen:** Sobald `MemAvailable >= 2500 MiB`, alle 4 Abnahme-Befehle über `tools/cc/iso.sh` ausführen; danach Teil B nach Umsetzung von `CommitLane` in `contextra-types` (`B-103`).

- **Kanonische Verträge.** `SPEC` §5.9 und `D-207` Abschnitte 3.2/3.3. Die frühere Fassung dieses Eintrags nannte nur `D-207` und blieb damit hinter dem Commit-Vertrag zurück; maßgeblich ist jetzt:
  - `KvRead` (synchron: `seq`, `get`, `get_many_sorted` mit **Aufrufer-Puffer**, `cursor`), `KvCursor` (`advance`, `seek`).
  - `CommitSink::submit_opaque(lane, ops) -> Result<Box<dyn CommitHandle>>` — **nicht-blockierend**. `CommitHandle` trägt `wait`, `wait_timeout` und `poll_seq`. Eine blockierende Bequemlichkeitsform (`commit_opaque_blocking`) ist als Default-Methode zulässig, aber auf Verwaltungs- und CLI-Pfade beschränkt.
  - `IndexCache` (Persistenz ableitbarer Schichten mit `covered_seq` + `fingerprint`), `BackupSource`, `Vfs9`.
- **Befund zum Ist-Stand (statisch geprüft).**
  - `CommitApplier::apply_batch(&DurableBatch)` existiert bereits (`src/commit_applier.rs:375-379`); `DurableBatch` (Z. 237-243) führt `ops: Vec<WalOp>` — also **besitzende** Werte. Die verlangte Form mit geliehenen Werten ist daher keine Ergänzung an derselben Methode, sondern eine **zweite** Methode `apply_view(&DurableView<'_>)`. Der Eintrag forderte „nur ergänzen, nichts entfernen" und zugleich eine geänderte Signatur — das war in sich widersprüchlich und ist hiermit aufgelöst: `apply_batch` bleibt, bis `B-153` den alten Kern entfernt.
  - `VfsFile::preallocate(offset, len)` existiert bereits als Default-Methode (`src/vfs.rs:174`). Offen ist nur `fs_class` — im Crate nicht vorhanden.
- **Umsetzung.** Die neuen Traits in eigenen Modulen anlegen, nichts an bestehenden Traits ändern. `Vfs` erhält `fs_class(&self, path: &Path) -> Result<FsClass>`; `FsClass` existiert bereits in `contextra-types` (`src/error.rs` ab Z. 246) und wird **nicht** zweitdefiniert (`R-14`).
- **Roter Test zuerst.** Ein Konformanztest in `contextra-testkit`, der gegen jeden `CommitSink` prüft: `submit_opaque` kehrt zurück, **bevor** die Dauerhaftigkeit feststeht (messbar über ein verzögertes Test-VFS), und `poll_seq` liefert vorher `None`. Vor der Umsetzung rot.
- **Abnahme.** `contextra-ports` bleibt frei von `tokio` (`INV-LAYER-2`, Gate in `tests/arch`); kein `async fn` und kein `BoxFuture` in den neuen Traits; `cargo test -p contextra-ports --locked` grün.
- **Fallstricke.** `Box<dyn CommitHandle>` statt eines zugeordneten Typs ist Absicht: `CommitSink` muss objektsicher bleiben, weil Ring 3 ihn als `Arc<dyn CommitSink>` hält. `wait(self: Box<Self>)` verbraucht das Handle, damit ein Ticket nicht zweimal abgewartet wird.

### `B-151`: `BootClock::boot_uuid`

- **Übergabe (Stand 2026-12-21, umgesetzt, nicht durch Cargo geprüft).** Default-Methode `fn boot_uuid(&self) -> Option<[u8; 16]> { None }` und `impl<T: BootClock + ?Sized> BootClock for Arc<T>` in `src/clock.rs` ergänzt; Unit-Tests `process_boot_clock_liefert_none` (erweitert) und `arc_boot_clock_leitet_boot_uuid_weiter` hinzugefügt. **Offen:** Cargo-Abnahme über `tools/cc/iso.sh` nachholen, sobald `MemAvailable >= 2500 MiB`.

- **Zweck.** Der Superblock führt eine Boot-Kennung, um nach einem Absturz einen Neustart von einer fortgesetzten Sitzung zu unterscheiden (`SPEC` §5.3). Ohne sie ist `boot_epoch` nicht überprüfbar.
- **Umsetzung.** `fn boot_uuid(&self) -> Option<[u8; 16]>` als Default-Methode mit `None`. Die Linux-Umsetzung liest `/proc/sys/kernel/random/boot_id` — das gehört nach `contextra-sys`, nicht hierher (Ring 0 bleibt I/O-frei). `None` ist kein Fehler: Auf Plattformen ohne Boot-Kennung fällt die Prüfung auf `CLOCK_BOOTTIME`-Monotonie zurück.
- **Fallstrick.** `/proc` ist in Containern nicht zwingend vorhanden; ein fehlender Pfad liefert `None` und führt **nicht** zum Abbruch des Öffnens.

### `B-153`: Alte Ports entfernen (wartet auf `B-537`, `B-452`)

- Betrifft `StorageEngine` (**27** Methoden, alle mit `BoxFuture`, `src/storage.rs`), `KvPair`, `MAX_SCAN_MERGE_ACCUMULATOR`, `FrozenViews`, `FrozenCollectionView`.
- **Reihenfolge.** Erst entfernen, wenn `rg 'StorageEngine' crates/ --glob '*.rs'` außerhalb dieses Crates 0 Treffer liefert. Vorher ist das Entfernen ein Bruch, kein Aufräumen.

## Wissen für Änderungen

- Das Crate bleibt frei von `tokio` (`INV-LAYER-2`). Die Tokio-Umsetzung eines Ports gehört in `contextra-engine` oder `contextra`.
- `LayerWitness` wird ausschließlich über `ScanSession::finish` erzeugt (`INV-WITNESS-MINT-1`); niemals `Default`, `Deserialize` oder öffentlichen Konstruktor hinzufügen.
