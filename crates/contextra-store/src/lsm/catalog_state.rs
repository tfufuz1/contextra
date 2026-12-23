//! Ein Zustandsautomat für Katalog, Fingerprints, Dokument-Versionen und Slots
//! (ST-05, ST-07, ST-09, ST-27; Zielentwurf B).
//!
//! [`CatalogState::apply_batch`] ist die einzige Mutation. Der WAL-Writer-Aktor nutzt sie über
//! eine [`CatalogTxn`] bei der Zulassung, die Recovery beim Replay. Damit ist der Live-Zustand
//! nach Konstruktion gleich dem Replay-Zustand. Eine Transaktion wird ganz oder gar nicht
//! übernommen: Scheitert eine Operation, rollt `Drop` alle vorherigen zurück.

use super::catalog_kv::{CatalogRow, ChangedRow, CollectionRow};
use crate::catalog_key::CatalogKey;
use crate::record::{
    catalog_key, decode_catalog_key, decode_manifest_key, decode_record_key, manifest_key,
};
use bytes::Bytes;
use contextra_ports::WalOp;
use contextra_types::{
    CatalogColId, ChunkSlot, CollectionName, CommitSeq, ContextraError, DocKey, GenerationId,
    Result, TenantId,
};
use std::collections::{BTreeMap, BTreeSet};

type ColKey = (TenantId, CatalogColId);
type DocMapKey = (TenantId, CatalogColId, DocKey);
type SlotKey = (TenantId, CatalogColId, ChunkSlot);

/// Zustand einer Collection in ihrer aktiven Generation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ColMeta {
    pub generation: GenerationId,
    pub next_slot: u32,
    /// Gebundener Embedding-Fingerprint `(dim, bytes)`.
    pub fingerprint: Option<(u32, Vec<u8>)>,
    /// Höchste Version aller je ausgeblendeten Quellen (`D-222` Nr. 2). Neue Dokumente beginnen
    /// darüber; sonst kehrte nach der Bereinigung eine gelöschte Version zurück (ABA, `D-83`),
    /// ohne dass der Katalog dafür Dokumentschlüssel behalten müsste.
    ///
    /// Steigt beim Ausblenden, nicht erst bei der Bereinigung: So ändert nur ein Commit die
    /// Collection-Zeile, und zu einer Sequenz gibt es nie zwei Fassungen (`B-585`).
    pub version_floor: u64,
}

impl Default for ColMeta {
    fn default() -> Self {
        Self {
            generation: GenerationId::INITIAL,
            next_slot: 0,
            fingerprint: None,
            version_floor: 0,
        }
    }
}

/// Lebenszustand einer Quelle (Dokument) im Tombstone-Manifest (`D-158`, `B-20`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SourceState {
    /// Manifest vorhanden, Chunks sichtbar.
    Active,
    /// Per `delete` weich gelöscht: Manifest weg, Slots noch physisch vorhanden.
    Retired,
    /// Physisch entfernt (`erase(…, Purged)`) oder nie vorhanden.
    #[default]
    Purged,
}

impl SourceState {
    fn to_byte(self) -> u8 {
        match self {
            Self::Active => 0,
            Self::Retired => 1,
            Self::Purged => 2,
        }
    }

    fn from_byte(b: u8) -> Result<Self> {
        match b {
            0 => Ok(Self::Active),
            1 => Ok(Self::Retired),
            2 => Ok(Self::Purged),
            _ => Err(ContextraError::Serialization(
                "actor_state: unbekannter Quellenzustand".into(),
            )),
        }
    }
}

/// Stand einer Quelle: Zustand, letzte vergebene Version (zählt auch nach einem Delete weiter,
/// ABA-Schutz `D-83`) sowie alle Slots, die die Quelle seit dem letzten `Purged` in `gen` belegt
/// hat. Damit findet `erase` auch nach `delete` alle Reste (`D-158`, `B-20`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocState {
    pub state: SourceState,
    pub version: u64,
    pub gen: GenerationId,
    pub slots: BTreeSet<ChunkSlot>,
}

impl Default for DocState {
    fn default() -> Self {
        Self {
            state: SourceState::Purged,
            version: 0,
            gen: GenerationId::INITIAL,
            slots: BTreeSet::new(),
        }
    }
}

impl DocState {
    /// `true`, solange das Manifest existiert.
    pub fn present(&self) -> bool {
        self.state == SourceState::Active
    }
}

/// Öffentliche Sicht auf den Quellendatensatz (`B-20`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceRecord {
    /// Lebenszustand.
    pub state: SourceState,
    /// Letzte vergebene Manifestversion.
    pub version: u64,
    /// Generation, in der die Slots liegen.
    pub gen: GenerationId,
    /// Alle seit dem letzten `Purged` belegten Slots (aufsteigend).
    pub slots: Vec<ChunkSlot>,
}

impl From<DocState> for SourceRecord {
    fn from(d: DocState) -> Self {
        Self {
            state: d.state,
            version: d.version,
            gen: d.gen,
            slots: d.slots.into_iter().collect(),
        }
    }
}

/// Liest Generation, Slots und Version eines Manifests, sofern es ein kodiertes `DocumentManifest` ist.
///
/// Opake Nutzlasten (ohne Versionsbyte) tragen keine Slots; ein Manifest mit Versionsbyte muss
/// strikt dekodierbar sein, sonst scheitert der Commit.
fn manifest_fields(bytes: &[u8]) -> Result<Option<(GenerationId, Vec<ChunkSlot>, u64)>> {
    if bytes.first() != Some(&crate::record::DOC_MANIFEST_VERSION) {
        return Ok(None);
    }
    let m = crate::record::DocumentManifest::decode(bytes)?;
    Ok(Some((m.gen, m.chunk_slots, m.version)))
}

/// Systemschlüssel einer Collection außerhalb von Record und Manifest.
enum ColMetaKey {
    Fingerprint,
    Generation,
}

