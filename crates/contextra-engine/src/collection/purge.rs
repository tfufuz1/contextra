//! # Modul: collection::purge
//!
//! **Zweck:** Physische Löschung retirter Datensätze (`D-158`, PS §6.4) sowie opake
//! Inhaltsmarken [`ErasureMarks`] für die Plattenscan-Prüfung (`SPEC-HO A1a`, `A1b`).
//!
//! `Retire` lässt den Datensatz im Store stehen; er trägt seinen Dokumentschlüssel. Deshalb
//! findet der Präfix-Scan auch weich gelöschte und überschriebene Fassungen, ohne dass ein
//! eigener Quellendatensatz nötig wäre.
//!
//! Invarianten: Datensätze und Marken werden erst nach dem dauerhaften Retire unter den
//! Dokumentsperren gelesen. [`CollectionHandle::purge_documents`] ist der gemeinsame letzte
//! Schritt aller physischen Löschwege. Marken halten Inhaltsausschnitte nur im Speicher und
//! werden nie gespeichert. Überblick über die Kette: [`crate::erasure`].

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use bytes::Bytes;
use contextra_ports::erasure::{ErasureError, KeyRevocationTarget};
use contextra_ports::{CommitRequest, StagedOp, StorageEngine};
use contextra_store::record::{
    decode_manifest_key, decode_vector_key, manifest_key, record_key, record_prefix, vector_key,
    ChunkRecord, DocumentManifest, MetadataScalar,
};
use contextra_types::{
    AwaitLevel, ChunkSlot, ContextraError, DocKey, EraseTarget as PortEraseTarget,
    ErasureException, ErasureReason, GenerationId, Result, TxId,
};

use super::{hex_key, CollectionHandle};
use crate::commit::prepare::prepare_delete;
use crate::erasure::driver::{
    decode_slots, encode_exceptions, encode_intent, encode_slots, intent_key, kept_key, slots_key,
    split_key, union_exceptions, DocId, OldGenerations,
};
use crate::erasure::{
    kernel, BatchEraseItem, DerivedPolicy, DiskFinding, EraseOptions, EraseOutcome, ErasePreview,
    EraseStage,
};

/// Zurückgezogene Datensätze, die noch physisch vorhanden sind (`INV-DELETE-5`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct RetiredBacklog {
    /// Weich gelöschte und überschriebene Fassungen.
    pub records: u64,
    /// Ältester Beginn einer Löschfrist in Unix-Millisekunden, soweit bekannt.
    pub oldest_unix_ms: Option<u64>,
    /// Davon ohne bekanntes Alter, etwa nach einer Verdichtung. Sie gelten als fällig.
    pub unknown_age: u64,
}

impl RetiredBacklog {
    /// Fasst zwei Stände zusammen.
    pub fn absorb(&mut self, other: Self) {
        self.records = self.records.saturating_add(other.records);
        self.unknown_age = self.unknown_age.saturating_add(other.unknown_age);
        self.oldest_unix_ms = [self.oldest_unix_ms, other.oldest_unix_ms]
            .into_iter()
            .flatten()
            .min();
    }
}

/// Längste und kürzeste Inhaltsmarke in Bytes für den blockweisen Plattenscan.
const MARK_MAX: usize = 64;
const MARK_MIN: usize = 8;
/// Vektorfenster mit weniger verschiedenen Bytes (Nullvektoren, Einheitsvektoren) stehen
/// zufällig überall und belegen nichts.
const VECTOR_MARK_DISTINCT: usize = 8;
/// Vektoren je Lesestapel beim Sammeln der Marken.
const VECTOR_BATCH: usize = 512;
const SCAN_BLOCK_BYTES: usize = 1 << 20;
/// Größter Stapel eines Löschauftrags (`erase_batch`).
pub const MAX_ERASE_BATCH_DOCS: usize = 1024;
/// Operationen je atomarem Retire-Commit; ein einzelnes Dokument darf größer sein.
const RETIRE_OPS_PER_COMMIT: usize = 4096;
/// Datensätze je Seite beim Lesen einer Generation (`B-703`).
const SCAN_PAGE: usize = 256;

/// Opake Inhaltsmarken für den Plattenscan nach einer physischen Löschung (`SPEC-HO A1a`).
///
/// Gewährt keinen Zugriff auf Klartext-Inhalte der gelöschten Chunks.
///
/// ```compile_fail
/// use contextra_engine::ErasureMarks;
/// fn leak(m: ErasureMarks) -> Vec<String> {
///     m.texts
/// }
/// ```
#[must_use]
#[derive(Clone, Default)]
pub struct ErasureMarks {
    long_needles: BTreeSet<Vec<u8>>,
    short_needles: BTreeSet<Vec<u8>>,
    empty_count: usize,
    /// Marken, die schon vor dem Purge nicht als Klartext auf der Platte standen und deshalb
    /// nichts belegen ([`Self::confirm_on_disk`]).
    unconfirmed: usize,
    /// Nadeln, die nur ein Name sind: Ihr Fehlen belegt nichts über Texte (`B-745`).
    name_only: BTreeSet<Vec<u8>>,
    /// Nadeln aus Vektorbytes: Inhalt, aber kein geprüfter Text.
    vectors: BTreeSet<Vec<u8>>,
    /// Je in diesem Aufruf gelöschtem Dokument seine eigenen Textmarken; `None`: Es hat gar
    /// keine Marke beigetragen (`B-767`).
    documents: BTreeMap<DocId, Option<BTreeSet<Vec<u8>>>>,
}

/// Was die Marken über ein Dokument aussagen können.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ScanCoverage {
    /// Nicht in diesem Aufruf gelöscht.
    NotErased,
    /// Gelöscht, aber keine eigene Marke.
    Unmarked,
    /// Gelöscht mit Marken, aber keine eigene Textmarke ist noch in der Suche.
    Unsearched,
    /// Mindestens eine eigene Textmarke wird gesucht.
    Searched,
}

impl fmt::Debug for ErasureMarks {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ErasureMarks")
            .field(
                "marks",
                &(self.long_needles.len() + self.short_needles.len()),
            )
            .field("empty_count", &self.empty_count)
            .finish()
    }
}

impl ErasureMarks {
    pub(super) fn push_text(&mut self, text: &str) {
        if text.is_empty() {
            self.empty_count = self.empty_count.saturating_add(1);
            return;
        }
        let folded = folded(text.as_bytes());
        if folded.len() < MARK_MIN {
            self.name_only.remove(&folded);
            self.short_needles.insert(folded);
            return;
        }
        for window in windows(&folded) {
            self.name_only.remove(window);
            self.long_needles.insert(window.to_vec());
        }
    }

    /// Ordnet alle bisher gesammelten Marken dem Dokument `id` zu, das dieser Aufruf löscht.
    /// Vor dem Zusammenführen mit den Marken anderer Dokumente aufzurufen.
    pub(super) fn claim(&mut self, id: DocId) {
        let texts = (!self.is_empty()).then(|| {
            self.long_needles
                .iter()
                .chain(&self.short_needles)
                .filter(|n| !self.name_only.contains(*n) && !self.vectors.contains(*n))
                .cloned()
                .collect()
        });
        self.documents.insert(id, texts);
    }

    /// Stand nach Positivkontrolle und Ausschluss geteilter Texte.
    pub(super) fn coverage(&self, id: &DocId) -> ScanCoverage {
        match self.documents.get(id) {
            None => ScanCoverage::NotErased,
            Some(None) => ScanCoverage::Unmarked,
            Some(Some(texts))
                if texts
                    .iter()
                    .any(|n| self.long_needles.contains(n) || self.short_needles.contains(n)) =>
            {
                ScanCoverage::Searched
            }
            Some(Some(_)) => ScanCoverage::Unsearched,
        }
    }

    /// Marken für die Komponenten eines Vektors, so kodiert wie im WAL und im Store.
    fn push_vector(&mut self, values: &[f32]) {
        let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
        let bytes = folded(&bytes);
        for window in windows(&bytes) {
            if window.iter().collect::<BTreeSet<_>>().len() >= VECTOR_MARK_DISTINCT {
                self.vectors.insert(window.to_vec());
                self.long_needles.insert(window.to_vec());
            }
        }
    }

    /// Marke für einen Namen (Dokumentschlüssel, URI, Abschnittskennung; `D-222` Nr. 1). Kurze
    /// Namen stehen zufällig überall und belegen nichts.
    pub(super) fn push_name(&mut self, name: &[u8]) {
        if name.len() < MARK_MIN {
            return;
        }
        let name = folded(name);
        let start = name.len().saturating_sub(MARK_MAX);
        if let Some(tail) = name.get(start..) {
            if self.long_needles.insert(tail.to_vec()) {
                self.name_only.insert(tail.to_vec());
            }
        }
    }

    /// Anzahl der prüfbaren Inhaltsmarken.
    #[must_use]
    pub fn len(&self) -> usize {
        self.long_needles
            .len()
            .saturating_add(self.short_needles.len())
    }

    /// Marken aus Texten und Metadatenwerten. Ist das `0`, darf ein Scan nicht als sauber
    /// gelten: Er hat keinen Text geprüft (`B-745`), oder eine Inhaltsmarke war schon vor dem
    /// Purge nicht auffindbar und ihr Fehlen belegt nichts (`B-760`).
    #[must_use]
    pub fn text_len(&self) -> usize {
        if self.unconfirmed > 0 {
            return 0;
        }
        let others = self
            .long_needles
            .iter()
            .filter(|n| self.name_only.contains(*n) || self.vectors.contains(*n))
            .count();
        self.len().saturating_sub(others)
    }

    /// Text- und Vektormarken, ohne Namen.
    fn content_len(&self) -> usize {
        let names = self
            .name_only
            .iter()
            .filter(|n| self.long_needles.contains(*n))
            .count();
        self.len().saturating_sub(names)
    }

