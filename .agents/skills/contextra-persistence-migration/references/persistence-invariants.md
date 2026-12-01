# Contextra Persistenz-Invarianten (Referenz)

| Komponente | Format / Version | Integrität / Prüfsumme | Kerninvariante |
|---|---|---|---|
| **WAL** | `MFW4` (Default) / `MFW3` (Encrypted) | `crc32fast` (Default, `D-31`/`S-04`); HMAC-SHA256 nur bei aktiver Verschlüsselung | `INV-FSYNC-1`: Fsync-Fehler vergiftet Handle dauerhaft |
| **SSTable** | V4 | `crc32fast` Block-/Footer-Checksums | Unveränderliche Segmente, atomares `rename` + `sync_dir` |
| **Manifest** | v2 | `crc32fast` + Sequenznummer | Atomare Ersetzung über `contextra-sys::write_atomic` |
| **Checkpoint** | BLAKE3 Manifest | `blake3` Vollintegrität | Orphan-Recovery + deterministischer Index-Rebuild bei Restore (`S-07`) |
| **HNSW-Index** | v3 (`mmap` + SQ8) | `blake3` Vollintegrität (`R-8`) | Snapshot-Isolation über gepinnte `last_applied_seq` |
| **Löschung** | `D-34` | Tombstone + `drop_collection` + `compact()` | Logisch unsichtbar ab `delete`, physisch bereinigt bei Compaction |
