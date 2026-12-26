//! # Modul: erase
//!
//! **Zweck:** Quellen löschen und nachweisen (`D-158`, PS §6.4).
//!
//! Weich (`soft`) heißt Retire: unsichtbar, die Bytes bleiben bis
//! [`Contextra::purge`](crate::Contextra::purge). Sonst wird bis `await_level` gewartet (Standard `Purged`) und nur
//! bei `Purged` der Datenordner nach Marken aus den gelöschten Texten durchsucht. Das ist eine Stichprobe (`sample_clean`,
//! `B-760`): je Text nur Fenster zu höchstens 64 Byte aus Anfang, Mitte und Ende, je Vektor
//! ebenso. Externe Kopien, Auslagerungsdateien und die interne Verwaltung von SSDs deckt das
//! auch nicht ab.
//!
//! Die Phasen davor führt die Engine aus. Diese Schicht liefert allein den Befund für die
//! Löschbelege ([`record_check`]); bricht sie vorher ab, bleibt der Beleg „Scan offen“ und
//! stützt sich auf das Siegel (`D-226`). Verschlüsselt gibt es nur diese Grundlage.
//!
//! ## Betreiberpflicht: Zuordnung Person → Quelle (`B-766`)
//!
//! Die Bibliothek bietet keine personenbezogene Suche: Löschen und Prüfen arbeiten
//! ausschließlich über Quellen (Dateipfad/URI) oder Dokumentschlüssel ([`DocKey`]). Welche
//! Quellen oder Schlüssel eine betroffene Person enthalten (einschließlich beiläufiger
//! Erwähnungen), muss die Host-Anwendung selbst pflegen. Originaldateien außerhalb des
//! `data_dir` entfernt Contextra nicht; gelöschte Dokumente mit eigenem [`DocKey`] sind
//! über [`Contextra::verify_erased`](crate::Contextra::verify_erased) nur anhand ihres
//! Schlüssels prüfbar (siehe [`VerifyReport::unchecked_own_keys`]).

use std::collections::{BTreeMap, BTreeSet};
use std::io::{ErrorKind, Read};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use contextra_engine::{
    BatchEraseItem, CollectionHandle, DeletionProofV4, DerivedPolicy, DiskFinding, EraseOptions,
    EraseOutcome, ErasePreview, EraseStage, ErasureEvidence, ErasureMarks, ExpectedVersion,
    Principal, PurgeBasis, MAX_ERASE_BATCH_DOCS,
};
use contextra_ports::clock::{Clock, SystemClock};
use contextra_types::{
    AwaitLevel, CollectionName, ContextraError, DocKey, ErasureException, ErasurePolicy,
    ErasureReason,
};

/// Blockgröße für den speicherbegrenzten Plattenscan (1 MiB).
const SCAN_BLOCK_BYTES: usize = 1 << 20;
/// Dateiname des Verschlüsselungskopfes im Store-Datenverzeichnis (`contextra_crypto::keys_file::KEYS_FILE`).
const KEYS_HEADER_FILE: &str = "keys.hdr";

/// Grund, warum ein Plattenscan nach einer Löschung nicht aussagekräftig möglich war (`SPEC-HO A1a`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotCheckable {
    /// Es lagen keine prüfbaren Inhaltsmarken vor (z. B. nur leere Texte).
    TextTooShort,
    /// Das Datenverzeichnis ist verschlüsselt; ein Klartextscan im Chiffrat beweist nichts.
    Encrypted,
    /// Die Texte standen schon vor dem Löschen nicht als Klartext auf der Platte; ihr Fehlen
    /// danach belegt nichts.
    NotConfirmed,
    /// Alle Marken kommen auch in noch gespeicherten Quellen vor.
    SharedText,
}

/// Ehrliches Ergebnis des Plattenscans nach einer Löschung (`SPEC-HO A1a`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiskCheck {
    /// Der Plattenscan war nicht möglich (kein Beweis für Sauberkeit).
    NotPossible(NotCheckable),
    /// Stichprobe ohne Fund (`sample_clean`): Keine der `marks` Marken steht mehr in den
    /// `files` Dateien. Die Marken sind Fenster aus Anfang, Mitte und Ende der gelöschten
    /// Inhalte, keine Vollabdeckung (`B-760`): Ein Rest außerhalb der Fenster, etwa ein
    /// kurzer Ausschnitt, ein einzelner Term oder eine andere Kodierung, fällt nicht auf.
    Clean { files: usize, marks: NonZeroUsize },
    /// Der Plattenscan hat noch Vorkommen gelöschter Marken gefunden.
    Residue { occurrences: NonZeroUsize },
}

/// Optionen für [`Contextra::delete_source`](crate::Contextra::delete_source),
/// [`Contextra::erase_batch`](crate::Contextra::erase_batch), [`drop_collection`] und
/// [`erase_tenant`]. `true`/`false` ergibt die Standardwerte mit `soft`.
///
/// # Rechtliche Voraussetzung bei [`DerivedPolicy::Keep`] (`B-765`)
/// Standardmäßig gilt [`DerivedPolicy::Reject`]. Abgeleitete Dokumente können Personenbezug
/// der gelöschten Quelle tragen (Art. 17 DSGVO). [`DerivedPolicy::Keep`] ist daher nur
/// zulässig, wenn die behaltenen Ableitungen anonymisiert sind oder auf einer eigenen
/// Rechtsgrundlage beruhen, und erfordert zusätzlich `confirm_keep_derived = true`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceEraseOptions {
    /// Nur ausblenden (`Retired`), die Bytes bleiben auf der Platte.
    pub soft: bool,
    /// Löschgrund für das Journal.
    pub reason: ErasureReason,
    /// Richtlinie für das Journal.
    pub policy: ErasurePolicy,
    /// Umgang mit abgeleiteten Dokumenten; Standard: [`DerivedPolicy::Reject`].
    /// Bei [`DerivedPolicy::Keep`] muss [`Self::confirm_keep_derived`] auf `true` stehen
    /// (behalten nur bei Anonymisierung oder eigener Rechtsgrundlage, Art. 17 DSGVO, `B-765`).
    pub derived: DerivedPolicy,
    /// Ausdrückliche Bestätigung bei [`DerivedPolicy::Keep`] (Art. 17 DSGVO, `B-765`): behaltene Ableitungen müssen anonymisiert sein oder auf einer eigenen Rechtsgrundlage beruhen.
    pub confirm_keep_derived: bool,
    /// Stufe, bis zu der ohne `soft` gewartet wird; der Plattenscan läuft nur bei `Purged`.
    pub await_level: AwaitLevel,
}

impl Default for SourceEraseOptions {
    fn default() -> Self {
        Self {
            soft: false,
            reason: ErasureReason::UserRequest,
            policy: ErasurePolicy::default(),
            derived: DerivedPolicy::Reject,
            confirm_keep_derived: false,
            await_level: AwaitLevel::Purged,
        }
    }
}

impl From<bool> for SourceEraseOptions {
    fn from(soft: bool) -> Self {
        Self {
            soft,
            ..Self::default()
        }
    }
}

