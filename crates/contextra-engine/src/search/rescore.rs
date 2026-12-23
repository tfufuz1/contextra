//! # Modul: search::rescore
//!
//! **Zweck:** Vollpräzisionsvektoren für das Nachbewerten aus dem Store (`B-717`, `DR2-07`).
//! Nur ein Index ohne Rohvektoren im RAM braucht die Quelle.

use contextra_store::record::{decode_vector_into, vector_key};
use contextra_store::BatchReader;
use contextra_types::{CatalogColId, ChunkSlot, GenerationId, TenantId};
use contextra_vector::{RescoreReader, VectorError};

/// Liest die Vektoren einer Generation in einem Stapel über [`BatchReader::get_many`].
pub(crate) struct StoreRescoreReader<'a> {
    pub(crate) batch: &'a BatchReader,
    pub(crate) tenant: TenantId,
    pub(crate) col: CatalogColId,
    pub(crate) gen: GenerationId,
}

impl RescoreReader for StoreRescoreReader<'_> {
    fn read_vectors_batch(
        &self,
        slots: &[ChunkSlot],
        out: &mut Vec<Option<Vec<f32>>>,
    ) -> contextra_vector::VectorResult<()> {
        out.clear();
        let keys: Vec<_> = slots
            .iter()
            .map(|&slot| vector_key(self.tenant, self.col, self.gen, slot))
            .collect();
        let refs: Vec<&[u8]> = keys.iter().map(|key| key.as_ref()).collect();
        let found = self
            .batch
            .get_many(&refs)
            .map_err(|e| VectorError::Io(format!("Vektoren nachlesen: {e}")))?;
        for raw in found {
            let Some(raw) = raw else {
                out.push(None);
                continue;
            };
            let mut values = Vec::new();
            decode_vector_into(&raw, &mut values)
                .map_err(|e| VectorError::Index(format!("Vektor nicht lesbar: {e}")))?;
            out.push(Some(values));
        }
        Ok(())
    }
}
