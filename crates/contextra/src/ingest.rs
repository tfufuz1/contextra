//! # Modul: ingest
//!
//! **Zweck:** Ordner und Dateien einlesen (`D-160`, PS §6.3).
//!
//! **Ablauf:** Dateien unter der Wurzel auflisten (ohne versteckte Einträge, symbolische
//! Verweise und das eigene Datenverzeichnis), je Datei den BLAKE3-Hash vergleichen,
//! geänderte Dateien extrahieren, in Abschnitte zerlegen und als **ein** Dokument
//! committen. Quellen unter der Wurzel, deren Datei fehlt, werden zurückgezogen (Retire).
//! Was nicht oder nur eingeschränkt aufgenommen wird, steht im Bericht. Hat sich eine solche Datei geändert (zu groß,
//! nicht zerlegbar, zu groß für einen Commit), wird ihr alter Stand ausgeblendet; bei Lese- und
//! Provider-Fehlern, die vorübergehen können, bleibt er stehen.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use contextra_engine::{
    CollectionHandle, DocumentWrite, ExpectedVersion, IngestChunk, ManifestSource, MetadataScalar,
    Principal, RecordFlags, ScopeOpts, WriteOutcome,
};
use contextra_ingest::detect::{detect, DetectHints};
use contextra_ingest::extractor::{ExtractContext, ResourceBudget};
use contextra_ingest::format::FormatId;
use contextra_ingest::limits::{ExtractPolicy, IngestLimits, MAX_INGEST_DOC_BYTES};
use contextra_ingest::registry::ExtractorRegistry;
use contextra_ingest::sections::{sections, Section, MIN_CHARS};
use contextra_types::{ContextraError, DocKey, ErrorClass};

use crate::ProviderStatus;

/// Version der Zerlegung; eine Erhöhung liest alle Quellen neu ein.
pub const CHUNKER_VERSION: u32 = 4;

/// Zerlegt freien Text (einschließlich Markdown-Überschriften) mit demselben Chunker wie `ingest_path`.
pub fn chunk_text(text: &str) -> Vec<Section> {
    let ir = contextra_ingest::formats::text::markdown::parse_markdown(text);
    sections(&ir)
}
/// Höchstzahl der Abschnitte je Dokument: So viele Abschnitte der Mindestgröße ergibt das
/// größte Rohdokument. Ein Dokument ist ein Commit, also ein WAL-Rahmen (64 MiB im Store);
/// trägt der es samt Vektoren nicht, wird es ganz abgewiesen, nie zum Teil sichtbar.
#[expect(
    clippy::cast_possible_truncation,
    reason = "10 MiB passen in jedes usize"
)]
const MAX_SECTIONS_PER_DOCUMENT: usize = (MAX_INGEST_DOC_BYTES as usize) / MIN_CHARS;
/// Abschnitte je Anfrage an den Embedding-Provider.
const EMBED_BATCH: usize = 256;
const HASH_KEY: &str = "source_hash";
const PAGE_KEY: &str = "page";
/// Größte Länge eines Dokumentschlüssels; längere Pfade werden gehasht.
const MAX_KEY_BYTES: usize = 256;

/// Ergebnis von [`Contextra::ingest_path`](crate::Contextra::ingest_path).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct IngestReport {
    /// Neu aufgenommene Quellen.
    pub added: u32,
    /// Geänderte und ersetzte Quellen.
    pub updated: u32,
    /// Unveränderte Quellen.
    pub unchanged: u32,
    /// Zurückgezogene Quellen, deren Datei fehlt oder keinen Text mehr hat.
    pub removed: u32,
    /// Nicht aufgenommene Dateien mit Grund.
    pub skipped: Vec<SkippedFile>,
    /// Was beim Lesen einer neuen oder geänderten Datei ausgelassen oder geraten wurde
    /// (etwa ein übersprungener Anhang). Unveränderte Quellen melden nichts erneut.
    pub warnings: Vec<FileWarning>,
}

/// Eine Warnung der Extraktion zu einer Datei.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct FileWarning {
    pub path: String,
    pub detail: String,
}

/// Eine nicht aufgenommene Datei.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct SkippedFile {
    pub path: String,
    pub reason: String,
}

/// Gefundene Dateien unter der Wurzel.
struct Listing {
    root: PathBuf,
    files: Vec<PathBuf>,
    /// Nicht lesbare Verzeichnisse: Darunter wird nichts entfernt.
    unreadable: Vec<SkippedFile>,
}

