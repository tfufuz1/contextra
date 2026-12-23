//! Cutover-Snapshot-Isolation (`INV-CUTOVER-1`, `D-208 §3.2`, `B-714`).
//!
//! Hält je Collection einen [`ViewSlot`] mit `current` und höchstens
//! [`MAX_PINNED_GENERATIONS`] Vorgängern. Ein Pin mit `commit_seq < current.cutover_seq()`
//! wählt deterministisch den Vorgänger, dessen Gültigkeitsbereich die Sequenz enthält
//! (0 Retries). Der unmittelbare Vorgänger bleibt nach dem Cutover vorgehalten, ältere nur,
//! solange ein Pin über [`PrevPinGuard`] auf ihnen liegt. Ist die passende Generation weg,
//! greift eine Retry-Schleife mit hartem Limit [`MAX_CUTOVER_RETRIES`]
//! (→ `Err(ContextraError::Conflict)`).
//!
//! ## Lock-Rangordnung (`SPEC §4 R-5`)
//!
//! 1. `EngineApplier::views` (`RwLock<BTreeMap<..>>`): äußere Katalog-Sperre, nur kurz
//!    zum Klonen eines `SyncArc<ViewSlotCell>` oder Einfügen eines neuen Slots gehalten.
//!    Erwirbt niemals `ViewSlotCell::inner` oder `CollectionView::state`.
//! 2. `ViewSlotCell::inner` (`RwLock<ViewSlot<V>>`): schützt `(current, retained)`.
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

/// Höchstzahl vorgehaltener Vorgänger-Generationen je Collection.
pub const MAX_PINNED_GENERATIONS: usize = 8;

/// Maximale Anzahl an Wiederholungen bei überlappenden Cutovern (`INV-CUTOVER-1`).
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

/// Eine abgelöste Generation mit ihrem Gültigkeitsbereich `[cutover_seq, superseded_at)`.
struct Retained<V> {
    view: StdArc<V>,
    superseded_at: CommitSeq,
    /// Anzahl aktiver Pins auf diese Generation.
    pins: SyncArc<AtomicUsize>,
}

/// Aktuelle und vorgehaltene Vorgänger-Generationen einer Collection-Sicht (`D-208 §3.2`).
pub struct ViewSlot<V> {
    current: StdArc<V>,
    /// Älteste zuerst.
    retained: Vec<Retained<V>>,
}

/// Synchronisierte Zelle um einen [`ViewSlot`].
pub struct ViewSlotCell<V> {
    inner: RwLock<ViewSlot<V>>,
    /// Von der Zulassung bis zum Ende eines Cutovers gehalten, damit kein zweiter zwischen
    /// [`Self::admit_cutover`] und das Einreichen gerät.
    cutover_lock: std::sync::Arc<tokio::sync::Mutex<()>>,
}

/// Drop-Guard für einen aktiven Pin auf einer Vorgänger-Generation.
///
/// Der letzte Guard einer Generation gibt sie im [`ViewSlot`] frei.
pub struct PrevPinGuard<V: CutoverView> {
    counter: SyncArc<AtomicUsize>,
    slot: SyncArc<ViewSlotCell<V>>,
}

