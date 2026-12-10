//! `types` — Lokale Typ- und Traitabstraktionen für Vektorsuche und Indexierung (Klasse A).
//!
//! # Zweck
//! Stellt sicher, dass `contextra-vector` als autarker Baustein ohne interne Abhängigkeiten
//! zu `contextra-ports` oder `contextra-types` funktioniert (SPEC v4.0 §4, B1–B4).
//! Bei aktiviertem transitionalen Feature `ports-compat` stehen verlustfreie Konvertierungen
//! zu den Workspace-Typen bereit.

/// Dichter Chunk-Slot-Bezeichner innerhalb einer Collection-Generation (SPEC §6.9).
pub use contextra_types::ChunkSlot;

pub use contextra_types::TxId;

/// Rohwert eines `doc_id`-Felds (u64, Plattenformat) als `ChunkSlot`.
/// `None`, wenn der Wert den dichten 32-Bit-Slotraum verlässt.
pub(crate) fn slot_from_raw(raw: u64) -> Option<ChunkSlot> {
    if raw > u64::from(u32::MAX) {
        return None;
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "oben auf u32::MAX begrenzt"
    )]
    Some(ChunkSlot(raw as u32))
}

/// Unterstützte Distanzmetriken für Vektorräume.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, Default,
)]
pub enum DistanceMetric {
    /// Kosinus-Distanz ($1 - \text{sim}$).
    #[default]
    Cosine,
    /// Euklidische Distanz ($L_2$).
    Euclidean,
    /// Skalarprodukt (Dot-Produkt, invertiert für Minimierung).
    DotProduct,
}

/// Suchergebnis mit Dokument-ID und Relevanz-Score / Distanz.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ScoredDocument {
    /// Dokument-ID des Treffers.
    pub doc_id: ChunkSlot,
    /// Ähnlichkeitswert (Score, höher ist ähnlicher).
    pub score: f32,
    /// Distanzwert (niedriger ist näher).
    pub distance: f32,
}

impl ScoredDocument {
    /// Erzeugt ein neues ScoredDocument.
    pub fn new(doc_id: ChunkSlot, score: f32, distance: f32) -> Self {
        Self {
            doc_id,
            score,
            distance,
        }
    }
}

/// Maximal zulässiges `k` für Nachbarschaftssuchen.
pub const MAX_SEARCH_K: usize = 10_000;

/// Bitmaske für Tombstone-Markierung in Sequenznummern.
pub const TOMBSTONE_BIT: u64 = 1 << 63;

pub use contextra_ports::{Clock, MetricsSink, NoopMetricsSink, Rng, SeededRng};

/// SplitMix64-Inkrement (goldener Schnitt), identisch in `contextra_ports::SeededRng`.
const SPLITMIX_GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;

/// Zufallsquelle für die HNSW-Ebenenwahl mit der bisherigen Folge des Vector-Crates (`VEC-WP-10`).
///
/// `contextra_ports::SeededRng::new(s)` liefert zuerst `mix(s + γ)`, der frühere lokale Generator
/// `mix(s)` (Seed 0 wurde auf γ abgebildet). Die Verschiebung um −γ hält Ebenen und Recall bitgleich.
pub fn layer_rng(seed: u64) -> SeededRng {
    let start = if seed == 0 { SPLITMIX_GAMMA } else { seed };
    SeededRng::new(start.wrapping_sub(SPLITMIX_GAMMA))
}

/// Laufzeitstatistik eines Vektorindex (lokale Form, Abbildung auf den Port in `compat`).
#[derive(Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize)]
pub struct VectorIndexStats {
    /// Anzahl aktiver (nicht gelöschter) Vektoren.
    pub num_vectors: usize,
    /// Geschätzter Speicherbedarf in Bytes.
    pub memory_usage_bytes: usize,
    /// Anzahl der Graph-Layer.
    pub num_layers: usize,
    /// Anteil gelöschter Knoten.
    #[serde(default)]
    pub deleted_ratio: f64,
    /// Anzahl durchgeführter Rebuilds.
    #[serde(default)]
    pub rebuild_count: u64,
}

#[cfg(test)]
mod rng_golden_tests {
    use super::*;

    /// VEC-WP-10: Die Ebenenwahl des HNSW hängt an dieser Folge (SplitMix64).
    /// Der Umstieg auf `contextra_ports::Rng` darf sie nicht verschieben.
    #[test]
    fn layer_rng_folge_unveraendert() {
        let r = layer_rng(42);
        assert_eq!(r.next_u64(), 0xa759_ea27_d472_7622);
        assert_eq!(r.next_u64(), 0xbdd7_3226_2feb_6e95);
        assert_eq!(r.next_u64(), 0x28ef_e333_b266_f103);
        let r0 = layer_rng(0);
        assert_eq!(r0.next_u64(), 0xe220_a839_7b1d_cdaf);
        assert_eq!(r0.next_u64(), 0x6e78_9e6a_a1b9_65f4);
    }
}
