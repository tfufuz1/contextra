//! N-äre Hyperkanten (Gruppe 01, EPAG; wiederhergestellt aus `ba8a1832b`,
//! `restore/quarantine/01-hyperedges`).
//!
//! Reines Datenmodell ohne eigene Persistenz: [`encode_put`] und [`encode_delete`] liefern
//! [`GraphKvOp`]; geschrieben wird ausschließlich über den Commit des Aufrufers
//! (`CommitApplier`-Naht, `GX-11`). Das Format `CGH3` ist ein eigener Datensatz unter
//! `__graph:hyperedge:`; `STORE_FORMAT`, `MFW5` und `CSG2` bleiben unberührt.
//!
//! Gegenüber dem Original: kein `bincode`/`scc`, kein globaler Sperrregister, deterministische
//! `BTreeMap`, Zero-Panic. Rollen werden als `u32` geführt; der Name→ID-Index
//! ([`RoleInterner`]) ist eine reine Hilfsstruktur des Aufrufers.

use std::collections::{BTreeMap, BTreeSet};

use contextra_types::{DocId, EntityId, TxId};

use crate::codec::CodecError;
use crate::csr::GraphKvOp;

/// Schlüsselpräfix einer Hyperkante.
pub const HYPEREDGE_PREFIX: &[u8] = b"__graph:hyperedge:";
/// Magic eines Hyperkanten-Datensatzes.
pub const HYPEREDGE_MAGIC: [u8; 4] = *b"CGH3";
const VERSION: u8 = 1;
/// Obergrenze der Teilnehmer je Hyperkante (schützt Dekodierer und Speicher).
pub const MAX_PARTICIPANTS: usize = 1024;
/// Obergrenze untergeordneter Hyperkanten.
pub const MAX_CHILDREN: usize = 4096;

/// Kennung einer Hyperkante.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HyperEdgeId(pub u64);

/// Kennung einer Rolle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RoleId(pub u32);

/// Bindung einer Entität an eine Rolle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RoleBinding {
    /// Rolle der Entität.
    pub role: RoleId,
    /// Gebundene Entität.
    pub entity: EntityId,
}

/// Fehler beim Validieren einer Hyperkante.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum HyperEdgeError {
    /// Weniger als zwei Teilnehmer.
    #[error("Hyperkante braucht mindestens 2 Teilnehmer, gefunden {found}")]
    InsufficientParticipants {
        /// Anzahl der vorhandenen Teilnehmer.
        found: usize,
    },
    /// Zu viele Teilnehmer oder Kinder.
    #[error("Hyperkante überschreitet Obergrenze: {0}")]
    TooLarge(&'static str),
    /// Gewicht nicht endlich oder negativ.
    #[error("ungültiges Gewicht {0}")]
    InvalidWeight(f32),
    /// Kante enthält sich selbst als Kind.
    #[error("Hyperkante {0} enthält sich selbst als Kind")]
    SelfChild(u64),
    /// Dieselbe Entität ist zweimal an dieselbe Rolle gebunden.
    #[error("doppelte Rollenbindung")]
    DuplicateBinding,
    /// Gültigkeitsfenster verkehrt (von > bis).
    #[error("Gültigkeitsfenster verkehrt")]
    InvalidWindow,
}

/// Hyperkante: Prädikat über zwei oder mehr rollengebundene Entitäten.
#[derive(Debug, Clone, PartialEq)]
pub struct HyperEdge {
    /// Eindeutige Kennung.
    pub id: HyperEdgeId,
    /// Prädikat (frei wählbarer Hash/ID des Aufrufers).
    pub predicate: u64,
    /// Teilnehmer, sortiert und ohne Duplikate.
    pub participants: Vec<RoleBinding>,
    /// Gewicht (endlich, ≥ 0).
    pub weight: f32,
    /// Fachliche Gültigkeit von (Unix-ms).
    pub business_valid_from: Option<i64>,
    /// Fachliche Gültigkeit bis (Unix-ms).
    pub business_valid_to: Option<i64>,
    /// Quelldokument; Voraussetzung für die Löschkaskade.
    pub source_doc_id: Option<DocId>,
    /// Untergeordnete Hyperkanten (Abstraktionsebene), sortiert.
    pub child_edge_ids: Vec<HyperEdgeId>,
    /// Transaktionsfenster (nur im Speicher, wird nicht kodiert, wie bei Kanten ab `G5`).
    pub tx_valid_from: Option<TxId>,
}

