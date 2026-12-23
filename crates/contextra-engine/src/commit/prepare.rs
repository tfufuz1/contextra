//! Schritt 1 der Commit-Pipeline: Validierung, Inhalts-Hash, kanonische Kodierung und `UpsertPlan`.
//!
//! Läuft vollständig lock-frei außerhalb des Store-Aktors und vergibt keine Slots (`SPEC §6.9`).

use super::{DocumentWrite, ExpectedVersion, IngestChunk, PreparedCommit, MAX_ACL_LABELS};
use bytes::Bytes;
use contextra_ports::{CommitRequest, StagedOp};
use contextra_store::record::{
    ChunkRecord, ChunkSlotRef, DocumentManifest, StagedDocumentManifest, UpsertPlan,
};
use contextra_types::{
    CatalogColId, ChunkSlot, CollectionName, ContextraError, DocKey, Result, TenantId,
};
use std::collections::BTreeSet;

/// Validiert ein [`DocumentWrite`] gegen Collection-Name, eindeutige `chunk_index`,
/// Dimension, NaN/Inf, ACL-Grenze und nicht-leere Chunks (`SPEC-HO A3/1`).
pub(crate) fn validate_write(
    write: &DocumentWrite,
    expected_collection: &CollectionName,
    expected_dim: u32,
) -> Result<()> {
    if &write.collection != expected_collection {
        return Err(ContextraError::InvalidInput(
            format!(
                "DocumentWrite.collection '{}' passt nicht zum Handle '{}'",
                write.collection.as_str(),
                expected_collection.as_str()
            )
            .into(),
        ));
    }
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
    let mut seen_indices = BTreeSet::new();
    for (idx, chunk) in write.chunks.iter().enumerate() {
        if !seen_indices.insert(chunk.chunk_index) {
            return Err(ContextraError::InvalidInput(
                format!("Chunk {idx}: doppelter chunk_index {}", chunk.chunk_index).into(),
            ));
        }
        if chunk.text.contains('\0') || chunk.section_id.contains('\0') {
            return Err(ContextraError::InvalidInput(
                format!("Chunk {idx}: Text oder section_id enthält ein NUL-Byte").into(),
            ));
        }
        for (key, value) in &chunk.metadata {
            if key == crate::relations::RELATIONS_KEY {
                // Einziger zulässiger reservierter Schlüssel; der Inhalt wird vor dem Commit geprüft.
                crate::relations::ChunkRelations::decode(value).map_err(|e| {
                    ContextraError::InvalidInput(format!("Chunk {idx}: {e}").into())
                })?;
            } else if contextra_types::metadata::is_reserved_metadata_key(key) {
                return Err(ContextraError::InvalidInput(
                    format!(
                        "Chunk {idx}: Metadaten-Schlüssel '{key}' nutzt das reservierte Präfix '{}'",
                        contextra_types::metadata::RESERVED_METADATA_PREFIX
                    )
                    .into(),
                ));
            }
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
            // Die Collection nutzt Cosine: der Nullvektor hat keine Richtung (V2).
            if vec.iter().all(|v| *v == 0.0) {
                return Err(ContextraError::InvalidInput(
                    format!("Chunk {idx}: Nullvektor ist unter Cosine ungültig").into(),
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

/// Zielcollection eines Schreibvorgangs: Katalogkoordinaten und Eingabevertrag.
#[derive(Clone, Copy)]
pub(crate) struct WriteTarget<'a> {
    pub tenant: TenantId,
    pub col: CatalogColId,
    pub gen: contextra_types::GenerationId,
    pub name: &'a CollectionName,
    pub dim: u32,
}

/// Bereitet ein `insert` oder `upsert` als einzelnen [`PreparedCommit`] vor (`D-88`).
///
/// `existing` ist das unter Pin gelesene aktuelle Manifest (falls vorhanden).
pub(crate) fn prepare_write(
    target: WriteTarget<'_>,
    write: &DocumentWrite,
    existing: Option<&DocumentManifest>,
    vectors_changed: bool,
) -> Result<Option<PreparedCommit>> {
    prepare_write_with_chunk_offset(target, write, existing, vectors_changed, 0)
}

/// Wie [`prepare_write`], verschiebt aber neue `ChunkSlotRef::New`-Indizes um `chunk_offset`,
/// damit mehrere Dokumente in einem gemeinsamen `CommitRequest::SubmitBatch` liegen können (`B-751`).
pub(crate) fn prepare_write_with_chunk_offset(
    target: WriteTarget<'_>,
    write: &DocumentWrite,
    existing: Option<&DocumentManifest>,
    vectors_changed: bool,
    chunk_offset: u32,
) -> Result<Option<PreparedCommit>> {
    let WriteTarget {
        tenant,
        col,
        gen,
        name,
        dim,
    } = target;
    validate_write(write, name, dim)?;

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
        (ExpectedVersion::Exactly(v), Some(m)) if m.version != v.get() => {
            return Err(ContextraError::Conflict(
                format!(
                    "Version-Konflikt: erwartet {}, aktuell {}",
                    v.get(),
                    m.version
                )
                .into(),
            ));
        }
        (ExpectedVersion::Exactly(v), None) => {
            return Err(ContextraError::Conflict(
                format!(
                    "Version-Konflikt: erwartet {}, Dokument existiert nicht",
                    v.get()
                )
                .into(),
            ));
        }
        (ExpectedVersion::Exactly(v), Some(_)) => Some(v.get()),
        (ExpectedVersion::Any, Some(m)) => Some(m.version),
        (ExpectedVersion::Any, None) => None,
    };

    let encoded_chunks = encode_chunks(&write.doc_key, &write.chunks)?;
    let content_hash = compute_content_hash(&encoded_chunks);

    let plan = match existing {
        None => UpsertPlan::ReplaceChunks,
        Some(_) if vectors_changed => UpsertPlan::ReplaceChunks,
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
                let batch_slot_idx = chunk_offset.checked_add(idx_u32).ok_or_else(|| {
                    ContextraError::InvalidInput("Batch-Chunk-Anzahl überschreitet u32".into())
                })?;
                let vector = chunk.vector.as_ref().map(|v| (dim, v.clone()));
                ops.push(StagedOp::PutChunk {
                    tenant,
                    col,
                    record_bytes: Bytes::from(rec_bytes),
                    vector,
                });
                slot_refs.push(ChunkSlotRef::New(batch_slot_idx));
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
                        gen,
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
    gen: contextra_types::GenerationId,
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
        ops.push(StagedOp::Retire {
            tenant,
            col,
            gen,
            slot,
        });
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

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use contextra_store::record::{ManifestSource, RecordFlags};
    use contextra_types::{GenerationId, KeyVersion};
    use std::collections::BTreeMap;

    fn sample_write() -> DocumentWrite {
        DocumentWrite {
            collection: CollectionName::try_new("default").unwrap(),
            doc_key: DocKey::try_new(b"doc".to_vec()).unwrap(),
            chunks: vec![IngestChunk {
                chunk_index: 0,
                section_id: "s0".into(),
                text: "hallo".into(),
                vector: Some(vec![1.0, 0.0]),
                metadata: BTreeMap::new(),
                flags: RecordFlags::new(false, 0),
            }],
            source: ManifestSource {
                uri: "mem://doc".into(),
                mime: "text/plain".into(),
                pages: 1,
            },
            acl_labels: BTreeSet::new(),
            expected_version: ExpectedVersion::Any,
            embedding_fingerprint: b"fp".to_vec(),
            ingested_at_ms: 100,
        }
    }

    fn target(name: &CollectionName) -> WriteTarget<'_> {
        WriteTarget {
            tenant: TenantId::SYSTEM,
            col: CatalogColId(1),
            gen: GenerationId(0),
            name,
            dim: 2,
        }
    }

    #[test]
    fn validate_write_rejects_invalid_inputs() {
        let col = CollectionName::try_new("default").unwrap();
        let mut w = sample_write();
        w.chunks.clear();
        assert!(matches!(
            validate_write(&w, &col, 2),
            Err(ContextraError::InvalidInput(_))
        ));

        let mut w = sample_write();
        w.acl_labels = (0..=MAX_ACL_LABELS)
            .map(|i| Box::<str>::from(format!("l{i}")))
            .collect();
        assert!(matches!(
            validate_write(&w, &col, 2),
            Err(ContextraError::InvalidInput(_))
        ));

        let mut w = sample_write();
        w.source.uri = "bad\0uri".into();
        assert!(matches!(
            validate_write(&w, &col, 2),
            Err(ContextraError::InvalidInput(_))
        ));

        let mut w = sample_write();
        w.chunks[0].text = "bad\0text".into();
        assert!(matches!(
            validate_write(&w, &col, 2),
            Err(ContextraError::InvalidInput(_))
        ));

        let mut w = sample_write();
        w.chunks[0].vector = Some(vec![1.0]);
        assert!(matches!(
            validate_write(&w, &col, 2),
            Err(ContextraError::InvalidInput(_))
        ));

        let mut w = sample_write();
        w.chunks[0].vector = Some(vec![f32::NAN, 0.0]);
        assert!(matches!(
            validate_write(&w, &col, 2),
            Err(ContextraError::InvalidInput(_))
        ));
    }

    #[test]
    fn write_with_foreign_collection_is_invalid_input() {
        let col = CollectionName::try_new("default").unwrap();
        let mut w = sample_write();
        w.collection = CollectionName::try_new("foreign").unwrap();
        assert!(matches!(
            validate_write(&w, &col, 2),
            Err(ContextraError::InvalidInput(_))
        ));
    }

    #[test]
    fn write_with_reserved_ctx_metadata_prefix_is_invalid_input() {
        let col = CollectionName::try_new("default").unwrap();
        let mut w = sample_write();
        w.chunks[0].metadata.insert(
            contextra_types::metadata::CTX_RECORD_KIND.to_string(),
            contextra_store::record::MetadataScalar::Int(1),
        );
        assert!(matches!(
            validate_write(&w, &col, 2),
            Err(ContextraError::InvalidInput(_))
        ));

        // Nicht reservierte Schlüssel (ohne Präfix `_ctx.`) bleiben erlaubt.
        let mut ok_write = sample_write();
        ok_write.chunks[0].metadata.insert(
            "x_ctx.tag".to_string(),
            contextra_store::record::MetadataScalar::Int(1),
        );
        assert!(validate_write(&ok_write, &col, 2).is_ok());
    }

    #[test]
    fn duplicate_chunk_index_is_invalid_input() {
        let col = CollectionName::try_new("default").unwrap();
        let mut w = sample_write();
        let dup = w.chunks[0].clone();
        w.chunks.push(dup);
        assert!(matches!(
            validate_write(&w, &col, 2),
            Err(ContextraError::InvalidInput(_))
        ));
    }

    #[test]
    fn prepare_write_handles_fcw_noop_and_manifest_only() {
        let col = CollectionName::try_new("default").unwrap();
        let mut w = sample_write();
        let encoded = encode_chunks(&w.doc_key, &w.chunks).unwrap();
        let hash = compute_content_hash(&encoded);
        let existing = DocumentManifest {
            content_hash: hash,
            chunk_count: 1,
            chunk_slots: vec![ChunkSlot(1)],
            source: w.source.clone(),
            acl_labels: BTreeSet::new(),
            embedding_fingerprint: w.embedding_fingerprint.clone(),
            ingested_at_ms: 100,
            version: 3,
            gen: GenerationId(0),
        };

        // Absent bei vorhandenem Manifest -> Conflict
        w.expected_version = ExpectedVersion::Absent;
        assert!(matches!(
            prepare_write(target(&col), &w, Some(&existing), false),
            Err(ContextraError::Conflict(_))
        ));

        // Exactly falsch -> Conflict; Exactly auf fehlendem Dokument -> Conflict
        w.expected_version = ExpectedVersion::Exactly(KeyVersion::try_new(2).unwrap());
        assert!(matches!(
            prepare_write(target(&col), &w, Some(&existing), false),
            Err(ContextraError::Conflict(_))
        ));
        assert!(matches!(
            prepare_write(target(&col), &w, None, false),
            Err(ContextraError::Conflict(_))
        ));

        // Unverändert -> NoOp (None)
        w.expected_version = ExpectedVersion::Exactly(KeyVersion::try_new(3).unwrap());
        assert!(prepare_write(target(&col), &w, Some(&existing), false)
            .unwrap()
            .is_none());

        // Nur Metadaten/ACL geändert -> PutManifestOnly
        w.acl_labels = BTreeSet::from([Box::from("team-a")]);
        let prep = prepare_write(target(&col), &w, Some(&existing), false)
            .unwrap()
            .unwrap();
        assert_eq!(prep.next_version, 4);

        // prepare_manifest_without: fremder Slot -> None
        let other = BTreeSet::from([ChunkSlot(99)]);
        assert!(prepare_manifest_without(
            TenantId::SYSTEM,
            CatalogColId(1),
            w.doc_key.clone(),
            &existing,
            &other
        )
        .unwrap()
        .is_none());
    }
}