struct Extracted {
    sections: Vec<Section>,
    mime: &'static str,
    warnings: Vec<String>,
}

pub(crate) async fn run(
    col: &CollectionHandle,
    provider: &ProviderStatus,
    data_dir: &Path,
    root: &Path,
) -> Result<IngestReport, ContextraError> {
    let (root, data_dir) = (root.to_path_buf(), data_dir.to_path_buf());
    let listing = blocking(move || list(&root, &data_dir)).await??;

    let principal = Principal::for_tenant(col.tenant());
    // Mehrere Dokumente können dieselbe URI tragen (`B-778`).
    let mut known: BTreeMap<String, Vec<DocKey>> = BTreeMap::new();
    for (key, source) in col.sources(&principal)? {
        known.entry(source.uri).or_default().push(key);
    }

    let mut report = IngestReport {
        skipped: listing.unreadable.clone(),
        ..IngestReport::default()
    };
    let registry = Arc::new(ExtractorRegistry::with_defaults());
    let mut seen = BTreeSet::new();

    for path in listing.files {
        let Some(uri) = path.to_str().map(str::to_string) else {
            report
                .skipped
                .push(skipped(&path, "Pfad ist kein gültiges UTF-8"));
            continue;
        };
        seen.insert(uri.clone());
        // Ersetzt wird der selbst angelegte Schlüssel, sonst das erste Dokument der Quelle.
        let previous = match known.get(&uri) {
            Some(keys) => {
                let own = doc_key_for(col, &uri)?;
                keys.iter()
                    .find(|key| **key == own)
                    .or_else(|| keys.first())
                    .cloned()
            }
            None => None,
        };
        let read = {
            let path = path.clone();
            blocking(move || read_limited(&path)).await?
        };
        let bytes = match read {
            Ok(bytes) => bytes,
            // Über der Grenze war die Datei noch nie aufnehmbar: Der Bestand ist veraltet.
            Err(ReadError::TooLarge(limit)) => {
                let reason = format!("größer als {limit} Bytes");
                reject(col, &mut report, &path, reason, previous.as_ref()).await?;
                continue;
            }
            Err(ReadError::Io(e)) => {
                report.skipped.push(skipped(&path, &e.to_string()));
                continue;
            }
        };
        let hash = format!("{CHUNKER_VERSION}:{}", blake3::hash(&bytes).to_hex());
        // Ausgeblendet wird nur, was sich geändert hat: Eine neue `CHUNKER_VERSION` oder ein
        // Build ohne Office-Parser darf unveränderte Quellen nicht entfernen.
        let mut stale = None;
        if let Some(key) = &previous {
            let stored = stored_hash(col, key, &principal).await?;
            if stored.as_deref() == Some(hash.as_str()) {
                report.unchanged += 1;
                continue;
            }
            if stored.as_deref().map(content_hash) != Some(content_hash(&hash)) {
                stale = Some(key);
            }
        }
        let extracted = {
            let (registry, path) = (Arc::clone(&registry), path.clone());
            blocking(move || extract(&registry, &path, &bytes)).await?
        };
        let extracted = match extracted {
            Ok(extracted) => extracted,
            Err(mut reason) => {
                note_kept(&mut reason, previous.as_ref(), stale);
                reject(col, &mut report, &path, reason, stale).await?;
                continue;
            }
        };
        // Vor allen weiteren Ausstiegen: Auch eine leere oder abgewiesene Datei behält
        // ihre Warnungen.
        report
            .warnings
            .extend(extracted.warnings.iter().map(|detail| FileWarning {
                path: uri.clone(),
                detail: detail.clone(),
            }));
        if extracted.sections.is_empty() {
            report.skipped.push(skipped(&path, "kein Text gefunden"));
            if let Some(key) = &previous {
                col.delete(key, ExpectedVersion::Any).await?;
                report.removed += 1;
            }
            continue;
        }
        let key = match &previous {
            Some(key) => key.clone(),
            None => doc_key_for(col, &uri)?,
        };
        let write = match document(col, provider, key, uri, extracted, &hash).await {
            Ok(write) => write,
            Err(mut reason) => {
                note_kept(&mut reason, previous.as_ref(), stale);
                report.skipped.push(skipped(&path, &reason));
                continue;
            }
        };
        match col.upsert(write).await {
            Ok(WriteOutcome::Unchanged { .. }) => report.unchanged += 1,
            Ok(WriteOutcome::Committed { .. }) if previous.is_some() => report.updated += 1,
            Ok(WriteOutcome::Committed { .. }) => report.added += 1,
            // Zu groß für einen Commit oder sonst ungültig: betrifft nur diese Datei.
            Err(e) if e.class() == ErrorClass::Input => {
                let mut reason = e.to_string();
                note_kept(&mut reason, previous.as_ref(), stale);
                reject(col, &mut report, &path, reason, stale).await?;
            }
            Err(e) => return Err(e),
        }
    }

    // Eine einzelne Datei sagt nichts über ihre Nachbarn: `starts_with` trifft nur sie selbst.
    known.retain(|uri, _| {
        let path = Path::new(uri);
        !seen.contains(uri)
            && path.starts_with(&listing.root)
            && !listing
                .unreadable
                .iter()
                .any(|dir| path.starts_with(&dir.path))
    });
    for keys in known.into_values() {
        for key in keys {
            col.delete(&key, ExpectedVersion::Any).await?;
        }
        report.removed += 1;
    }
    Ok(report)
}

