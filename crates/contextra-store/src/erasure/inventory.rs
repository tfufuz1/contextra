//! Nachweis über das Datenverzeichnis (`B-571`, `D-222`): Vor dem Siegel muss jede Datei
//! bekannt und, falls sie Nutzdaten tragen kann, vom Manifest oder von der Leserliste
//! referenziert sein. Alles andere könnte gelöschte Daten enthalten.
//!
//! Die Positivliste prüft `tests/core/data_dir_inventory.rs` gegen echte Läufe. Wer eine neue
//! Dateiart anlegt, trägt sie hier ein, sonst verweigert jeder Löschlauf das Siegel.

use crate::erasure::purge_lsm::StoreDeps;
use contextra_types::{ContextraError, ErasureError, ErasureIoStage};
use std::collections::BTreeSet;
use std::path::Path;

/// Höchstzahl der in der Fehlermeldung genannten Dateien.
const MAX_NAMED: usize = 5;

/// Feste Dateien im Wurzelverzeichnis; keine davon trägt Nutzdaten außerhalb eines Journals.
const ROOT_FILES: &[&str] = &[
    "MANIFEST",
    "LOCK",
    ".dirlock",
    "keys.hdr",
    "install.key",
    "RESERVE",
    "PINS",
    "quarantine.seen",
    "time_index.bin",
];

/// Verzeichnisse mit eigener Lösch- oder Fristregel (`D-91`); `quarantine::dispose_for_purge`
/// hat sie vorher nach dem Inhalt geräumt.
const GOVERNED_DIRS: &[&str] = &["quarantine", "wal.quarantine", "orphan"];

/// Metadateien im Löschverzeichnis.
const ERASURE_FILES: &[&str] = &[
    "journal.log",
    "journal.new",
    "pending-delete.list",
    "ledger.log",
    "holds.bin",
];

/// Vermerk in `segment-loss/` (auch als Temp-Datei). Der Store schreibt sie leer.
fn is_loss_mark(name: &str) -> bool {
    let target = name
        .strip_prefix('.')
        .filter(|_| name.ends_with(".tmp"))
        .and_then(|rest| rest.split_once(".csg."))
        .map(|(stem, _)| format!("{stem}.csg"));
    target.as_deref().unwrap_or(name).ends_with(".csg")
}

/// `true` für die Temp-Datei (`.{ziel}.{pid}.{n}.tmp`) eines atomaren Ersetzens von `target`.
fn is_temp_of(name: &str, target: &str) -> bool {
    name.strip_prefix('.')
        .and_then(|rest| rest.strip_prefix(target))
        .is_some_and(|rest| rest.starts_with('.') && rest.ends_with(".tmp"))
}

fn is_listed_or_temp(name: &str, list: &[&str]) -> bool {
    list.iter().any(|f| *f == name || is_temp_of(name, f))
}