/// Was [`Contextra::erase_batch`](crate::Contextra::erase_batch) löschen soll: Quellen wie beim
/// Einlesen oder, für Aufrufer mit eigenen Schlüsseln (MCP), Dokumentschlüssel.
///
/// Eine personenbezogene Auflösung (`Person → Quelle/DocKey`) übernimmt die Host-Anwendung
/// (`B-766`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EraseSelection {
    /// Pfade beziehungsweise URIs der Quellen.
    Sources(Vec<String>),
    /// Dokumentschlüssel.
    Documents(Vec<DocKey>),
}

impl From<Vec<String>> for EraseSelection {
    fn from(sources: Vec<String>) -> Self {
        Self::Sources(sources)
    }
}

impl From<Vec<DocKey>> for EraseSelection {
    fn from(keys: Vec<DocKey>) -> Self {
        Self::Documents(keys)
    }
}

/// Ergebnis einer Quelle in [`Contextra::erase_batch`](crate::Contextra::erase_batch).
#[derive(Debug)]
#[non_exhaustive]
pub struct SourceErasure {
    /// Quelle wie übergeben, bei Auswahl nach Schlüsseln der Schlüssel als Text.
    pub source: String,
    /// Betroffene Abschnitte oder der Grund, warum diese Quelle nicht gelöscht wurde.
    pub outcome: Result<usize, ContextraError>,
    /// Stufe und Ausnahmen aus dem Löschkern; `None` bei weichem Löschen oder Fehler.
    pub detail: Option<EraseOutcome>,
    /// Mitgelöschte Ableitung; nur bei Auswahl nach Schlüsseln als eigener Eintrag.
    pub derived: bool,
}

/// Bericht von [`Contextra::erase_batch`](crate::Contextra::erase_batch).
#[derive(Debug)]
#[non_exhaustive]
pub struct BatchEraseReport {
    /// Gesamtnachweis; `report.stage` ist nur gesetzt, wenn jede Quelle gelöscht wurde.
    pub report: EraseReport,
    /// Je übergebener Quelle ein Eintrag in Eingabereihenfolge. Bei Auswahl nach Schlüsseln
    /// je verschiedenem Schlüssel einer, danach die mitgelöschten Ableitungen.
    pub sources: Vec<SourceErasure>,
}

/// Nachweis von [`Contextra::delete_source`](crate::Contextra::delete_source) und
/// [`Contextra::purge`](crate::Contextra::purge).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct EraseReport {
    /// Niedrigste erreichte Stufe aller Quellen. `Retired`: nur ausgeblendet. `Purged`:
    /// physisch entfernt und belegt. Findet der Plattenscan Reste (`D-222` Nr. 9) oder konnte
    /// er in einem Klartextspeicher nach einer Quelle nicht suchen (`B-862`), höchstens
    /// `Purging`, wie [`Contextra::verify_erased`](crate::Contextra::verify_erased). `None`:
    /// mindestens eine Quelle ist gescheitert.
    pub stage: Option<EraseStage>,
    /// Betroffene Abschnitte, bei `Purged` samt früheren Fassungen.
    pub chunks: usize,
    /// Mitgelöschte abgeleitete Dokumente.
    pub derived_erased: usize,
    /// Ausdrücklich behaltene abgeleitete Dokumente.
    pub derived_kept: usize,
    /// Ausnahmen aus dem Siegel, z. B. ein älterer noch gelesener Snapshot.
    pub exceptions: Vec<ErasureException>,
    /// `true`: Mindestens eine Quelle stützt sich auf einen Beleg ohne Ausnahmenliste;
    /// `exceptions` ist dann unvollständig, nicht „keine“ (`B-742`).
    pub exceptions_unknown: bool,
    /// Durchsuchte Dateien; `0` bei weichem Löschen oder nicht prüfbarem Scan.
    pub files_scanned: usize,
    /// Durchsuchte Bytes; `0` bei weichem Löschen oder nicht prüfbarem Scan.
    pub bytes_scanned: u64,
    /// Gefundene Marken gelöschter Texte, die in keiner gespeicherten Quelle mehr stehen.
    pub occurrences: usize,
    /// Marken, die auch gespeicherte Quellen enthalten und deshalb nicht prüfbar sind.
    pub shared_marks: usize,
    /// Ergebnis des Plattenscans (`None` bei weichem Löschen ohne Scan).
    pub disk_check: Option<DiskCheck>,
}

/// Ergebnis von [`Contextra::verify_erased`](crate::Contextra::verify_erased).
///
/// Geprüft wird ausschließlich nach Quelle bzw. Dokumentschlüssel; die Zuordnung betroffener
/// Personen zu Quellen oder eigenen [`DocKey`]-Werten ist Aufgabe der Host-Anwendung (`B-766`).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct VerifyReport {
    /// Beleg aus Manifest, Löschjournal und Datensätzen.
    pub evidence: ErasureEvidence,
    /// Belegte Stufe; `None`, wenn die Quelle lebt oder nichts über sie bekannt ist.
    pub stage: Option<EraseStage>,
    /// Unix-Zeitstempel der Prüfung (Sekunden).
    pub timestamp: u64,
    /// Dateien des Datenverzeichnisses mit mehr als einem Hardlink (`D-193`; außerhalb Unix
    /// leer): Über den zweiten Namen können gelöschte Bytes erhalten bleiben.
    pub hardlinked_files: Vec<PathBuf>,
    /// Ausnahmen aus den Löschbelegen; nur bei belegtem `Purged` aussagekräftig. `None` heißt
    /// dann unbekannt (Beleg älterer Fassung), nicht „keine“.
    pub exceptions: Option<Vec<ErasureException>>,
    /// Behaltene Ableitungen laut Beleg; `None` wie bei `exceptions`.
    pub derived_kept: Option<usize>,
    /// `true`: Unter der Quelle ist nichts bekannt, der Store führt aber Löschbelege. Geprüft
    /// sind nur die Schlüssel, die sich aus der Quelle ergeben, und lebende Dokumente mit
    /// dieser URI. Ein gelöschtes Dokument mit eigenem `DocKey` ist über die Quelle nicht
    /// auffindbar (Belege nennen keine URI); prüfbar ist es, indem sein Schlüssel als `source`
    /// übergeben wird (`B-763`).
    pub unchecked_own_keys: bool,
}

/// Ergebnis von [`scan_bytes`]. Keine Aussage über eine Löschung, nur über Treffer.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ByteScanReport {
    /// Anzahl geprüfter Dateien.
    pub files_scanned: usize,
    /// Anzahl geprüfter Bytes.
    pub bytes_scanned: u64,
    /// Gefundene Treffer.
    pub hits: usize,
    /// `true`: Das Verzeichnis ist verschlüsselt, `hits == 0` besagt nichts.
    pub encrypted: bool,
    /// Unix-Zeitstempel (Sekunden).
    pub timestamp: u64,
    /// Geprüfte Dateien mit mehr als einem Hardlink (`D-193`; außerhalb Unix leer).
    pub hardlinked_files: Vec<PathBuf>,
}

