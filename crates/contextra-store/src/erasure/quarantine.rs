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
use crate::erasure::gate::scope_contains;
use crate::erasure::pending::PendingDelete;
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
    pending: &PendingDelete,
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
        // `B-579` (`#A8`): Externe Hardlinks vor `remove_file` durabel erfassen.
        match deps.io.link_count(path).await {
            Ok(Some(links)) if links > 1 => {
                pending.record_external_hardlink(1).await?;
            }
            Ok(_) => {}
            Err(e) => {
                tracing::debug!(path = %path.display(), error = %e, "Quarantäne-Namenszahl nicht lesbar");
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
            let reader = SstableReader::open_with_vfs(
                path,
                Arc::clone(&deps.block_cache),
                deps.key_manager.clone(),
                Arc::clone(deps.io.vfs()),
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

/// Zeitdatei der Quarantäne im Datenverzeichnis, außerhalb der gelisteten Verzeichnisse.
/// Sie enthält nur Dateipfade, Größen und Zeiten, keine Dokumentschlüssel.
pub(crate) const LEDGER_FILE: &str = "quarantine.seen";

const LEDGER_MAGIC: &str = "CQS1";

/// Bisher aufgelaufenes Alter einer Quarantäne-Datei.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Sighting {
    pub age_ns: u64,
    pub last_wall_ns: u64,
    /// Größe in Byte: unterscheidet eine neue Datei gleichen Namens von der alten.
    pub len: u64,
}

pub(crate) type Ledger = std::collections::BTreeMap<String, Sighting>;

impl Sighting {
    /// Schreibt das Alter fort: um den größeren der beiden Zuwächse aus Wanduhr (überlebt
    /// Neustarts) und monotoner Uhr (nur dieser Prozess). Ein Rücksprung der Wanduhr zählt
    /// als 0 und nimmt nichts weg, die Frist wird also nie länger.
    pub(crate) fn advance(&mut self, now_wall_ns: u64, mono_delta_ns: u64) {
        let wall_delta = now_wall_ns.saturating_sub(self.last_wall_ns);
        self.age_ns = self.age_ns.saturating_add(wall_delta.max(mono_delta_ns));
        self.last_wall_ns = now_wall_ns;
    }
}

fn encode_ledger(ledger: &Ledger) -> Vec<u8> {
    let mut body = format!("{LEDGER_MAGIC}\n");
    for (name, s) in ledger.iter().filter(|(n, _)| !n.contains('\n')) {
        body.push_str(&format!(
            "{}\t{}\t{}\t{name}\n",
            s.age_ns, s.last_wall_ns, s.len
        ));
    }
    let crc = crc32fast::hash(body.as_bytes());
    body.push_str(&format!("{crc:08x}\n"));
    body.into_bytes()
}

/// Liest das Format von [`encode_ledger`].
///
/// # Fehler
/// Benennt die erste Abweichung vom Format; es gibt keine teilweise gelesene Zeitdatei.
fn decode_ledger(data: &[u8]) -> std::result::Result<Ledger, &'static str> {
    let text = std::str::from_utf8(data).map_err(|_| "kein UTF-8")?;
    let text = text.strip_suffix('\n').ok_or("Zeilenende fehlt")?;
    let (body, crc) = text
        .rfind('\n')
        .and_then(|end| text.split_at_checked(end.checked_add(1)?))
        .ok_or("Prüfsumme fehlt")?;
    let crc = u32::from_str_radix(crc, 16).map_err(|_| "Prüfsumme unlesbar")?;
    if crc != crc32fast::hash(body.as_bytes()) {
        return Err("Prüfsumme falsch");
    }
    let mut lines = body.lines();
    if lines.next() != Some(LEDGER_MAGIC) {
        return Err("unbekanntes Format");
    }
    lines.map(decode_sighting).collect()
}

fn decode_sighting(line: &str) -> std::result::Result<(String, Sighting), &'static str> {
    let mut fields = line.splitn(4, '\t');
    let mut number = || {
        let field = fields.next().ok_or("Feld fehlt")?;
        field.parse::<u64>().map_err(|_| "Zahl unlesbar")
    };
    let sighting = Sighting {
        age_ns: number()?,
        last_wall_ns: number()?,
        len: number()?,
    };
    let name = fields.next().ok_or("Dateiname fehlt")?;
    Ok((name.to_owned(), sighting))
}

/// Liest die Zeitdatei. Fehlt sie oder ist sie defekt, beginnt die Frist neu (nie früher
/// löschen als belegt); ein Defekt wird gemeldet. `None` heißt: keine Datei.
///
/// # Fehler
/// I/O-Fehler beim Lesen.
pub(crate) fn load_ledger(
    vfs: &dyn contextra_ports::Vfs,
    data_dir: &Path,
) -> std::result::Result<Option<Ledger>, ErasureError> {
    match vfs.read(&data_dir.join(LEDGER_FILE)) {
        Ok(data) => Ok(Some(decode_ledger(&data).unwrap_or_else(|reason| {
            tracing::warn!(
                reason,
                "Quarantäne-Zeitdatei defekt, Aufbewahrungsfrist beginnt neu"
            );
            Ledger::new()
        }))),
        Err(e) if is_not_found(&e) => Ok(None),
        Err(e) => Err(io_err(e)),
    }
}

/// Ersetzt die Zeitdatei atomar und dauerhaft.
///
/// # Fehler
/// I/O-Fehler; nach einem Absturz liegt der alte oder der neue Stand vor.
pub(crate) fn store_ledger(
    vfs: &dyn contextra_ports::Vfs,
    data_dir: &Path,
    ledger: &Ledger,
) -> std::result::Result<(), ErasureError> {
    vfs.write_atomic(&data_dir.join(LEDGER_FILE), &encode_ledger(ledger))
        .map_err(io_err)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn zeitdatei_nennt_den_grund_eines_defekts() {
        let sighting = Sighting {
            age_ns: 1,
            last_wall_ns: 2,
            len: 3,
        };
        let ledger = Ledger::from([("sst/a\tb".to_owned(), sighting)]);
        let good = encode_ledger(&ledger);
        assert_eq!(decode_ledger(&good), Ok(ledger));

        let with_crc = |body: &str| format!("{body}{:08x}\n", crc32fast::hash(body.as_bytes()));
        for (data, reason) in [
            (vec![0xff], "kein UTF-8"),
            (good.split_last().unwrap().1.to_vec(), "Zeilenende fehlt"),
            (b"x\n".to_vec(), "Prüfsumme fehlt"),
            (b"CQS1\nzz\n".to_vec(), "Prüfsumme unlesbar"),
            (b"CQS1\n00000000\n".to_vec(), "Prüfsumme falsch"),
            (with_crc("CQS9\n").into_bytes(), "unbekanntes Format"),
            (with_crc("CQS1\n1\tx\t3\ta\n").into_bytes(), "Zahl unlesbar"),
            (with_crc("CQS1\n1\t2\t3\n").into_bytes(), "Dateiname fehlt"),
        ] {
            assert_eq!(decode_ledger(&data), Err(reason));
        }
    }
}
