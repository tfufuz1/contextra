//! # Modul: collection::purge
//!
//! **Zweck:** Physische Löschung retirter Datensätze (`D-158`, PS §6.4) sowie opake
//! Inhaltsmarken [`ErasureMarks`] für die Plattenscan-Prüfung (`SPEC-HO A1a`, `A1b`).
//!
//! `Retire` lässt den Datensatz im Store stehen; er trägt seinen Dokumentschlüssel. Deshalb
//! findet der Präfix-Scan auch weich gelöschte und überschriebene Fassungen, ohne dass ein
//! eigener Quellendatensatz nötig wäre.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::io::Read;
use std::path::{Path, PathBuf};

use bytes::Bytes;
use contextra_ports::StorageEngine;
use contextra_store::record::{manifest_key, record_key, record_prefix, ChunkRecord};
use contextra_types::{
    AwaitLevel, ChunkSlot, ContextraError, DocKey, EraseTarget as PortEraseTarget, GenerationId,
    Result, TxId,
};

use super::{hex_key, CollectionHandle};
use crate::erasure::{kernel, EraseOutcome, EraseStage};

/// Längste und kürzeste Inhaltsmarke in Bytes für den blockweisen Plattenscan.
const MARK_MAX: usize = 64;
const MARK_MIN: usize = 8;
const SCAN_BLOCK_BYTES: usize = 1 << 20;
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
    fn push_text(&mut self, text: &str) {
        if text.is_empty() {
            self.empty_count = self.empty_count.saturating_add(1);
            return;
        }
        if text.len() < MARK_MIN {
            self.short_needles.insert(text.as_bytes().to_vec());
            return;
        }
        let mut start = text.len().saturating_sub(MARK_MAX);
        while !text.is_char_boundary(start) {
            start = start.saturating_add(1);
        }
        if let Some(slice) = text.as_bytes().get(start..) {
            if slice.len() >= MARK_MIN {
                self.long_needles.insert(slice.to_vec());
            } else {
                self.short_needles.insert(text.as_bytes().to_vec());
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
    pub fn extend(&mut self, other: Self) {
        self.long_needles.extend(other.long_needles);
        self.short_needles.extend(other.short_needles);
        self.empty_count = self.empty_count.saturating_add(other.empty_count);
    }

    /// Durchsucht alle Dateien unter `root` nach den Marken und liefert
    /// `(files_scanned, bytes_scanned, occurrences)`.
    ///
    /// # Errors
    /// I/O-Fehler beim Lesen des Datenverzeichnisses.
    pub fn scan_dir(&self, root: &Path) -> Result<(usize, u64, usize)> {
        if self.is_empty() {
            return Ok((0, 0, 0));
        }
        let mut index: BTreeMap<&[u8], Vec<&[u8]>> = BTreeMap::new();
        for mark in &self.long_needles {
            if let Some(head) = mark.get(..MARK_MIN) {
                index.entry(head).or_default().push(mark.as_slice());
            }
        }
        let (mut files, mut total_bytes, mut found) = (0usize, 0u64, 0usize);
        let mut open: Vec<PathBuf> = vec![root.to_path_buf()];
        while let Some(dir) = open.pop() {
            for entry in std::fs::read_dir(&dir)? {
                let entry = entry?;
                if entry.file_type()?.is_dir() {
                    open.push(entry.path());
                    continue;
                }
                let (hits, bytes) = scan_file(&entry.path(), &index, &self.short_needles)?;
                found = found.saturating_add(hits);
                total_bytes = total_bytes.saturating_add(bytes);
                files = files.saturating_add(1);
            }
        }
        Ok((files, total_bytes, found))
    }
}

fn scan_file(
    path: &Path,
    index: &BTreeMap<&[u8], Vec<&[u8]>>,
    short_needles: &BTreeSet<Vec<u8>>,
) -> Result<(usize, u64)> {
    let mut file = std::fs::File::open(path)?;
    let mut buffer = Vec::with_capacity(SCAN_BLOCK_BYTES + MARK_MAX);
    let mut found = 0usize;
    let mut total_bytes = 0u64;
    loop {
        let read = (&mut file)
            .take(SCAN_BLOCK_BYTES as u64)
            .read_to_end(&mut buffer)?;
        total_bytes = total_bytes.saturating_add(read as u64);
        let last = read == 0;
        let end = if last {
            buffer.len()
        } else {
            buffer.len().saturating_sub(MARK_MAX - 1)
        };
        for start in 0..end {
            let Some(rest) = buffer.get(start..) else {
                break;
            };
            if let Some(candidates) = rest.get(..MARK_MIN).and_then(|head| index.get(head)) {
                found =
                    found.saturating_add(candidates.iter().filter(|m| rest.starts_with(m)).count());
            }
            for needle in short_needles {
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

/// Schlüssel und opake Marken der Datensätze eines Dokuments (`B-703`). Keine Texte.
#[derive(Default)]
pub(super) struct DocRecords {
    pub(super) keys: BTreeSet<Bytes>,
    pub(super) marks: ErasureMarks,
}

impl DocRecords {
    /// Nimmt einen Datensatz auf; ein schon bekannter Schlüssel zählt nicht doppelt.
    fn add(&mut self, key: Bytes, text: &str) {
        if self.keys.insert(key) {
            self.marks.push_text(text);
        }
    }

    fn absorb(&mut self, other: Self) {
        self.keys.extend(other.keys);
        self.marks.extend(other.marks);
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
                marks.extend(self.current_records(key).await?.marks);
                for (_, recs) in self.older_generations(Some(&want)).await? {
                    marks.extend(recs.marks);
                }
            }
            None => {
                for (_, recs) in self.retired_current_records().await? {
                    marks.extend(recs.marks);
                }
                for (_, recs) in self.older_generations(None).await? {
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
        self.erase_document_impl(doc_key, level).await
    }

    pub(super) async fn erase_document_impl(
        &self,
        doc_key: DocKey,
        level: AwaitLevel,
    ) -> Result<(EraseOutcome, ErasureMarks)> {
        // Exklusiver Guard als erste Anweisung, bis zum Ende (`B-706`, `D-197`).
        let _doc = self.doc_locks.purge(self.tenant, self.col, &doc_key).await;
        let manifest = self.read_existing_manifest_under_pin(&doc_key).await?;
        if let Some(manifest) = &manifest {
            let slots = manifest.chunk_slots.clone();
            let live = self.without_retired(manifest.clone());
            let request = crate::commit::prepare::prepare_delete(
                self.tenant,
                self.col,
                self.current_gen(),
                doc_key.clone(),
                &live,
            );
            self.commit_erase_retire(request, &slots, manifest.version.saturating_add(1), level)
                .await?;
        }

        // Nach erfolgreichem Retire (oder falls bereits weich gelöscht) alle Datensätze des
        // Dokuments lesen: kein neues upsert kann mehr in diesen Löschvorgang fallen (`A1b`).
        // Aktuelle Generation über den Quellendatensatz, ältere durch Scan (`B-703`).
        let mut records = self.current_records(&doc_key).await?;
        let want = BTreeSet::from([doc_key.clone()]);
        if let Some(older) = self.older_generations(Some(&want)).await?.remove(&doc_key) {
            records.absorb(older);
        }
        if manifest.is_none() && records.keys.is_empty() {
            return Err(ContextraError::NotFound(format!("{doc_key:?}").into()));
        }

        let affected_slots = match level {
            AwaitLevel::Purged => records.keys.len(),
            AwaitLevel::Accepted | AwaitLevel::Gated => {
                manifest.as_ref().map_or(0, |m| m.chunk_slots.len())
            }
        };
        let marks = records.marks;
        let stage = match level {
            AwaitLevel::Accepted => EraseStage::Retired,
            AwaitLevel::Gated => EraseStage::Gated,
            AwaitLevel::Purged => {
                let mut keys: Vec<_> = records.keys.into_iter().collect();
                keys.push(manifest_key(self.tenant, self.col, &doc_key));
                let stage = self.purge_keys(&doc_key, keys).await?;
                if stage == EraseStage::Purged {
                    // Fehler werden zurückgegeben; ein erneutes `erase` ist gefahrlos.
                    self.storage
                        .mark_source_purged(self.tenant, self.col, &doc_key)
                        .await?;
                }
                stage
            }
        };
        Ok((
            EraseOutcome {
                stage,
                affected_slots,
            },
            marks,
        ))
    }

    /// Entfernt alle retirten Datensätze physisch: weich gelöschte Dokumente samt ihren
    /// Manifest-Spuren und überschriebene Fassungen lebender Dokumente.
    pub async fn purge_retired(&self) -> Result<EraseOutcome> {
        let (outcome, _) = self.purge_retired_with_marks().await?;
        Ok(outcome)
    }

    /// Entfernt alle retirten Datensätze physisch und liefert die zugehörigen [`ErasureMarks`]
    /// aus demselben Scan (`SPEC-HO A1b`, H1).
    pub async fn purge_retired_with_marks(&self) -> Result<(EraseOutcome, ErasureMarks)> {
        self.ensure_open()?;
        let mut documents = self.retired_current_records().await?;
        for (doc_key, recs) in self.older_generations(None).await? {
            documents.entry(doc_key).or_default().absorb(recs);
        }

        let mut marks = ErasureMarks::default();
        let mut outcome = EraseOutcome {
            stage: EraseStage::Purged,
            affected_slots: 0,
        };
        for (doc_key, mut recs) in documents {
            // Je Dokument ein exklusiver Guard, danach erst das Manifest lesen (`B-706`).
            // Es gilt nie zugleich ein zweiter Guard.
            let _doc = self.doc_locks.purge(self.tenant, self.col, &doc_key).await;
            let has_manifest = self
                .read_existing_manifest_under_pin(&doc_key)
                .await?
                .is_some();
            if !has_manifest {
                // Das Dokument kann nach dem Scan gelöscht worden sein: seine aktuellen
                // Datensätze gehören dazu.
                let known = recs.keys.clone();
                recs.absorb(self.current_records_except(&doc_key, &known).await?);
            }
            outcome.affected_slots = outcome.affected_slots.saturating_add(recs.keys.len());
            marks.extend(recs.marks);
            let mut keys: Vec<Bytes> = recs.keys.into_iter().collect();
            if !has_manifest {
                keys.push(manifest_key(self.tenant, self.col, &doc_key));
            }
            let stage = self.purge_keys(&doc_key, keys).await?;
            if stage == EraseStage::Purging {
                outcome.stage = EraseStage::Purging;
            } else if !has_manifest {
                self.storage
                    .mark_source_purged(self.tenant, self.col, &doc_key)
                    .await?;
            }
        }
        Ok((outcome, marks))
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
        let Some(source) = self
            .storage
            .source_record(self.tenant, self.col, doc_key)
            .await?
        else {
            return Ok(out);
        };
        #[cfg(test)]
        current_records_hook::fire();
        // `source.gen` stammt aus dem zuvor gelesenen `source_record` (nicht `current_gen()`),
        // sodass ein paralleler Cutover hier nie eine alte `CommitSeq` mit einer neuen
        // Generation paart. Der folgende Test `cutover_zwischen_source_record_und_pin_in_current_records_konsistent`
        // belegt, dass ein Cutover zwischen `source_record` und `pin_current` keine Datensätze verliert.
        let pin = self.storage.pin_current();
        let seq = pin.seq_no();
        for slot in source.slots {
            // Generation aus dem Quellendatensatz, nicht die aktuelle.
            let key = Bytes::copy_from_slice(&record_key(self.tenant, self.col, source.gen, slot));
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
            out.add(key, &ChunkRecord::decode(&raw)?.text);
        }
        Ok(out)
    }

    /// Retirte Datensätze der aktuellen Generation, seitenweise gelesen, je Dokument.
    async fn retired_current_records(&self) -> Result<BTreeMap<DocKey, DocRecords>> {
        // Sicht einmal holen: Generation und Sichtbarkeit stammen aus derselben Sicht.
        let view = self.applier.view(self.tenant, self.col);
        let gen = view.as_ref().map_or(GenerationId(0), |v| v.gen);
        let mut out: BTreeMap<DocKey, DocRecords> = BTreeMap::new();
        self.scan_generation(gen, |key, slot, record| {
            let retired = view.as_ref().is_some_and(|v| v.vis.is_retired(slot));
            if retired {
                out.entry(record.doc_key)
                    .or_default()
                    .add(key, &record.text);
            }
        })
        .await?;
        Ok(out)
    }

    /// Datensätze aller Generationen vor der aktuellen (`B-703`). Nach einer Verdichtung kennt
    /// der Katalog deren Slots nicht mehr; sie werden deshalb immer durchsucht. `None` heißt:
    /// alle Dokumente.
    pub(super) async fn older_generations(
        &self,
        want: Option<&BTreeSet<DocKey>>,
    ) -> Result<BTreeMap<DocKey, DocRecords>> {
        let mut out: BTreeMap<DocKey, DocRecords> = BTreeMap::new();
        for gen in 0..self.current_gen().0 {
            self.scan_generation(GenerationId(gen), |key, _slot, record| {
                if want.is_none_or(|w| w.contains(&record.doc_key)) {
                    out.entry(record.doc_key)
                        .or_default()
                        .add(key, &record.text);
                }
            })
            .await?;
        }
        Ok(out)
    }

    /// Liest die Datensätze einer Generation in Seiten zu [`SCAN_PAGE`] mit Cursor.
    pub(super) async fn scan_generation(
        &self,
        gen: GenerationId,
        mut f: impl FnMut(Bytes, ChunkSlot, ChunkRecord),
    ) -> Result<()> {
        let prefix = record_prefix(self.tenant, self.col, gen);
        let mut cursor: Option<Bytes> = None;
        loop {
            let (page, next) = self
                .storage
                .scan_prefix_bounded(&prefix, SCAN_PAGE, cursor.as_deref())
                .await?;
            for (key, value) in page {
                let slot = key
                    .last_chunk::<4>()
                    .map(|b| ChunkSlot(u32::from_be_bytes(*b)))
                    .ok_or_else(|| {
                        ContextraError::Serialization("Datensatzschlüssel ohne Slot".into())
                    })?;
                self.count_read();
                f(
                    Bytes::copy_from_slice(&key),
                    slot,
                    ChunkRecord::decode(&value)?,
                );
            }
            match next {
                Some(c) => cursor = Some(c),
                None => return Ok(()),
            }
        }
    }

    /// Zählt gelesene Datensätze (nur unter `cfg(test)`).
    #[cfg(test)]
    fn count_read(&self) {
        self.records_read
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    #[cfg(not(test))]
    fn count_read(&self) {}

    /// Führt den Löschkern für `keys` eines Dokuments aus.
    pub(super) async fn purge_keys(
        &self,
        doc_key: &DocKey,
        keys: Vec<Bytes>,
    ) -> Result<EraseStage> {
        let target = PortEraseTarget::Document {
            tenant: self.tenant,
            collection: self.name.as_str().to_string(),
            key: hex_key(doc_key),
        };
        // Der Löschpfad darf nicht von der Bereinigungsschwelle des Normalbetriebs abhängen.
        if let Some(view) = self.applier.view(self.tenant, self.col) {
            view.purge_text_now();
        }
        // Code-Beweis (`INV-CUTOVER-1`, B-R2-1): `pin` liefert hier ausschließlich
        // `pin.seq_no()` als eindeutige Eingabe für `erasure_id` und wird sofort gedroppt.
        // An dieser Stelle werden weder Generation noch View noch Datensätze unter `pin` gelesen.
        let pin = self.storage.pin_current();
        let id = kernel::erasure_id(self.tenant, pin.seq_no(), &keys);
        drop(pin);
        kernel::purge_document(&self.storage, id, self.tenant, target, keys).await?;
        Ok(EraseStage::Purged)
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
