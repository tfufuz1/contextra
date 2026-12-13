//! Schritt 1 der Commit-Pipeline: Validierung, Inhalts-Hash, kanonische Kodierung und `UpsertPlan`.
//!
//! Läuft vollständig lock-frei außerhalb des Store-Aktors und vergibt keine Slots (`SPEC §6.9`).

use super::{DocumentWrite, ExpectedVersion, IngestChunk, PreparedCommit, MAX_ACL_LABELS};
use bytes::Bytes;
use contextra_ports::{CommitRequest, StagedOp};
use contextra_store::record::{
    ChunkRecord, ChunkSlotRef, DocumentManifest, StagedDocumentManifest, UpsertPlan,
};
use contextra_types::{CatalogColId, ChunkSlot, ContextraError, DocKey, Result, TenantId};
use std::collections::BTreeSet;

/// Validiert ein [`DocumentWrite`] gegen Dimension, NaN/Inf, ACL-Grenze und nicht-leere Chunks.
pub(crate) fn validate_write(write: &DocumentWrite, expected_dim: u32) -> Result<()> {
    if write.chunks.is_empty() {
        return Err(ContextraError::InvalidInput(
            "DocumentWrite muss mindestens einen Chunk enthalten".into(),
        ));
    }
    if write.acl_labels.len() > MAX_ACL_LABELS {
        return Err(ContextraError::InvalidInput(
            format!(
                "acl_labels überschreiten das Limit von {MAX_ACL_LABELS} ({} angegeben)",
                write.acl_labels.len()
            )
            .into(),
        ));
    }
    let expected_dim_usize = usize::try_from(expected_dim)
        .map_err(|_| ContextraError::InvalidInput("expected_dim überschreitet usize".into()))?;
    if write.source.uri.contains('\0') {
        return Err(ContextraError::InvalidInput(
            "source.uri enthält ein NUL-Byte".into(),
        ));
    }
    for (idx, chunk) in write.chunks.iter().enumerate() {
        if chunk.text.contains('\0') || chunk.section_id.contains('\0') {
            return Err(ContextraError::InvalidInput(
                format!("Chunk {idx}: Text oder section_id enthält ein NUL-Byte").into(),
            ));
        }
        if let Some(vec) = &chunk.vector {
            if vec.len() != expected_dim_usize {
                return Err(ContextraError::InvalidInput(
                    format!(
                        "Chunk {idx}: Vektordimension {} != erwartete Dimension {expected_dim}",
                        vec.len()
                    )
                    .into(),
                ));
            }
            if vec.iter().any(|v| !v.is_finite()) {
                return Err(ContextraError::InvalidInput(
                    format!("Chunk {idx}: Vektor enthält NaN oder Infinity").into(),
                ));
            }
        }
    }
    Ok(())
}

/// Berechnet den deterministischen BLAKE3-Inhalts-Hash über alle kanonisch kodierten Chunks.
pub(crate) fn compute_content_hash(encoded_chunks: &[Vec<u8>]) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    for bytes in encoded_chunks {
        let len = bytes.len() as u64;
        hasher.update(&len.to_le_bytes());
        hasher.update(bytes);
    }
    *hasher.finalize().as_bytes()
}

/// Kodiert alle Chunks eines [`DocumentWrite`] kanonisch als [`ChunkRecord`].
fn encode_chunks(doc_key: &DocKey, chunks: &[IngestChunk]) -> Result<Vec<Vec<u8>>> {
    let mut out = Vec::with_capacity(chunks.len());
    for chunk in chunks {
        let rec = ChunkRecord {
            doc_key: doc_key.clone(),
            chunk_index: chunk.chunk_index,
            section_id: chunk.section_id.clone(),
            flags: chunk.flags,
            metadata: chunk.metadata.clone(),
            text: chunk.text.clone(),
        };
        out.push(rec.encode()?);
    }
    Ok(out)
}

