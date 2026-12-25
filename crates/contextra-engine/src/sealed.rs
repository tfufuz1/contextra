//! Lesen gespeicherter Chunk-Datensätze, Vektoren und Manifeste, versiegelt oder nicht
//! (`D-229` Teilschritt 4 & 5, `L-7`).
//!
//! Jeder Leser der Engine geht über diese Funktionen. Ein nicht öffenbarer Datensatz oder Vektor
//! wird nur übersprungen, wenn er gesperrt ist ([`unless_gated`], [`unless_gated_vector`]); sonst
//! ist er ein Fehler.

use bytes::Bytes;
use contextra_store::record::{
    decode_vector_into, ChunkRecord, DocumentManifest, SealedDocumentManifest,
    SEALED_MANIFEST_VERSION, SEALED_VALUE_VERSION,
};
use contextra_store::LsmStorage;
use contextra_types::{CatalogColId, ContextraError, DocKey, Result, TenantId};

/// `true` für einen versiegelten Datensatz- oder Vektorwert (`0x81 | Umschlag`).
pub(crate) fn is_sealed(value: &[u8]) -> bool {
    value.first() == Some(&SEALED_VALUE_VERSION)
}

/// `true` für ein versiegeltes Dokument-Manifest (`0x82`).
pub(crate) fn is_sealed_manifest(value: &[u8]) -> bool {
    value.first() == Some(&SEALED_MANIFEST_VERSION)
}

/// Liest die Manifest-Version aus einem unversiegelten (`0x01`) oder versiegelten (`0x82`)
/// Manifest ohne Schlüsselzugriff.
pub(crate) fn manifest_version(value: &[u8]) -> Result<u64> {
    if is_sealed_manifest(value) {
        Ok(SealedDocumentManifest::decode(value)?.version)
    } else {
        Ok(DocumentManifest::decode(value)?.version)
    }
}

