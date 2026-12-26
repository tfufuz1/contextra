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
use std::sync::Arc;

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

/// Liest Generation, Slots und Version eines Manifests, sofern es ein kodiertes `DocumentManifest`
/// (`0x01`) oder `SealedDocumentManifest` (`0x82`) ist.
///
/// Opake Nutzlasten (ohne Versionsbyte) tragen keine Slots; ein Manifest mit Versionsbyte muss
/// strikt dekodierbar sein, sonst scheitert der Commit.
fn manifest_fields(bytes: &[u8]) -> Result<Option<(GenerationId, Vec<ChunkSlot>, u64)>> {
    match bytes.first().copied() {
        Some(crate::record::DOC_MANIFEST_VERSION) => {
            let m = crate::record::DocumentManifest::decode(bytes)?;
            Ok(Some((m.gen, m.chunk_slots, m.version)))
        }
        Some(crate::record::SEALED_MANIFEST_VERSION) => {
            let m = crate::record::SealedDocumentManifest::decode(bytes)?;
            Ok(Some((m.gen, m.chunk_slots, m.version)))
        }
        _ => Ok(None),
    }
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

/// `true`, wenn `key` ein Generationsschlüssel `t:{tenant}:c:{col}:gen` ist (`B-599`).
pub(crate) fn is_generation_key(key: &[u8]) -> bool {
    matches!(decode_col_meta_key(key), Some((_, ColMetaKey::Generation)))
}

/// Aktive Generation und letzte `cutover_seq` je Collection (`B-599`).
pub(crate) type GenerationSnapshot = BTreeMap<(TenantId, CatalogColId), (GenerationId, CommitSeq)>;

/// Mit der Compaction geteilter [`GenerationSnapshot`].
///
/// Reine Blattsperre (`parking_lot::RwLock`), nie über `.await` gehalten.
pub(crate) type ActiveGenerations = Arc<parking_lot::RwLock<GenerationSnapshot>>;

/// Ersetzt den geteilten Stand unter kurzer Blattsperre (`B-599`). Der Aufrufer liefert nur
/// dauerhafte und sichtbare Cutover: Die Compaction verwirft danach die alte Generation.
pub(crate) fn sync_active_generations(target: &ActiveGenerations, snapshot: GenerationSnapshot) {
    *target.write() = snapshot;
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
    /// Retirete Slots der aktiven Generation mit der Sequenz ihres Retire-Commits; über den
    /// Zeitindex ergibt sie den Beginn der Löschfrist (`INV-DELETE-5`). Ein Generationswechsel
    /// leert sie.
    retired: BTreeMap<SlotKey, CommitSeq>,
    /// Abgeleitet aus `names`: nächste freie `CatalogColId` je Mandant.
    next_col_ids: BTreeMap<TenantId, u32>,
    /// Sequenz des letzten `CompactCutover` je Collection (`B-599`).
    cutover_seqs: CutoverSeqs,
    changed: ChangedKeys,
}

/// Sequenz des letzten `CompactCutover` je Collection (`B-599`). Nicht Teil der
/// Katalog-KV-Zeilen; beim Öffnen konservativ auf `applied_seq` gesetzt. Für den Vergleich
/// zweier Stände ohne Bedeutung.
#[derive(Debug, Clone, Default)]
struct CutoverSeqs(BTreeMap<ColKey, CommitSeq>);

impl PartialEq for CutoverSeqs {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for CutoverSeqs {}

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
    RetiredRemoved(GenerationId, Vec<(SlotKey, CommitSeq)>),
    /// Vorherige `cutover_seq` einer Collection vor einem Generationswechsel (`B-599`).
    Cutover(ColKey, Option<CommitSeq>),
    /// Entfernte `cutover_seq` einer gedroppten Collection (`AP6`).
    CutoverRemoved(ColKey, CommitSeq),
    NextColId(TenantId, Option<u32>),
}

impl CatalogState {
    /// Collection-ID zu einem Namen.
    pub(crate) fn col_id(&self, tenant: TenantId, name: &CollectionName) -> Option<CatalogColId> {
        self.names.get(&(tenant, name.clone())).copied()
    }

    /// Sequenz des Retire-Commits eines Slots der aktiven Generation.
    pub(crate) fn retired_seq(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        slot: ChunkSlot,
    ) -> Option<CommitSeq> {
        self.retired.get(&(tenant, col, slot)).copied()
    }

    /// Zustand einer Collection.
    pub(crate) fn col(&self, tenant: TenantId, col: CatalogColId) -> Option<&ColMeta> {
        self.cols.get(&(tenant, col))
    }

    /// Sequenz des letzten `CompactCutover` einer Collection (`CommitSeq::ZERO`, wenn keiner).
    pub(crate) fn cutover_seq(&self, tenant: TenantId, col: CatalogColId) -> CommitSeq {
        self.cutover_seqs
            .0
            .get(&(tenant, col))
            .copied()
            .unwrap_or(CommitSeq::ZERO)
    }

    /// Setzt für aus Katalog-KV geladene Collections mit `generation > 0`, für die noch kein
    /// Cutover-Commit bekannt ist, konservativ `applied_seq` als `cutover_seq` (`B-599`).
    pub(crate) fn init_loaded_cutover_seqs(&mut self, applied_seq: CommitSeq) {
        for (&col_key, meta) in &self.cols {
            if meta.generation > GenerationId::INITIAL {
                self.cutover_seqs.0.entry(col_key).or_insert(applied_seq);
            }
        }
    }

    /// Liefert je Collection ihre aktive Generation und die zugehörige `cutover_seq` (`B-599`).
    pub(crate) fn active_generations(&self) -> GenerationSnapshot {
        self.cols
            .iter()
            .map(|(&(tenant, col), meta)| {
                let cutover_seq = self.cutover_seq(tenant, col);
                ((tenant, col), (meta.generation, cutover_seq))
            })
            .collect()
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

    /// Alle bekannten Quellen des Katalogs (`Active` und `Retired`, `D-229` §3).
    pub(crate) fn all_source_keys(
        &self,
    ) -> impl Iterator<Item = (TenantId, CatalogColId, &DocKey)> + '_ {
        self.docs
            .keys()
            .map(|(tenant, col, doc_key)| (*tenant, *col, doc_key))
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
                CatalogKey::Collection(col) => match (names.get(col), self.cols.get(col)) {
                    (Some(name), Some(meta)) => {
                        let row = CollectionRow {
                            name: (*name).clone(),
                            meta: meta.clone(),
                        };
                        Some(row.encode()?)
                    }
                    // Gedroppte Collection (`AP6`): Grabstein, damit `0x02` nach Flush/Reload fehlt.
                    (None, None) => None,
                    _ => return Err(not_found(col.0, col.1)),
                },
                CatalogKey::Source((tenant, col), doc_key) => {
                    match self.docs.get(&(*tenant, *col, doc_key.clone())) {
                        Some(doc) => Some(super::catalog_kv::encode_source(doc)?),
                        // Bereinigt: Die Zeile entfernt der Löschlauf, ein Grabstein bliebe.
                        None => continue,
                    }
                }
                CatalogKey::Retired(col, gen, slot) => {
                    let live = self.cols.get(col).is_some_and(|m| m.generation == *gen)
                        && self.retired.contains_key(&(col.0, col.1, *slot));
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
                    // Nach einem Absturz zwischen `DropCollection` (`0x02`-Grabstein) und der
                    // physischen Bereinigung durch `resume_col_intents` können noch `0x03`-Zeilen
                    // in SSTables stehen (`AP6`). Sie werden ignoriert und blockieren die ID
                    // gegen ABA-Wiederverwendung bis zur Bereinigung.
                    let next = self.next_col_ids.entry(tenant).or_insert(1);
                    *next = (*next).max(col.as_u32().saturating_add(1));
                    return Ok(());
                }
                self.docs.insert((tenant, col, doc_key), doc);
            }
            CatalogRow::Retired((tenant, col), gen, slot, seq) => {
                let Some(meta) = self.cols.get(&(tenant, col)) else {
                    let next = self.next_col_ids.entry(tenant).or_insert(1);
                    *next = (*next).max(col.as_u32().saturating_add(1));
                    return Ok(());
                };
                if meta.generation == gen {
                    self.retired.insert((tenant, col, slot), seq);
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
                    state.retired.insert((col.0, col.1, *slot), seq);
                    // Ausblenden prüft gegen die aktive Generation, die Collection gibt es also.
                    if let Some(meta) = state.cols.get(&col) {
                        let key = CatalogKey::Retired(col, meta.generation, *slot);
                        state.changed.0.insert(key, seq);
                    }
                }
                Undo::RetiredRemoved(gen, slots) => {
                    for ((tenant, col, slot), _) in slots {
                        mark(CatalogKey::Retired((*tenant, *col), *gen, *slot));
                    }
                }
                Undo::Cutover(col, _) => {
                    state.cutover_seqs.0.insert(*col, seq);
                }
                // Der Name steht in der Collection-Zeile, die nächste freie Kennung folgt daraus.
                Undo::Name(..) | Undo::NextColId(..) | Undo::CutoverRemoved(..) => {}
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
            WalOp::PutSealedVector {
                tenant,
                col,
                slot,
                dim,
                sealed_bytes,
            } => {
                let meta = self.existing_col(*tenant, *col)?;
                let bound = meta.fingerprint.as_ref().map(|(d, _)| *d);
                if bound != Some(*dim) {
                    return Err(ContextraError::EmbeddingDimensionMismatch {
                        expected: bound.unwrap_or(0) as usize,
                        got: *dim as usize,
                    });
                }
                if slot.as_u32() >= meta.next_slot {
                    return Err(ContextraError::invalid_input(
                        "PutSealedVector for unallocated slot",
                    ));
                }
                crate::record::decode_sealed_value(sealed_bytes)?;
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
                if slot.as_u32() >= meta.next_slot || self.state.retired.contains_key(&key) {
                    return Err(ContextraError::invalid_input(format!(
                        "Retire slot {} for t:{}:c:{} is not live (next_slot {})",
                        slot.as_u32(),
                        tenant.as_u64(),
                        col.as_u32(),
                        meta.next_slot
                    )));
                }
                // Die Sequenz steht erst bei `commit` fest.
                self.state.retired.insert(key, CommitSeq::ZERO);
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
            WalOp::DropCollection { tenant, col } => {
                let col_key = (*tenant, *col);
                let old_meta = self
                    .state
                    .cols
                    .remove(&col_key)
                    .ok_or_else(|| not_found(*tenant, *col))?;
                self.undo.push(Undo::Col(col_key, Some(old_meta.clone())));

                let matching_name =
                    self.state.names.iter().find_map(|((t, name), &c)| {
                        (*t == *tenant && c == *col).then(|| name.clone())
                    });
                if let Some(name) = matching_name {
                    self.set_name((*tenant, name), None);
                }

                // Alle Quellen dieser Collection entfernen; `next_col_ids` bleibt strikt unverändert
                // (kein ABA bei Neuanlage gleichen Namens).
                let doc_keys: Vec<DocMapKey> = self
                    .state
                    .docs
                    .keys()
                    .filter(|(t, c, _)| *t == *tenant && *c == *col)
                    .cloned()
                    .collect();
                for dk in doc_keys {
                    if let Some(prev) = self.state.docs.remove(&dk) {
                        self.undo.push(Undo::Doc(dk, Some(prev)));
                    }
                }

                // Alle retirten Slots der aktiven Generation entfernen.
                let removed_retired: Vec<(SlotKey, CommitSeq)> = self
                    .state
                    .retired
                    .range((*tenant, *col, ChunkSlot(0))..=(*tenant, *col, ChunkSlot(u32::MAX)))
                    .map(|(k, s)| (*k, *s))
                    .collect();
                for (k, _) in &removed_retired {
                    self.state.retired.remove(k);
                }
                if !removed_retired.is_empty() {
                    self.undo
                        .push(Undo::RetiredRemoved(old_meta.generation, removed_retired));
                }

                if let Some(prev_cutover) = self.state.cutover_seqs.0.remove(&col_key) {
                    self.undo.push(Undo::CutoverRemoved(col_key, prev_cutover));
                }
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
                    // Die Sequenz steht erst bei `commit` fest.
                    let prev_cutover = self
                        .state
                        .cutover_seqs
                        .0
                        .insert((tenant, col), CommitSeq::ZERO);
                    self.undo.push(Undo::Cutover((tenant, col), prev_cutover));
                    let removed: Vec<(SlotKey, CommitSeq)> = self
                        .state
                        .retired
                        .range((tenant, col, ChunkSlot(0))..=(tenant, col, ChunkSlot(u32::MAX)))
                        .map(|(key, seq)| (*key, *seq))
                        .collect();
                    for (k, _) in &removed {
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
        if let Some((tenant, name)) = decode_catalog_key(key) {
            if self.state.names.contains_key(&(tenant, name.clone())) {
                self.set_name((tenant, name), None);
            }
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
                Undo::Cutover(k, Some(v)) => {
                    self.state.cutover_seqs.0.insert(k, v);
                }
                Undo::Cutover(k, None) => {
                    self.state.cutover_seqs.0.remove(&k);
                }
                Undo::CutoverRemoved(k, v) => {
                    self.state.cutover_seqs.0.insert(k, v);
                }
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

#[cfg(test)]
mod tests {
    use super::*;

    const SEQ: CommitSeq = CommitSeq::from_wire(1);

    /// Stand, den das Öffnen aus den Katalogzeilen bildet.
    fn reloaded(s: &CatalogState) -> CatalogState {
        let mut back = CatalogState::default();
        for row in s.clone().take_changed_rows().unwrap() {
            if let Some(value) = row.value {
                back.insert_row(CatalogRow::decode(&row.key, &value).unwrap())
                    .unwrap();
            }
        }
        back
    }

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
        assert_eq!(reloaded(&s), s);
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
        let back = reloaded(&s);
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
        let back = reloaded(&s);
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

    #[test]
    fn is_generation_key_matches_only_gen_keys() {
        assert!(is_generation_key(&generation_key(t(), CatalogColId(1))));
        assert!(is_generation_key(b"t:42:c:7:gen"));
        assert!(!is_generation_key(&fingerprint_key(t(), CatalogColId(1))));
        assert!(!is_generation_key(&manifest_key(
            t(),
            CatalogColId(1),
            &dk()
        )));
        assert!(!is_generation_key(b"t:1:c:1:g:0:r:\x00\x00\x00\x00"));
        assert!(!is_generation_key(b"t:1:c:1:gen:extra"));
        assert!(!is_generation_key(b""));
    }

    #[test]
    fn active_generations_tracks_cutover_seq_and_rolls_back() {
        let mut s = created();
        let col = CatalogColId(1);
        assert_eq!(s.cutover_seq(t(), col), CommitSeq::ZERO);
        assert_eq!(
            s.active_generations().get(&(t(), col)),
            Some(&(GenerationId::INITIAL, CommitSeq::ZERO))
        );

        let cutover_seq = CommitSeq::from_wire(17);
        s.apply_batch(
            cutover_seq,
            &[WalOp::KvPut {
                key: generation_key(t(), col),
                value: generation_value(GenerationId(1), 2),
            }],
        )
        .unwrap();
        assert_eq!(s.cutover_seq(t(), col), cutover_seq);
        assert_eq!(
            s.active_generations().get(&(t(), col)),
            Some(&(GenerationId(1), cutover_seq))
        );

        let shared: ActiveGenerations = Arc::new(parking_lot::RwLock::new(BTreeMap::new()));
        sync_active_generations(&shared, s.active_generations());
        assert_eq!(
            shared.read().get(&(t(), col)),
            Some(&(GenerationId(1), cutover_seq))
        );

        // Fehlgeschlagener Folge-Batch rollt auch `cutover_seq` zurück.
        let bad_ops = [
            WalOp::KvPut {
                key: generation_key(t(), col),
                value: generation_value(GenerationId(2), 0),
            },
            WalOp::Retire {
                tenant: t(),
                col,
                gen: GenerationId(2),
                slot: ChunkSlot(99),
            },
        ];
        assert!(s.apply_batch(CommitSeq::from_wire(25), &bad_ops).is_err());
        assert_eq!(s.cutover_seq(t(), col), cutover_seq);
        assert_eq!(
            s.active_generations().get(&(t(), col)),
            Some(&(GenerationId(1), cutover_seq))
        );

        // Geladener Katalog übernimmt `applied_seq` konservativ für `gen > 0`.
        let mut back = reloaded(&s);
        assert_eq!(back.cutover_seq(t(), col), CommitSeq::ZERO);
        let applied = CommitSeq::from_wire(30);
        back.init_loaded_cutover_seqs(applied);
        assert_eq!(back.cutover_seq(t(), col), applied);
        assert_eq!(
            back.active_generations().get(&(t(), col)),
            Some(&(GenerationId(1), applied))
        );
    }

    #[test]
    fn drop_collection_clears_state_keeps_next_col_id_and_emits_tombstone() {
        let mut s = created();
        let col = CatalogColId(1);
        let name = CollectionName::try_new("docs").unwrap();
        s.apply_batch(
            SEQ,
            &[
                WalOp::PutRecord {
                    tenant: t(),
                    col,
                    gen: GenerationId::INITIAL,
                    slot: ChunkSlot(0),
                    record_bytes: Bytes::new(),
                },
                WalOp::Retire {
                    tenant: t(),
                    col,
                    gen: GenerationId::INITIAL,
                    slot: ChunkSlot(0),
                },
                put_manifest(&[0], None),
            ],
        )
        .unwrap();
        assert_eq!(s.next_col_id(t()).unwrap(), CatalogColId(2));

        // Fehlgeschlagener Batch nach DropCollection rollt vollständig zurück.
        let before = s.clone();
        let bad_batch = [
            WalOp::DropCollection { tenant: t(), col },
            WalOp::Retire {
                tenant: t(),
                col,
                gen: GenerationId::INITIAL,
                slot: ChunkSlot(0),
            },
        ];
        assert!(s.apply_batch(CommitSeq::from_wire(2), &bad_batch).is_err());
        assert_eq!(s, before);

        // Atomarer Drop entfernt Name, ColMeta, Docs, Retired, behält aber `next_col_ids`.
        let drop_seq = CommitSeq::from_wire(3);
        s.apply_batch(
            drop_seq,
            &[
                WalOp::DropCollection { tenant: t(), col },
                WalOp::KvDelete {
                    key: catalog_key(t(), name.as_str()),
                },
            ],
        )
        .unwrap();
        assert_eq!(s.col_id(t(), &name), None);
        assert!(s.col(t(), col).is_none());
        assert!(s.source(t(), col, &dk()).is_none());
        assert_eq!(s.retired_seq(t(), col, ChunkSlot(0)), None);
        assert_eq!(s.next_col_id(t()).unwrap(), CatalogColId(2));

        // Schreibzugriff auf die alte Collection-ID scheitert mit NotFound.
        let stale_put = WalOp::PutRecord {
            tenant: t(),
            col,
            gen: GenerationId::INITIAL,
            slot: ChunkSlot(1),
            record_bytes: Bytes::new(),
        };
        assert!(matches!(
            s.apply_batch(CommitSeq::from_wire(4), &[stale_put]),
            Err(ContextraError::NotFound(_))
        ));

        // `take_changed_rows` liefert einen Grabstein (`None`) für `0x02 | t | col`.
        let rows = s.take_changed_rows().unwrap();
        let col_row_key = CatalogKey::Collection((t(), col)).encode();
        let col_row = rows.iter().find(|r| r.key == col_row_key).unwrap();
        assert_eq!(col_row.value, None);
        assert_eq!(col_row.seq, drop_seq);

        // Neuanlage gleichen Namens bekommt `col_id = 2` (kein ABA).
        let new_id = s.next_col_id(t()).unwrap();
        assert_eq!(new_id, CatalogColId(2));
        s.apply_batch(CommitSeq::from_wire(5), &[catalog_put(t(), &name, new_id)])
            .unwrap();
        assert_eq!(s.col_id(t(), &name), Some(CatalogColId(2)));
    }
}
