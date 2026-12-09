//! Datei-Leases für laufende Sicherungen (`W-90`, `F4.2`, `PLAN.md` Schritt 9).
//!
//! Solange eine Sicherung (`contextra-checkpoint`) eine Datei liest, hält sie einen
//! [`FileLeaseGuard`]. Physisches Löschen (`erase` / Compaction-Cleanup) prüft
//! [`FileLeaseRegistry::is_leased`] und stuft aktive Pfade als `Pending` ein, statt
//! sie unter der Sicherung zu entfernen.

use parking_lot::Mutex;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Ergebnis der Lease-Prüfung vor dem physischen Löschen einer Datei (`W-90`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeaseCheck {
    /// Kein aktives Lease: Datei darf physisch entfernt werden.
    Clear,
    /// Mindestens eine Sicherung hält ein Lease: Löschung bleibt `Pending`.
    PendingBackupLease,
}

/// Thread-sicheres Register aktiver Sicherungs-Leases je Dateipfad.
#[derive(Debug, Default)]
pub struct FileLeaseRegistry {
    active: Mutex<BTreeMap<PathBuf, usize>>,
}

impl FileLeaseRegistry {
    /// Erzeugt ein leeres Lease-Register.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Belegt ein RAII-Lease für die angegebenen Dateipfade.
    /// Beim `Drop` des zurückgegebenen [`FileLeaseGuard`] werden alle Pfade automatisch freigegeben.
    #[must_use]
    pub fn acquire(self: &Arc<Self>, paths: Vec<PathBuf>) -> FileLeaseGuard {
        {
            let mut map = self.active.lock();
            for path in &paths {
                let entry = map.entry(path.clone()).or_insert(0);
                *entry = entry.saturating_add(1);
            }
        }
        FileLeaseGuard {
            registry: Arc::clone(self),
            paths,
        }
    }

    /// Prüft, ob für `path` aktuell ein Sicherungs-Lease aktiv ist.
    #[must_use]
    pub fn is_leased(&self, path: &Path) -> bool {
        self.active.lock().contains_key(path)
    }

    /// Prüft vor einem `erase`-Purge, ob `path` gelöscht werden darf oder `Pending` bleibt (`W-90`).
    #[must_use]
    pub fn check_erase(&self, path: &Path) -> LeaseCheck {
        if self.is_leased(path) {
            LeaseCheck::PendingBackupLease
        } else {
            LeaseCheck::Clear
        }
    }

    /// Anzahl aktuell geleaseder eindeutiger Pfade.
    #[must_use]
    pub fn active_path_count(&self) -> usize {
        self.active.lock().len()
    }
}

/// RAII-Guard für ein aktives Sicherungs-Lease (`W-90`).
#[derive(Debug)]
pub struct FileLeaseGuard {
    registry: Arc<FileLeaseRegistry>,
    paths: Vec<PathBuf>,
}

impl FileLeaseGuard {
    /// Die durch dieses Lease geschützten Pfade.
    #[must_use]
    pub fn paths(&self) -> &[PathBuf] {
        &self.paths
    }
}

impl Drop for FileLeaseGuard {
    fn drop(&mut self) {
        let mut map = self.registry.active.lock();
        for path in &self.paths {
            if let Some(count) = map.get_mut(path) {
                if *count <= 1 {
                    map.remove(path);
                } else {
                    *count -= 1;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Schritt 9 (`F4.2`, `W-90`): Ein aktives Sicherungs-Lease blockiert `erase` als `Pending`;
    /// nach Freigabe des Guards ist der Pfad wieder frei.
    #[test]
    fn lease_blocks_erase_as_pending() {
        let registry = Arc::new(FileLeaseRegistry::new());
        let sst = PathBuf::from("sst-00000000000000000001-000000.sst");
        let other = PathBuf::from("sst-00000000000000000002-000000.sst");

        assert_eq!(registry.check_erase(&sst), LeaseCheck::Clear);

        let lease1 = registry.acquire(vec![sst.clone()]);
        assert_eq!(registry.check_erase(&sst), LeaseCheck::PendingBackupLease);
        assert_eq!(registry.check_erase(&other), LeaseCheck::Clear);
        assert_eq!(registry.active_path_count(), 1);

        // Überlappendes zweites Lease hält den Schutz auch nach Drop des ersten:
        let lease2 = registry.acquire(vec![sst.clone()]);
        drop(lease1);
        assert_eq!(registry.check_erase(&sst), LeaseCheck::PendingBackupLease);

        // Erst nach Drop des letzten Leases wird der Pfad freigegeben:
        drop(lease2);
        assert_eq!(registry.check_erase(&sst), LeaseCheck::Clear);
        assert_eq!(registry.active_path_count(), 0);
    }
}
