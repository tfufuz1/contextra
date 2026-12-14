# API — `contextra-sys`

> Beschreibend (Rang 6, `D-106`). Verträge und Signaturen stehen im Rustdoc (`cargo doc -p contextra-sys`).

## `durable` — atomar und dauerhaft schreiben

| Symbol | Vertrag |
| --- | --- |
| `write_atomic_bytes`, `write_atomic_with` | Ganzer Inhalt in einem Aufruf; `AtomicWriteOptions { private, tmp_scheme }` |
| `AtomicFileWriter` | Streaming und `seek`; nach einem Schreibfehler verweigert `commit` |
| `publish`, `publish_with`, `sync_and_publish`, `unlink_durable`, `unlink_with` | Einzelschritte mit Verzeichnis-Sync |
| `TmpScheme`, `unique_tmp_path`, `sweep_stale_tmp` | Temp-Namen sind Format (I-21). Aufgeräumt wird nur exakt zum Zielnamen und, unter Unix, nur von beendeten Prozessen |
| `DurableError { step, source }`, `DurableStep` | `poisons()` sagt, ob erneutes Synchronisieren verboten ist |
| `DurabilityState` | Merkt die Vergiftung; `clear` erst nach Neuladen |
| `FsOps`, `RealFs`, `sync_file` | Naht für Fehlerinjektion |

## `durability` — Primitive

| Symbol | Vertrag |
| --- | --- |
| `durable_flush_file` | `fdatasync`/`fsync`, `F_FULLFSYNC`, `FlushFileBuffers`; Wiederholung nur bei `EINTR` |
| `write_all_durable` | Vollständig schreiben, ohne `fsync` |
| `DurableFile` | Jeder Fehler bei `write_all`, `sync_all`, `sync_data` sperrt das Handle |
| `atomic_rename_durable` | `rename` bzw. `MoveFileExW` mit `WRITE_THROUGH`, ohne Verzeichnis-Sync |
| `write_atomic` | Hülle um `durable::write_atomic_bytes` (SPEC R-4) |

## Weitere Module

| Symbol | Vertrag |
| --- | --- |
| `sync_dir`, `DirSyncStatus`, `SyncDirError` | Windows: `UnsupportedOnPlatform`, kein Fehler |
| `DirLock`, `DIR_LOCK_FILE` | Ein Versuch; die Sperrdatei bleibt liegen |
| `mmap_readonly`, `SealedFile`, `SealedMap` | Vorbedingung: Datei bleibt unverändert, solange sie abgebildet ist. `new_verified` prüft nur die Länge |
| `set_restrictive_file_acl`, `verify_file_acl_owner_only` | Ohne Rechtemodell `Unsupported` |
| `classify_filesystem`, `SysFsClass` | Auch für noch nicht existierende Pfade |
| `available_space` | Ohne Auskunft `Err`, nie ein erfundener Wert |
| `ensure_fd_limit`, `set_fd_limit` | Unix `RLIMIT_NOFILE`; sonst `true` |
| `physical_memory_bytes` | `None` ohne Auskunft |
| `Error`, `Result` | `#[non_exhaustive]`; nach `io::Error` konvertierbar |
