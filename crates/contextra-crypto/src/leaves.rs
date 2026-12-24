//! Verzeichnis und Belegung der Schlüsseltabellen über Wurzel und Blätter (`B-307`, `D-221`).
//!
//! Enthält nie Schlüsselmaterial, nur Art, Hash, `dek_id` und Blattnummer. Reine Rechnung ohne I/O;
//! gelesen und geschrieben wird in `subject_keys`.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use contextra_types::ContextraError;

use crate::error::{CryptoError, Result};
use crate::kdb::{
    KeyTable, KIND_HOLD, MAX_LEAVES, MAX_ROOT_ENTRIES, MAX_SLOT_ENTRIES, SEED_DEK_ID,
};

/// DEK-Plätze eines Stores: Wurzel ohne Store-DEK und Signatur-Seed, dazu alle Blätter.
const DEK_CAPACITY: usize = MAX_ROOT_ENTRIES - 2 + MAX_LEAVES * MAX_SLOT_ENTRIES;
/// So viele Plätze bleiben `Hold` vorbehalten (`D-229` Nr. 3).
const HOLD_RESERVE: usize = MAX_SLOT_ENTRIES;

fn limit_exceeded(limit: usize) -> CryptoError {
    CryptoError::Storage(ContextraError::limit_exceeded(
        limit,
        "DEK-Plätze in keys/subjects*.kdb",
    ))
}

/// Ob `added` neue DEKs der Art `kind` Platz haben; `deks` zählt alle vorhandenen DEKs, `holds` die
/// der Art `Hold`. Andere Arten lassen den noch unbelegten Teil der Hold-Reserve frei.
///
/// # Errors
/// `LimitExceeded` mit der Grenze der Art.
pub(crate) fn check_capacity(kind: u8, deks: usize, holds: usize, added: usize) -> Result<()> {
    let (limit, held_back) = if kind == KIND_HOLD {
        (DEK_CAPACITY, 0)
    } else {
        (
            DEK_CAPACITY - HOLD_RESERVE,
            HOLD_RESERVE.saturating_sub(holds),
        )
    };
    let needed = deks.saturating_add(held_back).saturating_add(added);
    if needed <= DEK_CAPACITY {
        Ok(())
    } else {
        Err(limit_exceeded(limit))
    }
}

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

/// Rückweg von der `dek_id` zum Eintrag.
#[derive(Debug, Clone, Copy)]
struct Named {
    leaf: Option<u16>,
    kind: u8,
    id_hash: [u8; 16],
}

/// Alle Einträge eines Stores ohne Schlüsselmaterial.
#[derive(Debug, Default)]
pub(crate) struct Directory {
    by_name: BTreeMap<(u8, [u8; 16]), Location>,
    by_dek: BTreeMap<u32, Named>,
    /// Index = Blattnummer; die Nummern sind lückenlos.
    leaves: Vec<LeafState>,
}

