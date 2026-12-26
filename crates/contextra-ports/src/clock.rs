//! Clock port trait and system time implementation.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};
use std::task::{Context, Poll, Waker};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use crate::BoxFuture;

/// Port trait for time operations, enabling deterministic testing by decoupling
/// system wall-clock and monotonic time sources.
pub trait Clock: Send + Sync + 'static {
    /// Returns the current wall-clock time as nanoseconds since the Unix epoch.
    ///
    /// Returns `0` if system time is before the epoch instead of panicking.
    ///
    /// # Fehler
    /// Keine; garantiert panikfrei, liefert bei Zeit vor Unix-Epoche `0`.
    /// # Crash
    /// Reiner Statusabruf ohne persistente Mutation.
    fn now_unix_nanos(&self) -> u64;

    /// Returns nanoseconds elapsed since a monotonic baseline reference point.
    ///
    /// # Fehler
    /// Keine; garantiert panikfrei und monoton nicht fallend.
    /// # Crash
    /// Reiner Statusabruf ohne persistente Mutation.
    fn monotonic_nanos(&self) -> u64;
}

/// Standard production implementation of [`Clock`] backed by [`SystemTime`] and [`Instant`].
#[derive(Debug, Clone, Copy)]
pub struct SystemClock {
    start_instant: Instant,
}

impl SystemClock {
    /// Creates a new [`SystemClock`] using the current [`Instant`] as the monotonic baseline.
    #[allow(clippy::disallowed_methods)]
    pub fn new() -> Self {
        Self {
            // DIRECT TIME CALL (1/3): Authorized baseline monotonic instant for SystemClock.
            start_instant: Instant::now(),
        }
    }
}

impl Default for SystemClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for SystemClock {
    #[allow(clippy::disallowed_methods)]
    fn now_unix_nanos(&self) -> u64 {
        // DIRECT TIME CALL (2/3): Authorized OS wall-clock access encapsulated within SystemClock adapter.
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| u64::try_from(d.as_nanos()).unwrap_or(u64::MAX))
            .unwrap_or(0)
    }

    #[allow(clippy::disallowed_methods)]
    fn monotonic_nanos(&self) -> u64 {
        // DIRECT TIME CALL (3/3): Authorized OS monotonic clock access encapsulated within SystemClock adapter.
        let nanos = Instant::now()
            .saturating_duration_since(self.start_instant)
            .as_nanos();
        u64::try_from(nanos).unwrap_or(u64::MAX)
    }
}

impl<T: Clock + ?Sized> Clock for Arc<T> {
    fn now_unix_nanos(&self) -> u64 {
        (**self).now_unix_nanos()
    }

    fn monotonic_nanos(&self) -> u64 {
        (**self).monotonic_nanos()
    }
}

/// Port zum Warten bis zu einer absoluten monotonen Frist (`B-45b`, `D-186`).
///
/// Dieses Crate bleibt frei von `tokio`; die produktive Tokio-Umsetzung lebt in der Fassade.
pub trait DeadlineTimer: Send + Sync + 'static {
    /// Wartet bis `Clock::monotonic_nanos() >= deadline_mono_ns`.
    fn sleep_until_mono_ns(&self, deadline_mono_ns: u64) -> BoxFuture<'_, ()>;
}

/// Deterministischer [`DeadlineTimer`] über eine beliebige [`Clock`] (z. B. `ManualClock`).
#[derive(Clone)]
pub struct ManualTimer {
    clock: Arc<dyn Clock>,
    waiters: Arc<Mutex<Vec<Waker>>>,
}

impl std::fmt::Debug for ManualTimer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ManualTimer").finish_non_exhaustive()
    }
}

impl ManualTimer {
    /// Erzeugt einen manuellen Timer auf Basis von `clock`.
    #[must_use]
    pub fn new(clock: Arc<dyn Clock>) -> Self {
        Self {
            clock,
            waiters: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Weckt alle wartenden Futures nach dem Vorrücken der Uhr auf.
    pub fn wake(&self) {
        // Die Liste ist auch nach einer Panik unter der Sperre in sich gültig (`B-160`).
        // Sperre vor dem Wecken freigeben, damit ein reentranter Waker nicht verklemmt.
        let wakers = {
            let mut guard = self.waiters.lock().unwrap_or_else(PoisonError::into_inner);
            std::mem::take(&mut *guard)
        };
        for waker in wakers {
            waker.wake();
        }
    }
}

struct ManualSleepFuture {
    clock: Arc<dyn Clock>,
    waiters: Arc<Mutex<Vec<Waker>>>,
    deadline_mono_ns: u64,
}

impl Future for ManualSleepFuture {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.clock.monotonic_nanos() >= self.deadline_mono_ns {
            return Poll::Ready(());
        }
        {
            let mut guard = self.waiters.lock().unwrap_or_else(PoisonError::into_inner);
            if !guard.iter().any(|w| w.will_wake(cx.waker())) {
                guard.push(cx.waker().clone());
            }
        }
        if self.clock.monotonic_nanos() >= self.deadline_mono_ns {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    }
}

impl DeadlineTimer for ManualTimer {
    fn sleep_until_mono_ns(&self, deadline_mono_ns: u64) -> BoxFuture<'_, ()> {
        Box::pin(ManualSleepFuture {
            clock: Arc::clone(&self.clock),
            waiters: Arc::clone(&self.waiters),
            deadline_mono_ns,
        })
    }
}

/// Port für Kernel-Boot-Kennung und `CLOCK_BOOTTIME` aus einer Uhr (`B-47c`, `D-188`).
///
/// `None` bedeutet, dass nur eine Prozessuhr (`ClockKind::Process`) verfügbar ist.
pub trait BootClock: Send + Sync + 'static {
    /// Liefert `(boot_id, mono_ns)` oder `None`, falls keine Boot-Uhr verfügbar ist.
    fn now(&self) -> Option<([u8; 16], u64)>;