    /// `true`, wenn keine prüfbaren Inhaltsmarken vorliegen.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.long_needles.is_empty() && self.short_needles.is_empty()
    }

    /// Anzahl der leeren Chunk-Texte ohne prüfbare Marke.
    #[must_use]
    pub fn uncheckable_count(&self) -> usize {
        self.empty_count
    }

    /// Fügt weitere Marken hinzu (z. B. über mehrere Collections beim `purge`).
    pub fn extend(&mut self, mut other: Self) {
        // Was auf einer Seite Text ist, bleibt Text.
        other
            .name_only
            .retain(|n| self.name_only.contains(n) || !self.long_needles.contains(n));
        self.name_only
            .retain(|n| other.name_only.contains(n) || !other.long_needles.contains(n));
        self.name_only.append(&mut other.name_only);
        self.vectors.append(&mut other.vectors);
        for (id, texts) in other.documents {
            let known = self.documents.entry(id).or_default();
            if let Some(texts) = texts {
                known.get_or_insert_with(BTreeSet::new).extend(texts);
            }
        }
        self.long_needles.extend(other.long_needles);
        self.short_needles.extend(other.short_needles);
        self.empty_count = self.empty_count.saturating_add(other.empty_count);
        self.unconfirmed = self.unconfirmed.saturating_add(other.unconfirmed);
    }

    /// Durchsucht alle Dateien unter `root` nach den Marken und liefert
    /// `(files_scanned, bytes_scanned, occurrences)`.
    ///
    /// # Errors
    /// I/O-Fehler beim Lesen des Datenverzeichnisses. Eine Datei, die während des Laufs
    /// verschwindet (Flush, Verdichtung), enthält nichts mehr und wird übergangen.
    pub fn scan_dir(&self, root: &Path) -> Result<(usize, u64, usize)> {
        let scan = self.scan(root, usize::MAX)?;
        Ok((scan.files, scan.bytes, scan.occurrences))
    }

    /// Positivkontrolle vor dem Purge: Behält nur Marken, die jetzt als Klartext auf der Platte
    /// stehen. Eine Marke, die nie auffindbar war (Verschlüsselung, Kompression), kann das
    /// spätere Fehlen nicht belegen.
    ///
    /// # Errors
    /// I/O-Fehler beim Lesen des Datenverzeichnisses.
    pub fn confirm_on_disk(&mut self, root: &Path) -> Result<()> {
        let before = self.len();
        let content = self.content_len();
        // Ein Vorkommen je Marke genügt; danach ist der Rest des Bestands uninteressant.
        let scan = self.scan(root, before)?;
        let found: BTreeSet<Vec<u8>> = scan.found.into_iter().cloned().collect();
        self.long_needles.retain(|m| found.contains(m));
        self.short_needles.retain(|m| found.contains(m));
        self.unconfirmed = self
            .unconfirmed
            .saturating_add(content.saturating_sub(self.content_len()));
        Ok(())
    }

    /// Marken, die an der Positivkontrolle ([`Self::confirm_on_disk`]) gescheitert sind.
    #[must_use]
    pub fn unconfirmed_count(&self) -> usize {
        self.unconfirmed
    }

    /// Entfernt Marken, die in noch gespeicherten Texten vorkommen. Liefert deren Zahl.
    fn remove(&mut self, shared: &BTreeSet<Vec<u8>>) -> usize {
        let before = self.len();
        self.long_needles.retain(|mark| !shared.contains(mark));
        self.short_needles.retain(|mark| !shared.contains(mark));
        before.saturating_sub(self.len())
    }

    /// Endet, sobald `enough` verschiedene Marken gefunden sind.
    fn scan(&self, root: &Path, enough: usize) -> Result<DiskScan<'_>> {
        let mut scan = DiskScan::default();
        if self.is_empty() {
            return Ok(scan);
        }
        let needles = Needles::new(&self.long_needles, &self.short_needles);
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
                    continue;
                }
                match open_for_scan(&entry.path()) {
                    Err(e) if e.kind() == ErrorKind::NotFound => continue,
                    Ok(None) => scan.files = scan.files.saturating_add(1),
                    Ok(Some(file)) => scan.file(file, &needles, enough)?,
                    Err(e) => return Err(e.into()),
                }
                if scan.found.len() >= enough {
                    return Ok(scan);
                }
            }
        }
        Ok(scan)
    }
}

/// Öffnet eine Datei des Datenverzeichnisses für einen Bytescan. `Ok(None)`: eine laut
/// Metadaten leere reguläre Datei; sie hat keine Bytes und wird nicht geöffnet (`B-769`).
///
/// Die Regel hängt nicht am Namen. Die Sperrdateien `.dirlock` und `LOCK` sind leer; Windows
/// sperrt sie verbindlich, solange die Datenbank offen ist, Lesen ergäbe `os error 33`.
/// Hat eine Datei Inhalt, wird sie gelesen, und scheitert das, scheitert der Scan.
///
/// # Errors
/// I/O-Fehler der Metadatenabfrage oder des Öffnens.
pub fn open_for_scan(path: &Path) -> std::io::Result<Option<std::fs::File>> {
    let meta = std::fs::metadata(path)?;
    if meta.is_file() && meta.len() == 0 {
        return Ok(None);
    }
    std::fs::File::open(path).map(Some)
}

/// Suchindex eines Plattenscans.
///
/// Je Position entscheidet ein Mengenzugriff je vorkommender Markenlänge. Ein Vergleich Marke
/// für Marke wüchse mit Bytes × Marken und hielte die Löschprüfung bei einigen tausend
/// ähnlichen Texten praktisch an.
struct Needles<'a> {
    /// Mögliche erste Bytes: überspringt den Großteil der Daten ohne Baumsuche.
    first: [bool; 256],
    /// Längen der langen Marken nach ihren ersten [`MARK_MIN`] Bytes.
    long_lengths: BTreeMap<&'a [u8], BTreeSet<usize>>,
    long: &'a BTreeSet<Vec<u8>>,
    short_lengths: BTreeSet<usize>,
    short: &'a BTreeSet<Vec<u8>>,
}

impl<'a> Needles<'a> {
    fn new(long: &'a BTreeSet<Vec<u8>>, short: &'a BTreeSet<Vec<u8>>) -> Self {
        let mut long_lengths: BTreeMap<&[u8], BTreeSet<usize>> = BTreeMap::new();
        for mark in long {
            if let Some(head) = mark.get(..MARK_MIN) {
                long_lengths.entry(head).or_default().insert(mark.len());
            }
        }
        let mut first = [false; 256];
        for byte in long.iter().chain(short).filter_map(|mark| mark.first()) {
            if let Some(slot) = first.get_mut(usize::from(*byte)) {
                *slot = true;
            }
        }
        Self {
            first,
            long_lengths,
            long,
            short_lengths: short.iter().map(Vec::len).collect(),
            short,
        }
    }

    fn can_start(&self, byte: u8) -> bool {
        self.first.get(usize::from(byte)).copied().unwrap_or(true)
    }

    /// Sammelt die Marken, die irgendwo in `text` stehen.
    fn collect(&self, text: &[u8], hits: &mut BTreeSet<&'a Vec<u8>>) {
        let text = folded(text);
        for (start, byte) in text.iter().enumerate() {
            if self.can_start(*byte) {
                if let Some(rest) = text.get(start..) {
                    hits.extend(self.matches(rest));
                }
            }
        }
    }

    /// Alle Marken, mit denen `rest` beginnt.
    fn matches<'n>(&'n self, rest: &'n [u8]) -> impl Iterator<Item = &'a Vec<u8>> + 'n {
        let long = rest
            .get(..MARK_MIN)
            .and_then(|head| self.long_lengths.get(head))
            .into_iter()
            .flatten()
            .filter_map(|&len| rest.get(..len).and_then(|key| self.long.get(key)));
        let short = self
            .short_lengths
            .iter()
            .filter_map(|&len| rest.get(..len).and_then(|key| self.short.get(key)));
        long.chain(short)
    }
}

/// Zwischenstand eines Plattenscans.
#[derive(Default)]
struct DiskScan<'a> {
    files: usize,
    bytes: u64,
    occurrences: usize,
    found: BTreeSet<&'a Vec<u8>>,
}

impl<'a> DiskScan<'a> {
    fn file(
        &mut self,
        mut file: std::fs::File,
        needles: &Needles<'a>,
        enough: usize,
    ) -> Result<()> {
        let mut buffer = Vec::with_capacity(SCAN_BLOCK_BYTES + MARK_MAX);
        self.files = self.files.saturating_add(1);
        loop {
            let read = (&mut file)
                .take(SCAN_BLOCK_BYTES as u64)
                .read_to_end(&mut buffer)?;
            self.bytes = self.bytes.saturating_add(read as u64);
            // Idempotent, der übernommene Rest des vorigen Blocks bleibt unverändert.
            fold(&mut buffer);
            let last = read == 0;
            let end = if last {
                buffer.len()
            } else {
                buffer.len().saturating_sub(MARK_MAX - 1)
            };
            let starts = buffer.iter().take(end).enumerate();
            for (start, _) in starts.filter(|(_, byte)| needles.can_start(**byte)) {
                let Some(rest) = buffer.get(start..) else {
                    break;
                };
                for needle in needles.matches(rest) {
                    self.occurrences = self.occurrences.saturating_add(1);
                    self.found.insert(needle);
                }
            }
            if last || self.found.len() >= enough {
                return Ok(());
            }
            buffer.drain(..end);
        }
    }
}

/// Vergleichsform für Marken und Dateiinhalt: ASCII klein, dazu die großen Latin-1-Buchstaben
/// in UTF-8 (`Ä`, `Ö`, `Ü`), damit eine kleingeschriebene Kopie als Rest zählt (`B-760`).
fn fold(bytes: &mut [u8]) {
    let mut lead = false;
    for byte in bytes {
        if lead && (0x80..=0x9E).contains(byte) && *byte != 0x97 {
            *byte = byte.saturating_add(0x20);
        }
        lead = *byte == 0xC3;
        byte.make_ascii_lowercase();
    }
}

fn folded(bytes: &[u8]) -> Vec<u8> {
    let mut out = bytes.to_vec();
    fold(&mut out);
    out
}

/// Fenster aus Anfang, Mitte und Ende: Auch ein Teilrest wird erkannt (`B-760`).
fn windows(bytes: &[u8]) -> impl Iterator<Item = &[u8]> {
    let last = bytes.len().saturating_sub(MARK_MAX);
    [0, last / 2, last]
        .into_iter()
        .filter_map(move |start| bytes.get(start..bytes.len().min(start + MARK_MAX)))
}

/// Freitexte in den Metadaten eines Datensatzes.
fn metadata_texts(record: &ChunkRecord) -> impl Iterator<Item = &str> {
    record.metadata.values().filter_map(|v| match v {
        MetadataScalar::Str(text) => Some(text.as_str()),
        _ => None,
    })
}

/// Schlüssel und opake Marken der Datensätze eines Dokuments (`B-703`). Keine Texte.
#[derive(Default)]
pub(super) struct DocRecords {
    pub(super) keys: BTreeSet<Bytes>,
    pub(super) marks: ErasureMarks,
    /// Dokumentschlüssel und Abschnittskennungen. Sie werden erst Marken, wenn das Dokument
    /// ganz verschwindet: Eine lebende Fassung trägt sie zu Recht.
    names: BTreeSet<Vec<u8>>,
    /// Vektorschlüssel mit zugehörigem `DocKey`, deren Marken noch zu lesen sind
    /// ([`CollectionHandle::mark_vectors`]).
    vector_keys: BTreeMap<Bytes, DocKey>,
}

impl DocRecords {
    pub(super) fn mark_names(&mut self) {
        for name in std::mem::take(&mut self.names) {
            self.marks.push_name(&name);
        }
    }

    /// Nimmt einen Datensatz auf; ein schon bekannter Schlüssel zählt nicht doppelt.
    fn add(&mut self, key: Bytes, vector_key: Bytes, record: &ChunkRecord) {
        if self.keys.insert(key) {
            self.vector_keys.insert(vector_key, record.doc_key.clone());
            self.marks.push_text(&record.text);
            self.names.insert(record.doc_key.as_bytes().to_vec());
            self.names.insert(record.section_id.as_bytes().to_vec());
            // Metadaten sind Inhalt; sehr kurze Werte („de“, „1“) stehen überall und belegen
            // nichts.
            for text in metadata_texts(record).filter(|t| t.len() >= MARK_MIN) {
                self.marks.push_text(text);
            }
        }
    }

    /// Nimmt die Schlüssel eines gesperrten Datensatzes auf, den kein DEK mehr öffnet.
    fn add_unopened(&mut self, key: Bytes, vector_key: Bytes, doc_key: DocKey) {
        if self.keys.insert(key) {
            self.vector_keys.insert(vector_key, doc_key);
        }
    }

    pub(super) fn absorb(&mut self, other: Self) {
        self.keys.extend(other.keys);
        self.marks.extend(other.marks);
        self.vector_keys.extend(other.vector_keys);
    }
}

impl CollectionHandle {
    /// Opake Inhaltsmarken der zu löschenden Datensätze (`SPEC-HO A1a`): mit `doc_key`
    /// alle Fassungen dieses Dokuments, sonst alle retirten Datensätze.
    pub async fn erasure_marks(&self, doc_key: Option<&DocKey>) -> Result<ErasureMarks> {
        self.ensure_open()?;
        let mut marks = ErasureMarks::default();
        match doc_key {
            Some(key) => {
                let want = BTreeSet::from([key.clone()]);
                let mut records = self.current_records(key).await?;
                for (_, older) in self.older_generations(Some(&want)).await? {
                    records.absorb(older);
                }
                self.mark_vectors(&mut records).await?;
                if self.read_existing_manifest_under_pin(key).await?.is_none() {
                    records.mark_names();
                    if let Some(uri) = self.retired_uri(key) {
                        records.marks.push_name(uri.as_bytes());
                    }
                }
                marks.extend(records.marks);
            }
            None => {
                for (_, mut recs) in self.retired_current_records().await? {
                    self.mark_vectors(&mut recs).await?;
                    marks.extend(recs.marks);
                }
                for (_, mut recs) in self.older_generations(None).await? {
                    self.mark_vectors(&mut recs).await?;
                    marks.extend(recs.marks);
                }
            }
        }
        Ok(marks)
    }

