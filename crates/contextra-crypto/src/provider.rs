//! Austauschbare Schlüsselquellen für den unbeaufsichtigten Start (`D-191`, `B-49a`).

use std::io::Read;
use std::path::{Path, PathBuf};

use contextra_types::ContextraError;
use zeroize::Zeroizing;

use crate::crypto::SecretString;

/// Maximale Größe einer Credential-Datei (4 KiB).
const MAX_CREDENTIAL_BYTES: usize = 4096;
/// Mindestlänge des Geheimnisses in Bytes (32 Zufallsbytes).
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

#[cfg(unix)]
fn read_credential_unix(
    cred_path: &Path,
    ctx: &KeyResolveContext<'_>,
) -> Result<SecretString, ContextraError> {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};

    let canon_data_dir = canonicalize_existing_ancestor(ctx.data_dir)?;
    let data_dev = std::fs::metadata(&canon_data_dir)?.dev();

    let file = std::fs::File::open(cred_path)?;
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

    let canon_file = std::fs::canonicalize(cred_path)?;
    if canon_file.starts_with(&canon_data_dir) {
        return Err(ContextraError::PolicyViolation(
            "Credential-Datei darf nicht innerhalb von data_dir liegen".into(),
        ));
    }

    if meta.dev() == data_dev {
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

    let mut raw = Zeroizing::new(Vec::new());
    let read_limit = (MAX_CREDENTIAL_BYTES as u64).saturating_add(1);
    (&file).take(read_limit).read_to_end(&mut raw)?;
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

    let text = Zeroizing::new(String::from_utf8(std::mem::take(&mut *raw)).map_err(|_| {
        ContextraError::invalid_input("Credential-Datei enthält kein gültiges UTF-8")
    })?);
    if text.len() < MIN_SECRET_BYTES {
        return Err(ContextraError::invalid_input(
            "Credential-Geheimnis muss mindestens 32 Bytes lang sein",
        ));
    }

    Ok(SecretString::new(text.as_str().to_owned()))
}

#[cfg(unix)]
fn canonicalize_existing_ancestor(path: &Path) -> Result<PathBuf, ContextraError> {
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()?.join(path)
    };
    let mut current: Option<&Path> = Some(abs.as_path());
    while let Some(candidate) = current {
        if candidate.exists() {
            return Ok(std::fs::canonicalize(candidate)?);
        }
        current = candidate.parent();
    }
    Err(ContextraError::invalid_input(
        "Kein existierender Vorfahre für data_dir gefunden",
    ))
}
