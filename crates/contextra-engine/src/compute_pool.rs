//! Begrenzter Rechenpool (`B-50b`, `D-192`, `D-198`, `D-204`, `D-208`).
//!
//! Trennt CPU-gebundene Such- und Analysearbeit über `tokio::sync::oneshot` vollständig vom
//! Tokio-I/O-Executor (nie `block_in_place`). `rayon` bleibt internes Umsetzungsdetail dieses
//! Moduls; außerhalb existiert kein direkter `rayon::`-Aufruf mehr.

use contextra_types::{ContextraError, DeploymentProfile, Result};
use std::sync::{Arc, OnceLock};
use tokio::sync::{oneshot, OwnedSemaphorePermit, Semaphore, TryAcquireError};

/// Prioritätsklasse eines Rechenauftrags (`D-198`, `D-204`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkClass {
    /// Kurz, latenzkritisch (z. B. Hybridsuche).
    L1,
    /// Lang, nachrangig (z. B. Textanalyse/Reindexierung).
    L2,
}

/// Konfiguration des begrenzten Rechenpools.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComputePoolConfig {
    /// Maximale gleichzeitige L1-Aufträge.
    pub l1_permits: usize,
    /// Maximale gleichzeitige L2-Aufträge.
    pub l2_permits: usize,
    /// Anzahl Worker-Threads (`1` aktiviert den Bypass ohne `rayon::join`).
    pub threads: usize,
    /// Begrenzte Warteschlangenlänge je Klasse vor Ablehnung mit `Overloaded`.
    pub max_waiters_per_class: usize,
}

impl ComputePoolConfig {
    /// Konfiguration für `Micro`-Profile (1 Kern, genau 1 Permit je Klasse).
    pub const fn micro() -> Self {
        Self {
            l1_permits: 1,
            l2_permits: 1,
            threads: 1,
            max_waiters_per_class: 16,
        }
    }

    /// Profilabhängige Standardkonfiguration (`B-50b`).
    pub fn for_profile(profile: DeploymentProfile) -> Self {
        let cores = std::thread::available_parallelism()
            .map(std::num::NonZeroUsize::get)
            .unwrap_or(1);
        match profile {
            DeploymentProfile::Micro => Self::micro(),
            DeploymentProfile::Edge | DeploymentProfile::Regulated => {
                let capped = cores.clamp(1, 2);
                Self {
                    l1_permits: capped,
                    l2_permits: 1,
                    threads: capped,
                    max_waiters_per_class: 32,
                }
            }
            DeploymentProfile::Standard => {
                let threads = cores.max(1);
                Self {
                    l1_permits: threads,
                    l2_permits: (threads / 2).max(1),
                    threads,
                    max_waiters_per_class: 64,
                }
            }
        }
    }
}

/// Begrenzter, vom Tokio-Executor getrennter Rechenpool.
pub struct ComputePool {
    config: ComputePoolConfig,
    pool: rayon::ThreadPool,
    /// Eigener Thread für `L2`: Lange Aufträge (Indexaufbau) belegen nie einen Such-Worker.
    background: rayon::ThreadPool,
    l1_permits: Arc<Semaphore>,
    l2_permits: Arc<Semaphore>,
}

impl ComputePool {
    /// Erzeugt einen neuen Rechenpool gemäß `config`.
    pub fn new(config: ComputePoolConfig) -> Result<Self> {
        let threads = config.threads.max(1);
        let l1 = config.l1_permits.max(1);
        let l2 = config.l2_permits.max(1);
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .thread_name(|i| format!("ctx-compute-{i}"))
            .panic_handler(|_| tracing::error!("Panik in einem Suchauftrag"))
            .build()
            .map_err(|e| ContextraError::Internal(format!("ComputePool init: {e}").into()))?;
        let background = rayon::ThreadPoolBuilder::new()
            .num_threads(1)
            .thread_name(|_| "ctx-background".to_string())
            // Ohne Handler beendet `rayon` bei einer Panik in `spawn` den Prozess.
            .panic_handler(|_| tracing::error!("Panik in einem Hintergrundauftrag"))
            .build()
            .map_err(|e| ContextraError::Internal(format!("ComputePool init: {e}").into()))?;
        Ok(Self {
            config: ComputePoolConfig {
                l1_permits: l1,
                l2_permits: l2,
                threads,
                max_waiters_per_class: config.max_waiters_per_class,
            },
            pool,
            background,
            l1_permits: Arc::new(Semaphore::new(l1)),
            l2_permits: Arc::new(Semaphore::new(l2)),
        })
    }

