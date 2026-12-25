//! Austauschbare Schlüsselquellen für den unbeaufsichtigten Start (`D-191`, `B-49a`).

#[cfg(unix)]
use std::io::Read;
use std::path::{Path, PathBuf};

use contextra_types::ContextraError;
#[cfg(unix)]
use zeroize::Zeroizing;

use crate::crypto::SecretString;

/// Maximale Größe einer Credential-Datei (4 KiB).
#[cfg(unix)]
const MAX_CREDENTIAL_BYTES: usize = 4096;
/// Mindestlänge des Geheimnisses in Bytes (32 Zufallsbytes).
#[cfg(unix)]
const MIN_SECRET_BYTES: usize = 32;

/// Richtlinie, wenn die Credential-Datei auf demselben Dateisystem wie `data_dir` liegt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SameDevicePolicy {
    /// Zulassen (z. B. `Standard`-Profil).
    Allow,
    /// Zulassen und Warnung protokollieren (`Edge`-Profil).
    Warn,
    /// Mit [`ContextraError::PolicyViolation`] ablehnen (`Regulated`-Profil).
    Reject,
}

/// Kontext für das Auflösen eines Geheimnisses über [`KeyProvider`].
#[derive(Debug, Clone, Copy)]
pub struct KeyResolveContext<'a> {
    /// Datenverzeichnis des Stores (für Pfad- und Geräteprüfung).
    pub data_dir: &'a Path,
    /// Umgang mit Credential-Dateien auf demselben Gerät wie `data_dir`.
    pub same_device: SameDevicePolicy,
}

/// Port für austauschbare Schlüsselquellen (`D-191`).
pub trait KeyProvider: Send + Sync {
    /// Liefert das Geheimnis für die Schlüsselableitung; der Aufrufer hält es in [`SecretString`].
    fn secret(&self, ctx: &KeyResolveContext<'_>) -> Result<SecretString, ContextraError>;
}

/// Schlüsselquelle aus einer direkt übergebenen Passphrase.
pub struct PassphraseProvider {
    secret: SecretString,
}

impl PassphraseProvider {
    /// Erzeugt einen Anbieter aus einer Passphrase; sie wird intern als [`SecretString`] geschützt.
    pub fn new(passphrase: impl Into<String>) -> Self {
        Self {
            secret: SecretString::new(passphrase.into()),
        }
    }

    /// Erzeugt einen Anbieter aus einem bereits geschützten [`SecretString`].
    pub fn from_secret(secret: SecretString) -> Self {
        Self { secret }
    }
}

impl std::fmt::Debug for PassphraseProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PassphraseProvider(***REDACTED***)")
    }
}

impl KeyProvider for PassphraseProvider {
    fn secret(&self, _ctx: &KeyResolveContext<'_>) -> Result<SecretString, ContextraError> {
        Ok(SecretString::new(self.secret.expose().to_owned()))
    }
}

/// Schlüsselquelle über einen Aufrufer-Callback (z. B. OS-Keyring, DPAPI oder PKCS#11).
pub struct CallbackKeyProvider<F> {
    callback: F,
}

impl<F> CallbackKeyProvider<F>
where
    F: Fn() -> Result<SecretString, ContextraError> + Send + Sync,
{
    /// Erzeugt einen Callback-Anbieter.
    pub fn new(callback: F) -> Self {
        Self { callback }
    }
}

impl<F> std::fmt::Debug for CallbackKeyProvider<F> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("CallbackKeyProvider(<fn>)")
    }
}

impl<F> KeyProvider for CallbackKeyProvider<F>
where
    F: Fn() -> Result<SecretString, ContextraError> + Send + Sync,
{
    fn secret(&self, _ctx: &KeyResolveContext<'_>) -> Result<SecretString, ContextraError> {
        (self.callback)()
    }
}

/// Schlüsselquelle aus einer geschützten Credential-Datei (z. B. `systemd-creds`, max. 4 KiB).
#[derive(Debug, Clone)]
pub struct CredentialFileProvider {
    path: PathBuf,
}

impl CredentialFileProvider {
    /// Erzeugt einen Anbieter für den angegebenen Dateipfad.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Gibt den konfigurierten Dateipfad zurück.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl KeyProvider for CredentialFileProvider {
    fn secret(&self, ctx: &KeyResolveContext<'_>) -> Result<SecretString, ContextraError> {
        #[cfg(not(unix))]
        {
            let _ = ctx;
            Err(ContextraError::capability_unsupported(
                "credential_file",
                "CredentialFileProvider erfordert Unix-Dateiberechtigungs- und Geräteprüfung",
            ))
        }
        #[cfg(unix)]
        {
            read_credential_unix(&self.path, ctx)
        }
    }
}

