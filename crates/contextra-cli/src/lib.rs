//! Argumentbehandlung des Binaries `contextra`.

#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::path::PathBuf;

use contextra::{DerivedPolicy, ErasureReason};

pub mod commands;
pub mod config;
pub mod error;
pub mod mcp;
pub mod output;

/// Standard-Collection, wenn `--collection` fehlt.
pub const DEFAULT_COLLECTION: &str = "default";
/// Standard-Trefferanzahl bei `search`, wenn `-k` fehlt.
pub const DEFAULT_SEARCH_K: usize = 10;

/// Aufrufhilfe.
pub const USAGE: &str = "\
Nutzung:
  contextra ingest <ORDNER|DATEI> [--data-dir <PFAD>] [--collection <NAME>] [--json] [--embedder ollama|openai|none] [--embed-url <URL>] [--embed-model <NAME>]
  contextra search <FRAGE> [--data-dir <PFAD>] [--collection <NAME>] [-k <N>] [--json] [--embedder ollama|openai|none] [--embed-url <URL>] [--embed-model <NAME>]
  contextra erase <QUELLE>... [--stage purged|retired|crypto-erased] [--reason <GRUND>] [--cascade|--keep-derived --confirm-keep-derived] [--data-dir <PFAD>] [--collection <NAME>] [--report <DATEI.json>] [--json]
  contextra erase <QUELLE>... --dry-run [--cascade|--keep-derived] [--data-dir <PFAD>] [--collection <NAME>] [--json]
  contextra erase --resume [--data-dir <PFAD>] [--json]
  contextra drop-collection <COLLECTION> [--reason <GRUND>] [--cascade|--keep-derived --confirm-keep-derived] [--data-dir <PFAD>] [--json]
  contextra erase-tenant [--reason <GRUND>] [--cascade|--keep-derived --confirm-keep-derived] [--data-dir <PFAD>] [--json]
  contextra purge [--data-dir <PFAD>] [--json]
  contextra delete <QUELLE> [--cascade|--keep-derived --confirm-keep-derived] [--data-dir <PFAD>] [--collection <NAME>] [--report <DATEI.json>] [--json]
  contextra verify-erased <QUELLE> [--collection <NAME>] [--proof-out <PFAD>] [--data-dir <PFAD>] [--json]
  contextra verify-erased --bytes <BYTEFOLGE> [--data-dir <PFAD>] [--json]
  contextra verify-proof <BELEG-DATEI> --pubkey <PFAD-ODER-HEX> --store-id <HEX> [--json]
  contextra doctor [--data-dir <PFAD>] [--json] [--embedder ollama|openai|none] [--embed-url <URL>] [--embed-model <NAME>]
  contextra wal inspect [--data-dir <PFAD>] [--json]
  contextra wal repair [--data-dir <PFAD>] [--confirm]
  contextra reembed [--data-dir <PFAD>] [--collection <NAME>] [--embedder ollama|openai|none] [--embed-url <URL>] [--embed-model <NAME>]
  contextra mcp [--data-dir <PFAD>] [--allow-write] [--allow-erase] [--embedder ollama|openai|none] [--embed-url <URL>] [--embed-model <NAME>]

Betriebsprofil: Alle Befehle, die den Store öffnen, akzeptieren global --profile
micro|edge|standard|regulated (Fallback: Umgebungsvariable CONTEXTRA_PROFILE, Standard:
standard). Im Profil regulated gelten fail-closed: 24-Stunden-Löschfrist, Synced-WAL und
Ablehnung von Copy-on-Write-Dateisystemen.

Verschlüsselung: Alle Befehle, die den Store öffnen, nehmen --key-file <PFAD> (Datei nur für
den Eigentümer lesbar, außerhalb des Datenverzeichnisses, mindestens 32 Bytes) oder die
Umgebungsvariable CONTEXTRA_KEY_FILE bzw. CONTEXTRA_PASSPHRASE. Ein Store bleibt, wie er
angelegt wurde: verschlüsselt ohne Schlüssel und unverschlüsselt mit Schlüssel werden abgewiesen.

Exit-Codes von doctor und wal inspect: 0 gesund, 6 Embedder nicht erreichbar (degradiert),
7 WAL-Befund (Fehler oder auffälliger Tail). wal repair und reembed sind noch nicht
verfügbar (B-39, B-26) und enden mit Exit 1, ohne Daten zu verändern.

Hinweis zum Löschen:
  erase entfernt physisch (--stage purged, Standard) oder blendet nur aus (--stage retired:
  die Bytes bleiben auf der Platte). delete blendet eine Quelle ausschließlich logisch aus
  (Retired, wie `erase --stage retired`); für physische Entfernung `erase --stage purged`
  oder `purge` verwenden.
  Aus einer Quelle abgeleitete Dokumente halten deren Löschung auf, bis --cascade sie
  mitlöscht oder --keep-derived --confirm-keep-derived sie ausdrücklich behält (B-765: nur
  zulässig, wenn behaltene Ableitungen anonymisiert sind oder auf eigener Rechtsgrundlage
  beruhen). GRUND: user_request (Standard), legal_request, retention_expiry,
  operator_action, tenant_offboarding.
  drop-collection entfernt eine gesamte Collection (außer \"default\") physisch; erase-tenant
  entfernt den gesamten Mandanten einschließlich \"default\".
  erase --resume setzt angenommene, noch offene Löschungen fort.
  purge entfernt alle mit delete oder --stage retired ausgeblendeten Quellen und
  überschriebenen Fassungen aller Collections physisch. Ein laufender mcp-Server tut das
  von selbst im Abstand der halben Löschfrist (7 Tage, im Profil regulated 24 Stunden).
  disk_check=sample_clean heißt: Der Plattenscan fand keine Stichprobe der gelöschten Texte.
  verify-erased belegt die Löschung einer Quelle aus Löschjournal und Bestand: 0 belegt
  gelöscht, 3 unbekannt, 7 nicht (vollständig) gelöscht, 10 Sperre (LegalHold). --proof-out
  exportiert den signierten DeletionProofV4 (TLV), nur bei belegter Löschung. --bytes sucht
  nur eine Bytefolge und belegt keine Löschung: 0 kein Treffer, 7 Treffer oder nicht prüfbar
  (verschlüsselt, leer oder Kopie unter zweitem Dateinamen).
  --report und --proof-out müssen außerhalb des Datenverzeichnisses liegen.
  verify-proof prüft eine DeletionProofV4-Datei offline ohne geöffnete Datenbank gegen
  --pubkey (64 Hex-Zeichen oder Pfad zu 32-Byte-/64-Hex-Datei) und --store-id (32 Hex-Zeichen):
  0 gültig, 8 ungültig oder manipuliert.
  Garantie gilt für die Dateien im data_dir, nicht für Sicherungen oder Dateisystem-Snapshots.";

/// Gemeinsame Embedding-Optionen für `mcp`, `ingest` und `search`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct EmbedderArgs {
    /// `ollama`, `openai` oder `none`.
    pub embedder: Option<String>,
    /// Basis-URL des Embedding-Endpunkts.
    pub embed_url: Option<String>,
    /// Modellname.
    pub embed_model: Option<String>,
}