    /// `true`, wenn der Pool nur einen Kern nutzt (Bypass ohne `rayon::join`).
    pub const fn is_single_core(&self) -> bool {
        self.config.threads <= 1
    }

    /// Maximale gleichzeitige Permits der Klasse.
    pub const fn permits(&self, class: WorkClass) -> usize {
        match class {
            WorkClass::L1 => self.config.l1_permits,
            WorkClass::L2 => self.config.l2_permits,
        }
    }

    const fn pool_for(&self, class: WorkClass) -> &rayon::ThreadPool {
        match class {
            WorkClass::L1 => &self.pool,
            WorkClass::L2 => &self.background,
        }
    }

    /// Startet `f` als `L2`-Auftrag, ohne zu warten und ohne Tokio-Laufzeit.
    ///
    /// `false`, wenn kein `L2`-Permit frei ist; `f` läuft dann nicht. Die Aufträge laufen
    /// nacheinander auf dem Hintergrund-Thread.
    pub fn try_spawn_background<F>(&self, f: F) -> bool
    where
        F: FnOnce() + Send + 'static,
    {
        let Ok(permit) = Arc::clone(&self.l2_permits).try_acquire_owned() else {
            return false;
        };
        self.background.spawn(move || {
            f();
            drop(permit);
        });
        true
    }

    /// Führt `f` synchron auf dem Rechenpool aus; bei 1 Kern ohne `rayon::join`-Overhead.
    pub fn join<A, B, RA, RB>(&self, a: A, b: B) -> (RA, RB)
    where
        A: FnOnce() -> RA + Send,
        B: FnOnce() -> RB + Send,
        RA: Send,
        RB: Send,
    {
        if self.is_single_core() {
            return (a(), b());
        }
        self.pool.install(|| rayon::join(a, b))
    }

    /// Verarbeitet `items` blockweise parallel auf dem Rechenpool (bei 1 Kern sequenziell).
    pub fn par_map<T, R, F>(&self, items: &[T], f: F) -> Vec<R>
    where
        T: Sync,
        R: Send,
        F: Fn(&T) -> R + Sync + Send,
    {
        if self.is_single_core() || items.len() <= 1 {
            return items.iter().map(f).collect();
        }
        use rayon::prelude::*;
        self.pool.install(|| items.par_iter().map(f).collect())
    }

    /// Übergibt `f` über `oneshot` an den Rechenpool (blockiert nie einen Tokio-I/O-Thread).
    ///
    /// Wartet auf ein Permit der Klasse.
    ///
    /// # Errors
    /// [`ContextraError::Panic`], wenn `f` panikt.
    pub async fn run<R, F>(&self, class: WorkClass, f: F) -> Result<R>
    where
        R: Send + 'static,
        F: FnOnce() -> R + Send + 'static,
    {
        let permit = self.acquire(class).await?;
        self.dispatch(class, permit, f).await
    }

    /// Wartet auf ein Permit der Klasse. Getrennt von [`Self::dispatch`], damit eine Suche mit
    /// Frist nur das Warten abbricht, nie einen laufenden Auftrag.
    pub(crate) async fn acquire(&self, class: WorkClass) -> Result<OwnedSemaphorePermit> {
        let sem = match class {
            WorkClass::L1 => Arc::clone(&self.l1_permits),
            WorkClass::L2 => Arc::clone(&self.l2_permits),
        };
        sem.acquire_owned()
            .await
            .map_err(|_| ContextraError::Internal("ComputePool geschlossen".into()))
    }

    pub(crate) async fn dispatch<R, F>(
        &self,
        class: WorkClass,
        permit: OwnedSemaphorePermit,
        f: F,
    ) -> Result<R>
    where
        R: Send + 'static,
        F: FnOnce() -> R + Send + 'static,
    {
        let (tx, rx) = oneshot::channel();
        self.pool_for(class).spawn(move || {
            let result = f();
            drop(permit);
            if tx.send(result).is_err() {
                tracing::trace!("ComputePool-Empfänger abgebrochen");
            }
        });
        // Der Sender fällt nur beim Abwickeln einer Panik ungesendet weg; dabei werden auch
        // Permit und alles, was `f` besitzt, freigegeben. Der Panic-Text bleibt draußen.
        rx.await
            .map_err(|_| ContextraError::Panic("ComputePool-Aufgabe".into()))
    }