/// `subjects.kdb` und die Blätter `subjects-XXXX.kdb` samt ihrer Temp-Dateien.
fn is_key_file(name: &str) -> bool {
    let target = match name.strip_prefix('.').and_then(|r| r.split_once(".kdb.")) {
        Some((stem, rest)) if rest.ends_with(".tmp") => stem,
        _ => match name.strip_suffix(".kdb") {
            Some(stem) => stem,
            None => return false,
        },
    };
    target == "subjects"
        || target
            .strip_prefix("subjects-")
            .is_some_and(|nr| nr.len() == 4 && nr.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// Stand, gegen den Wurzeldateien geprüft werden.
struct Referenced {
    /// SSTables, Segmente und HNSW-Snapshots aus `MANIFEST` und laufenden Arbeiten.
    files: BTreeSet<String>,
    min_replay_seg_id: u32,
}

impl Referenced {
    fn knows(&self, name: &str) -> bool {
        if is_listed_or_temp(name, ROOT_FILES) {
            return true;
        }
        if let Some(id) = name
            .strip_prefix("wal_")
            .and_then(|r| r.strip_suffix(".wal"))
        {
            return id
                .parse::<u32>()
                .is_ok_and(|id| id >= self.min_replay_seg_id);
        }
        self.files.contains(name)
    }
}

fn file_name(path: &Path) -> Option<&str> {
    path.file_name().and_then(|n| n.to_str())
}

/// Name für die Fehlermeldung; ohne lesbaren Namen der ganze Pfad.
fn shown_name(path: &Path) -> String {
    file_name(path).map_or_else(|| path.display().to_string(), str::to_owned)
}

async fn list(deps: &StoreDeps, dir: &Path) -> Result<Vec<std::path::PathBuf>, ErasureError> {
    match deps.io.read_dir(dir).await {
        Ok(entries) => Ok(entries),
        Err(ContextraError::NotFound(_)) => Ok(Vec::new()),
        Err(ContextraError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(ErasureError::from((ErasureIoStage::Scan, &e))),
    }
}

/// Verweigert den Nachweis, wenn eine Datei unbekannt oder unreferenziert ist.
///
/// Hält `flush_mutex`, damit kein Flush währenddessen Dateien anlegt. Verdichtung und
/// Segment-Merge hält der Aufrufer über `rewrite_gate` an (`B-595`).
///
/// # Errors
/// [`ErasureError::Io`] nennt die betroffenen Dateien; der Auftrag bleibt wiederholbar.
pub(crate) async fn verify(deps: &StoreDeps) -> Result<(), ErasureError> {
    let _flush_lock = deps.flush_mutex.lock().await;

    let mut files = deps.manifest.state().file_names();
    files.extend(
        deps.sstables
            .read()
            .await
            .iter()
            .filter_map(|s| file_name(s.file_path()).map(str::to_owned)),
    );
    files.extend(
        deps.staged_ssts
            .lock()
            .iter()
            .filter_map(|p| file_name(p).map(str::to_owned)),
    );
    let referenced = Referenced {
        files,
        min_replay_seg_id: deps.wal_anchor.lock().0,
    };

    let mut rejected = Vec::new();
    for path in list(deps, &deps.data_dir).await? {
        let Some(name) = file_name(&path) else {
            rejected.push(path.display().to_string());
            continue;
        };
        let dir = deps.data_dir.join(name);
        match name {
            "erasure" => {
                for p in list(deps, &dir).await? {
                    let inner = shown_name(&p);
                    if !is_listed_or_temp(&inner, ERASURE_FILES) {
                        rejected.push(format!("erasure/{inner}"));
                    }
                }
            }
            "keys" => {
                for p in list(deps, &dir).await? {
                    let inner = shown_name(&p);
                    if !is_key_file(&inner) {
                        rejected.push(format!("keys/{inner}"));
                    }
                }
            }
            // Nicht veröffentlichte Merge-Reste können gelöschte Daten tragen.
            "staging" => {
                for p in list(deps, &dir).await? {
                    rejected.push(format!("staging/{}", shown_name(&p)));
                }
            }
            // Nichts räumt dieses Verzeichnis: Nur die leeren Vermerke sind zulässig.
            "segment-loss" => {
                for p in list(deps, &dir).await? {
                    let inner = shown_name(&p);
                    let empty = deps
                        .io
                        .len(&p)
                        .await
                        .map_err(|e| ErasureError::from((ErasureIoStage::Scan, &e)))?
                        == 0;
                    if !(empty && is_loss_mark(&inner)) {
                        rejected.push(format!("segment-loss/{inner}"));
                    }
                }
            }
            _ if GOVERNED_DIRS.contains(&name) || referenced.knows(name) => {}
            _ => rejected.push(name.to_owned()),
        }
    }

    if rejected.is_empty() {
        return Ok(());
    }
    rejected.sort();
    let total = rejected.len();
    rejected.truncate(MAX_NAMED);
    Err(ErasureError::Io(format!(
        "Siegel verweigert: {total} unbekannte oder unreferenzierte Datei(en) im Datenverzeichnis: {}",
        rejected.join(", ")
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn erasure_holds_datei_und_atomare_temp_datei_erkannt() {
        assert!(is_listed_or_temp("holds.bin", ERASURE_FILES));
        assert!(is_listed_or_temp(".holds.bin.42.1.tmp", ERASURE_FILES));
        assert!(!is_listed_or_temp("holds.bin.bak", ERASURE_FILES));
        assert!(!is_listed_or_temp("holds.bin.tmp", ERASURE_FILES));
        assert!(!is_listed_or_temp("unbekannt.tmp", ERASURE_FILES));
    }

    #[test]
    fn schluesseldateien_nach_namen() {
        for ok in [
            "subjects.kdb",
            "subjects-00af.kdb",
            ".subjects.kdb.12.3.tmp",
            ".subjects-0001.kdb.12.3.tmp",
        ] {
            assert!(is_key_file(ok), "{ok}");
        }
        for nein in ["subjects-1.kdb", "other.kdb", "subjects.kdb.bak", "notiz"] {
            assert!(!is_key_file(nein), "{nein}");
        }
    }
}
