//! Indiziertes Register bestätigter Schreibvorgänge für die SSI-Validierung (D-40, E-45).
//!
//! Invarianten:
//! - `exact[k]` ist nie leer, aufsteigend und duplikatfrei: **alle** noch nicht
//!   geprunten Commit-Sequenzen von `k`. Nur so lässt sich ein jüngerer Commit
//!   zurücknehmen, ohne den älteren zu verlieren.
//! - `(k, s)` steht genau dann in `by_seq[s]`, wenn `s` in `exact[k]` steht.
//! - Ein vergröberter Bucket liegt unter seiner größten Sequenz und deckt
//!   `seq_lo..=seq_hi` ab.
//! - `exact_count` / `coarse_count` zählen `(k, s)`-Paare bzw. Präfixe.
//!
//! Keine Operation durchläuft die gesamte Historie.

use bytes::Bytes;
use std::collections::{BTreeMap, VecDeque};
use std::ops::Bound;

/// Höchstzahl an Präfixen, auf die ein vergröberter Bucket verdichtet wird.
const PREFIXES_PER_BUCKET: usize = 2;

#[derive(Debug, Clone)]
pub(crate) struct CoarseBucket {
    seq_lo: u64,
    prefixes: Vec<Bytes>,
}

/// Grund eines Konflikts.
pub(crate) struct Hit<'a> {
    pub(crate) commit_seq: u64,
    pub(crate) matched: &'a [u8],
    pub(crate) coarse: bool,
}

#[derive(Debug, Default)]
pub(crate) struct CommittedWrites {
    exact: BTreeMap<Bytes, VecDeque<u64>>,
    by_seq: BTreeMap<u64, Vec<Bytes>>,
    coarse_by_seq: BTreeMap<u64, CoarseBucket>,
    exact_count: usize,
    coarse_count: usize,
    /// Operationszähler (WP-M0): besuchte Historien-Elemente.
    #[cfg(all(test, not(contextra_loom)))]
    pub(crate) visits: std::sync::atomic::AtomicUsize,
}

/// Verdichtet Schlüssel auf höchstens `max_prefixes` gemeinsame Präfixe.
///
/// Jeder Eingabeschlüssel beginnt mit mindestens einem Ergebnis (0 % False Negatives).
fn coarsen_keys_to_prefixes(mut keys: Vec<Bytes>, max_prefixes: usize) -> Vec<Bytes> {
    keys.sort_unstable();
    keys.dedup();
    if keys.len() <= max_prefixes {
        return keys;
    }
    let chunk_size = keys.len().div_ceil(max_prefixes.max(1));
    let mut prefixes: Vec<Bytes> = Vec::with_capacity(max_prefixes);
    for chunk in keys.chunks(chunk_size) {
        // Sortiert: der LCP des Chunks ist der LCP von erstem und letztem Element.
        let (Some(first), Some(last)) = (chunk.first(), chunk.last()) else {
            continue;
        };
        let common = first
            .iter()
            .zip(last.iter())
            .take_while(|(a, b)| a == b)
            .count();
        let prefix = first.slice(..common);
        if prefix.is_empty() {
            return vec![prefix];
        }
        if !prefixes.contains(&prefix) {
            prefixes.push(prefix);
        }
    }
    prefixes
}