    /// Nicht-blockierender Start: gibt `Overloaded` zurück, wenn die Klasse gesättigt ist.
    pub async fn try_run<R, F>(&self, class: WorkClass, f: F) -> Result<R>
    where
        R: Send + 'static,
        F: FnOnce() -> R + Send + 'static,
    {
        let sem = match class {
            WorkClass::L1 => Arc::clone(&self.l1_permits),
            WorkClass::L2 => Arc::clone(&self.l2_permits),
        };
        let permit = match sem.try_acquire_owned() {
            Ok(p) => p,
            Err(TryAcquireError::NoPermits) => {
                return Err(ContextraError::Overloaded { retry_after_ms: 10 });
            }
            Err(TryAcquireError::Closed) => {
                return Err(ContextraError::Internal("ComputePool geschlossen".into()));
            }
        };
        self.dispatch(class, permit, f).await
    }
}

static DEFAULT_POOL: OnceLock<Option<ComputePool>> = OnceLock::new();

/// Prozessweiter Standard-Rechenpool (Profil `Standard`, 1-Kern-Fallback bei Thread-Limit).
pub fn default_pool() -> Option<&'static ComputePool> {
    DEFAULT_POOL
        .get_or_init(|| {
            match ComputePool::new(ComputePoolConfig::for_profile(DeploymentProfile::Standard))
                .or_else(|_| ComputePool::new(ComputePoolConfig::micro()))
            {
                Ok(pool) => Some(pool),
                Err(error) => {
                    tracing::error!(%error, "ComputePool-Initialisierung fehlgeschlagen");
                    None
                }
            }
        })
        .as_ref()
}

/// Führt blockierende Arbeit als `L2`-Auftrag des Standard-Pools aus (`DR2-08`). Das Permit
/// bleibt bis zum Ende von `f` belegt, auch wenn der Aufrufer abbricht.
///
/// # Errors
/// [`ContextraError::Panic`], wenn `f` panikt; `Internal` ohne Rechenpool.
pub(crate) async fn run_background<R, F>(f: F) -> Result<R>
where
    R: Send + 'static,
    F: FnOnce() -> R + Send + 'static,
{
    default_pool()
        .ok_or_else(|| ContextraError::Internal("kein Rechenpool".into()))?
        .run(WorkClass::L2, f)
        .await
}

/// Führt zwei Zweige auf dem Standard-Rechenpool aus (1-Kern-Bypass aktiv).
pub fn join<A, B, RA, RB>(a: A, b: B) -> (RA, RB)
where
    A: FnOnce() -> RA + Send,
    B: FnOnce() -> RB + Send,
    RA: Send,
    RB: Send,
{
    match default_pool() {
        Some(pool) => pool.join(a, b),
        None => (a(), b()),
    }
}

