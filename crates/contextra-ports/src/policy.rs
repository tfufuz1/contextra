//! Policy enforcement port contracts (`EgressPolicy`).

/// Egress evaluation decision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EgressDecision {
    /// Request is permitted to leave without modification.
    Allow,
    /// Request is permitted but payload must be redacted or sanitized.
    Redact(String),
    /// Request is denied.
    Deny(String),
}

/// Dynamic port trait for evaluating data egress policies.
pub trait EgressPolicy: Send + Sync {
    /// Evaluates if the outgoing content complies with data governance and egress rules.
    ///
    /// # Fehler
    /// Keine; garantiert fehlerfrei über `EgressDecision` abgebildet.
    /// # Crash
    /// Reiner Rechenvorgang im Arbeitsspeicher; keine persistente Mutation.
    fn evaluate(&self, ctx: &contextra_types::RequestContext, payload: &str) -> EgressDecision;
}

/// Prelude for policy ports.
pub mod prelude {
    pub use super::{EgressDecision, EgressPolicy};
}