    /// Löscht ein Dokument bis `level` und sammelt die [`ErasureMarks`] atomar nach dem
    /// dauerhaften Retire (vor dem physischen Purge), sodass kein paralleles `upsert`
    /// zwischen Markensammlung und Sperre/Retire verloren geht (`SPEC-HO A1b`).
    pub async fn erase_with_marks(
        &self,
        doc_key: DocKey,
        level: AwaitLevel,
    ) -> Result<(EraseOutcome, ErasureMarks)> {
        self.ensure_open()?;
        self.erase_document_impl(doc_key, level, true).await
    }

    pub(super) async fn erase_document_impl(
        &self,
        doc_key: DocKey,
        level: AwaitLevel,
        control: bool,
    ) -> Result<(EraseOutcome, ErasureMarks)> {
        let (items, marks) = self
            .erase_batch_impl(vec![doc_key], level, &EraseOptions::default(), control)
            .await?;
        let item = items
            .into_iter()
            .next()
            .ok_or_else(|| ContextraError::Internal("Löschstapel ohne Ergebnis".into()))?;
        Ok((item.outcome?, marks))
    }

    /// Löscht bis zu [`MAX_ERASE_BATCH_DOCS`] Dokumente in einem Auftrag (F-04, SPEC §5.5).
    ///
    /// Alle Dokumente werden unter ihren Sperren (feste Reihenfolge, `B-712`) retired, je
    /// Commit höchstens [`RETIRE_OPS_PER_COMMIT`] Operationen (ein Dokument wird nie geteilt),
    /// dann bei `Purged` mit **einem** Auftrag an den Löschkern physisch entfernt. Nur wenn
    /// die Schlüssel die Grenzen eines Auftrags sprengen, entstehen mehrere.
    ///
    /// Je Dokument ein Ergebnis in der Reihenfolge des ersten Auftretens; Duplikate zählen
    /// einmal. Ein unbekanntes Dokument bricht den Stapel nicht ab. Nach einem Absturz
    /// setzt derselbe Aufruf den Vorgang fort.
    ///
    /// # Fehler
    /// `InvalidInput` bei zu großem Stapel; Commit- und Kernfehler gelten für den ganzen
    /// Aufruf, ein Wiederholen ist gefahrlos.
    pub async fn erase_batch(
        &self,
        doc_keys: Vec<DocKey>,
        level: AwaitLevel,
    ) -> Result<Vec<BatchEraseItem>> {
        self.check_batch(&doc_keys)?;
        let (items, _) = self
            .erase_batch_impl(doc_keys, level, &EraseOptions::default(), false)
            .await?;
        Ok(items)
    }

    /// Wie [`Self::erase_batch`] mit Grund und Richtlinie, zusätzlich mit den Marken aller
    /// gelöschten Texte. Die Marken haben die Positivkontrolle
    /// ([`ErasureMarks::confirm_on_disk`]) vor dem Purge durchlaufen.
    pub async fn erase_batch_with_marks(
        &self,
        doc_keys: Vec<DocKey>,
        level: AwaitLevel,
        options: &EraseOptions,
    ) -> Result<(Vec<BatchEraseItem>, ErasureMarks)> {
        self.erase_batch_checked(doc_keys, level, options, true)
            .await
    }

    /// Wie [`Self::erase_batch_with_marks`] ohne Marken und deshalb ohne Plattenscan vor dem
    /// Purge.
    pub async fn erase_batch_with_options(
        &self,
        doc_keys: Vec<DocKey>,
        level: AwaitLevel,
        options: &EraseOptions,
    ) -> Result<Vec<BatchEraseItem>> {
        let (items, _) = self
            .erase_batch_checked(doc_keys, level, options, false)
            .await?;
        Ok(items)
    }

    /// Vorschau auf [`Self::erase_batch_with_options`]: was betroffen wäre, ohne etwas zu
    /// schreiben. Je Dokument ein Ergebnis in der Reihenfolge des ersten Auftretens.
    ///
    /// Die Vorschau sperrt nichts; gleichzeitige Schreiber können das Ergebnis überholen.
    ///
    /// # Fehler
    /// `InvalidInput` bei zu großem Stapel, sonst Store-Fehler beim Lesen.
    pub async fn erase_preview(
        &self,
        doc_keys: &[DocKey],
        options: &EraseOptions,
    ) -> Result<Vec<ErasePreview>> {
        self.check_batch(doc_keys)?;
        let mut seen = BTreeSet::new();
        let roots: Vec<&DocKey> = doc_keys.iter().filter(|k| seen.insert(*k)).collect();
        let mut out = Vec::with_capacity(roots.len());
        for root in roots {
            let mut derived = self.derived_documents(root, true).await?;
            derived.retain(|d| !seen.contains(d));
            let mut records = self.current_records(root).await?.keys;
            let want = BTreeSet::from([root.clone()]);
            for (_, older) in self.older_generations(Some(&want)).await? {
                records.extend(older.keys);
            }
            let found =
                !records.is_empty() || self.read_existing_manifest_under_pin(root).await?.is_some();
            out.push(ErasePreview {
                doc_key: root.clone(),
                found,
                records: records.len(),
                rejected: options.derived == DerivedPolicy::Reject && !derived.is_empty(),
                derived,
            });
        }
        Ok(out)
    }

    /// Prüft, ob die gewünschte Löschstufe vom Store unterstützt wird (`AP5`).
    ///
    /// Fail-closed vor jeder Zustandsänderung: `AwaitLevel::CryptoErased` ist nur zulässig,
    /// wenn der Store ab Genesis versiegelt ist (`INCOMPAT_SEALED_SINCE_GENESIS`) und
    /// Dokument-DEKs in `keys.hdr` v2 führt (`supports_crypto_erased() == true`).
    fn ensure_await_level_supported(&self, level: AwaitLevel) -> Result<()> {
        if level == AwaitLevel::CryptoErased && !self.storage.supports_crypto_erased() {
            return Err(ContextraError::capability_unsupported(
                "erase.crypto_erased",
                "AwaitLevel::CryptoErased erfordert einen verschlüsselten Store mit Dokument-DEKs ab Genesis (SEALED_SINCE_GENESIS und keys.hdr v2)",
            ));
        }
        Ok(())
    }

    /// Prüft Ableitungen nach [`EraseOptions::derived`] und löscht dann.
    async fn erase_batch_checked(
        &self,
        doc_keys: Vec<DocKey>,
        level: AwaitLevel,
        options: &EraseOptions,
        control: bool,
    ) -> Result<(Vec<BatchEraseItem>, ErasureMarks)> {
        self.check_batch(&doc_keys)?;
        self.ensure_await_level_supported(level)?;
        let mut seen = BTreeSet::new();
        let roots: Vec<DocKey> = doc_keys
            .into_iter()
            .filter(|k| seen.insert(k.clone()))
            .collect();
        if options.derived == DerivedPolicy::Cascade {
            return self
                .erase_with_derived(roots, level, options, control)
                .await;
        }
        let mut accepted = Vec::with_capacity(roots.len());
        let mut kept: BTreeMap<DocKey, Vec<DocKey>> = BTreeMap::new();
        let mut rejected = Vec::new();
        for root in roots {
            // Auch ausgeblendete Ableitungen: Ihre Bytes liegen noch auf der Platte.
            let mut derived = self.derived_documents(&root, true).await?;
            derived.retain(|d| !seen.contains(d));
            if derived.is_empty() || options.derived == DerivedPolicy::Keep {
                kept.insert(root.clone(), derived);
                accepted.push(root);
            } else {
                rejected.push(BatchEraseItem {
                    doc_key: root,
                    outcome: Err(ContextraError::InvalidInput(
                        format!(
                            "{} abgeleitete Dokumente enthalten noch Inhalte dieser Quelle: mitlöschen (cascade) oder ausdrücklich behalten (keep-derived)",
                            derived.len()
                        )
                        .into(),
                    )),
                });
            }
        }
        let initiates_purge = matches!(level, AwaitLevel::CryptoErased | AwaitLevel::Purged);
        // Vor den Quellen: Bricht der Lauf ab, stehen sie noch und derselbe Aufruf setzt fort.
        let gone = if initiates_purge && kept.values().any(|d| !d.is_empty()) {
            self.detach_sources(&accepted.iter().cloned().collect(), options)
                .await?
        } else {
            BTreeSet::new()
        };
        let kept: BTreeMap<DocKey, usize> = kept
            .into_iter()
            .map(|(doc, derived)| {
                let count = derived.iter().filter(|d| !gone.contains(d)).count();
                (doc, count)
            })
            .collect();
        if initiates_purge {
            self.remember_kept(&kept).await?;
        }
        let (mut items, marks) = self
            .erase_batch_impl(accepted, level, options, control)
            .await?;
        for item in &mut items {
            if let Ok(outcome) = &mut item.outcome {
                // Eine Wiederholung bringt die Zahl schon aus dem Beleg mit.
                let count = kept.get(&item.doc_key).copied().unwrap_or(0);
                outcome.derived_kept = outcome.derived_kept.max(count);
            }
        }
        items.extend(rejected);
        Ok((items, marks))
    }

    /// Löscht erst alle Ableitungen, dann `roots`. Bricht der Lauf ab, stehen die Wurzeln noch
    /// und derselbe Aufruf setzt fort. Die Ableitungen folgen im Ergebnis nach den Wurzeln.
    async fn erase_with_derived(
        &self,
        roots: Vec<DocKey>,
        level: AwaitLevel,
        options: &EraseOptions,
        control: bool,
    ) -> Result<(Vec<BatchEraseItem>, ErasureMarks)> {
        let mut done: BTreeSet<DocKey> = roots.iter().cloned().collect();
        let mut derived_items = Vec::new();
        let mut marks = ErasureMarks::default();
        // Bis zum Fixpunkt: Während der Kaskade geschriebene Ableitungen zählen mit.
        loop {
            let mut wave = Vec::new();
            for root in &roots {
                for doc in self.derived_documents(root, true).await? {
                    if done.insert(doc.clone()) {
                        wave.push(doc);
                    }
                }
            }
            if wave.is_empty() {
                break;
            }
            for chunk in wave.chunks(MAX_ERASE_BATCH_DOCS) {
                let (items, more) = self
                    .erase_batch_impl(chunk.to_vec(), level, options, control)
                    .await?;
                marks.extend(more);
                for item in items {
                    match item.outcome {
                        // Zwischen Plan und Löschung schon verschwunden.
                        Err(ContextraError::NotFound(_)) => {}
                        Err(e) => return Err(e),
                        Ok(_) => derived_items.push(item),
                    }
                }
            }
        }
        let (mut items, more) = self
            .erase_batch_impl(roots, level, options, control)
            .await?;
        marks.extend(more);
        items.extend(derived_items);
        Ok((items, marks))
    }

    /// Legt je Dokument die Zahl behaltener Ableitungen dauerhaft ab, bevor die Löschung
    /// beginnt (`D-222` Nr. 7); der Beleg übernimmt sie.
    pub(super) async fn remember_kept(&self, kept: &BTreeMap<DocKey, usize>) -> Result<()> {
        let mut ops = Vec::new();
        for (doc_key, &count) in kept.iter().filter(|(_, &count)| count > 0) {
            ops.push(StagedOp::KvPut {
                key: kept_key(&self.install_key, self.tenant, self.col, &hex_key(doc_key))?,
                value: Bytes::copy_from_slice(&(count as u64).to_le_bytes()),
            });
        }
        if ops.is_empty() {
            return Ok(());
        }
        let seq = self
            .storage
            .submit_commit(CommitRequest::SubmitBatch { ops })
            .await
            .into_result()?;
        self.wait_visible(seq).await
    }