/// `true`, wenn Credential-Datei und `data_dir` auf demselben Gerät liegen.
///
/// `overlayfs` ohne `xino` meldet für Dateien das Gerät der darunterliegenden Schicht, für
/// Verzeichnisse das des Overlays; `data_dev` stammt von einem Verzeichnis, deshalb zählt dort
/// auch das Elternverzeichnis der Datei.
#[cfg(unix)]
fn auf_gleichem_geraet(file_dev: u64, parent_dev: u64, data_dev: u64, on_overlay: bool) -> bool {
    file_dev == data_dev || (on_overlay && parent_dev == data_dev)
}

#[cfg(unix)]
fn read_credential_unix(
    cred_path: &Path,
    ctx: &KeyResolveContext<'_>,
) -> Result<SecretString, ContextraError> {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};

    let (canon_data_dir, data_dev) = resolve_data_dir(ctx.data_dir)?;

    let file = open_credential_file(cred_path)?;
    let meta = file.metadata()?;

    if !meta.is_file() {
        return Err(ContextraError::PolicyViolation(
            "Credential-Pfad ist keine reguläre Datei".into(),
        ));
    }
    if meta.permissions().mode() & 0o077 != 0 {
        return Err(ContextraError::PolicyViolation(
            "Credential-Datei hat zu offene Gruppen- oder Weltrechte".into(),
        ));
    }

    let euid = rustix::process::geteuid().as_raw();
    if meta.uid() != euid && meta.uid() != 0 {
        return Err(ContextraError::PolicyViolation(
            "Credential-Datei gehört weder dem Prozessbenutzer noch root".into(),
        ));
    }

    // Die Lageprüfung muss dasselbe Objekt meinen, das oben geöffnet wurde.
    let canon_file = std::fs::canonicalize(cred_path)?;
    let canon_meta = std::fs::metadata(&canon_file)?;
    if (canon_meta.dev(), canon_meta.ino()) != (meta.dev(), meta.ino()) {
        return Err(ContextraError::PolicyViolation(
            "Credential-Pfad wurde während der Prüfung ausgetauscht".into(),
        ));
    }
    if canon_file.starts_with(&canon_data_dir) {
        return Err(ContextraError::PolicyViolation(
            "Credential-Datei darf nicht innerhalb von data_dir liegen".into(),
        ));
    }

    let parent_dev = match canon_file.parent() {
        Some(parent) => std::fs::metadata(parent)?.dev(),
        None => meta.dev(),
    };
    let on_overlay =
        contextra_sys::classify_filesystem(&canon_file) == contextra_sys::SysFsClass::OverlayFs;
    if auf_gleichem_geraet(meta.dev(), parent_dev, data_dev, on_overlay) {
        match ctx.same_device {
            SameDevicePolicy::Allow => {}
            SameDevicePolicy::Warn => {
                tracing::warn!(
                    path = %cred_path.display(),
                    "Credential-Datei liegt auf demselben Gerät wie data_dir"
                );
            }
            SameDevicePolicy::Reject => {
                return Err(ContextraError::PolicyViolation(
                    "Credential-Datei liegt auf demselben Gerät wie data_dir".into(),
                ));
            }
        }
    }

    let mut raw = read_secret_bytes(&file)?;
    if raw.len() > MAX_CREDENTIAL_BYTES {
        return Err(ContextraError::invalid_input(
            "Credential-Datei überschreitet das Limit von 4096 Bytes",
        ));
    }

    if raw.ends_with(b"\r\n") {
        let new_len = raw.len().saturating_sub(2);
        raw.truncate(new_len);
    } else if raw.ends_with(b"\n") {
        let new_len = raw.len().saturating_sub(1);
        raw.truncate(new_len);
    }

    // Geliehen prüfen: `String::from_utf8` gäbe die Bytes im Fehlerwert ungenullt frei.
    let text = std::str::from_utf8(&raw).map_err(|_| {
        ContextraError::invalid_input("Credential-Datei enthält kein gültiges UTF-8")
    })?;
    if text.len() < MIN_SECRET_BYTES {
        return Err(ContextraError::invalid_input(
            "Credential-Geheimnis muss mindestens 32 Bytes lang sein",
        ));
    }

    Ok(SecretString::new(text.to_owned()))
}

