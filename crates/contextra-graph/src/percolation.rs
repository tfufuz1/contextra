//! Perkolations-Gesundheitsmonitor (Gruppe 10, EPAG; wiederhergestellt aus `0c0cbcece`,
//! `restore/quarantine/10-katc-graph-vector`).
//!
//! Reine Berechnung ohne neuen Index: Gesundheit φ aus Knoten-/Kantenzahl und Auswahl von
//! Re-Bonding-Kandidaten über Cosine-Ähnlichkeit. Gegenüber dem Original ohne `async` und
//! ohne `GraphIndex`-Port: die Kantenabfrage ist ein Prädikat des Aufrufers. Das Modul
//! schreibt nichts; neue Kanten legt der Aufrufer über den Commit-Pfad an.

use std::collections::BTreeMap;

use contextra_types::EntityId;

/// Konfiguration des Perkolationsmonitors.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PercolationConfig {
    /// Kritischer Schwellenwert θ_perc. Default: 0.7.
    pub critical_threshold: f32,
    /// Ähnlichkeitsschwelle für Re-Bonding θ_bond. Default: 0.85.
    pub rebonding_similarity: f32,
    /// Maximale neue Kanten je Re-Bonding-Pass. Default: 100.
    pub max_new_edges_per_pass: usize,
}

impl Default for PercolationConfig {
    fn default() -> Self {
        Self {
            critical_threshold: 0.7,
            rebonding_similarity: 0.85,
            max_new_edges_per_pass: 100,
        }
    }
}

/// Perkolations-Gesundheit φ; `None` bei weniger als 10 Knoten.
#[must_use]
pub fn compute_percolation_health(
    active_node_count: usize,
    active_edge_count: usize,
) -> Option<f32> {
    if active_node_count < 10 {
        return None;
    }
    let n = f32::from(u16::try_from(active_node_count).unwrap_or(u16::MAX));
    let expected = n * n.ln().max(1.0);
    let e = f32::from(u16::try_from(active_edge_count).unwrap_or(u16::MAX));
    Some(e / expected)
}

/// Ob ein Re-Bonding-Pass ausgelöst werden soll.
#[must_use]
pub fn should_trigger_rebonding(health: f32, config: &PercolationConfig) -> bool {
    health < config.critical_threshold
}

fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() || a.is_empty() {
        return 0.0;
    }
    let (mut dot, mut na, mut nb) = (0.0f32, 0.0f32, 0.0f32);
    for (&x, &y) in a.iter().zip(b.iter()) {
        dot += x * y;
        na += x * x;
        nb += y * y;
    }
    if na <= 0.0 || nb <= 0.0 {
        return 0.0;
    }
    dot / (na.sqrt() * nb.sqrt())
}

/// Kandidatenpaare `(a, b, Ähnlichkeit)` ohne bestehende Kante (in beiden Richtungen
/// über `has_edge` geprüft), absteigend nach Ähnlichkeit, höchstens
/// `max_new_edges_per_pass`. Gleichstände ordnen nach Kennungen (deterministisch).
pub fn find_rebonding_candidates(
    has_edge: &mut impl FnMut(EntityId, EntityId) -> bool,
    embeddings: &BTreeMap<EntityId, Vec<f32>>,
    config: &PercolationConfig,
) -> Vec<(EntityId, EntityId, f32)> {
    let mut out = Vec::new();
    for (i, (&a, ea)) in embeddings.iter().enumerate() {
        for (&b, eb) in embeddings.iter().skip(i.saturating_add(1)) {
            let sim = cosine_similarity(ea, eb);
            if sim <= config.rebonding_similarity || has_edge(a, b) || has_edge(b, a) {
                continue;
            }
            out.push((a, b, sim));
        }
    }
    out.sort_by(|x, y| y.2.total_cmp(&x.2).then(x.0.cmp(&y.0)).then(x.1.cmp(&y.1)));
    out.truncate(config.max_new_edges_per_pass);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gesundheit_und_trigger() {
        assert!(compute_percolation_health(9, 100).is_none());
        let phi = compute_percolation_health(10, 90).unwrap();
        assert!(phi > 1.0);
        let c = PercolationConfig::default();
        assert!(!should_trigger_rebonding(phi, &c));
        assert!(should_trigger_rebonding(0.1, &c));
    }

    #[test]
    fn kandidaten_filtern_sortieren_kappen() {
        let mut emb = BTreeMap::new();
        emb.insert(EntityId::new(1), vec![1.0, 0.0, 0.0]);
        emb.insert(EntityId::new(2), vec![0.99, 0.01, 0.0]);
        emb.insert(EntityId::new(3), vec![1.0, 0.05, 0.0]);
        emb.insert(EntityId::new(4), vec![0.0, 1.0, 0.0]);
        let mut none = |_: EntityId, _: EntityId| false;
        let c = find_rebonding_candidates(&mut none, &emb, &PercolationConfig::default());
        assert_eq!(c.len(), 3);
        assert!(c.windows(2).all(|w| w[0].2 >= w[1].2));
        let mut e12 = |a: EntityId, b: EntityId| a == EntityId::new(1) && b == EntityId::new(2);
        let c = find_rebonding_candidates(&mut e12, &emb, &PercolationConfig::default());
        assert_eq!(c.len(), 2);
        let cfg = PercolationConfig {
            max_new_edges_per_pass: 1,
            ..PercolationConfig::default()
        };
        assert_eq!(find_rebonding_candidates(&mut none, &emb, &cfg).len(), 1);
    }

    #[test]
    fn cosine_randfaelle() {
        assert_eq!(cosine_similarity(&[1.0, 2.0], &[1.0]), 0.0);
        assert_eq!(cosine_similarity(&[0.0, 0.0], &[1.0, 1.0]), 0.0);
        assert!((cosine_similarity(&[1.0, 2.0], &[1.0, 2.0]) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn config_serde_roundtrip() {
        let c = PercolationConfig::default();
        let j = serde_json::to_string(&c).unwrap();
        assert_eq!(serde_json::from_str::<PercolationConfig>(&j).unwrap(), c);
    }
}
