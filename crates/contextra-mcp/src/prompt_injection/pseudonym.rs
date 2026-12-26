//! Pseudonyme für Dokument-IDs in Protokollen (`B-822`).
//!
//! Ein Protokoll überlebt `erase`; es darf deshalb keine ID im Klartext nennen. An ihrer
//! Stelle steht ein schlüsselbasierter MAC (BLAKE3 im Keyed-Modus über
//! [`EraseTarget::target_hash`], `HMAC` wäre eine neue Kante zu `contextra-crypto`). Der
//! Schlüssel liegt je Installation in einer eigenen Datei; wer sie und das Protokoll liest,
//! kann vermutete IDs nachrechnen: Das ist Pseudonymisierung, keine Anonymisierung.

use contextra_types::{EraseTarget, TenantId};
use std::fmt::Write as _;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

const KEY_LEN: usize = 32;
const PSEUDONYM_PREFIX: &str = "kb3:";
/// Steht im Protokoll, wenn kein Schlüssel eingerichtet ist: nie die ID selbst.
pub(crate) const WITHHELD: &str = "withheld";

/// Schlüssel im Heap, damit Verschieben keine Kopien hinterlässt.
pub(crate) struct IdKey(Box<[u8; KEY_LEN]>);

impl std::fmt::Debug for IdKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("IdKey(***REDACTED***)")
    }
}

impl Drop for IdKey {
    fn drop(&mut self) {
        self.0.fill(0);
        // Ohne `zeroize` nur Bestleistung: hält den Übersetzer davon ab, das Nullen zu streichen.
        std::hint::black_box(&self.0);
    }
}

fn invalid(path: &Path, why: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("Audit-Schlüssel {}: {why}", path.display()),
    )
}

impl IdKey {
    /// Lädt den Schlüssel oder legt ihn an. Eine vorhandene, aber unbrauchbare Datei wird
    /// nie ersetzt: Sonst ließen sich ältere Einträge unbemerkt nicht mehr zuordnen.
    ///
    /// # Errors
    /// Datei nicht lesbar, falsche Länge, für andere lesbar oder nicht anlegbar.
    pub(crate) fn load_or_create(path: &Path) -> io::Result<Self> {
        match Self::load(path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                Self::create(path)?;
                Self::load(path)
            }
            other => other,
        }
    }

    fn load(path: &Path) -> io::Result<Self> {
        let mut file = std::fs::File::open(path)?;
        let meta = file.metadata()?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if meta.permissions().mode() & 0o077 != 0 {
                return Err(invalid(path, "für andere zugänglich, erwartet Rechte 0600"));
            }
        }
        if !meta.is_file() || meta.len() != KEY_LEN as u64 {
            return Err(invalid(path, "beschädigt, erwartet 32 Byte"));
        }
        let mut key = Self(Box::new([0u8; KEY_LEN]));
        file.read_exact(key.0.as_mut_slice())?;
        Ok(key)
    }

    /// Schreibt erst vollständig daneben und verlinkt dann: Ein Abbruch hinterlässt keinen
    /// halben Schlüssel, und ein gleichzeitiger zweiter Start behält den ersten.
    fn create(path: &Path) -> io::Result<()> {
        let mut key = Self(Box::new([0u8; KEY_LEN]));
        fill_random(key.0.as_mut_slice())?;
        let mut part = path.as_os_str().to_owned();
        part.push(format!(".{}.part", std::process::id()));
        let part = PathBuf::from(part);

        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&part)?;
        let written = file
            .write_all(key.0.as_slice())
            .and_then(|()| contextra_sys::durable::sync_file_all(&file));
        let linked = written.and_then(|()| match std::fs::hard_link(&part, path) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(()),
            other => other,
        });
        let removed = std::fs::remove_file(&part);
        linked?;
        removed?;
        sync_parent(path)
    }

    /// Stabiles Pseudonym je Collection und ID.
    pub(crate) fn pseudonym(&self, collection: &str, id: &str) -> String {
        let digest = EraseTarget::Document {
            tenant: TenantId::SYSTEM,
            collection: collection.to_string(),
            key: id.to_string(),
        }
        .target_hash(&self.0);
        digest
            .iter()
            .fold(String::from(PSEUDONYM_PREFIX), |mut out, byte| {
                // Schreiben in einen `String` kann nicht scheitern.
                if write!(out, "{byte:02x}").is_err() {
                    out.push('?');
                }
                out
            })
    }
}

