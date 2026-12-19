# Backlog: `contextra-ports`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-ports --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-ports`).
- **Änderungen wirken auf:** `store`, `engine`, `vector`, `text`, `crypto`, `infer-http`, `mcp`, Fassade.
- **Neue Kennungen:** `B-150` bis `B-199`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-150` | P2 | Veraltete SSI-Dokukommentare in `src/storage.rs` (Zeilen 64–105) bereinigen (`TxBuffer`/SSI gestrichen, `D-201`) und `Vfs` um `open_direct` / `fadvise_dontneed` / `fadvise_random` / `RWF_DONTCACHE`-Hinweis erweitern. | — | `D-196`, `D-201`, `D-207`, `D-208` | Umgesetzt, ungetestet (siehe Übergabe) |
| `B-151` | P3 | `BootClock` um `boot_uuid() -> Option<[u8; 16]>` erweitern (`CLOCK_BOOTTIME` + `/proc/sys/kernel/random/boot_id` für `boot_epoch`-Persistierung im Superblock). | — | `D-202` | Soll |
| `B-53b` | P4 | `API.md` ist veraltet: neu schreiben oder entfernen. | — | `D-119` | Statisch geprüft |
| `B-152` | P1 | Neue synchrone Ports `KvRead`, `KvCursor`, `CommitSink` (+ `CommitHandle`), `IndexCache`, `BackupSource`, `Vfs9`; `CommitApplier` um `apply_view(&DurableView)` mit geliehenen Werten **ergänzen** (`apply_batch` bleibt bis `B-153`); `Vfs` um `fs_class` erweitern (`preallocate` existiert bereits auf `VfsFile`). Nur ergänzen, nichts entfernen. Verträge: `SPEC` §5.9, `D-207` Abschnitte 3.2 und 3.3. | `B-103`, `B-539` (Neubau) | `D-207`, `D-209` | Soll |
| `B-153` | P2 | `StorageEngine`, `KvPair`, `MAX_SCAN_MERGE_ACCUMULATOR`, `FrozenViews` und `FrozenCollectionView` entfernen, sobald kein Aufrufer mehr existiert. | `B-537`, `B-452` | `D-194`, `D-207` | Soll |

## Spezifikationen

### `B-150`: `Vfs`-I/O-Erweiterungen & SSI-Bereinigung

- **Übergabe (Stand 2026-12-19, nicht committet).** Im Arbeitsbaum liegen `src/vfs.rs` (Defaults `open_direct` → `Io(Unsupported)`, `advise_dontneed`, `advise_random` als No-Op, Weiterleitung in `impl Vfs for Arc<T>`), `src/storage.rs` (SSI-/`ReadSet`-Kommentare ersetzt; die `*_tracked`-Methoden und `supports_ssi_tracking` bleiben bis `B-153`, weil `engine` und `testkit` sie aufrufen) und neu `tests/vfs_io_hinweise.rs` (noch nicht per `git add`).
- **Offen für den Nachfolger:** (1) Roten Test zeigen: Defaults kurz auskommentieren, `tools/cc/iso.sh cargo test -p contextra-ports --locked --test vfs_io_hinweise`, zurücksetzen. (2) `cargo test -p contextra-ports`, `cargo test -p contextra-arch-tests`, beide Clippy-Läufe. (3) Bei grün: `git add crates/contextra-ports/tests/vfs_io_hinweise.rs`, committen, diesen Eintrag samt Tabellenzeile entfernen. Bisher lief nichts, weil `iso.sh` wegen zu wenig freiem Speicher (< 2500 MiB) nicht startete.
- **Nicht in `B-150`:** Implementierung der Methoden in `contextra-store` (eigener Auftrag).

- **Zieldateien:** `src/vfs.rs` (bzw. `Vfs`-Trait), `src/storage.rs`.
- **Umsetzung:**
  1. `Vfs` erhält optionale Standard-Methoden `open_direct(&self, path: &Path) -> Result<Box<dyn VfsFile>>` (Default: `Unsupported` / Fallback-Signal) sowie `advise_dontneed(&self, file: &dyn VfsFile, offset: u64, len: u64)` und `advise_random(&self, file: &dyn VfsFile)` (No-Op im Test-VFS).
  2. Alle Verweise auf `TxBuffer`, `ReadSet` und Write-Skew-SSI in `src/storage.rs` entfernen.
- **Nicht tun:** Kein `tokio` in `contextra-ports` aufnehmen (`INV-LAYER-2`).

### `B-152`: Synchrone Ports des Zielkerns (`SPEC` §5.9 ist verbindlich)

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

- **Zweck.** Der Superblock führt eine Boot-Kennung, um nach einem Absturz einen Neustart von einer fortgesetzten Sitzung zu unterscheiden (`SPEC` §5.3). Ohne sie ist `boot_epoch` nicht überprüfbar.
- **Umsetzung.** `fn boot_uuid(&self) -> Option<[u8; 16]>` als Default-Methode mit `None`. Die Linux-Umsetzung liest `/proc/sys/kernel/random/boot_id` — das gehört nach `contextra-sys`, nicht hierher (Ring 0 bleibt I/O-frei). `None` ist kein Fehler: Auf Plattformen ohne Boot-Kennung fällt die Prüfung auf `CLOCK_BOOTTIME`-Monotonie zurück.
- **Fallstrick.** `/proc` ist in Containern nicht zwingend vorhanden; ein fehlender Pfad liefert `None` und führt **nicht** zum Abbruch des Öffnens.

### `B-53b`: `API.md`

- Veraltet. Entfernen und auf Rustdoc verweisen (`D-119`), wie `B-53a`/`B-53h`.

### `B-153`: Alte Ports entfernen (wartet auf `B-537`, `B-452`)

- Betrifft `StorageEngine` (**27** Methoden, alle mit `BoxFuture`, `src/storage.rs`), `KvPair`, `MAX_SCAN_MERGE_ACCUMULATOR`, `FrozenViews`, `FrozenCollectionView`.
- **Reihenfolge.** Erst entfernen, wenn `rg 'StorageEngine' crates/ --glob '*.rs'` außerhalb dieses Crates 0 Treffer liefert. Vorher ist das Entfernen ein Bruch, kein Aufräumen.

## Wissen für Änderungen

- Das Crate bleibt frei von `tokio` (`INV-LAYER-2`). Die Tokio-Umsetzung eines Ports gehört in `contextra-engine` oder `contextra`.
- `LayerWitness` wird ausschließlich über `ScanSession::finish` erzeugt (`INV-WITNESS-MINT-1`); niemals `Default`, `Deserialize` oder öffentlichen Konstruktor hinzufügen.
