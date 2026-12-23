//! Größengestufte Auswahl der Verdichtungseingaben (`B-584`).
//!
//! Zusammengefasst werden nur in der Sequenzfolge benachbarte, ähnlich große Tabellen. Ein Byte
//! wird so je Stufe höchstens einmal umgeschrieben, die Zahl der Stufen wächst logarithmisch.
//! Dafür muss `size_ratio < min_tier` gelten: Sonst gilt das Ergebnis einer Verdichtung als
//! ähnlich groß wie die nächsten kleinen Tabellen und wird gleich wieder umgeschrieben.

/// Ab dieser Tabellenzahl wird auch ungleich Großes zusammengefasst (Schranke für den Leseaufwand).
pub(super) const MAX_SSTABLES: usize = 16;

/// Sind die jüngeren Tabellen zusammen mehr als so viel Mal so groß wie die älteste, wird alles
/// zusammengefasst. Nur so fallen Grabsteine und überschriebene Stände spätestens dann weg.
const MAX_SPACE_AMP: u64 = 2;

/// Liefert das halboffene Fenster `[start, ende)` über `sizes` (älteste Tabelle zuerst).
///
/// `fits` begrenzt, was in einem Merge verarbeitet werden kann.
pub(super) fn select_window(
    sizes: &[u64],
    min_tier: usize,
    size_ratio: f64,
    fits: impl Fn(usize, usize) -> bool,
) -> Option<(usize, usize)> {
    let min_tier = min_tier.max(2);
    let count = sizes.len();
    if count < min_tier {
        return None;
    }
    let total = |start: usize, end: usize| -> u64 {
        sizes
            .get(start..end)
            .map_or(0, |w| w.iter().fold(0u64, |sum, s| sum.saturating_add(*s)))
    };

    if count >= min_tier.saturating_mul(2) {
        let oldest = sizes.first().copied().unwrap_or(0);
        if total(1, count) > oldest.saturating_mul(MAX_SPACE_AMP) && fits(0, count) {
            return Some((0, count));
        }
    }

    // Kleinste Stufe zuerst: unter allen maximalen Läufen ähnlicher Größe der mit dem
    // kleinsten Mittel.
    let mut best: Option<(u64, usize, usize)> = None;
    let mut covered = 0usize;
    for start in 0..count {
        let Some(first) = sizes.get(start).copied() else {
            break;
        };
        let (mut low, mut high, mut end) = (first.max(1), first.max(1), start + 1);
        while let Some(next) = sizes.get(end).copied() {
            let (l, h) = (low.min(next.max(1)), high.max(next.max(1)));
            if h as f64 > l as f64 * size_ratio || !fits(start, end + 1) {
                break;
            }
            (low, high, end) = (l, h, end + 1);
        }
        if end <= covered {
            continue;
        }
        covered = end;
        let len = end - start;
        if len >= min_tier {
            let mean = total(start, end) / len as u64;
            if best.is_none_or(|(b, _, _)| mean < b) {
                best = Some((mean, start, end));
            }
        }
    }
    if let Some((_, start, end)) = best {
        return Some((start, end));
    }

    if count <= MAX_SSTABLES {
        return None;
    }
    (0..=count - min_tier)
        .filter(|start| fits(*start, start + min_tier))
        .min_by_key(|start| total(*start, start + min_tier))
        .map(|start| (start, start + min_tier))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Run {
        written_per_flush: f64,
        most_tables: usize,
        sizes: Vec<u64>,
    }

    /// `flushes` gleich große Flushes ohne Überschreibungen, nach jedem wird bis zur Ruhe verdichtet.
    fn simulate(flushes: u64, cap: u64) -> Run {
        let defaults = crate::compaction::CompactionConfig::default();
        let (mut sizes, mut written, mut most_tables) = (Vec::<u64>::new(), 0u64, 0usize);
        for _ in 0..flushes {
            sizes.push(100);
            while let Some((start, end)) = select_window(
                &sizes,
                defaults.min_sstables_per_tier,
                defaults.size_ratio,
                |a, b| sizes[a..b].iter().sum::<u64>() <= cap,
            ) {
                let merged: u64 = sizes[start..end].iter().sum();
                written += merged;
                sizes.splice(start..end, [merged]);
            }
            most_tables = most_tables.max(sizes.len());
        }
        Run {
            written_per_flush: written as f64 / (flushes * 100) as f64,
            most_tables,
            sizes,
        }
    }

    #[test]
    fn umschreibungen_wachsen_logarithmisch() {
        for (flushes, limit) in [(30, 1.1), (100, 1.8), (300, 2.4)] {
            let run = simulate(flushes, u64::MAX);
            assert!(
                run.written_per_flush <= limit,
                "{flushes} Flushes: {} je Byte",
                run.written_per_flush
            );
            assert!(run.most_tables <= MAX_SSTABLES, "{:?}", run.sizes);
            assert_eq!(run.sizes.iter().sum::<u64>(), flushes * 100);
        }
    }

    #[test]
    fn speichergrenze_wird_nicht_ueberschritten() {
        let run = simulate(100, 1_100);
        assert!(run.sizes.iter().all(|s| *s <= 1_100), "{:?}", run.sizes);
        assert!(run.written_per_flush <= 1.3);
    }

    #[test]
    fn ungleiche_groessen_bleiben_getrennt_bis_zur_tabellenschranke() {
        let geometric: Vec<u64> = (0..MAX_SSTABLES as u32)
            .map(|i| 1 << (40 - 2 * i))
            .collect();
        assert_eq!(select_window(&geometric[..5], 4, 2.0, |_, _| true), None);

        let mut over = geometric;
        over.push(1);
        let (start, end) = select_window(&over, 4, 2.0, |_, _| true).expect("Schranke");
        assert_eq!((start, end), (over.len() - 4, over.len()));
    }

    /// Grabsteine fallen nur beim Merge ab der ältesten Tabelle weg.
    #[test]
    fn viel_juengeres_erzwingt_den_merge_ab_der_aeltesten() {
        let sizes = [100, 80, 60, 40, 20, 10, 5, 2];
        assert_eq!(
            select_window(&sizes, 4, 1.1, |_, _| true),
            Some((0, sizes.len()))
        );
    }
}