impl<V: CutoverView> Drop for PrevPinGuard<V> {
    fn drop(&mut self) {
        if self.counter.fetch_sub(1, Ordering::AcqRel) == 1 {
            let mut guard = self.slot.write_slot();
            guard.retained.retain(|r| {
                !SyncArc::ptr_eq(&r.pins, &self.counter) || r.pins.load(Ordering::Acquire) > 0
            });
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
                retained: Vec::new(),
            }),
            cutover_lock: std::sync::Arc::default(),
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
        !self.read_slot().retained.is_empty()
    }

    /// Sperrt Cutover dieser Collection und lässt einen weiteren nur zu, wenn dafür keine
    /// gepinnte Generation weichen müsste (`DR2-10`).
    ///
    /// Die Prüfung liegt vor dem Einreichen: Nach dem dauerhaften Commit gäbe es kein Zurück.
    ///
    /// # Errors
    /// `Overloaded`, solange [`MAX_PINNED_GENERATIONS`] Vorgänger vorgehalten werden.
    #[cfg_attr(contextra_engine_loom, allow(dead_code))]
    pub(crate) async fn admit_cutover(&self) -> Result<tokio::sync::OwnedMutexGuard<()>> {
        let guard = std::sync::Arc::clone(&self.cutover_lock).lock_owned().await;
        let full = {
            let mut slot = self.write_slot();
            // Ungepinnte Vorgänger räumt `publish_cutover` ohnehin ab, sie belegen keinen Platz.
            slot.retained.retain(|r| r.pins.load(Ordering::Acquire) > 0);
            slot.retained.len() >= MAX_PINNED_GENERATIONS
        };
        if full {
            return Err(ContextraError::Overloaded {
                retry_after_ms: 100,
            });
        }
        Ok(guard)
    }

    /// Veröffentlicht einen Cutover: `current` wird Vorgänger, `new` wird `current`.
    ///
    /// Ältere Vorgänger ohne aktiven Pin fallen dabei weg.
    pub fn publish_cutover(&self, new: StdArc<V>) {
        let mut guard = self.write_slot();
        guard
            .retained
            .retain(|r| r.pins.load(Ordering::Acquire) > 0);
        if guard.retained.len() >= MAX_PINNED_GENERATIONS {
            guard.retained.remove(0);
        }
        let superseded_at = new.cutover_seq();
        let view = std::mem::replace(&mut guard.current, new);
        guard.retained.push(Retained {
            view,
            superseded_at,
            pins: SyncArc::new(AtomicUsize::new(0)),
        });
    }

    /// Ersetzt `current` ohne Vorgänger (nur für Initialisierung/Restore).
    pub(crate) fn replace_current(&self, new: StdArc<V>) {
        let mut guard = self.write_slot();
        guard.current = new;
        guard.retained.clear();
    }

    /// Versucht, `pin` gegen `current` oder deterministisch gegen einen Vorgänger aufzulösen.
    ///
    /// Gibt `Err(pin)` zurück, wenn die Generation zu `pin` nicht mehr vorgehalten wird.
    pub fn try_acquire<P: SnapshotPin>(
        slot: &SyncArc<Self>,
        pin: P,
    ) -> std::result::Result<ConsistentSnapshot<P, V>, P> {
        let seq = pin.commit_seq();
        let guard = slot.read_slot();
        if seq >= guard.current.cutover_seq() {
            return Ok(ConsistentSnapshot {
                pin,
                view: StdArc::clone(&guard.current),
                _prev_guard: None,
            });
        }
        // Die obere Grenze zählt: Nach Lücken darf keine ältere Sicht einspringen, ihr
        // fehlen die späteren Commits.
        let found = guard
            .retained
            .iter()
            .find(|r| seq >= r.view.cutover_seq() && seq < r.superseded_at);
        let Some(retained) = found else {
            return Err(pin);
        };
        retained.pins.fetch_add(1, Ordering::AcqRel);
        Ok(ConsistentSnapshot {
            pin,
            view: StdArc::clone(&retained.view),
            _prev_guard: Some(PrevPinGuard {
                counter: SyncArc::clone(&retained.pins),
                slot: SyncArc::clone(slot),
            }),
        })
    }
}

/// Erwirbt einen konsistenten Snapshot aus `pin_fn` und `slot` (`INV-CUTOVER-1`).
///
/// - 0 oder 1 Cutover zwischen Pin und Sicht → 0 Retries.
/// - Passende Generation nicht mehr vorgehalten → Retry-Schleife bis maximal `max_retries`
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

#[cfg(all(test, not(contextra_engine_loom)))]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    struct View(u64);
    impl CutoverView for View {
        fn cutover_seq(&self) -> CommitSeq {
            CommitSeq::from_wire(self.0)
        }
    }
    #[derive(Debug)]
    struct Pin(u64);
    impl SnapshotPin for Pin {
        fn commit_seq(&self) -> CommitSeq {
            CommitSeq::from_wire(self.0)
        }
    }

    type Cell = SyncArc<ViewSlotCell<View>>;

    fn acquire(cell: &Cell, seq: u64) -> std::result::Result<ConsistentSnapshot<Pin, View>, Pin> {
        ViewSlotCell::try_acquire(cell, Pin(seq))
    }

    fn cell() -> Cell {
        SyncArc::new(ViewSlotCell::new(StdArc::new(View(0))))
    }

    #[test]
    fn gepinnte_generation_uebersteht_zwei_cutover() {
        let cell = cell();
        cell.publish_cutover(StdArc::new(View(10)));
        let held = acquire(&cell, 5).unwrap();
        cell.publish_cutover(StdArc::new(View(20)));
        cell.publish_cutover(StdArc::new(View(30)));
        assert_eq!(acquire(&cell, 7).unwrap().view.0, 0);
        assert_eq!(acquire(&cell, 25).unwrap().view.0, 20);
        // Generation 10 war nie gepinnt; die ältere darf nicht für sie einspringen.
        assert!(acquire(&cell, 15).is_err());
        drop(held);
        assert!(acquire(&cell, 7).is_err(), "letzter Guard gibt frei");
    }

    #[test]
    fn vorgehaltene_generationen_sind_begrenzt() {
        let cell = cell();
        let mut held = Vec::new();
        for i in 1..=20u64 {
            cell.publish_cutover(StdArc::new(View(i * 10)));
            held.push(acquire(&cell, i * 10 - 1).unwrap());
        }
        assert_eq!(cell.read_slot().retained.len(), MAX_PINNED_GENERATIONS);
        drop(held);
        assert!(!cell.has_previous());
    }
}