/// Dekodiert `t:{tenant}:c:{col}:fp` bzw. `:gen`.
fn decode_col_meta_key(key: &[u8]) -> Option<(ColKey, ColMetaKey)> {
    let Ok(s) = std::str::from_utf8(key) else {
        return None;
    };
    let (t, rest) = s.strip_prefix("t:")?.split_once(":c:")?;
    let (c, kind) = if let Some(c) = rest.strip_suffix(":fp") {
        (c, ColMetaKey::Fingerprint)
    } else {
        (rest.strip_suffix(":gen")?, ColMetaKey::Generation)
    };
    match (t.parse::<u64>(), c.parse::<u32>()) {
        (Ok(t), Ok(c)) => Some(((TenantId(t), CatalogColId(c)), kind)),
        _ => None,
    }
}

/// Schlüssel des gebundenen Fingerprints einer Collection.
pub(crate) fn fingerprint_key(tenant: TenantId, col: CatalogColId) -> Bytes {
    Bytes::from(format!("t:{}:c:{}:fp", tenant.as_u64(), col.as_u32()).into_bytes())
}

/// Datensätze und Retires gelten nur in der aktuellen Generation (ST-10).
fn require_current_gen(meta: &ColMeta, gen: GenerationId) -> Result<()> {
    if gen == meta.generation {
        return Ok(());
    }
    Err(ContextraError::invalid_input(format!(
        "slot op for generation {} but collection is at {}",
        gen.as_u64(),
        meta.generation.as_u64()
    )))
}

/// Schlüssel der aktiven Generation; Wert `gen_le64 || next_slot_le32` (ST-09).
pub(crate) fn generation_key(tenant: TenantId, col: CatalogColId) -> Bytes {
    Bytes::from(format!("t:{}:c:{}:gen", tenant.as_u64(), col.as_u32()).into_bytes())
}

/// Wert zu [`generation_key`].
pub(crate) fn generation_value(generation: GenerationId, next_slot: u32) -> Bytes {
    let mut v = Vec::with_capacity(12);
    v.extend_from_slice(&generation.as_u64().to_le_bytes());
    v.extend_from_slice(&next_slot.to_le_bytes());
    Bytes::from(v)
}

/// `true`, wenn der Schlüssel dem Store gehört (Katalog, Record, Manifest, `:fp`, `:gen`).
/// Rohe `KvPut`/`KvDelete` darauf sind verboten (ST-04); die Prüfung nutzt dieselben
/// Decoder wie [`CatalogState::apply`].
pub(crate) fn is_system_key(key: &[u8]) -> bool {
    crate::catalog_key::is_reserved(key)
        || decode_catalog_key(key).is_some()
        || decode_record_key(key).is_some()
        || decode_manifest_key(key).is_some()
        || decode_col_meta_key(key).is_some()
}

fn not_found(tenant: TenantId, col: CatalogColId) -> ContextraError {
    ContextraError::NotFound(
        format!(
            "collection t:{}:c:{} does not exist",
            tenant.as_u64(),
            col.as_u32()
        )
        .into(),
    )
}

fn bad_value(what: &str) -> ContextraError {
    ContextraError::Serialization(format!("invalid {what} value").into())
}

/// Katalogzustand des Aktors.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CatalogState {
    names: BTreeMap<(TenantId, CollectionName), CatalogColId>,
    cols: BTreeMap<ColKey, ColMeta>,
    docs: BTreeMap<DocMapKey, DocState>,
    /// Retirete Slots der aktiven Generation; ein Generationswechsel leert sie.
    retired: BTreeSet<SlotKey>,
    /// Abgeleitet aus `names`: nächste freie `CatalogColId` je Mandant.
    next_col_ids: BTreeMap<TenantId, u32>,
    changed: ChangedKeys,
}

/// Zeilen, die sich seit der letzten Flush-Barriere geändert haben, mit der Sequenz der letzten
/// Änderung. Für den Vergleich zweier Stände ohne Bedeutung.
#[derive(Debug, Clone, Default)]
struct ChangedKeys(BTreeMap<CatalogKey, CommitSeq>);

impl PartialEq for ChangedKeys {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for ChangedKeys {}

enum Undo {
    Name((TenantId, CollectionName), Option<CatalogColId>),
    Col(ColKey, Option<ColMeta>),
    Doc(DocMapKey, Option<DocState>),
    RetiredInserted(SlotKey),
    /// Slots, die der Wechsel weg von dieser Generation gegenstandslos macht.
    RetiredRemoved(GenerationId, Vec<SlotKey>),
    NextColId(TenantId, Option<u32>),
}

impl CatalogState {
    /// Collection-ID zu einem Namen.
    pub(crate) fn col_id(&self, tenant: TenantId, name: &CollectionName) -> Option<CatalogColId> {
        self.names.get(&(tenant, name.clone())).copied()
    }

    /// Zustand einer Collection.
    pub(crate) fn col(&self, tenant: TenantId, col: CatalogColId) -> Option<&ColMeta> {
        self.cols.get(&(tenant, col))
    }

    /// Stand eines Dokument-Manifests.
    pub(crate) fn doc(&self, tenant: TenantId, col: CatalogColId, doc_key: &DocKey) -> DocState {
        self.docs
            .get(&(tenant, col, doc_key.clone()))
            .cloned()
            .unwrap_or_default()
    }

    /// Quellendatensatz (`B-20`): `None`, wenn die Quelle nie existierte.
    pub(crate) fn source(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        doc_key: &DocKey,
    ) -> Option<DocState> {
        self.docs.get(&(tenant, col, doc_key.clone())).cloned()
    }

    /// Entfernt eine physisch gelöschte Quelle aus dem Katalog (`erase … Purged`, `D-222` Nr. 2).
    ///
    /// Eine aktive Quelle wird nie entfernt. Eine unbekannte ist schon entfernt, etwa durch den
    /// WAL-Schnitt desselben Löschlaufs.
    pub(crate) fn mark_purged(
        &mut self,
        tenant: TenantId,
        col: CatalogColId,
        doc_key: &DocKey,
    ) -> Result<()> {
        let key = (tenant, col, doc_key.clone());
        match self.docs.get(&key) {
            Some(d) if d.present() => Err(ContextraError::invalid_input(
                "aktive Quelle kann nicht als purged markiert werden",
            )),
            _ => {
                self.forget(&key);
                Ok(())
            }
        }
    }

