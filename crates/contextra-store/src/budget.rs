//! Lock-freie Ressourcen-Buchführung (`BudgetLedger`, `SPEC §9.1`, `D-55`, `D-90`).
//!
//! Aufteilung von `max_memory_bytes` (25 % / 25 % / 20 % / 25 % / 5 %):
//! MemTables (25 %), Block-Cache (25 %), Posting-Cache (20 %), Vektor-RAM (25 %), In-Flight (5 %).
//! Die Schreibseite reserviert vor dem WAL-Anhängen gegen `memtable + in_flight <= write_share`.

use contextra_types::{ContextraError, Result};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// Lock-freie Buchführung über `AtomicU64`-Zähler (`SPEC §4 R-5`, `§9.1`).
#[derive(Debug)]
pub struct BudgetLedger {
    max_memory_bytes: u64,
    write_share_bytes: u64,
    memtable_used: AtomicU64,
    in_flight_used: AtomicU64,
    block_cache_used: AtomicU64,
    posting_cache_used: AtomicU64,
    vector_used: AtomicU64,
}

impl BudgetLedger {
    /// Erstellt ein neues `BudgetLedger` für `max_memory_bytes`.
    pub fn new(max_memory_bytes: u64) -> Self {
        // MemTables 25 % + In-Flight 5 % = 30 % Schreibanteil nach §9.1.
        let write_share_bytes = max_memory_bytes.saturating_mul(30) / 100;
        Self {
            max_memory_bytes,
            write_share_bytes,
            memtable_used: AtomicU64::new(0),
            in_flight_used: AtomicU64::new(0),
            block_cache_used: AtomicU64::new(0),
            posting_cache_used: AtomicU64::new(0),
            vector_used: AtomicU64::new(0),
        }
    }

    /// Erstellt ein Ledger mit explizitem Schreibbudget (z. B. `max_ram_mb` für `T-APPLY-1`).
    pub fn with_write_limit(max_memory_bytes: u64, write_share_bytes: u64) -> Self {
        Self {
            max_memory_bytes,
            write_share_bytes,
            memtable_used: AtomicU64::new(0),
            in_flight_used: AtomicU64::new(0),
            block_cache_used: AtomicU64::new(0),
            posting_cache_used: AtomicU64::new(0),
            vector_used: AtomicU64::new(0),
        }
    }

    /// Konfiguriertes Gesamtspeicherbudget in Bytes.
    pub fn max_memory_bytes(&self) -> u64 {
        self.max_memory_bytes
    }

    /// Konfiguriertes Schreibbudget (`memtable + in_flight`) in Bytes.
    pub fn write_share_bytes(&self) -> u64 {
        self.write_share_bytes
    }

    /// Aktuell genutzter MemTable-Speicher.
    pub fn memtable_used(&self) -> u64 {
        self.memtable_used.load(Ordering::Acquire)
    }

    /// Aktuell reservierte In-Flight-Bytes im Schreibpfad.
    pub fn in_flight_used(&self) -> u64 {
        self.in_flight_used.load(Ordering::Acquire)
    }

    /// Gesamte Schreibspeicher-Belegung (`memtable + in_flight`).
    pub fn write_used(&self) -> u64 {
        self.memtable_used().saturating_add(self.in_flight_used())
    }

    /// Gesamte RAM-Belegung über alle fünf Komponenten.
    pub fn total_used(&self) -> u64 {
        self.memtable_used
            .load(Ordering::Acquire)
            .saturating_add(self.in_flight_used.load(Ordering::Acquire))
            .saturating_add(self.block_cache_used.load(Ordering::Acquire))
            .saturating_add(self.posting_cache_used.load(Ordering::Acquire))
            .saturating_add(self.vector_used.load(Ordering::Acquire))
    }