/// Argumente von `contextra mcp`.
#[derive(Debug, PartialEq, Eq)]
pub struct McpArgs {
    /// Datenverzeichnis.
    pub data_dir: Option<PathBuf>,
    /// Optionales Betriebsprofil (`micro`, `edge`, `standard`, `regulated`).
    pub profile: Option<String>,
    /// Schreibende Werkzeuge zulassen.
    pub allow_write: bool,
    /// Löschwerkzeuge zulassen (nur wirksam zusammen mit `--allow-write`).
    pub allow_erase: bool,
    /// Embedding-Optionen.
    pub embed: EmbedderArgs,
}

/// Argumente von `contextra ingest`.
#[derive(Debug, PartialEq, Eq)]
pub struct IngestArgs {
    /// Ordner oder Datei zum Einlesen.
    pub path: PathBuf,
    /// Datenverzeichnis.
    pub data_dir: Option<PathBuf>,
    /// Optionales Betriebsprofil (`micro`, `edge`, `standard`, `regulated`).
    pub profile: Option<String>,
    /// Ziel-Collection.
    pub collection: String,
    /// Ausgabe als JSON.
    pub json: bool,
    /// Embedding-Optionen.
    pub embed: EmbedderArgs,
}

/// Argumente von `contextra search`.
#[derive(Debug, PartialEq, Eq)]
pub struct SearchArgs {
    /// Suchfrage.
    pub query: String,
    /// Datenverzeichnis.
    pub data_dir: Option<PathBuf>,
    /// Optionales Betriebsprofil (`micro`, `edge`, `standard`, `regulated`).
    pub profile: Option<String>,
    /// Ziel-Collection.
    pub collection: String,
    /// Maximale Trefferzahl (>= 1).
    pub k: usize,
    /// Ausgabe als JSON.
    pub json: bool,
    /// Embedding-Optionen.
    pub embed: EmbedderArgs,
}

/// Argumente von `contextra delete`.
#[derive(Debug, PartialEq, Eq)]
pub struct DeleteArgs {
    /// Quelle (Pfad wie beim Einlesen).
    pub source: String,
    /// Datenverzeichnis.
    pub data_dir: Option<PathBuf>,
    /// Optionales Betriebsprofil (`micro`, `edge`, `standard`, `regulated`).
    pub profile: Option<String>,
    /// Ziel-Collection.
    pub collection: String,
    /// Umgang mit abgeleiteten Dokumenten.
    pub derived: DerivedPolicy,
    /// Ausdrückliche Bestätigung bei `--keep-derived` (`B-765`).
    pub confirm_keep_derived: bool,
    /// Optionaler Pfad für den JSON-Löschbericht (ohne Klartext).
    pub report: Option<PathBuf>,
    /// Ausgabe als JSON.
    pub json: bool,
}

/// Stufe von `contextra erase`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EraseStageArg {
    /// Nur logisch ausblenden.
    Retired,
    /// Kryptografisches Vernichten des Dokument-/Subject-Schlüssels (nur verschlüsselter Store).
    CryptoErased,
    /// Physisch entfernen.
    Purged,
}

/// Argumente von `contextra erase`.
#[derive(Debug, PartialEq, Eq)]
pub struct EraseArgs {
    /// Quellen (Pfade wie beim Einlesen), mindestens eine; leer nur bei `resume`.
    pub sources: Vec<String>,
    /// Offene Löschungen fortsetzen statt neue zu beginnen.
    pub resume: bool,
    /// Nur Vorschau: nichts verändern.
    pub dry_run: bool,
    /// Zielstufe.
    pub stage: EraseStageArg,
    /// Löschgrund für das Journal.
    pub reason: ErasureReason,
    /// Umgang mit abgeleiteten Dokumenten.
    pub derived: DerivedPolicy,
    /// Ausdrückliche Bestätigung bei `--keep-derived` (`B-765`).
    pub confirm_keep_derived: bool,
    /// Datenverzeichnis.
    pub data_dir: Option<PathBuf>,
    /// Optionales Betriebsprofil (`micro`, `edge`, `standard`, `regulated`).
    pub profile: Option<String>,
    /// Ziel-Collection.
    pub collection: String,
    /// Optionaler Pfad für den JSON-Löschbericht (ohne Klartext).
    pub report: Option<PathBuf>,
    /// Ausgabe als JSON.
    pub json: bool,
}

/// Argumente von `contextra drop-collection`.
#[derive(Debug, PartialEq, Eq)]
pub struct DropCollectionArgs {
    /// Name der zu löschenden Collection (nicht `"default"`).
    pub collection: String,
    /// Löschgrund für das Journal.
    pub reason: ErasureReason,
    /// Umgang mit abgeleiteten Dokumenten.
    pub derived: DerivedPolicy,
    /// Ausdrückliche Bestätigung bei `--keep-derived` (`B-765`).
    pub confirm_keep_derived: bool,
    /// Datenverzeichnis.
    pub data_dir: Option<PathBuf>,
    /// Optionales Betriebsprofil (`micro`, `edge`, `standard`, `regulated`).
    pub profile: Option<String>,
    /// Ausgabe als JSON.
    pub json: bool,
}

/// Argumente von `contextra erase-tenant`.
#[derive(Debug, PartialEq, Eq)]
pub struct EraseTenantArgs {
    /// Löschgrund für das Journal.
    pub reason: ErasureReason,
    /// Umgang mit abgeleiteten Dokumenten.
    pub derived: DerivedPolicy,
    /// Ausdrückliche Bestätigung bei `--keep-derived` (`B-765`).
    pub confirm_keep_derived: bool,
    /// Datenverzeichnis.
    pub data_dir: Option<PathBuf>,
    /// Optionales Betriebsprofil (`micro`, `edge`, `standard`, `regulated`).
    pub profile: Option<String>,
    /// Ausgabe als JSON.
    pub json: bool,
}

/// Prüfziel von `contextra verify-erased`.
#[derive(Debug, PartialEq, Eq)]
pub enum VerifyTarget {
    /// Löschnachweis für eine Quelle.
    Source(String),
    /// Reine Suche nach einer Bytefolge, kein Löschnachweis.
    Bytes(String),
}

/// Argumente von `contextra verify-erased`.
#[derive(Debug, PartialEq, Eq)]
pub struct VerifyErasedArgs {
    /// Was geprüft wird.
    pub target: VerifyTarget,
    /// Collection der Quelle; ohne Angabe alle.
    pub collection: Option<String>,
    /// Optionaler Ausgabepfad für den signierten `DeletionProofV4` (kanonisches TLV).
    pub proof_out: Option<PathBuf>,
    /// Datenverzeichnis.
    pub data_dir: Option<PathBuf>,
    /// Optionales Betriebsprofil (`micro`, `edge`, `standard`, `regulated`).
    pub profile: Option<String>,
    /// Ausgabe als JSON.
    pub json: bool,
}

