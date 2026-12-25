//! # Modul: search::rescore
//!
//! **Zweck:** Vollpräzisionsvektoren für das Nachbewerten aus dem Store (`B-717`, `DR2-07`, `D-229`).
//! Nur ein Index ohne Rohvektoren im RAM braucht die Quelle.

use contextra_store::record::{decode_vector_into, vector_key};
use contextra_store::BatchReader;
use contextra_types::{
    CatalogColId, ChunkSlot, ContextraError, DocKey, GenerationId, Result, TenantId,
};
use contextra_vector::{RescoreReader, VectorError};
use parking_lot::Mutex;

use crate::apply::views::CollectionView;
use crate::erasure::ErasureGate;

/// Liest die Vektoren einer Generation in einem Stapel über [`BatchReader::get_many`] und öffnet
/// versiegelte Vektoren synchron über [`BatchReader::open_vectors_sync`] (`D-229`).
///
/// Ein fehlender Vektor oder eine falsche Dimension ist ein Fehler. `None` gibt es nur für
/// Slots, die das Löschgate sperrt.
pub(crate) struct StoreRescoreReader<'a> {
    pub(crate) batch: &'a BatchReader,
    pub(crate) view: &'a CollectionView,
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
    fn check_dim(&self, slot: ChunkSlot, values: &[f32]) -> Result<()> {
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
        Ok(())
    }

    fn read(&self, slots: &[ChunkSlot], out: &mut Vec<Option<Vec<f32>>>) -> Result<()> {
        let keys: Vec<_> = slots
            .iter()
            .map(|&slot| vector_key(self.tenant, self.col, self.gen, slot))
            .collect();
        let refs: Vec<&[u8]> = keys.iter().map(|key| key.as_ref()).collect();
        let found = self.batch.get_many(&refs)?;

        let any_sealed = found
            .iter()
            .flatten()
            .any(|raw| crate::sealed::is_sealed(raw));
        if !any_sealed {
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
                self.check_dim(slot, &values)?;
                out.push(Some(values));
            }
            return Ok(());
        }

        // Kurze Lesesperre nur für die `k`-Kandidaten; vor `open_vectors_sync` wieder frei.
        let doc_keys: Vec<Option<DocKey>> = {
            let st = self.view.state.read();
            slots
                .iter()
                .map(|slot| st.slot_doc.get(slot).cloned())
                .collect()
        };

        let mut slot_out: Vec<Option<Vec<f32>>> = vec![None; slots.len()];
        let mut to_open_idx = Vec::with_capacity(slots.len());
        let mut to_open_items = Vec::with_capacity(slots.len());
        for (idx, ((&slot, raw), doc_key)) in slots.iter().zip(found).zip(doc_keys).enumerate() {
            let Some(raw) = raw else {
                if self.gate.is_blocked(self.tenant, self.col, self.gen, slot) {
                    continue;
                }
                return Err(ContextraError::Storage(
                    format!("Vektor zu Slot {} fehlt im Store", slot.0).into(),
                ));
            };
            if crate::sealed::is_sealed(&raw) {
                let Some(doc_key) = doc_key else {
                    if self.gate.is_blocked(self.tenant, self.col, self.gen, slot) {
                        continue;
                    }
                    return Err(ContextraError::Storage(
                        format!("DocKey zu versiegeltem Vektor-Slot {} fehlt", slot.0).into(),
                    ));
                };
                to_open_idx.push((idx, slot));
                to_open_items.push((doc_key, raw));
            } else {
                let mut values = Vec::new();
                decode_vector_into(&raw, &mut values)?;
                self.check_dim(slot, &values)?;
                if let Some(entry) = slot_out.get_mut(idx) {
                    *entry = Some(values);
                }
            }
        }

        if !to_open_items.is_empty() {
            let opened = self
                .batch
                .open_vectors_sync(self.tenant, self.col, &to_open_items)?;
            for ((idx, slot), res) in to_open_idx.into_iter().zip(opened) {
                let gated = self.gate.is_blocked(self.tenant, self.col, self.gen, slot);
                let Some((_dim, values)) = crate::sealed::unless_gated_vector(res, gated)? else {
                    continue;
                };
                self.check_dim(slot, &values)?;
                if let Some(entry) = slot_out.get_mut(idx) {
                    *entry = Some(values);
                }
            }
        }
        out.extend(slot_out);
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
