//! # Modul: dibud
//!
//! **Zweck:** DiBuD (Dynamic Budgeted RRF): budgetierte RRF-Fusion über Vektor-, Text- und
//! Graph-Kanal mit zertifiziertem Präfix. Der Kanal mit der größten marginalen Obergrenze
//! `w_i / (c + d_i + 1)` wird zuerst gelesen; Gleichstand: Graph > Text > Vektor.
//! Eine Position gilt als zertifiziert, wenn kein anderer Kandidat sie mit seiner oberen
//! Schranke `F⁺` mehr einholen kann.
//!
//! Reine Berechnung: keine Uhr, kein Zufall, `BTreeMap` statt Hash-Karten (deterministisch).
//! Der Schlüssel `K` ist generisch (z. B. `ChunkSlot`).

use std::collections::BTreeMap;
use std::fmt;

use super::fusion::RRF_K;

/// Kanäle des Budgets in Indexreihenfolge `[Vektor, Text, Graph]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BudgetedChannel {
    /// Semantischer Kanal (Index 0).
    Vector,
    /// Volltext-Kanal (Index 1).
    Text,
    /// Graph-Kanal (Index 2).
    Graph,
}

impl BudgetedChannel {
    const fn index(self) -> usize {
        match self {
            Self::Vector => 0,
            Self::Text => 1,
            Self::Graph => 2,
        }
    }
}

/// Fehler der DiBuD-Fusion.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum DiBudError {
    /// Ungültiger Budget-Parameter.
    InvalidBudget(&'static str),
    /// Der Edge-Reinforcement-Wert war nicht endlich oder negativ.
    InvalidEdgeReinforcement,
}

impl fmt::Display for DiBudError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidBudget(what) => write!(f, "ungültiges DiBuD-Budget: {what}"),
            Self::InvalidEdgeReinforcement => {
                write!(f, "Edge-Reinforcement muss endlich und nicht negativ sein")
            }
        }
    }
}

impl std::error::Error for DiBudError {}

/// Budget der Fusion.
#[derive(Debug, Clone, PartialEq)]
pub struct FusionBudget {
    /// Obergrenze der Kanalzugriffe insgesamt.
    pub max_total_accesses: usize,
    /// Mindestlänge des zertifizierten Präfixes für den vorzeitigen Abbruch.
    pub min_certified_results: usize,
    /// Gewicht des Edge-Reinforcement-Bonus.
    pub edge_reinforcement_weight: f64,
    /// Kanalgewichte `[Vektor, Text, Graph]`.
    pub channel_weights: [f64; 3],
    /// Obere Schranke des Edge-Reinforcement für ungesehene Kandidaten.
    pub edge_reinforcement_upper_bound: f64,
}

impl Default for FusionBudget {
    fn default() -> Self {
        Self {
            max_total_accesses: 100,
            min_certified_results: 10,
            edge_reinforcement_weight: 0.0,
            channel_weights: [1.0; 3],
            edge_reinforcement_upper_bound: 0.0,
        }
    }
}

fn valid_weight(w: f64) -> bool {
    w.is_finite() && w >= 0.0
}

impl FusionBudget {
    /// Prüft die Parameter.
    ///
    /// # Errors
    /// [`DiBudError::InvalidBudget`] bei Null-Grenzen oder nicht endlichen/negativen Gewichten.
    pub fn validate(&self) -> Result<(), DiBudError> {
        if self.max_total_accesses == 0 {
            return Err(DiBudError::InvalidBudget("max_total_accesses >= 1"));
        }
        if self.min_certified_results == 0 {
            return Err(DiBudError::InvalidBudget("min_certified_results >= 1"));
        }
        if !self.channel_weights.iter().copied().all(valid_weight) {
            return Err(DiBudError::InvalidBudget(
                "channel_weights endlich und >= 0",
            ));
        }
        if !valid_weight(self.edge_reinforcement_weight) {
            return Err(DiBudError::InvalidBudget(
                "edge_reinforcement_weight endlich und >= 0",
            ));
        }
        if !valid_weight(self.edge_reinforcement_upper_bound) {
            return Err(DiBudError::InvalidBudget(
                "edge_reinforcement_upper_bound endlich und >= 0",
            ));
        }
        Ok(())
    }
}