/// Verarbeitet `items` auf dem Standard-Rechenpool (1-Kern-Bypass aktiv).
pub fn par_map<T, R, F>(items: &[T], f: F) -> Vec<R>
where
    T: Sync,
    R: Send,
    F: Fn(&T) -> R + Sync + Send,
{
    match default_pool() {
        Some(pool) => pool.par_map(items, f),
        None => items.iter().map(f).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[tokio::test]
    async fn compute_pool_micro_hat_genau_ein_permit() {
        let pool = Arc::new(ComputePool::new(ComputePoolConfig::micro()).unwrap());
        assert!(pool.is_single_core());
        assert_eq!(pool.permits(WorkClass::L1), 1);

        let active = Arc::new(AtomicUsize::new(0));
        let max_active = Arc::new(AtomicUsize::new(0));
        let p1 = Arc::clone(&pool);
        let p2 = Arc::clone(&pool);
        let (a1, m1) = (Arc::clone(&active), Arc::clone(&max_active));
        let (a2, m2) = (Arc::clone(&active), Arc::clone(&max_active));

        let t1 = tokio::spawn(async move {
            p1.run(WorkClass::L1, move || {
                let cur = a1.fetch_add(1, Ordering::SeqCst) + 1;
                m1.fetch_max(cur, Ordering::SeqCst);
                std::thread::yield_now();
                a1.fetch_sub(1, Ordering::SeqCst);
            })
            .await
            .unwrap();
        });
        let t2 = tokio::spawn(async move {
            p2.run(WorkClass::L1, move || {
                let cur = a2.fetch_add(1, Ordering::SeqCst) + 1;
                m2.fetch_max(cur, Ordering::SeqCst);
                std::thread::yield_now();
                a2.fetch_sub(1, Ordering::SeqCst);
            })
            .await
            .unwrap();
        });
        t1.await.unwrap();
        t2.await.unwrap();
        assert_eq!(
            max_active.load(Ordering::SeqCst),
            1,
            "Micro L1 darf nur 1 gleichzeitige Aufgabe zulassen"
        );
    }

    #[tokio::test]
    async fn compute_pool_l2_verdraengt_l1_nicht() {
        let pool = Arc::new(
            ComputePool::new(ComputePoolConfig {
                l1_permits: 1,
                l2_permits: 1,
                threads: 2,
                max_waiters_per_class: 8,
            })
            .unwrap(),
        );
        let gate = Arc::new(std::sync::Barrier::new(2));
        let g2 = Arc::clone(&gate);
        let p_l2 = Arc::clone(&pool);
        let l2 = tokio::spawn(async move {
            p_l2.run(WorkClass::L2, move || {
                g2.wait();
                42usize
            })
            .await
            .unwrap()
        });
        let l1 = pool
            .run(WorkClass::L1, move || {
                gate.wait();
                7usize
            })
            .await
            .unwrap();
        assert_eq!(l1, 7);
        assert_eq!(l2.await.unwrap(), 42);
    }

    /// F-11: Belegte `L2`-Aufträge (Indexaufbau) dürfen keine Suche aufhalten.
    #[tokio::test(flavor = "multi_thread")]
    async fn compute_pool_hintergrund_belegt_keinen_such_worker() {
        let pool = ComputePool::new(ComputePoolConfig {
            l1_permits: 2,
            l2_permits: 2,
            threads: 2,
            max_waiters_per_class: 8,
        })
        .unwrap();
        let (release, gate) = std::sync::mpsc::channel::<()>();
        let gate = Arc::new(std::sync::Mutex::new(gate));
        for _ in 0..2 {
            let gate = Arc::clone(&gate);
            assert!(pool.try_spawn_background(move || {
                let _ = gate.lock().map(|g| g.recv());
            }));
        }
        assert!(!pool.try_spawn_background(|| {}), "L2 ist begrenzt");
        let search = tokio::time::timeout(
            std::time::Duration::from_secs(5),
            pool.run(WorkClass::L1, || 7),
        )
        .await;
        drop(release);
        assert_eq!(search.expect("Suche blockiert").unwrap(), 7);
    }

    /// `B-720`: Eine Panik in der Aufgabe erreicht den Aufrufer als Fehler und hält kein Permit.
    #[tokio::test]
    async fn compute_pool_panik_wird_fehler_und_gibt_permit_frei() {
        let pool = ComputePool::new(ComputePoolConfig::micro()).unwrap();
        for class in [WorkClass::L1, WorkClass::L2] {
            let res = pool.run::<(), _>(class, || panic!("absichtlich")).await;
            assert!(matches!(res, Err(ContextraError::Panic(_))), "{res:?}");
            let next =
                tokio::time::timeout(std::time::Duration::from_secs(5), pool.run(class, || 7))
                    .await
                    .expect("Permit nach Panik nicht frei");
            assert_eq!(next.unwrap(), 7);
        }
    }

    #[test]
    fn compute_pool_ein_kern_bypass_funktioniert() {
        let pool = ComputePool::new(ComputePoolConfig::micro()).unwrap();
        let (a, b) = pool.join(|| 10, || 20);
        assert_eq!((a, b), (10, 20));
        let out = pool.par_map(&[1, 2, 3], |x| x * 2);
        assert_eq!(out, vec![2, 4, 6]);
    }
}