/// Eindeutige 16-Byte-Kennung dieses Stores aus dem `MANIFEST` (`AP5`).
#[must_use]
pub fn store_id(db: &crate::Contextra) -> [u8; 16] {
    db.engine.store_id()
}

/// Öffentlicher Ed25519-Prüfschlüssel dieses Stores für [`DeletionProofV4`] (`AP5`).
///
/// # Fehler
/// `CapabilityUnsupported` ohne Schlüsselregistratur (unverschlüsselt oder `keys.hdr` v1);
/// sonst Store- oder Kryptofehler.
pub async fn proof_verifying_key(db: &crate::Contextra) -> Result<[u8; 32], ContextraError> {
    db.engine.proof_verifying_key().await
}

/// Liefert den signierten kryptografischen Löschnachweis ([`DeletionProofV4`], kanonische
/// TLV-Bytes) für `source` in `collection`, falls vorhanden (`AP5`).
///
/// Löst `source` analog zu [`Contextra::verify_erased`](crate::Contextra::verify_erased) über
/// alle Schlüsselkandidaten (einschließlich MAC-`DocKey` bei `SEALED_SINCE_GENESIS`) auf.
///
/// # Fehler
/// `InvalidInput` bei leerer Quelle, `NotFound` bei fehlender Collection, sonst Store-Fehler.
pub async fn deletion_proof(
    db: &crate::Contextra,
    collection: &CollectionName,
    source: &str,
) -> Result<Option<Vec<u8>>, ContextraError> {
    if source.is_empty() {
        return Err(ContextraError::InvalidInput(
            "deletion_proof: Quelle darf nicht leer sein".into(),
        ));
    }
    let col = db.collection(collection).await?;
    for key in candidates(&col, source).await? {
        if let Some(proof) = col.deletion_proof(&key).await? {
            return Ok(Some(proof));
        }
    }
    Ok(None)
}

/// Prüft die kanonischen TLV-Bytes eines [`DeletionProofV4`] offline gegen `expected_key` und
/// `expected_store_id`, ohne dass eine Datenbank geöffnet sein muss (`AP5`, `D-216`).
///
/// # Fehler
/// `Crypto` / `InvalidInput` bei Manipulation, falschem Schlüssel, falscher `store_id`,
/// ungültigem TLV-Format oder unbekanntem Signaturalgorithmus.
pub fn verify_deletion_proof(
    bytes: &[u8],
    expected_key: &[u8; 32],
    expected_store_id: &[u8; 16],
) -> Result<DeletionProofV4, ContextraError> {
    DeletionProofV4::decode_and_verify(bytes, expected_key, expected_store_id)
        .map_err(ContextraError::from)
}

/// Prüft die ausdrückliche Bestätigung bei [`DerivedPolicy::Keep`] (`B-765`).
pub(crate) fn check_keep_derived_confirmation(
    options: &SourceEraseOptions,
) -> Result<(), ContextraError> {
    if options.derived == DerivedPolicy::Keep && !options.confirm_keep_derived {
        return Err(ContextraError::PolicyViolation(
            "DerivedPolicy::Keep erfordert confirm_keep_derived = true (B-765)".into(),
        ));
    }
    Ok(())
}

/// Überführt das [`EraseOutcome`] einer Collection- oder Mandanten-Löschung ehrlich in einen
/// [`EraseReport`]. Ohne Einzeltext-Plattenscan wird niemals [`DiskCheck::Clean`] gemeldet.
fn scope_outcome_to_report(outcome: EraseOutcome, encrypted: bool, data_dir: &Path) -> EraseReport {
    let disk_check = if encrypted || is_encrypted_dir(data_dir) {
        Some(DiskCheck::NotPossible(NotCheckable::Encrypted))
    } else {
        None
    };
    EraseReport {
        stage: Some(outcome.stage),
        chunks: outcome.affected_slots,
        derived_erased: 0,
        derived_kept: outcome.derived_kept,
        exceptions: outcome.exceptions,
        exceptions_unknown: outcome.exceptions_unknown,
        files_scanned: 0,
        bytes_scanned: 0,
        occurrences: 0,
        shared_marks: 0,
        disk_check,
    }
}

/// Entfernt eine gesamte Collection dauerhaft und physisch aus dem Store (`AP6`, `I-FAS-2`).
///
/// Die Standard-Collection `"default"` ist geschützt und kann nur über [`erase_tenant`]
/// entfernt werden. Bei [`DerivedPolicy::Keep`] muss `confirm_keep_derived = true` gesetzt
/// sein (`B-765`).
///
/// # Fehler
/// - `PolicyViolation`, wenn `DerivedPolicy::Keep` ohne `confirm_keep_derived = true` gewählt ist.
/// - `InvalidInput`, wenn `collection` `"default"` ist.
/// - `NotFound`, wenn die Collection nicht existiert.
/// - `CapabilityUnsupported`, wenn `AwaitLevel::CryptoErased` auf einem unverschlüsselten Store
///   angefordert wird.
/// - `DurabilityOutcomeUnknown` oder andere Store-Fehler bei unvollständigem Abschluss.
pub async fn drop_collection(
    db: &crate::Contextra,
    collection: &CollectionName,
    options: impl Into<SourceEraseOptions>,
) -> Result<EraseReport, ContextraError> {
    let opts = options.into();
    check_keep_derived_confirmation(&opts)?;
    if !opts.soft && opts.await_level == AwaitLevel::CryptoErased && !db.encrypted {
        return Err(ContextraError::capability_unsupported(
            "erase.crypto_erased",
            "Kryptolöschung erfordert einen verschlüsselten Store",
        ));
    }
    let engine_opts = EraseOptions {
        reason: opts.reason,
        policy: opts.policy,
        derived: opts.derived,
    };
    let outcome = db
        .engine
        .drop_collection(db.tenant(), collection, &engine_opts)
        .await?;
    Ok(scope_outcome_to_report(outcome, db.encrypted, &db.data_dir))
}

/// Entfernt den gesamten Mandanten dieser Instanz dauerhaft und physisch einschließlich der
/// Standard-Collection `"default"` (`AP6`, `I-FAS-2`).
///
/// Bei [`DerivedPolicy::Keep`] muss `confirm_keep_derived = true` gesetzt sein (`B-765`).
///
/// # Fehler
/// - `PolicyViolation`, wenn `DerivedPolicy::Keep` ohne `confirm_keep_derived = true` gewählt ist.
/// - `CapabilityUnsupported`, wenn `AwaitLevel::CryptoErased` auf einem unverschlüsselten Store
///   angefordert wird.
/// - `DurabilityOutcomeUnknown` oder andere Store-Fehler bei unvollständigem Abschluss.
pub async fn erase_tenant(
    db: &crate::Contextra,
    options: impl Into<SourceEraseOptions>,
) -> Result<EraseReport, ContextraError> {
    let opts = options.into();
    check_keep_derived_confirmation(&opts)?;
    if !opts.soft && opts.await_level == AwaitLevel::CryptoErased && !db.encrypted {
        return Err(ContextraError::capability_unsupported(
            "erase.crypto_erased",
            "Kryptolöschung erfordert einen verschlüsselten Store",
        ));
    }
    let engine_opts = EraseOptions {
        reason: opts.reason,
        policy: opts.policy,
        derived: opts.derived,
    };
    let outcome = db.engine.erase_tenant(db.tenant(), &engine_opts).await?;
    Ok(scope_outcome_to_report(outcome, db.encrypted, &db.data_dir))
}

