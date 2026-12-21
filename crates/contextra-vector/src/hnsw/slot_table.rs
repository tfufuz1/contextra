//! Dichte Zuordnung `ChunkSlot` → Knotenindex (VEC-WP-10c, `F09`, SPEC §6.9).
//!
//! Slots sind je Collection-Generation dicht vergeben; deshalb reicht ein `Vec`
//! mit dem Slot als Position statt einer `BTreeMap<u64, usize>`. Suche, Einfügen
//! und Entfernen sind O(1), die Iteration läuft in Slot-Reihenfolge und ist damit
//! deterministisch.

use contextra_types::ChunkSlot;

use crate::error::{Result, VectorError};

/// Größte erlaubte Lücke zwischen aktueller Tabellenlänge und neuem Slot.
///
/// Schützt vor unbegrenztem Wachstum bei einem fehlerhaften, weit entfernten Slot
/// (z. B. `u32::MAX` würde sonst ~32 GiB anfordern).
pub const MAX_SLOT_GAP: usize = 1 << 20;

/// Dichte Tabelle `slot → node_idx`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SlotTable {
    entries: Vec<Option<usize>>,
    len: usize,
}

fn pos(slot: ChunkSlot) -> usize {
    // u32 → usize ist auf allen unterstützten Zielen (≥ 32 Bit) verlustfrei.
    slot.as_u32() as usize
}

impl SlotTable {
    /// Leere Tabelle.
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// Liefert `(aktive_slots, min_slot, max_slot)` in O(n) über die belegten Tabelleneinträge.
    pub(crate) fn active_bounds(&self) -> (usize, u32, u32) {
        let mut count = 0usize;
        let mut min_slot = u32::MAX;
        let mut max_slot = 0u32;
        for (p, entry) in self.entries.iter().enumerate() {
            if entry.is_some() {
                if let Ok(slot) = u32::try_from(p) {
                    count = count.saturating_add(1);
                    min_slot = min_slot.min(slot);
                    max_slot = max_slot.max(slot);
                }
            }
        }
        if count == 0 {
            (0, 0, 0)
        } else {
            (count, min_slot, max_slot)
        }
    }

    /// Anzahl belegter Slots.
    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.len
    }

    /// `true`, wenn kein Slot belegt ist.
    #[cfg(test)]
    pub(crate) fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Knotenindex für `slot`, falls belegt.
    #[cfg(test)]
    pub(crate) fn get(&self, slot: ChunkSlot) -> Option<usize> {
        self.entries.get(pos(slot)).copied().flatten()
    }

    /// `true`, wenn `slot` belegt ist.
    #[cfg(test)]
    pub(crate) fn contains(&self, slot: ChunkSlot) -> bool {
        self.get(slot).is_some()
    }

    /// Prüft, ob `slot` ohne Überschreiten von [`MAX_SLOT_GAP`] eingefügt werden kann.
    ///
    /// # Errors
    /// [`VectorError::InvalidInput`], wenn der Slot zu weit hinter dem Tabellenende liegt.
    pub(crate) fn check_insertable(&self, slot: ChunkSlot) -> Result<()> {
        let p = pos(slot);
        if p >= self.entries.len().saturating_add(MAX_SLOT_GAP) {
            return Err(VectorError::InvalidInput(format!(
                "slot {} liegt mehr als {MAX_SLOT_GAP} hinter dem Tabellenende {}",
                slot.as_u32(),
                self.entries.len()
            )));
        }
        Ok(())
    }

    /// Belegt `slot` mit `node_idx` und gibt den vorherigen Wert zurück.
    ///
    /// # Errors
    /// Wie [`Self::check_insertable`]; die Tabelle bleibt dann unverändert.
    pub(crate) fn insert(&mut self, slot: ChunkSlot, node_idx: usize) -> Result<Option<usize>> {
        self.check_insertable(slot)?;
        let p = pos(slot);
        if p >= self.entries.len() {
            self.entries.resize(p + 1, None);
        }
        let prev = self.entries.get_mut(p).and_then(|e| e.replace(node_idx));
        if prev.is_none() {
            self.len += 1;
        }
        Ok(prev)
    }

    /// Gibt `slot` frei und liefert den bisherigen Knotenindex.
    #[cfg(test)]
    pub(crate) fn remove(&mut self, slot: ChunkSlot) -> Option<usize> {
        let prev = self.entries.get_mut(pos(slot)).and_then(Option::take);
        if prev.is_some() {
            self.len -= 1;
            while matches!(self.entries.last(), Some(None)) {
                self.entries.pop();
            }
        }
        prev
    }

    /// Alle Paare `(slot, node_idx)` in aufsteigender Slot-Reihenfolge.
    #[cfg(test)]
    pub(crate) fn iter(&self) -> impl Iterator<Item = (ChunkSlot, usize)> + '_ {
        self.entries.iter().enumerate().filter_map(|(p, e)| {
            let idx = (*e)?;
            match u32::try_from(p) {
                Ok(raw) => Some((ChunkSlot(raw), idx)),
                Err(_) => None,
            }
        })
    }

    /// Alle belegten Knotenindizes in Slot-Reihenfolge.
    #[cfg(test)]
    pub(crate) fn values(&self) -> impl Iterator<Item = usize> + '_ {
        self.entries.iter().filter_map(|e| *e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_get_remove_roundtrip() {
        let mut t = SlotTable::new();
        assert_eq!(t.insert(ChunkSlot(3), 7).expect("insert"), None);
        assert_eq!(t.insert(ChunkSlot(0), 1).expect("insert"), None);
        assert_eq!(t.insert(ChunkSlot(3), 9).expect("insert"), Some(7));
        assert_eq!(t.len(), 2);
        assert_eq!(t.get(ChunkSlot(3)), Some(9));
        assert_eq!(t.get(ChunkSlot(1)), None);
        assert_eq!(t.get(ChunkSlot(u32::MAX)), None);
        assert_eq!(t.remove(ChunkSlot(3)), Some(9));
        assert_eq!(t.remove(ChunkSlot(3)), None);
        assert_eq!(t.len(), 1);
        assert!(t.contains(ChunkSlot(0)));
    }

    #[test]
    fn iter_is_sorted_by_slot() {
        let mut t = SlotTable::new();
        for (s, n) in [(5u32, 0usize), (1, 1), (3, 2)] {
            t.insert(ChunkSlot(s), n).expect("insert");
        }
        let got: Vec<_> = t.iter().collect();
        assert_eq!(
            got,
            vec![(ChunkSlot(1), 1), (ChunkSlot(3), 2), (ChunkSlot(5), 0)]
        );
        assert_eq!(t.values().collect::<Vec<_>>(), vec![1, 2, 0]);
    }

    #[test]
    fn far_slot_is_rejected_without_growth() {
        let mut t = SlotTable::new();
        assert!(matches!(
            t.insert(ChunkSlot(u32::MAX), 0),
            Err(VectorError::InvalidInput(_))
        ));
        assert!(t.is_empty());
        assert_eq!(t, SlotTable::new());
    }

    #[test]
    fn remove_trims_trailing_holes() {
        let mut t = SlotTable::new();
        t.insert(ChunkSlot(10), 0).expect("insert");
        t.remove(ChunkSlot(10));
        assert_eq!(t, SlotTable::new());
    }
}
