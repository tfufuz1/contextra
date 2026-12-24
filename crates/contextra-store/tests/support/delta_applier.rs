//! Applier mit echtem Delta-Freeze samt Aufbauhilfen, gemeinsam für `core` und `fault`.

use bytes::Bytes;
use contextra_ports::{
    ApplyInvariantViolation, CatalogColId, CommitApplier, CommitOutcome, CommitRequest,
    DurableBatch, FrozenCollectionView, FrozenViews, StagedOp, WalOp,
};
use contextra_store::LsmStorage;
use contextra_types::{ChunkSlot, CollectionName, CommitSeq, GenerationId, Result, TenantId};
use std::collections::BTreeMap;
use std::sync::Mutex;

pub(crate) const DIM: u32 = 8;

#[derive(Clone, Default, PartialEq, Debug)]
struct SlotState {
    ins: u64,
    ret: Option<u64>,
    vector: Option<Vec<f32>>,
    terms: BTreeMap<String, u32>,
}

/// Applier mit echtem Delta-Freeze; ein Slot-Eintrag je Collection.
#[derive(Default)]
pub(crate) struct DeltaApplier {
    slots: Mutex<BTreeMap<(TenantId, CatalogColId, u32), SlotState>>,
    pub(crate) applied: Mutex<u64>,
    /// Fingerabdruck des Text-Analyzers, den die Text-Segmente tragen.
    pub(crate) analyzer_fp: Option<u64>,
    /// Liefert zusätzlich einen Index-Snapshot (`hnsw-*.bin`) mit den Vektoren aller nicht
    /// ausgeblendeten Slots, wie ihn ein echter Index als Ableitung hielte.
    pub(crate) index_snapshot: bool,
}

type TermPostings = BTreeMap<String, Vec<(ChunkSlot, u32)>>;

impl DeltaApplier {
    fn freeze_filtered(&self, seq: CommitSeq, keep: impl Fn(&SlotState) -> bool) -> FrozenViews {
        let slots = self.slots.lock().unwrap();
        let mut cols: BTreeMap<(TenantId, CatalogColId), FrozenCollectionView> = BTreeMap::new();
        let mut next: BTreeMap<(TenantId, CatalogColId), u32> = BTreeMap::new();
        let mut postings: BTreeMap<(TenantId, CatalogColId), TermPostings> = BTreeMap::new();
        for ((t, c, s), st) in slots.iter() {
            let n = next.entry((*t, *c)).or_default();
            *n = (*n).max(s + 1);
            let view = cols
                .entry((*t, *c))
                .or_insert_with(|| FrozenCollectionView {
                    tenant: *t,
                    col: *c,
                    gen: GenerationId(0),
                    next_slot: 0,
                    vectors: Vec::new(),
                    text_postings: Vec::new(),
                    doc_lengths: Vec::new(),
                    vis_entries: Vec::new(),
                    hnsw_snapshot: None,
                    text_analyzer_fp: self.analyzer_fp,
                });
            if !keep(st) {
                continue;
            }
            let slot = ChunkSlot(*s);
            view.vis_entries.push((
                slot,
                CommitSeq::from_wire(st.ins),
                st.ret.map(CommitSeq::from_wire),
            ));
            if st.ins > seq.as_u64() {
                continue;
            }
            if let Some(v) = &st.vector {
                view.vectors.push((slot, DIM, v.clone()));
            }
            let len: u32 = st.terms.values().sum();
            view.doc_lengths.push((slot, len));
            for (term, tf) in &st.terms {
                postings
                    .entry((*t, *c))
                    .or_default()
                    .entry(term.clone())
                    .or_default()
                    .push((slot, *tf));
            }
        }
        for (k, v) in cols.iter_mut() {
            if self.index_snapshot {
                let mut bytes = Vec::new();
                for (_, st) in slots
                    .iter()
                    .filter(|((t, c, _), st)| (*t, *c) == *k && st.ret.is_none())
                {
                    for x in st.vector.iter().flatten() {
                        bytes.extend_from_slice(&x.to_le_bytes());
                    }
                }
                v.hnsw_snapshot = Some((0, Bytes::from(bytes)));
            }
            v.next_slot = next.get(k).copied().unwrap_or(0);
            if let Some(p) = postings.remove(k) {
                v.text_postings = p.into_iter().collect();
            }
        }
        FrozenViews {
            seq,
            collections: cols.into_values().collect(),
        }
    }
}