/// Argumente von `contextra verify-proof`.
#[derive(Debug, PartialEq, Eq)]
pub struct VerifyProofArgs {
    /// Pfad zur kanonischen `DeletionProofV4`-Datei.
    pub proof_file: PathBuf,
    /// Öffentlicher Ed25519-Prüfschlüssel (64 Hex-Zeichen oder Pfad zu 32-Byte-/64-Hex-Datei).
    pub pubkey: String,
    /// Erwartete 16-Byte-`store_id` als 32 Hex-Zeichen.
    pub store_id: String,
    /// Ausgabe als JSON.
    pub json: bool,
}

/// Argumente von `contextra purge`.
#[derive(Debug, PartialEq, Eq)]
pub struct PurgeArgs {
    /// Datenverzeichnis.
    pub data_dir: Option<PathBuf>,
    /// Optionales Betriebsprofil (`micro`, `edge`, `standard`, `regulated`).
    pub profile: Option<String>,
    /// Ausgabe als JSON.
    pub json: bool,
}

/// Argumente von `contextra doctor`.
#[derive(Debug, PartialEq, Eq)]
pub struct DoctorArgs {
    /// Datenverzeichnis.
    pub data_dir: Option<PathBuf>,
    /// Optionales Betriebsprofil (`micro`, `edge`, `standard`, `regulated`).
    pub profile: Option<String>,
    /// Ausgabe als JSON.
    pub json: bool,
    /// Embedding-Optionen (Erreichbarkeitsprüfung).
    pub embed: EmbedderArgs,
}

/// Argumente von `contextra wal inspect`.
#[derive(Debug, PartialEq, Eq)]
pub struct WalInspectArgs {
    /// Datenverzeichnis.
    pub data_dir: Option<PathBuf>,
    /// Ausgabe als JSON.
    pub json: bool,
}

/// Argumente von `contextra wal repair`.
#[derive(Debug, PartialEq, Eq)]
pub struct WalRepairArgs {
    /// Datenverzeichnis.
    pub data_dir: Option<PathBuf>,
    /// Ausdrückliche Bestätigung; ohne sie gilt Dry-run.
    pub confirm: bool,
}

/// Argumente von `contextra reembed`.
#[derive(Debug, PartialEq, Eq)]
pub struct ReembedArgs {
    /// Datenverzeichnis.
    pub data_dir: Option<PathBuf>,
    /// Ziel-Collection.
    pub collection: String,
    /// Embedding-Optionen.
    pub embed: EmbedderArgs,
}

/// Unterbefehl samt Argumenten.
#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    /// `contextra mcp`.
    Mcp(McpArgs),
    /// `contextra ingest`.
    Ingest(IngestArgs),
    /// `contextra search`.
    Search(SearchArgs),
    /// `contextra delete`.
    Delete(DeleteArgs),
    /// `contextra erase`.
    Erase(EraseArgs),
    /// `contextra drop-collection`.
    DropCollection(DropCollectionArgs),
    /// `contextra erase-tenant`.
    EraseTenant(EraseTenantArgs),
    /// `contextra purge`.
    Purge(PurgeArgs),
    /// `contextra verify-erased`.
    VerifyErased(VerifyErasedArgs),
    /// `contextra verify-proof`.
    VerifyProof(VerifyProofArgs),
    /// `contextra doctor`.
    Doctor(DoctorArgs),
    /// `contextra wal inspect`.
    WalInspect(WalInspectArgs),
    /// `contextra wal repair`.
    WalRepair(WalRepairArgs),
    /// `contextra reembed`.
    Reembed(ReembedArgs),
    /// `contextra --help` (stdout, Exit 0).
    Help,
    /// `contextra --version` (stdout, Exit 0).
    Version,
}

/// Trennt das globale `--key-file <PFAD>` von den übrigen Argumenten. Der Wert hinter
/// `--bytes` bleibt unangetastet.
///
/// # Errors
/// [`USAGE`], wenn der Pfad fehlt oder das Argument doppelt steht.
pub fn take_key_file(
    args: impl Iterator<Item = OsString>,
) -> Result<(Vec<OsString>, Option<OsString>), &'static str> {
    let mut args = args;
    let mut rest = Vec::new();
    let mut key_file = None;
    while let Some(arg) = args.next() {
        if arg.as_os_str() == "--key-file" {
            let path = args.next().ok_or(USAGE)?;
            if key_file.replace(path).is_some() {
                return Err(USAGE);
            }
            continue;
        }
        let takes_raw_value = arg.as_os_str() == "--bytes";
        rest.push(arg);
        if takes_raw_value {
            rest.extend(args.next());
        }
    }
    Ok((rest, key_file))
}

/// Trennt das globale `--profile <PROFIL>` von den übrigen Argumenten. Der Wert hinter
/// `--bytes` bleibt unangetastet.
fn take_profile(
    args: impl Iterator<Item = OsString>,
) -> Result<(Vec<OsString>, Option<String>), &'static str> {
    let mut args = args;
    let mut rest = Vec::new();
    let mut profile = None;
    while let Some(arg) = args.next() {
        if arg.as_os_str() == "--profile" {
            let value = next_text(&mut args)?;
            if profile.replace(value).is_some() {
                return Err(USAGE);
            }
            continue;
        }
        let takes_raw_value = arg.as_os_str() == "--bytes";
        rest.push(arg);
        if takes_raw_value {
            rest.extend(args.next());
        }
    }
    Ok((rest, profile))
}

/// Liest die Argumente ohne Programmnamen.
///
/// # Errors
/// [`USAGE`] bei unbekannten oder unvollständigen Argumenten.
pub fn parse(args: impl Iterator<Item = OsString>) -> Result<Command, &'static str> {
    let (rest, profile) = take_profile(args)?;
    let mut args = rest.into_iter();
    match args.next().as_deref().and_then(|a| a.to_str()) {
        None | Some("--help" | "-h") => Ok(Command::Help),
        Some("--version" | "-V") => Ok(Command::Version),
        Some("mcp") => parse_mcp(args, profile).map(Command::Mcp),
        Some("ingest") => parse_ingest(args, profile).map(Command::Ingest),
        Some("search") => parse_search(args, profile).map(Command::Search),
        Some("delete") => parse_delete(args, profile).map(Command::Delete),
        Some("erase") => parse_erase(args, profile).map(Command::Erase),
        Some("drop-collection") => {
            parse_drop_collection(args, profile).map(Command::DropCollection)
        }
        Some("erase-tenant") => parse_erase_tenant(args, profile).map(Command::EraseTenant),
        Some("purge") => parse_purge(args, profile).map(Command::Purge),
        Some("verify-erased") => parse_verify_erased(args, profile).map(Command::VerifyErased),
        Some("verify-proof") => parse_verify_proof(args).map(Command::VerifyProof),
        Some("doctor") => parse_doctor(args, profile).map(Command::Doctor),
        Some("wal") => parse_wal(args),
        Some("reembed") => parse_reembed(args).map(Command::Reembed),
        _ => Err(USAGE),
    }
}

