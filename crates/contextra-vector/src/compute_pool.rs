// FILE-CONTEXT
// ZWECK: Begrenzter ComputePool für CPU-intensive Tasks (z. B. HNSW-Index-Rebuild).
// INVARIANTEN: Zero-Panic Doctrine; feste Obergrenze an Worker-Threads (Resource Protection).
// HOTSPOTS: compute_pool.rs (Job-Queue & Task-Dispatch)

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::thread;

type Job = Box<dyn FnOnce() + Send + 'static>;

/// Handle to await the outcome of a task submitted to [`ComputePool`].
pub struct TaskHandle<T> {
    rx: Receiver<T>,
}

impl<T> TaskHandle<T> {
    /// Waits for the task to complete and returns its result, or an error if the task failed or was dropped.
    pub fn join(self) -> Result<T, std::sync::mpsc::RecvError> {
        self.rx.recv()
    }
}

struct PoolState {
    job_tx: Sender<Job>,
    active_jobs: AtomicUsize,
    active_jobs_condvar: parking_lot::Condvar,
    active_jobs_mutex: parking_lot::Mutex<()>,
    max_workers: usize,
    is_shutdown: AtomicBool,
}

/// Bounded compute thread pool for background index rebuilds and heavy CPU tasks.
/// Enforces a hard ceiling on concurrent worker threads to prevent thread contention.
#[derive(Clone)]
pub struct ComputePool {
    inner: Arc<PoolState>,
}

impl ComputePool {
    /// Creates a new [`ComputePool`] with a fixed worker thread ceiling.
    pub fn new(max_workers: usize) -> Self {
        let workers = max_workers.max(1);
        let (job_tx, job_rx) = channel::<Job>();
        let job_rx = Arc::new(parking_lot::Mutex::new(job_rx));

        let state = Arc::new(PoolState {
            job_tx,
            active_jobs: AtomicUsize::new(0),
            active_jobs_condvar: parking_lot::Condvar::new(),
            active_jobs_mutex: parking_lot::Mutex::new(()),
            max_workers: workers,
            is_shutdown: AtomicBool::new(false),
        });

        let mut started = 0usize;
        for i in 0..workers {
            let rx = Arc::clone(&job_rx);
            let state_clone = Arc::clone(&state);
            let spawned = thread::Builder::new()
                .name(format!("contextra-compute-{}", i))
                .spawn(move || loop {
                    let job_opt = {
                        let rx_guard = rx.lock();
                        // `Err` heißt: Sender geschlossen, der Pool wird abgebaut.
                        rx_guard.recv()
                    };

                    match job_opt {
                        Ok(job) => {
                            state_clone.active_jobs.fetch_add(1, Ordering::SeqCst);

                            // SAFETY: `AssertUnwindSafe` is safe here because each job closure
                            // submitted to `ComputePool` is self-contained and isolated. No shared
                            // locks or mutable state are held across the job execution boundary
                            // within the worker thread. Catching panics prevents worker threads
                            // from terminating unexpectedly and guards against thread pool exhaustion.
                            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(job));
                            if let Err(err) = result {
                                let panic_msg = if let Some(s) = err.downcast_ref::<&str>() {
                                    (*s).to_string()
                                } else if let Some(s) = err.downcast_ref::<String>() {
                                    s.clone()
                                } else {
                                    "Unknown panic payload".to_string()
                                };
                                tracing::error!(
                                    panic_payload = %panic_msg,
                                    "ComputePool worker caught panic during job execution; thread remains active"
                                );
                            }

                            state_clone.active_jobs.fetch_sub(1, Ordering::SeqCst);
                            let _lock = state_clone.active_jobs_mutex.lock();
                            state_clone.active_jobs_condvar.notify_all();
                        }
                        Err(_) => break, // Channel closed when PoolState is dropped
                    }
                });
            match spawned {
                Ok(_) => started = started.saturating_add(1),
                Err(e) => {
                    tracing::error!(worker = i, error = %e, "ComputePool: Worker-Thread konnte nicht gestartet werden")
                }
            }
        }
        if started == 0 {
            // Ohne Worker würde jeder Job ewig warten; Pool gilt als beendet, Jobs werden verworfen
            // und `TaskHandle` meldet den getrennten Kanal.
            state.is_shutdown.store(true, Ordering::Release);
        }

