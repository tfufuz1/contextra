# contextra-sys

> Beschreibend (Rang 6). Verbindlich sind [`docs/SPEC.md`](../../docs/SPEC.md), [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) und [`capabilities.toml`](../../capabilities.toml). Offene Arbeit steht nur in [`BACKLOG.md`](../../BACKLOG.md).

Betriebssystemnahe Dauerhaftigkeit für Contextra (Ring 0, neben `contextra-simd` die einzige `unsafe`-Insel). Schnittstellen: `cargo doc -p contextra-sys --no-deps --open` oder `python3 tools/ctx.py kontext -c sys --ebene api`.

## Inhalt

- Atomar und dauerhaft schreiben: Temp-Datei, `fsync`, `rename`, `fsync` des Verzeichnisses.
- Append-Handle, das sich nach dem ersten Schreib- oder Sync-Fehler sperrt (`DurableFile`).
- Verzeichnis-Sync und Verzeichnissperre.
- Nur-Lese-Speicherabbildung (`mmap`), nur noch für das Opt-in in `contextra-vector`; entfällt mit `D-207`.
- Eigentümer-Rechte (Unix `0600`, Windows-DACL).
- Dateisystemklasse, RAM-Größe, FD-Limit, freier Platz.

**Soll (`B-201`, `B-204`):** `O_DIRECT` mit ausgerichteten Puffern, `posix_fadvise`, Vorbelegung von Log-Segmenten.

## Reifegrad

Linux ist durch Tests belegt. Windows (GNU) und macOS bauen lintfrei, wurden aber nie ausgeführt.

## Minimalbeispiel

```rust
use contextra_sys::durable::write_atomic_bytes;

let dir = tempfile::tempdir()?;
write_atomic_bytes(&dir.path().join("MANIFEST"), b"inhalt")?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Grenzen

- Eine abgebildete Datei darf nicht geändert oder gekürzt werden; sonst `SIGBUS`.
- `DirLock` wirkt nur gegen kooperierende Prozesse.
- Windows kann Verzeichnisse nicht synchronisieren (`DirSyncStatus::UnsupportedOnPlatform`).
- Das Aufräumen erkennt Schreiber in anderen PID-Namensräumen und auf anderen Rechnern nicht.
