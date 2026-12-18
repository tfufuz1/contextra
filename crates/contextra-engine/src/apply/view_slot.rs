//! Cutover-Snapshot-Isolation (`INV-CUTOVER-1`, `D-208 §3.2`, `B-714`).
//!
//! Hält je Collection einen [`ViewSlot`] mit `current` und `previous`.
//! Ein Pin mit `commit_seq < current.cutover_seq()` wählt deterministisch `previous`
//! (0 Retries bei einem Cutover). `previous` bleibt erhalten, solange mindestens ein
//! aktiver Pin über [`PrevPinGuard`] lebt; erst beim Drop des letzten Guards wird
//! `previous` freigegeben. Bei ≥ 2 überlappenden Cutovern greift eine Retry-Schleife
//! mit hartem Limit [`MAX_CUTOVER_RETRIES`] (→ `Err(ContextraError::Conflict)`).
//!
//! ## Lock-Rangordnung (`SPEC §4 R-5`)
//!
//! 1. `EngineApplier::views` (`RwLock<BTreeMap<..>>`): äußere Katalog-Sperre, nur kurz
//!    zum Klonen eines `SyncArc<ViewSlotCell>` oder Einfügen eines neuen Slots gehalten.
//!    Erwirbt niemals `ViewSlotCell::inner` oder `CollectionView::state`.
//! 2. `ViewSlotCell::inner` (`RwLock<ViewSlot<V>>`): schützt `(current, previous, prev_pins)`.
//!    Wird niemals über `.await` gehalten und erwirbt keine weiteren Locks.
//! 3. `CollectionView::state` / `CollectionView::readers`: werden erst nach Freigabe
//!    von `ViewSlotCell::inner` erworben.

use contextra_types::{CommitSeq, ContextraError, Result};
use std::sync::Arc as StdArc;

#[cfg(not(contextra_engine_loom))]
use parking_lot::RwLock;
#[cfg(not(contextra_engine_loom))]
pub(crate) use std::sync::atomic::{AtomicUsize, Ordering};
#[cfg(not(contextra_engine_loom))]
pub(crate) use std::sync::Arc as SyncArc;

#[cfg(contextra_engine_loom)]
pub(crate) use loom::sync::atomic::{AtomicUsize, Ordering};
#[cfg(contextra_engine_loom)]
pub(crate) use loom::sync::Arc as SyncArc;
#[cfg(contextra_engine_loom)]
use loom::sync::RwLock;

/// Maximale Anzahl an Wiederholungen bei ≥ 2 überlappenden Cutovern (`INV-CUTOVER-1`).
pub const MAX_CUTOVER_RETRIES: usize = 64;

/// Schnittstelle für eine Sicht mit Cutover-Sequenz (`CollectionView`).
pub trait CutoverView {
    fn cutover_seq(&self) -> CommitSeq;
}

/// Schnittstelle für einen Snapshot-Pin (`SnapshotGuard` bzw. Loom-Test-Pin).
pub trait SnapshotPin {
    fn commit_seq(&self) -> CommitSeq;
}

impl SnapshotPin for contextra_store::txn::SnapshotGuard {
    fn commit_seq(&self) -> CommitSeq {
        Self::commit_seq(self)
    }
}

/// Aktuelle und ggf. vorherige Generation einer Collection-Sicht (`D-208 §3.2`).
pub struct ViewSlot<V> {
    pub current: StdArc<V>,
    pub previous: Option<StdArc<V>>,
    /// Anzahl aktiver Pins mit `commit_seq < current.cutover_seq()`.
    prev_pins: SyncArc<AtomicUsize>,
}

/// Synchronisierte Zelle um einen [`ViewSlot`].
pub struct ViewSlotCell<V> {
    inner: RwLock<ViewSlot<V>>,
}

/// Drop-Guard für einen aktiven Pin auf `previous` (`pin.commit_seq() < current.cutover_seq()`).
///
/// Sobald der letzte Guard für diese Generation gedroppt wird, gibt er `ViewSlot::previous` frei.
pub struct PrevPinGuard<V: CutoverView> {
    counter: SyncArc<AtomicUsize>,
    slot: SyncArc<ViewSlotCell<V>>,
    expected_cutover_seq: CommitSeq,
}

impl<V: CutoverView> Drop for PrevPinGuard<V> {
    fn drop(&mut self) {
        if self.counter.fetch_sub(1, Ordering::AcqRel) == 1 {
            let mut guard = self.slot.write_slot();
            if guard.current.cutover_seq() == self.expected_cutover_seq
                && guard.prev_pins.load(Ordering::Acquire) == 0
            {
                guard.previous = None;
            }
        }
    }
}

/// Konsistenter Snapshot aus Pin, Sicht und optionalem `previous`-Guard.
pub struct ConsistentSnapshot<P, V: CutoverView> {
    pub pin: P,
    pub view: StdArc<V>,
    pub(crate) _prev_guard: Option<PrevPinGuard<V>>,
}

impl<P, V: CutoverView> ConsistentSnapshot<P, V> {
    /// Gibt `true` zurück, wenn dieser Snapshot über `previous` aufgelöst wurde.
    #[cfg_attr(not(contextra_engine_loom), allow(dead_code))]
    pub fn used_previous(&self) -> bool {
        self._prev_guard.is_some()
    }
}

