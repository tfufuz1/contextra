//! # Modul: search::supersede
//!
//! **Zweck:** SUPERSEDES-Ausschluss vor Top-k (`E-53`).
//!
//! Regeln:
//! 1. Ein Dokument `A`, das durch ein sichtbares Dokument `B` im selben Mandanten
//!    ersetzt (`supersedes`) wird, ist vor Top-k auszuschließen (außer `include_superseded`).
//! 2. Ersetzung wirkt niemals über Mandantengrenzen hinweg (`E-53`).
//! 3. Ist das ersetzende Dokument `B` selbst nicht sichtbar (z. B. gelöscht oder
//!    für den Principal unsichtbar), bleibt `A` sichtbar.

use std::collections::BTreeMap;

use contextra_store::record::DocumentManifest;
use contextra_types::DocKey;
use roaring::RoaringBitmap;

/// Berechnet die Bitmap aller Chunk-Slots, die durch ein sichtbares Dokument
/// desselben Mandanten ersetzt (`superseded`) werden.
pub fn compute_superseded_slots(
    manifests: &BTreeMap<DocKey, DocumentManifest>,
    supersedes_map: &BTreeMap<DocKey, Vec<DocKey>>,
    visible_slots: &RoaringBitmap,
) -> RoaringBitmap {
    let mut excluded = RoaringBitmap::new();

    for (superseding_doc, targets) in supersedes_map {
        let Some(manifest) = manifests.get(superseding_doc) else {
            continue;
        };
        // Nur sichtbare Dokumente dürfen andere Dokumente ersetzen.
        let is_visible = manifest
            .chunk_slots
            .iter()
            .any(|s| visible_slots.contains(s.0));
        if !is_visible {
            continue;
        }
        for target_key in targets {
            if let Some(target_manifest) = manifests.get(target_key) {
                for &slot in &target_manifest.chunk_slots {
                    excluded.insert(slot.0);
                }
            }
        }
    }

    excluded
}
