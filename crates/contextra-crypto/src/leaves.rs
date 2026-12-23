//! Verzeichnis und Belegung der Schlüsseltabellen über Wurzel und Blätter (`B-307`, `D-221`).
//!
//! Enthält nie Schlüsselmaterial, nur Art, Hash, `dek_id` und Blattnummer. Reine Rechnung ohne I/O;
//! gelesen und geschrieben wird in `subject_keys`.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use crate::error::{CryptoError, Result};
use crate::kdb::{KeyTable, MAX_LEAVES, MAX_ROOT_ENTRIES, MAX_SLOT_ENTRIES, SEED_DEK_ID};

/// Fundort eines Eintrags; `leaf = None` ist die Wurzel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Location {
    pub(crate) dek_id: u32,
    pub(crate) leaf: Option<u16>,
}

/// Stand einer Blattdatei.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LeafState {
    /// Generation des gültigen Platzes.
    pub(crate) generation: u64,
    /// Zahl der Einträge.
    pub(crate) len: usize,
    /// Der andere Platz ist noch nicht genullt.
    pub(crate) stale: bool,
}

/// Alle Einträge eines Stores ohne Schlüsselmaterial.
#[derive(Debug, Default)]
pub(crate) struct Directory {
    by_name: BTreeMap<(u8, [u8; 16]), Location>,
    by_dek: BTreeMap<u32, Option<u16>>,
    /// Index = Blattnummer; die Nummern sind lückenlos.
    leaves: Vec<LeafState>,
}

impl Directory {
    /// Nimmt einen Eintrag auf. Name und `dek_id` müssen über alle Dateien eindeutig sein.
    pub(crate) fn insert(&mut self, kind: u8, id_hash: [u8; 16], at: Location) -> Result<()> {
        let name_taken = self.by_name.insert((kind, id_hash), at).is_some();
        let dek_taken = self.by_dek.insert(at.dek_id, at.leaf).is_some();
        if name_taken || dek_taken {
            return Err(CryptoError::IntegrityViolation);
        }
        Ok(())
    }

    pub(crate) fn add_table(&mut self, table: &KeyTable, leaf: Option<u16>) -> Result<()> {
        for entry in table.entries() {
            let e = entry?;
            let at = Location {
                dek_id: e.dek_id,
                leaf,
            };
            self.insert(e.kind, e.id_hash, at)?;
        }
        Ok(())
    }

    pub(crate) fn remove(&mut self, kind: u8, id_hash: &[u8; 16]) {
        if let Some(at) = self.by_name.remove(&(kind, *id_hash)) {
            self.by_dek.remove(&at.dek_id);
        }
    }

    pub(crate) fn locate(&self, kind: u8, id_hash: &[u8; 16]) -> Option<Location> {
        self.by_name.get(&(kind, *id_hash)).copied()
    }

    /// Datei, in der `dek_id` liegt; außen `None`, wenn es sie nicht gibt.
    pub(crate) fn leaf_of(&self, dek_id: u32) -> Option<Option<u16>> {
        self.by_dek.get(&dek_id).copied()
    }

    pub(crate) fn leaves(&self) -> &[LeafState] {
        &self.leaves
    }

    /// Übernimmt den Stand eines Blatts; `nr` ist ein vorhandenes oder das nächste neue Blatt.
    pub(crate) fn set_leaf(&mut self, nr: u16, state: LeafState) -> Result<()> {
        let index = usize::from(nr);
        if index == self.leaves.len() {
            self.leaves.push(state);
            return Ok(());
        }
        *self
            .leaves
            .get_mut(index)
            .ok_or(CryptoError::IntegrityViolation)? = state;
        Ok(())
    }
}

/// Ziel eines neuen Eintrags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place {
    Root,
    Leaf(u16),
    NewLeaf(u16),
}

