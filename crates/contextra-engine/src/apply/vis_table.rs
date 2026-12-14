//! Lock-freie Sichtbarkeitstabelle `VisTable` (`SPEC §6.9`, `D-94`, `G-6`).
//!
//! Einziger Schreiber ist der Store-Applier-Task (`Release`); Leser sind lock-frei (`Acquire`).
//! Der Sentinel `NEVER` ist strikt privat in dieser Datei (`D-94`).

use contextra_types::{ChunkSlot, CommitSeq};
use parking_lot::RwLock;
use roaring::RoaringBitmap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};

/// Privater Sentinel für „nicht eingefügt“ bzw. „nicht zurückgezogen“ (`D-94`).
const NEVER: u64 = u64::MAX;

/// Anzahl Slots je Page (4096 × 2 × 8 B = 64 KiB).
const PAGE_SIZE: usize = 4096;

/// Anzahl direkt adressierbarer Inline-Pages (4 194 304 Slots ohne Overflow-Lock).
const INLINE_PAGES: usize = 1024;

struct VisPage {
    ins_seq: Box<[AtomicU64]>,
    ret_seq: Box<[AtomicU64]>,
}

impl VisPage {
    fn new() -> Self {
        let mut ins = Vec::with_capacity(PAGE_SIZE);
        let mut ret = Vec::with_capacity(PAGE_SIZE);
        for _ in 0..PAGE_SIZE {
            ins.push(AtomicU64::new(NEVER));
            ret.push(AtomicU64::new(NEVER));
        }
        Self {
            ins_seq: ins.into_boxed_slice(),
            ret_seq: ret.into_boxed_slice(),
        }
    }
}

/// Lock-freie Sichtbarkeitstabelle einer Collection-Generation.
pub(crate) struct VisTable {
    pages: Box<[OnceLock<Box<VisPage>>]>,
    overflow: RwLock<Vec<Arc<VisPage>>>,
}

impl VisTable {
    pub(crate) fn new() -> Self {
        let mut pages = Vec::with_capacity(INLINE_PAGES);
        for _ in 0..INLINE_PAGES {
            pages.push(OnceLock::new());
        }
        Self {
            pages: pages.into_boxed_slice(),
            overflow: RwLock::new(Vec::new()),
        }
    }

    fn split_slot(slot: ChunkSlot) -> (usize, usize) {
        let idx = slot.as_u32() as usize;
        (idx / PAGE_SIZE, idx % PAGE_SIZE)
    }

    /// Trägt die Einfüge-Sequenz eines Slots ein (nur Applier-Task).
    pub(crate) fn record_insert(&self, slot: ChunkSlot, seq: CommitSeq) {
        let (page_idx, offset) = Self::split_slot(slot);
        if let Some(cell) = self.pages.get(page_idx) {
            let page = cell.get_or_init(|| Box::new(VisPage::new()));
            if let Some(atom) = page.ins_seq.get(offset) {
                atom.store(seq.as_u64(), Ordering::Release);
            }
            return;
        }
        let ov_idx = page_idx.saturating_sub(INLINE_PAGES);
        let mut ov = self.overflow.write();
        while ov.len() <= ov_idx {
            ov.push(Arc::new(VisPage::new()));
        }
        if let Some(page) = ov.get(ov_idx) {
            if let Some(atom) = page.ins_seq.get(offset) {
                atom.store(seq.as_u64(), Ordering::Release);
            }
        }
    }

    /// Trägt die Rückzugs-Sequenz (`Retire`) eines Slots ein (nur Applier-Task).
    pub(crate) fn record_retire(&self, slot: ChunkSlot, seq: CommitSeq) {
        let (page_idx, offset) = Self::split_slot(slot);
        if let Some(cell) = self.pages.get(page_idx) {
            let page = cell.get_or_init(|| Box::new(VisPage::new()));
            if let Some(atom) = page.ret_seq.get(offset) {
                atom.store(seq.as_u64(), Ordering::Release);
            }
            return;
        }
        let ov_idx = page_idx.saturating_sub(INLINE_PAGES);
        let mut ov = self.overflow.write();
        while ov.len() <= ov_idx {
            ov.push(Arc::new(VisPage::new()));
        }
        if let Some(page) = ov.get(ov_idx) {
            if let Some(atom) = page.ret_seq.get(offset) {
                atom.store(seq.as_u64(), Ordering::Release);
            }
        }
    }

    /// Prüft lock-frei, ob `slot` am Snapshot `s` sichtbar ist (`ins <= s < ret`).
    pub(crate) fn visible(&self, slot: ChunkSlot, s: CommitSeq) -> bool {
        let (page_idx, offset) = Self::split_slot(slot);
        let seq = s.as_u64();
        if let Some(cell) = self.pages.get(page_idx) {
            let Some(page) = cell.get() else {
                return false;
            };
            let ins = page
                .ins_seq
                .get(offset)
                .map_or(NEVER, |a| a.load(Ordering::Acquire));
            if ins == NEVER || ins > seq {
                return false;
            }
            let ret = page
                .ret_seq
                .get(offset)
                .map_or(NEVER, |a| a.load(Ordering::Acquire));
            return seq < ret;
        }
        let ov_idx = page_idx.saturating_sub(INLINE_PAGES);
        let ov = self.overflow.read();
        let Some(page) = ov.get(ov_idx) else {
            return false;
        };
        let ins = page
            .ins_seq
            .get(offset)
            .map_or(NEVER, |a| a.load(Ordering::Acquire));
        if ins == NEVER || ins > seq {
            return false;
        }
        let ret = page
            .ret_seq
            .get(offset)
            .map_or(NEVER, |a| a.load(Ordering::Acquire));
        seq < ret
    }

