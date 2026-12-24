//! # Modul: search::rescore
//!
//! **Zweck:** Vollpräzisionsvektoren für das Nachbewerten aus dem Store (`B-717`, `DR2-07`).
//! Nur ein Index ohne Rohvektoren im RAM braucht die Quelle.

use contextra_store::record::{decode_vector_into, vector_key};
use contextra_store::BatchReader;
use contextra_types::{CatalogColId, ChunkSlot, ContextraError, GenerationId, Result, TenantId};
use contextra_vector::{RescoreReader, VectorError};
use parking_lot::Mutex;

use crate::erasure::ErasureGate;

/// Liest die Vektoren einer Generation in einem Stapel über [`BatchReader::get_many`].
///
/// Ein fehlender Vektor oder eine falsche Dimension ist ein Fehler. `None` gibt es nur für
/// Slots, die das Löschgate sperrt.
pub(crate) struct StoreRescoreReader<'a> {
    pub(crate) batch: &'a BatchReader,
    pub(crate) gate: &'a ErasureGate,
    pub(crate) tenant: TenantId,
    pub(crate) col: CatalogColId,
    pub(crate) gen: GenerationId,
    /// Dimension der Anfrage, die jeder Vektor haben muss.
    pub(crate) dim: usize,
    /// Ursache des letzten Lesefehlers: [`VectorError`] trägt sie nur als Text.
    pub(crate) cause: Mutex<Option<ContextraError>>,
}

impl StoreRescoreReader<'_> {
    fn read(&self, slots: &[ChunkSlot], out: &mut Vec<Option<Vec<f32>>>) -> Result<()> {
        let keys: Vec<_> = slots
            .iter()
            .map(|&slot| vector_key(self.tenant, self.col, self.gen, slot))
            .collect();
        let refs: Vec<&[u8]> = keys.iter().map(|key| key.as_ref()).collect();
        let found = self.batch.get_many(&refs)?;
        for (&slot, raw) in slots.iter().zip(found) {
            let Some(raw) = raw else {
                if self.gate.is_blocked(self.tenant, self.col, self.gen, slot) {
                    out.push(None);
                    continue;
                }
                return Err(ContextraError::Storage(
                    format!("Vektor zu Slot {} fehlt im Store", slot.0).into(),
                ));
            };
            let mut values = Vec::new();
            decode_vector_into(&raw, &mut values)?;
            if values.len() != self.dim {
                return Err(ContextraError::Storage(
                    format!(
                        "Vektor zu Slot {} hat Dimension {} statt {}",
                        slot.0,
                        values.len(),
                        self.dim
                    )
                    .into(),
                ));
            }
            out.push(Some(values));
        }
        Ok(())
    }
}

impl RescoreReader for StoreRescoreReader<'_> {
    fn read_vectors_batch(
        &self,
        slots: &[ChunkSlot],
        out: &mut Vec<Option<Vec<f32>>>,
    ) -> contextra_vector::VectorResult<()> {
        out.clear();
        self.read(slots, out).map_err(|cause| {
            let error = VectorError::Io(format!("Vektoren nachlesen: {cause}"));
            *self.cause.lock() = Some(cause);
            error
        })
    }
}
