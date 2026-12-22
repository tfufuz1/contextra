//! Nicht-blockierender Schreib-Port `CommitSink` und sein Ticket `CommitHandle`
//! (`SPEC §5.9` Nr. 3, `D-209`, `B-152`).
//!
//! Umsetzung im Store und Übernahme durch die Engine folgen mit `DR1-16` (`CommitActor`,
//! `CommitTicket`) und `B-713`. Das Modul kennt weder Laufzeit noch Uhr: [`CommitHandle`] ist ein
//! gewöhnlicher `core::future::Future`, den jeder Executor treiben kann (`INV-LAYER-2`).

use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use contextra_types::{CommitLane, CommitSeq, Result};

use crate::commit_applier::{CommitOutcome, CommitReceipt, CommitRequest, StagedOp};

/// Stand eines eingereichten Commits, abgefragt ohne zu warten ([`CommitHandle::poll_seq`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommitStatus {
    /// Noch nicht entschieden. Aus diesem Stand folgt nichts über die Dauerhaftigkeit.
    Pending,
    /// Dauerhaft geschrieben und sichtbar, wie [`CommitOutcome::Committed`].
    Committed(CommitSeq),
    /// Abgewiesen, beweisbar nichts geschrieben, wie [`CommitOutcome::Rejected`].
    Rejected,
    /// Ausgang unbekannt, wie [`CommitOutcome::DurabilityOutcomeUnknown`]. Nie als
    /// Ablehnung lesen: Der Commit kann nach einem Neustart sichtbar sein.
    OutcomeUnknown,
}

/// Ticket eines angenommenen Commits.
///
/// Die Annahme sagt noch nichts über die Dauerhaftigkeit. Zugesagt ist sie erst mit
/// [`CommitOutcome::Committed`], entweder über `.await` oder über [`Self::wait`].
/// `Box<dyn CommitHandle>` ist selbst ein `Future`, weil der Trait `Unpin` verlangt.
///
/// # Vertrag
///
/// 1. **Genau ein Ausgang.** Ein einmal gemeldeter Ausgang ändert seine Art nicht mehr. Auch ein
///    erneutes `poll` nach `Ready` meldet nach `Committed` nie eine Ablehnung und bricht nicht
///    mit einer Panik ab.
/// 2. **Fallenlassen bricht nichts ab.** Ohne Ticket läuft der Commit weiter; nur sein Ausgang
///    geht verloren.
/// 3. **Abriss ist unbekannt.** Endet der Schreib-Thread, bevor er den Ausgang meldet, lautet
///    dieser [`CommitOutcome::DurabilityOutcomeUnknown`]. Kein Wartender bleibt hängen.
#[must_use = "erst das Warten auf das Ticket sagt die Dauerhaftigkeit zu"]
pub trait CommitHandle: Future<Output = CommitOutcome> + Send + Unpin {
    /// Blockiert den Thread bis zum Ausgang.
    ///
    /// Nicht auf einem Executor-Thread oder dem `ComputePool` aufrufen (`INV-ASYNC-1`), dort
    /// `.await` verwenden. Das Ticket wird verbraucht, damit niemand zweimal darauf wartet.
    fn wait(self: Box<Self>) -> CommitOutcome;

    /// Wie [`Self::wait`], wartet aber höchstens `timeout`.
    ///
    /// Steht der Ausgang bei Fristablauf fest, wird er gemeldet. Sonst lautet das Ergebnis
    /// [`CommitOutcome::DurabilityOutcomeUnknown`], **nie** `Rejected`: Der Commit ist angenommen
    /// und kann noch dauerhaft werden. Wer ihn als abgelehnt liest und wiederholt, schreibt
    /// womöglich doppelt. Die Umsetzung misst die Zeit über ihren injizierten
    /// [`Clock`](crate::Clock).
    fn wait_timeout(self: Box<Self>, timeout: Duration) -> CommitOutcome;

