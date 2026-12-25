//! Auflösung von Datenverzeichnis und Umgebung (CL-7, CL-10, CL-20).
//!
//! Dies ist der einzige Leser der Umgebung in der CLI. Die Auflösung ist eine reine
//! Funktion über injizierte Umgebung und Plattform, damit sie ohne Prozess testbar ist.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::error::CliError;
use crate::EmbedderArgs;

use contextra::builder::DeploymentProfile;
use contextra::provider::{ProviderConfig, ProviderKind};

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

/// Löst die Embedding-Provider-Konfiguration auf: Argument vor `CONTEXTRA_EMBEDDER`
/// vor `CONTEXTRA_EMBEDDING_PROVIDER`; `none` = degradiert.
///
/// # Errors
/// Exit 2 (`Input`), wenn Anbietername oder Umgebung ungültig sind.
pub fn resolve_provider(
    embed: &EmbedderArgs,
    env: &BTreeMap<String, String>,
) -> Result<ProviderConfig, CliError> {
    let provider_hint =
        "Provider prüfen: --embedder ollama|openai|none oder CONTEXTRA_EMBEDDING_PROVIDER";
    let mut config = ProviderConfig::from_env(env)
        .map_err(|e| CliError::input(e.to_string(), provider_hint.into()))?;
    if let Some(name) = &embed.embedder {
        config.kind = name
            .parse::<ProviderKind>()
            .map_err(|e| CliError::input(e.to_string(), provider_hint.into()))?;
    }
    if let Some(url) = &embed.embed_url {
        config.base_url = Some(url.clone());
    }
    if let Some(model) = &embed.embed_model {
        config.model = Some(model.clone());
    }
    Ok(config)
}

/// Löst das Betriebsprofil auf: `--profile` vor `CONTEXTRA_PROFILE` vor `Standard`
/// (`B-598`, `B-812`, `SPEC §9.2`).
///
/// # Errors
/// Exit 2 (`Input`) bei unbekanntem Profilnamen.
pub fn resolve_profile(
    arg: Option<&str>,
    env: &BTreeMap<String, String>,
) -> Result<DeploymentProfile, CliError> {
    let raw = match arg {
        Some(value) => Some(value),
        None => env
            .get("CONTEXTRA_PROFILE")
            .map(String::as_str)
            .filter(|v| !v.is_empty()),
    };
    let Some(name) = raw else {
        return Ok(DeploymentProfile::Standard);
    };
    match name.trim().to_ascii_lowercase().as_str() {
        "micro" => Ok(DeploymentProfile::Micro),
        "edge" => Ok(DeploymentProfile::Edge),
        "standard" => Ok(DeploymentProfile::Standard),
        "regulated" => Ok(DeploymentProfile::Regulated),
        _ => Err(CliError::input(
            format!("unbekanntes Betriebsprofil `{name}`"),
            "gültige Profile: micro, edge, standard, regulated (--profile oder CONTEXTRA_PROFILE)"
                .to_string(),
        )),
    }
}

/// Legt das Datenverzeichnis samt fehlenden Eltern an (Unix: Modus 0700).
///
/// # Errors
/// Exit 1 (Internal), wenn das Anlegen scheitert; der Fehler wird nicht verschluckt.
pub fn ensure_data_dir(path: &Path) -> Result<(), CliError> {
    contextra_mcp::key_source::create_data_dir(path).map_err(|e| {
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
        assert_eq!(got, std::path::absolute("/arg/dir").unwrap());
        let got = resolve_data_dir(None, &e, Platform::Linux, Path::new("/")).unwrap();
        assert_eq!(got, std::path::absolute("/env/dir").unwrap());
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

    #[test]
    fn provider_argument_beats_env_and_unknown_is_rejected() {
        let env = env(&[("CONTEXTRA_EMBEDDING_PROVIDER", "ollama")]);
        let embed = |name: Option<&str>| EmbedderArgs {
            embedder: name.map(str::to_string),
            embed_url: None,
            embed_model: None,
        };
        let kind = |e: &EmbedderArgs| resolve_provider(e, &env).map(|c| c.kind);
        assert_eq!(kind(&embed(None)), Ok(ProviderKind::Ollama));
        assert_eq!(kind(&embed(Some("openai"))), Ok(ProviderKind::OpenAi));
        assert_eq!(kind(&embed(Some("none"))), Ok(ProviderKind::None));
        assert!(kind(&embed(Some("onxx"))).is_err());
        assert_eq!(
            resolve_provider(&embed(None), &BTreeMap::new()).map(|c| c.kind),
            Ok(ProviderKind::None)
        );
    }

    #[test]
    fn provider_url_and_model_arguments_beat_env() {
        let env = env(&[
            ("CONTEXTRA_EMBEDDING_BASE_URL", "http://127.0.0.1:1"),
            ("CONTEXTRA_EMBEDDING_MODEL", "env-modell"),
        ]);
        let mut e = EmbedderArgs {
            embedder: Some("ollama".to_string()),
            embed_url: None,
            embed_model: Some("arg-modell".to_string()),
        };
        let config = resolve_provider(&e, &env).unwrap();
        assert_eq!(config.base_url.as_deref(), Some("http://127.0.0.1:1"));
        assert_eq!(config.model.as_deref(), Some("arg-modell"));
        e.embed_url = Some("http://127.0.0.1:2".to_string());
        let config = resolve_provider(&e, &env).unwrap();
        assert_eq!(config.base_url.as_deref(), Some("http://127.0.0.1:2"));
    }

    #[test]
    fn resolve_profile_uses_arg_then_env_then_standard_and_rejects_unknown() {
        let empty = BTreeMap::new();
        assert_eq!(
            resolve_profile(None, &empty).unwrap(),
            DeploymentProfile::Standard
        );
        for (raw, expected) in [
            ("micro", DeploymentProfile::Micro),
            ("edge", DeploymentProfile::Edge),
            ("standard", DeploymentProfile::Standard),
            ("regulated", DeploymentProfile::Regulated),
            ("REGULATED", DeploymentProfile::Regulated),
        ] {
            assert_eq!(resolve_profile(Some(raw), &empty).unwrap(), expected);
        }

        let env_reg = env(&[("CONTEXTRA_PROFILE", "regulated")]);
        assert_eq!(
            resolve_profile(None, &env_reg).unwrap(),
            DeploymentProfile::Regulated
        );
        // CLI-Argument schlägt Umgebungsvariable.
        assert_eq!(
            resolve_profile(Some("edge"), &env_reg).unwrap(),
            DeploymentProfile::Edge
        );
        // Unbekannter Wert -> Exit 2 (Input).
        let err = resolve_profile(Some("unbekannt"), &empty).unwrap_err();
        assert_eq!(err.exit_code(), 2);
        let env_bad = env(&[("CONTEXTRA_PROFILE", "unbekannt")]);
        let err_env = resolve_profile(None, &env_bad).unwrap_err();
        assert_eq!(err_env.exit_code(), 2);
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