/// Aktueller Unix-Zeitstempel in Sekunden über den `Clock`-Port.
pub fn unix_timestamp_s() -> u64 {
    SystemClock::new().now_unix_nanos() / 1_000_000_000
}

fn is_encrypted_dir(data_dir: &Path) -> bool {
    data_dir.join(KEYS_HEADER_FILE).exists()
}

/// Sucht eine Bytefolge ohne Beachtung der ASCII-Großschreibung in allen Dateien unter
/// `data_dir`. Kein Treffer belegt keine Löschung: Die Folge kann falsch geschrieben, anders
/// kodiert oder nie vorhanden gewesen sein. Den Löschnachweis liefert
/// [`Contextra::verify_erased`](crate::Contextra::verify_erased).
///
/// # Fehler
/// `InvalidInput`, wenn `marker` leer ist, sonst I/O-Fehler.
pub fn scan_bytes(data_dir: &Path, marker: &str) -> Result<ByteScanReport, ContextraError> {
    if marker.is_empty() {
        return Err(ContextraError::InvalidInput(
            "scan_bytes: Bytefolge darf nicht leer sein".into(),
        ));
    }
    let needles = BTreeSet::from([marker.as_bytes().to_vec()]);
    let (files_scanned, bytes_scanned, hits, hardlinked_files) = scan_needles(data_dir, &needles)?;
    Ok(ByteScanReport {
        files_scanned,
        bytes_scanned,
        hits,
        encrypted: is_encrypted_dir(data_dir),
        timestamp: unix_timestamp_s(),
        hardlinked_files,
    })
}

/// Dateien unter `data_dir` mit mehr als einem Hardlink, sortiert.
///
/// # Fehler
/// I/O-Fehler beim Durchlaufen des Verzeichnisses.
pub fn hardlinked_files(data_dir: &Path) -> Result<Vec<PathBuf>, ContextraError> {
    let mut files = Vec::new();
    for_each_file(data_dir, |path| {
        if has_multiple_hardlinks(path)? {
            files.push(path.to_path_buf());
        }
        Ok(())
    })?;
    files.sort();
    Ok(files)
}

/// Rang für „der ungünstigste Befund zählt“, wenn eine Quelle in mehreren Collections liegt.
fn evidence_rank(evidence: &ErasureEvidence) -> u8 {
    match evidence {
        ErasureEvidence::Unknown => 0,
        ErasureEvidence::Purged {
            basis: PurgeBasis::ContentScan,
            ..
        } => 1,
        // Die schwächere Grundlage gilt für die ganze Quelle.
        ErasureEvidence::Purged { .. } => 2,
        ErasureEvidence::Unscanned => 3,
        ErasureEvidence::Pending => 4,
        ErasureEvidence::Retired { .. } => 5,
        _ => 6,
    }
}

pub(crate) async fn verify_erased(
    collections: Vec<CollectionHandle>,
    data_dir: &Path,
    source: &str,
) -> Result<VerifyReport, ContextraError> {
    if source.is_empty() {
        return Err(ContextraError::InvalidInput(
            "verify_erased: Quelle darf nicht leer sein".into(),
        ));
    }
    let mut evidence = ErasureEvidence::Unknown;
    let mut receipts = Vec::new();
    for col in &collections {
        for key in candidates(col, source).await? {
            let found = col.erasure_evidence(&key).await?;
            if matches!(found, ErasureEvidence::Purged { .. }) {
                receipts.extend(col.erasure_receipt(&key).await?);
            }
            if evidence_rank(&found) > evidence_rank(&evidence) {
                evidence = found;
            }
        }
    }
    let mut unchecked_own_keys = false;
    if evidence == ErasureEvidence::Unknown {
        for col in &collections {
            unchecked_own_keys |= col.has_erasure_receipts().await?;
        }
    }
    let stage = match &evidence {
        ErasureEvidence::Purged { .. } => Some(EraseStage::Purged),
        // Offener oder gescheiterter Plattenscan ist nie `Purged` (`B-747`, `D-226`).
        ErasureEvidence::Pending | ErasureEvidence::Unscanned => Some(EraseStage::Purging),
        ErasureEvidence::Retired { .. } => Some(EraseStage::Retired),
        _ => None,
    };
    let root = data_dir.to_path_buf();
    let hardlinked_files = crate::ingest::blocking(move || hardlinked_files(&root)).await??;
    Ok(VerifyReport {
        evidence,
        stage,
        timestamp: unix_timestamp_s(),
        hardlinked_files,
        // Ein Beleg ohne Angabe macht die Summe unbekannt.
        exceptions: receipts
            .iter()
            .map(|r| r.exceptions.as_ref())
            .collect::<Option<Vec<_>>>()
            .filter(|all| !all.is_empty())
            .map(|all| {
                let mut union: Vec<ErasureException> = Vec::new();
                for exception in all.into_iter().flatten() {
                    if !union.contains(exception) {
                        union.push(exception.clone());
                    }
                }
                union
            }),
        derived_kept: receipts
            .iter()
            .map(|r| r.derived_kept)
            .collect::<Option<Vec<_>>>()
            .filter(|all| !all.is_empty())
            .map(|all| all.into_iter().fold(0, usize::saturating_add)),
        unchecked_own_keys,
    })
}

/// Vorschau auf das Löschen von Quellen: je betroffenem Dokument ein Eintrag unter der Quelle,
/// die es zuerst erfasst. Schreibt nichts und sperrt nichts.
///
/// # Fehler
/// Wie [`CollectionHandle::erase_preview`].
pub async fn erase_preview(
    col: &CollectionHandle,
    sources: &[String],
    options: &EraseOptions,
) -> Result<Vec<(String, ErasePreview)>, ContextraError> {
    let mut keys = Vec::with_capacity(sources.len());
    let mut names = BTreeMap::new();
    let by_uri = keys_by_uri(col)?;
    for source in sources {
        for key in resolve(col, &by_uri, source).await? {
            names.entry(key.clone()).or_insert_with(|| source.clone());
            keys.push(key);
        }
    }
    let previews = col.erase_preview(&keys, options).await?;
    Ok(previews
        .into_iter()
        .filter_map(|p| names.remove(&p.doc_key).map(|name| (name, p)))
        .collect())
}

/// Alle Collections für den Abgleich der Marken, dazu Ort und Verschlüsselung des Stores.
pub(crate) struct ScanContext<'a> {
    pub(crate) data_dir: &'a Path,
    pub(crate) encrypted: bool,
    pub(crate) collections: Vec<CollectionHandle>,
}