impl CommittedWrites {
    #[inline]
    fn visit(&self) {
        #[cfg(all(test, not(contextra_loom)))]
        self.visits
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    /// Belegte Einträge in O(1).
    pub(crate) fn len(&self) -> usize {
        self.exact_count + self.coarse_count
    }

    pub(crate) fn insert(&mut self, key: Bytes, seq: u64) {
        let history = self.exact.entry(key.clone()).or_default();
        // Registrierung kommt fast immer aufsteigend; sonst binär einsortieren.
        let position = match history.back() {
            Some(&newest) if newest >= seq => match history.binary_search(&seq) {
                Ok(_) => return,
                Err(position) => position,
            },
            _ => history.len(),
        };
        history.insert(position, seq);
        self.by_seq.entry(seq).or_default().push(key);
        self.exact_count += 1;
    }

    /// Entfernt `seq` aus der Historie von `key`.
    fn unlink(&mut self, key: &[u8], seq: u64) {
        self.visit();
        let Some(history) = self.exact.get_mut(key) else {
            return;
        };
        if let Ok(position) = history.binary_search(&seq) {
            history.remove(position);
            self.exact_count = self.exact_count.saturating_sub(1);
        }
        if history.is_empty() {
            self.exact.remove(key);
        }
    }

    /// Nimmt die Registrierungen mit `first <= seq <= last` zurück.
    ///
    /// Ein vergröberter Bucket, der auch Sequenzen außerhalb abdeckt, bleibt
    /// konservativ erhalten.
    pub(crate) fn forget_range(&mut self, first: u64, last: u64) -> usize {
        if first > last {
            return 0;
        }
        let before = self.len();
        let seqs: Vec<u64> = self.by_seq.range(first..=last).map(|(&s, _)| s).collect();
        for seq in seqs {
            for key in self.by_seq.remove(&seq).unwrap_or_default() {
                self.unlink(&key, seq);
            }
        }
        let coarse: Vec<u64> = self
            .coarse_by_seq
            .range(first..=last)
            .filter(|(_, bucket)| bucket.seq_lo >= first)
            .map(|(&s, _)| s)
            .collect();
        for seq in coarse {
            self.remove_coarse(seq);
        }
        before.saturating_sub(self.len())
    }

    fn remove_coarse(&mut self, seq: u64) -> Option<CoarseBucket> {
        let bucket = self.coarse_by_seq.remove(&seq)?;
        self.coarse_count = self.coarse_count.saturating_sub(bucket.prefixes.len());
        Some(bucket)
    }

    /// Entfernt alles mit `seq <= bound`.
    pub(crate) fn prune_through(&mut self, bound: u64) -> usize {
        let before = self.len();
        while let Some((&seq, _)) = self.by_seq.first_key_value() {
            if seq > bound {
                break;
            }
            for key in self.by_seq.remove(&seq).unwrap_or_default() {
                self.unlink(&key, seq);
            }
        }
        while let Some((&seq, _)) = self.coarse_by_seq.first_key_value() {
            if seq > bound {
                break;
            }
            self.remove_coarse(seq);
        }
        before.saturating_sub(self.len())
    }

    fn put_coarse(&mut self, seq_hi: u64, mut seq_lo: u64, mut prefixes: Vec<Bytes>) {
        if let Some(existing) = self.remove_coarse(seq_hi) {
            seq_lo = seq_lo.min(existing.seq_lo);
            prefixes.extend(existing.prefixes);
        }
        let prefixes = coarsen_keys_to_prefixes(prefixes, PREFIXES_PER_BUCKET);
        self.coarse_count += prefixes.len();
        self.coarse_by_seq
            .insert(seq_hi, CoarseBucket { seq_lo, prefixes });
    }

    /// Verdichtet den ältesten exakten Bucket. `false`, wenn keiner existiert.
    pub(crate) fn coarsen_oldest_exact(&mut self) -> bool {
        let Some((seq, keys)) = self.by_seq.pop_first() else {
            return false;
        };
        for key in &keys {
            self.unlink(key, seq);
        }
        self.put_coarse(seq, seq, keys);
        true
    }

    /// Fasst die zwei ältesten vergröberten Buckets zusammen. `false`, wenn nicht möglich.
    #[cfg(all(test, not(contextra_loom)))]
    pub(crate) fn merge_oldest_coarse(&mut self) -> bool {
        self.merge_oldest_coarse_before(None)
    }

    fn merge_oldest_coarse_before(&mut self, before_seq: Option<u64>) -> bool {
        if self.coarse_by_seq.len() < 2 {
            return false;
        }
        let mut oldest = self.coarse_by_seq.keys().copied();
        let (Some(first), Some(second)) = (oldest.next(), oldest.next()) else {
            return false;
        };
        if let Some(limit) = before_seq {
            if second >= limit {
                return false;
            }
        }
        let (Some(a), Some(b)) = (self.remove_coarse(first), self.remove_coarse(second)) else {
            return false;
        };
        let mut prefixes = a.prefixes;
        prefixes.extend(b.prefixes);
        self.put_coarse(second, a.seq_lo.min(b.seq_lo), prefixes);
        true
    }

    fn coarsen_oldest_exact_before(&mut self, before_seq: Option<u64>) -> bool {
        if let Some(limit) = before_seq {
            match self.by_seq.keys().next().copied() {
                Some(oldest) if oldest < limit => {}
                _ => return false,
            }
        }
        self.coarsen_oldest_exact()
    }

    /// Verdichtet, älteste zuerst, bis höchstens `target` Einträge belegt sind.
    ///
    /// Bevorzugt das Zusammenführen bereits vergröberter Alt-Buckets gegenüber dem
    /// Vergröbern junger Exakt-Commits, sodass die jüngsten Commits exakt bleiben
    /// und der Speicher auch bei einem langlebigen Leser über Millionen Commits
    /// begrenzt bleibt.
    pub(crate) fn coarsen_to(&mut self, target: usize) {
        self.coarsen_to_before(target, None);
    }

    /// Wie [`Self::coarsen_to`], lässt aber Buckets mit `seq >= before_seq` unberührt,
    /// damit vorläufige Registrierungen exakt zurücknehmbar bleiben.
    pub(crate) fn coarsen_to_before(&mut self, target: usize, before_seq: Option<u64>) {
        while self.len() > target {
            if self.merge_oldest_coarse_before(before_seq) {
                continue;
            }
            if !self.coarsen_oldest_exact_before(before_seq) {
                break;
            }
        }
    }

    fn coarse_after(&self, snapshot: u64) -> impl Iterator<Item = (u64, &CoarseBucket)> {
        self.coarse_by_seq
            .range((Bound::Excluded(snapshot), Bound::Unbounded))
            .map(|(&seq, bucket)| {
                self.visit();
                (seq, bucket)
            })
    }

    /// Wurde `key` nach `snapshot` geschrieben? O(log K + neuere Buckets).
    pub(crate) fn point_conflict<'a>(&'a self, key: &'a [u8], snapshot: u64) -> Option<Hit<'a>> {
        self.visit();
        if let Some(&newest) = self.exact.get(key).and_then(VecDeque::back) {
            if newest > snapshot {
                return Some(Hit {
                    commit_seq: newest,
                    matched: key,
                    coarse: false,
                });
            }
        }
        self.coarse_after(snapshot).find_map(|(seq, bucket)| {
            let prefix = bucket.prefixes.iter().find(|p| key.starts_with(p))?;
            Some(Hit {
                commit_seq: seq,
                matched: prefix,
                coarse: true,
            })
        })
    }

    /// Wurde nach `snapshot` etwas unter `prefix` geschrieben?
    pub(crate) fn range_conflict<'a>(&'a self, prefix: &[u8], snapshot: u64) -> Option<Hit<'a>> {
        let exact = self
            .exact
            .range::<[u8], _>((Bound::Included(prefix), Bound::Unbounded))
            .take_while(|(key, _)| key.starts_with(prefix));
        for (key, history) in exact {
            self.visit();
            if let Some(&newest) = history.back() {
                if newest > snapshot {
                    return Some(Hit {
                        commit_seq: newest,
                        matched: key,
                        coarse: false,
                    });
                }
            }
        }
        self.coarse_after(snapshot).find_map(|(seq, bucket)| {
            let overlap = bucket
                .prefixes
                .iter()
                .find(|c| c.starts_with(prefix) || prefix.starts_with(c))?;
            Some(Hit {
                commit_seq: seq,
                matched: overlap,
                coarse: true,
            })
        })
    }

    pub(crate) fn oldest_seq(&self) -> Option<u64> {
        let exact = self.by_seq.keys().next().copied();
        let coarse = self.coarse_by_seq.keys().next().copied();
        exact.into_iter().chain(coarse).min()
    }

    pub(crate) fn bucket_counts(&self) -> (usize, usize) {
        let coarse = self.coarse_by_seq.len();
        (self.by_seq.len() + coarse, coarse)
    }
}
