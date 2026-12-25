//! Lesen gespeicherter Chunk-Datensätze, versiegelt oder nicht (`D-229` Teilschritt 4, `L-7`).
//!
//! Jeder Leser der Engine geht über diese Funktionen. Ein nicht öffenbarer Datensatz wird nur
//! übersprungen, wenn er gesperrt ist ([`unless_gated`]); sonst ist er ein Fehler.

use bytes::Bytes;
use contextra_store::record::{ChunkRecord, SEALED_VALUE_VERSION};
use contextra_store::LsmStorage;
use contextra_types::{CatalogColId, ContextraError, Result, TenantId};

/// `true` für einen versiegelten Wert (`0x81 | Umschlag`).
pub(crate) fn is_sealed(value: &[u8]) -> bool {
    value.first() == Some(&SEALED_VALUE_VERSION)
}

/// Dekodiert einen Stapel; die Schlüsselregistratur wird nur für versiegelte Werte gebraucht.
///
/// # Errors
/// `CapabilityUnsupported` ohne Registratur, `Storage`/`Crypto` bei unlesbarer Schlüsseldatei;
/// Fehler einzelner Datensätze stehen in der Ergebnisliste.
pub(crate) async fn decode_records(
    storage: &LsmStorage,
    tenant: TenantId,
    col: CatalogColId,
    values: Vec<Bytes>,
) -> Result<Vec<Result<ChunkRecord>>> {
    if !values.iter().any(|value| is_sealed(value)) {
        return Ok(values
            .iter()
            .map(|value| ChunkRecord::decode(value))
            .collect());
    }
    storage
        .with_document_crypto(move |crypto| crypto.open_records(tenant, col, &values))
        .await
}

/// [`decode_records`] für einen Wert.
///
/// # Errors
/// Wie [`decode_records`], dazu der Fehler des Datensatzes.
pub(crate) async fn decode_record(
    storage: &LsmStorage,
    tenant: TenantId,
    col: CatalogColId,
    value: Bytes,
) -> Result<ChunkRecord> {
    decode_records(storage, tenant, col, vec![value])
        .await?
        .pop()
        .ok_or_else(|| ContextraError::Internal("Datensatz ohne Dekodierergebnis".into()))?
}

/// `None` nur für einen gesperrten Datensatz, dessen Schlüssel ihn nicht mehr öffnet. Jeder
/// andere Fehler bleibt einer.
pub(crate) fn unless_gated(
    record: Result<ChunkRecord>,
    gated: bool,
) -> Result<Option<ChunkRecord>> {
    match record {
        Ok(record) => Ok(Some(record)),
        Err(ContextraError::Crypto(_)) if gated => Ok(None),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests;
