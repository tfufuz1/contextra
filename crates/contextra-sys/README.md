# contextra-sys

> Beschreibend (Rang 6). Verbindlich sind [`docs/SPEC.md`](../../docs/SPEC.md), [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) und [`capabilities.toml`](../../capabilities.toml). Offene Arbeit steht nur in [`BACKLOG.md`](../../BACKLOG.md).

Betriebssystemnahe Dauerhaftigkeit für Contextra (Ring 0, neben `contextra-simd` die einzige `unsafe`-Insel). Schnittstellen: `cargo doc -p contextra-sys --no-deps --open` oder `python3 tools/ctx.py kontext -c sys --ebene api`.

## Inhalt

- Dauerhaft schreiben und synchronisieren (`fsync`, `fdatasync`).
- Verzeichnis-Sync und Verzeichnissperre.
- `O_DIRECT` mit ausgerichteten Puffern, `posix_fadvise`, Vorbelegung.
- Gesperrter Speicher für Schlüssel, Kernelprobe und Speicherdiagnose.
- Eigentümer-Rechte (Unix `0600`, Windows-DACL).
- Dateisystemklasse, RAM-Größe, FD-Limit, freier Platz.

## Reifegrad

Linux ist durch Tests belegt. Windows (GNU) und macOS bauen lintfrei, wurden aber nie ausgeführt.

## Minimalbeispiel

```rust,no_run
use std::fs::File;

let dir = std::path::Path::new("daten");
let mut datei = File::create(dir.join("protokoll"))?;
contextra_sys::write_all_durable(&mut datei, b"inhalt")?;
contextra_sys::sync_dir(dir)?;
# Ok::<(), std::io::Error>(())
```

## Grenzen

- `DirLock` wirkt nur gegen kooperierende Prozesse.
- Windows kann Verzeichnisse nicht synchronisieren (`DirSyncStatus::UnsupportedOnPlatform`).
- Das Aufräumen der Kernelprobe erkennt Schreiber in anderen PID-Namensräumen und auf anderen Rechnern nicht.
