//! Quarantäne-Dateien im Rahmen einer ausdrücklichen Löschung (`D-91`).
//!
//! `quarantine/`, `wal.quarantine/` und `orphan/` halten beiseitegelegte Dateien zur
//! Analyse. Kein Pfad liest sie zurück in den Store. Ein `Purged`-Auftrag darf trotzdem
//! weder sieben Tage auf den Fristablauf warten noch `Sealed` melden, solange eine davon
//! Daten des Betroffenen tragen kann. Deshalb entscheidet [`dispose_for_purge`] je Datei:
//!
//! - nachweislich ohne Schlüssel des Scopes (lesbares Segment bzw. SSTable): bleibt liegen
//!   und blockiert nicht;
//! - mit Schlüssel des Scopes oder nicht prüfbar (WAL-Endstück, defekt, unbekannt): wird
//!   samt `sync_dir` entfernt. Die Löschpflicht geht der Analyse-Kopie vor.
//!
//! Absturzfest ohne Journal: Entfernen ist idempotent, und jeder Lauf synchronisiert die
//! Verzeichnisse erneut, auch wenn ein früherer die Datei schon entfernt hat.

use crate::csg2::{Csg2Kind, Csg2Reader};
use crate::erasure::filter::scope_contains;
use crate::erasure::purge_lsm::StoreDeps;
use crate::manifest::SegmentRef;
use crate::sstable::SstableReader;
use bytes::Bytes;
use contextra_ports::erasure::{ErasureError, KeyScope};
use contextra_types::Result;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub(crate) const QUARANTINE_DIRS: [&str; 3] = ["quarantine", "wal.quarantine", "orphan"];

/// Entsorgt aus `files` alle, die Daten des Scopes tragen können, und bestätigt die
/// Verzeichnisse. Liefert die Zahl der entfernten Dateien.
///
/// # Fehler
/// [`ErasureError::Io`], wenn eine solche Datei nicht entfernt oder das Verzeichnis nicht
/// synchronisiert werden kann. Ausweg: `discard_quarantine`.
pub(crate) async fn dispose_for_purge(
    deps: &StoreDeps,
    scope: &KeyScope,
    files: &[PathBuf],
) -> std::result::Result<usize, ErasureError> {
    let mut removed = 0usize;
    for path in files {
        match may_contain_scope(deps, path, scope).await {
            Ok(false) => continue,
            Ok(true) => {}
            Err(e) => {
                tracing::warn!(path = %path.display(), error = %e, "Quarantäne-Datei nicht prüfbar");
            }
        }
        match deps.io.remove_file(path).await {
            Ok(()) => removed = removed.saturating_add(1),
            Err(e) if is_not_found(&e) => {}
            Err(e) => {
                return Err(ErasureError::Io(format!(
                    "quarantine file {} may hold erased data and cannot be removed ({e}); \
                     remove it with discard_quarantine",
                    path.display()
                )))
            }
        }
    }
    for sub in QUARANTINE_DIRS {
        let dir = deps.data_dir.join(sub);
        if deps.io.exists(&dir).await.map_err(io_err)? {
            deps.io.sync_dir(&dir).await.map_err(io_err)?;
        }
    }
    if removed > 0 {
        tracing::warn!(
            removed,
            "Quarantäne-Dateien im Rahmen einer Löschung entsorgt"
        );
    }
    Ok(removed)
}

fn io_err(e: contextra_types::ContextraError) -> ErasureError {
    ErasureError::Io(format!("quarantine disposal: {e}"))
}

fn is_not_found(e: &contextra_types::ContextraError) -> bool {
    matches!(e, contextra_types::ContextraError::NotFound(_))
        || matches!(e, contextra_types::ContextraError::Io(io) if io.kind() == std::io::ErrorKind::NotFound)
}

/// `Ok(false)` nur, wenn die Datei nachweislich keinen Schlüssel des Scopes trägt.
async fn may_contain_scope(deps: &StoreDeps, path: &Path, scope: &KeyScope) -> Result<bool> {
    let parent = path.parent().and_then(Path::file_name);
    let extension = path.extension().and_then(|e| e.to_str());
    match (parent.and_then(|p| p.to_str()), extension) {
        (Some("orphan"), Some("csg")) => {
            let bytes = Bytes::from(deps.io.read(path).await?);
            segment_hits(deps, path, bytes, scope)
        }
        (Some("quarantine"), Some("sst")) => {
            let reader = SstableReader::open_with_vfs_opts(
                path,
                Arc::clone(&deps.block_cache),
                deps.key_manager.clone(),
                Arc::clone(deps.io.vfs()),
                deps.use_mmap,
            )
            .await?;
            let mut hit = false;
            let scanned = reader.scan_keys_sync(|key, _| {
                hit |= scope_contains(scope, key);
                Ok(!hit)
            });
            deps.block_cache.evict_file(reader.file_id());
            scanned?;
            Ok(hit)
        }
        _ => Ok(true),
    }
}

fn segment_hits(deps: &StoreDeps, path: &Path, bytes: Bytes, scope: &KeyScope) -> Result<bool> {
    let file = path.display().to_string();
    let reader = Csg2Reader::open(bytes.clone(), file.clone())?;
    let header = *reader.header();
    if header.kind == Csg2Kind::Vis {
        return Ok(false);
    }
    let seg = SegmentRef {
        kind: header.kind,
        tenant: header.tenant,
        col: header.col,
        gen: header.gen,
        slot_lo: header.slot_lo,
        slot_hi: header.slot_hi,
        file,
        blake3_prefix: reader.blake3_prefix(),
        len: u64::try_from(bytes.len()).unwrap_or(u64::MAX),
    };
    let slots =
        crate::erasure::purge_segments::payload_slots(&seg, bytes, deps.key_manager.as_deref())?;
    Ok(slots.iter().any(|(_, key)| scope_contains(scope, key)))
}