pub(crate) async fn delete_source(
    col: &CollectionHandle,
    scan: ScanContext<'_>,
    source: &str,
    options: SourceEraseOptions,
) -> Result<EraseReport, ContextraError> {
    check_keep_derived_confirmation(&options)?;
    let selection = EraseSelection::Sources(vec![source.to_string()]);
    let mut batch = erase_batch(col, scan, selection, options).await?;
    match batch.sources.pop().map(|s| s.outcome) {
        Some(Ok(_)) => Ok(batch.report),
        Some(Err(e)) => Err(e),
        None => Err(ContextraError::Internal("Löschstapel ohne Ergebnis".into())),
    }
}

pub(crate) async fn erase_batch(
    col: &CollectionHandle,
    scan: ScanContext<'_>,
    selection: EraseSelection,
    options: SourceEraseOptions,
) -> Result<BatchEraseReport, ContextraError> {
    check_keep_derived_confirmation(&options)?;
    if !options.soft
        && options.await_level == AwaitLevel::CryptoErased
        && !scan.encrypted
        && !is_encrypted_dir(scan.data_dir)
    {
        return Err(ContextraError::capability_unsupported(
            "erase.crypto_erased",
            "Kryptolöschung erfordert einen verschlüsselten Store",
        ));
    }
    let count = match &selection {
        EraseSelection::Sources(sources) => sources.len(),
        EraseSelection::Documents(keys) => keys.len(),
    };
    if count > MAX_ERASE_BATCH_DOCS {
        return Err(ContextraError::InvalidInput(
            format!("erase_batch: {count} Quellen überschreiten {MAX_ERASE_BATCH_DOCS}").into(),
        ));
    }
    let (sources, keys) = match selection {
        EraseSelection::Sources(sources) => {
            let by_uri = keys_by_uri(col)?;
            let mut keys = Vec::with_capacity(sources.len());
            let mut per_source = Vec::with_capacity(sources.len());
            for source in sources {
                let found = resolve(col, &by_uri, &source).await?;
                keys.extend(found.iter().cloned());
                per_source.push((source, found));
            }
            (Some(per_source), keys)
        }
        EraseSelection::Documents(keys) => (None, keys),
    };

    let physical = !options.soft && options.await_level == AwaitLevel::Purged;
    let mut report = EraseReport::default();
    let mut stage: Option<EraseStage> = None;
    let mut all_ok = true;
    let mut by_key: BTreeMap<DocKey, Result<usize, ContextraError>> = BTreeMap::new();
    let mut details: BTreeMap<DocKey, EraseOutcome> = BTreeMap::new();
    let mut derived_keys = Vec::new();
    let mut marks = ErasureMarks::default();
    if options.soft {
        hide_batch(col, &keys, options.derived, &mut by_key, &mut report).await?;
        stage = Some(EraseStage::Retired);
    } else {
        let (items, found) = erase_in_engine(col, keys.clone(), &options).await?;
        marks = found;
        for item in items {
            let is_derived = !keys.contains(&item.doc_key);
            match &item.outcome {
                Ok(outcome) => {
                    // Bei `AwaitLevel::CryptoErased` kein Plattenscan und niemals fälschlich
                    // `Purging` oder `Purged` melden (`B-862`).
                    let reported_stage = if options.await_level == AwaitLevel::CryptoErased {
                        lower_stage(outcome.stage, EraseStage::CryptoErased)
                    } else {
                        outcome.stage
                    };
                    stage = Some(stage.map_or(reported_stage, |s| lower_stage(s, reported_stage)));
                    report.derived_kept = report.derived_kept.saturating_add(outcome.derived_kept);
                    if is_derived {
                        report.derived_erased = report.derived_erased.saturating_add(1);
                        report.chunks = report.chunks.saturating_add(outcome.affected_slots);
                    }
                    report.exceptions_unknown |= outcome.exceptions_unknown;
                    for exception in &outcome.exceptions {
                        if !report.exceptions.contains(exception) {
                            report.exceptions.push(exception.clone());
                        }
                    }
                    let mut detail = outcome.clone();
                    detail.stage = reported_stage;
                    details.insert(item.doc_key.clone(), detail);
                }
                // Eine gescheiterte Ableitung hält Inhalt der Quelle: keine Stufe.
                Err(_) => all_ok &= !is_derived,
            }
            if is_derived {
                derived_keys.push(item.doc_key.clone());
            }
            by_key.insert(item.doc_key, item.outcome.map(|o| o.affected_slots));
        }
    }

    // Vor dem Verbrauch von `by_key`: Diese Belege bekommen den Befund des Plattenscans.
    let checked: Vec<DocKey> = by_key.keys().cloned().collect();
    if physical && by_key.values().any(Result::is_ok) {
        let marks = check_disk(&scan, marks, &mut report).await?;
        record_check(col, &marks, &checked, &report).await?;
        if report.occurrences > 0 {
            stage = stage.map(|s| lower_stage(s, EraseStage::Purging));
            for detail in details.values_mut() {
                detail.stage = lower_stage(detail.stage, EraseStage::Purging);
            }
        }
        // Keine Stufe behauptet mehr als der Beleg (`B-862`).
        for key in &checked {
            if by_key.get(key).is_some_and(Result::is_ok) && receipt_unproven(col, key).await? {
                stage = stage.map(|s| lower_stage(s, EraseStage::Purging));
                if let Some(detail) = details.get_mut(key) {
                    detail.stage = lower_stage(detail.stage, EraseStage::Purging);
                }
            }
        }
    }
    let mut results = Vec::with_capacity(keys.len());
    if let Some(sources) = sources {
        let mut erased = BTreeSet::new();
        for (source, found) in sources {
            let (mut chunks, mut hit, mut failed, mut detail) = (0usize, false, None, None);
            for key in &found {
                match by_key.remove(key) {
                    Some(Ok(n)) => {
                        chunks = chunks.saturating_add(n);
                        hit = true;
                        erased.insert(key.clone());
                        if let Some(outcome) = details.remove(key) {
                            merge_outcome(&mut detail, outcome);
                        }
                    }
                    Some(Err(e)) => failed = failed.or(Some(e)),
                    None => {}
                }
            }
            report.chunks = report.chunks.saturating_add(chunks);
            let outcome = match failed {
                Some(e) => Err(e),
                None if hit => Ok(chunks),
                // Eine mehrfach genannte Quelle meldet beim zweiten Mal `NotFound`.
                None => Err(ContextraError::NotFound(format!("{found:?}").into())),
            };
            if outcome.is_err() {
                detail = None;
                // Eine gescheiterte Quelle darf nicht hinter dem Erfolg der übrigen verschwinden.
                all_ok &= found.iter().all(|key| erased.contains(key));
            }
            results.push(SourceErasure {
                source,
                outcome,
                detail,
                derived: false,
            });
        }
    } else {
        let requested = keys.into_iter().map(|key| (key, false));
        for (key, derived) in requested.chain(derived_keys.into_iter().map(|key| (key, true))) {
            // Doppelt genannte Schlüssel stehen nur einmal im Bericht.
            let Some(outcome) = by_key.remove(&key) else {
                continue;
            };
            match &outcome {
                Ok(n) if !derived => report.chunks = report.chunks.saturating_add(*n),
                Ok(_) => {}
                Err(_) => all_ok = false,
            }
            results.push(SourceErasure {
                source: String::from_utf8_lossy(key.as_bytes()).into_owned(),
                outcome,
                detail: details.remove(&key),
                derived,
            });
        }
    }
    report.stage = stage.filter(|_| all_ok);
    Ok(BatchEraseReport {
        report,
        sources: results,
    })
}