    /// Entfernt alle ausgeblendeten Quellen, deren Manifestschlüssel `erased` nennt.
    ///
    /// Aktive Quellen bleiben: Sie wurden nach dem Löschauftrag neu geschrieben.
    pub(crate) fn forget_hidden_sources(&mut self, erased: impl Fn(&[u8]) -> bool) {
        let hidden: Vec<DocMapKey> = self
            .docs
            .iter()
            .filter(|((t, c, dk), d)| !d.present() && erased(&manifest_key(*t, *c, dk)))
            .map(|(key, _)| key.clone())
            .collect();
        for key in &hidden {
            self.forget(key);
        }
    }

    fn forget(&mut self, key: &DocMapKey) {
        let Some(removed) = self.docs.remove(key) else {
            return;
        };
        self.changed
            .0
            .remove(&CatalogKey::Source((key.0, key.1), key.2.clone()));
        if let Some(meta) = self.cols.get_mut(&(key.0, key.1)) {
            meta.version_floor = meta.version_floor.max(removed.version);
        }
    }

    /// Version, die das nächste Manifest dieser Quelle trägt.
    pub(crate) fn next_version(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        doc_key: &DocKey,
    ) -> u64 {
        self.docs
            .get(&(tenant, col, doc_key.clone()))
            .map(|d| d.version)
            .or_else(|| self.cols.get(&(tenant, col)).map(|m| m.version_floor))
            .unwrap_or(0)
            .saturating_add(1)
    }

    /// Vorhandene Dokumente einer Collection mit ihrer Version (Phase A von `compact`, WPS-10).
    pub(crate) fn present_docs(&self, tenant: TenantId, col: CatalogColId) -> Vec<(DocKey, u64)> {
        self.docs
            .iter()
            .filter(|((t, c, _), st)| *t == tenant && *c == col && st.present())
            .map(|((_, _, dk), st)| (dk.clone(), st.version))
            .collect()
    }

    /// Nächste freie `CatalogColId` des Mandanten.
    pub(crate) fn next_col_id(&self, tenant: TenantId) -> Result<CatalogColId> {
        let id = self.next_col_ids.get(&tenant).copied().unwrap_or(1);
        if id == u32::MAX {
            return Err(ContextraError::limit_exceeded(
                u32::MAX as usize,
                "CatalogColId u32 overflow",
            ));
        }
        Ok(CatalogColId(id))
    }

    /// Beginnt eine Transaktion; ohne [`CatalogTxn::commit`] rollt `Drop` sie zurück.
    pub(crate) fn begin(&mut self) -> CatalogTxn<'_> {
        CatalogTxn {
            state: self,
            undo: Vec::new(),
            docs_in_batch: BTreeSet::new(),
            committed: false,
        }
    }

    /// Wendet alle Operationen des Frames `seq` atomar an (Replay).
    pub(crate) fn apply_batch(&mut self, seq: CommitSeq, ops: &[WalOp]) -> Result<()> {
        let mut txn = self.begin();
        for op in ops {
            txn.apply(op)?;
        }
        txn.commit(seq);
        Ok(())
    }

    /// Kodiert alle seit dem letzten Aufruf geänderten Zeilen für den nächsten Flush.
    pub(crate) fn take_changed_rows(&mut self) -> Result<Vec<ChangedRow>> {
        let names: BTreeMap<ColKey, &CollectionName> = self
            .names
            .iter()
            .map(|((tenant, name), col)| ((*tenant, *col), name))
            .collect();
        let mut rows = Vec::with_capacity(self.changed.0.len());
        for (key, seq) in &self.changed.0 {
            let value = match key {
                CatalogKey::Collection(col) => {
                    let (Some(name), Some(meta)) = (names.get(col), self.cols.get(col)) else {
                        return Err(not_found(col.0, col.1));
                    };
                    let row = CollectionRow {
                        name: (*name).clone(),
                        meta: meta.clone(),
                    };
                    Some(row.encode()?)
                }
                CatalogKey::Source((tenant, col), doc_key) => {
                    match self.docs.get(&(*tenant, *col, doc_key.clone())) {
                        Some(doc) => Some(super::catalog_kv::encode_source(doc)?),
                        // Bereinigt: Die Zeile entfernt der Löschlauf, ein Grabstein bliebe.
                        None => continue,
                    }
                }
                CatalogKey::Retired(col, gen, slot) => {
                    let live = self.cols.get(col).is_some_and(|m| m.generation == *gen)
                        && self.retired.contains(&(col.0, col.1, *slot));
                    live.then(|| seq.as_u64().to_le_bytes().to_vec())
                }
                CatalogKey::TimeIndex(_) => continue,
            };
            rows.push(ChangedRow {
                key: key.encode(),
                value,
                seq: *seq,
            });
        }
        self.changed.0.clear();
        Ok(rows)
    }

    /// Nimmt eine Zeile aus den SSTables auf. Collections müssen vor ihren Quellen und Slots
    /// kommen; die Schlüsselreihenfolge stellt das sicher.
    pub(crate) fn insert_row(&mut self, row: CatalogRow) -> Result<()> {
        match row {
            CatalogRow::Collection((tenant, col), row) => {
                if self.names.insert((tenant, row.name), col).is_some() {
                    return Err(bad_value("catalog"));
                }
                self.cols.insert((tenant, col), row.meta);
                let next = self.next_col_ids.entry(tenant).or_insert(1);
                *next = (*next).max(col.as_u32().saturating_add(1));
            }
            CatalogRow::Source((tenant, col), doc_key, doc) => {
                if !self.cols.contains_key(&(tenant, col)) {
                    return Err(not_found(tenant, col));
                }
                self.docs.insert((tenant, col, doc_key), doc);
            }
            CatalogRow::Retired((tenant, col), gen, slot) => {
                let meta = self
                    .cols
                    .get(&(tenant, col))
                    .ok_or_else(|| not_found(tenant, col))?;
                if meta.generation == gen {
                    self.retired.insert((tenant, col, slot));
                }
            }
            CatalogRow::TimeIndex(_) => {}
        }
        Ok(())
    }
}

/// Transaktion über [`CatalogState`]; hält eine Rückgängig-Liste.
pub(crate) struct CatalogTxn<'a> {
    state: &'a mut CatalogState,
    undo: Vec<Undo>,
    /// Je Batch höchstens eine Manifest-Operation pro Dokument (ST-04).
    docs_in_batch: BTreeSet<DocMapKey>,
    committed: bool,
}