/// Dekodiert einen Stapel; die Schlüsselregistratur wird nur für versiegelte Werte gebraucht.
/// Im Strict-Mode (`INCOMPAT_SEALED_SINCE_GENESIS`) ergibt jeder unversiegelte Datensatz
/// `Err(CryptoError::IntegrityViolation.into())` ohne Klartext-Rückfall.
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
    let strict = storage.is_sealed_since_genesis();
    if !values.iter().any(|value| is_sealed(value)) {
        return Ok(values
            .iter()
            .map(|value| {
                if strict {
                    Err(contextra_crypto::CryptoError::IntegrityViolation.into())
                } else {
                    ChunkRecord::decode(value)
                }
            })
            .collect());
    }
    if strict && values.iter().any(|value| !is_sealed(value)) {
        let mask: Vec<bool> = values.iter().map(|v| is_sealed(v)).collect();
        let sealed_only: Vec<Bytes> = values.into_iter().filter(|v| is_sealed(v)).collect();
        let opened = storage
            .with_document_crypto(move |crypto| crypto.open_records(tenant, col, &sealed_only))
            .await?;
        let mut iter = opened.into_iter();
        return Ok(mask
            .into_iter()
            .map(|sealed| {
                if sealed {
                    iter.next().unwrap_or_else(|| {
                        Err(ContextraError::Internal(
                            "Datensatz ohne Dekodierergebnis".into(),
                        ))
                    })
                } else {
                    Err(contextra_crypto::CryptoError::IntegrityViolation.into())
                }
            })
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

/// Dekodiert einen Stapel Manifeste (`0x01` oder `0x82`); die Schlüsselregistratur wird nur für
/// versiegelte Manifeste gebraucht. Im Strict-Mode (`INCOMPAT_SEALED_SINCE_GENESIS`) ergibt
/// jedes unversiegelte Manifest `Err(CryptoError::IntegrityViolation.into())`.
///
/// # Errors
/// `CapabilityUnsupported` ohne Registratur, `Storage`/`Crypto` bei unlesbarer Schlüsseldatei;
/// Fehler einzelner Manifeste stehen in der Ergebnisliste.
pub(crate) async fn decode_manifests(
    storage: &LsmStorage,
    tenant: TenantId,
    col: CatalogColId,
    items: Vec<(DocKey, Bytes)>,
) -> Result<Vec<Result<DocumentManifest>>> {
    let strict = storage.is_sealed_since_genesis();
    if !items.iter().any(|(_, value)| is_sealed_manifest(value)) {
        return Ok(items
            .iter()
            .map(|(_, value)| {
                if strict {
                    Err(contextra_crypto::CryptoError::IntegrityViolation.into())
                } else {
                    DocumentManifest::decode(value)
                }
            })
            .collect());
    }
    if strict && items.iter().any(|(_, value)| !is_sealed_manifest(value)) {
        let mask: Vec<bool> = items.iter().map(|(_, v)| is_sealed_manifest(v)).collect();
        let sealed_only: Vec<(DocKey, Bytes)> = items
            .into_iter()
            .filter(|(_, v)| is_sealed_manifest(v))
            .collect();
        let opened = storage
            .with_document_crypto(move |crypto| crypto.open_manifests(tenant, col, &sealed_only))
            .await?;
        let mut iter = opened.into_iter();
        return Ok(mask
            .into_iter()
            .map(|sealed| {
                if sealed {
                    iter.next().unwrap_or_else(|| {
                        Err(ContextraError::Internal(
                            "Manifest ohne Dekodierergebnis".into(),
                        ))
                    })
                } else {
                    Err(contextra_crypto::CryptoError::IntegrityViolation.into())
                }
            })
            .collect());
    }
    storage
        .with_document_crypto(move |crypto| crypto.open_manifests(tenant, col, &items))
        .await
}

/// [`decode_manifests`] für ein einzelnes Manifest.
///
/// # Errors
/// Wie [`decode_manifests`], dazu der Fehler des Manifests.
pub(crate) async fn decode_manifest(
    storage: &LsmStorage,
    tenant: TenantId,
    col: CatalogColId,
    doc_key: &DocKey,
    value: Bytes,
) -> Result<DocumentManifest> {
    if !is_sealed_manifest(&value) {
        if storage.is_sealed_since_genesis() {
            return Err(contextra_crypto::CryptoError::IntegrityViolation.into());
        }
        return DocumentManifest::decode(&value);
    }
    decode_manifests(storage, tenant, col, vec![(doc_key.clone(), value)])
        .await?
        .pop()
        .ok_or_else(|| ContextraError::Internal("Manifest ohne Dekodierergebnis".into()))?
}

/// Dekodiert einen Stapel Vektoren (`0x01` oder `0x81`); die Schlüsselregistratur wird nur für
/// versiegelte Vektoren gebraucht. Im Strict-Mode (`INCOMPAT_SEALED_SINCE_GENESIS`) ergibt
/// jeder unversiegelte Vektor `Err(CryptoError::IntegrityViolation.into())`.
///
/// # Errors
/// `CapabilityUnsupported` ohne Registratur, `Storage`/`Crypto` bei unlesbarer Schlüsseldatei;
/// Fehler einzelner Vektoren stehen in der Ergebnisliste.
pub(crate) async fn decode_vectors(
    storage: &LsmStorage,
    tenant: TenantId,
    col: CatalogColId,
    items: Vec<(DocKey, Bytes)>,
) -> Result<Vec<Result<(u32, Vec<f32>)>>> {
    let strict = storage.is_sealed_since_genesis();
    if !items.iter().any(|(_, value)| is_sealed(value)) {
        return Ok(items
            .iter()
            .map(|(_, value)| {
                if strict {
                    Err(contextra_crypto::CryptoError::IntegrityViolation.into())
                } else {
                    let mut out = Vec::new();
                    let dim = decode_vector_into(value, &mut out)?;
                    Ok((dim, out))
                }
            })
            .collect());
    }
    if strict && items.iter().any(|(_, value)| !is_sealed(value)) {
        let mask: Vec<bool> = items.iter().map(|(_, v)| is_sealed(v)).collect();
        let sealed_only: Vec<(DocKey, Bytes)> =
            items.into_iter().filter(|(_, v)| is_sealed(v)).collect();
        let opened = storage
            .with_document_crypto(move |crypto| crypto.open_vectors(tenant, col, &sealed_only))
            .await?;
        let mut iter = opened.into_iter();
        return Ok(mask
            .into_iter()
            .map(|sealed| {
                if sealed {
                    iter.next().unwrap_or_else(|| {
                        Err(ContextraError::Internal(
                            "Vektor ohne Dekodierergebnis".into(),
                        ))
                    })
                } else {
                    Err(contextra_crypto::CryptoError::IntegrityViolation.into())
                }
            })
            .collect());
    }
    storage
        .with_document_crypto(move |crypto| crypto.open_vectors(tenant, col, &items))
        .await
}

/// [`decode_vectors`] für einen einzelnen Vektor.
///
/// # Errors
/// Wie [`decode_vectors`], dazu der Fehler des Vektors.
pub(crate) async fn decode_vector(
    storage: &LsmStorage,
    tenant: TenantId,
    col: CatalogColId,
    doc_key: &DocKey,
    value: Bytes,
) -> Result<(u32, Vec<f32>)> {
    if !is_sealed(&value) {
        if storage.is_sealed_since_genesis() {
            return Err(contextra_crypto::CryptoError::IntegrityViolation.into());
        }
        let mut out = Vec::new();
        let dim = decode_vector_into(&value, &mut out)?;
        return Ok((dim, out));
    }
    decode_vectors(storage, tenant, col, vec![(doc_key.clone(), value)])
        .await?
        .pop()
        .ok_or_else(|| ContextraError::Internal("Vektor ohne Dekodierergebnis".into()))?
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

/// `None` nur für einen gesperrten Vektor, dessen Schlüssel ihn nicht mehr öffnet. Jeder andere
/// Fehler bleibt einer.
pub(crate) fn unless_gated_vector(
    vector: Result<(u32, Vec<f32>)>,
    gated: bool,
) -> Result<Option<(u32, Vec<f32>)>> {
    match vector {
        Ok(vector) => Ok(Some(vector)),
        Err(ContextraError::Crypto(_)) if gated => Ok(None),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests;