    /// Fragt den Stand ab, ohne zu blockieren und ohne das Ticket zu verbrauchen.
    fn poll_seq(&self) -> CommitStatus;
}

/// Synchroner Schreib-Port des Speicherkerns, objektsicher als `Arc<dyn CommitSink>`.
///
/// # Vertrag
///
/// - **Nicht blockierend.** [`Self::submit`] und [`Self::submit_opaque`] kehren zurück, ohne auf
///   Platte, Gruppen-Commit oder Dauerhaftigkeit zu warten. Ist die Warteschlange der Spur voll,
///   liefern sie `Overloaded`, statt zu warten.
/// - **`Err` heißt nicht angenommen.** Es wurde beweisbar nichts geschrieben. Alles, was nach der
///   Annahme geschieht, meldet ausschließlich das Ticket.
/// - **Reihenfolge.** Zwei nacheinander vom selben Thread in dieselbe Spur eingereichte Commits
///   erhalten aufsteigende Sequenzen, sofern beide dauerhaft werden. Zwischen Spuren gilt keine
///   Reihenfolge.
pub trait CommitSink: Send + Sync {
    /// Reicht `request` in die Spur `lane` ein und liefert das Ticket.
    ///
    /// # Fehler
    /// Die Anfrage wurde nicht angenommen, etwa `Overloaded`, `Poisoned`, `ReadOnlyDegraded`,
    /// `ReadOnlyFilesystem`, `Closed` oder `InvalidInput`.
    fn submit(&self, lane: CommitLane, request: CommitRequest) -> Result<Box<dyn CommitHandle>>;

    /// Reicht eine Operationsfolge als einen atomaren Batch ein.
    ///
    /// Umsetzungen dürfen dies überschreiben, müssen aber dasselbe bewirken wie [`Self::submit`]
    /// mit [`CommitRequest::SubmitBatch`].
    ///
    /// # Fehler
    /// Wie [`Self::submit`].
    fn submit_opaque(&self, lane: CommitLane, ops: Vec<StagedOp>) -> Result<Box<dyn CommitHandle>> {
        self.submit(lane, CommitRequest::SubmitBatch { ops })
    }

    /// Reicht einen Batch ein und blockiert bis zum Ausgang.
    ///
    /// Nur für Verwaltungs- und CLI-Pfade. In Ring 3 verboten (`INV-ASYNC-1`, Gate mit `DR1-20`).
    ///
    /// # Fehler
    /// Wie [`Self::submit`], dazu der Ablehnungsgrund oder `DurabilityOutcomeUnknown`.
    fn commit_opaque_blocking(
        &self,
        lane: CommitLane,
        ops: Vec<StagedOp>,
    ) -> Result<CommitReceipt> {
        self.submit_opaque(lane, ops)?.wait().into_receipt()
    }
}

// Beide Weiterleitungen reichen jede Methode durch, auch die mit Standardumsetzung. Fehlte eine,
// liefe hinter `Arc` der Standard des Traits statt der Überschreibung von `T`.
macro_rules! leite_commit_sink_weiter {
    ($($zeiger:ident),+) => {$(
        impl<T: CommitSink + ?Sized> CommitSink for $zeiger<T> {
            fn submit(
                &self,
                lane: CommitLane,
                request: CommitRequest,
            ) -> Result<Box<dyn CommitHandle>> {
                (**self).submit(lane, request)
            }

            fn submit_opaque(
                &self,
                lane: CommitLane,
                ops: Vec<StagedOp>,
            ) -> Result<Box<dyn CommitHandle>> {
                (**self).submit_opaque(lane, ops)
            }

            fn commit_opaque_blocking(
                &self,
                lane: CommitLane,
                ops: Vec<StagedOp>,
            ) -> Result<CommitReceipt> {
                (**self).commit_opaque_blocking(lane, ops)
            }
        }
    )+};
}

leite_commit_sink_weiter!(Arc, Box);