impl Directory {
    /// Nimmt einen Eintrag auf. Name und `dek_id` müssen über alle Dateien eindeutig sein.
    pub(crate) fn insert(&mut self, kind: u8, id_hash: [u8; 16], at: Location) -> Result<()> {
        let name_taken = self.by_name.insert((kind, id_hash), at).is_some();
        let named = Named {
            leaf: at.leaf,
            kind,
            id_hash,
        };
        let dek_taken = self.by_dek.insert(at.dek_id, named).is_some();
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

    /// Alle Einträge der Art `kind`, nach Hash geordnet.
    pub(crate) fn of_kind(&self, kind: u8) -> impl Iterator<Item = (&[u8; 16], Location)> {
        self.by_name
            .range((kind, [0; 16])..=(kind, [0xFF; 16]))
            .map(|((_, id_hash), at)| (id_hash, *at))
    }

    /// Zahl der DEKs, ohne Store-DEK, Signatur-Seed und Blatt-KEKs.
    pub(crate) fn dek_count(&self) -> usize {
        self.by_name.len().saturating_sub(self.leaves.len() + 2)
    }

    /// Datei, in der `dek_id` liegt; außen `None`, wenn es sie nicht gibt.
    pub(crate) fn leaf_of(&self, dek_id: u32) -> Option<Option<u16>> {
        self.by_dek.get(&dek_id).map(|n| n.leaf)
    }

    /// `(kind, id_hash)` des Eintrags mit `dek_id`.
    pub(crate) fn name_of(&self, dek_id: u32) -> Option<(u8, [u8; 16])> {
        self.by_dek.get(&dek_id).map(|n| (n.kind, n.id_hash))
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

/// Verteilt `count` neue Einträge der Reihe nach: Wurzel, Blätter mit Platz, neue Blätter. Je
/// Datei ein Posten mit ihrer Anzahl. `root_used` zählt die Einträge der Wurzel ohne Blatt-KEKs.
///
/// # Errors
/// `LimitExceeded`, wenn auch 509 Blätter nicht reichen.
pub(crate) fn plan(
    root_used: usize,
    leaves: &[LeafState],
    count: usize,
) -> Result<Vec<(Place, usize)>> {
    let mut posts = Vec::new();
    let mut rest = count;
    let mut fill = |place, free: usize| {
        let taken = free.min(rest);
        if taken > 0 {
            posts.push((place, taken));
            rest -= taken;
        }
    };
    fill(Place::Root, MAX_ROOT_ENTRIES.saturating_sub(root_used));
    let lens = leaves.iter().map(|leaf| Some(leaf.len));
    let new = std::iter::repeat(None);
    for (nr, len) in (0u16..).zip(lens.chain(new)).take(MAX_LEAVES) {
        match len {
            Some(len) => fill(Place::Leaf(nr), MAX_SLOT_ENTRIES.saturating_sub(len)),
            None => fill(Place::NewLeaf(nr), MAX_SLOT_ENTRIES),
        }
    }
    if rest == 0 {
        Ok(posts)
    } else {
        Err(limit_exceeded(DEK_CAPACITY))
    }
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
    fn fuellt_wurzel_dann_freie_blaetter_dann_neue() {
        let full = leaf(MAX_SLOT_ENTRIES);
        assert_eq!(plan(511, &[full], 1).unwrap(), [(Place::Root, 1)]);
        assert_eq!(plan(512, &[], 1).unwrap(), [(Place::NewLeaf(0), 1)]);
        assert_eq!(
            plan(512, &[full, leaf(1_020), leaf(0)], 1).unwrap(),
            [(Place::Leaf(1), 1)]
        );
        assert_eq!(
            plan(512, &[full, full], 1).unwrap(),
            [(Place::NewLeaf(2), 1)]
        );
        assert_eq!(
            plan(511, &[leaf(1_019), full], 1_025).unwrap(),
            [
                (Place::Root, 1),
                (Place::Leaf(0), 2),
                (Place::NewLeaf(2), 1_021),
                (Place::NewLeaf(3), 1),
            ]
        );
        assert!(plan(2, &[], 0).unwrap().is_empty());
    }

    fn limit_of(result: Result<impl std::fmt::Debug>) -> Option<usize> {
        match result {
            Err(CryptoError::Storage(ContextraError::LimitExceeded(d))) => Some(d.limit),
            _ => None,
        }
    }

    #[test]
    fn grenze_von_509_blaettern_ist_ein_fehler() {
        let mut leaves = vec![leaf(MAX_SLOT_ENTRIES); MAX_LEAVES - 1];
        assert_eq!(plan(512, &leaves, 1).unwrap(), [(Place::NewLeaf(508), 1)]);
        leaves.push(leaf(MAX_SLOT_ENTRIES));
        assert_eq!(limit_of(plan(512, &leaves, 1)), Some(DEK_CAPACITY));
    }

    #[test]
    fn andere_arten_lassen_die_hold_reserve_frei() {
        assert_eq!((DEK_CAPACITY, HOLD_RESERVE), (520_199, 1_021));
        check_capacity(KIND_DOCUMENT, 0, 0, 519_178).unwrap();
        assert_eq!(
            limit_of(check_capacity(KIND_DOCUMENT, 0, 0, 519_179)),
            Some(519_178)
        );
        // Belegte Hold-Plätze verbrauchen die Reserve, nicht den Platz der anderen Arten.
        check_capacity(KIND_SUBJECT, 1_000, 1_000, 518_178).unwrap();
        assert!(check_capacity(KIND_SUBJECT, 1_000, 1_000, 519_179).is_err());
        check_capacity(KIND_HOLD, 519_178, 0, 1_021).unwrap();
        assert_eq!(
            limit_of(check_capacity(KIND_HOLD, 519_178, 0, 1_022)),
            Some(520_199)
        );
        assert!(check_capacity(KIND_DOCUMENT, 0, 0, usize::MAX).is_err());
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
