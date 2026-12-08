//! Fault-Injection für das WAL als Instanzzustand (Feature `fault-injection`, WP-1).
//!
//! Jede [`WalFaults`]-Instanz gehört zu genau einem `Wal` bzw. `LsmStorage` samt dessen
//! rotierten Segmenten. Es gibt keinen prozessweiten Zustand. Regeln lösen **einmal** aus
//! und werden spätestens beim Drop ihres [`FaultGuard`] entfernt.

use std::io::ErrorKind;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use parking_lot::Mutex;
use tokio::sync::Notify;

/// Auswahl des Appends, auf den eine Regel wirkt.
///
/// Für [`Action::FailTruncate`] wird die Auswahl ignoriert: ein Truncate trägt keine
/// Transaktion, die Regel trifft den nächsten Truncate der Instanz.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TxMatch {
    /// Der nächste Append dieser Instanz.
    Any,
    /// Der nächste Append, der die Transaktion mit dieser ID enthält.
    Tx(u64),
    /// Der n-te Append nach dem Scharfschalten (1-basiert; 0 löst nie aus).
    Nth(u32),
}

/// Wirkung einer Regel.
#[derive(Clone, Debug)]
pub enum Action {
    /// Schreibfehler vor dem ersten Byte; der Aktor vergiftet mit `WriteFailed` (R-4).
    Fail(ErrorKind),
    /// Torn Write: nur `bytes` Bytes des Batches erreichen die Datei.
    PartialWrite { bytes: usize },
    /// Der nächste Truncate schlägt fehl.
    FailTruncate,
    /// Der Append hält am [`Latch`], bis dieser freigegeben wird.
    Block(Latch),
}

/// Deterministischer Haltepunkt anstelle eines Sleeps.
#[derive(Clone, Debug, Default)]
pub struct Latch(Arc<LatchState>);

#[derive(Debug, Default)]
struct LatchState {
    entered: Notify,
    release: Notify,
}

impl Latch {
    pub fn new() -> Self {
        Self::default()
    }

    /// Wartet, bis ein Append den Haltepunkt erreicht hat. Nur ein Wartender.
    pub async fn entered(&self) {
        self.0.entered.notified().await;
    }

    /// Gibt den Haltepunkt frei, auch wenn er noch nicht erreicht wurde.
    pub fn release(&self) {
        self.0.release.notify_one();
    }

    /// Gibt den Haltepunkt `delay` nach dessen Erreichen frei (im Hintergrund).
    pub fn release_after(&self, delay: Duration) {
        let latch = self.clone();
        tokio::spawn(async move {
            latch.entered().await;
            tokio::time::sleep(delay).await;
            latch.release();
        });
    }

    async fn block(&self) {
        self.0.entered.notify_one();
        self.0.release.notified().await;
    }
}

#[derive(Debug)]
struct Rule {
    id: u64,
    tx: TxMatch,
    action: Action,
    /// Anzahl gesehener Appends seit dem Scharfschalten (für [`TxMatch::Nth`]).
    seen: u32,
}

#[derive(Debug)]
struct SyncRule {
    id: u64,
    remaining: u32,
    errno: i32,
}

#[derive(Debug, Default)]
struct State {
    next_id: AtomicU64,
    /// Reihenfolge = Auslösepriorität.
    rules: Mutex<Vec<Rule>>,
    sync: Mutex<Vec<SyncRule>>,
    /// Ausgelöste Torn Writes `(id, bytes)`, die der Flusher noch ausführen muss.
    torn: Mutex<Vec<(u64, usize)>>,
    sync_block: Mutex<Option<(u64, Latch)>>,
    drop_after_sync_id: Mutex<Option<u64>>,
}

/// Fault-Regeln einer WAL- bzw. Store-Instanz. Klone teilen sich den Zustand.
#[derive(Clone, Debug, Default)]
pub struct WalFaults(Arc<State>);

/// Entfernt beim Drop die zugehörige Regel (auch beim Unwind) und gibt einen Latch frei.
#[must_use = "die Regel wird beim Drop des Guards sofort wieder entfernt"]
#[derive(Debug)]
pub struct FaultGuard {
    state: Arc<State>,
    id: u64,
    latch: Option<Latch>,
}

impl Drop for FaultGuard {
    fn drop(&mut self) {
        self.state.rules.lock().retain(|r| r.id != self.id);
        self.state.sync.lock().retain(|r| r.id != self.id);
        self.state.torn.lock().retain(|(id, _)| *id != self.id);
        self.state
            .sync_block
            .lock()
            .take_if(|(id, _)| *id == self.id);
        self.state
            .drop_after_sync_id
            .lock()
            .take_if(|id| *id == self.id);
        if let Some(latch) = &self.latch {
            latch.release();
        }
    }
}