/// Fasst die Ergebnisse aller Dokumente einer Quelle zusammen; die niedrigste Stufe gilt.
fn merge_outcome(into: &mut Option<EraseOutcome>, other: EraseOutcome) {
    let Some(sum) = into else {
        *into = Some(other);
        return;
    };
    sum.stage = lower_stage(sum.stage, other.stage);
    sum.affected_slots = sum.affected_slots.saturating_add(other.affected_slots);
    for exception in other.exceptions {
        if !sum.exceptions.contains(&exception) {
            sum.exceptions.push(exception);
        }
    }
    sum.exceptions_unknown |= other.exceptions_unknown;
    sum.derived_kept = sum.derived_kept.saturating_add(other.derived_kept);
    sum.crypto_erased &= other.crypto_erased;
}

/// Löschauftrag an den Kern; Marken für den Plattenscan gibt es nur bei `Purged`.
async fn erase_in_engine(
    col: &CollectionHandle,
    keys: Vec<DocKey>,
    options: &SourceEraseOptions,
) -> Result<(Vec<BatchEraseItem>, ErasureMarks), ContextraError> {
    let engine_options = EraseOptions {
        reason: options.reason,
        policy: options.policy.clone(),
        derived: options.derived,
    };
    let level = options.await_level;
    if level == AwaitLevel::Purged {
        col.erase_batch_with_marks(keys, level, &engine_options)
            .await
    } else {
        let items = col
            .erase_batch_with_options(keys, level, &engine_options)
            .await?;
        Ok((items, ErasureMarks::default()))
    }
}

/// Fortschritt einer Stufe; `Restricted` ist keine Löschung.
fn stage_rank(stage: EraseStage) -> u8 {
    match stage {
        EraseStage::Restricted => 0,
        EraseStage::Retired => 1,
        EraseStage::Gated => 2,
        EraseStage::CryptoErased => 3,
        EraseStage::Purging => 4,
        EraseStage::Purged => 5,
    }
}

fn lower_stage(a: EraseStage, b: EraseStage) -> EraseStage {
    if stage_rank(b) < stage_rank(a) {
        b
    } else {
        a
    }
}

/// Blendet die Quellen aus, je nach `derived` samt Ableitungen (diese zuerst).
async fn hide_batch(
    col: &CollectionHandle,
    keys: &[DocKey],
    derived: DerivedPolicy,
    by_key: &mut BTreeMap<DocKey, Result<usize, ContextraError>>,
    report: &mut EraseReport,
) -> Result<(), ContextraError> {
    for key in keys {
        if by_key.contains_key(key) {
            continue;
        }
        // Nur sichtbare: Ausblenden soll verhindern, dass der Inhalt der Quelle weiter geliefert
        // wird, und schon ausgeblendete Ableitungen liefern nichts. Ihre Bytes bleiben wie die
        // der Quelle liegen; `erase(…, Purged)` bezieht sie ein (`B-723`).
        let mut dependents = col.derived_documents(key, false).await?;
        dependents.retain(|d| !keys.contains(d));
        match derived {
            DerivedPolicy::Reject if !dependents.is_empty() => {
                let reason = format!(
                    "{} abgeleitete Dokumente enthalten noch Inhalte dieser Quelle: mitlöschen (cascade) oder ausdrücklich behalten (keep-derived)",
                    dependents.len()
                );
                by_key.insert(
                    key.clone(),
                    Err(ContextraError::InvalidInput(reason.into())),
                );
                continue;
            }
            DerivedPolicy::Cascade => {
                for dependent in dependents {
                    let chunks = delete_logically(col, &dependent).await?;
                    report.chunks = report.chunks.saturating_add(chunks);
                    report.derived_erased = report.derived_erased.saturating_add(1);
                }
            }
            DerivedPolicy::Reject | DerivedPolicy::Keep => {
                report.derived_kept = report.derived_kept.saturating_add(dependents.len());
            }
        }
        by_key.insert(key.clone(), delete_logically(col, key).await);
    }
    Ok(())
}

/// Blendet ein Dokument aus (`Retired`) und liefert die Zahl seiner Abschnitte.
async fn delete_logically(col: &CollectionHandle, key: &DocKey) -> Result<usize, ContextraError> {
    let chunks = col
        .get(
            key,
            &Principal::for_tenant(col.tenant()),
            contextra_engine::ScopeOpts {
                exclude_tainted: false,
            },
        )
        .await?
        .chunks
        .len();
    col.delete(key, ExpectedVersion::Any).await?;
    Ok(chunks)
}

pub(crate) async fn purge(scan: ScanContext<'_>) -> Result<EraseReport, ContextraError> {
    let mut report = EraseReport {
        stage: Some(EraseStage::Purged),
        ..EraseReport::default()
    };
    let mut marks = ErasureMarks::default();
    let mut checked = Vec::new();
    for col in &scan.collections {
        let (outcome, col_marks, keys) = col.purge_retired_with_keys().await?;
        checked.push((col, keys));
        marks.extend(col_marks);
        report.chunks = report.chunks.saturating_add(outcome.affected_slots);
        report.stage = report.stage.map(|s| lower_stage(s, outcome.stage));
        report.exceptions_unknown |= outcome.exceptions_unknown;
        for exception in outcome.exceptions {
            if !report.exceptions.contains(&exception) {
                report.exceptions.push(exception);
            }
        }
    }
    let marks = check_disk(&scan, marks, &mut report).await?;
    for (col, keys) in checked {
        record_check(col, &marks, &keys, &report).await?;
        for key in &keys {
            if receipt_unproven(col, key).await? {
                report.stage = report.stage.map(|s| lower_stage(s, EraseStage::Purging));
            }
        }
    }
    // `B-764`: Abgelaufene Löschbelege und Löschnachweise im selben Lauf physisch entfernen.
    for col in &scan.collections {
        col.purge_expired_receipts().await?;
    }
    Ok(report)
}

/// Hält den Befund des Plattenscans in den Löschbelegen fest (`B-744`, `B-747`). Bis dahin,
/// auch wenn der Ablauf vorher abbricht, steht der Beleg auf „Scan offen“. Welche Belege der
/// Befund trifft, entscheiden die Marken (`B-767`, [`CollectionHandle::record_scan`]).
async fn record_check(
    col: &CollectionHandle,
    marks: &ErasureMarks,
    keys: &[DocKey],
    report: &EraseReport,
) -> Result<(), ContextraError> {
    let finding = match report.disk_check {
        Some(DiskCheck::Clean { .. }) => DiskFinding::Clean,
        Some(DiskCheck::Residue { .. }) => DiskFinding::Residue,
        // Verschlüsselt sagt keine Bytesuche etwas; es bleibt das Siegel (`D-226`).
        Some(DiskCheck::NotPossible(NotCheckable::Encrypted)) => DiskFinding::SealOnly,
        Some(DiskCheck::NotPossible(_)) => DiskFinding::NotCheckable,
        None => return Ok(()),
    };
    col.record_scan(marks, keys, finding).await
}

