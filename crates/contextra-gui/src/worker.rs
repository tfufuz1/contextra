//! Worker-Thread mit eigener `current_thread`-Laufzeit; besitzt das Backend.
//!
//! Die Kanäle sind `tokio::sync::mpsc`: Ein blockierendes `std`-`recv` würde auf dieser
//! Laufzeit die Hintergrund-Tasks der Engine (u. a. Erasure-Worker) anhalten.

use std::future::Future;
use std::sync::mpsc as std_mpsc;
use std::thread::JoinHandle;
use std::time::Duration;

use tokio::sync::mpsc::{self, error::TrySendError};

use crate::api::{Command, Event, Reply};
use crate::backend::Backend;
use crate::error::GuiError;

/// Kapazität des Command-Kanals.
pub const COMMAND_CAPACITY: usize = 32;
/// Kapazität des Event-Kanals.
pub const EVENT_CAPACITY: usize = 256;
/// Zeitlimit für das Schließen der Datenbank.
pub const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(10);

/// Griff der Oberfläche auf den Worker. Keine Methode außer [`Self::shutdown`] blockiert.
pub struct WorkerHandle {
    commands: mpsc::Sender<Command>,
    events: mpsc::Receiver<Event>,
    done: std_mpsc::Receiver<()>,
    thread: JoinHandle<()>,
}

impl WorkerHandle {
    /// Reiht einen Command ein.
    ///
    /// # Errors
    /// [`GuiError::QueueFull`] oder [`GuiError::WorkerGone`].
    pub fn send(&self, command: Command) -> Result<(), GuiError> {
        self.commands.try_send(command).map_err(|e| match e {
            TrySendError::Full(_) => GuiError::QueueFull,
            TrySendError::Closed(_) => GuiError::WorkerGone,
        })
    }

    /// Nächstes Event, falls vorhanden.
    #[expect(
        clippy::disallowed_methods,
        reason = "D-93/none-is-meaning: Fehler bzw. leerer Kanal bedeutet hier fachlich „kein Wert“"
    )]
    pub fn try_event(&mut self) -> Option<Event> {
        self.events.try_recv().ok()
    }

    /// Wartet auf das nächste Event. Nicht im UI-Thread und nicht in einer Laufzeit rufen.
    pub fn blocking_event(&mut self) -> Option<Event> {
        self.events.blocking_recv()
    }

    /// Schließt die Datenbank. Bereits eingereihte Commands werden vorher abgearbeitet.
    ///
    /// # Errors
    /// [`GuiError::ShutdownTimeout`], wenn `timeout` abläuft; der Thread bleibt dann
    /// zurück und endet mit dem Prozess (WAL-Recovery).
    pub fn shutdown(self, timeout: Duration) -> Result<(), GuiError> {
        let Self {
            commands,
            events,
            done,
            thread,
        } = self;
        // Ohne Sender und Empfänger endet die Schleife, auch wenn ein Kanal voll ist.
        drop(commands);
        drop(events);
        match done.recv_timeout(timeout) {
            Ok(()) | Err(std_mpsc::RecvTimeoutError::Disconnected) => {
                thread.join().map_err(|_| GuiError::Internal)
            }
            Err(std_mpsc::RecvTimeoutError::Timeout) => Err(GuiError::ShutdownTimeout),
        }
    }
}

/// Startet den Worker. `open` läuft in dessen Laufzeit; `wake` wird nach jedem Event gerufen.
///
/// # Errors
/// [`GuiError::Internal`], wenn Thread oder Laufzeit nicht erzeugt werden können.
pub fn spawn<B, F, Fut, W>(open: F, wake: W) -> Result<WorkerHandle, GuiError>
where
    B: Backend,
    F: FnOnce() -> Fut + Send + 'static,
    Fut: Future<Output = Result<B, GuiError>>,
    W: Fn() + Send + 'static,
{
    let (command_tx, command_rx) = mpsc::channel(COMMAND_CAPACITY);
    let (event_tx, event_rx) = mpsc::channel(EVENT_CAPACITY);
    let (done_tx, done_rx) = std_mpsc::sync_channel(1);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| GuiError::Internal)?;
    let thread = std::thread::Builder::new()
        .name("contextra-gui-worker".into())
        .spawn(move || {
            runtime.block_on(serve(open, command_rx, Outbox { event_tx, wake }));
            drop(runtime);
            // Fehlschlag heißt nur: niemand wartet mehr auf das Ende.
            if done_tx.send(()).is_err() {}
        })
        .map_err(|_| GuiError::Internal)?;
    Ok(WorkerHandle {
        commands: command_tx,
        events: event_rx,
        done: done_rx,
        thread,
    })
}

struct Outbox<W> {
    event_tx: mpsc::Sender<Event>,
    wake: W,
}

impl<W: Fn()> Outbox<W> {
    async fn emit(&self, event: Event) {
        // Fehlschlag heißt: die Oberfläche schließt gerade; es gibt keinen Empfänger.
        if self.event_tx.send(event).await.is_ok() {
            (self.wake)();
        }
    }
}

