//! Schlüsselquelle und Datenverzeichnis für die Binary-Ränder (`contextra`, `contextra-mcp-server`).
//!
//! Das Geheimnis kommt nie als Argument (Prozessliste) und wird nie geloggt: entweder aus
//! einer geschützten Datei (Rechte, Eigentümer und Lage prüft die Fassade) oder aus der
//! Umgebung. Argumente nennen nur den Pfad der Datei.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::Path;
use std::sync::Arc;

use contextra::{ContextraBuilder, ContextraError, CredentialFileProvider, SameDevicePolicy};

/// Pfad der Schlüsseldatei.
pub const KEY_FILE_VAR: &str = "CONTEXTRA_KEY_FILE";
/// Passphrase direkt aus der Umgebung.
pub const PASSPHRASE_VAR: &str = "CONTEXTRA_PASSPHRASE";

/// Liest die beiden Schlüsselvariablen der Prozessumgebung.
///
/// # Errors
/// `InvalidInput`, wenn ein Wert kein UTF-8 ist: Ihn zu übergehen legte einen
/// unverschlüsselten Store an.
pub fn process_key_env() -> Result<BTreeMap<String, String>, ContextraError> {
    key_env(std::env::vars_os())
}

fn key_env(
    vars: impl Iterator<Item = (OsString, OsString)>,
) -> Result<BTreeMap<String, String>, ContextraError> {
    let mut found = BTreeMap::new();
    for (name, value) in vars {
        for key in [KEY_FILE_VAR, PASSPHRASE_VAR] {
            if name.as_os_str() == key {
                let value = value.to_str().ok_or_else(|| {
                    ContextraError::InvalidInput(format!("{key} ist kein gültiges UTF-8").into())
                })?;
                found.insert(key.to_string(), value.to_string());
            }
        }
    }
    Ok(found)
}

/// `true`, wenn die Umgebung eine Schlüsselquelle benennt.
fn has_key(env: &BTreeMap<String, String>) -> bool {
    env.contains_key(KEY_FILE_VAR) || env.contains_key(PASSPHRASE_VAR)
}

/// Überträgt ein `--key-file`-Argument in die Umgebung; das Argument geht beiden
/// Variablen vor.
///
/// # Errors
/// `InvalidInput`, wenn der Pfad kein UTF-8 ist.
pub fn apply_key_file_arg(
    env: &mut BTreeMap<String, String>,
    path: OsString,
) -> Result<(), ContextraError> {
    let path = path.into_string().map_err(|_| {
        ContextraError::InvalidInput("Pfad der Schlüsseldatei ist kein gültiges UTF-8".into())
    })?;
    env.remove(PASSPHRASE_VAR);
    env.insert(KEY_FILE_VAR.to_string(), path);
    Ok(())
}

/// Setzt am Builder die Verschlüsselung, falls die Umgebung eine Schlüsselquelle benennt.
///
/// # Errors
/// `InvalidInput`, wenn beide Quellen gesetzt sind oder der Dateipfad leer ist. Eine
/// gesetzte, aber leere Passphrase weist `build` ab.
pub fn with_key_source(
    builder: ContextraBuilder,
    env: &BTreeMap<String, String>,
) -> Result<ContextraBuilder, ContextraError> {
    match (env.get(KEY_FILE_VAR), env.get(PASSPHRASE_VAR)) {
        (Some(_), Some(_)) => Err(ContextraError::InvalidInput(
            format!("{KEY_FILE_VAR} und {PASSPHRASE_VAR} schließen sich aus").into(),
        )),
        (Some(path), None) if path.is_empty() => Err(ContextraError::InvalidInput(
            format!("{KEY_FILE_VAR} ist leer").into(),
        )),
        (Some(path), None) => Ok(builder.with_key_provider(
            Arc::new(CredentialFileProvider::new(path)),
            SameDevicePolicy::Warn,
        )),
        (None, Some(passphrase)) => Ok(builder.with_encryption_passphrase(passphrase.clone())),
        (None, None) => Ok(builder),
    }
}

/// Ergänzt beim Öffnen mit Schlüssel den Hinweis auf einen unverschlüsselt angelegten Bestand
/// (`B-857`: Der Store nennt in dem Fall nur ein fehlendes `keys.hdr`).
pub fn explain_open_error(error: ContextraError, env: &BTreeMap<String, String>) -> ContextraError {
    match error {
        ContextraError::UnsupportedStoreVersion { .. } if has_key(env) => {
            ContextraError::InvalidInput(
                format!(
                    "Schlüssel angegeben, aber der Bestand ist nicht als verschlüsselter Store \
                     lesbar (unverschlüsselt angelegt?): {error}"
                )
                .into(),
            )
        }
        other => other,
    }
}

