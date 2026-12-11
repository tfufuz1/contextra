//! # Modul: search::supersede
//!
//! **Zweck:** SUPERSEDES-Ausschluss vor Top-k (`E-53`).
//!
//! Regeln nach SPEC §8.7 (`E-53`):
//! 1. Ein unter `seq` ersetztes Dokument ist in keinem Signal Kandidat, unabhängig davon,
//!    ob die ersetzende Fassung zur Anfrage passt. Der Ausschluss wirkt vor Top-k.
//! 2. Löschen der Quelle belebt nichts; nur das Entfernen des Links. Fehlt das Ziel, gibt
//!    es nichts auszuschließen.
//! 3. Sichtrechte der Quelle zählen nicht. Die Mandantengrenze ist strukturell: Jede Sicht
//!    gehört genau einem Mandanten.
//! 4. Ersetzt ist nicht gelöscht: `include_superseded` überspringt den Ausschluss (Scope).

use std::collections::BTreeMap;

use contextra_store::record::DocumentManifest;
use contextra_types::DocKey;
use roaring::RoaringBitmap;

/// Berechnet die Bitmap aller Chunk-Slots von Dokumenten, die ein Ersetzungs-Link trifft.
///
/// Bewusst ohne Sichtbarkeit der Quelle (Regeln 2 und 3): Ob die ersetzende Fassung
/// gelöscht oder für den Anfragenden unsichtbar ist, ändert die Ausschlussmenge nicht.
pub fn compute_superseded_slots(
    manifests: &BTreeMap<DocKey, DocumentManifest>,
    supersedes_map: &BTreeMap<DocKey, Vec<DocKey>>,
) -> RoaringBitmap {
    let mut excluded = RoaringBitmap::new();
    for target_key in supersedes_map.values().flatten() {
        if let Some(target_manifest) = manifests.get(target_key) {
            for &slot in &target_manifest.chunk_slots {
                excluded.insert(slot.0);
            }
        }
    }
    excluded
}

/// `E-53`-Regeln auf Ebene der Ausschlussmenge (portiert aus `tests/supersedes_semantics.rs`,
/// engine `PLAN.md` Schritt 7). Die Mandantengrenze ist strukturell: Jede Sicht gehört
/// genau einem Mandanten, `manifests` und `supersedes` stammen aus derselben Sicht.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use contextra_store::record::ManifestSource;
    use contextra_types::{ChunkSlot, GenerationId};

    fn key(s: &str) -> DocKey {
        DocKey::try_new(s.as_bytes().to_vec()).unwrap()
    }

    fn manifest(slots: &[u32]) -> DocumentManifest {
        DocumentManifest {
            content_hash: [0; 32],
            chunk_count: u32::try_from(slots.len()).unwrap(),
            chunk_slots: slots.iter().map(|&s| ChunkSlot(s)).collect(),
            gen: GenerationId(1),
            source: ManifestSource {
                uri: "mem://d".to_owned(),
                mime: "text/plain".to_owned(),
                pages: 1,
            },
            acl_labels: Default::default(),
            embedding_fingerprint: Vec::new(),
            ingested_at_ms: 0,
            version: 1,
        }
    }

    fn corpus(with_source: bool) -> BTreeMap<DocKey, DocumentManifest> {
        let mut m = BTreeMap::new();
        m.insert(key("old"), manifest(&[1, 2]));
        m.insert(key("other"), manifest(&[3]));
        if with_source {
            m.insert(key("new"), manifest(&[4]));
        }
        m
    }

    fn links() -> BTreeMap<DocKey, Vec<DocKey>> {
        BTreeMap::from([(key("new"), vec![key("old")])])
    }

    /// Regel 1: Ersetzung ist Eigenschaft des Korpus, alle Slots des Ziels fallen weg.
    #[test]
    fn superseded_target_loses_all_slots() {
        let ex = compute_superseded_slots(&corpus(true), &links());
        assert_eq!(ex.iter().collect::<Vec<_>>(), [1, 2]);
    }

    /// Regel 2: Löschen der Quelle belebt nichts; nur das Entfernen des Links.
    #[test]
    fn deleting_the_source_does_not_revive_the_target() {
        let ex = compute_superseded_slots(&corpus(false), &links());
        assert_eq!(ex.iter().collect::<Vec<_>>(), [1, 2]);
        let unlinked = compute_superseded_slots(&corpus(false), &BTreeMap::new());
        assert!(unlinked.is_empty());
    }

    /// Regel 3: Die Ausschlussmenge hängt nicht von den Sichtrechten des Anfragenden ab;
    /// die Funktion bekommt keine Sichtbarkeit und damit keine ACL-Sicht der Quelle.
    /// Regel 2 (Ziel gelöscht): ein Link auf ein fehlendes Manifest schließt nichts aus.
    #[test]
    fn missing_target_excludes_nothing() {
        let mut c = corpus(true);
        c.remove(&key("old"));
        assert!(compute_superseded_slots(&c, &links()).is_empty());
    }
}