impl CatalogTxn<'_> {
    /// Lesender Zugriff auf den Zustand inklusive der bisherigen Operationen.
    pub(crate) fn state(&self) -> &CatalogState {
        self.state
    }

    /// Übernimmt alle Operationen als Stand von `seq`.
    pub(crate) fn commit(mut self, seq: CommitSeq) {
        self.committed = true;
        let state = &mut *self.state;
        for undo in &self.undo {
            let mut mark = |key| {
                state.changed.0.insert(key, seq);
            };
            match undo {
                Undo::Col(col, _) => mark(CatalogKey::Collection(*col)),
                Undo::Doc((tenant, col, doc_key), _) => {
                    mark(CatalogKey::Source((*tenant, *col), doc_key.clone()));
                }
                Undo::RetiredInserted((tenant, col, slot)) => {
                    let col = (*tenant, *col);
                    // Ausblenden prüft gegen die aktive Generation, die Collection gibt es also.
                    if let Some(meta) = state.cols.get(&col) {
                        let key = CatalogKey::Retired(col, meta.generation, *slot);
                        state.changed.0.insert(key, seq);
                    }
                }
                Undo::RetiredRemoved(gen, slots) => {
                    for (tenant, col, slot) in slots {
                        mark(CatalogKey::Retired((*tenant, *col), *gen, *slot));
                    }
                }
                // Der Name steht in der Collection-Zeile, die nächste freie Kennung folgt daraus.
                Undo::Name(..) | Undo::NextColId(..) => {}
            }
        }
    }

    fn set_name(&mut self, key: (TenantId, CollectionName), val: Option<CatalogColId>) {
        let old = match val {
            Some(v) => self.state.names.insert(key.clone(), v),
            None => self.state.names.remove(&key),
        };
        self.undo.push(Undo::Name(key, old));
    }

    fn set_col(&mut self, key: ColKey, val: ColMeta) {
        let old = self.state.cols.insert(key, val);
        self.undo.push(Undo::Col(key, old));
    }

    fn set_doc(&mut self, key: DocMapKey, val: DocState) {
        let old = self.state.docs.insert(key.clone(), val);
        self.undo.push(Undo::Doc(key, old));
    }

    fn existing_col(&self, tenant: TenantId, col: CatalogColId) -> Result<ColMeta> {
        self.state
            .cols
            .get(&(tenant, col))
            .cloned()
            .ok_or_else(|| not_found(tenant, col))
    }

    /// Einzige Mutation des Katalogzustands.
    pub(crate) fn apply(&mut self, op: &WalOp) -> Result<()> {
        match op {
            WalOp::KvPut { key, value } => self.apply_kv_put(key, value),
            WalOp::KvDelete { key } => self.apply_kv_delete(key),
            WalOp::PutRecord {
                tenant,
                col,
                gen,
                slot,
                ..
            } => {
                let mut meta = self.existing_col(*tenant, *col)?;
                require_current_gen(&meta, *gen)?;
                if slot.as_u32() < meta.next_slot {
                    return Err(ContextraError::invalid_input(format!(
                        "PutRecord slot {} below next_slot {}",
                        slot.as_u32(),
                        meta.next_slot
                    )));
                }
                meta.next_slot = slot.as_u32().checked_add(1).ok_or_else(|| {
                    ContextraError::limit_exceeded(u32::MAX as usize, "ChunkSlot u32 overflow")
                })?;
                self.set_col((*tenant, *col), meta);
                Ok(())
            }
            WalOp::PutVector {
                tenant,
                col,
                slot,
                dim,
                values,
            } => {
                let meta = self.existing_col(*tenant, *col)?;
                let bound = meta.fingerprint.as_ref().map(|(d, _)| *d);
                if bound != Some(*dim) || values.len() != *dim as usize {
                    return Err(ContextraError::EmbeddingDimensionMismatch {
                        expected: bound.unwrap_or(0) as usize,
                        got: values.len(),
                    });
                }
                if slot.as_u32() >= meta.next_slot {
                    return Err(ContextraError::invalid_input(
                        "PutVector for unallocated slot",
                    ));
                }
                Ok(())
            }
            WalOp::Retire {
                tenant,
                col,
                gen,
                slot,
            } => {
                let meta = self.existing_col(*tenant, *col)?;
                require_current_gen(&meta, *gen)?;
                let key = (*tenant, *col, *slot);
                if slot.as_u32() >= meta.next_slot || self.state.retired.contains(&key) {
                    return Err(ContextraError::invalid_input(format!(
                        "Retire slot {} for t:{}:c:{} is not live (next_slot {})",
                        slot.as_u32(),
                        tenant.as_u64(),
                        col.as_u32(),
                        meta.next_slot
                    )));
                }
                self.state.retired.insert(key);
                self.undo.push(Undo::RetiredInserted(key));
                Ok(())
            }
            WalOp::PutManifest {
                tenant,
                col,
                expected_version,
                doc_key,
                manifest_bytes,
            } => {
                self.existing_col(*tenant, *col)?;
                let key = (*tenant, *col, doc_key.clone());
                self.claim_doc(&key)?;
                let cur = self.state.doc(*tenant, *col, doc_key);
                let current = cur.present().then_some(cur.version);
                if current != *expected_version {
                    return Err(ContextraError::Conflict(
                        format!(
                            "FCW manifest version mismatch on t:{}:c:{}:dm: expected {:?}, current {:?}",
                            tenant.as_u64(),
                            col.as_u32(),
                            expected_version,
                            current
                        )
                        .into(),
                    ));
                }
                let mut version = self.state.next_version(*tenant, *col, doc_key);
                let mut slots = cur.slots;
                let mut gen = cur.gen;
                if let Some((m_gen, m_slots, m_version)) = manifest_fields(manifest_bytes)? {
                    // Das Manifest trägt die bei der Zulassung vergebene Version. Nach einem
                    // Absturz zwischen WAL-Schnitt und Snapshot kennt der Replay die Quelle noch,
                    // die Zulassung hatte sie schon vergessen; beide müssen gleich zählen.
                    version = version.max(m_version);
                    if m_gen != gen {
                        // Slots einer anderen Generation sind mit dem Wechsel gegenstandslos.
                        slots.clear();
                        gen = m_gen;
                    }
                    slots.extend(m_slots);
                }
                self.set_doc(
                    key,
                    DocState {
                        state: SourceState::Active,
                        version,
                        gen,
                        slots,
                    },
                );
                Ok(())
            }
        }
    }

    fn claim_doc(&mut self, key: &DocMapKey) -> Result<()> {
        if !self.docs_in_batch.insert(key.clone()) {
            return Err(ContextraError::invalid_input(
                "batch contains more than one manifest operation for the same document",
            ));
        }
        Ok(())
    }

    fn apply_kv_put(&mut self, key: &[u8], value: &[u8]) -> Result<()> {
        if let Some((tenant, name)) = decode_catalog_key(key) {
            let arr = <[u8; 4]>::try_from(value).map_err(|_| bad_value("catalog"))?;
            let id = CatalogColId(u32::from_le_bytes(arr));
            if id.as_u32() == 0 || id.as_u32() == u32::MAX {
                return Err(bad_value("catalog"));
            }
            if let Some(existing) = self.state.names.get(&(tenant, name.clone())) {
                return if *existing == id {
                    Ok(())
                } else {
                    Err(bad_value("catalog"))
                };
            }
            if self.state.cols.contains_key(&(tenant, id)) {
                return Err(bad_value("catalog"));
            }
            self.set_name((tenant, name), Some(id));
            self.set_col((tenant, id), ColMeta::default());
            let next = self.state.next_col_ids.get(&tenant).copied();
            if next.unwrap_or(1) <= id.as_u32() {
                self.state
                    .next_col_ids
                    .insert(tenant, id.as_u32().saturating_add(1));
                self.undo.push(Undo::NextColId(tenant, next));
            }
            return Ok(());
        }
        if let Some(((tenant, col), kind)) = decode_col_meta_key(key) {
            let mut meta = self.existing_col(tenant, col)?;
            match kind {
                ColMetaKey::Fingerprint => {
                    let (dim, fp) = value
                        .split_first_chunk::<4>()
                        .ok_or_else(|| bad_value("fingerprint"))?;
                    let dim = u32::from_le_bytes(*dim);
                    if dim == 0 || meta.fingerprint.is_some() {
                        return Err(bad_value("fingerprint"));
                    }
                    meta.fingerprint = Some((dim, fp.to_vec()));
                }
                ColMetaKey::Generation => {
                    let (generation, rest) = value
                        .split_first_chunk::<8>()
                        .ok_or_else(|| bad_value("generation"))?;
                    let next = <[u8; 4]>::try_from(rest).map_err(|_| bad_value("generation"))?;
                    let generation = GenerationId(u64::from_le_bytes(*generation));
                    if generation <= meta.generation {
                        return Err(bad_value("generation"));
                    }
                    let old_generation = std::mem::replace(&mut meta.generation, generation);
                    meta.next_slot = u32::from_le_bytes(next);
                    let removed: Vec<SlotKey> = self
                        .state
                        .retired
                        .range((tenant, col, ChunkSlot(0))..=(tenant, col, ChunkSlot(u32::MAX)))
                        .copied()
                        .collect();
                    for k in &removed {
                        self.state.retired.remove(k);
                    }
                    self.undo
                        .push(Undo::RetiredRemoved(old_generation, removed));
                }
            }
            self.set_col((tenant, col), meta);
            return Ok(());
        }
        if decode_record_key(key).is_some() || decode_manifest_key(key).is_some() {
            return Err(ContextraError::invalid_input(
                "record and manifest keys are written only via PutRecord/PutManifest",
            ));
        }
        Ok(())
    }

    fn apply_kv_delete(&mut self, key: &[u8]) -> Result<()> {
        if let Some((tenant, col, doc_key)) = decode_manifest_key(key) {
            let mk = (tenant, col, doc_key);
            self.claim_doc(&mk)?;
            let cur = self.state.doc(mk.0, mk.1, &mk.2);
            if !cur.present() {
                return Err(ContextraError::invalid_input(
                    "manifest delete of absent document",
                ));
            }
            let mut meta = self.existing_col(mk.0, mk.1)?;
            if meta.version_floor < cur.version {
                meta.version_floor = cur.version;
                self.set_col((mk.0, mk.1), meta);
            }
            self.set_doc(
                mk,
                DocState {
                    state: SourceState::Retired,
                    ..cur
                },
            );
            return Ok(());
        }
        if is_system_key(key) {
            return Err(ContextraError::invalid_input(
                "system keys other than manifests cannot be deleted",
            ));
        }
        Ok(())
    }
}