/// Ergebnis der Fusion.
#[derive(Debug, Clone, PartialEq)]
pub struct DiBudOutcome<K> {
    /// Kandidaten absteigend nach unterer Schranke `F⁻`, Gleichstand aufsteigend nach Schlüssel.
    pub ranked: Vec<K>,
    /// Länge des zertifizierten Präfixes.
    pub certified_len: usize,
    /// Anzahl der Kanalzugriffe.
    pub accesses: usize,
    /// `true`, wenn `max_total_accesses` erreicht wurde.
    pub budget_exhausted: bool,
}

/// Nächster Schritt der Zustandsmaschine.
#[derive(Debug, Clone, PartialEq)]
pub enum DiBudStep<K> {
    /// Nächstes Element aus diesem Kanal lesen.
    Poll(BudgetedChannel),
    /// Fusion beendet.
    Done(DiBudOutcome<K>),
}

fn count_f64(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// Zustandsmaschine: Kanaltiefen, beobachtete Ränge und Präfix-Zertifizierung.
#[derive(Debug, Clone)]
pub struct DiBudFusionState<K> {
    depths: [usize; 3],
    exhausted: [bool; 3],
    accesses: usize,
    /// 1-basierte Ränge je Kanal.
    observed: BTreeMap<K, [Option<u32>; 3]>,
    er: BTreeMap<K, f64>,
}

impl<K: Ord + Copy> Default for DiBudFusionState<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Ord + Copy> DiBudFusionState<K> {
    /// Leerer Zustand.
    #[must_use]
    pub fn new() -> Self {
        Self {
            depths: [0; 3],
            exhausted: [false; 3],
            accesses: 0,
            observed: BTreeMap::new(),
            er: BTreeMap::new(),
        }
    }

    /// Anzahl der Kanalzugriffe.
    #[must_use]
    pub fn accesses(&self) -> usize {
        self.accesses
    }

    /// Kanaltiefen `[Vektor, Text, Graph]`.
    #[must_use]
    pub fn channel_depths(&self) -> [usize; 3] {
        self.depths
    }

    /// Erschöpfte Kanäle `[Vektor, Text, Graph]`.
    #[must_use]
    pub fn exhausted(&self) -> [bool; 3] {
        self.exhausted
    }

    /// Verarbeitet das Leseergebnis eines Kanals (`None` = Kanal erschöpft).
    ///
    /// # Errors
    /// [`DiBudError::InvalidEdgeReinforcement`], wenn `er` nicht endlich oder negativ ist.
    pub fn feed(
        &mut self,
        ch: BudgetedChannel,
        item: Option<K>,
        er: impl Fn(K) -> f64,
    ) -> Result<(), DiBudError> {
        let idx = ch.index();
        self.accesses = self.accesses.saturating_add(1);
        if let Some(depth) = self.depths.get_mut(idx) {
            *depth = depth.saturating_add(1);
        }
        let rank =
            u32::try_from(self.depths.get(idx).copied().unwrap_or(usize::MAX)).unwrap_or(u32::MAX);
        let Some(key) = item else {
            if let Some(e) = self.exhausted.get_mut(idx) {
                *e = true;
            }
            return Ok(());
        };
        if let Some(slot) = self.observed.entry(key).or_default().get_mut(idx) {
            slot.get_or_insert(rank);
        }
        if let std::collections::btree_map::Entry::Vacant(e) = self.er.entry(key) {
            let v = er(key);
            if !valid_weight(v) {
                return Err(DiBudError::InvalidEdgeReinforcement);
            }
            e.insert(v);
        }
        Ok(())
    }

    /// Marginale Obergrenze für den nächsten Lesezugriff im Kanal `idx`.
    fn marginal(&self, idx: usize, budget: &FusionBudget) -> f64 {
        let w = budget.channel_weights.get(idx).copied().unwrap_or(0.0);
        let d = self.depths.get(idx).copied().unwrap_or(0);
        w / (RRF_K + count_f64(d) + 1.0)
    }

    fn f_minus(&self, ranks: &[Option<u32>; 3], key: &K, budget: &FusionBudget) -> f64 {
        let rrf: f64 = ranks
            .iter()
            .zip(budget.channel_weights.iter())
            .filter_map(|(r, w)| r.map(|r| w / (RRF_K + f64::from(r))))
            .sum();
        rrf + budget.edge_reinforcement_weight * self.er.get(key).copied().unwrap_or(0.0)
    }

    fn open_channels<'a>(
        &'a self,
        ranks: &'a [Option<u32>; 3],
    ) -> impl Iterator<Item = usize> + 'a {
        ranks
            .iter()
            .zip(self.exhausted.iter())
            .enumerate()
            .filter(|(_, (r, e))| r.is_none() && !**e)
            .map(|(i, _)| i)
    }

    fn f_plus(&self, ranks: &[Option<u32>; 3], key: &K, budget: &FusionBudget) -> f64 {
        self.f_minus(ranks, key, budget)
            + self
                .open_channels(ranks)
                .map(|i| self.marginal(i, budget))
                .sum::<f64>()
    }

    fn f_plus_unseen(&self, budget: &FusionBudget) -> f64 {
        let open: f64 = (0..3)
            .filter(|&i| !self.exhausted.get(i).copied().unwrap_or(true))
            .map(|i| self.marginal(i, budget))
            .sum();
        open + budget.edge_reinforcement_weight * budget.edge_reinforcement_upper_bound
    }

    fn certify(&self, budget: &FusionBudget) -> (Vec<K>, usize) {
        let mut scored: Vec<(K, f64)> = self
            .observed
            .iter()
            .map(|(k, r)| (*k, self.f_minus(r, k, budget)))
            .collect();
        scored.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

        let unseen = self.f_plus_unseen(budget);
        let mut certified = 0;
        for (p, &(key_p, f_p)) in scored.iter().enumerate() {
            if f_p <= unseen {
                break;
            }
            let overtaken = scored.iter().skip(p + 1).any(|(key_y, _)| {
                let Some(ranks_y) = self.observed.get(key_y) else {
                    return false;
                };
                let f_plus_y = self.f_plus(ranks_y, key_y, budget);
                f_plus_y > f_p
                    || (f_plus_y.total_cmp(&f_p).is_eq()
                        && self.open_channels(ranks_y).next().is_some()
                        && *key_y < key_p)
            });
            if overtaken {
                break;
            }
            certified += 1;
        }
        (scored.into_iter().map(|(k, _)| k).collect(), certified)
    }

    /// Ergibt den nächsten Schritt: Kanal lesen oder Ergebnis.
    #[must_use]
    pub fn next_request(&self, budget: &FusionBudget) -> DiBudStep<K> {
        let (ranked, certified_len) = self.certify(budget);
        let max_reached = self.accesses >= budget.max_total_accesses;
        let done = DiBudOutcome {
            ranked,
            certified_len,
            accesses: self.accesses,
            budget_exhausted: max_reached,
        };
        if certified_len >= budget.min_certified_results
            || max_reached
            || self.exhausted.iter().all(|&e| e)
        {
            return DiBudStep::Done(done);
        }
        // Graph > Text > Vektor bei Gleichstand: in dieser Reihenfolge, nur echt größer ersetzt.
        let mut best: Option<(BudgetedChannel, f64)> = None;
        for ch in [
            BudgetedChannel::Graph,
            BudgetedChannel::Text,
            BudgetedChannel::Vector,
        ] {
            if self.exhausted.get(ch.index()).copied().unwrap_or(true) {
                continue;
            }
            let score = self.marginal(ch.index(), budget);
            if best.is_none_or(|(_, s)| score > s) {
                best = Some((ch, score));
            }
        }
        best.map_or(DiBudStep::Done(done), |(ch, _)| DiBudStep::Poll(ch))
    }
}

