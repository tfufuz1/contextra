//! # Bestätigungsprotokoll außerhalb des Prüflings (B-901)
//!
//! Der Prüfling (SUT) darf sein eigenes Protokoll nicht selbst führen: [`AckLog`] liegt in der
//! Testharness. Sie trägt eine Op erst ein, nachdem das SUT sie **bestätigt** hat. Nach
//! Absturz und Neustart muss gelten: bestätigte Ops ⊆ wiederhergestellte Ops.

use std::collections::BTreeSet;
use std::sync::Arc;

use parking_lot::Mutex;

/// Außerhalb des SUT geführtes Bestätigungsprotokoll (`Clone` teilt den Zustand).
#[derive(Debug, Clone, Default)]
pub struct AckLog {
    acked: Arc<Mutex<BTreeSet<u64>>>,
}

impl AckLog {
    /// Leeres Protokoll.
    pub fn new() -> Self {
        Self::default()
    }

    /// Das SUT hat Op `id` als dauerhaft bestätigt.
    pub fn ack(&self, id: u64) {
        self.acked.lock().insert(id);
    }

    /// Bestätigte Op-IDs, aufsteigend.
    pub fn acked(&self) -> Vec<u64> {
        self.acked.lock().iter().copied().collect()
    }

    /// Prüft bestätigt ⊆ wiederhergestellt; `Err` enthält die verlorenen bestätigten IDs.
    pub fn check_recovered<I: IntoIterator<Item = u64>>(
        &self,
        recovered: I,
    ) -> Result<(), Vec<u64>> {
        let rec: BTreeSet<u64> = recovered.into_iter().collect();
        let lost: Vec<u64> = self.acked.lock().difference(&rec).copied().collect();
        if lost.is_empty() {
            Ok(())
        } else {
            Err(lost)
        }
    }
}