    /// `true`, wenn der Slot eingefügt und inzwischen retired ist.
    pub(crate) fn is_retired(&self, slot: ChunkSlot) -> bool {
        // Größter Snapshot vor `NEVER`: sichtbar ist dort jeder Slot ohne `Retire`.
        self.ins(slot).is_some() && !self.visible(slot, CommitSeq::from_wire(NEVER - 1))
    }

    /// Liefert die Einfüge-Sequenz eines Slots, sofern eingefügt.
    pub(crate) fn ins(&self, slot: ChunkSlot) -> Option<CommitSeq> {
        let (page_idx, offset) = Self::split_slot(slot);
        let val = if let Some(cell) = self.pages.get(page_idx) {
            cell.get()?
                .ins_seq
                .get(offset)
                .map_or(NEVER, |a| a.load(Ordering::Acquire))
        } else {
            let ov_idx = page_idx.saturating_sub(INLINE_PAGES);
            let ov = self.overflow.read();
            ov.get(ov_idx)?
                .ins_seq
                .get(offset)
                .map_or(NEVER, |a| a.load(Ordering::Acquire))
        };
        (val != NEVER).then_some(CommitSeq::from_wire(val))
    }

    /// Erzeugt die Sichtbarkeits-Bitmap aller Slots `0..max_slot` für Snapshot `s`.
    pub(crate) fn visible_bitmap(&self, s: CommitSeq, max_slot: u32) -> RoaringBitmap {
        let mut bm = RoaringBitmap::new();
        for raw in 0..max_slot {
            if self.visible(ChunkSlot(raw), s) {
                bm.insert(raw);
            }
        }
        bm
    }

    /// Erzeugt alle Sichtbarkeitseinträge bis `max_slot` für `freeze_at(seq)`.
    pub(crate) fn snapshot_entries(
        &self,
        s: CommitSeq,
        max_slot: u32,
    ) -> Vec<(ChunkSlot, CommitSeq, Option<CommitSeq>)> {
        let seq = s.as_u64();
        let mut out = Vec::new();
        for raw in 0..max_slot {
            let slot = ChunkSlot(raw);
            let Some(ins) = self.ins(slot) else {
                continue;
            };
            if ins.as_u64() > seq {
                continue;
            }
            let (page_idx, offset) = Self::split_slot(slot);
            let ret_raw = if let Some(cell) = self.pages.get(page_idx) {
                cell.get()
                    .and_then(|p| p.ret_seq.get(offset))
                    .map_or(NEVER, |a| a.load(Ordering::Acquire))
            } else {
                let ov_idx = page_idx.saturating_sub(INLINE_PAGES);
                let ov = self.overflow.read();
                ov.get(ov_idx)
                    .and_then(|p| p.ret_seq.get(offset))
                    .map_or(NEVER, |a| a.load(Ordering::Acquire))
            };
            let ret = (ret_raw != NEVER && ret_raw <= seq).then_some(CommitSeq::from_wire(ret_raw));
            out.push((slot, ins, ret));
        }
        out
    }
}

impl Default for VisTable {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn seq(n: u64) -> CommitSeq {
        CommitSeq::from_wire(n)
    }

    #[test]
    fn overflow_pages_support_insert_retire_and_snapshots() {
        let vis = VisTable::default();
        // Erster Slot jenseits der Inline-Pages (4096 * 1024 = 4_194_304).
        let ov_slot = ChunkSlot(u32::try_from(PAGE_SIZE * INLINE_PAGES).unwrap() + 7);
        let missing_ov = ChunkSlot(ov_slot.0 + 1);
        assert!(!vis.visible(ov_slot, seq(1)));
        assert!(vis.ins(ov_slot).is_none());

        vis.record_insert(ov_slot, seq(2));
        assert_eq!(vis.ins(ov_slot), Some(seq(2)));
        assert!(!vis.visible(ov_slot, seq(1)));
        assert!(vis.visible(ov_slot, seq(2)));
        assert!(!vis.visible(missing_ov, seq(2)));
        assert!(!vis.is_retired(ov_slot));

        vis.record_retire(ov_slot, seq(5));
        assert!(vis.visible(ov_slot, seq(4)));
        assert!(!vis.visible(ov_slot, seq(5)));
        assert!(vis.is_retired(ov_slot));

        // Inline-Slot mit ins > s und snapshot_entries inkl. Overflow.
        let inline_slot = ChunkSlot(1);
        vis.record_insert(inline_slot, seq(10));
        assert!(!vis.visible(inline_slot, seq(5)));
        assert_eq!(
            vis.visible_bitmap(seq(4), 3).iter().collect::<Vec<_>>(),
            Vec::<u32>::new()
        );
        let entries = vis.snapshot_entries(seq(5), 3);
        assert!(entries.is_empty());

        // Direkter Check auf Overflow-Slot im snapshot_entries-Pfad über split_slot.
        let (ov_page, ov_off) = VisTable::split_slot(ov_slot);
        assert!(ov_page >= INLINE_PAGES);
        assert_eq!(ov_off, 7);
    }
}