/// Zählt Einträge eines bestehenden Protokolls, die noch eine ID im Klartext tragen.
pub(crate) fn count_plaintext_ids(path: &Path) -> io::Result<usize> {
    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(0),
        Err(e) => return Err(e),
    };
    let mut count = 0usize;
    for line in io::BufRead::split(io::BufReader::new(file), b'\n') {
        let line = line?;
        let Ok(value) = serde_json::from_slice::<serde_json::Value>(&line) else {
            continue;
        };
        if let Some(id) = value.get("doc_id").and_then(serde_json::Value::as_str) {
            if id != WITHHELD && !id.starts_with(PSEUDONYM_PREFIX) {
                count = count.saturating_add(1);
            }
        }
    }
    Ok(count)
}

/// Zufall des Betriebssystems ohne neue Abhängigkeit; nur unter Unix.
#[cfg(unix)]
fn fill_random(buf: &mut [u8]) -> io::Result<()> {
    std::fs::File::open("/dev/urandom")?.read_exact(buf)
}

#[cfg(not(unix))]
fn fill_random(_buf: &mut [u8]) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "Audit-Schlüssel kann auf dieser Plattform nicht erzeugt werden",
    ))
}

#[cfg(unix)]
fn sync_parent(path: &Path) -> io::Result<()> {
    let parent = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    contextra_sys::sync_dir(parent).map(|_| ())
}

#[cfg(not(unix))]
fn sync_parent(_path: &Path) -> io::Result<()> {
    Ok(())
}

#[cfg(all(test, unix))]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn mode(path: &Path) -> u32 {
        std::fs::metadata(path).unwrap().permissions().mode() & 0o777
    }

    #[test]
    fn b822_schluessel_ist_privat_und_ueber_neustarts_stabil() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("audit.key");

        let first = IdKey::load_or_create(&path)
            .unwrap()
            .pseudonym("akten", "max@example.org");
        let again = IdKey::load_or_create(&path)
            .unwrap()
            .pseudonym("akten", "max@example.org");

        assert_eq!(first, again);
        assert_eq!(mode(&path), 0o600);
        assert_eq!(std::fs::read(&path).unwrap().len(), KEY_LEN);
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1, "Rest");
        assert!(
            first.starts_with(PSEUDONYM_PREFIX) && !first.contains("max"),
            "{first}"
        );
    }

    #[test]
    fn b822_pseudonym_haengt_an_schluessel_collection_und_id() {
        let dir = tempfile::tempdir().unwrap();
        let a = IdKey::load_or_create(&dir.path().join("a")).unwrap();
        let b = IdKey::load_or_create(&dir.path().join("b")).unwrap();
        assert_ne!(a.pseudonym("c", "id"), b.pseudonym("c", "id"));
        assert_ne!(a.pseudonym("c", "id"), a.pseudonym("d", "id"));
        assert_ne!(a.pseudonym("c", "id"), a.pseudonym("c", "id2"));
    }

    #[test]
    fn b822_unbrauchbarer_schluessel_ist_ein_fehler_und_bleibt_unveraendert() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("audit.key");
        for (bytes, bits) in [
            (vec![7u8; 31], 0o600),
            (vec![7u8; 32], 0o640),
            (vec![], 0o600),
        ] {
            std::fs::write(&path, &bytes).unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(bits)).unwrap();
            let err = IdKey::load_or_create(&path).unwrap_err();
            assert!(err.to_string().contains("audit.key"), "{err}");
            assert_eq!(std::fs::read(&path).unwrap(), bytes);
        }
        assert!(IdKey::load_or_create(&dir.path().join("fehlt/audit.key")).is_err());
    }

    #[test]
    fn b822_altzeilen_mit_klartext_werden_gezaehlt() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("audit.jsonl");
        assert_eq!(count_plaintext_ids(&path).unwrap(), 0);
        std::fs::write(
            &path,
            "{\"doc_id\":\"max\"}\n{\"doc_id\":\"kb3:00\"}\n{\"doc_id\":\"withheld\"}\nkaputt\n",
        )
        .unwrap();
        assert_eq!(count_plaintext_ids(&path).unwrap(), 1);
    }
}