fn parse_purge(
    mut args: impl Iterator<Item = OsString>,
    profile: Option<String>,
) -> Result<PurgeArgs, &'static str> {
    let mut parsed = PurgeArgs {
        data_dir: None,
        profile,
        json: false,
    };
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--data-dir") => parsed.data_dir = Some(args.next().ok_or(USAGE)?.into()),
            Some("--json") => parsed.json = true,
            _ => return Err(USAGE),
        }
    }
    Ok(parsed)
}

fn parse_doctor(
    mut args: impl Iterator<Item = OsString>,
    profile: Option<String>,
) -> Result<DoctorArgs, &'static str> {
    let mut parsed = DoctorArgs {
        data_dir: None,
        profile,
        json: false,
        embed: EmbedderArgs::default(),
    };
    while let Some(arg) = args.next() {
        let flag = arg.to_str();
        if try_parse_embedder_flag(flag, &mut args, &mut parsed.embed)? {
            continue;
        }
        match flag {
            Some("--data-dir") => parsed.data_dir = Some(args.next().ok_or(USAGE)?.into()),
            Some("--json") => parsed.json = true,
            _ => return Err(USAGE),
        }
    }
    Ok(parsed)
}

fn parse_wal(mut args: impl Iterator<Item = OsString>) -> Result<Command, &'static str> {
    let sub = args.next().ok_or(USAGE)?;
    let mut data_dir: Option<PathBuf> = None;
    match sub.to_str() {
        Some("inspect") => {
            let mut json = false;
            while let Some(arg) = args.next() {
                match arg.to_str() {
                    Some("--data-dir") => data_dir = Some(args.next().ok_or(USAGE)?.into()),
                    Some("--json") => json = true,
                    _ => return Err(USAGE),
                }
            }
            Ok(Command::WalInspect(WalInspectArgs { data_dir, json }))
        }
        Some("repair") => {
            let mut confirm = false;
            while let Some(arg) = args.next() {
                match arg.to_str() {
                    Some("--data-dir") => data_dir = Some(args.next().ok_or(USAGE)?.into()),
                    Some("--confirm") => confirm = true,
                    _ => return Err(USAGE),
                }
            }
            Ok(Command::WalRepair(WalRepairArgs { data_dir, confirm }))
        }
        _ => Err(USAGE),
    }
}

fn parse_reembed(mut args: impl Iterator<Item = OsString>) -> Result<ReembedArgs, &'static str> {
    let mut parsed = ReembedArgs {
        data_dir: None,
        collection: DEFAULT_COLLECTION.to_string(),
        embed: EmbedderArgs::default(),
    };
    while let Some(arg) = args.next() {
        let flag = arg.to_str();
        if try_parse_embedder_flag(flag, &mut args, &mut parsed.embed)? {
            continue;
        }
        match flag {
            Some("--data-dir") => parsed.data_dir = Some(args.next().ok_or(USAGE)?.into()),
            Some("--collection") => parsed.collection = next_text(&mut args)?,
            _ => return Err(USAGE),
        }
    }
    Ok(parsed)
}

fn next_text(args: &mut impl Iterator<Item = OsString>) -> Result<String, &'static str> {
    args.next().ok_or(USAGE)?.into_string().map_err(|_| USAGE)
}

fn try_parse_embedder_flag(
    flag: Option<&str>,
    args: &mut impl Iterator<Item = OsString>,
    embed: &mut EmbedderArgs,
) -> Result<bool, &'static str> {
    match flag {
        Some("--embedder") => {
            embed.embedder = Some(next_text(args)?);
            Ok(true)
        }
        Some("--embed-url") => {
            embed.embed_url = Some(next_text(args)?);
            Ok(true)
        }
        Some("--embed-model") => {
            embed.embed_model = Some(next_text(args)?);
            Ok(true)
        }
        _ => Ok(false),
    }
}

fn is_flag(arg: &OsString) -> bool {
    arg.to_str().is_some_and(|s| s.starts_with('-'))
}

fn parse_mcp(
    mut args: impl Iterator<Item = OsString>,
    profile: Option<String>,
) -> Result<McpArgs, &'static str> {
    let mut parsed = McpArgs {
        data_dir: None,
        profile,
        allow_write: false,
        allow_erase: false,
        embed: EmbedderArgs::default(),
    };
    while let Some(arg) = args.next() {
        let flag = arg.to_str();
        if try_parse_embedder_flag(flag, &mut args, &mut parsed.embed)? {
            continue;
        }
        match flag {
            Some("--data-dir") => parsed.data_dir = Some(args.next().ok_or(USAGE)?.into()),
            Some("--allow-write") => parsed.allow_write = true,
            Some("--allow-erase") => parsed.allow_erase = true,
            _ => return Err(USAGE),
        }
    }
    Ok(parsed)
}

fn parse_ingest(
    mut args: impl Iterator<Item = OsString>,
    profile: Option<String>,
) -> Result<IngestArgs, &'static str> {
    let mut path: Option<PathBuf> = None;
    let mut data_dir: Option<PathBuf> = None;
    let mut collection = DEFAULT_COLLECTION.to_string();
    let mut json = false;
    let mut embed = EmbedderArgs::default();

    while let Some(arg) = args.next() {
        let flag = arg.to_str();
        if try_parse_embedder_flag(flag, &mut args, &mut embed)? {
            continue;
        }
        match flag {
            Some("--data-dir") => data_dir = Some(args.next().ok_or(USAGE)?.into()),
            Some("--collection") => collection = next_text(&mut args)?,
            Some("--json") => json = true,
            _ if is_flag(&arg) => return Err(USAGE),
            _ => {
                if path.is_some() {
                    return Err(USAGE);
                }
                path = Some(arg.into());
            }
        }
    }

    let path = path.ok_or(USAGE)?;
    Ok(IngestArgs {
        path,
        data_dir,
        profile,
        collection,
        json,
        embed,
    })
}

fn parse_search(
    mut args: impl Iterator<Item = OsString>,
    profile: Option<String>,
) -> Result<SearchArgs, &'static str> {
    let mut query: Option<String> = None;
    let mut data_dir: Option<PathBuf> = None;
    let mut collection = DEFAULT_COLLECTION.to_string();
    let mut k = DEFAULT_SEARCH_K;
    let mut json = false;
    let mut embed = EmbedderArgs::default();

    while let Some(arg) = args.next() {
        let flag = arg.to_str();
        if try_parse_embedder_flag(flag, &mut args, &mut embed)? {
            continue;
        }
        match flag {
            Some("--data-dir") => data_dir = Some(args.next().ok_or(USAGE)?.into()),
            Some("--collection") => collection = next_text(&mut args)?,
            Some("-k") => {
                let raw = next_text(&mut args)?;
                let parsed_k: usize = raw.parse().map_err(|_| USAGE)?;
                if parsed_k == 0 {
                    return Err(USAGE);
                }
                k = parsed_k;
            }
            Some("--json") => json = true,
            _ if is_flag(&arg) => return Err(USAGE),
            _ => {
                if query.is_some() {
                    return Err(USAGE);
                }
                query = Some(arg.into_string().map_err(|_| USAGE)?);
            }
        }
    }

    let query = query.ok_or(USAGE)?;
    Ok(SearchArgs {
        query,
        data_dir,
        profile,
        collection,
        k,
        json,
        embed,
    })
}