    async fn commit_kv(&self, ops: Vec<StagedOp>) -> Result<()> {
        if ops.is_empty() {
            return Ok(());
        }
        let seq = self
            .storage
            .submit_commit(CommitRequest::SubmitBatch { ops })
            .await
            .into_result()?;
        self.wait_visible(seq).await
    }

    pub(super) fn remember_uri(&self, doc_key: &DocKey, uri: &str) {
        self.erasure
            .remember_uri((self.tenant, self.col, doc_key.clone()), uri);
    }

    fn retired_uri(&self, doc_key: &DocKey) -> Option<String> {
        self.erasure
            .retired_uris
            .lock()
            .get(&(self.tenant, self.col, doc_key.clone()))
            .cloned()
    }

    fn check_batch(&self, doc_keys: &[DocKey]) -> Result<()> {
        self.ensure_open()?;
        if doc_keys.len() > MAX_ERASE_BATCH_DOCS {
            return Err(ContextraError::InvalidInput(
                format!(
                    "erase_batch: {} Dokumente überschreiten MAX_ERASE_BATCH_DOCS ({MAX_ERASE_BATCH_DOCS})",
                    doc_keys.len()
                )
                .into(),
            ));
        }
        Ok(())
    }

    async fn erase_batch_impl(
        &self,
        doc_keys: Vec<DocKey>,
        level: AwaitLevel,
        options: &EraseOptions,
        control: bool,
    ) -> Result<(Vec<BatchEraseItem>, ErasureMarks)> {
        self.ensure_open()?;
        self.ensure_await_level_supported(level)?;
        let result = self
            .erase_batch_locked(doc_keys, level, options, control)
            .await;
        let should_wake = match level {
            AwaitLevel::Purged => match &result {
                Ok((items, _)) => items.iter().any(|i| i.outcome.is_err()),
                Err(_) => true,
            },
            // Bei regulärem `CryptoErased` bleibt der offene Auftrag bewusst im Zustand
            // `KeysDestroyed`, bis `resume_erasures()` oder `purge()` die physische
            // Bereinigung vollendet; nur bei echtem Abbruch/Fehler wird der Worker geweckt.
            AwaitLevel::CryptoErased => match &result {
                Ok((items, _)) => items.iter().any(|i| {
                    matches!(
                        &i.outcome,
                        Err(e)
                            if !matches!(
                                e,
                                ContextraError::NotFound(_) | ContextraError::InvalidInput(_)
                            )
                    )
                }),
                Err(e) => !matches!(
                    e,
                    ContextraError::CapabilityUnsupported(_)
                        | ContextraError::NotFound(_)
                        | ContextraError::InvalidInput(_)
                ),
            },
            AwaitLevel::Accepted | AwaitLevel::Gated => false,
        };
        if should_wake {
            // Was dauerhaft angenommen ist, führt der Worker zu Ende.
            self.erasure.wake.notify_one();
        }
        result
    }

    async fn erase_batch_locked(
        &self,
        doc_keys: Vec<DocKey>,
        level: AwaitLevel,
        options: &EraseOptions,
        control: bool,
    ) -> Result<(Vec<BatchEraseItem>, ErasureMarks)> {
        let mut seen = BTreeSet::new();
        let docs: Vec<DocKey> = doc_keys
            .into_iter()
            .filter(|k| seen.insert(k.clone()))
            .collect();
        // Exklusive Guards als erste Anweisung, bis zum Ende (`B-706`, `D-197`).
        let _docs = self
            .doc_locks
            .purge_many(self.tenant, self.col, docs.iter())
            .await;
        let crypto_only = level == AwaitLevel::CryptoErased;
        let purge = level == AwaitLevel::Purged;
        let kernel_job = crypto_only || purge;
        let _run = if kernel_job {
            Some(self.erasure.run.lock().await)
        } else {
            None
        };

        // Ein früherer Versuch kann denselben Schlüssel noch in einem offenen Auftrag halten.
        // Er wird fortgesetzt, nicht durch einen zweiten Auftrag überholt.
        let mut blocked: BTreeMap<DocKey, ContextraError> = BTreeMap::new();
        let mut resumed: BTreeMap<DocKey, usize> = BTreeMap::new();
        let mut crypto_resumed: BTreeMap<DocKey, usize> = BTreeMap::new();
        if kernel_job {
            let mut wanted = BTreeMap::new();
            for doc_key in &docs {
                let source = self
                    .storage
                    .source_record(self.tenant, self.col, doc_key)
                    .await?;
                let slots = source.as_ref().map_or(0, |s| s.slots.len());
                wanted.insert(
                    manifest_key(self.tenant, self.col, doc_key),
                    (doc_key, slots),
                );
                // Ein Auftrag kann auch nur Datensätze des Dokuments enthalten (geteilter Plan).
                if let Some((gen, slot)) =
                    source.and_then(|s| s.slots.first().map(|slot| (s.gen, *slot)))
                {
                    let key = record_key(self.tenant, self.col, gen, slot);
                    wanted.insert(Bytes::copy_from_slice(&key), (doc_key, slots));
                }
            }
            let keys: BTreeSet<Bytes> = wanted.keys().cloned().collect();
            if purge {
                let (done, failed) = self.drive_open_jobs(Some(&keys)).await?;
                for (key, (doc_key, slots)) in wanted {
                    if done.contains(&key) {
                        resumed.insert(doc_key.clone(), slots);
                    }
                    if let Some((_, e)) =
                        failed.iter().find(|(job, _)| job.scope.keys.contains(&key))
                    {
                        blocked.insert(doc_key.clone(), repeat_error(e));
                    }
                }
            } else {
                // `AwaitLevel::CryptoErased`: offene Aufträge nur bis `KeysDestroyed` treiben,
                // niemals vorzeitig bis `Purged` (`AP5`).
                let mut done = BTreeSet::new();
                let mut failed = Vec::new();
                for job in self.storage.erasure_kernel().open_jobs() {
                    if !keys.iter().any(|key| job.scope.keys.contains(key)) {
                        continue;
                    }
                    match kernel::drive_job_until_crypto_erased(&self.storage, job.id).await {
                        Ok(_) => {
                            for (pattern, _) in job.scope.keys.rules() {
                                if decode_manifest_key(pattern.bytes()).is_some() {
                                    done.insert(Bytes::copy_from_slice(pattern.bytes()));
                                }
                            }
                        }
                        Err(e) => failed.push((job, e)),
                    }
                }
                for (key, (doc_key, slots)) in wanted {
                    if done.contains(&key) {
                        crypto_resumed.insert(doc_key.clone(), slots);
                    }
                    if let Some((_, e)) =
                        failed.iter().find(|(job, _)| job.scope.keys.contains(&key))
                    {
                        blocked.insert(doc_key.clone(), repeat_error(e));
                    }
                }
            }
        }

        let retire: Vec<DocKey> = docs
            .iter()
            .filter(|d| !blocked.contains_key(*d) && !crypto_resumed.contains_key(*d))
            .cloned()
            .collect();
        let mut manifests: BTreeMap<DocKey, Option<DocumentManifest>> = retire
            .iter()
            .cloned()
            .zip(self.retire_documents(&retire, level, options).await?)
            .collect();

        // Nach erfolgreichem Retire (oder falls bereits weich gelöscht) alle Datensätze lesen:
        // Kein neues upsert kann mehr in diesen Löschvorgang fallen (`A1b`). Aktuelle
        // Generation über den Quellendatensatz, ältere über den Index (`B-703`).
        let mut older = self.older_generations(Some(&seen)).await?;
        let mut marks = ErasureMarks::default();
        let mut items = Vec::with_capacity(docs.len());
        let mut to_purge = Vec::new();
        let mut purged_items = Vec::new();
        for doc_key in docs {
            if let Some(e) = blocked.remove(&doc_key) {
                items.push(BatchEraseItem {
                    doc_key,
                    outcome: Err(e),
                });
                continue;
            }
            if let Some(affected_slots) = crypto_resumed.remove(&doc_key) {
                items.push(BatchEraseItem {
                    doc_key,
                    outcome: Ok(EraseOutcome {
                        stage: EraseStage::CryptoErased,
                        affected_slots,
                        exceptions: Vec::new(),
                        exceptions_unknown: false,
                        derived_kept: 0,
                        crypto_erased: true,
                    }),
                });
                continue;
            }
            let manifest = manifests.remove(&doc_key).flatten();
            let mut records = match self.current_records(&doc_key).await {
                Ok(records) => records,
                Err(e) => {
                    items.push(BatchEraseItem {
                        doc_key,
                        outcome: Err(e),
                    });
                    continue;
                }
            };
            if let Some(older) = older.remove(&doc_key) {
                records.absorb(older);
            }
            // Auch Slots ohne lesbaren Datensatz gehören zum Auftrag: Nach einem Absturz mit
            // offenem Löschauftrag sind sie gesperrt, liegen aber noch auf der Platte.
            let source = self.add_source_slots(&doc_key, &mut records.keys).await?;
            if manifest.is_none() && records.keys.is_empty() {
                let receipt = if purge {
                    self.receipt(&doc_key).await?
                } else {
                    None
                };
                // Ein bekannter Rest bleibt sichtbar, auch wenn nichts mehr zu löschen ist.
                let residue = receipt
                    .as_ref()
                    .is_some_and(|r| r.disk_finding == DiskFinding::Residue);
                let earlier = match resumed.get(&doc_key) {
                    Some(slots) => Some(*slots),
                    None => receipt.as_ref().filter(|r| r.resumed || residue).map(|_| 0),
                };
                let crypto_erased =
                    if earlier.is_some() && !residue && self.storage.supports_crypto_erased() {
                        if let Some(raw) = self.deletion_proof(&doc_key).await? {
                            let vk = self.storage.proof_verifying_key().await?;
                            let store_id = self.storage.store_id();
                            let verified = contextra_crypto::DeletionProofV4::decode_and_verify(
                                &raw, &vk, &store_id,
                            )?;
                            verified.claim().guarantee_flags
                                & contextra_crypto::GUARANTEE_CRYPTO_ERASED
                                != 0
                        } else {
                            false
                        }
                    } else {
                        false
                    };
                items.push(BatchEraseItem {
                    outcome: match earlier {
                        // Der Aufrufer wiederholt eine Löschung, die inzwischen beendet ist.
                        Some(affected_slots) => Ok(EraseOutcome {
                            stage: if residue {
                                EraseStage::Purging
                            } else {
                                EraseStage::Purged
                            },
                            affected_slots,
                            exceptions_unknown: receipt
                                .as_ref()
                                .is_some_and(|r| r.exceptions.is_none()),
                            exceptions: receipt
                                .as_ref()
                                .and_then(|r| r.exceptions.clone())
                                .unwrap_or_default(),
                            derived_kept: receipt
                                .and_then(|r| r.derived_kept)
                                .and_then(|n| usize::try_from(n).into_iter().next())
                                .unwrap_or(0),
                            crypto_erased,
                        }),
                        None => Err(ContextraError::NotFound("document not found".into())),
                    },
                    doc_key,
                });
                continue;
            }
            if let (None, Some((gen, slots)), true) =
                (&manifest, &source, level != AwaitLevel::Accepted)
            {
                self.erasure_gate
                    .block_slots(self.tenant, self.col, *gen, slots);
            }
            let affected_slots = if kernel_job {
                records.keys.len()
            } else {
                manifest.as_ref().map_or(0, |m| m.chunk_slots.len())
            };
            let stage = match level {
                AwaitLevel::Accepted => EraseStage::Retired,
                AwaitLevel::Gated => EraseStage::Gated,
                AwaitLevel::CryptoErased => EraseStage::CryptoErased,
                AwaitLevel::Purged => EraseStage::Purged,
            };
            if kernel_job {
                if purge {
                    self.mark_vectors(&mut records).await?;
                    records.mark_names();
                    let uri = match &manifest {
                        Some(manifest) => Some(manifest.source.uri.clone()),
                        // Schon weich gelöscht: die beim Ausblenden gemerkte URI (`B-742`).
                        None => self.retired_uri(&doc_key),
                    };
                    if let Some(uri) = uri {
                        records.marks.push_name(uri.as_bytes());
                    }
                    records
                        .marks
                        .claim((self.tenant, self.col, doc_key.clone()));
                    marks.extend(std::mem::take(&mut records.marks));
                }
                to_purge.push((doc_key.clone(), records));
                purged_items.push(items.len());
            }
            items.push(BatchEraseItem {
                doc_key,
                outcome: Ok(EraseOutcome {
                    stage,
                    affected_slots,
                    exceptions: Vec::new(),
                    exceptions_unknown: false,
                    derived_kept: 0,
                    crypto_erased: false,
                }),
            });
        }

        if !to_purge.is_empty() {
            if control && purge {
                marks = self.confirm_marks(marks).await?;
            }
            let (exceptions, crypto_erased) = self
                .purge_documents_at(to_purge, options, level, false)
                .await?;
            for index in purged_items {
                if let Some(Ok(outcome)) = items.get_mut(index).map(|i| &mut i.outcome) {
                    outcome.exceptions.clone_from(&exceptions);
                    outcome.crypto_erased = crypto_erased;
                }
            }
        }
        Ok((items, marks))
    }