impl HyperEdge {
    /// Legt eine Hyperkante an; Teilnehmer werden sortiert und dedupliziert, dann validiert.
    ///
    /// # Errors
    /// Siehe [`HyperEdge::validate`].
    pub fn new(
        id: HyperEdgeId,
        predicate: u64,
        mut participants: Vec<RoleBinding>,
        weight: f32,
    ) -> Result<Self, HyperEdgeError> {
        let before = participants.len();
        participants.sort();
        participants.dedup();
        if participants.len() != before {
            return Err(HyperEdgeError::DuplicateBinding);
        }
        let edge = Self {
            id,
            predicate,
            participants,
            weight,
            business_valid_from: None,
            business_valid_to: None,
            source_doc_id: None,
            child_edge_ids: Vec::new(),
            tx_valid_from: None,
        };
        edge.validate()?;
        Ok(edge)
    }

    /// Prüft die Invarianten.
    ///
    /// # Errors
    /// Weniger als 2 Teilnehmer, Obergrenzen, Gewicht, Selbstbezug oder verkehrtes Fenster.
    pub fn validate(&self) -> Result<(), HyperEdgeError> {
        if self.participants.len() < 2 {
            return Err(HyperEdgeError::InsufficientParticipants {
                found: self.participants.len(),
            });
        }
        if self.participants.len() > MAX_PARTICIPANTS {
            return Err(HyperEdgeError::TooLarge("Teilnehmer"));
        }
        if self.child_edge_ids.len() > MAX_CHILDREN {
            return Err(HyperEdgeError::TooLarge("Kinder"));
        }
        if !self.weight.is_finite() || self.weight < 0.0 {
            return Err(HyperEdgeError::InvalidWeight(self.weight));
        }
        if self.child_edge_ids.contains(&self.id) {
            return Err(HyperEdgeError::SelfChild(self.id.0));
        }
        if let (Some(from), Some(to)) = (self.business_valid_from, self.business_valid_to) {
            if from > to {
                return Err(HyperEdgeError::InvalidWindow);
            }
        }
        Ok(())
    }

    /// Alle beteiligten Entitäten, aufsteigend und ohne Duplikate.
    #[must_use]
    pub fn entities(&self) -> Vec<EntityId> {
        self.participants
            .iter()
            .map(|p| p.entity)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }
}

/// Schlüssel `__graph:hyperedge:{id}` (dezimal).
#[must_use]
pub fn hyperedge_key(id: HyperEdgeId) -> Vec<u8> {
    let mut key = HYPEREDGE_PREFIX.to_vec();
    key.extend_from_slice(id.0.to_string().as_bytes());
    key
}

/// Kodiert eine Hyperkante als `CGH3`.
#[must_use]
pub fn encode(edge: &HyperEdge) -> Vec<u8> {
    let mut out = Vec::with_capacity(64 + edge.participants.len() * 12);
    out.extend_from_slice(&HYPEREDGE_MAGIC);
    out.push(VERSION);
    out.extend_from_slice(&edge.id.0.to_le_bytes());
    out.extend_from_slice(&edge.predicate.to_le_bytes());
    out.extend_from_slice(&edge.weight.to_le_bytes());
    put_opt(&mut out, edge.business_valid_from);
    put_opt(&mut out, edge.business_valid_to);
    put_opt(
        &mut out,
        edge.source_doc_id
            .map(|d| i64::from_le_bytes(d.inner().to_le_bytes())),
    );
    out.extend_from_slice(
        &u32::try_from(edge.participants.len())
            .unwrap_or(u32::MAX)
            .to_le_bytes(),
    );
    for p in &edge.participants {
        out.extend_from_slice(&p.role.0.to_le_bytes());
        out.extend_from_slice(&p.entity.inner().to_le_bytes());
    }
    out.extend_from_slice(
        &u32::try_from(edge.child_edge_ids.len())
            .unwrap_or(u32::MAX)
            .to_le_bytes(),
    );
    for c in &edge.child_edge_ids {
        out.extend_from_slice(&c.0.to_le_bytes());
    }
    out
}

