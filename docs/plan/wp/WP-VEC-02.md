---
title: "WP-VEC-02 Einheitliche Durable-Write-Primitive (FND-VEC-02)"
kind: wp
status: offen
id: WP-VEC-02
verified_at: null
spec_basis: d9ebd1192
source: Vector-Spez.
---

# WP-VEC-02 — Einheitliche Durable-Write-Primitive (FND-VEC-02)

**Ziel:** Genau eine Stelle führt `create → write → fsync → rename → fsync(dir)` aus.

**Spezifikation** (`src/persistence/durable.rs`, intern):

```rust
pub struct AtomicFileWriter { /* tmp: PathBuf, file: Option<File>, dest: PathBuf, committed: bool */ }

impl AtomicFileWriter {
    /// create_new(true); Name: ".{stem}.{pid}.{seq}.{rand64}.tmp" (seq = process-wide AtomicU64)
    pub fn create(dest: &Path) -> Result<Self, VecError>;
    pub fn commit(self) -> Result<CommitReceipt, VecError>; // sync_all(file) -> rename -> open(parent)?.sync_all()?
}
impl std::io::Write for AtomicFileWriter { /* delegiert an file */ }
impl Drop for AtomicFileWriter { /* wenn !committed: remove tmp (best effort, Fehler nur loggen) */ }

pub fn sweep_stale_tmp(dir: &Path, stem: &str) -> Result<usize, VecError>; // beim Open aufrufen
```

Regeln:

- `File::open(parent)` und `sync_all()` des Verzeichnisses sind auf Unix **fatal**. Auf Windows ist der Verzeichnis-Sync ein dokumentiertes No-op (Plattform-Matrix in der Doku).
- Es gibt einen `DurabilityState` (`AtomicBool`) pro Index. Ein Fehler aus `sync_all`/Dir-Sync setzt ihn auf `Poisoned`, danach liefert `save` sofort `VecError::DurabilityPoisoned`. Kein automatischer Retry.
- Alle Schreiber (`hnsw::save_internal`, `diskann::build`, `diskann::persistence`, `write_atomic`) werden darauf umgestellt. `write_atomic` bleibt als dünner Wrapper `#[deprecated]`.
- Klassenregel: `clippy.toml` `disallowed-methods` für `std::fs::rename`, `File::sync_all`, `File::sync_data` außerhalb von `durable.rs` (per `#[allow]` nur dort).
- **Entschieden (DEC-012, DEC-012):** kein Adapter-Feature `durable-fs`; die interne Primitive `persistence::durable` wird bewusst dupliziert, Gleichheit sichert die gemeinsame Konformanzsuite.

**Akzeptanzkriterien**

- Property-/Fault-Test (WP-VEC-08): Fehlerinjektion an jedem der Schritte (`write`, `sync_all`, `rename`, `dir open`, `dir sync`) liefert `Err` und hinterlässt entweder die alte Datei oder keine Temp-Datei.
- Zwei Threads schreiben parallel auf denselben Pfad: kein Fehler durch Temp-Kollision, Endzustand ist eine der beiden Generationen.
