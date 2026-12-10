//! Abgeleitete RAM-Sichten je Collection-Generation (`SPEC §6.9`, §5.2).

use super::vis_table::VisTable;
use contextra_ports::FrozenCollectionView;
use contextra_store::record::DocumentManifest;
use contextra_types::{CatalogColId, ChunkSlot, CommitSeq, DocKey, GenerationId, TenantId};
use parking_lot::RwLock;
use roaring::RoaringBitmap;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

/// Veränderliche Sekundärsichten einer [`CollectionView`] (Single-Writer durch Applier-Task).
#[derive(Default)]
pub(crate) struct CollectionViewState {
    /// Slots mit vorhandenem Vektor (`PutVector` empfangen).
    pub(crate) has_vector: RoaringBitmap,
    /// Als tainted markierte Slots (`RecordFlags::tainted`).
    pub(crate) tainted: RoaringBitmap,
    /// ACL-Bitmap je Label: `label -> Slots mit diesem Label`.
    pub(crate) acl_by_label: BTreeMap<String, RoaringBitmap>,
    /// Slots ohne ACL-Label (für jeden Principal sichtbar, `D-54`).
    pub(crate) no_acl: RoaringBitmap,
    /// Vektor-Tail im RAM (`slot -> (dim, f32-Vektor)`).
    pub(crate) vec_tail: BTreeMap<ChunkSlot, (u32, Vec<f32>)>,
    /// Text-Tail im RAM (`slot -> deterministisch tokenisierte Terme`).
    pub(crate) text_tail: BTreeMap<ChunkSlot, Vec<String>>,
    /// Aktuelle Dokument-Manifeste (`doc_key -> DocumentManifest`).
    pub(crate) manifests: BTreeMap<DocKey, DocumentManifest>,
    /// SUPERSEDES-Beziehungen (`ersetzendes_doc -> [ersetzte_docs]`, `E-53`).
    pub(crate) supersedes: BTreeMap<DocKey, Vec<DocKey>>,
}

impl CollectionViewState {
    /// Übernimmt ein Manifest und setzt die ACL-Zuordnung seiner Slots neu (`D-54`).
    pub(crate) fn index_manifest(&mut self, doc_key: DocKey, manifest: DocumentManifest) {
        for &slot in &manifest.chunk_slots {
            let raw = slot.as_u32();
            self.no_acl.remove(raw);
            for bm in self.acl_by_label.values_mut() {
                bm.remove(raw);
            }
            if manifest.acl_labels.is_empty() {
                self.no_acl.insert(raw);
            } else {
                for label in &manifest.acl_labels {
                    self.acl_by_label
                        .entry(label.clone())
                        .or_default()
                        .insert(raw);
                }
            }
        }
        self.manifests.insert(doc_key, manifest);
    }
}

/// Abgeleitete Sicht einer Collection-Generation.
pub(crate) struct CollectionView {
    pub(crate) tenant: TenantId,
    pub(crate) col: CatalogColId,
    pub(crate) gen: GenerationId,
    pub(crate) vis: VisTable,
    pub(crate) next_slot: AtomicU32,
    pub(crate) total_slots: AtomicU64,
    pub(crate) retired_slots: AtomicU64,
    pub(crate) state: RwLock<CollectionViewState>,
}

impl CollectionView {
    pub(crate) fn new(tenant: TenantId, col: CatalogColId, gen: GenerationId) -> Self {
        Self {
            tenant,
            col,
            gen,
            vis: VisTable::new(),
            next_slot: AtomicU32::new(0),
            total_slots: AtomicU64::new(0),
            retired_slots: AtomicU64::new(0),
            state: RwLock::new(CollectionViewState::default()),
        }
    }

    /// Aktualisiert `next_slot` monoton auf mindestens `slot + 1`.
    pub(crate) fn observe_slot(&self, slot: ChunkSlot) {
        let candidate = slot.as_u32().saturating_add(1);
        self.next_slot.fetch_max(candidate, Ordering::AcqRel);
    }

    /// Anteil zurückgezogener Slots in dieser Generation (für den `compact`-Auslöser, `D-95`).
    pub(crate) fn retired_ratio(&self) -> f64 {
        let total = self.total_slots.load(Ordering::Acquire);
        if total == 0 {
            return 0.0;
        }
        let retired = self.retired_slots.load(Ordering::Acquire);
        (retired as f64) / (total as f64)
    }

    /// Erzeugt eine eingefrorene Kopie dieser Collection-Sicht bei `seq` für V4-Flush.
    ///
    /// `since = None`: Vollstand (`freeze_at`). `since = Some(s)`: nur das Delta `(s, seq]`
    /// (`freeze_delta`, WPS-04): Nutzdaten der in `(s, seq]` eingefügten Slots und die
    /// Sichtbarkeitseinträge der darin eingefügten oder zurückgezogenen Slots.
    pub(crate) fn freeze(&self, seq: CommitSeq, since: Option<CommitSeq>) -> FrozenCollectionView {
        let next_slot = self.next_slot.load(Ordering::Acquire);
        let after_since = |s: CommitSeq| since.is_none_or(|b| s > b);
        let mut vis_entries = self.vis.snapshot_entries(seq, next_slot);
        vis_entries.retain(|(_, ins, ret)| after_since(*ins) || ret.is_some_and(after_since));
        let in_view = |slot: ChunkSlot| {
            self.vis
                .ins(slot)
                .is_some_and(|i| i <= seq && after_since(i))
        };
        let st = self.state.read();

        let vectors: Vec<(ChunkSlot, u32, Vec<f32>)> = st
            .vec_tail
            .iter()
            .filter(|(&slot, _)| in_view(slot))
            .map(|(&slot, (dim, vals))| (slot, *dim, vals.clone()))
            .collect();

        let mut postings_map: BTreeMap<String, Vec<(ChunkSlot, u32)>> = BTreeMap::new();
        let mut doc_lengths: Vec<(ChunkSlot, u32)> = Vec::new();
        for (&slot, tokens) in &st.text_tail {
            if !in_view(slot) {
                continue;
            }
            let len_u32 = u32::try_from(tokens.len()).unwrap_or(u32::MAX);
            doc_lengths.push((slot, len_u32));
            let mut tf_map: BTreeMap<&str, u32> = BTreeMap::new();
            for tok in tokens {
                let entry = tf_map.entry(tok.as_str()).or_insert(0);
                *entry = entry.saturating_add(1);
            }
            for (term, tf) in tf_map {
                postings_map
                    .entry(term.to_string())
                    .or_default()
                    .push((slot, tf));
            }
        }
        let text_postings = postings_map.into_iter().collect();

        FrozenCollectionView {
            tenant: self.tenant,
            col: self.col,
            gen: self.gen,
            next_slot,
            vectors,
            text_postings,
            doc_lengths,
            vis_entries,
            hnsw_snapshot: None,
        }
    }
}

/// Deterministische, I/O-freie Tokenisierung für den Applier-Text-Tail.
pub(crate) fn tokenize_deterministic(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase)
        .collect()
}