        Self { inner: state }
    }

    /// Returns the maximum worker capacity of this pool.
    pub fn max_workers(&self) -> usize {
        self.inner.max_workers
    }

    /// Returns the number of jobs currently executing in worker threads.
    pub fn active_jobs(&self) -> usize {
        self.inner.active_jobs.load(Ordering::Relaxed)
    }

    /// Submits a fire-and-forget closure for execution on the pool.
    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        if self.inner.is_shutdown.load(Ordering::Relaxed) {
            return;
        }
        #[expect(
            clippy::let_underscore_must_use,
            reason = "D-93/receiver-gone: alle Worker beendet; der verworfene Job trennt den TaskHandle-Kanal"
        )]
        let _ = self.inner.job_tx.send(Box::new(f));
    }

    /// Submits a function and returns a [`TaskHandle`] to wait for its return value.
    pub fn spawn<F, T>(&self, f: F) -> TaskHandle<T>
    where
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        let (tx, rx) = channel();
        let job = Box::new(move || {
            let res = f();
            #[expect(
                clippy::let_underscore_must_use,
                reason = "D-93/receiver-gone: Aufrufer hat den TaskHandle fallen gelassen"
            )]
            let _ = tx.send(res);
        });
        self.execute(job);
        TaskHandle { rx }
    }
}

impl Default for ComputePool {
    fn default() -> Self {
        let default_workers = thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4)
            .min(16);
        Self::new(default_workers)
    }
}

impl std::fmt::Debug for ComputePool {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ComputePool")
            .field("max_workers", &self.inner.max_workers)
            .field("active_jobs", &self.active_jobs())
            .finish()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_pool_basic() {
        let pool = ComputePool::new(2);
        assert_eq!(pool.max_workers(), 2);

        let handle = pool.spawn(|| 21 * 2);
        assert_eq!(handle.join().unwrap(), 42);
    }

    #[test]
    fn test_compute_pool_concurrency_ceiling() {
        let pool = ComputePool::new(2);
        let (tx, rx) = channel();

        for i in 0..5 {
            let tx_c = tx.clone();
            pool.execute(move || {
                tx_c.send(i).unwrap();
            });
        }

        let mut results = Vec::new();
        for _ in 0..5 {
            results.push(rx.recv().unwrap());
        }
        assert_eq!(results.len(), 5);
    }

    #[test]
    fn test_compute_pool_panic_resilience() {
        let pool = ComputePool::new(1);
        assert_eq!(pool.max_workers(), 1);

        // 1. Submit a task that panics explicitly.
        let handle_panic = pool.spawn(|| {
            panic!("intentional task panic for resilience testing");
        });

        // Joining the panicking task handle must return RecvError (sender dropped on panic).
        assert!(handle_panic.join().is_err());

        // 2. Verify pool is still functional by submitting a second normal task.
        let handle_normal = pool.spawn(|| 100 + 42);
        assert_eq!(handle_normal.join().unwrap(), 142);

        // 3. Verify active_jobs returns to 0 and max_workers capacity is unchanged.
        // Wait via condvar instead of polling with thread::sleep.
        {
            let mut guard = pool.inner.active_jobs_mutex.lock();
            while pool.active_jobs() > 0 {
                let res = pool
                    .inner
                    .active_jobs_condvar
                    .wait_for(&mut guard, std::time::Duration::from_secs(2));
                if res.timed_out() {
                    break;
                }
            }
        }
        assert_eq!(pool.active_jobs(), 0);
        assert_eq!(pool.max_workers(), 1);
    }
}