/// Liest höchstens ein Byte über dem Limit in einen vorab vollständig reservierten Puffer: Beim
/// Wachsen eines `Vec` bliebe sonst je Umzug eine ungenullte Kopie des Geheimnisses zurück.
#[cfg(unix)]
fn read_secret_bytes(source: impl Read) -> std::io::Result<Zeroizing<Vec<u8>>> {
    let limit = MAX_CREDENTIAL_BYTES.saturating_add(1);
    let mut raw = Zeroizing::new(Vec::with_capacity(limit));
    source.take(limit as u64).read_to_end(&mut raw)?;
    Ok(raw)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    /// Liefert wenige Bytes je Aufruf, wie eine Pipe; so müsste ein kleiner Puffer mehrfach wachsen.
    struct Haeppchen(usize);

    impl Read for Haeppchen {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let n = self.0.min(7).min(buf.len());
            buf.iter_mut().take(n).for_each(|b| *b = b's');
            self.0 -= n;
            Ok(n)
        }
    }

    #[cfg(unix)]
    #[test]
    fn overlayfs_dateigeraet_taeuscht_kein_zweites_geraet_vor() {
        // overlayfs ohne `xino`: Dateien melden das Gerät der Schicht, Verzeichnisse das Overlay.
        assert!(super::auf_gleichem_geraet(144, 143, 143, true));
        // Einzeln eingehängte Datei eines anderen Dateisystems bleibt ein zweites Gerät.
        assert!(!super::auf_gleichem_geraet(50, 143, 143, false));
        // Eigenes Medium auch unter overlayfs.
        assert!(!super::auf_gleichem_geraet(60, 61, 143, true));
        assert!(super::auf_gleichem_geraet(143, 143, 143, false));
    }

    #[test]
    fn geheimnispuffer_waechst_nie() -> std::io::Result<()> {
        for laenge in [1, 100, MAX_CREDENTIAL_BYTES, MAX_CREDENTIAL_BYTES * 3] {
            let raw = read_secret_bytes(Haeppchen(laenge))?;
            assert_eq!(raw.len(), laenge.min(MAX_CREDENTIAL_BYTES + 1));
            assert_eq!(raw.capacity(), MAX_CREDENTIAL_BYTES + 1, "Länge {laenge}");
        }
        Ok(())
    }
}

/// Öffnet ohne zu blockieren (FIFO) und ohne einem Symlink als letzter Komponente zu folgen.
/// Typ, Modus und Eigentümer prüft der Aufrufer am Deskriptor.
#[cfg(unix)]
fn open_credential_file(path: &Path) -> Result<std::fs::File, ContextraError> {
    use rustix::fs::{Mode, OFlags};

    let flags = OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    match rustix::fs::open(path, flags, Mode::empty()) {
        Ok(fd) => Ok(std::fs::File::from(fd)),
        Err(rustix::io::Errno::LOOP) => Err(ContextraError::PolicyViolation(
            "Credential-Pfad darf kein symbolischer Link sein".into(),
        )),
        Err(e) => Err(std::io::Error::from(e).into()),
    }
}

/// Löst `data_dir` auf, auch wenn es noch nicht existiert: kanonischer Vorfahre plus der
/// lexikalische Rest. Liefert den Pfad und die Gerätenummer des existierenden Vorfahren.
#[cfg(unix)]
fn resolve_data_dir(path: &Path) -> Result<(PathBuf, u64), ContextraError> {
    use std::os::unix::fs::MetadataExt;
    use std::path::Component;

    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()?.join(path)
    };
    for candidate in abs.ancestors() {
        // `symlink_metadata`: ein hängender Symlink existiert und darf nicht als "fehlt" gelten.
        match std::fs::symlink_metadata(candidate) {
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e.into()),
        }
        let mut resolved = std::fs::canonicalize(candidate)?;
        let dev = std::fs::metadata(&resolved)?.dev();
        let rest = abs.strip_prefix(candidate).map_err(|_| {
            ContextraError::invalid_input("data_dir ist nicht relativ zu seinem Vorfahren")
        })?;
        for component in rest.components() {
            match component {
                Component::Normal(name) => resolved.push(name),
                Component::CurDir => {}
                _ => {
                    return Err(ContextraError::invalid_input(
                        "data_dir enthält '..' hinter einem noch nicht existierenden Verzeichnis",
                    ))
                }
            }
        }
        return Ok((resolved, dev));
    }
    Err(ContextraError::invalid_input(
        "Kein existierender Vorfahre für data_dir gefunden",
    ))
}