pub(crate) async fn blocking<T: Send + 'static>(
    job: impl FnOnce() -> T + Send + 'static,
) -> Result<T, ContextraError> {
    tokio::task::spawn_blocking(job)
        .await
        .map_err(|e| ContextraError::Internal(format!("Ingest-Aufgabe abgebrochen: {e}").into()))
}

fn skipped(path: &Path, reason: &str) -> SkippedFile {
    SkippedFile {
        path: path.to_string_lossy().into_owned(),
        reason: reason.to_string(),
    }
}

/// Inhaltsanteil des gespeicherten Hashs (ohne die Version der Zerlegung).
fn content_hash(stored: &str) -> &str {
    stored.split_once(':').map_or(stored, |(_, hash)| hash)
}

/// Ein Bestand, der nicht ausgeblendet wird (unverändert, aber aus einer früheren Zerlegung),
/// kann Text enthalten, den die heutige auslässt. Der Bericht sagt das (`B-614`).
fn note_kept(reason: &mut String, previous: Option<&DocKey>, stale: Option<&DocKey>) {
    if previous.is_some() && stale.is_none() {
        reason.push_str("; Stand einer früheren Zerlegung bleibt suchbar");
    }
}

/// Meldet eine nicht aufnehmbare Datei und blendet ihren veralteten Stand aus (`B-757`).
async fn reject(
    col: &CollectionHandle,
    report: &mut IngestReport,
    path: &Path,
    mut reason: String,
    stale: Option<&DocKey>,
) -> Result<(), ContextraError> {
    if let Some(key) = stale {
        col.delete(key, ExpectedVersion::Any).await?;
        report.removed += 1;
        reason.push_str("; alter Stand ausgeblendet");
    }
    report.skipped.push(skipped(path, &reason));
    Ok(())
}

/// Listet die Dateien unter `root` in stabiler Reihenfolge auf.
fn list(root: &Path, data_dir: &Path) -> Result<Listing, ContextraError> {
    let root = std::fs::canonicalize(root)
        .map_err(|e| ContextraError::InvalidInput(format!("{}: {e}", root.display()).into()))?;
    let data_dir = std::fs::canonicalize(data_dir)?;
    let mut listing = Listing {
        root: root.clone(),
        files: Vec::new(),
        unreadable: Vec::new(),
    };
    if root.is_file() {
        listing.files.push(root);
        return Ok(listing);
    }
    let mut open = vec![root];
    while let Some(dir) = open.pop() {
        if dir == data_dir {
            continue;
        }
        let entries = match std::fs::read_dir(&dir).and_then(Iterator::collect::<Result<Vec<_>, _>>)
        {
            Ok(entries) => entries,
            Err(e) => {
                listing.unreadable.push(skipped(&dir, &e.to_string()));
                continue;
            }
        };
        for entry in entries {
            if entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            match entry.file_type() {
                Ok(kind) if kind.is_dir() => open.push(entry.path()),
                Ok(kind) if kind.is_file() => listing.files.push(entry.path()),
                // Symbolische Verweise und Sonderdateien: Schleifen und Ausbruch vermeiden.
                Ok(_) => {}
                Err(e) => listing
                    .unreadable
                    .push(skipped(&entry.path(), &e.to_string())),
            }
        }
    }
    listing.files.sort();
    Ok(listing)
}

enum ReadError {
    TooLarge(u64),
    Io(std::io::Error),
}