async fn serve<B, F, Fut, W>(open: F, mut commands: mpsc::Receiver<Command>, out: Outbox<W>)
where
    B: Backend,
    F: FnOnce() -> Fut,
    Fut: Future<Output = Result<B, GuiError>>,
    W: Fn(),
{
    let mut backend = match open().await {
        Ok(backend) => backend,
        Err(e) => return out.emit(Event::OpenFailed(e)).await,
    };
    match backend.health().await {
        Ok(health) => out.emit(Event::Opened(health)).await,
        Err(e) => out.emit(Event::OpenFailed(e)).await,
    }
    while let Some(command) = commands.recv().await {
        let (id, result) = match command {
            Command::Shutdown => break,
            Command::ListCollections { id } => {
                (id, backend.collections().await.map(Reply::Collections))
            }
            Command::Health { id } => (id, backend.health().await.map(Reply::Health)),
            Command::Search {
                id,
                collection,
                query,
                limit,
            } => (
                id,
                backend
                    .search(&collection, &query, limit)
                    .await
                    .map(Reply::Hits),
            ),
            Command::GetDocument {
                id,
                collection,
                doc_id,
            } => (
                id,
                backend
                    .document(&collection, &doc_id)
                    .await
                    .map(Reply::Document),
            ),
            Command::DeleteDocument {
                id,
                collection,
                doc_id,
            } => (
                id,
                backend
                    .delete_document(&collection, &doc_id)
                    .await
                    .map(|()| Reply::Deleted),
            ),
            Command::ErasePlan { id, target } => {
                (id, backend.erase_plan(&target).await.map(Reply::Plan))
            }
            Command::EraseExecute {
                id,
                expected,
                reason,
            } => (
                id,
                erase_if_unchanged(&mut backend, &expected, &reason).await,
            ),
            Command::EraseStatus { id, erasure_id } => {
                (id, backend.erase_status(erasure_id).await.map(Reply::Erase))
            }
        };
        out.emit(Event::Done { id, result }).await;
    }
    let closed = match tokio::time::timeout(SHUTDOWN_TIMEOUT, backend.close()).await {
        Ok(result) => result,
        Err(_) => Err(GuiError::ShutdownTimeout),
    };
    out.emit(Event::Closed(closed)).await;
}

/// Plan-Bindung (`PLAN.md` §6.3): frischer Dry-Run direkt vor der Ausführung.
/// Die Lücke zwischen Vergleich und `erase` bleibt (E6).
async fn erase_if_unchanged<B: Backend>(
    backend: &mut B,
    expected: &crate::api::PlanSnapshot,
    reason: &str,
) -> Result<Reply, GuiError> {
    let current = backend.erase_plan(&expected.target).await?;
    if current != *expected {
        return Ok(Reply::PlanChanged);
    }
    backend
        .erase(&expected.target, reason)
        .await
        .map(Reply::Erase)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::{CmdId, GuiEraseTarget, PlanSnapshot};
    use crate::backend::mock::MockBackend;

    fn start(grow_on_plan: bool) -> Result<WorkerHandle, GuiError> {
        let mut backend = MockBackend::demo();
        backend.grow_on_plan = grow_on_plan;
        let mut worker = spawn(move || async move { Ok(backend) }, || {})?;
        assert!(matches!(worker.blocking_event(), Some(Event::Opened(_))));
        Ok(worker)
    }

    fn call(worker: &mut WorkerHandle, command: Command) -> Result<Reply, GuiError> {
        worker.send(command)?;
        match worker.blocking_event() {
            Some(Event::Done { result, .. }) => result,
            _ => Err(GuiError::WorkerGone),
        }
    }

    fn plan(worker: &mut WorkerHandle) -> Result<PlanSnapshot, GuiError> {
        let target = GuiEraseTarget::Collection {
            collection: "demo".into(),
        };
        match call(
            worker,
            Command::ErasePlan {
                id: CmdId(1),
                target,
            },
        )? {
            Reply::Plan(plan) => Ok(plan),
            _ => Err(GuiError::Internal),
        }
    }

    fn execute(worker: &mut WorkerHandle, expected: PlanSnapshot) -> Result<Reply, GuiError> {
        call(
            worker,
            Command::EraseExecute {
                id: CmdId(2),
                expected,
                reason: "Test".into(),
            },
        )
    }

    #[test]
    fn unchanged_plan_is_executed() -> Result<(), GuiError> {
        let mut worker = start(false)?;
        let expected = plan(&mut worker)?;
        assert!(matches!(execute(&mut worker, expected)?, Reply::Erase(_)));
        worker.shutdown(SHUTDOWN_TIMEOUT)
    }

    #[test]
    fn changed_plan_aborts_without_erasing() -> Result<(), GuiError> {
        let mut worker = start(true)?;
        let expected = plan(&mut worker)?;
        assert!(matches!(
            execute(&mut worker, expected)?,
            Reply::PlanChanged
        ));
        let listed = call(&mut worker, Command::ListCollections { id: CmdId(3) })?;
        assert!(matches!(listed, Reply::Collections(c) if c.len() == 1));
        worker.shutdown(SHUTDOWN_TIMEOUT)
    }

    #[test]
    fn failed_open_is_reported() -> Result<(), GuiError> {
        let mut worker = spawn(|| async { Err::<MockBackend, _>(GuiError::Corrupt) }, || {})?;
        assert!(matches!(
            worker.blocking_event(),
            Some(Event::OpenFailed(GuiError::Corrupt))
        ));
        worker.shutdown(SHUTDOWN_TIMEOUT)
    }
}