impl Drop for CatalogTxn<'_> {
    fn drop(&mut self) {
        if self.committed {
            return;
        }
        while let Some(u) = self.undo.pop() {
            match u {
                Undo::Name(k, Some(v)) => {
                    self.state.names.insert(k, v);
                }
                Undo::Name(k, None) => {
                    self.state.names.remove(&k);
                }
                Undo::Col(k, Some(v)) => {
                    self.state.cols.insert(k, v);
                }
                Undo::Col(k, None) => {
                    self.state.cols.remove(&k);
                }
                Undo::Doc(k, Some(v)) => {
                    self.state.docs.insert(k, v);
                }
                Undo::Doc(k, None) => {
                    self.state.docs.remove(&k);
                }
                Undo::RetiredInserted(k) => {
                    self.state.retired.remove(&k);
                }
                Undo::RetiredRemoved(_, ks) => self.state.retired.extend(ks),
                Undo::NextColId(t, Some(v)) => {
                    self.state.next_col_ids.insert(t, v);
                }
                Undo::NextColId(t, None) => {
                    self.state.next_col_ids.remove(&t);
                }
            }
        }
    }
}

/// Bausteine der Aktor-Zulassung, die Ops für den Katalogzustand erzeugen.
pub(crate) fn catalog_put(tenant: TenantId, name: &CollectionName, id: CatalogColId) -> WalOp {
    WalOp::KvPut {
        key: catalog_key(tenant, name.as_str()),
        value: Bytes::copy_from_slice(&id.as_u32().to_le_bytes()),
    }
}

