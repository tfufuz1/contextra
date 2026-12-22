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
use contextra_ports::{CommitRequest, StagedOp, StorageEngine};
use contextra_store::record::{
    manifest_key, record_key, record_prefix, ChunkRecord, DocumentManifest,
};
use contextra_types::{
    AwaitLevel, ChunkSlot, ContextraError, DocKey, EraseTarget as PortEraseTarget, GenerationId,
    Result, TxId,
};

use super::{hex_key, CollectionHandle};
use crate::commit::prepare::prepare_delete;
use crate::erasure::{kernel, BatchEraseItem, EraseOutcome, EraseStage};

/// Längste und kürzeste Inhaltsmarke in Bytes für den blockweisen Plattenscan.
const MARK_MAX: usize = 64;
const MARK_MIN: usize = 8;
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
        let (items, marks) = self.erase_batch_impl(vec![doc_key], level).await?;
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
        let (items, _) = self.erase_batch_with_marks(doc_keys, level).await?;
        Ok(items)
    }

    /// Wie [`Self::erase_batch`], zusätzlich mit den Marken aller gelöschten Texte.
    pub async fn erase_batch_with_marks(
        &self,
        doc_keys: Vec<DocKey>,
        level: AwaitLevel,
    ) -> Result<(Vec<BatchEraseItem>, ErasureMarks)> {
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
        self.erase_batch_impl(doc_keys, level).await
    }

    async fn erase_batch_impl(
        &self,
        doc_keys: Vec<DocKey>,
        level: AwaitLevel,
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
        let manifests = self.retire_documents(&docs, level).await?;

        // Nach erfolgreichem Retire (oder falls bereits weich gelöscht) alle Datensätze lesen:
        // Kein neues upsert kann mehr in diesen Löschvorgang fallen (`A1b`). Aktuelle
        // Generation über den Quellendatensatz, ältere durch einen Scan (`B-703`).
        let mut older = self.older_generations(Some(&seen)).await?;
        let mut marks = ErasureMarks::default();
        let mut items = Vec::with_capacity(docs.len());
        let mut record_keys = BTreeSet::new();
        let mut manifest_keys = Vec::new();
        let mut to_mark = Vec::new();
        for (doc_key, manifest) in docs.into_iter().zip(manifests) {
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
            let source_slots = self.add_source_slots(&doc_key, &mut records.keys).await?;
            if manifest.is_none() && records.keys.is_empty() {
                items.push(BatchEraseItem {
                    outcome: Err(ContextraError::NotFound(format!("{doc_key:?}").into())),
                    doc_key,
                });
                continue;
            }
            if manifest.is_none() && level != AwaitLevel::Accepted {
                self.erasure_gate.block_slots(
                    self.tenant,
                    self.col,
                    self.current_gen(),
                    &source_slots,
                );
            }
            let affected_slots = match level {
                AwaitLevel::Purged => records.keys.len(),
                AwaitLevel::Accepted | AwaitLevel::Gated => {
                    manifest.as_ref().map_or(0, |m| m.chunk_slots.len())
                }
            };
            marks.extend(records.marks);
            if level == AwaitLevel::Purged {
                record_keys.extend(records.keys);
                manifest_keys.push(manifest_key(self.tenant, self.col, &doc_key));
                to_mark.push(items.len());
            }
            let stage = match level {
                AwaitLevel::Accepted => EraseStage::Retired,
                AwaitLevel::Gated => EraseStage::Gated,
                AwaitLevel::Purged => EraseStage::Purged,
            };
            items.push(BatchEraseItem {
                doc_key,
                outcome: Ok(EraseOutcome {
                    stage,
                    affected_slots,
                }),
            });
        }

        if !to_mark.is_empty() {
            let target_key = match items.as_slice() {
                [only] => hex_key(&only.doc_key),
                _ => format!("batch:{}", items.len()),
            };
            self.purge_keys(target_key, record_keys, manifest_keys)
                .await?;
            for index in to_mark {
                if let Some(item) = items.get_mut(index) {
                    // Fehler werden gemeldet; ein erneutes `erase` ist gefahrlos.
                    if let Err(e) = self
                        .storage
                        .mark_source_purged(self.tenant, self.col, &item.doc_key)
                        .await
                    {
                        item.outcome = Err(e);
                    }
                }
            }
        }
        Ok((items, marks))
    }

    /// Retired die lebenden Dokumente in begrenzten atomaren Commits und liefert je Dokument
    /// das Manifest, das dabei entfernt wurde (`None`: es gab keines).
    async fn retire_documents(
        &self,
        docs: &[DocKey],
        level: AwaitLevel,
    ) -> Result<Vec<Option<DocumentManifest>>> {
        let mut manifests = Vec::with_capacity(docs.len());
        let mut ops = Vec::new();
        let mut slots = Vec::new();
        for doc_key in docs {
            let manifest = self.read_existing_manifest_under_pin(doc_key).await?;
            if let Some(manifest) = &manifest {
                let live = self.without_retired(manifest.clone());
                let CommitRequest::SubmitBatch { ops: doc_ops } = prepare_delete(
                    self.tenant,
                    self.col,
                    self.current_gen(),
                    doc_key.clone(),
                    &live,
                ) else {
                    return Err(ContextraError::Internal(
                        "prepare_delete lieferte unerwarteten CommitRequest".into(),
                    ));
                };
                if !ops.is_empty()
                    && ops.len().saturating_add(doc_ops.len()) > RETIRE_OPS_PER_COMMIT
                {
                    self.commit_retire_group(&mut ops, &mut slots, level)
                        .await?;
                }
                ops.extend(doc_ops);
                slots.extend_from_slice(&manifest.chunk_slots);
            }
            manifests.push(manifest);
        }
        if !ops.is_empty() {
            self.commit_retire_group(&mut ops, &mut slots, level)
                .await?;
        }
        Ok(manifests)
    }

    async fn commit_retire_group(
        &self,
        ops: &mut Vec<StagedOp>,
        slots: &mut Vec<ChunkSlot>,
        level: AwaitLevel,
    ) -> Result<()> {
        let request = CommitRequest::SubmitBatch {
            ops: std::mem::take(ops),
        };
        self.commit_erase_retire(request, slots, 0, level).await?;
        slots.clear();
        Ok(())
    }

    /// Ergänzt die Schlüssel aller Slots des Quellendatensatzes und liefert diese Slots.
    async fn add_source_slots(
        &self,
        doc_key: &DocKey,
        keys: &mut BTreeSet<Bytes>,
    ) -> Result<Vec<ChunkSlot>> {
        let Some(source) = self
            .storage
            .source_record(self.tenant, self.col, doc_key)
            .await?
        else {
            return Ok(Vec::new());
        };
        keys.extend(source.slots.iter().map(|&slot| {
            Bytes::copy_from_slice(&record_key(self.tenant, self.col, source.gen, slot))
        }));
        Ok(source.slots)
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
        let mut documents = documents.into_iter().peekable();
        while documents.peek().is_some() {
            let chunk: Vec<(DocKey, DocRecords)> =
                documents.by_ref().take(MAX_ERASE_BATCH_DOCS).collect();
            // Exklusive Guards, danach erst die Manifeste lesen (`B-706`).
            let _docs = self
                .doc_locks
                .purge_many(self.tenant, self.col, chunk.iter().map(|(k, _)| k))
                .await;
            let mut record_keys = BTreeSet::new();
            let mut manifest_keys = Vec::new();
            let mut gone = Vec::new();
            for (doc_key, mut recs) in chunk {
                let has_manifest = self
                    .read_existing_manifest_under_pin(&doc_key)
                    .await?
                    .is_some();
                if !has_manifest {
                    // Das Dokument kann nach dem Scan gelöscht worden sein: seine aktuellen
                    // Datensätze gehören dazu.
                    let known = recs.keys.clone();
                    recs.absorb(self.current_records_except(&doc_key, &known).await?);
                    manifest_keys.push(manifest_key(self.tenant, self.col, &doc_key));
                    gone.push(doc_key);
                }
                outcome.affected_slots = outcome.affected_slots.saturating_add(recs.keys.len());
                marks.extend(recs.marks);
                record_keys.extend(recs.keys);
            }
            self.purge_keys("retired".to_string(), record_keys, manifest_keys)
                .await?;
            for doc_key in gone {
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

    /// Führt den Löschkern für die Datensatz- und Manifestschlüssel aus. `target_key` benennt
    /// das Ziel im Journal (Dokumentschlüssel oder Stapel).
    async fn purge_keys(
        &self,
        target_key: String,
        record_keys: BTreeSet<Bytes>,
        manifest_keys: Vec<Bytes>,
    ) -> Result<()> {
        // Der Löschpfad darf nicht von der Bereinigungsschwelle des Normalbetriebs abhängen.
        if let Some(view) = self.applier.view(self.tenant, self.col) {
            view.purge_text_now();
        }
        let patterns = kernel::scope_patterns(&record_keys, manifest_keys);
        for job in kernel::split_patterns(patterns) {
            let target = PortEraseTarget::Document {
                tenant: self.tenant,
                collection: self.name.as_str().to_string(),
                key: target_key.clone(),
            };
            // Code-Beweis (`INV-CUTOVER-1`, B-R2-1): `pin` liefert hier ausschließlich
            // `pin.seq_no()` als eindeutige Eingabe für `erasure_id` und wird sofort gedroppt.
            // An dieser Stelle werden weder Generation noch View noch Datensätze unter `pin` gelesen.
            let pin = self.storage.pin_current();
            let id = kernel::erasure_id(self.tenant, pin.seq_no(), &job);
            drop(pin);
            #[cfg(test)]
            self.purge_jobs
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            kernel::purge_job(&self.storage, id, self.tenant, target, job).await?;
        }
        Ok(())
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