fn parse_delete(
    mut args: impl Iterator<Item = OsString>,
    profile: Option<String>,
) -> Result<DeleteArgs, &'static str> {
    let mut source: Option<String> = None;
    let mut data_dir: Option<PathBuf> = None;
    let mut collection = DEFAULT_COLLECTION.to_string();
    let mut derived = None;
    let mut confirm_keep_derived = false;
    let mut report: Option<PathBuf> = None;
    let mut json = false;

    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--data-dir") => data_dir = Some(args.next().ok_or(USAGE)?.into()),
            Some("--collection") => collection = next_text(&mut args)?,
            Some("--report") => report = Some(args.next().ok_or(USAGE)?.into()),
            Some("--cascade") => set_derived(&mut derived, DerivedPolicy::Cascade)?,
            Some("--keep-derived") => set_derived(&mut derived, DerivedPolicy::Keep)?,
            Some("--confirm-keep-derived") => confirm_keep_derived = true,
            Some("--json") => json = true,
            _ if is_flag(&arg) => return Err(USAGE),
            _ => {
                if source.is_some() {
                    return Err(USAGE);
                }
                source = Some(arg.into_string().map_err(|_| USAGE)?);
            }
        }
    }

    let source = source.ok_or(USAGE)?;
    Ok(DeleteArgs {
        source,
        data_dir,
        profile,
        collection,
        derived: derived.unwrap_or_default(),
        confirm_keep_derived,
        report,
        json,
    })
}

/// `--cascade` und `--keep-derived` schließen sich aus.
fn set_derived(slot: &mut Option<DerivedPolicy>, value: DerivedPolicy) -> Result<(), &'static str> {
    match slot.replace(value) {
        Some(earlier) if earlier != value => Err(USAGE),
        _ => Ok(()),
    }
}

fn parse_reason(raw: &str) -> Result<ErasureReason, &'static str> {
    match raw {
        "user_request" => Ok(ErasureReason::UserRequest),
        "legal_request" => Ok(ErasureReason::LegalRequest),
        "retention_expiry" => Ok(ErasureReason::RetentionExpiry),
        "operator_action" => Ok(ErasureReason::OperatorAction),
        "tenant_offboarding" => Ok(ErasureReason::TenantOffboarding),
        _ => Err(USAGE),
    }
}

fn parse_erase(
    mut args: impl Iterator<Item = OsString>,
    profile: Option<String>,
) -> Result<EraseArgs, &'static str> {
    let mut derived = None;
    // Optionen, die `--resume` nicht kennt: Es setzt angenommene Aufträge unverändert fort.
    let mut new_job_only = false;
    let mut parsed = EraseArgs {
        sources: Vec::new(),
        resume: false,
        dry_run: false,
        reason: ErasureReason::UserRequest,
        derived: DerivedPolicy::Reject,
        confirm_keep_derived: false,
        stage: EraseStageArg::Purged,
        data_dir: None,
        profile,
        collection: DEFAULT_COLLECTION.to_string(),
        report: None,
        json: false,
    };
    while let Some(arg) = args.next() {
        new_job_only |= matches!(
            arg.to_str(),
            Some(
                "--collection"
                    | "--report"
                    | "--reason"
                    | "--stage"
                    | "--cascade"
                    | "--keep-derived"
                    | "--confirm-keep-derived"
            )
        );
        match arg.to_str() {
            Some("--data-dir") => parsed.data_dir = Some(args.next().ok_or(USAGE)?.into()),
            Some("--collection") => parsed.collection = next_text(&mut args)?,
            Some("--report") => parsed.report = Some(args.next().ok_or(USAGE)?.into()),
            Some("--json") => parsed.json = true,
            Some("--resume") => parsed.resume = true,
            Some("--dry-run") => parsed.dry_run = true,
            Some("--cascade") => set_derived(&mut derived, DerivedPolicy::Cascade)?,
            Some("--keep-derived") => set_derived(&mut derived, DerivedPolicy::Keep)?,
            Some("--confirm-keep-derived") => parsed.confirm_keep_derived = true,
            Some("--reason") => parsed.reason = parse_reason(&next_text(&mut args)?)?,
            Some("--stage") => {
                parsed.stage = match next_text(&mut args)?.as_str() {
                    "purged" => EraseStageArg::Purged,
                    "retired" => EraseStageArg::Retired,
                    "crypto-erased" | "crypto_erased" => EraseStageArg::CryptoErased,
                    _ => return Err(USAGE),
                }
            }
            _ if is_flag(&arg) => return Err(USAGE),
            _ => parsed.sources.push(arg.into_string().map_err(|_| USAGE)?),
        }
    }
    // Entweder neue Löschungen oder Wiederaufnahme, nie beides oder keins.
    if parsed.sources.is_empty() != parsed.resume {
        return Err(USAGE);
    }
    if parsed.resume && new_job_only {
        return Err(USAGE);
    }
    // Eine Vorschau hat weder Bericht noch etwas fortzusetzen.
    if parsed.dry_run && (parsed.resume || parsed.report.is_some()) {
        return Err(USAGE);
    }
    parsed.derived = derived.unwrap_or_default();
    Ok(parsed)
}

fn parse_drop_collection(
    mut args: impl Iterator<Item = OsString>,
    profile: Option<String>,
) -> Result<DropCollectionArgs, &'static str> {
    let mut collection: Option<String> = None;
    let mut derived = None;
    let mut confirm_keep_derived = false;
    let mut reason = ErasureReason::OperatorAction;
    let mut data_dir: Option<PathBuf> = None;
    let mut json = false;

    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--data-dir") => data_dir = Some(args.next().ok_or(USAGE)?.into()),
            Some("--json") => json = true,
            Some("--cascade") => set_derived(&mut derived, DerivedPolicy::Cascade)?,
            Some("--keep-derived") => set_derived(&mut derived, DerivedPolicy::Keep)?,
            Some("--confirm-keep-derived") => confirm_keep_derived = true,
            Some("--reason") => reason = parse_reason(&next_text(&mut args)?)?,
            _ if is_flag(&arg) => return Err(USAGE),
            _ => {
                if collection.is_some() {
                    return Err(USAGE);
                }
                collection = Some(arg.into_string().map_err(|_| USAGE)?);
            }
        }
    }

    Ok(DropCollectionArgs {
        collection: collection.ok_or(USAGE)?,
        reason,
        derived: derived.unwrap_or_default(),
        confirm_keep_derived,
        data_dir,
        profile,
        json,
    })
}