/// `true`: Der Beleg trägt kein `Purged`, weil ein Rest gefunden wurde oder nach dem Dokument
/// nicht gesucht werden konnte. Verschlüsselt trägt ihn das Siegel (`D-226`).
async fn receipt_unproven(col: &CollectionHandle, key: &DocKey) -> Result<bool, ContextraError> {
    Ok(matches!(
        col.erasure_evidence(key).await?,
        ErasureEvidence::Pending | ErasureEvidence::Unscanned
    ))
}

/// Alle Schlüssel, unter denen `source` liegen kann: aus dem Pfad abgeleitet, `source` selbst
/// als Schlüssel (`upsert` mit eigenem `DocKey`, `B-763`) und jedes lebende Dokument mit dieser
/// URI.
async fn candidates(col: &CollectionHandle, source: &str) -> Result<Vec<DocKey>, ContextraError> {
    let path = absolute_path(source).await?;
    let mut keys = BTreeSet::from([
        crate::ingest::doc_key_for(col, &path)?,
        crate::ingest::doc_key_for(col, source)?,
        // Selbst gewählte Schlüssel stehen unabgeleitet im Store (`B-763`).
        crate::ingest::doc_key(source)?,
    ]);
    let principal = Principal::for_tenant(col.tenant());
    keys.extend(
        col.sources(&principal)?
            .into_iter()
            .filter(|(_, s)| s.uri == source || s.uri == path)
            .map(|(key, _)| key),
    );
    Ok(keys.into_iter().collect())
}

/// Aufgelöster Pfad zu `source`, ersatzweise nur absolut.
async fn absolute_path(source: &str) -> Result<String, ContextraError> {
    let owned = source.to_string();
    let path = crate::ingest::blocking(move || {
        std::fs::canonicalize(&owned).or_else(|_| std::path::absolute(&owned))
    })
    .await??;
    Ok(path.to_str().unwrap_or(source).to_string())
}

/// Lebende Dokumente je Quellen-URI. Einmal je Auftrag gelesen, nicht je Quelle.
fn keys_by_uri(col: &CollectionHandle) -> Result<BTreeMap<String, Vec<DocKey>>, ContextraError> {
    let principal = Principal::for_tenant(col.tenant());
    let mut by_uri: BTreeMap<String, Vec<DocKey>> = BTreeMap::new();
    for (key, source) in col.sources(&principal)? {
        by_uri.entry(source.uri).or_default().push(key);
    }
    Ok(by_uri)
}

/// Schlüssel **aller** Dokumente einer Quelle (`B-778`), auch wenn sie schon weich gelöscht
/// ist. Nie leer: Eine unbekannte Quelle ergibt den abgeleiteten Schlüssel und damit `NotFound`.
async fn resolve(
    col: &CollectionHandle,
    by_uri: &BTreeMap<String, Vec<DocKey>>,
    source: &str,
) -> Result<Vec<DocKey>, ContextraError> {
    let path = absolute_path(source).await?;
    let principal = Principal::for_tenant(col.tenant());
    let direct = crate::ingest::doc_key_for(col, &path)?;
    let mut keys = Vec::new();
    match col
        .get(&direct, &principal, contextra_engine::ScopeOpts::default())
        .await
    {
        Ok(_) => keys.push(direct.clone()),
        Err(ContextraError::NotFound(_)) => {}
        Err(e) => return Err(e),
    }
    for uri in [source, path.as_str()] {
        for key in by_uri.get(uri).into_iter().flatten() {
            if !keys.contains(key) {
                keys.push(key.clone());
            }
        }
    }
    if keys.is_empty() {
        // Ein weich gelöschtes Dokument mit dem Pfad als selbst gewähltem Schlüssel: Ohne
        // MAC-Ableitung ist das `direct` selbst.
        let own = crate::ingest::doc_key(&path)?;
        let known_own =
            own != direct && col.erasure_evidence(&own).await? != ErasureEvidence::Unknown;
        keys.push(if known_own { own } else { direct });
    }
    Ok(keys)
}

/// Zweite, unabhängige Prüfung nach dem Purge: Stehen Marken der gelöschten Texte noch auf der
/// Platte? Der strukturelle Nachweis (`report.stage`) hängt nicht davon ab. Liefert die Marken,
/// nach denen zuletzt gesucht wurde (ohne die geteilten).
async fn check_disk(
    scan: &ScanContext<'_>,
    mut marks: ErasureMarks,
    report: &mut EraseReport,
) -> Result<ErasureMarks, ContextraError> {
    let not_possible = |why| Some(DiskCheck::NotPossible(why));
    if scan.encrypted || is_encrypted_dir(scan.data_dir) {
        report.disk_check = not_possible(NotCheckable::Encrypted);
        return Ok(marks);
    }
    if marks.is_empty() {
        report.disk_check = not_possible(if marks.unconfirmed_count() > 0 {
            NotCheckable::NotConfirmed
        } else {
            NotCheckable::TextTooShort
        });
        return Ok(marks);
    }
    marks = scan_marks(scan.data_dir, marks, report).await?;
    if report.occurrences > 0 {
        // Gleicher Text in einer gespeicherten Quelle ist kein Rest. Erst jetzt prüfen: Der
        // Abgleich liest den Bestand und ist ohne Treffer überflüssig.
        for col in &scan.collections {
            let shared = col.exclude_stored_texts(&mut marks).await?;
            report.shared_marks = report.shared_marks.saturating_add(shared);
        }
        if marks.is_empty() {
            report.occurrences = 0;
            report.disk_check = not_possible(NotCheckable::SharedText);
            return Ok(marks);
        }
        marks = scan_marks(scan.data_dir, marks, report).await?;
    }
    // Nur Namensmarken ergeben nie `Clean`: Dann wurde kein Text geprüft (`B-745`).
    report.disk_check = match (
        NonZeroUsize::new(report.occurrences),
        NonZeroUsize::new(marks.len()).filter(|_| marks.text_len() > 0),
    ) {
        (Some(occurrences), _) => Some(DiskCheck::Residue { occurrences }),
        (None, Some(marks)) => Some(DiskCheck::Clean {
            files: report.files_scanned,
            marks,
        }),
        (None, None) if report.shared_marks > 0 => not_possible(NotCheckable::SharedText),
        (None, None) if marks.unconfirmed_count() > 0 => not_possible(NotCheckable::NotConfirmed),
        (None, None) => not_possible(NotCheckable::TextTooShort),
    };
    // Bei gefundenem Rest nie `Purged` melden (`D-222` Nr. 9).
    if report.occurrences > 0 {
        report.stage = report.stage.map(|s| lower_stage(s, EraseStage::Purging));
    }
    Ok(marks)
}