/// Dekodiert `CGH3`; defekte oder unvalidierte Datensätze sind `Corrupt`.
///
/// # Errors
/// [`CodecError::Incompatible`] bei fremdem Magic/Version, sonst [`CodecError::Corrupt`].
pub fn decode(bytes: &[u8]) -> Result<HyperEdge, CodecError> {
    let corrupt = |what: &str| CodecError::Corrupt(format!("Hyperkante: {what}").into());
    let mut r = Cursor { bytes, pos: 0 };
    let magic: [u8; 4] = r.array().ok_or_else(|| corrupt("zu kurz"))?;
    if magic != HYPEREDGE_MAGIC {
        return Err(CodecError::Incompatible("fremdes Hyperkanten-Magic".into()));
    }
    let version = r.array::<1>().ok_or_else(|| corrupt("zu kurz"))?;
    if version != [VERSION] {
        return Err(CodecError::Incompatible(
            "unbekannte Hyperkanten-Version".into(),
        ));
    }
    let id = HyperEdgeId(u64::from_le_bytes(r.array().ok_or_else(|| corrupt("id"))?));
    let predicate = u64::from_le_bytes(r.array().ok_or_else(|| corrupt("prädikat"))?);
    let weight = f32::from_le_bytes(r.array().ok_or_else(|| corrupt("gewicht"))?);
    let from = r.opt().ok_or_else(|| corrupt("von"))?;
    let to = r.opt().ok_or_else(|| corrupt("bis"))?;
    let doc = r.opt().ok_or_else(|| corrupt("quelle"))?;
    let n = u32::from_le_bytes(r.array().ok_or_else(|| corrupt("teilnehmer"))?) as usize;
    if n > MAX_PARTICIPANTS {
        return Err(corrupt("zu viele Teilnehmer"));
    }
    let mut participants = Vec::with_capacity(n);
    for _ in 0..n {
        let role = u32::from_le_bytes(r.array().ok_or_else(|| corrupt("rolle"))?);
        let entity = u64::from_le_bytes(r.array().ok_or_else(|| corrupt("entität"))?);
        participants.push(RoleBinding {
            role: RoleId(role),
            entity: EntityId::new(entity),
        });
    }
    let m = u32::from_le_bytes(r.array().ok_or_else(|| corrupt("kinder"))?) as usize;
    if m > MAX_CHILDREN {
        return Err(corrupt("zu viele Kinder"));
    }
    let mut child_edge_ids = Vec::with_capacity(m);
    for _ in 0..m {
        child_edge_ids.push(HyperEdgeId(u64::from_le_bytes(
            r.array().ok_or_else(|| corrupt("kind"))?,
        )));
    }
    if r.pos != bytes.len() {
        return Err(corrupt("Restbytes"));
    }
    let edge = HyperEdge {
        id,
        predicate,
        participants,
        weight,
        business_valid_from: from,
        business_valid_to: to,
        source_doc_id: doc.map(|d| DocId::new(u64::from_le_bytes(d.to_le_bytes()))),
        child_edge_ids,
        tx_valid_from: None,
    };
    edge.validate().map_err(|e| corrupt(&e.to_string()))?;
    Ok(edge)
}

/// Schreiboperation zum Anlegen oder Überschreiben (der Aufrufer committet sie).
#[must_use]
pub fn encode_put(edge: &HyperEdge) -> GraphKvOp {
    GraphKvOp::Put {
        key: hyperedge_key(edge.id),
        value: encode(edge),
    }
}

/// Schreiboperation zum Entfernen.
#[must_use]
pub fn encode_delete(id: HyperEdgeId) -> GraphKvOp {
    GraphKvOp::Delete {
        key: hyperedge_key(id),
    }
}

fn put_opt(out: &mut Vec<u8>, v: Option<i64>) {
    match v {
        Some(x) => {
            out.push(1);
            out.extend_from_slice(&x.to_le_bytes());
        }
        None => out.push(0),
    }
}

struct Cursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl Cursor<'_> {
    fn array<const N: usize>(&mut self) -> Option<[u8; N]> {
        let end = self.pos.checked_add(N)?;
        let Ok(out) = <[u8; N]>::try_from(self.bytes.get(self.pos..end)?) else {
            return None;
        };
        self.pos = end;
        Some(out)
    }

    /// `None` = Lesefehler, `Some(None)` = Option leer.
    fn opt(&mut self) -> Option<Option<i64>> {
        match self.array::<1>()? {
            [0] => Some(None),
            [1] => Some(Some(i64::from_le_bytes(self.array()?))),
            _ => None,
        }
    }
}

/// Rollen-Namensindex (deterministisch, nicht threadsicher; der Aufrufer sperrt).
#[derive(Debug, Default, Clone)]
pub struct RoleInterner {
    forward: BTreeMap<String, RoleId>,
    backward: BTreeMap<RoleId, String>,
}

