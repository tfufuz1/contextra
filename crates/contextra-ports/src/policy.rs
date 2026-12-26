//! Policy enforcement port contracts (`EgressPolicy`).

/// Egress evaluation decision.
#[derive(Clone, PartialEq, Eq)]
pub enum EgressDecision {
    /// Request is permitted to leave without modification.
    Allow,
    /// Request is permitted but payload must be redacted or sanitized.
    Redact(String),
    /// Request is denied.
    Deny(String),
}

// `Redact` trägt die ausgehende Nutzlast; sie erscheint nur als Länge (`SPEC §9.2.1`, `B-156`).
impl std::fmt::Debug for EgressDecision {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Allow => f.write_str("Allow"),
            Self::Redact(payload) => write!(f, "Redact(len={})", payload.len()),
            Self::Deny(reason) => f.debug_tuple("Deny").field(reason).finish(),
        }
    }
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
