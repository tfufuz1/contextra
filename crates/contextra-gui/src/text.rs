//! Alle Nutzertexte. Löschaussagen nur im Rahmen von `AGENTS.md` Regel 8.

use crate::api::{GuiEraseTarget, PlanSnapshot};

/// Anzeige bei fehlender Quelle.
pub const NO_SOURCE: &str = "keine Quelle gespeichert";
/// Hinweis im Modus ohne Embedder.
pub const BM25_ONLY: &str = "Kein Embedding-Provider aktiv, nur Stichwortsuche";
/// Hinweis am gesperrten Button.
pub const SINGLE_DELETE_DISABLED: &str = "Einzelne Dokumente können noch nicht vollständig \
     gelöscht werden. Löschen über Collection-Ebene ist verfügbar.";
/// Statusleiste ohne gewählte Collection.
pub const NO_COLLECTION_SELECTED: &str = "Keine Collection gewählt";
/// Suche ohne Treffer.
pub const NO_HITS: &str = "Keine Treffer";
/// Hinweis nach geänderter Datenlage.
pub const PLAN_CHANGED: &str = "Datenlage hat sich geändert, bitte Plan neu prüfen";
/// Kennzeichnung des Demo-Modus.
pub const DEMO: &str = "DEMO: erfundene Daten";

/// Text des Löschdialogs.
pub fn erase_dialog(plan: &PlanSnapshot) -> String {
    let count = match plan.documents {
        Some(n) => format!("{n} Dokumente"),
        None => "Dokumente (Anzahl nicht ermittelbar)".to_string(),
    };
    let scope = match &plan.target {
        GuiEraseTarget::Collection { collection } => format!("{count} aus „{collection}“"),
        GuiEraseTarget::Document { collection, id } => {
            format!("das Dokument „{id}“ aus „{collection}“")
        }
    };
    format!(
        "Gelöscht werden: {scope}.\n\
         Ab sofort sind diese Inhalte über Contextra nicht mehr abrufbar. Danach bereinigt \
         Contextra die aktiven Dateien dieses Datenverzeichnisses, bis der Status \
         „physisch bereinigt“ erreicht ist.\n\
         Dieser Dialog macht keine Aussagen über Sicherungen, Auslagerungsdateien des \
         Betriebssystems, Speichermedien oder rechtliche Anforderungen."
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dialog_makes_no_forbidden_claims() {
        let text = erase_dialog(&PlanSnapshot {
            target: GuiEraseTarget::Collection {
                collection: "c".into(),
            },
            rules: 1,
            documents: None,
            unprovenanced: 0,
            layers: Default::default(),
        });
        for forbidden in ["sicher gelöscht", "unwiederherstellbar", "DSGVO", "SSD"] {
            assert!(!text.contains(forbidden), "{forbidden}");
        }
        assert!(text.contains("nicht ermittelbar"));
    }
}