/// Bereitet ein `insert` oder `upsert` als einzelnen [`PreparedCommit`] vor (`D-88`).
///
/// `existing` ist das unter Pin gelesene aktuelle Manifest (falls vorhanden).
pub(crate) fn prepare_write(
    tenant: TenantId,
    col: CatalogColId,
    expected_dim: u32,
    write: &DocumentWrite,
    existing: Option<&DocumentManifest>,
) -> Result<Option<PreparedCommit>> {
    validate_write(write, expected_dim)?;

    let acl_set: BTreeSet<String> = write
        .acl_labels
        .iter()
        .map(|s| s.as_ref().to_string())
        .collect();

    // FCW-Vorprüfung gegen ExpectedVersion
    let fcw_expected: Option<u64> = match (write.expected_version, existing) {
        (ExpectedVersion::Absent, Some(m)) => {
            return Err(ContextraError::Conflict(
                format!(
                    "Dokument existiert bereits (Version {}), ExpectedVersion::Absent verletzt",
                    m.version
                )
                .into(),
            ));
        }
        (ExpectedVersion::Absent, None) => None,
        (ExpectedVersion::Exactly(v), Some(m)) if m.version != v => {
            return Err(ContextraError::Conflict(
                format!("Version-Konflikt: erwartet {v}, aktuell {}", m.version).into(),
            ));
        }
        (ExpectedVersion::Exactly(v), None) => {
            return Err(ContextraError::Conflict(
                format!("Version-Konflikt: erwartet {v}, Dokument existiert nicht").into(),
            ));
        }
        (ExpectedVersion::Exactly(v), Some(_)) => Some(v),
        (ExpectedVersion::Any, Some(m)) => Some(m.version),
        (ExpectedVersion::Any, None) => None,
    };

    let encoded_chunks = encode_chunks(&write.doc_key, &write.chunks)?;
    let content_hash = compute_content_hash(&encoded_chunks);

    let plan = match existing {
        None => UpsertPlan::ReplaceChunks,
        Some(m) => m.classify_upsert(
            content_hash,
            &write.embedding_fingerprint,
            &write.source,
            &acl_set,
        ),
    };

    match plan {
        UpsertPlan::NoOp { .. } => Ok(None),
        UpsertPlan::PutManifestOnly => {
            let prev = existing.ok_or_else(|| {
                ContextraError::Internal("PutManifestOnly ohne bestehendes Manifest".into())
            })?;
            let next_version = prev.version.saturating_add(1);
            let staged = StagedDocumentManifest {
                content_hash,
                chunk_slots: prev
                    .chunk_slots
                    .iter()
                    .copied()
                    .map(ChunkSlotRef::Existing)
                    .collect(),
                source: write.source.clone(),
                acl_labels: acl_set,
                embedding_fingerprint: write.embedding_fingerprint.clone(),
                ingested_at_ms: write.ingested_at_ms,
                version: next_version,
            };
            let ops = vec![StagedOp::PutManifest {
                tenant,
                col,
                expected_version: fcw_expected,
                doc_key: write.doc_key.clone(),
                manifest_bytes: Bytes::from(staged.encode()?),
            }];
            Ok(Some(PreparedCommit {
                request: CommitRequest::SubmitBatch { ops },
                plan,
                next_version,
            }))
        }
        UpsertPlan::ReplaceChunks => {
            let next_version = existing.map_or(1, |m| m.version.saturating_add(1));
            let mut ops = Vec::with_capacity(
                write.chunks.len() + existing.map_or(0, |m| m.chunk_slots.len()) + 1,
            );

            // Neue Chunks anlegen
            let mut slot_refs = Vec::with_capacity(write.chunks.len());
            for (idx, (chunk, rec_bytes)) in write
                .chunks
                .iter()
                .zip(encoded_chunks.into_iter())
                .enumerate()
            {
                let idx_u32 = u32::try_from(idx).map_err(|_| {
                    ContextraError::InvalidInput("Chunk-Anzahl überschreitet u32".into())
                })?;
                let vector = chunk.vector.as_ref().map(|v| (expected_dim, v.clone()));
                ops.push(StagedOp::PutChunk {
                    tenant,
                    col,
                    record_bytes: Bytes::from(rec_bytes),
                    vector,
                });
                slot_refs.push(ChunkSlotRef::New(idx_u32));
            }

            let staged = StagedDocumentManifest {
                content_hash,
                chunk_slots: slot_refs,
                source: write.source.clone(),
                acl_labels: acl_set,
                embedding_fingerprint: write.embedding_fingerprint.clone(),
                ingested_at_ms: write.ingested_at_ms,
                version: next_version,
            };
            ops.push(StagedOp::PutManifest {
                tenant,
                col,
                expected_version: fcw_expected,
                doc_key: write.doc_key.clone(),
                manifest_bytes: Bytes::from(staged.encode()?),
            });
            // Alte Slots erst nach dem Manifest retiren: Der Store prüft die Ops der Reihe
            // nach, so entscheidet die FCW-Bedingung zuerst und ein verlorenes Rennen endet
            // als `Conflict` statt als `InvalidInput` für einen schon retirten Slot (ST-36).
            if let Some(prev) = existing {
                for &old_slot in &prev.chunk_slots {
                    ops.push(StagedOp::Retire {
                        tenant,
                        col,
                        slot: old_slot,
                    });
                }
            }

            Ok(Some(PreparedCommit {
                request: CommitRequest::SubmitBatch { ops },
                plan,
                next_version,
            }))
        }
    }
}