impl<V: CutoverView> ViewSlotCell<V> {
    /// Erzeugt einen neuen Slot ohne Vorgänger-Generation.
    pub fn new(initial: StdArc<V>) -> Self {
        Self {
            inner: RwLock::new(ViewSlot {
                current: initial,
                previous: None,
                prev_pins: SyncArc::new(AtomicUsize::new(0)),
            }),
        }
    }

    #[cfg(not(contextra_engine_loom))]
    fn read_slot(&self) -> parking_lot::RwLockReadGuard<'_, ViewSlot<V>> {
        self.inner.read()
    }

    #[cfg(not(contextra_engine_loom))]
    fn write_slot(&self) -> parking_lot::RwLockWriteGuard<'_, ViewSlot<V>> {
        self.inner.write()
    }

    #[cfg(contextra_engine_loom)]
    fn read_slot(&self) -> loom::sync::RwLockReadGuard<'_, ViewSlot<V>> {
        self.inner
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    #[cfg(contextra_engine_loom)]
    fn write_slot(&self) -> loom::sync::RwLockWriteGuard<'_, ViewSlot<V>> {
        self.inner
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Liefert die aktuelle Sicht (`current`).
    pub fn current(&self) -> StdArc<V> {
        StdArc::clone(&self.read_slot().current)
    }

    /// Prüft, ob aktuell noch eine Vorgänger-Generation vorgehalten wird.
    #[cfg_attr(not(contextra_engine_loom), allow(dead_code))]
    pub fn has_previous(&self) -> bool {
        self.read_slot().previous.is_some()
    }

    /// Veröffentlicht einen Cutover: `current` wird zu `previous`, `new` wird `current`.
    pub fn publish_cutover(&self, new: StdArc<V>) {
        let mut guard = self.write_slot();
        let old = StdArc::clone(&guard.current);
        guard.previous = Some(old);
        guard.current = new;
        guard.prev_pins = SyncArc::new(AtomicUsize::new(0));
    }

    /// Ersetzt `current` ohne Vorgänger (nur für Initialisierung/Restore).
    pub(crate) fn replace_current(&self, new: StdArc<V>) {
        let mut guard = self.write_slot();
        guard.current = new;
        guard.previous = None;
        guard.prev_pins = SyncArc::new(AtomicUsize::new(0));
    }

    /// Versucht, `pin` gegen `current` oder deterministisch gegen `previous` aufzulösen.
    ///
    /// Gibt `Err(pin)` zurück, wenn ≥ 2 überlappende Cutover stattgefunden haben und
    /// `pin` älter als `previous.cutover_seq()` ist (oder `previous` fehlt).
    pub fn try_acquire<P: SnapshotPin>(
        slot: &SyncArc<Self>,
        pin: P,
    ) -> std::result::Result<ConsistentSnapshot<P, V>, P> {
        let seq = pin.commit_seq();
        let guard = slot.read_slot();
        let cutover_seq = guard.current.cutover_seq();
        if seq >= cutover_seq {
            return Ok(ConsistentSnapshot {
                pin,
                view: StdArc::clone(&guard.current),
                _prev_guard: None,
            });
        }
        if let Some(ref prev) = guard.previous {
            if seq >= prev.cutover_seq() {
                guard.prev_pins.fetch_add(1, Ordering::AcqRel);
                let prev_guard = PrevPinGuard {
                    counter: SyncArc::clone(&guard.prev_pins),
                    slot: SyncArc::clone(slot),
                    expected_cutover_seq: cutover_seq,
                };
                return Ok(ConsistentSnapshot {
                    pin,
                    view: StdArc::clone(prev),
                    _prev_guard: Some(prev_guard),
                });
            }
        }
        Err(pin)
    }
}

/// Erwirbt einen konsistenten Snapshot aus `pin_fn` und `slot` (`INV-CUTOVER-1`).
///
/// - 0 oder 1 Cutover zwischen Pin und Sicht → 0 Retries.
/// - ≥ 2 überlappende Cutover → Retry-Schleife bis maximal `max_retries`
///   ([`MAX_CUTOVER_RETRIES`] = 64), danach `Err(ContextraError::Conflict)`.
///
/// Gibt `(ConsistentSnapshot, retries)` zurück.
pub fn acquire_consistent_snapshot_with<P, V>(
    slot: &SyncArc<ViewSlotCell<V>>,
    mut pin_fn: impl FnMut() -> Result<P>,
    max_retries: usize,
) -> Result<(ConsistentSnapshot<P, V>, usize)>
where
    P: SnapshotPin,
    V: CutoverView,
{
    let mut retries = 0usize;
    loop {
        let pin = pin_fn()?;
        match ViewSlotCell::try_acquire(slot, pin) {
            Ok(snap) => return Ok((snap, retries)),
            Err(_rejected_pin) => {
                if retries >= max_retries {
                    return Err(ContextraError::Conflict(
                        format!("Cutover-Snapshot nach {max_retries} Wiederholungen nicht stabil")
                            .into(),
                    ));
                }
                retries = retries.saturating_add(1);
            }
        }
    }
}
