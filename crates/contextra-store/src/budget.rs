//! Lock-freie Ressourcen-Buchführung (`BudgetLedger`, `SPEC §9.1`, `D-55`, `D-90`).
//!
//! Aufteilung von `max_memory_bytes` (25 % / 25 % / 20 % / 25 % / 5 %):
//! MemTables (25 %), Block-Cache (25 %), Posting-Cache (20 %), Vektor-RAM (25 %), In-Flight (5 %).
//! Die Schreibseite reserviert vor dem WAL-Anhängen gegen `memtable + in_flight <= write_share`.

use contextra_types::{ContextraError, Result};
#[cfg(contextra_loom)]
use loom::sync::atomic::{AtomicU64, Ordering};
#[cfg(not(contextra_loom))]
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// 128-Byte-Padding gegen False Sharing auf heißen Budget-Zählern (`B-545`).
#[derive(Debug)]
#[repr(align(128))]
struct PaddedAtomicU64(AtomicU64);

impl PaddedAtomicU64 {
    fn new(v: u64) -> Self {
        Self(AtomicU64::new(v))
    }
}

impl std::ops::Deref for PaddedAtomicU64 {
    type Target = AtomicU64;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// Lock-freie Buchführung über `AtomicU64`-Zähler (`SPEC §4 R-5`, `§9.1`).
#[derive(Debug)]
pub struct BudgetLedger {
    max_memory_bytes: u64,
    write_share_bytes: u64,
    /// MemTables plus In-Flight. Die Zulassung entscheidet allein über diesen Zähler,
    /// damit das Umbuchen beim Apply nie Platz vortäuscht (`SB-32`, Loom `loom_budget`).
    write_used: PaddedAtomicU64,
    /// Teilmenge von `write_used`: reserviert, noch nicht angewandt.
    in_flight_used: PaddedAtomicU64,
    block_cache_used: PaddedAtomicU64,
    posting_cache_used: PaddedAtomicU64,
    vector_used: PaddedAtomicU64,
}

impl BudgetLedger {
    /// Erstellt ein neues `BudgetLedger` für `max_memory_bytes`.
    pub fn new(max_memory_bytes: u64) -> Self {
        // MemTables 25 % + In-Flight 5 % = 30 % Schreibanteil nach §9.1.
        let write_share_bytes = max_memory_bytes.saturating_mul(30) / 100;
        Self {
            max_memory_bytes,
            write_share_bytes,
            write_used: PaddedAtomicU64::new(0),
            in_flight_used: PaddedAtomicU64::new(0),
            block_cache_used: PaddedAtomicU64::new(0),
            posting_cache_used: PaddedAtomicU64::new(0),
            vector_used: PaddedAtomicU64::new(0),
        }
    }

    /// Erstellt ein Ledger mit explizitem Schreibbudget (z. B. `max_ram_mb` für `T-APPLY-1`).
    pub fn with_write_limit(max_memory_bytes: u64, write_share_bytes: u64) -> Self {
        Self {
            max_memory_bytes,
            write_share_bytes,
            write_used: PaddedAtomicU64::new(0),
            in_flight_used: PaddedAtomicU64::new(0),
            block_cache_used: PaddedAtomicU64::new(0),
            posting_cache_used: PaddedAtomicU64::new(0),
            vector_used: PaddedAtomicU64::new(0),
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
        self.write_used().saturating_sub(self.in_flight_used())
    }

    /// Aktuell reservierte In-Flight-Bytes im Schreibpfad.
    pub fn in_flight_used(&self) -> u64 {
        self.in_flight_used.load(Ordering::Acquire)
    }

    /// Gesamte Schreibspeicher-Belegung (`memtable + in_flight`).
    pub fn write_used(&self) -> u64 {
        self.write_used.load(Ordering::Acquire)
    }

    /// Gesamte RAM-Belegung über alle fünf Komponenten.
    pub fn total_used(&self) -> u64 {
        self.write_used()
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
        let mut used = self.write_used.load(Ordering::Acquire);
        loop {
            let next = used.saturating_add(bytes);
            if next > self.write_share_bytes {
                return Err(ContextraError::Overloaded { retry_after_ms });
            }
            match self.write_used.compare_exchange_weak(
                used,
                next,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => break,
                Err(current) => used = current,
            }
        }
        self.in_flight_used.fetch_add(bytes, Ordering::AcqRel);
        Ok(BudgetReservation {
            ledger: Arc::clone(self),
            bytes,
            settled: false,
        })
    }

    /// Verbucht Apply-Bytes direkt auf `memtable_used` (z. B. Replay ohne Vorab-Guard).
    pub fn add_memtable_bytes(&self, bytes: u64) {
        self.write_used.fetch_add(bytes, Ordering::AcqRel);
    }

    /// Gibt MemTable-Bytes nach Flush frei (sättigend bei `0`).
    pub fn release_memtable_bytes(&self, bytes: u64) {
        sub_saturating(&self.write_used, bytes);
    }
}

fn sub_saturating(counter: &AtomicU64, bytes: u64) {
    replace_saturating(counter, bytes, 0);
}

/// Ersetzt in einem Schritt `old` Bytes durch `new` (sättigend).
fn replace_saturating(counter: &AtomicU64, old: u64, new: u64) {
    #[expect(
        clippy::let_underscore_must_use,
        reason = "D-93/none-is-meaning: Closure liefert immer Some, fetch_update kann nicht scheitern"
    )]
    let _ = counter.fetch_update(Ordering::AcqRel, Ordering::Acquire, |cur| {
        Some(cur.saturating_sub(old).saturating_add(new))
    });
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
        replace_saturating(&self.ledger.write_used, self.bytes, applied_bytes);
        sub_saturating(&self.ledger.in_flight_used, self.bytes);
    }
}

impl Drop for BudgetReservation {
    fn drop(&mut self) {
        if !self.settled {
            sub_saturating(&self.ledger.write_used, self.bytes);
            sub_saturating(&self.ledger.in_flight_used, self.bytes);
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