/// `KvDelete` eines Dokument-Manifests.
pub(crate) fn manifest_delete(tenant: TenantId, col: CatalogColId, doc_key: &DocKey) -> WalOp {
    WalOp::KvDelete {
        key: manifest_key(tenant, col, doc_key),
    }
}

// ---------------------------------------------------------------------------
// Persistenter Snapshot (`actor_state-*.bin`, `store_format` 8)
//
// `ACT8` ergänzt je Collection `version_floor`. `ACT7` bleibt lesbar; seine `Purged`-Einträge
// gehen beim Lesen in `version_floor` auf, ihr Dokumentschlüssel steht nie wieder auf der Platte.
// ---------------------------------------------------------------------------

const MAGIC: &[u8; 4] = b"ACT8";
const MAGIC_ACT7: &[u8; 4] = b"ACT7";

struct Writer(Vec<u8>);

impl Writer {
    fn u32(&mut self, v: u32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn u64(&mut self, v: u64) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn len(&mut self, n: usize) -> Result<()> {
        let n = u32::try_from(n)
            .map_err(|_| ContextraError::Serialization("actor_state length exceeds u32".into()))?;
        self.u32(n);
        Ok(())
    }
    fn bytes(&mut self, b: &[u8]) -> Result<()> {
        self.len(b.len())?;
        self.0.extend_from_slice(b);
        Ok(())
    }
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        if self.0.len() < n {
            return Err(ContextraError::Serialization(
                "actor_state truncated".into(),
            ));
        }
        let (head, tail) = self.0.split_at(n);
        self.0 = tail;
        Ok(head)
    }
    fn arr<const N: usize>(&mut self) -> Result<[u8; N]> {
        <[u8; N]>::try_from(self.take(N)?)
            .map_err(|_| ContextraError::Serialization("actor_state truncated".into()))
    }
    fn u8(&mut self) -> Result<u8> {
        let [b] = self.arr::<1>()?;
        Ok(b)
    }
    fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.arr()?))
    }
    fn u64(&mut self) -> Result<u64> {
        Ok(u64::from_le_bytes(self.arr()?))
    }
    fn len(&mut self) -> Result<usize> {
        usize::try_from(self.u32()?)
            .map_err(|_| ContextraError::Serialization("actor_state length".into()))
    }
    fn bytes(&mut self) -> Result<&'a [u8]> {
        let n = self.len()?;
        self.take(n)
    }
}

