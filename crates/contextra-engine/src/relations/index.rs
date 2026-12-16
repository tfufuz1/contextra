//! Speicherresidenter Relationsindex einer Collection-Sicht, abgeleitet aus den Records.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use contextra_store::record::ChunkRecord;
use contextra_types::DocKey;
use contextra_types::{ChunkSlot, CommitSeq};
use roaring::RoaringBitmap;

use super::{ChunkRelations, Relation, RelationHit, TimeScope, RELATIONS_KEY};

#[derive(Debug, Clone)]
struct Entry {
    doc_key: DocKey,
    chunk_index: u32,
    data: Arc<ChunkRelations>,
    retired_at: Option<CommitSeq>,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct RelationIndex {
    by_slot: BTreeMap<u32, Entry>,
    by_entity: BTreeMap<String, RoaringBitmap>,
    by_source: BTreeMap<DocKey, RoaringBitmap>,
}

impl RelationIndex {
    pub(crate) fn insert(
        &mut self,
        slot: ChunkSlot,
        record: &ChunkRecord,
    ) -> contextra_types::Result<()> {
        let Some(value) = record.metadata.get(RELATIONS_KEY) else {
            return Ok(());
        };
        let data = Arc::new(ChunkRelations::decode(value)?);
        self.put(
            slot.as_u32(),
            Entry {
                doc_key: record.doc_key.clone(),
                chunk_index: record.chunk_index,
                data,
                retired_at: None,
            },
        );
        Ok(())
    }

    fn put(&mut self, slot: u32, entry: Entry) {
        for relation in &entry.data.relations {
            for member in &relation.members {
                self.by_entity
                    .entry(member.clone())
                    .or_default()
                    .insert(slot);
            }
        }
        for source in &entry.data.derived_from {
            self.by_source
                .entry(source.clone())
                .or_default()
                .insert(slot);
        }
        self.by_slot.insert(slot, entry);
    }

    pub(crate) fn retire(&mut self, slot: ChunkSlot, seq: CommitSeq) {
        if let Some(entry) = self.by_slot.get_mut(&slot.as_u32()) {
            entry.retired_at.get_or_insert(seq);
        }
    }

    pub(crate) fn remap(&self, moved: &BTreeMap<u32, u32>) -> Self {
        let mut out = Self::default();
        for (from, to) in moved {
            if let Some(entry) = self.by_slot.get(from) {
                out.put(*to, entry.clone());
            }
        }
        out
    }

    /// Löschpfad: entfernt Einträge, deren Retire kein angemeldeter Leser mehr unterläuft.
    pub(crate) fn purge_dead_now(&mut self, oldest_reader: Option<CommitSeq>) {
        let dead: Vec<u32> = self
            .by_slot
            .iter()
            .filter(|(_, e)| {
                e.retired_at
                    .is_some_and(|r| oldest_reader.is_none_or(|o| r <= o))
            })
            .map(|(slot, _)| *slot)
            .collect();
        for slot in dead {
            let Some(entry) = self.by_slot.remove(&slot) else {
                continue;
            };
            for relation in &entry.data.relations {
                for member in &relation.members {
                    drop_slot(&mut self.by_entity, member, slot);
                }
            }
            for source in &entry.data.derived_from {
                drop_slot(&mut self.by_source, source, slot);
            }
        }
    }

    /// Relationen mit `entity` als Mitglied, beschränkt auf `allowed` und `time`.
    pub(crate) fn touching<'a>(
        &'a self,
        entity: &'a str,
        allowed: &'a RoaringBitmap,
        time: &'a TimeScope,
    ) -> impl Iterator<Item = (&'a Relation, &'a DocKey, u32)> + 'a {
        self.by_entity
            .get(entity)
            .into_iter()
            .flat_map(|slots| slots.iter())
            .filter(move |slot| allowed.contains(*slot))
            .filter_map(move |slot| self.by_slot.get(&slot))
            .flat_map(move |entry| {
                entry
                    .data
                    .relations
                    .iter()
                    .filter(move |r| r.members.iter().any(|m| m == entity) && time.admits(r))
                    .map(move |r| (r, &entry.doc_key, entry.chunk_index))
            })
    }

    pub(crate) fn hits(
        &self,
        entity: &str,
        allowed: &RoaringBitmap,
        time: &TimeScope,
    ) -> Vec<RelationHit> {
        self.touching(entity, allowed, time)
            .map(|(relation, doc_key, chunk_index)| RelationHit {
                relation: relation.clone(),
                doc_key: doc_key.clone(),
                chunk_index,
            })
            .collect()
    }

    /// Dokumente, von denen mindestens ein Chunk in `slots` aus `source` abgeleitet ist.
    pub(crate) fn dependents(&self, source: &DocKey, slots: &RoaringBitmap) -> BTreeSet<DocKey> {
        self.by_source
            .get(source)
            .into_iter()
            .flat_map(|bm| bm.iter())
            .filter(|slot| slots.contains(*slot))
            .filter_map(|slot| self.by_slot.get(&slot))
            .map(|entry| entry.doc_key.clone())
            .collect()
    }
}

fn drop_slot<K, Q>(map: &mut BTreeMap<K, RoaringBitmap>, key: &Q, slot: u32)
where
    K: Ord + std::borrow::Borrow<Q>,
    Q: Ord + ?Sized,
{
    if let Some(bm) = map.get_mut(key) {
        bm.remove(slot);
        if bm.is_empty() {
            map.remove(key);
        }
    }
}