impl CommitApplier for DeltaApplier {
    fn apply_batch(
        &self,
        batch: &DurableBatch,
    ) -> std::result::Result<(), ApplyInvariantViolation> {
        let seq = batch.commit_seq.as_u64();
        let mut slots = self.slots.lock().unwrap();
        for op in &batch.ops {
            match op {
                WalOp::PutRecord {
                    tenant,
                    col,
                    slot,
                    record_bytes,
                    ..
                } => {
                    let st = slots.entry((*tenant, *col, slot.as_u32())).or_default();
                    st.ins = seq;
                    for tok in std::str::from_utf8(record_bytes)
                        .unwrap()
                        .split_whitespace()
                    {
                        *st.terms.entry(tok.to_string()).or_default() += 1;
                    }
                }
                WalOp::PutVector {
                    tenant,
                    col,
                    slot,
                    values,
                    ..
                } => {
                    let st = slots.entry((*tenant, *col, slot.as_u32())).or_default();
                    st.vector = Some(values.clone());
                }
                WalOp::Retire {
                    tenant, col, slot, ..
                } => {
                    if let Some(st) = slots.get_mut(&(*tenant, *col, slot.as_u32())) {
                        st.ret = Some(seq);
                    }
                }
                _ => {}
            }
        }
        *self.applied.lock().unwrap() = seq;
        Ok(())
    }

    fn freeze_at(&self, seq: CommitSeq) -> Result<FrozenViews> {
        Ok(self.freeze_filtered(seq, |_| true))
    }

    fn freeze_delta(&self, since: CommitSeq, seq: CommitSeq) -> Result<FrozenViews> {
        let (lo, hi) = (since.as_u64(), seq.as_u64());
        let changed = |v: u64| v > lo && v <= hi;
        Ok(self.freeze_filtered(seq, |st| changed(st.ins) || st.ret.is_some_and(changed)))
    }

    fn restore(&self, views: &FrozenViews) -> Result<()> {
        let mut slots = self.slots.lock().unwrap();
        for c in &views.collections {
            for &(slot, ins, ret) in &c.vis_entries {
                let st = slots.entry((c.tenant, c.col, slot.as_u32())).or_default();
                st.ins = ins.as_u64();
                st.ret = ret.map(|r| r.as_u64());
            }
            for (slot, _, v) in &c.vectors {
                slots
                    .entry((c.tenant, c.col, slot.as_u32()))
                    .or_default()
                    .vector = Some(v.clone());
            }
            for (term, list) in &c.text_postings {
                for &(slot, tf) in list {
                    slots
                        .entry((c.tenant, c.col, slot.as_u32()))
                        .or_default()
                        .terms
                        .insert(term.clone(), tf);
                }
            }
        }
        *self.applied.lock().unwrap() = views.seq.as_u64();
        Ok(())
    }
}

pub(crate) async fn setup(store: &LsmStorage) {
    let c = store
        .submit_commit(CommitRequest::CreateCollection {
            tenant: TenantId::SYSTEM,
            name: CollectionName::try_new("delta").unwrap(),
            expected_dim: None,
            fingerprint_bytes: None,
        })
        .await;
    assert!(matches!(c, CommitOutcome::Committed(_)), "{c:?}");
    let b = store
        .submit_commit(CommitRequest::BindFingerprint {
            tenant: TenantId::SYSTEM,
            col: CatalogColId(1),
            dim: DIM,
            fingerprint_bytes: Bytes::from_static(b"fp-8d"),
        })
        .await;
    assert!(matches!(b, CommitOutcome::Committed(_)), "{b:?}");
}

pub(crate) async fn put_chunks(store: &LsmStorage, first: u32, n: u32) {
    let ops = (first..first + n)
        .map(|i| StagedOp::PutChunk {
            tenant: TenantId::SYSTEM,
            col: CatalogColId(1),
            record_bytes: Bytes::from(format!("w{} gemeinsam", i % 97)),
            vector: Some((DIM, (0..DIM).map(|d| (i * DIM + d) as f32).collect())),
        })
        .collect();
    let o = store
        .submit_commit(CommitRequest::SubmitBatch { ops })
        .await;
    assert!(matches!(o, CommitOutcome::Committed(_)), "{o:?}");
}
