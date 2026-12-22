//! Ausführung der Aufbau-Aufgaben auf Threads, die der Aufrufer stellt.
//!
//! Der Index hält keinen eigenen Pool und nutzt keinen globalen: Wer baut, reicht einen
//! [`BuildExecutor`] herein (`BuildJob::run_on`). Der Graph hängt nicht vom Executor ab.

/// Eine unabhängige Aufbau-Aufgabe.
pub type BuildTask<'a> = Box<dyn FnOnce() + Send + 'a>;

/// Führt Aufbau-Aufgaben auf einem Pool des Aufrufers aus.
pub trait BuildExecutor: Sync {
    /// Anzahl Aufgaben, die sinnvoll gleichzeitig laufen.
    fn threads(&self) -> usize;

    /// Führt alle Aufgaben aus und kehrt erst zurück, wenn alle beendet sind.
    fn run_all<'a>(&self, tasks: Vec<BuildTask<'a>>);
}

/// Kurzlebige `std::thread::scope`-Threads; bei einem Thread läuft alles beim Aufrufer.
#[derive(Debug, Clone, Copy)]
pub struct ScopedThreads(pub usize);

impl BuildExecutor for ScopedThreads {
    fn threads(&self) -> usize {
        self.0.max(1)
    }

    fn run_all<'a>(&self, tasks: Vec<BuildTask<'a>>) {
        let workers = self.threads().min(tasks.len());
        if workers <= 1 {
            tasks.into_iter().for_each(|task| task());
            return;
        }
        let queue = parking_lot::Mutex::new(tasks.into_iter());
        std::thread::scope(|scope| {
            let handles: Vec<_> = (0..workers)
                .map(|_| {
                    scope.spawn(|| loop {
                        // Eigene Anweisung: Die Sperre fällt vor der Aufgabe.
                        let next = queue.lock().next();
                        let Some(task) = next else { break };
                        task();
                    })
                })
                .collect();
            for handle in handles {
                if handle.join().is_err() {
                    // Die Aufgabe hat ihr Ergebnis nicht abgelegt; der Aufrufer meldet den Fehler.
                    tracing::error!("Aufbau-Thread abgebrochen");
                }
            }
        });
    }
}