    pub(super) async fn confirm_marks(&self, mut marks: ErasureMarks) -> Result<ErasureMarks> {
        let root = self.storage.data_path().to_path_buf();
        crate::compute_pool::run_background(move || {
            marks.confirm_on_disk(&root)?;
            Ok(marks)
        })
        .await?
    }

    /// Entfernt Marken, die auch in noch gespeicherten Datensätzen dieser Collection stehen
    /// (geteilte Texte). Liefert deren Zahl.
    ///
    /// # Fehler
    /// Store-Fehler beim Lesen.
    pub async fn exclude_stored_texts(&self, marks: &mut ErasureMarks) -> Result<usize> {
        self.ensure_open()?;
        // Der Index entsteht einmal; erst nach allen Datensätzen werden die Treffer entfernt.
        let needles = Needles::new(&marks.long_needles, &marks.short_needles);
        let mut hits: BTreeSet<&Vec<u8>> = BTreeSet::new();
        if let Some(view) = self.applier.view(self.tenant, self.col) {
            for manifest in view.state.read().manifests.values() {
                needles.collect(manifest.source.uri.as_bytes(), &mut hits);
            }
        }
        for gen in 0..=self.current_gen().0 {
            let gen = GenerationId(gen);
            let mut vector_keys: Vec<(DocKey, Bytes)> = Vec::new();
            self.scan_generation(gen, |_, slot, record| {
                // Gespeicherte Texte: ihr Vorkommen auf der Platte ist rechtmäßig.
                let texts = [
                    record.text.as_bytes(),
                    record.section_id.as_bytes(),
                    record.doc_key.as_bytes(),
                ];
                for text in texts {
                    needles.collect(text, &mut hits);
                }
                for text in metadata_texts(&record) {
                    needles.collect(text.as_bytes(), &mut hits);
                }
                vector_keys.push((record.doc_key, vector_key(self.tenant, self.col, gen, slot)));
            })
            .await?;
            self.for_vectors(&vector_keys, |values| {
                let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
                needles.collect(&bytes, &mut hits);
            })
            .await?;
        }
        let shared: BTreeSet<Vec<u8>> = hits.into_iter().cloned().collect();
        Ok(marks.remove(&shared))
    }

    /// Ruft `f` für jeden vorhandenen Vektor unter `keys` auf (`0x01` oder versiegelt `0x81`).
    async fn for_vectors(&self, keys: &[(DocKey, Bytes)], mut f: impl FnMut(&[f32])) -> Result<()> {
        if keys.is_empty() {
            return Ok(());
        }
        let reader = self.storage.open_batch_reader(u64::MAX).await;
        for batch in keys.chunks(VECTOR_BATCH) {
            let refs: Vec<&[u8]> = batch.iter().map(|(_, key)| key.as_ref()).collect();
            let found = reader.get_many(&refs)?;
            let mut coords = Vec::with_capacity(batch.len());
            let mut items = Vec::with_capacity(batch.len());
            for ((doc_key, key), raw) in batch.iter().zip(found) {
                if let Some(raw) = raw {
                    coords.push(decode_vector_key(key));
                    items.push((doc_key.clone(), raw));
                }
            }
            if items.is_empty() {
                continue;
            }
            let decoded =
                crate::sealed::decode_vectors(&self.storage, self.tenant, self.col, items).await?;
            for (coord, vec_res) in coords.into_iter().zip(decoded) {
                let revoked_ok = coord.is_some_and(|(t, c, g, s)| {
                    self.erasure_gate.is_blocked(t, c, g, s)
                        || self.is_record_revocation_expected(g, s, &record_key(t, c, g, s))
                });
                if let Some((_dim, values)) =
                    crate::sealed::unless_gated_vector(vec_res, revoked_ok)?
                {
                    f(&values);
                }
            }
        }
        Ok(())
    }

    /// Ergänzt die Vektormarken der gesammelten Datensätze. Muss vor dem Purge laufen.
    pub(super) async fn mark_vectors(&self, records: &mut DocRecords) -> Result<()> {
        let keys: Vec<(DocKey, Bytes)> = std::mem::take(&mut records.vector_keys)
            .into_iter()
            .map(|(vk, dk)| (dk, vk))
            .collect();
        self.for_vectors(&keys, |values| records.marks.push_vector(values))
            .await
    }

    /// Retired die lebenden Dokumente in begrenzten atomaren Commits und liefert je Dokument
    /// das Manifest, das dabei entfernt wurde (`None`: es gab keines). Bei `CryptoErased` und
    /// `Purged` steht im selben Commit die Absicht, sodass ein Absturz vor dem Journal-Auftrag
    /// nichts verliert.
    pub(super) async fn retire_documents(
        &self,
        docs: &[DocKey],
        level: AwaitLevel,
        options: &EraseOptions,
    ) -> Result<Vec<Option<DocumentManifest>>> {
        let intent = if matches!(level, AwaitLevel::CryptoErased | AwaitLevel::Purged) {
            Some(encode_intent(options, &self.name)?)
        } else {
            None
        };
        let mut out = Vec::with_capacity(docs.len());
        let mut rest = docs;
        while !rest.is_empty() {
            let mut attempt = 1;
            let done = loop {
                match self.retire_group(rest, level, intent.as_ref()).await {
                    // Unter den exklusiven Sperren kann nur ein Generationswechsel
                    // dazwischenkommen: mit dem neuen Manifest wiederholen.
                    Err(ContextraError::Conflict(_)) if attempt < super::MAX_ANY_ATTEMPTS => {
                        attempt += 1;
                        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
                    }
                    other => break other?,
                }
            };
            rest = rest.get(done.len()..).unwrap_or_default();
            out.extend(done);
        }
        Ok(out)
    }

    /// Ein Retire-Commit für den Anfang von `docs`; liefert je erfasstem Dokument das Manifest.
    async fn retire_group(
        &self,
        docs: &[DocKey],
        level: AwaitLevel,
        intent: Option<&Bytes>,
    ) -> Result<Vec<Option<DocumentManifest>>> {
        let mut manifests = Vec::new();
        let mut ops: Vec<StagedOp> = Vec::new();
        let mut slots: BTreeMap<GenerationId, Vec<ChunkSlot>> = BTreeMap::new();
        for doc_key in docs {
            let manifest = self.read_existing_manifest_under_pin(doc_key).await?;
            let mut doc_ops = Vec::new();
            if let Some(manifest) = &manifest {
                let live = self.without_retired(manifest.clone());
                // Generation des Manifests, nicht die aktuelle: Slots gelten nur dort.
                let CommitRequest::SubmitBatch { ops } =
                    prepare_delete(self.tenant, self.col, manifest.gen, doc_key.clone(), &live)
                else {
                    return Err(ContextraError::Internal(
                        "prepare_delete lieferte unerwarteten CommitRequest".into(),
                    ));
                };
                doc_ops = ops;
            }
            if let Some(value) = intent {
                let source = self.source_slots(doc_key).await?;
                if let Some((gen, slots)) = source.as_ref().filter(|(_, s)| !s.is_empty()) {
                    let hex = hex_key(doc_key);
                    doc_ops.push(StagedOp::KvPut {
                        key: slots_key(&self.install_key, self.tenant, self.col, &hex)?,
                        value: encode_slots(*gen, slots),
                    });
                }
                if manifest.is_some() || source.is_some_and(|(_, s)| !s.is_empty()) {
                    doc_ops.push(StagedOp::KvPut {
                        key: intent_key(self.tenant, self.col, doc_key),
                        value: value.clone(),
                    });
                    if level == AwaitLevel::Purged {
                        self.await_scan(doc_key);
                    }
                }
            }
            if let (Some(manifest), None) = (&manifest, intent) {
                self.remember_uri(doc_key, &manifest.source.uri);
            }
            if !ops.is_empty() && ops.len().saturating_add(doc_ops.len()) > RETIRE_OPS_PER_COMMIT {
                break;
            }
            ops.extend(doc_ops);
            if let Some(manifest) = &manifest {
                slots
                    .entry(manifest.gen)
                    .or_default()
                    .extend_from_slice(&manifest.chunk_slots);
            }
            manifests.push(manifest);
        }
        if !ops.is_empty() {
            self.commit_erase_retire(CommitRequest::SubmitBatch { ops }, &slots, 0, level)
                .await?;
        }
        Ok(manifests)
    }

    /// Generation und Slots eines Dokuments: aus dem Quellenkatalog, ergänzt um die Marke der
    /// Absicht (`B-578`).
    pub(super) async fn source_slots(
        &self,
        doc_key: &DocKey,
    ) -> Result<Option<(GenerationId, Vec<ChunkSlot>)>> {
        let source = self
            .storage
            .source_record(self.tenant, self.col, doc_key)
            .await?
            .map(|s| (s.gen, s.slots));
        let key = slots_key(&self.install_key, self.tenant, self.col, &hex_key(doc_key))?;
        let marked = match self.storage.get_tracked(TxId::new(0), &key).await? {
            Some(raw) => Some(decode_slots(&raw)?),
            None => None,
        };
        Ok(match (source, marked) {
            (Some((gen, mut slots)), Some((marked_gen, more))) if gen == marked_gen => {
                slots.extend(more);
                slots.sort_unstable_by_key(|s| s.0);
                slots.dedup();
                Some((gen, slots))
            }
            // Ältere Generationen findet der Index ([`Self::older_generations`]).
            (source, marked) => source.or(marked),
        })
    }

    /// Ergänzt die Schlüssel aller Slots des Quellendatensatzes und liefert Generation und Slots.
    async fn add_source_slots(
        &self,
        doc_key: &DocKey,
        keys: &mut BTreeSet<Bytes>,
    ) -> Result<Option<(GenerationId, Vec<ChunkSlot>)>> {
        let Some((gen, slots)) = self.source_slots(doc_key).await? else {
            return Ok(None);
        };
        keys.extend(
            slots
                .iter()
                .map(|&slot| Bytes::copy_from_slice(&record_key(self.tenant, self.col, gen, slot))),
        );
        Ok(Some((gen, slots)))
    }