async fn scan_marks(
    data_dir: &Path,
    marks: ErasureMarks,
    report: &mut EraseReport,
) -> Result<ErasureMarks, ContextraError> {
    let root = data_dir.to_path_buf();
    let (marks, scan) = crate::ingest::blocking(move || {
        let scan = marks.scan_dir(&root);
        (marks, scan)
    })
    .await?;
    (
        report.files_scanned,
        report.bytes_scanned,
        report.occurrences,
    ) = scan?;
    Ok(marks)
}

/// Ruft `f` für jede Datei unter `root` auf. Dateien, die währenddessen verschwinden
/// (Flush, Verdichtung), werden übergangen.
fn for_each_file(
    root: &Path,
    mut f: impl FnMut(&Path) -> Result<(), ContextraError>,
) -> Result<(), ContextraError> {
    let mut open: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(dir) = open.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Err(e) if e.kind() == ErrorKind::NotFound && dir != root => continue,
            other => other?,
        };
        for entry in entries {
            let entry = entry?;
            let kind = match entry.file_type() {
                Err(e) if e.kind() == ErrorKind::NotFound => continue,
                other => other?,
            };
            if kind.is_dir() {
                open.push(entry.path());
            } else {
                f(&entry.path())?;
            }
        }
    }
    Ok(())
}

/// Zählt Vorkommen beliebiger Bytefolgen blockweise (1 MiB, auch kürzer als `MARK_MIN`,
/// case-insensitiv) ohne Voll-Datei-Allokation im RAM und erfasst Dateien mit > 1 Hardlink.
fn scan_needles(
    root: &Path,
    needles: &BTreeSet<Vec<u8>>,
) -> Result<(usize, u64, usize, Vec<PathBuf>), ContextraError> {
    let lower_needles: Vec<Vec<u8>> = needles
        .iter()
        .filter(|n| !n.is_empty())
        .map(|n| n.to_ascii_lowercase())
        .collect();
    let max_len = lower_needles.iter().map(Vec::len).max().unwrap_or(0);
    let (mut files, mut total_bytes, mut found) = (0usize, 0u64, 0usize);
    let mut hardlinked_files = Vec::new();
    for_each_file(root, |path| {
        let file = match contextra_engine::open_for_scan(path) {
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
            other => other?,
        };
        if has_multiple_hardlinks(path)? {
            hardlinked_files.push(path.to_path_buf());
        }
        // Leere Datei (`None`): geprüft, ohne Bytes.
        let (hits, bytes) = match file {
            Some(file) => scan_file_needles(file, &lower_needles, max_len)?,
            None => (0, 0),
        };
        found = found.saturating_add(hits);
        total_bytes = total_bytes.saturating_add(bytes);
        files = files.saturating_add(1);
        Ok(())
    })?;
    hardlinked_files.sort();
    Ok((files, total_bytes, found, hardlinked_files))
}

fn has_multiple_hardlinks(path: &Path) -> Result<bool, ContextraError> {
    match contextra_sys::hard_link_count(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        links => Ok(links? > 1),
    }
}

fn scan_file_needles(
    mut file: std::fs::File,
    lower_needles: &[Vec<u8>],
    max_len: usize,
) -> Result<(usize, u64), ContextraError> {
    if max_len == 0 {
        return Ok((0, file.metadata()?.len()));
    }
    let overlap = max_len.saturating_sub(1);
    let mut buffer = Vec::with_capacity(SCAN_BLOCK_BYTES.saturating_add(overlap));
    let mut found = 0usize;
    let mut total_bytes = 0u64;
    loop {
        let prev_len = buffer.len();
        let read = (&mut file)
            .take(SCAN_BLOCK_BYTES as u64)
            .read_to_end(&mut buffer)?;
        total_bytes = total_bytes.saturating_add(read as u64);
        if let Some(new_bytes) = buffer.get_mut(prev_len..) {
            new_bytes.make_ascii_lowercase();
        }
        let last = read == 0;
        let end = if last {
            buffer.len()
        } else {
            buffer.len().saturating_sub(overlap)
        };
        for start in 0..end {
            let Some(rest) = buffer.get(start..) else {
                break;
            };
            for needle in lower_needles {
                if rest.starts_with(needle) {
                    found = found.saturating_add(1);
                }
            }
        }
        if last {
            return Ok((found, total_bytes));
        }
        buffer.drain(..end);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn scan_needles_finds_needle_across_block_boundary() {
        let dir = tempfile::tempdir().unwrap();
        let needle = b"boundary-canary-marke";
        // Platziere die Marke genau über die 1-MiB-Grenze hinweg.
        let mut content = vec![b'x'; (1 << 20) - 5];
        content.extend_from_slice(needle);
        content.extend_from_slice(&[b'y'; 1024]);
        std::fs::write(dir.path().join("big.bin"), &content).unwrap();

        let mut needles = BTreeSet::new();
        needles.insert(needle.to_vec());
        let (files, bytes, hits, hardlinked) = scan_needles(dir.path(), &needles).unwrap();
        assert_eq!(files, 1);
        assert_eq!(bytes, content.len() as u64);
        assert_eq!(hits, 1);
        assert!(hardlinked.is_empty());
    }

    /// `B-769`: Eine Sperrdatei mit Inhalt wird gelesen wie jede Datei, nie nach Namen
    /// übergangen.
    #[test]
    fn sperrdatei_mit_inhalt_ist_nicht_sauber() {
        let dir = tempfile::tempdir().unwrap();
        for name in [".dirlock", "LOCK"] {
            std::fs::write(dir.path().join(name), b"kanarie-sperrdatei-7f3a").unwrap();
        }
        let report = scan_bytes(dir.path(), "kanarie-sperrdatei-7f3a").unwrap();
        assert_eq!((report.files_scanned, report.hits), (2, 2));
    }

    /// `B-769`: Unter Linux steht die fehlende Leseberechtigung für die verbindliche Sperre
    /// unter Windows. Leer ist ohne Öffnen geprüft, mit Inhalt ist der Scan ein Fehler.
    #[cfg(unix)]
    #[test]
    #[cfg_attr(miri, ignore = "requires OS permissions")]
    fn nicht_lesbare_datei_nur_leer_sauber() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let lock = dir.path().join(".dirlock");
        std::fs::write(&lock, b"").unwrap();
        std::fs::set_permissions(&lock, std::fs::Permissions::from_mode(0o000)).unwrap();
        let leer = scan_bytes(dir.path(), "kanarie-sperrdatei-7f3a").unwrap();
        assert_eq!(
            (leer.files_scanned, leer.bytes_scanned, leer.hits),
            (1, 0, 0)
        );

        std::fs::set_permissions(&lock, std::fs::Permissions::from_mode(0o600)).unwrap();
        std::fs::write(&lock, b"kanarie-sperrdatei-7f3a").unwrap();
        std::fs::set_permissions(&lock, std::fs::Permissions::from_mode(0o000)).unwrap();
        // Wer trotz Modus 0 lesen darf (root), kann den Fall nicht nachstellen.
        if std::fs::File::open(&lock).is_err() {
            let err = scan_bytes(dir.path(), "kanarie-sperrdatei-7f3a").unwrap_err();
            assert!(matches!(err, ContextraError::Io(_)), "{err:?}");
        }
    }
}
