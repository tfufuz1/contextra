---
title: "WP-STO-01 Einheitlicher I/O-Port (FND-STO-03, INV-IO1)"
kind: wp
status: offen
id: WP-STO-01
verified_at: null
spec_basis: d9ebd1192
source: Store-Spez.
---

# WP-STO-01 — Einheitlicher I/O-Port (FND-STO-03, INV-IO1)

**Ziel:** WAL und Manifest laufen über `StoreIo`.

1. **Port erweitern** (in `contextra-ports`, Trait `VfsFile`). **\[?\]** Prüfauftrag: `rg "trait VfsFile" -A40 crates/contextra-ports`. Benötigt werden mindestens: `write_at`, `append`, `read_at`, `set_len`, `sync_data`, `sync_all`, `len`. Fehlendes wird ergänzt, bestehende Methoden bleiben unverändert (kein Breaking Change im `Vfs`-Vertrag).
2. `Wal::open_with_key_manager(path, km)` erhält `io: StoreIo` und hält `Box<dyn VfsFile>` statt `tokio::fs::File`. Alle blockierenden Aufrufe laufen in `spawn_blocking` hinter **einem** Helfer `AppendFile` (siehe WP-STO-02), damit Journal (`erasure/journal.rs`), Manifest und WAL denselben, einmal getesteten Append-Code teilen.
3. `Manifest::open_with_dir_lock(path, dir_lock, io)`; `rollover.rs` verwendet `self.io` statt `StoreIo::default()`.
4. **Lint-Sperre:** in `clippy.toml` (store-spezifisch via `#![deny(clippy::disallowed_methods)]` in `lib.rs`) `tokio::fs::*`, `std::fs::*` auf die Verbotsliste, Ausnahme nur `cfg(test)` und `io_seam.rs::RealFs`.
5. Das `pub(crate) mod fs`-Shim in `wal/mod.rs` (inkl. Loom-Variante mit `std::fs`) entfällt. Loom-Tests nutzen `MemVfs`.

**Akzeptanz:** `rg "tokio::fs|std::fs" crates/contextra-store/src` liefert nur `io_seam.rs` und `cfg(test)`-Code. `CrashVfs` kann jeden Write/Sync/Rename von WAL und Manifest abfangen (WP-STO-08).
