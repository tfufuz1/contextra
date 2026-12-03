//! Einzige Abbildung der WAL-Fehlerzustände auf `ContextraError` (`R-4`, `R-6`).

use super::PoisonCause;
use contextra_types::{ContextraError, PoisonCauseKind};

impl From<PoisonCause> for PoisonCauseKind {
    fn from(cause: PoisonCause) -> Self {
        match cause {
            PoisonCause::FsyncFailed => Self::FsyncFailed,
            PoisonCause::WriteFailed => Self::WriteFailed,
            PoisonCause::TruncateFailed => Self::TruncateFailed,
            PoisonCause::HmacChainDiverged => Self::HmacChainDiverged,
            PoisonCause::TornWrite => Self::TornWrite,
        }
    }
}

/// Der Handle weist die Operation ab; sie hat nichts geschrieben.
pub(crate) fn poisoned(cause: PoisonCause) -> ContextraError {
    ContextraError::Poisoned {
        cause: cause.into(),
    }
}

/// Ein I/O-Aufruf schlug fehl, nachdem Daten das Medium erreicht haben können.
pub(crate) fn outcome_unknown(cause: PoisonCause, detail: impl Into<String>) -> ContextraError {
    ContextraError::DurabilityOutcomeUnknown {
        cause: cause.into(),
        detail: detail.into(),
    }
}

/// Gibt einen Fehler an einen weiteren Wartenden weiter (Batch-Teilnehmer, Follower).
///
/// `ContextraError` ist nicht `Clone`; die typisierten Persistenzzustände bleiben erhalten,
/// alles andere wird als `Storage` mit `context` weitergereicht.
pub(crate) fn forward(context: &str, err: &ContextraError) -> ContextraError {
    match err {
        ContextraError::Poisoned { cause } => ContextraError::Poisoned { cause: *cause },
        ContextraError::DurabilityOutcomeUnknown { cause, detail } => {
            ContextraError::DurabilityOutcomeUnknown {
                cause: *cause,
                detail: if context.is_empty() {
                    detail.clone()
                } else {
                    format!("{context}: {detail}")
                },
            }
        }
        ContextraError::Storage(msg) if context.is_empty() => ContextraError::Storage(msg.clone()),
        ContextraError::Storage(msg) => ContextraError::Storage(format!("{context}: {msg}")),
        other if context.is_empty() => ContextraError::Storage(other.to_string()),
        other => ContextraError::Storage(format!("{context}: {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `WP-L1`: Jede Ursache bleibt über Abweisung, offenes Ergebnis und Weitergabe an
    /// Follower per `matches!` unterscheidbar.
    #[test]
    fn every_poison_cause_stays_typed() {
        let table = [
            (PoisonCause::FsyncFailed, PoisonCauseKind::FsyncFailed),
            (PoisonCause::WriteFailed, PoisonCauseKind::WriteFailed),
            (PoisonCause::TruncateFailed, PoisonCauseKind::TruncateFailed),
            (
                PoisonCause::HmacChainDiverged,
                PoisonCauseKind::HmacChainDiverged,
            ),
            (PoisonCause::TornWrite, PoisonCauseKind::TornWrite),
        ];
        for (cause, kind) in table {
            for error in [poisoned(cause), forward("follower", &poisoned(cause))] {
                assert!(
                    matches!(error, ContextraError::Poisoned { cause } if cause == kind),
                    "{error:?}"
                );
            }
            let unknown = outcome_unknown(cause, "io");
            for error in [forward("follower", &unknown), forward("", &unknown)] {
                assert!(
                    matches!(error, ContextraError::DurabilityOutcomeUnknown { cause, .. } if cause == kind),
                    "{error:?}"
                );
            }
        }
    }
}
