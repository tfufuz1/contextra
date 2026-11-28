---
title: "Status: Store"
kind: status
status: informativ
---

# Status Store

Normtext: [invariants.md](../spec/store/invariants.md).

### 6.2 Befundstatus am HEAD

| ID | Sev | Befund | HEAD | Beleg / Folge |
| --- | --- | --- | --- | --- |
| FND-STO-04 | P0 | Fehler nach `rename` hinterlässt toten Handle | PA | `poisoned` in `manifest/rollover.rs`; Reihenfolge FND-STO-04 |
| FND-STO-06 | P1 | `load` maskiert I/O-Fehler als „leer“ | PA | FND-STO-06 |
| FND-STO-09 | P1 | `fsync` unter `sstables.write()` | PA | FND-STO-09 |


Schwere: **P0** = Datenverlust/Unrecoverability möglich, **P1** = Korrektheit/Latenz/Testbarkeit, **P2** = Wartbarkeit.

| --- | --- | --- | --- |
| FND-STO-01 | P0 | **Rollover verliert `WalCheckpoint` und Dead-Records.** Der Aufrufer übergibt nur `ManifestEntry::Add` aus `sstables`. Nach dem ersten Rollover liefert `extract_high_water_mark` `None`; die Erkennung von WAL-Truncation (`verify_wal_chain_completeness`) wird damit beim nächsten Start ausgehebelt. `Remove`-Spuren gehen ebenfalls verloren: tote SST-Dateien nach einem Crash zwischen `Replace` und Datei-Löschung werden nicht mehr als „dead“ erkannt, sondern nur noch als „unmanifested“ gewarnt (Leck). | `compaction/engine.rs` (Block „current\_live\_entries“, `maybe_rollover`), `manifest/core.rs` `extract_high_water_mark`, `lsm/recovery.rs` HWM-Block |
| FND-STO-03 | P0/P1 | **VFS-Umgehung.** `wal/*` hat 0 Referenzen auf `vfs`/`StoreIo` und nutzt `tokio::fs` (46 Stellen); `manifest/core.rs` ebenso; `rollover.rs` nutzt `StoreIo::default()` (Real-FS) auch wenn `LsmConfig.vfs` gesetzt ist. SSTables und Erasure-Journal laufen dagegen über `Vfs`. Folge: `CrashVfs`/Fault-VFS decken WAL und Manifest nicht ab; Tests dafür sind auf globale `FAIL_*`-Statics und String-Matching angewiesen (FND-STO-08). | `wal/mod.rs` `pub(crate) mod fs { pub use tokio::fs::* }`, `manifest/core.rs`, `manifest/rollover.rs` | **Stand am Klon (Rev. 3):** `wal/file.rs` läuft inzwischen über `VfsFile`, `manifest/` über `StoreIo`; verbleibend sind die in [findings-store.md](findings-store.md) FND-STO-03 genannten Produktivstellen (FND-STO-03), die Zahl „46 Stellen“ ist überholt.
| FND-STO-04 | P0 | **Rollover: Fehler nach `rename` hinterlässt toten Handle.** Schlägt `sync_dir` oder das Wieder-Öffnen nach dem `rename` fehl, bleibt `self.file` auf der unlinked alten Inode. Das Cleanup löscht nur die (nicht mehr existente) tmp-Datei. Folgende Appends werden gefsynct, aber in eine verwaiste Datei geschrieben und gehen beim Neustart verloren. Das Manifest wird nicht vergiftet. | `manifest/rollover.rs` (`rollover_res`-Block) |
| FND-STO-05 | P0 | **Append ohne Torn-Frame-Schutz.** Nur ein `sync_all`-Fehler vergiftet. Schlägt `write_all`/`flush` nach Teilschreibung fehl (z. B. ENOSPC), bleibt ein halber Frame mitten in der Datei; der nächste erfolgreiche Append hängt dahinter. `load` meldet das als Mid-File-Korruption (`Err`), der Store lässt sich nicht mehr öffnen. Zusätzlich ist ein `append_batch` nicht atomar (mehrere Frames). | `manifest/core.rs` `append_batch`, `load` |
| FND-STO-06 | P1 | **`load` maskiert I/O-Fehler als „leer“.** `try_exists(..).unwrap_or(false)` bildet z. B. `EACCES` auf „kein Manifest“ ab. Folge in Kombination mit FND-STO-07: alle SSTables erscheinen als Orphans. Außerdem: Header-Erkennung bei Dateien mit 1–4 Bytes (Crash zwischen `create_new` und Header-Write) und bei vorhandener 0-Byte-Datei (`open` schreibt Header nur bei `create_new`) führt zu gemischten Formaten bzw. fehlerhaftem Parsen von `CMAN…` als Länge. | `manifest/core.rs` `open_with_dir_lock`, `load` |
| FND-STO-07 | P0 | **Orphan-SST wird nur gewarnt und übersprungen**, wenn ein gültiges Manifest existiert und die Datei weder „valid“ noch „dead“ ist. Das ist ein stiller Datenverlust-Pfad für jeden Manifest-Fehler (FND-STO-01, FND-STO-02, FND-STO-04, FND-STO-06). | `lsm/recovery.rs` (Warnung „Unmanifested or orphaned SSTable file…“) |
| FND-STO-08 | P1 | **Fehlerklassifikation per String-Match.** Die WAL-Poison-Ursache wird über `write_err.to_string().contains("FAIL_APPEND_PARTIAL_ONCE")` bestimmt, ohne `cfg`-Gate an der Match-Stelle. Fault-Injection über globale `static AtomicBool` (`FAIL_SYNC_ONCE`) ist nicht instanzgebunden und läuft bei parallelen Tests ineinander. | `wal/flusher.rs` |
| FND-STO-09 | P1 | **Fsync unter `sstables.write()`.** Die Compaction ruft `manifest.append` (Write+fsync) innerhalb der `sstables.write()`-Sektion auf. Die Lock-Tabelle verspricht < 100 µs für diese Sperre; ein fsync dauert Millisekunden. Alle Leser blockieren währenddessen. Außerdem bleibt bei `?` nach fehlgeschlagenem Append die Output-SSTable als Datei liegen. | `compaction/engine.rs` (Swap-Block), `lsm/lock_order.rs` |
| FND-STO-10 | P2 | **Doku/Code-Drift:** `lib.rs` und `erasure/mod.rs` behaupten CRC32C; Manifest und Ledger nutzen `crc32fast::hash` (IEEE CRC-32). `#![allow(unexpected_cfgs)]` in `lib.rs` hebelt das Workspace-`deny` aus; mehrere `#[allow(dead_code)]` unterlaufen `#![deny(dead_code)]` (`wal/hmac.rs`, `wal/mod.rs`, `compaction/engine.rs`). `CONTEXTRA_INTERFACE_SPECIFICATION.md` existiert zweimal (8232 Zeilen, vermutlich identisch). | `lib.rs`, `manifest/entry.rs`, Greps |
| FND-STO-11 | P2 | **Verlustbehaftete Pfade im Format.** `ManifestEntry` speichert `path.to_string_lossy()` samt Verzeichnis; Recovery vergleicht nur `file_name`. Längenfelder werden mit `as u32` geschrieben (Workspace-Lint `cast_possible_truncation` ist nur `warn`). `Replace.rank` ist abgekündigt, wird aber weiter geschrieben/gelesen. | `manifest/entry.rs` |
| FND-STO-12 | P2 | **Lock-Rangordnung nur dokumentiert, nicht erzwungen.** `lock_order.rs` ist Prosa plus Konstanten; Verletzungen werden nur indirekt durch Loom-Tests gefunden. Keine Rang für „Katalog-Mutation“ (Flush, Compaction, Rollback, Erase-Purge), obwohl diese seriell sein müssen (siehe FND-STO-02). | `lsm/lock_order.rs` |


Schwere: **P0** Datenverlust/Unrecoverability, **P1** Korrektheit/Latenz/Nachweis, **P2** Wartbarkeit/Messgüte, **P3** Beobachtung.

| ID | Sev | Befund | Beleg |
| --- | --- | --- | --- |
