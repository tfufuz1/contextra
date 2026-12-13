//! Auflösung von Datenverzeichnis und Umgebung (CL-7, CL-10, CL-20).
//!
//! Dies ist der einzige Leser der Umgebung in der CLI. Die Auflösung ist eine reine
//! Funktion über injizierte Umgebung und Plattform, damit sie ohne Prozess testbar ist.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::error::CliError;

/// Name des Datenverzeichnisses im Standardpfad.
const APP_DIR: &str = "contextra";
/// Name des Verzeichnisses aus früheren Versionen (relativ zum Arbeitsverzeichnis).
pub const LEGACY_DIR: &str = "contextra_data";

/// Zielplattform für den Standardpfad.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Linux,
    MacOs,
    Windows,
}

impl Platform {
    /// Plattform des laufenden Binaries.
    pub fn current() -> Self {
        if cfg!(target_os = "windows") {
            Self::Windows
        } else if cfg!(target_os = "macos") {
            Self::MacOs
        } else {
            Self::Linux
        }
    }
}

/// Löst das Datenverzeichnis auf: Argument vor `CONTEXTRA_DATA_DIR` vor Standardpfad.
///
/// `cwd` dient nur dem Legacy-Hinweis: liegt dort ein altes `contextra_data`, ohne dass
/// ein Pfad angegeben wurde, bricht die Auflösung ab, statt still zu wechseln.
///
/// # Errors
/// Exit 2, wenn `HOME` bzw. `LOCALAPPDATA` für den Standardpfad fehlt, oder wenn das
/// Legacy-Verzeichnis gefunden wurde.
pub fn resolve_data_dir(
    arg: Option<PathBuf>,
    env: &BTreeMap<String, String>,
    platform: Platform,
    cwd: &Path,
) -> Result<PathBuf, CliError> {
    let path = match arg {
        Some(path) => path,
        None => match env.get("CONTEXTRA_DATA_DIR").filter(|v| !v.is_empty()) {
            Some(value) => PathBuf::from(value),
            None => {
                if cwd.join(LEGACY_DIR).exists() {
                    return Err(CliError::input(
                        format!("altes Datenverzeichnis `{LEGACY_DIR}` im Arbeitsverzeichnis gefunden"),
                        format!("mit --data-dir {LEGACY_DIR} weiter verwenden oder umbenennen/verschieben"),
                    ));
                }
                default_data_dir(env, platform)?
            }
        },
    };
    std::path::absolute(&path).map_err(|e| {
        CliError::input(
            format!("Datenverzeichnis `{}` nicht auflösbar: {e}", path.display()),
            "einen vorhandenen absoluten oder relativen Pfad angeben".to_string(),
        )
    })
}

/// Standardpfad je Plattform (PLAN §4).
fn default_data_dir(
    env: &BTreeMap<String, String>,
    platform: Platform,
) -> Result<PathBuf, CliError> {
    let non_empty = |key: &str| env.get(key).filter(|v| !v.is_empty());
    let missing = |var: &str| {
        CliError::input(
            format!("Standard-Datenverzeichnis nicht bestimmbar: `{var}` fehlt"),
            format!("--data-dir <PFAD> angeben oder {var} setzen"),
        )
    };
    let base = match platform {
        Platform::Linux => match non_empty("XDG_DATA_HOME").filter(|v| v.starts_with('/')) {
            Some(xdg) => PathBuf::from(xdg),
            None => PathBuf::from(non_empty("HOME").ok_or_else(|| missing("HOME"))?)
                .join(".local/share"),
        },
        Platform::MacOs => PathBuf::from(non_empty("HOME").ok_or_else(|| missing("HOME"))?)
            .join("Library/Application Support"),
        Platform::Windows => {
            PathBuf::from(non_empty("LOCALAPPDATA").ok_or_else(|| missing("LOCALAPPDATA"))?)
        }
    };
    Ok(base.join(APP_DIR))
}

/// Legt das Datenverzeichnis samt fehlenden Eltern an (Unix: Modus 0700).
///
/// # Errors
/// Exit 1 (Internal), wenn das Anlegen scheitert; der Fehler wird nicht verschluckt.
pub fn ensure_data_dir(path: &Path) -> Result<(), CliError> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(path).map_err(|e| {
        CliError::internal(
            format!("Datenverzeichnis `{}` nicht anlegbar: {e}", path.display()),
            "Pfad und Schreibrechte prüfen oder --data-dir angeben".to_string(),
        )
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn env(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn argument_beats_env_and_default() {
        let e = env(&[("CONTEXTRA_DATA_DIR", "/env/dir")]);
        let got =
            resolve_data_dir(Some("/arg/dir".into()), &e, Platform::Linux, Path::new("/")).unwrap();
        assert_eq!(got, PathBuf::from("/arg/dir"));
        let got = resolve_data_dir(None, &e, Platform::Linux, Path::new("/")).unwrap();
        assert_eq!(got, PathBuf::from("/env/dir"));
    }

    #[test]
    fn linux_default_uses_xdg_or_home() {
        let xdg = env(&[("XDG_DATA_HOME", "/x"), ("HOME", "/h")]);
        assert_eq!(
            default_data_dir(&xdg, Platform::Linux).unwrap(),
            PathBuf::from("/x/contextra")
        );
        let relative_xdg = env(&[("XDG_DATA_HOME", "rel"), ("HOME", "/h")]);
        assert_eq!(
            default_data_dir(&relative_xdg, Platform::Linux).unwrap(),
            PathBuf::from("/h/.local/share/contextra")
        );
    }

    #[test]
    fn missing_home_is_input_error_not_relative_path() {
        let e = env(&[]);
        let err = default_data_dir(&e, Platform::Linux).unwrap_err();
        assert_eq!(err.exit_code(), 2);
        assert!(err.message().contains("HOME"));
    }

    #[test]
    fn macos_and_windows_defaults() {
        let mac = env(&[("HOME", "/Users/a")]);
        assert_eq!(
            default_data_dir(&mac, Platform::MacOs).unwrap(),
            PathBuf::from("/Users/a/Library/Application Support/contextra")
        );
        let win = env(&[("LOCALAPPDATA", "C:\\L")]);
        assert_eq!(
            default_data_dir(&win, Platform::Windows).unwrap(),
            PathBuf::from("C:\\L").join("contextra")
        );
    }

    #[test]
    fn legacy_dir_is_reported_not_silently_used() {
        let dir = tempfile_dir("legacy");
        std::fs::create_dir_all(dir.join(LEGACY_DIR)).unwrap();
        let err =
            resolve_data_dir(None, &env(&[("HOME", "/h")]), Platform::Linux, &dir).unwrap_err();
        assert_eq!(err.exit_code(), 2);
        assert!(err.message().contains(LEGACY_DIR));
        // Mit Argument ist der Legacy-Pfad ausdrücklich gewählt und kein Fehler.
        assert!(
            resolve_data_dir(Some(LEGACY_DIR.into()), &env(&[]), Platform::Linux, &dir).is_ok()
        );
    }

    #[test]
    fn ensure_creates_missing_parents() {
        let dir = tempfile_dir("ensure").join("a").join("b");
        ensure_data_dir(&dir).unwrap();
        assert!(dir.is_dir());
    }

    fn tempfile_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("contextra-cli-{name}-{}", std::process::id()));
        if dir.exists() {
            std::fs::remove_dir_all(&dir).unwrap();
        }
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
}