    /// Liefert die Kernel-Boot-UUID, sofern verfügbar (`B-151`, `D-202`).
    ///
    /// Default ist `None`: Ring 0 bleibt I/O-frei; die Linux-Umsetzung
    /// (`/proc/sys/kernel/random/boot_id`) gehört nach `contextra-sys`. Ein fehlender
    /// `/proc`-Pfad führt nie zum Abbruch des Öffnens.
    fn boot_uuid(&self) -> Option<[u8; 16]> {
        None
    }
}

impl<T: BootClock + ?Sized> BootClock for Arc<T> {
    fn now(&self) -> Option<([u8; 16], u64)> {
        (**self).now()
    }

    fn boot_uuid(&self) -> Option<[u8; 16]> {
        (**self).boot_uuid()
    }
}

/// Ehrlicher Fallback ohne Kernel-Boot-Kennung: liefert immer `None` (`ClockKind::Process`).
#[derive(Debug, Clone, Copy, Default)]
pub struct ProcessBootClock;

impl BootClock for ProcessBootClock {
    fn now(&self) -> Option<([u8; 16], u64)> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn _assert_dyn_clock(_: Option<&dyn Clock>) {}

    #[test]
    fn test_system_clock_monotonic_non_decreasing() {
        let clock = SystemClock::new();
        let t1 = clock.monotonic_nanos();
        std::thread::sleep(std::time::Duration::from_millis(1));
        let t2 = clock.monotonic_nanos();
        assert!(t2 >= t1);
    }

    #[test]
    fn test_system_clock_now_unix_nanos() {
        let clock = SystemClock::default();
        let nanos = clock.now_unix_nanos();
        assert!(nanos > 0);
    }

    #[test]
    fn test_arc_dyn_clock() {
        let clock: Arc<dyn Clock> = Arc::new(SystemClock::new());
        _assert_dyn_clock(Some(clock.as_ref()));
        assert!(clock.now_unix_nanos() > 0);
    }

    #[test]
    fn manual_timer_wartet_bis_frist_und_loest_nach_vorruecken_auf() {
        use std::sync::atomic::{AtomicU64, Ordering};

        struct StepClock(AtomicU64);
        impl Clock for StepClock {
            fn now_unix_nanos(&self) -> u64 {
                self.0.load(Ordering::Acquire)
            }
            fn monotonic_nanos(&self) -> u64 {
                self.0.load(Ordering::Acquire)
            }
        }

        let clock = Arc::new(StepClock(AtomicU64::new(100)));
        let timer = ManualTimer::new(clock.clone());
        let mut fut = timer.sleep_until_mono_ns(250);
        let waker = std::task::Waker::noop();
        let mut cx = Context::from_waker(waker);

        assert_eq!(fut.as_mut().poll(&mut cx), Poll::Pending);
        clock.0.store(249, Ordering::Release);
        assert_eq!(fut.as_mut().poll(&mut cx), Poll::Pending);
        clock.0.store(250, Ordering::Release);
        timer.wake();
        assert_eq!(fut.as_mut().poll(&mut cx), Poll::Ready(()));
    }

    #[test]
    fn manual_timer_haengt_je_waker_nur_einmal_an_und_uebersteht_vergiftete_sperre() {
        struct Null;
        impl Clock for Null {
            fn now_unix_nanos(&self) -> u64 {
                0
            }
            fn monotonic_nanos(&self) -> u64 {
                0
            }
        }
        struct Zaehler(std::sync::atomic::AtomicUsize);
        impl std::task::Wake for Zaehler {
            fn wake(self: Arc<Self>) {
                self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            }
        }

        let timer = ManualTimer::new(Arc::new(Null));
        let waiters = Arc::clone(&timer.waiters);
        assert!(std::thread::spawn(move || {
            let _guard = waiters.lock().unwrap();
            panic!("Sperre vergiften");
        })
        .join()
        .is_err());

        let zaehler = Arc::new(Zaehler(Default::default()));
        let waker = Waker::from(Arc::clone(&zaehler));
        let mut cx = Context::from_waker(&waker);
        let mut fut = timer.sleep_until_mono_ns(1);
        assert_eq!(fut.as_mut().poll(&mut cx), Poll::Pending);
        assert_eq!(fut.as_mut().poll(&mut cx), Poll::Pending);
        assert_eq!(
            timer
                .waiters
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .len(),
            1
        );
        timer.wake();
        assert_eq!(zaehler.0.load(std::sync::atomic::Ordering::SeqCst), 1);
    }

    #[test]
    fn process_boot_clock_liefert_none() {
        let clock = ProcessBootClock;
        assert!(clock.now().is_none());
        assert!(clock.boot_uuid().is_none());
    }

    #[test]
    fn arc_boot_clock_leitet_boot_uuid_weiter() {
        struct FesteBootClock([u8; 16]);
        impl BootClock for FesteBootClock {
            fn now(&self) -> Option<([u8; 16], u64)> {
                Some((self.0, 42))
            }
            fn boot_uuid(&self) -> Option<[u8; 16]> {
                Some(self.0)
            }
        }

        let uuid = [7u8; 16];
        let konkret = Arc::new(FesteBootClock(uuid));
        assert_eq!(konkret.boot_uuid(), Some(uuid));
        let dynamisch: Arc<dyn BootClock> = konkret;
        assert_eq!(dynamisch.boot_uuid(), Some(uuid));
        assert_eq!(dynamisch.now(), Some((uuid, 42)));
    }
}
