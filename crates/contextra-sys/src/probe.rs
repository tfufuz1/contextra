//! Nächster existierender Vorfahr eines Pfads, für Abfragen an das Betriebssystem, bevor das
//! Ziel angelegt ist.

use std::path::Path;

/// Liefert `path` oder seinen nächsten existierenden Vorfahr; ein leerer Elternpfad ist `.`.
pub(crate) fn nearest_existing(path: &Path) -> &Path {
    path.ancestors()
        .map(|p| {
            if p.as_os_str().is_empty() {
                Path::new(".")
            } else {
                p
            }
        })
        .find(|p| p.exists())
        .unwrap_or(path)
}