    /// Atomare In-Flight-Reservierung vor dem Anhängen ans WAL (`D-90`).
    ///
    /// Bei Überschreitung wird `ContextraError::Overloaded { retry_after_ms }` geliefert
    /// und der Aktor schreibt nichts ins WAL.
    pub fn try_reserve_write(
        self: &Arc<Self>,
        bytes: u64,
        retry_after_ms: u32,
    ) -> Result<BudgetReservation> {
        loop {
            let mem = self.memtable_used.load(Ordering::Acquire);
            let inflight = self.in_flight_used.load(Ordering::Acquire);
            let next_inflight = inflight.saturating_add(bytes);
            if mem.saturating_add(next_inflight) > self.write_share_bytes {
                return Err(ContextraError::Overloaded { retry_after_ms });
            }
            if self
                .in_flight_used
                .compare_exchange_weak(inflight, next_inflight, Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
            {
                return Ok(BudgetReservation {
                    ledger: Arc::clone(self),
                    bytes,
                    settled: false,
                });
            }
        }
    }

    /// Verbucht Apply-Bytes direkt auf `memtable_used` (z. B. Replay ohne Vorab-Guard).
    pub fn add_memtable_bytes(&self, bytes: u64) {
        self.memtable_used.fetch_add(bytes, Ordering::AcqRel);
    }

    /// Gibt MemTable-Bytes nach Flush frei (sättigend bei `0`).
    pub fn release_memtable_bytes(&self, bytes: u64) {
        #[expect(
            clippy::let_underscore_must_use,
            reason = "D-93/none-is-meaning: Closure liefert immer Some, fetch_update kann nicht scheitern"
        )]
        let _ = self
            .memtable_used
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, |cur| {
                Some(cur.saturating_sub(bytes))
            });
    }
}

/// RAII-Reservierung einer Schreibanfrage im [`BudgetLedger`].
#[derive(Debug)]
pub struct BudgetReservation {
    ledger: Arc<BudgetLedger>,
    bytes: u64,
    settled: bool,
}

impl BudgetReservation {
    /// Löst die Reservierung beim Apply auf und verbucht `applied_bytes`, den tatsächlichen
    /// Zuwachs der MemTable. Der Flush gibt MemTable-Größen frei, nie Schätzungen (`SB-32`).
    pub fn settle_to_memtable(mut self, applied_bytes: u64) {
        self.settled = true;
        #[expect(
            clippy::let_underscore_must_use,
            reason = "D-93/none-is-meaning: Closure liefert immer Some, fetch_update kann nicht scheitern"
        )]
        let _ =
            self.ledger
                .in_flight_used
                .fetch_update(Ordering::AcqRel, Ordering::Acquire, |cur| {
                    Some(cur.saturating_sub(self.bytes))
                });
        self.ledger
            .memtable_used
            .fetch_add(applied_bytes, Ordering::AcqRel);
    }
}

impl Drop for BudgetReservation {
    fn drop(&mut self) {
        if !self.settled {
            #[expect(
                clippy::let_underscore_must_use,
                reason = "D-93/none-is-meaning: Closure liefert immer Some, fetch_update kann nicht scheitern"
            )]
            let _ = self.ledger.in_flight_used.fetch_update(
                Ordering::AcqRel,
                Ordering::Acquire,
                |cur| Some(cur.saturating_sub(self.bytes)),
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn budget_ledger_rejects_over_limit_and_refunds_on_drop() {
        let ledger = Arc::new(BudgetLedger::with_write_limit(10_000, 1_000));
        let r1 = ledger.try_reserve_write(700, 25).unwrap();
        assert_eq!(ledger.in_flight_used(), 700);
        let err = ledger.try_reserve_write(400, 25).unwrap_err();
        assert!(matches!(
            err,
            ContextraError::Overloaded { retry_after_ms: 25 }
        ));
        assert_eq!(ledger.in_flight_used(), 700);

        r1.settle_to_memtable(700);
        assert_eq!(ledger.in_flight_used(), 0);
        assert_eq!(ledger.memtable_used(), 700);

        {
            let _r2 = ledger.try_reserve_write(300, 25).unwrap();
            assert_eq!(ledger.write_used(), 1_000);
        }
        // Unsettled drop gab 300 Bytes frei.
        assert_eq!(ledger.write_used(), 700);
        ledger.release_memtable_bytes(1_000);
        assert_eq!(ledger.memtable_used(), 0);
    }
}