    /// Entfernbare Datensätze der aktuellen Generation: ohne lebendes Manifest alle Slots der
    /// Quelle, sonst nur die nicht mehr zum Manifest gehörenden (überschriebene Fassungen).
    pub(super) async fn retired_records(&self, doc_key: &DocKey) -> Result<DocRecords> {
        let mut keep = BTreeSet::new();
        if let Some(manifest) = self.read_existing_manifest_under_pin(doc_key).await? {
            keep.extend(manifest.chunk_slots.iter().map(|&slot| {
                Bytes::copy_from_slice(&record_key(self.tenant, self.col, manifest.gen, slot))
            }));
        }
        let mut records = self.current_records_except(doc_key, &keep).await?;
        self.add_source_slots(doc_key, &mut records.keys).await?;
        records.keys.retain(|key| !keep.contains(key));
        Ok(records)
    }

    /// Entfernt die übergebenen Datensätze physisch: der gemeinsame letzte Schritt aller
    /// Löschwege. Dokumente ohne lebendes Manifest verlieren auch ihre Manifest-Spur und
    /// erhalten einen Löschbeleg. Der Aufrufer hält Dokumentsperren und `erasure.run`.
    pub(super) async fn purge_documents(
        &self,
        docs: Vec<(DocKey, DocRecords)>,
        options: &EraseOptions,
        resumed: bool,
    ) -> Result<(Vec<ErasureException>, bool)> {
        self.purge_documents_at(docs, options, AwaitLevel::Purged, resumed)
            .await
    }

    /// Wie [`Self::purge_documents`], steuert aber anhand von `level`, ob der Löschkern
    /// vollständig bis `Purged` (`drive_job` + Beleg/Nachweis) oder nur bis `CryptoErased`
    /// (`drive_job_until_crypto_erased`, ohne `Purged`/Beleg) getrieben wird (`AP5`).
    pub(super) async fn purge_documents_at(
        &self,
        docs: Vec<(DocKey, DocRecords)>,
        options: &EraseOptions,
        level: AwaitLevel,
        resumed: bool,
    ) -> Result<(Vec<ErasureException>, bool)> {
        let target_key = match docs.as_slice() {
            [(only, _)] => hex_key(only),
            many => format!("batch:{}", many.len()),
        };
        let mut record_keys = BTreeSet::new();
        // Zuletzt im Plan: Teilt sich der Auftrag, steht die Absicht bis zum Schluss.
        let mut exact_keys = Vec::new();
        for (doc_key, records) in docs {
            if !resumed && level == AwaitLevel::Purged {
                self.await_scan(&doc_key);
            }
            record_keys.extend(records.keys);
            if self
                .read_existing_manifest_under_pin(&doc_key)
                .await?
                .is_none()
            {
                exact_keys.push(manifest_key(self.tenant, self.col, &doc_key));
            }
            exact_keys.push(intent_key(self.tenant, self.col, &doc_key));
        }
        self.purge_keys(target_key, record_keys, exact_keys, options, level, resumed)
            .await
    }

    /// Was [`Self::purge_retired`] zu entfernen hätte, samt Beginn der Löschfrist aus dem
    /// Retire-Commit des Stores; gilt auch nach einem Neustart. Rein lesend.
    ///
    /// # Fehler
    /// Store-Fehler beim Lesen.
    pub async fn retired_backlog(&self) -> Result<RetiredBacklog> {
        self.ensure_open()?;
        let view = self.applier.view(self.tenant, self.col);
        let gen = view.as_ref().map_or(GenerationId(0), |v| v.gen);
        let mut slots = Vec::new();
        self.scan_generation_from_with_revoked(gen, 0, |_, slot, _| {
            if view.as_ref().is_some_and(|v| v.vis.is_retired(slot)) {
                slots.push(slot);
            }
        })
        .await?;
        let mut out = RetiredBacklog::default();
        for time in self
            .storage
            .retired_at_unix_ms(self.tenant, self.col, slots)
            .await?
        {
            out.absorb(RetiredBacklog {
                records: 1,
                oldest_unix_ms: time,
                unknown_age: u64::from(time.is_none()),
            });
        }
        // Nach einer Verdichtung kennt der Store den Retire-Zeitpunkt nicht mehr.
        for gen in 0..self.current_gen().0 {
            let mut records = 0u64;
            self.scan_generation_from_with_revoked(GenerationId(gen), 0, |_, _, _| {
                records = records.saturating_add(1);
            })
            .await?;
            out.absorb(RetiredBacklog {
                records,
                oldest_unix_ms: None,
                unknown_age: records,
            });
        }
        Ok(out)
    }

    /// Entfernt alle retirten Datensätze physisch: weich gelöschte Dokumente samt ihren
    /// Manifest-Spuren und überschriebene Fassungen lebender Dokumente.
    pub async fn purge_retired(&self) -> Result<EraseOutcome> {
        let (outcome, _) = self.purge_retired_with_marks().await?;
        Ok(outcome)
    }

    /// Entfernt alle retirten Datensätze physisch und liefert die zugehörigen [`ErasureMarks`]
    /// aus demselben Scan (`SPEC-HO A1b`, H1). Je [`MAX_ERASE_BATCH_DOCS`] Dokumente ein
    /// Löschauftrag.
    pub async fn purge_retired_with_marks(&self) -> Result<(EraseOutcome, ErasureMarks)> {
        let (outcome, marks, _) = self.purge_retired_with_keys().await?;
        Ok((outcome, marks))
    }

    /// Wie [`Self::purge_retired_with_marks`], dazu die betroffenen Dokumente: Ihre Belege
    /// bekommen den Befund des Plattenscans ([`Self::record_disk_check`], `B-744`).
    pub async fn purge_retired_with_keys(
        &self,
    ) -> Result<(EraseOutcome, ErasureMarks, Vec<DocKey>)> {
        self.ensure_open()?;
        let result = self.purge_retired_inner().await;
        if result.is_err() {
            self.erasure.wake.notify_one();
        }
        result
    }

    async fn purge_retired_inner(&self) -> Result<(EraseOutcome, ErasureMarks, Vec<DocKey>)> {
        let current = self.retired_current_records_with_revoked().await?;
        let older = self.older_generations_all_with_revoked().await?;
        let mut documents = current.by_doc;
        let mut revoked_keys = current.revoked_keys;
        for (doc_key, recs) in older.by_doc {
            documents.entry(doc_key).or_default().absorb(recs);
        }
        revoked_keys.extend(older.revoked_keys);

        let options = EraseOptions {
            reason: ErasureReason::OperatorAction,
            ..EraseOptions::default()
        };
        let mut marks = ErasureMarks::default();
        for (doc_key, recs) in &mut documents {
            if self
                .read_existing_manifest_under_pin(doc_key)
                .await?
                .is_none()
            {
                recs.mark_names();
                if let Some(uri) = self.retired_uri(doc_key) {
                    recs.marks.push_name(uri.as_bytes());
                }
            }
            self.mark_vectors(recs).await?;
            recs.marks.claim((self.tenant, self.col, doc_key.clone()));
            marks.extend(std::mem::take(&mut recs.marks));
        }
        if !documents.is_empty() {
            marks = self.confirm_marks(marks).await?;
        }
        let mut outcome = EraseOutcome {
            stage: EraseStage::Purged,
            affected_slots: 0,
            exceptions: Vec::new(),
            exceptions_unknown: false,
            derived_kept: 0,
            crypto_erased: false,
        };
        let keys: Vec<DocKey> = documents.keys().cloned().collect();
        let had_work = !documents.is_empty() || !revoked_keys.is_empty();
        let mut all_crypto_erased = had_work;
        let mut documents = documents.into_iter().peekable();
        while documents.peek().is_some() {
            let mut chunk: Vec<(DocKey, DocRecords)> =
                documents.by_ref().take(MAX_ERASE_BATCH_DOCS).collect();
            // Ohne lebendes Manifest verschwindet das Dokument ganz, also auch sein Schlüssel in
            // den Ableitungen (`D-219`). Vor den Sperren, `detach_sources` nimmt eigene.
            let mut removed = BTreeSet::new();
            for (doc_key, _) in &chunk {
                if self
                    .read_existing_manifest_under_pin(doc_key)
                    .await?
                    .is_none()
                {
                    removed.insert(doc_key.clone());
                }
            }
            self.detach_sources(&removed, &options).await?;
            // Exklusive Guards, danach erst die Manifeste lesen (`B-706`).
            let _docs = self
                .doc_locks
                .purge_many(self.tenant, self.col, chunk.iter().map(|(k, _)| k))
                .await;
            let _run = self.erasure.run.lock().await;
            for (doc_key, recs) in &mut chunk {
                // Das Dokument kann nach dem Scan gelöscht oder überschrieben worden sein.
                recs.absorb(self.retired_records(doc_key).await?);
                outcome.affected_slots = outcome.affected_slots.saturating_add(recs.keys.len());
            }
            let (chunk_exceptions, chunk_crypto_erased) =
                self.purge_documents(chunk, &options, false).await?;
            all_crypto_erased &= chunk_crypto_erased;
            for exception in chunk_exceptions {
                if !outcome.exceptions.contains(&exception) {
                    outcome.exceptions.push(exception);
                }
            }
        }
        // Bereits kryptografisch widerrufene retired Datensätze (`B-734`): zuerst etwaige offene
        // Löschaufträge für diese Schlüssel abschließen (inkl. Beleg/Proof), anschließend
        // verbleibende verwaiste Schlüssel bis `Purged` physisch bereinigen.
        if !revoked_keys.is_empty() {
            let revoked_count = revoked_keys.len();
            let _run = self.erasure.run.lock().await;
            let (_, failed) = self.drive_open_jobs(Some(&revoked_keys)).await?;
            if let Some((_, err)) = failed.into_iter().next() {
                return Err(err);
            }
            let mut remaining = BTreeSet::new();
            for key in revoked_keys {
                if self
                    .storage
                    .get_tracked(TxId::new(0), &key)
                    .await?
                    .is_some()
                {
                    remaining.insert(key);
                }
            }
            outcome.affected_slots = outcome.affected_slots.saturating_add(revoked_count);
            if !remaining.is_empty() {
                let (revoked_exceptions, _) = self
                    .purge_keys(
                        "revoked-retired".to_string(),
                        remaining,
                        Vec::new(),
                        &options,
                        AwaitLevel::Purged,
                        false,
                    )
                    .await?;
                union_exceptions(&mut outcome.exceptions, &revoked_exceptions);
            }
            all_crypto_erased &= self.storage.supports_crypto_erased();
        }
        // Kein `Purged`, solange ein angenommener Auftrag dieser Collection offen ist, etwa nach
        // `erase(…, CryptoErased)`: dessen Schlüssel findet der Scan oben nicht mehr (`B-734`).
        {
            let _run = self.erasure.run.lock().await;
            let own = self.open_job_manifest_keys();
            if !own.is_empty() {
                let (_, failed) = self.drive_open_jobs(Some(&own)).await?;
                if let Some((_, err)) = failed.into_iter().next() {
                    return Err(err);
                }
                if !self.open_job_manifest_keys().is_empty() {
                    outcome.stage = EraseStage::Purging;
                }
            }
        }
        outcome.crypto_erased = all_crypto_erased;
        // Abgelöste Generationen sind jetzt leer; der Index wird beim nächsten Bedarf neu gebaut.
        self.erasure
            .old_generations
            .lock()
            .remove(&(self.tenant, self.col));
        Ok((outcome, marks, keys))
    }

    /// `true`, wenn für `(gen, slot, key)` ein widerrufener Dokument-DEK erwartet sein darf:
    /// abgelöste Generation, bereits retired Slot in der aktuellen Generation oder aktiver
    /// offener Löschauftrag im Erasure-Kernel (`B-734`). Für aktive Dokumente ohne offenen
    /// Löschauftrag stets `false` (fail-closed).
    fn is_record_revocation_expected(
        &self,
        gen: GenerationId,
        slot: ChunkSlot,
        key: &[u8],
    ) -> bool {
        let retired_or_old = self
            .applier
            .view(self.tenant, self.col)
            .is_some_and(|v| gen < v.gen || (gen == v.gen && v.vis.is_retired(slot)));
        if retired_or_old {
            return true;
        }
        self.storage
            .erasure_kernel()
            .open_jobs()
            .iter()
            .any(|job| job.scope.keys.contains(key))
    }