impl RoleInterner {
    /// Leerer Index.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Liefert die ID zum Namen und vergibt bei Bedarf die nächste fortlaufende.
    pub fn get_or_intern(&mut self, name: &str) -> RoleId {
        if let Some(id) = self.forward.get(name) {
            return *id;
        }
        let id = RoleId(u32::try_from(self.forward.len()).unwrap_or(u32::MAX));
        self.forward.insert(name.to_owned(), id);
        self.backward.insert(id, name.to_owned());
        id
    }

    /// Name zu einer ID.
    #[must_use]
    pub fn resolve(&self, id: RoleId) -> Option<&str> {
        self.backward.get(&id).map(String::as_str)
    }

    /// Anzahl der Rollen.
    #[must_use]
    pub fn len(&self) -> usize {
        self.forward.len()
    }

    /// `true`, wenn leer.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.forward.is_empty()
    }
}

/// Speicherindex der Hyperkanten mit Entitäts-Rückindex.
#[derive(Debug, Default, Clone)]
pub struct HyperEdgeIndex {
    edges: BTreeMap<HyperEdgeId, HyperEdge>,
    by_entity: BTreeMap<EntityId, BTreeSet<HyperEdgeId>>,
}

impl HyperEdgeIndex {
    /// Leerer Index.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Fügt eine Hyperkante ein (ersetzt eine gleiche ID samt Rückindex).
    ///
    /// # Errors
    /// Validierungsfehler der Kante.
    pub fn insert(&mut self, edge: HyperEdge) -> Result<(), HyperEdgeError> {
        edge.validate()?;
        self.remove(edge.id);
        for e in edge.entities() {
            self.by_entity.entry(e).or_default().insert(edge.id);
        }
        self.edges.insert(edge.id, edge);
        Ok(())
    }

    /// Entfernt eine Hyperkante.
    pub fn remove(&mut self, id: HyperEdgeId) -> Option<HyperEdge> {
        let edge = self.edges.remove(&id)?;
        for e in edge.entities() {
            if let Some(set) = self.by_entity.get_mut(&e) {
                set.remove(&id);
                if set.is_empty() {
                    self.by_entity.remove(&e);
                }
            }
        }
        Some(edge)
    }

    /// Hyperkante nach ID.
    #[must_use]
    pub fn get(&self, id: HyperEdgeId) -> Option<&HyperEdge> {
        self.edges.get(&id)
    }

    /// IDs aller Hyperkanten, an denen die Entität beteiligt ist (aufsteigend).
    #[must_use]
    pub fn of_entity(&self, entity: EntityId) -> Vec<HyperEdgeId> {
        self.by_entity
            .get(&entity)
            .map(|s| s.iter().copied().collect())
            .unwrap_or_default()
    }

    /// IDs aller Hyperkanten mit dieser Quelle (für die Löschkaskade).
    #[must_use]
    pub fn of_source(&self, doc: DocId) -> Vec<HyperEdgeId> {
        self.edges
            .values()
            .filter(|e| e.source_doc_id == Some(doc))
            .map(|e| e.id)
            .collect()
    }

    /// Löscht alle Hyperkanten einer Entität und liefert je Kante die Löschoperation.
    /// Der Aufrufer committet die Operationen (Löschnaht, `ErasureLayer`).
    pub fn remove_entity(&mut self, entity: EntityId) -> Vec<GraphKvOp> {
        self.of_entity(entity)
            .into_iter()
            .filter_map(|id| self.remove(id).map(|e| encode_delete(e.id)))
            .collect()
    }

    /// Anzahl der Hyperkanten.
    #[must_use]
    pub fn len(&self) -> usize {
        self.edges.len()
    }