/// Führt die Fusion synchron über drei Kanal-Iteratoren aus.
///
/// # Errors
/// Ungültiges Budget oder ungültiger Edge-Reinforcement-Wert.
pub fn fuse_exact_prefix<K, I1, I2, I3>(
    vector: &mut I1,
    text: &mut I2,
    graph: &mut I3,
    edge_reinforcement: impl Fn(K) -> f64,
    budget: &FusionBudget,
) -> Result<DiBudOutcome<K>, DiBudError>
where
    K: Ord + Copy,
    I1: Iterator<Item = K>,
    I2: Iterator<Item = K>,
    I3: Iterator<Item = K>,
{
    budget.validate()?;
    let mut state = DiBudFusionState::new();
    loop {
        match state.next_request(budget) {
            DiBudStep::Poll(ch) => {
                let item = match ch {
                    BudgetedChannel::Vector => vector.next(),
                    BudgetedChannel::Text => text.next(),
                    BudgetedChannel::Graph => graph.next(),
                };
                state.feed(ch, item, &edge_reinforcement)?;
            }
            DiBudStep::Done(outcome) => return Ok(outcome),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn no_er(_: u32) -> f64 {
        0.0
    }

    #[test]
    fn budget_validierung() {
        assert!(FusionBudget::default().validate().is_ok());
        let b = FusionBudget {
            max_total_accesses: 0,
            ..FusionBudget::default()
        };
        assert!(b.validate().is_err());
        let b = FusionBudget {
            channel_weights: [1.0, f64::NAN, 1.0],
            ..FusionBudget::default()
        };
        assert!(b.validate().is_err());
    }

    #[test]
    fn gemeinsamer_treffer_gewinnt_und_wird_zertifiziert() {
        let budget = FusionBudget {
            min_certified_results: 1,
            ..FusionBudget::default()
        };
        let out = fuse_exact_prefix(
            &mut [1_u32, 2, 3].into_iter(),
            &mut [1_u32, 4, 5].into_iter(),
            &mut std::iter::empty(),
            no_er,
            &budget,
        );
        let Ok(out) = out else {
            panic!("Fusion schlug fehl")
        };
        assert_eq!(out.ranked.first(), Some(&1));
        assert!(out.certified_len >= 1);
        assert!(!out.budget_exhausted);
    }

    #[test]
    fn alle_kanaele_erschoepft_beendet() {
        let budget = FusionBudget {
            min_certified_results: 100,
            ..FusionBudget::default()
        };
        let out = fuse_exact_prefix(
            &mut [7_u32].into_iter(),
            &mut std::iter::empty(),
            &mut std::iter::empty(),
            no_er,
            &budget,
        );
        let Ok(out) = out else {
            panic!("Fusion schlug fehl")
        };
        assert_eq!(out.ranked, vec![7]);
    }

    #[test]
    fn zugriffsbudget_wird_eingehalten() {
        let budget = FusionBudget {
            max_total_accesses: 4,
            min_certified_results: 100,
            ..FusionBudget::default()
        };
        let out = fuse_exact_prefix(
            &mut (0_u32..50),
            &mut (100_u32..150),
            &mut (200_u32..250),
            no_er,
            &budget,
        );
        let Ok(out) = out else {
            panic!("Fusion schlug fehl")
        };
        assert_eq!(out.accesses, 4);
        assert!(out.budget_exhausted);
    }

    #[test]
    fn gleichstand_liest_graph_zuerst_und_ist_deterministisch() {
        let state = DiBudFusionState::<u32>::new();
        assert_eq!(
            state.next_request(&FusionBudget::default()),
            DiBudStep::Poll(BudgetedChannel::Graph)
        );
        let run = || {
            fuse_exact_prefix(
                &mut [3_u32, 1, 2].into_iter(),
                &mut [2_u32, 3, 1].into_iter(),
                &mut [1_u32, 2, 3].into_iter(),
                no_er,
                &FusionBudget {
                    min_certified_results: 3,
                    ..FusionBudget::default()
                },
            )
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn ungueltiges_edge_reinforcement_wird_abgelehnt() {
        let out = fuse_exact_prefix(
            &mut [1_u32].into_iter(),
            &mut std::iter::empty(),
            &mut std::iter::empty(),
            |_| f64::NAN,
            &FusionBudget::default(),
        );
        assert_eq!(out, Err(DiBudError::InvalidEdgeReinforcement));
    }
}