/// Legt das Datenverzeichnis samt fehlenden Eltern an (Unix: Modus 0700).
///
/// # Errors
/// I/O-Fehler des Anlegens.
pub fn create_data_dir(path: &Path) -> std::io::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(path)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    const GEHEIM: &str = "ein-geheimnis-mit-mindestens-32-bytes-laenge";

    fn env(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect()
    }

    async fn open(dir: &Path, env: &BTreeMap<String, String>) -> Result<(), ContextraError> {
        let db = with_key_source(contextra::builder(dir), env)?
            .build()
            .await
            .map_err(|e| explain_open_error(e, env))?;
        db.close().await
    }

    #[test]
    fn argument_beats_both_variables() {
        let mut e = env(&[(PASSPHRASE_VAR, GEHEIM), (KEY_FILE_VAR, "/alt")]);
        apply_key_file_arg(&mut e, "/neu".into()).unwrap();
        assert_eq!(e, env(&[(KEY_FILE_VAR, "/neu")]));
    }

    #[test]
    fn conflicting_or_empty_sources_are_rejected_without_the_secret() {
        for bad in [
            env(&[(PASSPHRASE_VAR, GEHEIM), (KEY_FILE_VAR, "/k")]),
            env(&[(KEY_FILE_VAR, "")]),
        ] {
            let err = with_key_source(contextra::builder("/tmp/x"), &bad)
                .err()
                .unwrap();
            assert!(!err.to_string().contains(GEHEIM), "{err}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn non_utf8_passphrase_is_an_error_not_absent() {
        use std::os::unix::ffi::OsStringExt;
        let vars = [(
            OsString::from(PASSPHRASE_VAR),
            OsString::from_vec(vec![0xff, 0xfe]),
        )];
        assert!(key_env(vars.into_iter()).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn data_dir_is_private() {
        use std::os::unix::fs::PermissionsExt;
        let base = tempfile::tempdir().unwrap();
        let dir = base.path().join("a").join("b");
        create_data_dir(&dir).unwrap();
        let mode = std::fs::metadata(&dir).unwrap().permissions().mode();
        assert_eq!(mode & 0o077, 0, "{mode:o}");
    }

    #[tokio::test]
    async fn encrypted_store_needs_the_key_and_plain_store_refuses_one() {
        let keyed = env(&[(PASSPHRASE_VAR, GEHEIM)]);
        let none = BTreeMap::new();

        let encrypted = tempfile::tempdir().unwrap();
        open(encrypted.path(), &keyed).await.unwrap();
        let err = open(encrypted.path(), &none).await.unwrap_err();
        assert!(err.to_string().contains("verschlüsselt"), "{err}");
        let falsch = env(&[(PASSPHRASE_VAR, "ein-anderes-geheimnis-mit-32-bytes-laenge")]);
        let err = open(encrypted.path(), &falsch).await.unwrap_err();
        assert!(!err.to_string().contains("ein-anderes"), "{err}");
        open(encrypted.path(), &keyed).await.unwrap();

        let plain = tempfile::tempdir().unwrap();
        open(plain.path(), &none).await.unwrap();
        let err = open(plain.path(), &keyed).await.unwrap_err();
        assert!(
            err.to_string().contains("unverschlüsselt angelegt"),
            "{err}"
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn key_file_with_open_permissions_is_refused() {
        use std::os::unix::fs::PermissionsExt;
        let base = tempfile::tempdir().unwrap();
        let key = base.path().join("key");
        std::fs::write(&key, GEHEIM).unwrap();
        let data = base.path().join("data");
        create_data_dir(&data).unwrap();
        let e = env(&[(KEY_FILE_VAR, key.to_str().unwrap())]);

        std::fs::set_permissions(&key, std::fs::Permissions::from_mode(0o644)).unwrap();
        let err = open(&data, &e).await.unwrap_err();
        assert!(!err.to_string().contains(GEHEIM), "{err}");
        std::fs::set_permissions(&key, std::fs::Permissions::from_mode(0o600)).unwrap();
        open(&data, &e).await.unwrap();
    }
}