fn read_limited(path: &Path) -> Result<Vec<u8>, ReadError> {
    use std::io::Read;
    let limit = IngestLimits::default().max_document_bytes;
    let file = std::fs::File::open(path).map_err(ReadError::Io)?;
    let mut bytes = Vec::new();
    file.take(limit.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(ReadError::Io)?;
    if bytes.len() as u64 > limit {
        return Err(ReadError::TooLarge(limit));
    }
    Ok(bytes)
}

fn extract(registry: &ExtractorRegistry, path: &Path, bytes: &[u8]) -> Result<Extracted, String> {
    let filename = path.file_name().and_then(|n| n.to_str());
    let hints = DetectHints {
        filename,
        mime: None,
    };
    let format = detect(bytes, &hints).map_err(|e| e.to_string())?.format;
    let mime = match format {
        FormatId::Txt => "text/plain",
        FormatId::Markdown => "text/markdown",
        FormatId::Pdf => "application/pdf",
        FormatId::Docx => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        FormatId::Rtf => "application/rtf",
        FormatId::Tex => "application/x-tex",
        FormatId::Rst => "text/x-rst",
        FormatId::AsciiDoc => "text/asciidoc",
        FormatId::Eml => "message/rfc822",
        FormatId::Mbox => "application/mbox",
        _ => return Err("Dateityp wird nicht unterstützt".to_string()),
    };
    let limits = IngestLimits::default();
    let policy = ExtractPolicy::default();
    let budget = ResourceBudget::new(limits.clone());
    let context = ExtractContext {
        limits: &limits,
        policy: &policy,
        budget: &budget,
        registry,
        filename,
    };
    let ir = registry
        .extract(format, bytes, &context)
        .map_err(|e| e.to_string())?;
    let sections = sections(&ir);
    if sections.len() > MAX_SECTIONS_PER_DOCUMENT {
        return Err(format!("mehr als {MAX_SECTIONS_PER_DOCUMENT} Abschnitte"));
    }
    let warnings = ir
        .warnings
        .iter()
        .map(|w| format!("{:?}: {}", w.code, w.detail))
        .collect();
    Ok(Extracted {
        sections,
        mime,
        warnings,
    })
}

/// Schlüssel für eine neu aufgenommene Quelle (`D-229` Nr. 2): In einem Store mit
/// `SEALED_SINCE_GENESIS` steht statt der URI ihr MAC unter dem Installationsschlüssel, sonst
/// läge sie trotz versiegeltem Manifest im Katalog. Bestandsstores behalten ihre Schlüssel.
pub(crate) fn doc_key_for(col: &CollectionHandle, uri: &str) -> Result<DocKey, ContextraError> {
    match col.derive_uri_doc_key(uri)? {
        Some(key) => Ok(key),
        None => doc_key(uri),
    }
}

/// Die URI selbst (über [`MAX_KEY_BYTES`] ihr Hash) als Schlüssel.
pub(crate) fn doc_key(uri: &str) -> Result<DocKey, ContextraError> {
    if uri.len() <= MAX_KEY_BYTES {
        DocKey::try_new(uri.as_bytes().to_vec())
    } else {
        DocKey::try_new(blake3::hash(uri.as_bytes()).to_hex().as_bytes().to_vec())
    }
}

async fn stored_hash(
    col: &CollectionHandle,
    key: &DocKey,
    principal: &Principal,
) -> Result<Option<String>, ContextraError> {
    // Auch als verdächtig markierte Abschnitte zählen zum Dokument.
    let opts = ScopeOpts {
        exclude_tainted: false,
    };
    let document = col.get(key, principal, opts).await?;
    Ok(document
        .chunks
        .first()
        .and_then(|c| match c.metadata.get(HASH_KEY) {
            Some(MetadataScalar::Str(hash)) => Some(hash.clone()),
            _ => None,
        }))
}

async fn document(
    col: &CollectionHandle,
    provider: &ProviderStatus,
    doc_key: DocKey,
    uri: String,
    extracted: Extracted,
    hash: &str,
) -> Result<DocumentWrite, String> {
    let mut vectors = Vec::new();
    let mut fingerprint = Vec::new();
    if let Some((embedder, bound)) = provider.ready().filter(|_| col.dimension() > 0) {
        let texts: Vec<&str> = extracted.sections.iter().map(|s| s.text.as_str()).collect();
        for part in texts.chunks(EMBED_BATCH) {
            vectors.extend(
                embedder
                    .embed_batch(part)
                    .await
                    .map_err(|e| format!("Embedding fehlgeschlagen: {e}"))?,
            );
        }
        if vectors.len() != texts.len() {
            return Err(format!(
                "Embedding-Provider lieferte {} statt {} Vektoren",
                vectors.len(),
                texts.len()
            ));
        }
        fingerprint = bound.to_vec();
    }
    let mut vectors = vectors.into_iter();
    let mut pages = 1;
    let mut chunks = Vec::with_capacity(extracted.sections.len());
    for (index, section) in (0u32..).zip(extracted.sections) {
        let mut metadata =
            BTreeMap::from([(HASH_KEY.to_string(), MetadataScalar::Str(hash.into()))]);
        if let Some(page) = section.page {
            metadata.insert(PAGE_KEY.to_string(), MetadataScalar::Int(i64::from(page)));
            pages = pages.max(page);
        }
        chunks.push(IngestChunk {
            chunk_index: index,
            section_id: section.heading_path.join(" > "),
            text: section.text,
            vector: vectors.next(),
            metadata,
            flags: RecordFlags::new(false, 0),
        });
    }
    Ok(DocumentWrite {
        collection: col.name().clone(),
        doc_key,
        chunks,
        source: ManifestSource {
            uri,
            mime: extracted.mime.to_string(),
            pages,
        },
        acl_labels: BTreeSet::new(),
        expected_version: ExpectedVersion::Any,
        embedding_fingerprint: fingerprint,
        ingested_at_ms: 0,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use contextra_ports::{BoxFuture, EmbeddingError, EmbeddingProvider};
    use contextra_types::CollectionName;

    struct Fest;

    impl EmbeddingProvider for Fest {
        fn provider_name(&self) -> &str {
            "fest"
        }
        fn embed<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<Vec<f32>, EmbeddingError>> {
            Box::pin(async { Ok(vec![1.0, 0.0, 0.0, 0.0]) })
        }
        fn embedding_dim(&self) -> usize {
            4
        }
    }

    fn mit_provider(db: &mut crate::Contextra) {
        db.provider = ProviderStatus::Ready {
            embedder: Arc::new(Fest),
            fingerprint: b"fest".to_vec(),
            dim: 4,
        };
    }

    /// Eine Text-Collection bleibt Text, auch wenn später ein Provider dazukommt; eine
    /// neue Collection bekommt Vektoren.
    #[tokio::test]
    async fn provider_bindet_nur_passende_collections() {
        let data = tempfile::tempdir().unwrap();
        let docs = tempfile::tempdir().unwrap();
        std::fs::write(docs.path().join("a.txt"), "Alpha").unwrap();
        let text = CollectionName::try_new("text".to_string()).unwrap();
        let hybrid = CollectionName::try_new("hybrid".to_string()).unwrap();

        let mut db = crate::open(data.path()).await.unwrap();
        db.ingest_path(&text, docs.path()).await.unwrap();
        mit_provider(&mut db);
        std::fs::write(docs.path().join("b.txt"), "Beta").unwrap();
        assert_eq!(db.ingest_path(&text, docs.path()).await.unwrap().added, 1);
        assert_eq!(
            db.search_text(&text, "Beta", 5).await.unwrap().hits.len(),
            1
        );

        db.ingest_path(&hybrid, docs.path()).await.unwrap();
        // Ohne Textfund trägt nur das Vektorsignal.
        let hits = db.search_text(&hybrid, "Gamma", 5).await.unwrap().hits;
        assert_eq!(hits.len(), 2);
        db.close().await.unwrap();
    }

    /// B4: Bei nicht erreichbarem Provider darf `ingest_path` keine `dim 0`-Collection anlegen.
    #[tokio::test]
    async fn unreachable_provider_does_not_create_dim0_collection() {
        let data = tempfile::tempdir().unwrap();
        let docs = tempfile::tempdir().unwrap();
        std::fs::write(docs.path().join("a.txt"), "Alpha").unwrap();
        let col = CollectionName::try_new("b4".to_string()).unwrap();

        let mut db = crate::open(data.path()).await.unwrap();
        db.provider = ProviderStatus::Unreachable("timeout".into());
        let err = db.ingest_path(&col, docs.path()).await.unwrap_err();
        assert!(err.class().retryable(), "{err:?}");
        assert!(db.collections().await.unwrap().is_empty());
        db.close().await.unwrap();
    }

    struct ShortBatch;
    impl EmbeddingProvider for ShortBatch {
        fn provider_name(&self) -> &str {
            "short"
        }
        fn embed<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<Vec<f32>, EmbeddingError>> {
            Box::pin(async { Ok(vec![1.0, 0.0, 0.0, 0.0]) })
        }
        fn embed_batch<'a>(
            &'a self,
            _: &'a [&'a str],
        ) -> BoxFuture<'a, Result<Vec<Vec<f32>>, EmbeddingError>> {
            Box::pin(async { Ok(Vec::new()) })
        }
        fn embedding_dim(&self) -> usize {
            4
        }
    }

    /// H2: Liefert `embed_batch` weniger Vektoren als Texte, wird die Datei übersprungen statt
    /// still `vector: None` zu schreiben.
    #[tokio::test]
    async fn mismatched_embed_batch_is_skipped() {
        let data = tempfile::tempdir().unwrap();
        let docs = tempfile::tempdir().unwrap();
        std::fs::write(docs.path().join("a.txt"), "Alpha Inhalt").unwrap();
        let col = CollectionName::try_new("h2".to_string()).unwrap();

        let mut db = crate::open(data.path()).await.unwrap();
        db.provider = ProviderStatus::Ready {
            embedder: Arc::new(ShortBatch),
            fingerprint: b"short".to_vec(),
            dim: 4,
        };
        let report = db.ingest_path(&col, docs.path()).await.unwrap();
        assert_eq!(report.added, 0, "{report:?}");
        assert_eq!(report.skipped.len(), 1, "{report:?}");
        db.close().await.unwrap();
    }

    struct FailOnWord(&'static str);
    impl EmbeddingProvider for FailOnWord {
        fn provider_name(&self) -> &str {
            "fail_on_word"
        }
        fn embed<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<Vec<f32>, EmbeddingError>> {
            Box::pin(async { Ok(vec![1.0, 0.0, 0.0, 0.0]) })
        }
        fn embed_batch<'a>(
            &'a self,
            texts: &'a [&'a str],
        ) -> BoxFuture<'a, Result<Vec<Vec<f32>>, EmbeddingError>> {
            let needle = self.0;
            let fail = texts.iter().any(|t| t.contains(needle));
            let n = texts.len();
            Box::pin(async move {
                if fail {
                    Err(EmbeddingError::ComputationFailed("kaputt".into()))
                } else {
                    Ok(vec![vec![1.0, 0.0, 0.0, 0.0]; n])
                }
            })
        }
        fn embedding_dim(&self) -> usize {
            4
        }
    }

    /// H3: Ein Embedding-Fehler bei einer Datei bricht weder andere Dateien noch das
    /// Zurückziehen fehlender Quellen ab.
    #[tokio::test]
    async fn embedding_error_does_not_abort_retire() {
        let data = tempfile::tempdir().unwrap();
        let docs = tempfile::tempdir().unwrap();
        std::fs::write(docs.path().join("ok.txt"), "Guter Text").unwrap();
        std::fs::write(docs.path().join("weg.txt"), "Wird entfernt").unwrap();
        let col = CollectionName::try_new("h3".to_string()).unwrap();

        let mut db = crate::open(data.path()).await.unwrap();
        db.provider = ProviderStatus::Ready {
            embedder: Arc::new(FailOnWord("BOOM")),
            fingerprint: b"fow".to_vec(),
            dim: 4,
        };
        assert_eq!(db.ingest_path(&col, docs.path()).await.unwrap().added, 2);

        std::fs::remove_file(docs.path().join("weg.txt")).unwrap();
        std::fs::write(docs.path().join("bad.txt"), "Enthaelt BOOM Fehler").unwrap();
        let report = db.ingest_path(&col, docs.path()).await.unwrap();
        assert_eq!(report.removed, 1, "{report:?}");
        assert_eq!(report.skipped.len(), 1, "{report:?}");
        db.close().await.unwrap();
    }

    /// `B-752`: Ein Dokument knapp unter der Eingabegrenze wird ganz aufgenommen.
    #[tokio::test]
    async fn neun_mib_text_wird_aufgenommen() {
        let data = tempfile::tempdir().unwrap();
        let docs = tempfile::tempdir().unwrap();
        let satz = "Dieser Satz füllt das Dokument mit gewöhnlichem Fließtext. ";
        let mut text = satz.repeat(9 * 1024 * 1024 / satz.len());
        text.push_str("Schlussmarke xylophonkanarie.");
        std::fs::write(docs.path().join("gross.txt"), text).unwrap();
        let col = CollectionName::try_new("gross".to_string()).unwrap();

        let db = crate::open(data.path()).await.unwrap();
        let report = db.ingest_path(&col, docs.path()).await.unwrap();
        assert_eq!((report.added, report.skipped.len()), (1, 0), "{report:?}");
        let hits = db.search_text(&col, "xylophonkanarie", 5).await.unwrap();
        assert_eq!(hits.hits.len(), 1);
        db.close().await.unwrap();
    }

    /// `B-751`: Eine Quelle mit dem Hash einer älteren Zerlegung wird neu eingelesen.
    #[tokio::test]
    async fn alte_zerlegung_wird_neu_eingelesen() {
        let data = tempfile::tempdir().unwrap();
        let docs = tempfile::tempdir().unwrap();
        let inhalt = "Alpha Inhalt";
        std::fs::write(docs.path().join("a.txt"), inhalt).unwrap();
        let col = CollectionName::try_new("alt".to_string()).unwrap();

        let db = crate::open(data.path()).await.unwrap();
        db.ingest_path(&col, docs.path()).await.unwrap();
        let handle = db.collection(&col).await.unwrap();
        let principal = Principal::for_tenant(db.tenant());
        let (key, source) = handle.sources(&principal).unwrap().pop().unwrap();
        let alt = format!("2:{}", blake3::hash(inhalt.as_bytes()).to_hex());
        let extracted = Extracted {
            sections: chunk_text(inhalt),
            mime: "text/plain",
            warnings: Vec::new(),
        };
        let write = document(&handle, &db.provider, key, source.uri, extracted, &alt)
            .await
            .unwrap();
        handle.upsert(write).await.unwrap();

        let report = db.ingest_path(&col, docs.path()).await.unwrap();
        assert_eq!((report.updated, report.unchanged), (1, 0), "{report:?}");
        db.close().await.unwrap();
    }

    /// Stellt den Bestand der Zerlegung 3 nach: gleicher Dateiinhalt, aber Abschnitte mit Text,
    /// den die heutige Zerlegung auslässt.
    async fn schreibe_alten_stand(db: &crate::Contextra, col: &CollectionName, text: &str) {
        let handle = db.collection(col).await.unwrap();
        let principal = Principal::for_tenant(db.tenant());
        let (key, source) = handle.sources(&principal).unwrap().pop().unwrap();
        let bytes = std::fs::read(&source.uri).unwrap();
        let alt = format!("3:{}", blake3::hash(&bytes).to_hex());
        let extracted = Extracted {
            sections: chunk_text(text),
            mime: "text/plain",
            warnings: Vec::new(),
        };
        let write = document(&handle, &db.provider, key, source.uri, extracted, &alt)
            .await
            .unwrap();
        handle.upsert(write).await.unwrap();
    }

    /// `B-614`: Die neue Zerlegung ersetzt alte Abschnitte, und `purge` entfernt ihre Bytes.
    #[tokio::test]
    async fn alte_abschnitte_werden_ersetzt_und_physisch_geloescht() {
        const GEHEIM: &str = "zqxgeloeschterrest7f3a";
        for passphrase in [None, Some("b614-passphrase")] {
            let data = tempfile::tempdir().unwrap();
            let docs = tempfile::tempdir().unwrap();
            std::fs::write(docs.path().join("a.txt"), "Sichtbarer Inhalt").unwrap();
            let col = CollectionName::try_new("v3".to_string()).unwrap();

            let mut builder = crate::builder(data.path());
            if let Some(passphrase) = passphrase {
                builder = builder.with_encryption_passphrase(passphrase);
            }
            let db = builder.build().await.unwrap();
            db.ingest_path(&col, docs.path()).await.unwrap();
            let alt = format!("Sichtbarer Inhalt\n\n{GEHEIM}");
            schreibe_alten_stand(&db, &col, &alt).await;
            assert_eq!(db.search_text(&col, GEHEIM, 5).await.unwrap().hits.len(), 1);
            // Positivkontrolle: Im Klartextspeicher findet die Bytesuche den alten Text.
            if passphrase.is_none() {
                assert!(crate::scan_bytes(data.path(), GEHEIM).unwrap().hits > 0);
            }

            let report = db.ingest_path(&col, docs.path()).await.unwrap();
            assert_eq!((report.updated, report.unchanged), (1, 0), "{report:?}");
            let hits = db.search_text(&col, GEHEIM, 5).await.unwrap().hits;
            assert!(hits.is_empty(), "{hits:?}");

            let purged = db.purge().await.unwrap();
            assert_eq!(purged.stage, Some(crate::EraseStage::Purged), "{purged:?}");
            assert_eq!(db.doctor().await.unwrap().retired_records, 0);
            assert_eq!(crate::scan_bytes(data.path(), GEHEIM).unwrap().hits, 0);
            let again = db.ingest_path(&col, docs.path()).await.unwrap();
            assert_eq!(again.unchanged, 1, "{again:?}");
            db.close().await.unwrap();
        }
    }

    /// `B-614`: Lässt sich eine unveränderte Datei nicht neu zerlegen, bleibt der alte Stand,
    /// aber der Bericht verschweigt ihn nicht.
    #[tokio::test]
    async fn gescheiterte_neuzerlegung_nennt_den_alten_stand() {
        let data = tempfile::tempdir().unwrap();
        let docs = tempfile::tempdir().unwrap();
        std::fs::write(docs.path().join("a.txt"), "Alpha").unwrap();
        let col = CollectionName::try_new("bleibt".to_string()).unwrap();

        let mut db = crate::open(data.path()).await.unwrap();
        mit_provider(&mut db);
        db.ingest_path(&col, docs.path()).await.unwrap();
        schreibe_alten_stand(&db, &col, "altbestandkanarie").await;
        db.provider = ProviderStatus::Ready {
            embedder: Arc::new(ShortBatch),
            fingerprint: b"fest".to_vec(),
            dim: 4,
        };

        let report = db.ingest_path(&col, docs.path()).await.unwrap();
        assert_eq!((report.removed, report.skipped.len()), (0, 1), "{report:?}");
        assert!(
            report.skipped[0].reason.contains("früheren Zerlegung"),
            "{report:?}"
        );
        db.close().await.unwrap();
    }

    /// `B-757`: Eine geänderte, jetzt zu große Datei bleibt nicht mit altem Inhalt suchbar.
    #[tokio::test]
    async fn zu_grosse_datei_blendet_alten_stand_aus() {
        let data = tempfile::tempdir().unwrap();
        let docs = tempfile::tempdir().unwrap();
        let datei = docs.path().join("a.txt");
        std::fs::write(&datei, "altkanarie").unwrap();
        let col = CollectionName::try_new("gross".to_string()).unwrap();

        let db = crate::open(data.path()).await.unwrap();
        db.ingest_path(&col, docs.path()).await.unwrap();
        std::fs::write(
            &datei,
            vec![b'x'; usize::try_from(MAX_INGEST_DOC_BYTES).unwrap() + 1],
        )
        .unwrap();
        let report = db.ingest_path(&col, docs.path()).await.unwrap();
        assert_eq!((report.removed, report.skipped.len()), (1, 1), "{report:?}");
        let hits = db.search_text(&col, "altkanarie", 5).await.unwrap().hits;
        assert!(hits.is_empty(), "{hits:?}");
        db.close().await.unwrap();
    }

    /// `B-757`: Ein Lesefehler kann vorübergehen; der Bestand bleibt.
    #[cfg(unix)]
    #[tokio::test]
    async fn lesefehler_laesst_alten_stand_stehen() {
        use std::os::unix::fs::PermissionsExt;
        let data = tempfile::tempdir().unwrap();
        let docs = tempfile::tempdir().unwrap();
        let datei = docs.path().join("a.txt");
        std::fs::write(&datei, "altkanarie").unwrap();
        let col = CollectionName::try_new("sperre".to_string()).unwrap();

        let db = crate::open(data.path()).await.unwrap();
        db.ingest_path(&col, docs.path()).await.unwrap();
        std::fs::set_permissions(&datei, std::fs::Permissions::from_mode(0o000)).unwrap();
        let report = db.ingest_path(&col, docs.path()).await.unwrap();
        assert_eq!((report.removed, report.skipped.len()), (0, 1), "{report:?}");
        let hits = db.search_text(&col, "altkanarie", 5).await.unwrap().hits;
        assert_eq!(hits.len(), 1);
        db.close().await.unwrap();
    }

    /// H4: Zwei parallele `ingest_path` auf eine neue Collection kollidieren nicht.
    #[tokio::test]
    async fn parallel_ingest_creates_collection_once() {
        let data = tempfile::tempdir().unwrap();
        let d1 = tempfile::tempdir().unwrap();
        let d2 = tempfile::tempdir().unwrap();
        std::fs::write(d1.path().join("a.txt"), "Alpha eins").unwrap();
        std::fs::write(d2.path().join("b.txt"), "Beta zwei").unwrap();
        let col = CollectionName::try_new("h4".to_string()).unwrap();

        let db = crate::open(data.path()).await.unwrap();
        let (r1, r2) = tokio::join!(
            db.ingest_path(&col, d1.path()),
            db.ingest_path(&col, d2.path())
        );
        assert_eq!(r1.unwrap().added, 1);
        assert_eq!(r2.unwrap().added, 1);
        db.close().await.unwrap();
    }
}
