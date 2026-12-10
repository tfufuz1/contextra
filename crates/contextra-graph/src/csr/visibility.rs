//! Sichtbarkeit einer Kante (`D-150`, `I-GRA-5`).
//!
//! # Zweck
//! Eine Kante ist sichtbar, wenn ihr Quelldokument im Abfrageumfang (`SourceScope`) liegt
//! und, falls angefragt, ihr Geschäftszeitfenster den Zeitpunkt enthält. Der Graph führt
//! keine eigenen Tombstones und keine Transaktionsfenster.

use contextra_ports::SourceScope;

use super::types::EdgePayload;

/// Prüft das Geschäftszeitfenster `[von, bis)`; offene Grenzen gelten als unbeschränkt.
#[inline]
pub(crate) fn is_edge_visible_business(
    business_valid_from: Option<i64>,
    business_valid_to: Option<i64>,
    business_as_of: i64,
) -> bool {
    business_valid_from.is_none_or(|vf| vf <= business_as_of)
        && business_valid_to.is_none_or(|vt| business_as_of < vt)
}

/// Prüft Herkunft und (optional) Geschäftszeit einer Kante.
///
/// Die Geschäftszeit wird nur ausgewertet, wenn `as_of_business` gesetzt ist und die
/// Kante mindestens eine Grenze trägt.
#[inline]
pub(crate) fn is_edge_visible(
    edge: &EdgePayload,
    scope: &dyn SourceScope,
    as_of_business: Option<i64>,
) -> bool {
    if !scope.allows(edge.source_doc_id) {
        return false;
    }
    match as_of_business {
        Some(at) if edge.business_valid_from.is_some() || edge.business_valid_to.is_some() => {
            is_edge_visible_business(edge.business_valid_from, edge.business_valid_to, at)
        }
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use contextra_ports::{AllSources, AllowedSources};
    use contextra_types::DocId;

    fn kante(source: Option<u64>, von: Option<i64>, bis: Option<i64>) -> EdgePayload {
        EdgePayload {
            target: 0,
            weight: 1.0,
            business_valid_from: von,
            business_valid_to: bis,
            source_doc_id: source.map(DocId::new),
        }
    }

    #[test]
    fn sichtbarkeit_folgt_allein_der_herkunft() {
        let erlaubt = AllowedSources([DocId::new(1)].into_iter().collect());
        assert!(is_edge_visible(&kante(Some(1), None, None), &erlaubt, None));
        assert!(!is_edge_visible(
            &kante(Some(2), None, None),
            &erlaubt,
            None
        ));
        assert!(!is_edge_visible(&kante(None, None, None), &erlaubt, None));
        assert!(is_edge_visible(&kante(None, None, None), &AllSources, None));
    }

    #[test]
    fn geschaeftszeit_gilt_halboffen_und_nur_wenn_angefragt() {
        let k = kante(None, Some(10), Some(20));
        assert!(is_edge_visible(&k, &AllSources, None));
        assert!(!is_edge_visible(&k, &AllSources, Some(9)));
        assert!(is_edge_visible(&k, &AllSources, Some(10)));
        assert!(!is_edge_visible(&k, &AllSources, Some(20)));
        assert!(is_edge_visible(
            &kante(None, None, None),
            &AllSources,
            Some(5)
        ));
    }
}
