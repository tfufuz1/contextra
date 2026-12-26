//! # Simulationsuhr mit Sprüngen (B-901)
//!
//! [`SimClock`] baut auf [`ManualClock`] auf und fügt seed-deterministische
//! Vorwärts- und Rückwärtssprünge hinzu (NTP-Korrektur, Suspend/Resume). Die
//! monotone Uhr springt nie rückwärts, die Wanduhr schon.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use contextra_ports::Clock;

use crate::manual_clock::ManualClock;

/// Uhr mit getrennter Wand- und monotoner Zeit sowie Sprüngen.
#[derive(Debug)]
pub struct SimClock {
    wall: ManualClock,
    mono: ManualClock,
    rng: AtomicU64,
}

impl SimClock {
    /// Neue Uhr; `seed` steuert [`SimClock::jump_random`].
    pub fn new(start_nanos: u64, seed: u64) -> Self {
        Self {
            wall: ManualClock::new(start_nanos),
            mono: ManualClock::new(0),
            rng: AtomicU64::new(seed | 1),
        }
    }

    /// Regulärer Fortschritt: Wand- und monotone Zeit laufen gemeinsam.
    pub fn advance(&self, d: Duration) {
        self.wall.advance(d);
        self.mono.advance(d);
    }

    /// Wanduhr springt vorwärts; die monotone Uhr bleibt stehen.
    pub fn jump_forward(&self, d: Duration) {
        self.wall.advance(d);
    }

    /// Wanduhr springt rückwärts (saturierend bei 0); die monotone Uhr bleibt stehen.
    pub fn jump_back(&self, d: Duration) {
        self.wall.rewind(d);
    }

    /// Seed-deterministischer Sprung bis `max`; liefert die vorzeichenbehaftete Änderung in ns.
    pub fn jump_random(&self, max: Duration) -> i128 {
        let step = |mut x: u64| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        // Vergleichen und Tauschen: nebenläufige Aufrufer ziehen nie denselben Wert.
        let mut state = self.rng.load(Ordering::SeqCst);
        while let Err(seen) =
            self.rng
                .compare_exchange_weak(state, step(state), Ordering::SeqCst, Ordering::SeqCst)
        {
            state = seen;
        }
        let x = step(state);
        let cap = u64::try_from(max.as_nanos()).unwrap_or(u64::MAX).max(1);
        let nanos = x % cap;
        let d = Duration::from_nanos(nanos);
        if x & (1 << 63) == 0 {
            self.jump_forward(d);
            i128::from(nanos)
        } else {
            self.jump_back(d);
            -i128::from(nanos)
        }
    }
}

impl Clock for SimClock {
    fn now_unix_nanos(&self) -> u64 {
        self.wall.now_nanos()
    }

    fn monotonic_nanos(&self) -> u64 {
        self.mono.now_nanos()
    }
}
