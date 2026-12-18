# Backlog: `contextra-ports`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-ports --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-ports`).
- **Änderungen wirken auf:** `store`, `engine`, `vector`, `text`, `crypto`, `infer-http`, `mcp`, Fassade.
- **Neue Kennungen:** `B-150` bis `B-199`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-55a` | P0 | `CommitRequest::CreateCollection` um `expected_dim: Option<u32>` und `fingerprint_bytes: Option<Vec<u8>>` erweitern, sodass Collection-Anlage und Fingerabdruck-Bindung atomar in einem Frame erfolgen. Vertrag: Wurzel, `B-55`. | — | `D-208` | Statisch geprüft |
| `B-150` | P2 | Veraltete SSI-Dokukommentare in `src/storage.rs` (Zeilen 64–105) bereinigen (`TxBuffer`/SSI gestrichen, `D-201`) und `Vfs` um `open_direct` / `fadvise_dontneed` / `fadvise_random` / `RWF_DONTCACHE`-Hinweis erweitern. | — | `D-196`, `D-201`, `D-207`, `D-208` | Statisch geprüft |
| `B-151` | P3 | `BootClock` um `boot_uuid() -> Option<[u8; 16]>` erweitern (`CLOCK_BOOTTIME` + `/proc/sys/kernel/random/boot_id` für `boot_epoch`-Persistierung im Superblock). | — | `D-202` | Soll |
| `B-53b` | P4 | `API.md` ist veraltet: neu schreiben oder entfernen. | — | `D-119` | Statisch geprüft |
| `B-152` | P1 | Neue synchrone Ports `KvRead`, `CommitSink` und `IndexCache`; `CommitApplier::apply(&DurableView)` mit geliehenen Werten; `Vfs` um `preallocate` und `fs_class` erweitern. Nur ergänzen, nichts entfernen. Signaturen: `D-207` Abschnitte 3.2 und 3.3. | `B-103`, `B-539` (Neubau) | `D-207` | Soll |
| `B-153` | P2 | `StorageEngine`, `KvPair`, `MAX_SCAN_MERGE_ACCUMULATOR`, `FrozenViews` und `FrozenCollectionView` entfernen, sobald kein Aufrufer mehr existiert. | `B-537`, `B-452` | `D-194`, `D-207` | Soll |

## Spezifikationen

### `B-150`: `Vfs`-I/O-Erweiterungen & SSI-Bereinigung

- **Zieldateien:** `src/vfs.rs` (bzw. `Vfs`-Trait), `src/storage.rs`.
- **Umsetzung:**
  1. `Vfs` erhält optionale Standard-Methoden `open_direct(&self, path: &Path) -> Result<Box<dyn VfsFile>>` (Default: `Unsupported` / Fallback-Signal) sowie `advise_dontneed(&self, file: &dyn VfsFile, offset: u64, len: u64)` und `advise_random(&self, file: &dyn VfsFile)` (No-Op im Test-VFS).
  2. Alle Verweise auf `TxBuffer`, `ReadSet` und Write-Skew-SSI in `src/storage.rs` entfernen.
- **Nicht tun:** Kein `tokio` in `contextra-ports` aufnehmen (`INV-LAYER-2`).

## Wissen für Änderungen

- Das Crate bleibt frei von `tokio` (`INV-LAYER-2`). Die Tokio-Umsetzung eines Ports gehört in `contextra-engine` oder `contextra`.
- `LayerWitness` wird ausschließlich über `ScanSession::finish` erzeugt (`INV-WITNESS-MINT-1`); niemals `Default`, `Deserialize` oder öffentlichen Konstruktor hinzufügen.
