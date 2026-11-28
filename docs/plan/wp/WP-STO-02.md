---
title: "WP-STO-02 Manifest v2 mit eigenem Zustand (FND-STO-01, FND-STO-02, FND-STO-04, FND-STO-05, FND-STO-06, FND-STO-11)"
kind: wp
status: offen
id: WP-STO-02
verified_at: null
spec_basis: d9ebd1192
source: Store-Spez.
---

# WP-STO-02 — Manifest v2 mit eigenem Zustand (FND-STO-01, FND-STO-02, FND-STO-04, FND-STO-05, FND-STO-06, FND-STO-11)

**2.1 Format v2** (Header: Magic `CMAN`, Version `2`, danach Frames):

```text
frame  := len:u32le | crc:u32le | tag:u8 | body            (crc über tag||body, CRC32C)
tag 1  Batch   { n:u32, entries:[Entry] }                  (ein Frame = atomarer Batch, INV-M3)
tag 2  Snapshot{ live:[(SstName,max_tx)], dead:[SstName],
                 rollbacks:[u64], wal_hwm:Option<[u8;32]> } (muss erster Frame nach dem Header sein)
Entry  := Add{name,max_tx} | Replace{removed:[name],added,added_max_tx}
        | Remove{name} | RollbackComplete{target_tx} | WalCheckpoint{hmac}
SstName := u16 len | utf8 bytes     (nur Dateiname, kein Verzeichnis, kein lossy)
```

Regeln: Längen werden mit `u32::try_from` geprüft (Fehler statt `as`). `Replace.rank` entfällt. Prüfsumme: **CRC-32 (IEEE) über `crc32fast`** (DEC-009, DEC-009); die Crate `crc32c` ist nicht im Workspace (`Cargo.lock`: 0 Treffer), ein Wechsel auf CRC32C wäre ein Formatbruch ohne Nutzen und ist ausgeschlossen. Nur Doku/README sind anzugleichen (FND-STO-10). Der v1-Reader bleibt für die Migration (2.5).

**2.2 Zustandsbesitz (INV-M2):**

```rust
struct ManifestState {            // reine Reduktion, kein I/O, ohne Locks testbar
    live: BTreeMap<SstName, u64>, // max_tx
    dead: BTreeSet<SstName>,
    rollbacks: BTreeSet<u64>,
    wal_hwm: Option<[u8; 32]>,
}
impl ManifestState {
    fn apply(&mut self, e: &Entry) -> Result<(), ManifestError>;  // validiert: Replace.removed ⊆ live
    fn to_snapshot(&self) -> Snapshot;
}
struct Manifest { io: StoreIo, path: PathBuf, inner: tokio::sync::Mutex<Inner>, poisoned: AtomicBool, … }
struct Inner { file: AppendFile, state: ManifestState }   // Rang 800
```

`append_batch` (unter `inner`-Lock): (1) Batch gegen eine **Kopie** des Zustands validieren (`apply`), (2) Frame enkodieren, (3) `file.append_durable(frame)` (siehe 2.3), (4) erst nach Erfolg den Zustand übernehmen. Jede Zustandsabfrage (`live()`, `wal_hwm()`) liest `inner.state`; `recovery.rs` benutzt `ManifestState` statt `reconstruct_valid_sstables`/`reconstruct_dead_sstables`/`extract_high_water_mark` (diese drei Funktionen werden gelöscht).

**2.3 `AppendFile` (geteilt von Manifest, WAL, Erasure-Journal):**

```rust
struct AppendFile { f: Box<dyn VfsFile>, committed_len: u64, poisoned: bool }
async fn append_durable(&mut self, bytes: &[u8]) -> Result<(), IoFault> {
    // 1. write_all at committed_len; Fehler -> rollback()
    // 2. sync_data; Fehler -> poison (kein Retry, INV-M4)
    // 3. committed_len += len
}
fn rollback(&mut self) { /* set_len(committed_len) + sync_data; scheitert das -> poison */ }
```

`IoFault` ist ein **typisierter** Fehler (`PartialWrite{written}`, `NoSpace`, `SyncFailed`, `Poisoned`). Kein String-Matching (FND-STO-08).

**2.4 Rollover (INV-M1, FND-STO-02, FND-STO-04):** `rollover()` nimmt den `inner`-Lock und schreibt `Snapshot` aus **eigenem** Zustand; die Signatur verliert den Parameter `live_entries`. Protokoll:

1. `tmp = MANIFEST.new.<pid>.<ctr>` mit `create_new`, Header + Snapshot-Frame schreiben, `sync_all`.
2. Fehler bis hier: tmp löschen, Original unberührt, Fehler melden (Handle bleibt gültig).
3. `rename(tmp, MANIFEST)`, `sync_dir`, neu öffnen, `inner.file` ersetzen.
4. **Jeder Fehler ab dem rename ⇒ `poisoned = true`** (Zustand der Datei auf Platte ist die neue Datei, der Handle ist es nicht). Der nächste Start liest das neue Manifest; der laufende Prozess verweigert weitere Appends.

Auslöser: `maybe_rollover` wird vom Manifest **selbst** am Ende von `append_batch` geprüft (Schwelle auf Basis von `committed_len`), nicht mehr von der Compaction.

**2.5 Laden und Heilen (FND-STO-06):**

- Existenz über `io.exists(path)?` (Fehler propagieren, nie `unwrap_or(false)`).
- Header-Fall: `len == 0` oder `len < 5` mit Präfix-Übereinstimmung zum Soll-Header ⇒ „Torn Creation“, Datei wird neu initialisiert (atomar via tmp+rename). Ungleicher Magic ⇒ `Err(UnknownFormat)`; v0/v1 nur über expliziten Migrationspfad.
- Torn Tail (unvollständiger Letzter-Frame, CRC-Fehler **nur** am Dateiende): vor dem ersten Append auf `last_valid_offset` kürzen (`set_len` + `sync_data`), damit FND-STO-05 nie dahinter schreibt. **\[?\]** Prüfauftrag: ob `recovery.rs` heute heilt (`rg "set_len|truncate" crates/contextra-store/src/manifest crates/contextra-store/src/lsm/recovery.rs`).
- CRC-Fehler vor dem letzten Frame ⇒ `Err(ManifestCorrupt{offset})`, kein „best effort“.

**2.6 Migration v1 → v2:** Beim Start v1 lesen, in `ManifestState` reduzieren, via Rollover-Protokoll als v2 `Snapshot` schreiben, `MANIFEST.v1.bak` bis zum nächsten erfolgreichen Flush behalten. Kein Downgrade (ADR + Release-Note). Test: `sstable_format_v3_to_v4_compat`-Muster für Manifest.

**Akzeptanz:** Regressionstests FND-STO-01 (HWM überlebt Rollover), FND-STO-02 (Rollover parallel zu Flush, deterministisch mit Barrier), FND-STO-04 (Fault nach rename ⇒ Poison, nächster Start findet alle Einträge), FND-STO-05 (ENOSPC mitten im Frame ⇒ Rollback oder Poison, Store bleibt öffnenbar), FND-STO-06 (EACCES ⇒ Fehler statt leer).