/// Bereitet ein atomares `delete` eines Dokuments vor: `DeleteManifest` + `Retire` für alle Chunks (`SPEC §5.2`).
pub(crate) fn prepare_delete(
    tenant: TenantId,
    col: CatalogColId,
    doc_key: DocKey,
    existing: &DocumentManifest,
) -> CommitRequest {
    // Manifest zuerst, damit die FCW-Bedingung vor den Retires entscheidet (ST-36).
    let mut ops = Vec::with_capacity(existing.chunk_slots.len() + 1);
    ops.push(StagedOp::DeleteManifest {
        tenant,
        col,
        expected_version: existing.version,
        doc_key,
    });
    for &slot in &existing.chunk_slots {
        ops.push(StagedOp::Retire { tenant, col, slot });
    }
    CommitRequest::SubmitBatch { ops }
}

/// Inhalts-Hash eines teilgelöschten Manifests: Kein `upsert` trifft ihn, damit ist der
/// nächste Schreibzugriff immer `ReplaceChunks` und nie ein `NoOp` über gelöschte Chunks.
pub(crate) const PARTIALLY_ERASED: [u8; 32] = [0; 32];

/// Manifest-Op zu `erase(Slots)` (`EX-01`): Die gelöschten Slots verlassen das Manifest im
/// selben Commit wie ihr `Retire`. Bleibt kein Slot, wird das Manifest entfernt.
/// `None`, wenn keiner der Slots zum Dokument gehört.
pub(crate) fn prepare_manifest_without(
    tenant: TenantId,
    col: CatalogColId,
    doc_key: DocKey,
    existing: &DocumentManifest,
    erased: &BTreeSet<ChunkSlot>,
) -> Result<Option<StagedOp>> {
    let remaining: Vec<ChunkSlotRef> = existing
        .chunk_slots
        .iter()
        .filter(|s| !erased.contains(s))
        .copied()
        .map(ChunkSlotRef::Existing)
        .collect();
    if remaining.len() == existing.chunk_slots.len() {
        return Ok(None);
    }
    if remaining.is_empty() {
        return Ok(Some(StagedOp::DeleteManifest {
            tenant,
            col,
            expected_version: existing.version,
            doc_key,
        }));
    }
    let staged = StagedDocumentManifest {
        content_hash: PARTIALLY_ERASED,
        chunk_slots: remaining,
        source: existing.source.clone(),
        acl_labels: existing.acl_labels.clone(),
        embedding_fingerprint: existing.embedding_fingerprint.clone(),
        ingested_at_ms: existing.ingested_at_ms,
        version: existing.version.saturating_add(1),
    };
    Ok(Some(StagedOp::PutManifest {
        tenant,
        col,
        expected_version: Some(existing.version),
        doc_key,
        manifest_bytes: Bytes::from(staged.encode()?),
    }))
}
