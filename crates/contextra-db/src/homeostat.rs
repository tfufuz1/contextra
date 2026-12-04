// FILE-CONTEXT
// ZWECK: Homeostat Wrapper in contextra-db für Rerank PID Candidate Pool Regulation und Deadline Management.
// INVARIANTEN: Re-exportiert `RerankPidController` und `RerankDeadline` für Latenzregelung.

//! Homeostat-Modul für Rerank-Kandidatenpool-Regulierung und Deadline-Steuerung.

use contextra_ports::{Clock, SystemClock};
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct RerankDeadline {
    clock: SystemClock,
    deadline_nanos: u64,
}

impl RerankDeadline {
    pub fn new(timeout: Duration) -> Self {
        let clock = SystemClock::new();
        let timeout_nanos = u64::try_from(timeout.as_nanos()).unwrap_or(u64::MAX);
        Self {
            deadline_nanos: clock.monotonic_nanos().saturating_add(timeout_nanos),
            clock,
        }
    }

    pub fn is_expired(&self) -> bool {
        self.clock.monotonic_nanos() >= self.deadline_nanos
    }

    pub fn remaining(&self) -> Duration {
        Duration::from_nanos(
            self.deadline_nanos
                .saturating_sub(self.clock.monotonic_nanos()),
        )
    }
}

#[derive(Debug, Clone)]
#[deprecated(note = "use PidLatencyController instead")]
pub struct RerankPidController {
    target_ms: f32,
    pool_size: usize,
}

#[allow(deprecated)]
impl RerankPidController {
    pub fn new(target_ms: f32, initial_pool: usize) -> Self {
        Self {
            target_ms,
            pool_size: initial_pool,
        }
    }

    pub fn pool_size(&self) -> usize {
        self.pool_size
    }

    pub fn update(&mut self, elapsed_ms: f32) -> usize {
        if elapsed_ms > self.target_ms {
            self.pool_size = self.pool_size.saturating_sub(5).max(50);
        } else {
            self.pool_size = (self.pool_size + 5).min(200);
        }
        self.pool_size
    }
}