impl CatalogState {
    /// Kodiert den Zustand kanonisch mit CRC-32-Prüfsumme.
    pub fn encode(&self) -> Result<Vec<u8>> {
        let mut w = Writer(Vec::new());
        w.len(self.names.len())?;
        for ((t, name), col) in &self.names {
            w.u64(t.as_u64());
            w.bytes(name.as_str().as_bytes())?;
            w.u32(col.as_u32());
        }
        w.len(self.cols.len())?;
        for ((t, col), meta) in &self.cols {
            w.u64(t.as_u64());
            w.u32(col.as_u32());
            w.u64(meta.generation.as_u64());
            w.u32(meta.next_slot);
            w.u64(meta.version_floor);
            match &meta.fingerprint {
                Some((dim, fp)) => {
                    w.u32(*dim);
                    w.bytes(fp)?;
                }
                None => w.u32(0),
            }
        }
        w.len(self.docs.len())?;
        for ((t, col, dk), d) in &self.docs {
            w.u64(t.as_u64());
            w.u32(col.as_u32());
            w.bytes(dk.as_bytes())?;
            w.0.push(d.state.to_byte());
            w.u64(d.version);
            w.u64(d.gen.as_u64());
            w.len(d.slots.len())?;
            for slot in &d.slots {
                w.u32(slot.as_u32());
            }
        }
        w.len(self.retired.len())?;
        for (t, col, slot) in &self.retired {
            w.u64(t.as_u64());
            w.u32(col.as_u32());
            w.u32(slot.as_u32());
        }
        let body = w.0;
        let mut out = Vec::with_capacity(8 + body.len());
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&crc32fast::hash(&body).to_le_bytes());
        out.extend_from_slice(&body);
        Ok(out)
    }

    /// Dekodiert und prüft einen gespeicherten Zustand.
    pub fn decode(data: &[u8]) -> Result<Self> {
        let mut r = Reader(data);
        let magic = r.take(4)?;
        if magic != MAGIC.as_slice() && magic != MAGIC_ACT7.as_slice() {
            return Err(ContextraError::Serialization(
                "invalid actor_state magic".into(),
            ));
        }
        let has_floor = magic == MAGIC.as_slice();
        let crc = r.u32()?;
        if crc32fast::hash(r.0) != crc {
            return Err(ContextraError::Serialization(
                "actor_state crc mismatch".into(),
            ));
        }
        let mut s = Self::default();
        for _ in 0..r.len()? {
            let t = TenantId(r.u64()?);
            let name = std::str::from_utf8(r.bytes()?)
                .map_err(|_| ContextraError::Serialization("actor_state name utf8".into()))?;
            let name = CollectionName::try_new(name)?;
            let col = CatalogColId(r.u32()?);
            let next = s.next_col_ids.entry(t).or_insert(1);
            *next = (*next).max(col.as_u32().saturating_add(1));
            s.names.insert((t, name), col);
        }
        for _ in 0..r.len()? {
            let key = (TenantId(r.u64()?), CatalogColId(r.u32()?));
            let generation = GenerationId(r.u64()?);
            let next_slot = r.u32()?;
            let version_floor = if has_floor { r.u64()? } else { 0 };
            let dim = r.u32()?;
            let fingerprint = if dim == 0 {
                None
            } else {
                Some((dim, r.bytes()?.to_vec()))
            };
            s.cols.insert(
                key,
                ColMeta {
                    generation,
                    next_slot,
                    fingerprint,
                    version_floor,
                },
            );
        }
        for _ in 0..r.len()? {
            let t = TenantId(r.u64()?);
            let col = CatalogColId(r.u32()?);
            let dk = DocKey::try_new(r.bytes()?.to_vec())?;
            let state = SourceState::from_byte(r.u8()?)?;
            let version = r.u64()?;
            let gen = GenerationId(r.u64()?);
            let mut slots = BTreeSet::new();
            for _ in 0..r.len()? {
                slots.insert(ChunkSlot(r.u32()?));
            }
            let key = (t, col, dk);
            s.docs.insert(
                key.clone(),
                DocState {
                    state,
                    version,
                    gen,
                    slots,
                },
            );
            if state == SourceState::Purged {
                s.forget(&key);
            }
        }
        for _ in 0..r.len()? {
            s.retired.insert((
                TenantId(r.u64()?),
                CatalogColId(r.u32()?),
                ChunkSlot(r.u32()?),
            ));
        }
        if !r.0.is_empty() {
            return Err(ContextraError::Serialization(
                "trailing bytes in actor_state".into(),
            ));
        }
        Ok(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEQ: CommitSeq = CommitSeq::from_wire(1);

    fn t() -> TenantId {
        TenantId(1)
    }

    fn created() -> CatalogState {
        let mut s = CatalogState::default();
        let name = CollectionName::try_new("docs").unwrap();
        s.apply_batch(SEQ, &[catalog_put(t(), &name, CatalogColId(1))])
            .unwrap();
        s
    }

    #[test]
    fn slot_ops_of_other_generation_rejected() {
        let mut s = created();
        for gen in [GenerationId(1), GenerationId(7)] {
            let put = WalOp::PutRecord {
                tenant: t(),
                col: CatalogColId(1),
                gen,
                slot: ChunkSlot(0),
                record_bytes: Bytes::new(),
            };
            assert!(s.apply_batch(SEQ, &[put]).is_err(), "{gen:?}");
        }
        let ok = WalOp::PutRecord {
            tenant: t(),
            col: CatalogColId(1),
            gen: GenerationId::INITIAL,
            slot: ChunkSlot(0),
            record_bytes: Bytes::new(),
        };
        s.apply_batch(SEQ, &[ok]).unwrap();
        let stale_retire = WalOp::Retire {
            tenant: t(),
            col: CatalogColId(1),
            gen: GenerationId(1),
            slot: ChunkSlot(0),
        };
        assert!(s.apply_batch(SEQ, &[stale_retire]).is_err());
    }

    #[test]
    fn failed_batch_rolls_back_everything() {
        let mut s = created();
        let before = s.clone();
        let ops = [
            WalOp::PutRecord {
                tenant: t(),
                col: CatalogColId(1),
                gen: GenerationId::INITIAL,
                slot: ChunkSlot(0),
                record_bytes: Bytes::new(),
            },
            WalOp::Retire {
                tenant: t(),
                col: CatalogColId(1),
                gen: GenerationId::INITIAL,
                slot: ChunkSlot(5),
            },
        ];
        assert!(s.apply_batch(SEQ, &ops).is_err());
        assert_eq!(s, before);
    }

    #[test]
    fn snapshot_roundtrip() {
        let mut s = created();
        s.apply_batch(
            SEQ,
            &[
                WalOp::KvPut {
                    key: fingerprint_key(t(), CatalogColId(1)),
                    value: Bytes::from_static(&[3, 0, 0, 0, 9]),
                },
                WalOp::PutRecord {
                    tenant: t(),
                    col: CatalogColId(1),
                    gen: GenerationId::INITIAL,
                    slot: ChunkSlot(0),
                    record_bytes: Bytes::new(),
                },
                WalOp::Retire {
                    tenant: t(),
                    col: CatalogColId(1),
                    gen: GenerationId::INITIAL,
                    slot: ChunkSlot(0),
                },
                WalOp::PutManifest {
                    tenant: t(),
                    col: CatalogColId(1),
                    expected_version: None,
                    doc_key: DocKey::try_new(b"d".to_vec()).unwrap(),
                    manifest_bytes: Bytes::new(),
                },
            ],
        )
        .unwrap();
        assert_eq!(CatalogState::decode(&s.encode().unwrap()).unwrap(), s);
    }

    fn real_manifest(gen: GenerationId, slots: &[u32]) -> Bytes {
        let m = crate::record::DocumentManifest {
            content_hash: [1; 32],
            chunk_count: slots.len() as u32,
            chunk_slots: slots.iter().map(|s| ChunkSlot(*s)).collect(),
            gen,
            source: crate::record::ManifestSource {
                uri: "file:///d".to_owned(),
                mime: "text/plain".to_owned(),
                pages: 1,
            },
            acl_labels: Default::default(),
            embedding_fingerprint: Vec::new(),
            ingested_at_ms: 0,
            version: 1,
        };
        Bytes::from(m.encode().unwrap())
    }

    fn put_manifest(slots: &[u32], expected: Option<u64>) -> WalOp {
        WalOp::PutManifest {
            tenant: t(),
            col: CatalogColId(1),
            expected_version: expected,
            doc_key: DocKey::try_new(b"d".to_vec()).unwrap(),
            manifest_bytes: real_manifest(GenerationId::INITIAL, slots),
        }
    }

    fn dk() -> DocKey {
        DocKey::try_new(b"d".to_vec()).unwrap()
    }

    /// B-20: Nach `delete` kennt der Katalog die Slots der Quelle weiterhin (Retired).
    #[test]
    fn delete_keeps_source_slots_as_retired() {
        let mut s = created();
        s.apply_batch(SEQ, &[put_manifest(&[0, 1], None)]).unwrap();
        let rec = s.source(t(), CatalogColId(1), &dk()).unwrap();
        assert_eq!(rec.state, SourceState::Active);
        s.apply_batch(
            SEQ,
            &[WalOp::KvDelete {
                key: manifest_key(t(), CatalogColId(1), &dk()),
            }],
        )
        .unwrap();
        let rec = s.source(t(), CatalogColId(1), &dk()).unwrap();
        assert_eq!(rec.state, SourceState::Retired);
        assert_eq!(rec.slots, BTreeSet::from([ChunkSlot(0), ChunkSlot(1)]));
        assert_eq!(rec.version, 1);
    }

    /// B-20: Slots früherer Manifestversionen bleiben bis `Purged` erhalten.
    #[test]
    fn slots_accumulate_across_versions_until_purged() {
        let mut s = created();
        s.apply_batch(SEQ, &[put_manifest(&[0], None)]).unwrap();
        s.apply_batch(SEQ, &[put_manifest(&[1], Some(1))]).unwrap();
        s.apply_batch(
            SEQ,
            &[WalOp::KvDelete {
                key: manifest_key(t(), CatalogColId(1), &dk()),
            }],
        )
        .unwrap();
        let rec = s.source(t(), CatalogColId(1), &dk()).unwrap();
        assert_eq!(rec.slots, BTreeSet::from([ChunkSlot(0), ChunkSlot(1)]));
        s.mark_purged(t(), CatalogColId(1), &dk()).unwrap();
        assert_eq!(s.source(t(), CatalogColId(1), &dk()), None);
        assert_eq!(
            s.next_version(t(), CatalogColId(1), &dk()),
            3,
            "ABA-Schutz: neue Dokumente beginnen über version_floor"
        );
    }

    #[test]
    fn active_source_cannot_be_marked_purged() {
        let mut s = created();
        s.apply_batch(SEQ, &[put_manifest(&[0], None)]).unwrap();
        assert!(s.mark_purged(t(), CatalogColId(1), &dk()).is_err());
        // Unbekannt heißt schon entfernt.
        s.mark_purged(
            t(),
            CatalogColId(1),
            &DocKey::try_new(b"x".to_vec()).unwrap(),
        )
        .unwrap();
    }

    fn deleted_after(versions: u64) -> CatalogState {
        let mut s = created();
        s.apply_batch(SEQ, &[put_manifest(&[0], None)]).unwrap();
        for v in 1..versions {
            s.apply_batch(SEQ, &[put_manifest(&[v as u32], Some(v))])
                .unwrap();
        }
        s.apply_batch(
            SEQ,
            &[WalOp::KvDelete {
                key: manifest_key(t(), CatalogColId(1), &dk()),
            }],
        )
        .unwrap();
        s
    }

    /// `B-554`: Nur ausgeblendete Quellen des Auftrags verschwinden, samt Schlüssel.
    #[test]
    fn forget_hidden_sources_drops_key_and_raises_floor() {
        let mut s = deleted_after(3);
        let wanted = manifest_key(t(), CatalogColId(1), &dk());
        s.forget_hidden_sources(|_| false);
        assert!(s.source(t(), CatalogColId(1), &dk()).is_some());
        s.forget_hidden_sources(|key| key == wanted.as_ref());
        assert_eq!(s.source(t(), CatalogColId(1), &dk()), None);
        assert_eq!(s.col(t(), CatalogColId(1)).unwrap().version_floor, 3);
        let back = CatalogState::decode(&s.encode().unwrap()).unwrap();
        assert_eq!(back, s);
        assert_eq!(back.next_version(t(), CatalogColId(1), &dk()), 4);

        let mut live = created();
        live.apply_batch(SEQ, &[put_manifest(&[0], None)]).unwrap();
        live.forget_hidden_sources(|_| true);
        assert!(live.source(t(), CatalogColId(1), &dk()).is_some());
    }

    /// Replay mit altem Snapshot: Die Quelle ist noch bekannt, das Manifest nennt aber die
    /// bei der Zulassung vergebene höhere Version.
    #[test]
    fn replay_follows_version_of_manifest() {
        let mut s = deleted_after(1);
        let mut manifest =
            crate::record::DocumentManifest::decode(&real_manifest(GenerationId::INITIAL, &[5]))
                .unwrap();
        manifest.version = 9;
        s.apply_batch(
            SEQ,
            &[WalOp::PutManifest {
                tenant: t(),
                col: CatalogColId(1),
                expected_version: None,
                doc_key: dk(),
                manifest_bytes: Bytes::from(manifest.encode().unwrap()),
            }],
        )
        .unwrap();
        assert_eq!(s.source(t(), CatalogColId(1), &dk()).unwrap().version, 9);
    }

    #[test]
    fn act7_snapshot_is_readable_and_purged_entries_become_floor() {
        let mut w = Writer(Vec::new());
        w.len(0).unwrap(); // names
        w.len(1).unwrap(); // cols: tenant, col, gen, next_slot, dim
        w.u64(1);
        w.u32(1);
        w.u64(0);
        w.u32(2);
        w.u32(0);
        w.len(1).unwrap(); // docs
        w.u64(1);
        w.u32(1);
        w.bytes(b"d").unwrap();
        w.0.push(SourceState::Purged.to_byte());
        w.u64(7);
        w.u64(0);
        w.len(0).unwrap();
        w.len(0).unwrap(); // retired
        let mut data = b"ACT7".to_vec();
        data.extend_from_slice(&crc32fast::hash(&w.0).to_le_bytes());
        data.extend_from_slice(&w.0);
        let s = CatalogState::decode(&data).unwrap();
        assert_eq!(s.source(t(), CatalogColId(1), &dk()), None);
        assert_eq!(s.col(t(), CatalogColId(1)).unwrap().version_floor, 7);
    }

    #[test]
    fn source_snapshot_roundtrip_keeps_slots_and_state() {
        let mut s = created();
        s.apply_batch(SEQ, &[put_manifest(&[3, 4], None)]).unwrap();
        s.apply_batch(
            SEQ,
            &[WalOp::KvDelete {
                key: manifest_key(t(), CatalogColId(1), &dk()),
            }],
        )
        .unwrap();
        let back = CatalogState::decode(&s.encode().unwrap()).unwrap();
        assert_eq!(back, s);
        assert_eq!(
            back.source(t(), CatalogColId(1), &dk()).unwrap().state,
            SourceState::Retired
        );
    }

    /// Ein Manifest mit Versionsbyte, das nicht dekodiert, lehnt den Batch ab (fail-closed).
    #[test]
    fn corrupt_versioned_manifest_rejected() {
        let mut s = created();
        let bad = WalOp::PutManifest {
            tenant: t(),
            col: CatalogColId(1),
            expected_version: None,
            doc_key: dk(),
            manifest_bytes: Bytes::from_static(&[1, 0xFF]),
        };
        assert!(s.apply_batch(SEQ, &[bad]).is_err());
        assert!(s.source(t(), CatalogColId(1), &dk()).is_none());
    }
}