/// Füllt der Reihe nach: Wurzel, erstes Blatt mit Platz, neues Blatt. `root_used` zählt die
/// Einträge der Wurzel ohne Blatt-KEKs.
///
/// # Errors
/// `InvalidInput`, wenn alle 509 Blätter voll sind.
pub(crate) fn place(root_used: usize, leaves: &[LeafState]) -> Result<Place> {
    if root_used < MAX_ROOT_ENTRIES {
        return Ok(Place::Root);
    }
    let full = || CryptoError::InvalidInput("keys/subjects.kdb: alle Blätter sind voll".into());
    let free = leaves.iter().position(|leaf| leaf.len < MAX_SLOT_ENTRIES);
    let nr = free.unwrap_or(leaves.len());
    if nr >= MAX_LEAVES {
        return Err(full());
    }
    let nr = u16::try_from(nr).map_err(|_| full())?;
    Ok(if free.is_some() {
        Place::Leaf(nr)
    } else {
        Place::NewLeaf(nr)
    })
}

/// Zieht aus `next`, bis eine freie Kennung kommt. Zufällig statt gezählt, damit eine widerrufene
/// Kennung nicht planmäßig wiederkehrt (einen dauerhaften Zähler gibt es nicht).
pub(crate) fn unused_dek_id(
    mut next: impl FnMut() -> Result<u32>,
    taken: impl Fn(u32) -> bool,
) -> Result<NonZeroU32> {
    loop {
        let candidate = next()?;
        if candidate == SEED_DEK_ID || taken(candidate) {
            continue;
        }
        if let Some(id) = NonZeroU32::new(candidate) {
            return Ok(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kdb::{KIND_DOCUMENT, KIND_SUBJECT};

    fn leaf(len: usize) -> LeafState {
        LeafState {
            generation: 0,
            len,
            stale: false,
        }
    }

    #[test]
    fn fuellt_wurzel_dann_erstes_freies_blatt_dann_neues() {
        let full = leaf(MAX_SLOT_ENTRIES);
        assert_eq!(place(511, &[full]).unwrap(), Place::Root);
        assert_eq!(place(512, &[]).unwrap(), Place::NewLeaf(0));
        assert_eq!(
            place(512, &[full, leaf(1_020), leaf(0)]).unwrap(),
            Place::Leaf(1)
        );
        assert_eq!(place(512, &[full, full]).unwrap(), Place::NewLeaf(2));
    }

    #[test]
    fn grenze_von_509_blaettern_ist_ein_fehler() {
        let mut leaves = vec![leaf(MAX_SLOT_ENTRIES); MAX_LEAVES - 1];
        assert_eq!(place(512, &leaves).unwrap(), Place::NewLeaf(508));
        leaves.push(leaf(MAX_SLOT_ENTRIES));
        assert!(matches!(
            place(512, &leaves),
            Err(CryptoError::InvalidInput(_))
        ));
    }

    #[test]
    fn erzwungene_dek_id_kollision_zieht_neu() {
        let mut directory = Directory::default();
        let in_leaf = |dek_id| Location {
            dek_id,
            leaf: Some(3),
        };
        directory
            .insert(KIND_SUBJECT, [1; 16], in_leaf(77))
            .unwrap();
        let mut draws = [77, 0, SEED_DEK_ID, 77, 78].into_iter();
        let id = unused_dek_id(
            || draws.next().ok_or(CryptoError::IntegrityViolation),
            |c| directory.leaf_of(c).is_some(),
        )
        .unwrap();
        assert_eq!(id.get(), 78);
        // Eine Kollision, die schon auf dem Medium steht, wird beim Aufbau abgelehnt.
        assert!(directory
            .insert(KIND_DOCUMENT, [2; 16], in_leaf(77))
            .is_err());
    }

    #[test]
    fn derselbe_name_in_zwei_dateien_wird_abgelehnt() {
        let mut directory = Directory::default();
        let at = |dek_id, leaf| Location { dek_id, leaf };
        directory
            .insert(KIND_SUBJECT, [1; 16], at(5, None))
            .unwrap();
        assert!(directory
            .insert(KIND_SUBJECT, [1; 16], at(6, Some(0)))
            .is_err());
    }
}