impl WalFaults {
    fn next_id(&self) -> u64 {
        self.0.next_id.fetch_add(1, Ordering::Relaxed)
    }

    /// Schaltet eine einmalig auslösende Regel scharf.
    pub fn arm(&self, tx: TxMatch, action: Action) -> FaultGuard {
        let id = self.next_id();
        let latch = match &action {
            Action::Block(latch) => Some(latch.clone()),
            _ => None,
        };
        self.0.rules.lock().push(Rule {
            id,
            tx,
            action,
            seen: 0,
        });
        FaultGuard {
            state: Arc::clone(&self.0),
            id,
            latch,
        }
    }

    /// Lässt die nächsten `n` fsyncs (Append, Seal, Rewrite) dieser Instanz fehlschlagen.
    pub fn fail_next_syncs(&self, n: u32, errno: i32) -> FaultGuard {
        let id = self.next_id();
        self.0.sync.lock().push(SyncRule {
            id,
            remaining: n,
            errno,
        });
        FaultGuard {
            state: Arc::clone(&self.0),
            id,
            latch: None,
        }
    }

    /// Wertet die erste passende Append-Regel aus und verbraucht sie.
    /// Eine Block-Regel wird hier abgewartet; ein Torn Write wird für den Flusher vorgemerkt.
    /// `Some(kind)` heißt: der Append muss vor dem Schreiben fehlschlagen.
    pub(crate) async fn on_append(
        &self,
        tx_ids: impl Iterator<Item = u64> + Clone,
    ) -> Option<ErrorKind> {
        let (id, action) = {
            let mut rules = self.0.rules.lock();
            let mut hit = None;
            for (idx, rule) in rules.iter_mut().enumerate() {
                if matches!(rule.action, Action::FailTruncate) {
                    continue;
                }
                rule.seen = rule.seen.saturating_add(1);
                let matched = match rule.tx {
                    TxMatch::Any => true,
                    TxMatch::Tx(id) => tx_ids.clone().any(|t| t == id),
                    TxMatch::Nth(n) => rule.seen == n,
                };
                if matched && hit.is_none() {
                    hit = Some(idx);
                }
            }
            let rule = rules.remove(hit?);
            (rule.id, rule.action)
        };
        match action {
            Action::Fail(kind) => Some(kind),
            Action::PartialWrite { bytes } => {
                self.0.torn.lock().push((id, bytes));
                None
            }
            Action::Block(latch) => {
                latch.block().await;
                None
            }
            Action::FailTruncate => None,
        }
    }

    /// Hält den Flusher beim nächsten Append **nach** dem Schreiben und **vor** dem `fsync`
    /// an, bis der `latch` freigegeben wird (Batch ist dann unwiderruflich übergeben).
    pub fn block_next_sync(&self, latch: Latch) -> FaultGuard {
        let id = self.next_id();
        *self.0.sync_block.lock() = Some((id, latch.clone()));
        FaultGuard {
            state: Arc::clone(&self.0),
            id,
            latch: Some(latch),
        }
    }

    pub(crate) async fn on_append_sync(&self) {
        let blocked = self.0.sync_block.lock().take();
        if let Some((_, latch)) = blocked {
            latch.block().await;
        }
    }

    /// Verbraucht den nächsten vorgemerkten Torn Write (Anzahl zu schreibender Bytes).
    pub(crate) fn take_torn_write(&self) -> Option<usize> {
        let mut torn = self.0.torn.lock();
        (!torn.is_empty()).then(|| torn.remove(0).1)
    }

    /// Beendet die Flusher-Task beim nächsten Append nach erfolgreichem `fsync` und vor `ack.send` (`T-OUT-1`).
    pub fn drop_flusher_after_next_sync(&self) -> FaultGuard {
        let id = self.next_id();
        *self.0.drop_after_sync_id.lock() = Some(id);
        FaultGuard {
            state: Arc::clone(&self.0),
            id,
            latch: None,
        }
    }

    pub(crate) fn take_drop_after_sync(&self) -> bool {
        self.0.drop_after_sync_id.lock().take().is_some()
    }

    /// Verbraucht einen ausstehenden fsync-Fehler und liefert dessen `errno`.
    pub(crate) fn take_sync_failure(&self) -> Option<i32> {
        let mut sync = self.0.sync.lock();
        let rule = sync.iter_mut().find(|r| r.remaining > 0)?;
        rule.remaining -= 1;
        Some(rule.errno)
    }
}