    /// `true`, wenn leer.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.edges.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn bind(role: u32, e: u64) -> RoleBinding {
        RoleBinding {
            role: RoleId(role),
            entity: EntityId::new(e),
        }
    }

    fn edge(id: u64) -> HyperEdge {
        HyperEdge::new(
            HyperEdgeId(id),
            7,
            vec![bind(1, 10), bind(2, 20), bind(1, 30)],
            0.5,
        )
        .expect("gültig")
    }

    #[test]
    fn weniger_als_zwei_teilnehmer_ist_fehler() {
        let r = HyperEdge::new(HyperEdgeId(1), 0, vec![bind(1, 1)], 1.0);
        assert!(matches!(
            r,
            Err(HyperEdgeError::InsufficientParticipants { found: 1 })
        ));
    }

    #[test]
    fn nan_inf_negativ_werden_abgelehnt() {
        for w in [f32::NAN, f32::INFINITY, -0.1] {
            let r = HyperEdge::new(HyperEdgeId(1), 0, vec![bind(1, 1), bind(1, 2)], w);
            assert!(matches!(r, Err(HyperEdgeError::InvalidWeight(_))), "{w}");
        }
    }

    #[test]
    fn doppelte_bindung_und_selbstkind_werden_abgelehnt() {
        let r = HyperEdge::new(HyperEdgeId(1), 0, vec![bind(1, 1), bind(1, 1)], 1.0);
        assert_eq!(r, Err(HyperEdgeError::DuplicateBinding));
        let mut e = edge(5);
        e.child_edge_ids.push(HyperEdgeId(5));
        assert_eq!(e.validate(), Err(HyperEdgeError::SelfChild(5)));
    }

    #[test]
    fn roundtrip_und_restart() {
        let mut e = edge(9);
        e.business_valid_from = Some(-5);
        e.business_valid_to = Some(100);
        e.source_doc_id = Some(DocId::new(42));
        e.child_edge_ids = vec![HyperEdgeId(1), HyperEdgeId(2)];
        let GraphKvOp::Put { key, value } = encode_put(&e) else {
            panic!("Put erwartet");
        };
        assert_eq!(key, b"__graph:hyperedge:9");
        assert_eq!(decode(&value), Ok(e));
    }

    #[test]
    fn defekte_datensaetze_sind_corrupt() {
        let bytes = encode(&edge(1));
        for cut in 0..bytes.len() {
            assert!(decode(&bytes[..cut]).is_err(), "cut {cut}");
        }
        let mut extra = bytes.clone();
        extra.push(0);
        assert!(matches!(decode(&extra), Err(CodecError::Corrupt(_))));
        let mut fremd = bytes;
        fremd[0] = b'X';
        assert!(matches!(decode(&fremd), Err(CodecError::Incompatible(_))));
    }

    #[test]
    fn nan_gewicht_im_datensatz_ist_corrupt() {
        let mut bytes = encode(&edge(1));
        bytes[21..25].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(matches!(decode(&bytes), Err(CodecError::Corrupt(_))));
    }

    #[test]
    fn index_rueckindex_und_entitaetsloeschung() {
        let mut idx = HyperEdgeIndex::new();
        idx.insert(edge(1)).expect("ok");
        idx.insert(edge(2)).expect("ok");
        assert_eq!(
            idx.of_entity(EntityId::new(10)),
            vec![HyperEdgeId(1), HyperEdgeId(2)]
        );
        let ops = idx.remove_entity(EntityId::new(20));
        assert_eq!(ops.len(), 2);
        assert!(idx.is_empty());
        assert!(
            idx.of_entity(EntityId::new(10)).is_empty(),
            "Rückindex bereinigt"
        );
    }

    #[test]
    fn quelle_findet_kaskade() {
        let mut idx = HyperEdgeIndex::new();
        let mut e = edge(1);
        e.source_doc_id = Some(DocId::new(3));
        idx.insert(e).expect("ok");
        idx.insert(edge(2)).expect("ok");
        assert_eq!(idx.of_source(DocId::new(3)), vec![HyperEdgeId(1)]);
    }

    #[test]
    fn rollen_index_ist_stabil() {
        let mut r = RoleInterner::new();
        let a = r.get_or_intern("Agent");
        assert_eq!(r.get_or_intern("Agent"), a);
        assert_eq!(r.resolve(a), Some("Agent"));
        assert_eq!(r.len(), 1);
    }

    proptest! {
        #[test]
        fn roundtrip_beliebig(
            id in any::<u64>(),
            pred in any::<u64>(),
            w in 0.0f32..1e6,
            parts in proptest::collection::btree_set((any::<u32>(), any::<u64>()), 2..20),
        ) {
            let p = parts.into_iter().map(|(r, e)| bind(r, e)).collect();
            let e = HyperEdge::new(HyperEdgeId(id), pred, p, w).expect("gültig");
            prop_assert_eq!(decode(&encode(&e)), Ok(e));
        }

        #[test]
        fn dekodierer_paniert_nie(bytes in proptest::collection::vec(any::<u8>(), 0..200)) {
            let _ = decode(&bytes);
        }
    }
}