fn parse_erase_tenant(
    mut args: impl Iterator<Item = OsString>,
    profile: Option<String>,
) -> Result<EraseTenantArgs, &'static str> {
    let mut derived = None;
    let mut confirm_keep_derived = false;
    let mut reason = ErasureReason::TenantOffboarding;
    let mut data_dir: Option<PathBuf> = None;
    let mut json = false;

    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--data-dir") => data_dir = Some(args.next().ok_or(USAGE)?.into()),
            Some("--json") => json = true,
            Some("--cascade") => set_derived(&mut derived, DerivedPolicy::Cascade)?,
            Some("--keep-derived") => set_derived(&mut derived, DerivedPolicy::Keep)?,
            Some("--confirm-keep-derived") => confirm_keep_derived = true,
            Some("--reason") => reason = parse_reason(&next_text(&mut args)?)?,
            _ => return Err(USAGE),
        }
    }

    Ok(EraseTenantArgs {
        reason,
        derived: derived.unwrap_or_default(),
        confirm_keep_derived,
        data_dir,
        profile,
        json,
    })
}

fn parse_verify_erased(
    mut args: impl Iterator<Item = OsString>,
    profile: Option<String>,
) -> Result<VerifyErasedArgs, &'static str> {
    let mut target: Option<VerifyTarget> = None;
    let mut collection: Option<String> = None;
    let mut proof_out: Option<PathBuf> = None;
    let mut data_dir: Option<PathBuf> = None;
    let mut json = false;

    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--data-dir") => data_dir = Some(args.next().ok_or(USAGE)?.into()),
            Some("--json") => json = true,
            Some("--collection") => collection = Some(next_text(&mut args)?),
            Some("--proof-out") => proof_out = Some(args.next().ok_or(USAGE)?.into()),
            Some("--bytes") => {
                let marker = next_text(&mut args)?;
                if target.replace(VerifyTarget::Bytes(marker)).is_some() {
                    return Err(USAGE);
                }
            }
            _ if is_flag(&arg) => return Err(USAGE),
            _ => {
                let source = arg.into_string().map_err(|_| USAGE)?;
                if target.replace(VerifyTarget::Source(source)).is_some() {
                    return Err(USAGE);
                }
            }
        }
    }

    let target = target.ok_or(USAGE)?;
    if (collection.is_some() || proof_out.is_some()) && matches!(target, VerifyTarget::Bytes(_)) {
        return Err(USAGE);
    }
    Ok(VerifyErasedArgs {
        target,
        collection,
        proof_out,
        data_dir,
        profile,
        json,
    })
}

