//! Löschfrist im Speicherkern (`B-593`, `INV-DELETE-5`, `INV-CLOCK-1`): Fristuhr und
//! Grabsteinstempel.

use crate::sstable::SstableReader;
use contextra_ports::Clock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

const NANOS_PER_MS: u64 = 1_000_000;

/// Millisekunden seit 1970, die nie zurückgehen, auch nicht über Neustarts.
///
/// Die Wanduhr allein genügt nicht: Ein Gerät ohne RTC beginnt nach jedem Start wieder bei 1970,
/// und eine zurückgestellte Uhr hielte jede Frist an. Vom höchsten je veröffentlichten Stand aus
/// zählt deshalb die monotone Uhr weiter. Springt die Wanduhr vor, gelten Fristen zu früh als
/// abgelaufen, nie zu spät; das kostet eine Verdichtung, keine Daten.
pub(crate) struct DeadlineClock {
    clock: Arc<dyn Clock>,
    /// Größter gesehener Abstand der Fristzeit zur monotonen Uhr. Wächst nur.
    offset_ms: AtomicU64,
}

impl DeadlineClock {
    /// `high_water_ms` ist der zuletzt dauerhaft festgehaltene Stand, 0 bei einem neuen Store.
    pub(crate) fn resume(clock: Arc<dyn Clock>, high_water_ms: u64) -> Self {
        let mono = clock.monotonic_nanos() / NANOS_PER_MS;
        Self {
            clock,
            offset_ms: AtomicU64::new(high_water_ms.saturating_sub(mono)),
        }
    }

    pub(crate) fn now_unix_ms(&self) -> u64 {
        let mono = self.clock.monotonic_nanos() / NANOS_PER_MS;
        let seen = (self.clock.now_unix_nanos() / NANOS_PER_MS).saturating_sub(mono);
        let offset = self.offset_ms.fetch_max(seen, Ordering::AcqRel).max(seen);
        mono.saturating_add(offset)
    }
}

/// Bestimmt beim Schreiben einer SSTable aus einer MemTable ihren Stempel.
///
/// Gestempelt wird, was Älteres verdeckt: ein Grabstein, mehrere Fassungen eines Schlüssels,
/// ein Generationsschlüssel nach `CompactCutover` (`B-599`) oder ein Schlüssel, den eine ältere
/// Tabelle enthalten kann (Bloom-Filter; ein Fehltreffer kostet nur eine Verdichtung). Reine
/// Neuzugänge bleiben ungestempelt.
pub(crate) struct Staleness {
    older: Vec<Arc<SstableReader>>,
    stale: bool,
}

impl Staleness {
    pub(crate) fn new(older: Vec<Arc<SstableReader>>) -> Self {
        Self {
            older,
            stale: false,
        }
    }

    /// `versions` ist die Zahl der behaltenen Fassungen von `key`.
    pub(crate) fn observe(&mut self, key: &[u8], versions: usize, tombstone: bool) {
        self.stale = self.stale
            || tombstone
            || versions > 1
            || crate::lsm::catalog_state::is_generation_key(key)
            || self.older.iter().any(|table| table.may_contain_key(key));
    }

    /// `born_ms` ist die Entstehung der ältesten MemTable, 0 wenn unbekannt.
    pub(crate) fn stamp(&self, born_ms: u64, now_ms: u64) -> u64 {
        match (self.stale, born_ms) {
            (false, _) => 0,
            (true, 0) => now_ms.max(1),
            (true, born) => born.min(now_ms).max(1),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct TwoClocks {
        wall_ms: AtomicU64,
        mono_ms: AtomicU64,
    }

    impl Clock for TwoClocks {
        fn now_unix_nanos(&self) -> u64 {
            self.wall_ms.load(Ordering::SeqCst) * NANOS_PER_MS
        }
        fn monotonic_nanos(&self) -> u64 {
            self.mono_ms.load(Ordering::SeqCst) * NANOS_PER_MS
        }
    }

    fn at(wall_ms: u64, mono_ms: u64) -> Arc<TwoClocks> {
        Arc::new(TwoClocks {
            wall_ms: AtomicU64::new(wall_ms),
            mono_ms: AtomicU64::new(mono_ms),
        })
    }

    /// Ohne RTC: Jeder Start beginnt bei 1970, die Laufzeiten summieren sich trotzdem.
    #[test]
    fn laufzeit_summiert_sich_ueber_neustarts_ohne_rtc() {
        let mut high_water = 0;
        for _ in 0..5 {
            let clock = at(10, 0);
            let deadline = DeadlineClock::resume(clock.clone(), high_water);
            clock.wall_ms.store(1_010, Ordering::SeqCst);
            clock.mono_ms.store(1_000, Ordering::SeqCst);
            high_water = deadline.now_unix_ms();
        }
        assert_eq!(high_water, 5_010);
    }

    #[test]
    fn zurueckgestellte_wanduhr_haelt_die_frist_nicht_an() {
        let clock = at(1_000_000, 50);
        let deadline = DeadlineClock::resume(clock.clone(), 0);
        assert_eq!(deadline.now_unix_ms(), 1_000_000);
        clock.wall_ms.store(5, Ordering::SeqCst);
        clock.mono_ms.store(350, Ordering::SeqCst);
        assert_eq!(deadline.now_unix_ms(), 1_000_300);
        // Die Wanduhr wird wieder gestellt und liegt vorn: Sie gilt.
        clock.wall_ms.store(2_000_000, Ordering::SeqCst);
        assert_eq!(deadline.now_unix_ms(), 2_000_000);
    }

    /// `B-599`: Ein Generationsschlüssel stempelt die SSTable auch ohne ältere Tabellen.
    #[test]
    fn generation_key_marks_sstable_as_stale() {
        let mut staleness = Staleness::new(Vec::new());
        staleness.observe(b"t:1:c:1:fp", 1, false);
        assert_eq!(staleness.stamp(100, 200), 0);

        let gen_key = crate::lsm::catalog_state::generation_key(
            contextra_types::TenantId(1),
            contextra_types::CatalogColId(1),
        );
        staleness.observe(&gen_key, 1, false);
        assert_eq!(staleness.stamp(100, 200), 100);
        assert_eq!(staleness.stamp(0, 200), 200);
    }
}