    /// Datensätze eines Dokuments in der Generation des Quellendatensatzes (`B-703`).
    /// Fehlende Datensätze sind schon entfernt und werden übersprungen.
    pub(super) async fn current_records(&self, doc_key: &DocKey) -> Result<DocRecords> {
        self.current_records_except(doc_key, &BTreeSet::new()).await
    }

    async fn current_records_except(
        &self,
        doc_key: &DocKey,
        skip: &BTreeSet<Bytes>,
    ) -> Result<DocRecords> {
        let mut out = DocRecords::default();
        let Some((gen, slots)) = self.source_slots(doc_key).await? else {
            return Ok(out);
        };
        #[cfg(test)]
        current_records_hook::fire();
        // `gen` stammt aus dem zuvor gelesenen Quellendatensatz (nicht `current_gen()`),
        // sodass ein paralleler Cutover hier nie eine alte `CommitSeq` mit einer neuen
        // Generation paart. Der folgende Test `cutover_zwischen_source_record_und_pin_in_current_records_konsistent`
        // belegt, dass ein Cutover zwischen `source_record` und `pin_current` keine Datensätze verliert.
        let pin = self.storage.pin_current();
        let seq = pin.seq_no();
        for slot in slots {
            // Generation aus dem Quellendatensatz, nicht die aktuelle.
            let key = Bytes::copy_from_slice(&record_key(self.tenant, self.col, gen, slot));
            if skip.contains(&key) {
                continue;
            }
            let Some(raw) = self
                .storage
                .get_at_seq_tracked(TxId::new(0), &key, seq)
                .await?
            else {
                continue;
            };
            self.count_read();
            let vector = vector_key(self.tenant, self.col, gen, slot);
            let record =
                crate::sealed::decode_record(&self.storage, self.tenant, self.col, raw).await;
            let gated = self
                .erasure_gate
                .is_blocked(self.tenant, self.col, gen, slot);
            let revoked_ok = gated || self.is_record_revocation_expected(gen, slot, &key);
            match crate::sealed::unless_gated(record, revoked_ok)? {
                Some(record) => out.add(key, vector, &record),
                // Die Schlüssel stehen aus dem Quellendatensatz fest; ohne Klartext fehlen nur
                // die Marken. Sie auszulassen ließe den Datensatz liegen.
                None => out.add_unopened(key, vector, doc_key.clone()),
            }
        }
        Ok(out)
    }

    /// Retirte Datensätze der aktuellen Generation, seitenweise gelesen, je Dokument.
    async fn retired_current_records(&self) -> Result<BTreeMap<DocKey, DocRecords>> {
        Ok(self.retired_current_records_with_revoked().await?.by_doc)
    }

    /// Retirte Datensätze der aktuellen Generation samt Schlüsseln bereits widerrufener
    /// Datensätze (`B-734`), die mangels DEK keinen Klartext/`doc_key` mehr liefern.
    async fn retired_current_records_with_revoked(&self) -> Result<RetiredScan> {
        // Sicht einmal holen: Generation und Sichtbarkeit stammen aus derselben Sicht.
        let view = self.applier.view(self.tenant, self.col);
        let gen = view.as_ref().map_or(GenerationId(0), |v| v.gen);
        let (tenant, col) = (self.tenant, self.col);
        let mut out = RetiredScan::default();
        self.scan_generation_from_with_revoked(gen, 0, |key, slot, scanned| {
            let retired = view.as_ref().is_some_and(|v| v.vis.is_retired(slot));
            match scanned {
                ScannedRecord::Decoded(record) => {
                    if retired {
                        out.by_doc.entry(record.doc_key.clone()).or_default().add(
                            key,
                            vector_key(tenant, col, gen, slot),
                            &record,
                        );
                    }
                }
                ScannedRecord::Revoked => {
                    // `ScannedRecord::Revoked` entsteht ausschließlich für gesperrte, retirte
                    // oder in Löschung befindliche Datensätze; ihr Schlüssel gehört in den Plan.
                    out.revoked_keys.insert(key);
                }
            }
        })
        .await?;
        Ok(out)
    }

    /// Alle Datensätze abgelöster Generationen samt Schlüsseln bereits widerrufener Datensätze
    /// (`B-734`).
    async fn older_generations_all_with_revoked(&self) -> Result<RetiredScan> {
        let mut out = RetiredScan::default();
        for gen in 0..self.current_gen().0 {
            let gen = GenerationId(gen);
            self.scan_generation_from_with_revoked(gen, 0, |key, slot, scanned| match scanned {
                ScannedRecord::Decoded(record) => {
                    let doc_key = record.doc_key.clone();
                    let vector = vector_key(self.tenant, self.col, gen, slot);
                    out.by_doc
                        .entry(doc_key)
                        .or_default()
                        .add(key, vector, &record);
                }
                ScannedRecord::Revoked => {
                    out.revoked_keys.insert(key);
                }
            })
            .await?;
        }
        Ok(out)
    }

    /// Datensätze aller Generationen vor der aktuellen (`B-703`). Nach einer Verdichtung kennt
    /// der Katalog deren Slots nicht mehr. `None` heißt: alle Dokumente, dann als Scan; einzelne
    /// Dokumente findet der Index, ohne die Historie erneut zu lesen.
    pub(super) async fn older_generations(
        &self,
        want: Option<&BTreeSet<DocKey>>,
    ) -> Result<BTreeMap<DocKey, DocRecords>> {
        let Some(want) = want else {
            return Ok(self.older_generations_all_with_revoked().await?.by_doc);
        };
        let mut out: BTreeMap<DocKey, DocRecords> = BTreeMap::new();
        let index = self.old_generation_index().await?;
        for doc_key in want {
            for (gen, slot) in index.candidates(doc_key) {
                let key = Bytes::copy_from_slice(&record_key(
                    self.tenant,
                    self.col,
                    GenerationId(gen),
                    ChunkSlot(slot),
                ));
                let Some(raw) = self.storage.get_tracked(TxId::new(0), &key).await? else {
                    continue;
                };
                self.count_read();
                let record =
                    crate::sealed::decode_record(&self.storage, self.tenant, self.col, raw).await;
                let gated = self.erasure_gate.is_blocked(
                    self.tenant,
                    self.col,
                    GenerationId(gen),
                    ChunkSlot(slot),
                );
                let revoked_ok = gated
                    || self.is_record_revocation_expected(GenerationId(gen), ChunkSlot(slot), &key);
                // Der Index entstand aus lesbaren Datensätzen; er benennt das Dokument.
                let Some(record) = crate::sealed::unless_gated(record, revoked_ok)? else {
                    let vector =
                        vector_key(self.tenant, self.col, GenerationId(gen), ChunkSlot(slot));
                    out.entry(doc_key.clone()).or_default().add_unopened(
                        key,
                        vector,
                        doc_key.clone(),
                    );
                    continue;
                };
                if record.doc_key == *doc_key {
                    let vector =
                        vector_key(self.tenant, self.col, GenerationId(gen), ChunkSlot(slot));
                    out.entry(doc_key.clone())
                        .or_default()
                        .add(key, vector, &record);
                }
            }
        }
        Ok(out)
    }

    /// Index der abgelösten Generationen; liest nur Generationen, die er noch nicht kennt.
    async fn old_generation_index(&self) -> Result<Arc<OldGenerations>> {
        let id = (self.tenant, self.col);
        let current = self.current_gen().0;
        let known = self
            .erasure
            .old_generations
            .lock()
            .get(&id)
            .cloned()
            .unwrap_or_default();
        if known.upto >= current {
            return Ok(known);
        }
        let mut entries = known.entries.clone();
        for gen in known.upto..current {
            self.scan_generation(GenerationId(gen), |_, slot, record| {
                entries.push((OldGenerations::hash(&record.doc_key), gen, slot.0));
            })
            .await?;
        }
        entries.sort_unstable();
        let index = Arc::new(OldGenerations {
            upto: current,
            entries,
        });
        self.erasure
            .old_generations
            .lock()
            .insert(id, Arc::clone(&index));
        Ok(index)
    }

    /// Liest die Datensätze einer Generation in Seiten zu [`SCAN_PAGE`] mit Cursor.
    pub(super) async fn scan_generation(
        &self,
        gen: GenerationId,
        f: impl FnMut(Bytes, ChunkSlot, ChunkRecord),
    ) -> Result<()> {
        self.scan_generation_from(gen, 0, f).await
    }

    /// Wie [`Self::scan_generation`], aber erst ab Slot `start`.
    pub(super) async fn scan_generation_from(
        &self,
        gen: GenerationId,
        start: u32,
        mut f: impl FnMut(Bytes, ChunkSlot, ChunkRecord),
    ) -> Result<()> {
        self.scan_generation_from_with_revoked(gen, start, |key, slot, scanned| {
            if let ScannedRecord::Decoded(record) = scanned {
                f(key, slot, record);
            }
        })
        .await
    }

    /// Wie [`Self::scan_generation_from`], meldet aber auch gesperrte, retirte oder in
    /// Löschung befindliche Datensätze mit bereits widerrufenem DEK als
    /// [`ScannedRecord::Revoked`] (`B-734`). Aktive Datensätze ohne offenen Löschauftrag
    /// scheitern bei Schlüsselfehlern weiterhin hart (fail-closed).
    async fn scan_generation_from_with_revoked(
        &self,
        gen: GenerationId,
        start: u32,
        mut f: impl FnMut(Bytes, ChunkSlot, ScannedRecord),
    ) -> Result<()> {
        let prefix = record_prefix(self.tenant, self.col, gen);
        let view = self.applier.view(self.tenant, self.col);
        let is_old_gen = view.as_ref().is_some_and(|v| gen < v.gen);
        let open_jobs = self.storage.erasure_kernel().open_jobs();
        // Der Cursor ist ausschließend: Er zeigt auf den letzten schon gelesenen Slot.
        let mut cursor: Option<Bytes> = start
            .checked_sub(1)
            .map(|last| record_key(self.tenant, self.col, gen, ChunkSlot(last)));
        loop {
            let (page, next) = self
                .storage
                .scan_prefix_bounded(&prefix, SCAN_PAGE, cursor.as_deref())
                .await?;
            let mut keys = Vec::with_capacity(page.len());
            let mut values = Vec::with_capacity(page.len());
            for (key, value) in page {
                let slot = key
                    .last_chunk::<4>()
                    .map(|b| ChunkSlot(u32::from_be_bytes(*b)))
                    .ok_or_else(|| {
                        ContextraError::Serialization("Datensatzschlüssel ohne Slot".into())
                    })?;
                keys.push((Bytes::copy_from_slice(&key), slot));
                values.push(Bytes::copy_from_slice(&value));
            }
            let records =
                crate::sealed::decode_records(&self.storage, self.tenant, self.col, values).await?;
            for ((key, slot), record) in keys.into_iter().zip(records) {
                self.count_read();
                let gated = self
                    .erasure_gate
                    .is_blocked(self.tenant, self.col, gen, slot);
                let retired_in_view = view
                    .as_ref()
                    .is_some_and(|v| v.gen == gen && v.vis.is_retired(slot));
                let in_open_job = open_jobs.iter().any(|job| job.scope.keys.contains(&key));
                let revoked_allowed = gated || is_old_gen || retired_in_view || in_open_job;
                match crate::sealed::unless_gated(record, revoked_allowed)? {
                    Some(record) => f(key, slot, ScannedRecord::Decoded(record)),
                    None => {
                        tracing::debug!(
                            tenant = self.tenant.0,
                            col = self.col.0,
                            gen = gen.0,
                            slot = slot.0,
                            gated,
                            is_old_gen,
                            retired_in_view,
                            in_open_job,
                            "Widerrufenen Datensatz beim Generationen-Scan als Revoked eingesammelt"
                        );
                        f(key, slot, ScannedRecord::Revoked);
                    }
                }
            }
            match next {
                Some(c) => cursor = Some(c),
                None => return Ok(()),
            }
        }
    }