fn parse_verify_proof(
    mut args: impl Iterator<Item = OsString>,
) -> Result<VerifyProofArgs, &'static str> {
    let mut proof_file: Option<PathBuf> = None;
    let mut pubkey: Option<String> = None;
    let mut store_id: Option<String> = None;
    let mut json = false;

    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--pubkey") => {
                if pubkey.replace(next_text(&mut args)?).is_some() {
                    return Err(USAGE);
                }
            }
            Some("--store-id") => {
                if store_id.replace(next_text(&mut args)?).is_some() {
                    return Err(USAGE);
                }
            }
            Some("--json") => json = true,
            _ if is_flag(&arg) => return Err(USAGE),
            _ => {
                if proof_file.replace(arg.into()).is_some() {
                    return Err(USAGE);
                }
            }
        }
    }

    Ok(VerifyProofArgs {
        proof_file: proof_file.ok_or(USAGE)?,
        pubkey: pubkey.ok_or(USAGE)?,
        store_id: store_id.ok_or(USAGE)?,
        json,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(args: &[&str]) -> Result<Command, &'static str> {
        parse(args.iter().map(OsString::from))
    }

    #[test]
    fn parses_mcp_subcommand() {
        assert!(matches!(
            run(&["mcp", "--data-dir", "/d", "--allow-write", "--allow-erase"]),
            Ok(Command::Mcp(McpArgs { data_dir, allow_write: true, allow_erase: true, .. })) if data_dir == Some(PathBuf::from("/d"))
        ));
        assert!(matches!(
            run(&["mcp"]),
            Ok(Command::Mcp(McpArgs {
                allow_write: false,
                allow_erase: false,
                ..
            }))
        ));
        assert_eq!(run(&["mcp", "--data-dir"]), Err(USAGE));
        assert_eq!(run(&["gui"]), Err(USAGE));
        assert_eq!(run(&["mcp", "--unknown"]), Err(USAGE));
    }

    #[test]
    fn parses_ingest_subcommand() {
        assert_eq!(
            run(&[
                "ingest",
                "./fixtures",
                "--data-dir",
                "/d",
                "--collection",
                "docs",
                "--json",
                "--embedder",
                "ollama",
                "--embed-url",
                "http://127.0.0.1:11434",
                "--embed-model",
                "nomic-embed-text",
            ]),
            Ok(Command::Ingest(IngestArgs {
                path: PathBuf::from("./fixtures"),
                data_dir: Some(PathBuf::from("/d")),
                profile: None,
                collection: "docs".to_string(),
                json: true,
                embed: EmbedderArgs {
                    embedder: Some("ollama".to_string()),
                    embed_url: Some("http://127.0.0.1:11434".to_string()),
                    embed_model: Some("nomic-embed-text".to_string()),
                },
            }))
        );
        // Flags vor dem Pfad funktionieren ebenfalls.
        assert_eq!(
            run(&["ingest", "--data-dir", "/d", "a.txt"]),
            Ok(Command::Ingest(IngestArgs {
                path: PathBuf::from("a.txt"),
                data_dir: Some(PathBuf::from("/d")),
                profile: None,
                collection: DEFAULT_COLLECTION.to_string(),
                json: false,
                embed: EmbedderArgs::default(),
            }))
        );
        // Fehlfälle
        assert_eq!(run(&["ingest"]), Err(USAGE));
        assert_eq!(run(&["ingest", "a", "b"]), Err(USAGE));
        assert_eq!(run(&["ingest", "a", "--data-dir"]), Err(USAGE));
        assert_eq!(run(&["ingest", "a", "--collection"]), Err(USAGE));
        assert_eq!(run(&["ingest", "a", "--embedder"]), Err(USAGE));
        assert_eq!(run(&["ingest", "a", "--unknown"]), Err(USAGE));
    }

    #[test]
    fn parses_search_subcommand() {
        assert_eq!(
            run(&[
                "search",
                "was steht im vertrag",
                "--json",
                "--data-dir",
                "/d",
                "--collection",
                "docs",
                "-k",
                "5",
            ]),
            Ok(Command::Search(SearchArgs {
                query: "was steht im vertrag".to_string(),
                data_dir: Some(PathBuf::from("/d")),
                profile: None,
                collection: "docs".to_string(),
                k: 5,
                json: true,
                embed: EmbedderArgs::default(),
            }))
        );
        assert_eq!(
            run(&["search", "frage"]),
            Ok(Command::Search(SearchArgs {
                query: "frage".to_string(),
                data_dir: None,
                profile: None,
                collection: DEFAULT_COLLECTION.to_string(),
                k: DEFAULT_SEARCH_K,
                json: false,
                embed: EmbedderArgs::default(),
            }))
        );
        // Fehlfälle
        assert_eq!(run(&["search"]), Err(USAGE));
        assert_eq!(run(&["search", "a", "b"]), Err(USAGE));
        assert_eq!(run(&["search", "a", "-k"]), Err(USAGE));
        assert_eq!(run(&["search", "a", "-k", "0"]), Err(USAGE));
        assert_eq!(run(&["search", "a", "-k", "abc"]), Err(USAGE));
        assert_eq!(run(&["search", "a", "--unknown"]), Err(USAGE));
    }

    #[test]
    fn parses_delete_subcommand() {
        assert_eq!(
            run(&[
                "delete",
                "docs/a.md",
                "--data-dir",
                "/d",
                "--collection",
                "notes",
                "--report",
                "/tmp/r.json",
                "--json",
            ]),
            Ok(Command::Delete(DeleteArgs {
                source: "docs/a.md".to_string(),
                data_dir: Some(PathBuf::from("/d")),
                profile: None,
                collection: "notes".to_string(),
                derived: DerivedPolicy::Reject,
                confirm_keep_derived: false,
                report: Some(PathBuf::from("/tmp/r.json")),
                json: true,
            }))
        );
        assert_eq!(
            run(&["delete", "a.md"]),
            Ok(Command::Delete(DeleteArgs {
                source: "a.md".to_string(),
                data_dir: None,
                profile: None,
                collection: DEFAULT_COLLECTION.to_string(),
                derived: DerivedPolicy::Reject,
                confirm_keep_derived: false,
                report: None,
                json: false,
            }))
        );
        // Fehlfälle
        assert_eq!(run(&["delete"]), Err(USAGE));
        assert_eq!(run(&["delete", "a", "b"]), Err(USAGE));
        assert_eq!(run(&["delete", "a", "--data-dir"]), Err(USAGE));
        assert_eq!(run(&["delete", "a", "--collection"]), Err(USAGE));
        assert_eq!(run(&["delete", "a", "--report"]), Err(USAGE));
        assert_eq!(run(&["delete", "a", "--unknown"]), Err(USAGE));
    }

    #[test]
    fn parses_doctor_wal_and_reembed() {
        assert!(matches!(
            run(&["doctor", "--json", "--data-dir", "/d", "--embedder", "none"]),
            Ok(Command::Doctor(DoctorArgs { json: true, data_dir, embed, .. }))
                if data_dir == Some(PathBuf::from("/d")) && embed.embedder.as_deref() == Some("none")
        ));
        assert!(matches!(
            run(&["wal", "inspect", "--json"]),
            Ok(Command::WalInspect(WalInspectArgs {
                json: true,
                data_dir: None
            }))
        ));
        assert!(matches!(
            run(&["wal", "repair"]),
            Ok(Command::WalRepair(WalRepairArgs { confirm: false, .. }))
        ));
        assert!(matches!(
            run(&["wal", "repair", "--confirm"]),
            Ok(Command::WalRepair(WalRepairArgs { confirm: true, .. }))
        ));
        assert!(matches!(
            run(&["reembed", "--collection", "c"]),
            Ok(Command::Reembed(ReembedArgs { collection, .. })) if collection == "c"
        ));
        assert_eq!(run(&["wal"]), Err(USAGE));
        assert_eq!(run(&["wal", "x"]), Err(USAGE));
        assert_eq!(run(&["wal", "inspect", "--confirm"]), Err(USAGE));
        assert_eq!(run(&["wal", "repair", "--json"]), Err(USAGE));
        assert_eq!(run(&["doctor", "extra"]), Err(USAGE));
        assert_eq!(run(&["reembed", "--collection"]), Err(USAGE));
    }

    #[test]
    fn parses_erase_subcommand() {
        assert!(matches!(
            run(&["erase", "a", "b", "--stage", "retired"]),
            Ok(Command::Erase(EraseArgs { sources, stage: EraseStageArg::Retired, .. }))
                if sources == ["a", "b"]
        ));
        assert!(matches!(
            run(&["erase", "a"]),
            Ok(Command::Erase(EraseArgs {
                stage: EraseStageArg::Purged,
                ..
            }))
        ));
        assert_eq!(run(&["erase"]), Err(USAGE));
        assert!(matches!(
            run(&["erase", "a", "--cascade", "--reason", "legal_request"]),
            Ok(Command::Erase(EraseArgs {
                derived: DerivedPolicy::Cascade,
                reason: ErasureReason::LegalRequest,
                ..
            }))
        ));
        assert!(matches!(
            run(&["erase", "--resume"]),
            Ok(Command::Erase(EraseArgs { resume: true, .. }))
        ));
        assert_eq!(run(&["erase", "a", "--resume"]), Err(USAGE));
        for ignored in [
            &["--report", "r.json"][..],
            &["--stage", "retired"],
            &["--reason", "legal_request"],
            &["--collection", "c"],
            &["--cascade"],
            &["--keep-derived"],
            &["--confirm-keep-derived"],
        ] {
            let args = [&["erase", "--resume"][..], ignored].concat();
            assert_eq!(run(&args), Err(USAGE), "{args:?}");
        }
        assert_eq!(
            run(&["erase", "a", "--cascade", "--keep-derived"]),
            Err(USAGE)
        );
        assert_eq!(run(&["erase", "a", "--reason", "weil"]), Err(USAGE));
        assert_eq!(run(&["erase", "a", "--stage", "gated"]), Err(USAGE));
        assert!(matches!(
            run(&["erase", "a", "--stage", "crypto-erased"]),
            Ok(Command::Erase(EraseArgs {
                stage: EraseStageArg::CryptoErased,
                ..
            }))
        ));
        assert!(matches!(
            run(&["erase", "a", "--stage", "crypto_erased"]),
            Ok(Command::Erase(EraseArgs {
                stage: EraseStageArg::CryptoErased,
                ..
            }))
        ));
        assert!(matches!(
            run(&["erase", "a", "--keep-derived", "--confirm-keep-derived"]),
            Ok(Command::Erase(EraseArgs {
                derived: DerivedPolicy::Keep,
                confirm_keep_derived: true,
                ..
            }))
        ));
    }

    #[test]
    fn parses_drop_collection_and_erase_tenant() {
        assert_eq!(
            run(&[
                "drop-collection",
                "projekte",
                "--reason",
                "legal_request",
                "--keep-derived",
                "--confirm-keep-derived",
                "--data-dir",
                "/d",
                "--json",
            ]),
            Ok(Command::DropCollection(DropCollectionArgs {
                collection: "projekte".to_string(),
                reason: ErasureReason::LegalRequest,
                derived: DerivedPolicy::Keep,
                confirm_keep_derived: true,
                data_dir: Some(PathBuf::from("/d")),
                profile: None,
                json: true,
            }))
        );
        assert_eq!(run(&["drop-collection"]), Err(USAGE));
        assert_eq!(run(&["drop-collection", "a", "b"]), Err(USAGE));
        assert_eq!(
            run(&["drop-collection", "a", "--cascade", "--keep-derived"]),
            Err(USAGE)
        );

        assert_eq!(
            run(&[
                "erase-tenant",
                "--reason",
                "tenant_offboarding",
                "--cascade",
                "--data-dir",
                "/d",
                "--json",
            ]),
            Ok(Command::EraseTenant(EraseTenantArgs {
                reason: ErasureReason::TenantOffboarding,
                derived: DerivedPolicy::Cascade,
                confirm_keep_derived: false,
                data_dir: Some(PathBuf::from("/d")),
                profile: None,
                json: true,
            }))
        );
        assert_eq!(run(&["erase-tenant", "extra"]), Err(USAGE));
        assert_eq!(
            run(&["erase-tenant", "--cascade", "--keep-derived"]),
            Err(USAGE)
        );
    }

    #[test]
    fn parses_verify_erased_subcommand() {
        assert_eq!(
            run(&[
                "verify-erased",
                "canary-uuid",
                "--proof-out",
                "/tmp/proof.tlv",
                "--data-dir",
                "/d",
                "--json",
            ]),
            Ok(Command::VerifyErased(VerifyErasedArgs {
                target: VerifyTarget::Source("canary-uuid".to_string()),
                collection: None,
                proof_out: Some(PathBuf::from("/tmp/proof.tlv")),
                data_dir: Some(PathBuf::from("/d")),
                profile: None,
                json: true,
            }))
        );
        assert_eq!(run(&["verify-erased"]), Err(USAGE));
        assert_eq!(run(&["verify-erased", "a", "b"]), Err(USAGE));
        assert_eq!(run(&["verify-erased", "a", "--data-dir"]), Err(USAGE));
        assert_eq!(run(&["verify-erased", "a", "--proof-out"]), Err(USAGE));
        assert!(matches!(
            run(&["verify-erased", "--bytes", "x"]),
            Ok(Command::VerifyErased(VerifyErasedArgs { target: VerifyTarget::Bytes(b), .. })) if b == "x"
        ));
        assert_eq!(run(&["verify-erased", "a", "--bytes", "x"]), Err(USAGE));
        assert_eq!(
            run(&["verify-erased", "--bytes", "x", "--collection", "c"]),
            Err(USAGE)
        );
        assert_eq!(
            run(&["verify-erased", "--bytes", "x", "--proof-out", "/tmp/p"]),
            Err(USAGE)
        );
    }

    #[test]
    fn parses_verify_proof_subcommand() {
        assert_eq!(
            run(&[
                "verify-proof",
                "/tmp/proof.tlv",
                "--pubkey",
                "/tmp/pub.bin",
                "--store-id",
                "0123456789abcdef0123456789abcdef",
                "--json",
            ]),
            Ok(Command::VerifyProof(VerifyProofArgs {
                proof_file: PathBuf::from("/tmp/proof.tlv"),
                pubkey: "/tmp/pub.bin".to_string(),
                store_id: "0123456789abcdef0123456789abcdef".to_string(),
                json: true,
            }))
        );
        assert_eq!(run(&["verify-proof"]), Err(USAGE));
        assert_eq!(run(&["verify-proof", "p.tlv"]), Err(USAGE));
        assert_eq!(run(&["verify-proof", "p.tlv", "--pubkey", "k"]), Err(USAGE));
        assert_eq!(
            run(&["verify-proof", "p.tlv", "--store-id", "s"]),
            Err(USAGE)
        );
        assert_eq!(
            run(&[
                "verify-proof",
                "a.tlv",
                "b.tlv",
                "--pubkey",
                "k",
                "--store-id",
                "s",
            ]),
            Err(USAGE)
        );
    }

    #[test]
    fn parses_purge_and_key_file() {
        assert_eq!(
            run(&["purge", "--data-dir", "/d", "--json"]),
            Ok(Command::Purge(PurgeArgs {
                data_dir: Some(PathBuf::from("/d")),
                profile: None,
                json: true,
            }))
        );
        assert_eq!(run(&["purge", "quelle"]), Err(USAGE));

        let take = |args: &[&str]| take_key_file(args.iter().map(OsString::from));
        assert_eq!(
            take(&["search", "--key-file", "/k", "frage"]),
            Ok((
                vec!["search".into(), "frage".into()],
                Some(OsString::from("/k"))
            ))
        );
        assert_eq!(
            take(&["verify-erased", "--bytes", "--key-file"]),
            Ok((
                vec![
                    "verify-erased".into(),
                    "--bytes".into(),
                    "--key-file".into()
                ],
                None
            ))
        );
        assert_eq!(take(&["purge", "--key-file"]), Err(USAGE));
        assert_eq!(
            take(&["purge", "--key-file", "a", "--key-file", "b"]),
            Err(USAGE)
        );
    }

    #[test]
    fn help_and_version_are_commands_not_errors() {
        assert_eq!(run(&["--help"]), Ok(Command::Help));
        assert_eq!(run(&["-h"]), Ok(Command::Help));
        assert_eq!(run(&[]), Ok(Command::Help));
        assert_eq!(run(&["--version"]), Ok(Command::Version));
        assert_eq!(run(&["-V"]), Ok(Command::Version));
    }

    #[test]
    fn parses_global_profile_flag_before_and_after_subcommand() {
        assert!(matches!(
            run(&["--profile", "regulated", "doctor", "--json"]),
            Ok(Command::Doctor(DoctorArgs { profile: Some(p), json: true, .. })) if p == "regulated"
        ));
        assert!(matches!(
            run(&["doctor", "--profile", "edge", "--json"]),
            Ok(Command::Doctor(DoctorArgs { profile: Some(p), json: true, .. })) if p == "edge"
        ));
        assert!(matches!(
            run(&["mcp", "--profile", "regulated", "--allow-write"]),
            Ok(Command::Mcp(McpArgs { profile: Some(p), allow_write: true, .. })) if p == "regulated"
        ));
        assert!(matches!(
            run(&["verify-erased", "--bytes", "--profile"]),
            Ok(Command::VerifyErased(VerifyErasedArgs {
                target: VerifyTarget::Bytes(b),
                profile: None,
                ..
            })) if b == "--profile"
        ));
        assert_eq!(run(&["doctor", "--profile"]), Err(USAGE));
        assert_eq!(
            run(&["--profile", "standard", "doctor", "--profile", "regulated"]),
            Err(USAGE)
        );
    }
}