    /// Zählt gelesene Datensätze (nur unter `cfg(test)`).
    #[cfg(test)]
    pub(super) fn count_read(&self) {
        self.records_read
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    #[cfg(not(test))]
    pub(super) fn count_read(&self) {}

    /// Nimmt einen Auftrag je Schlüsselmenge an und führt ihn bis zum Zielzustand (`Purged`
    /// oder `CryptoErased`). `target_key` benennt das Ziel im Journal (Dokumentschlüssel oder
    /// Stapel).
    ///
    /// Bei `AwaitLevel::CryptoErased` laufen alle Teilaufträge nur bis `Gated` + `destroy_keys`
    /// (kein `begin_purge`/`seal`/`complete`, kein `DeletionProofV4`). Bei einem Split-Plan
    /// hängen alle Ziel-DEKs am letzten Teilauftrag; `crypto_erased == true` wird erst gemeldet,
    /// nachdem **alle** Teilaufträge `destroy_keys` abgeschlossen haben (`AP5`).
    async fn purge_keys(
        &self,
        target_key: String,
        record_keys: BTreeSet<Bytes>,
        exact_keys: Vec<Bytes>,
        options: &EraseOptions,
        level: AwaitLevel,
        resumed: bool,
    ) -> Result<(Vec<ErasureException>, bool)> {
        let crypto_only = level == AwaitLevel::CryptoErased;
        if crypto_only {
            self.ensure_await_level_supported(level)?;
        }
        // Der Löschpfad darf nicht von der Bereinigungsschwelle des Normalbetriebs abhängen.
        if let Some(view) = self.applier.view(self.tenant, self.col) {
            view.purge_text_now();
        }
        let mut exceptions = Vec::new();
        let documents: Vec<DocKey> = exact_keys
            .iter()
            .filter_map(|key| decode_manifest_key(key).map(|(_, _, doc_key)| doc_key))
            .collect();
        let key_targets: Vec<KeyRevocationTarget> = if self.storage.uses_document_keys() {
            let mut targets = Vec::with_capacity(documents.len());
            for doc_key in &documents {
                targets.push(KeyRevocationTarget {
                    kind: KeyRevocationTarget::KIND_DOCUMENT,
                    id_hash: self
                        .storage
                        .document_key_hash(self.tenant, self.col, doc_key)?,
                });
            }
            targets
        } else {
            Vec::new()
        };
        if crypto_only && key_targets.is_empty() {
            return Err(ContextraError::capability_unsupported(
                "erase.crypto_erased",
                "Kein Dokument-DEK-Ziel für AwaitLevel::CryptoErased vorhanden",
            ));
        }
        let patterns = kernel::scope_patterns(&record_keys, exact_keys);
        #[allow(unused_mut)]
        let mut parts = kernel::split_patterns(patterns);
        // Nur Tests: Teilung erzwingen; echte Grenzen erreicht erst ein sehr großer Plan.
        #[cfg(test)]
        if self.erasure.injected.lock().is_some() {
            parts = parts.concat().into_iter().map(|p| vec![p]).collect();
        }
        let split = parts.len() > 1;
        if split {
            // Vor dem ersten Teilauftrag: Seine Ausnahmen überstehen so einen Abbruch.
            let empty = encode_exceptions(&[])?;
            let mut ops = Vec::with_capacity(documents.len());
            for doc_key in &documents {
                ops.push(StagedOp::KvPut {
                    key: split_key(&self.install_key, self.tenant, self.col, &hex_key(doc_key))?,
                    value: empty.clone(),
                });
            }
            self.commit_kv(ops).await?;
        }
        let total_parts = parts.len();
        let mut crypto_erased = false;
        let mut completed_crypto_parts = 0usize;
        for (part_idx, patterns) in parts.into_iter().enumerate() {
            // Split-Plan-Schutz (`AP5`): DEK-Widerrufsziele hängen ausschließlich am letzten
            // Teilauftrag (mit `dm:` und `erase-intent:`), damit frühere Teilaufträge alle
            // Slots noch vollständig erfassen können.
            let is_last = part_idx.saturating_add(1) == total_parts;
            let part_key_targets: &[KeyRevocationTarget] = if is_last { &key_targets } else { &[] };
            // Code-Beweis (`INV-CUTOVER-1`, B-R2-1): `pin` liefert hier ausschließlich
            // `pin.seq_no()` als eindeutige Eingabe für `erasure_id` und wird sofort gedroppt.
            // An dieser Stelle werden weder Generation noch View noch Datensätze unter `pin` gelesen.
            let pin = self.storage.pin_current();
            let id = kernel::erasure_id(&self.install_key, self.tenant, pin.seq_no(), &patterns)?;
            drop(pin);
            let job = || kernel::NewJob {
                id,
                target: PortEraseTarget::Document {
                    tenant: self.tenant,
                    collection: self.name.as_str().to_string(),
                    key: target_key.clone(),
                },
                patterns: patterns.clone(),
                options,
            };
            #[cfg(test)]
            self.purge_jobs
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            match kernel::accept_job_with_keys(&self.storage, job(), part_key_targets).await {
                Err(ErasureError::Busy { .. }) => {
                    // Alle Plätze belegt: erst Altaufträge beenden, dann einmal neu versuchen.
                    self.drive_open_jobs(None).await?;
                    kernel::accept_job_with_keys(&self.storage, job(), part_key_targets).await?;
                }
                other => other?,
            }
            if crypto_only {
                let key_epoch = kernel::drive_job_until_crypto_erased(&self.storage, id).await?;
                completed_crypto_parts = completed_crypto_parts.saturating_add(1);
                if is_last {
                    crypto_erased = completed_crypto_parts == total_parts
                        && !part_key_targets.is_empty()
                        && key_epoch >= 1
                        && self.storage.supports_crypto_erased();
                }
                #[cfg(test)]
                if let Some(hook) = self.erasure.crash_after_part.lock().take() {
                    hook();
                    return Err(ContextraError::DurabilityOutcomeUnknown {
                        reason: "Test: Abbruch nach dem Teilauftrag".into(),
                    });
                }
            } else {
                let more = kernel::drive_job(&self.storage, id, &self.erasure).await?;
                union_exceptions(&mut exceptions, &more);
                if is_last && self.storage.supports_crypto_erased() {
                    crypto_erased = self
                        .storage
                        .completed_erasures()
                        .await
                        .iter()
                        .any(|done| done.id == id && done.guarantee.crypto_erased);
                }
                #[cfg(test)]
                if let Some(hook) = self.erasure.crash_after_part.lock().take() {
                    hook();
                    return Err(ContextraError::DurabilityOutcomeUnknown {
                        reason: "Test: Abbruch nach dem Teilauftrag".into(),
                    });
                }
                self.finish_completed((!resumed).then_some(id)).await?;
            }
        }
        if crypto_only {
            if !crypto_erased {
                return Err(ContextraError::DurabilityOutcomeUnknown {
                    reason: "Kryptografischer Widerruf (CryptoErased) nicht für alle Teilaufträge bestätigt"
                        .into(),
                });
            }
            return Ok((exceptions, true));
        }
        #[cfg(test)]
        exceptions.extend(self.erasure.injected.lock().take());
        // Jeder Teilauftrag kennt nur seine Ausnahmen; der Beleg trägt alle (`D-222` Nr. 7).
        if split {
            if !exceptions.is_empty() {
                self.amend_receipts(&documents, |receipt| {
                    let known = receipt.exceptions.get_or_insert_with(Vec::new);
                    union_exceptions(known, &exceptions);
                })
                .await?;
            }
            let mut ops = Vec::with_capacity(documents.len());
            for doc_key in &documents {
                ops.push(StagedOp::KvDelete {
                    key: split_key(&self.install_key, self.tenant, self.col, &hex_key(doc_key))?,
                });
            }
            self.commit_kv(ops).await?;
        }
        Ok((exceptions, crypto_erased))
    }
}

/// Ergebnis eines Datensatzes beim Scan einer Generation (`B-734`).
enum ScannedRecord {
    /// Regulär dekodierter Datensatz.
    Decoded(ChunkRecord),
    /// Gesperrter, retirter oder in Löschung befindlicher Datensatz mit bereits
    /// widerrufenem DEK (`ContextraError::Crypto(_)`).
    Revoked,
}

/// Ergebnis eines Scans nach retirten Datensätzen samt Schlüsseln bereits widerrufener
/// Datensätze (`B-734`).
#[derive(Default)]
struct RetiredScan {
    by_doc: BTreeMap<DocKey, DocRecords>,
    revoked_keys: BTreeSet<Bytes>,
}

/// Derselbe Fehler für ein weiteres Dokument im selben Auftrag (`ContextraError` ist nicht
/// `Clone`). Die Klasse bleibt „Ausgang offen“, der Grund steht im Text.
fn repeat_error(e: &ContextraError) -> ContextraError {
    ContextraError::DurabilityOutcomeUnknown {
        reason: e.to_string().into(),
    }
}

/// Test-Hook zwischen `source_record` und `pin_current` in `current_records_except` (`B-R2-1`).
#[cfg(test)]
pub(super) mod current_records_hook {
    use std::cell::RefCell;

    type Hook = Box<dyn FnOnce()>;

    thread_local! {
        static HOOK: RefCell<Option<Hook>> = const { RefCell::new(None) };
    }

    pub(in crate::collection) fn set(f: impl FnOnce() + 'static) {
        HOOK.with(|h| *h.borrow_mut() = Some(Box::new(f)));
    }

    pub(super) fn fire() {
        let hook = HOOK.with(|h| h.borrow_mut().take());
        if let Some(f) = hook {
            f();
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod a11_tests {
    use super::*;
    use crate::{Engine, EngineConfig};
    use contextra_store::LsmConfig;
    use contextra_types::{CollectionName, TenantId};

    /// `#A11`: `NotFound`-Fehler beim Löschen enthalten weder Klartext-`DocKey` noch dessen
    /// `Debug`-Ausgabe (einschließlich Längenangabe).
    #[tokio::test]
    async fn a11_erase_not_found_error_leaks_no_plaintext_doc_key() {
        let dir = tempfile::tempdir().unwrap();
        let engine = Engine::open(EngineConfig::new(LsmConfig {
            path: dir.path().to_path_buf(),
            ..LsmConfig::default()
        }))
        .await
        .unwrap();
        let col_name = CollectionName::try_new("default").unwrap();
        let col = engine
            .create_collection(TenantId::SYSTEM, col_name, 0, &[])
            .await
            .unwrap();

        let canary = "a11-geheim-kanarie-pii-9941";
        let doc_key = DocKey::try_new(canary.as_bytes().to_vec()).unwrap();
        let err = col
            .erase_with_marks(doc_key.clone(), AwaitLevel::Purged)
            .await
            .expect_err("unbekanntes Dokument muss NotFound liefern");

        assert!(
            matches!(&err, ContextraError::NotFound(msg) if msg.as_ref() == "document not found"),
            "unerwarteter Fehler: {err:?}"
        );
        let rendered = err.to_string();
        assert!(
            !rendered.contains(canary),
            "Fehlertext darf Klartext-DocKey nicht enthalten: {rendered}"
        );
        assert!(
            !rendered.contains(&format!("{doc_key:?}")),
            "Fehlertext darf DocKey-Debug nicht enthalten: {rendered}"
        );
        engine.close().await.unwrap();
    }
}
