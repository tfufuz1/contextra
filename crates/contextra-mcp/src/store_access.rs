//! Zugriff der MCP-Tools auf die V3E-Engine über die Fassade (`D-141`, Befund `FA-01`).
//!
//! Bündelt die Übersetzung MCP-Argumente → Engine-Typen: Collection öffnen bzw. anlegen,
//! `DocKey`, Principal, Metadaten und die JSON-Darstellung von Treffern und Dokumenten.
//! Fähigkeiten ohne Engine-Gegenstück werden mit `CapabilityUnsupported` abgewiesen,
//! nie mit vorgetäuschtem Erfolg.

use std::collections::{BTreeMap, BTreeSet};

use contextra::{
    CollectionHandle, CollectionName, ContextraError, DocKey, DocumentWrite, ExpectedVersion,
    HydratedHit, IngestChunk, LoadedDocument, ManifestSource, MetadataScalar, Principal,
    RecordFlags,
};
use contextra_types::metadata::RESERVED_METADATA_PREFIX;
use contextra_types::CapabilityUnsupportedDetail;
use serde_json::{json, Map, Value};

use crate::protocol::McpError;
use crate::server::McpServer;

/// Fehler für eine MCP-Fähigkeit, die die V3E-Engine (noch) nicht anbietet.
pub(crate) fn unsupported(capability: &str, reason: &str) -> ContextraError {
    ContextraError::CapabilityUnsupported(Box::new(CapabilityUnsupportedDetail {
        capability: capability.to_string(),
        reason: reason.to_string(),
    }))
}

pub(crate) fn collection_name(name: &str) -> Result<CollectionName, McpError> {
    CollectionName::try_new(name.to_string()).map_err(McpError::from)
}

pub(crate) fn doc_key(id: &str) -> Result<DocKey, McpError> {
    DocKey::try_new(id.as_bytes().to_vec()).map_err(McpError::from)
}

/// Lesbare Form eines `DocKey` (MCP-Ids sind UTF-8).
pub(crate) fn key_to_string(key: &DocKey) -> String {
    String::from_utf8_lossy(key.as_bytes()).into_owned()
}

/// JSON-Metadaten → skalare Chunk-Metadaten; Arrays und Objekte werden als JSON-Text abgelegt.
pub(crate) fn metadata_from_json(obj: &Map<String, Value>) -> BTreeMap<String, MetadataScalar> {
    obj.iter()
        .map(|(k, v)| {
            let scalar = match v {
                Value::Null => MetadataScalar::Null,
                Value::Bool(b) => MetadataScalar::Bool(*b),
                Value::Number(n) => match (n.as_i64(), n.as_f64()) {
                    (Some(i), _) => MetadataScalar::Int(i),
                    // Jenseits von `i64` würde `f64` Stellen verlieren (etwa Kennnummern).
                    (None, Some(f)) if !n.is_u64() => MetadataScalar::FloatBits(f.to_bits()),
                    (None, _) => MetadataScalar::Str(n.to_string()),
                },
                Value::String(s) => MetadataScalar::Str(s.clone()),
                other => MetadataScalar::Str(other.to_string()),
            };
            (k.clone(), scalar)
        })
        .collect()
}

/// Metadaten für die Ausgabe an den Client. Interne `_ctx.`-Schlüssel (Herkunft, Vertrauen,
/// Satzart) bleiben intern; diese Funktion ist der einzige Weg nach außen.
pub(crate) fn metadata_to_json(meta: &BTreeMap<String, MetadataScalar>) -> Map<String, Value> {
    meta.iter()
        .filter(|(k, _)| !k.starts_with(RESERVED_METADATA_PREFIX))
        .map(|(k, v)| {
            let value = match v {
                MetadataScalar::Null => Value::Null,
                MetadataScalar::Bool(b) => json!(b),
                MetadataScalar::Int(i) => json!(i),
                MetadataScalar::FloatBits(bits) => json!(f64::from_bits(*bits)),
                MetadataScalar::Str(s) => json!(s),
            };
            (k.clone(), value)
        })
        .collect()
}

pub(crate) fn hit_to_json(hit: &HydratedHit) -> Map<String, Value> {
    let mut obj = Map::new();
    obj.insert("id".into(), json!(key_to_string(&hit.doc_key)));
    obj.insert("score".into(), json!(hit.score));
    // Text unter `metadata.text`, wo der Prompt-Injection-Guard prüft und redigiert.
    obj.insert("metadata".into(), json!({ "text": hit.text }));
    obj.insert("chunk_index".into(), json!(hit.chunk_index));
    obj.insert("section_id".into(), json!(hit.section_id));
    obj.insert("taint".into(), json!(hit.taint));
    obj
}

/// Flache Dokumentdarstellung: `metadata` des ersten Chunks plus `metadata.text` (alle
/// Chunks in Reihenfolge), damit der Prompt-Injection-Guard den gesamten Text
/// prüft und redigiert. Keine zweite, ungeprüfte Textkopie je Chunk.
pub(crate) fn document_to_json(doc: &LoadedDocument) -> Map<String, Value> {
    let text = doc
        .chunks
        .iter()
        .map(|c| c.text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let mut metadata = doc
        .chunks
        .first()
        .map(|c| metadata_to_json(&c.metadata))
        .unwrap_or_default();
    metadata.insert("text".into(), json!(text));
    let mut obj = Map::new();
    obj.insert("id".into(), json!(key_to_string(&doc.doc_key)));
    obj.insert("version".into(), json!(doc.version));
    obj.insert("metadata".into(), Value::Object(metadata));
    obj.insert("chunk_count".into(), json!(doc.chunks.len()));
    obj
}

/// Baut ein [`DocumentWrite`] aus vorab zerlegten Abschnitten (`contextra::chunk_text`)
/// oder einem expliziten Einzelvektor.
#[allow(clippy::too_many_arguments)]
pub(crate) fn chunked_write(
    collection: CollectionName,
    key: DocKey,
    id: &str,
    text: String,
    sections: Vec<contextra::Section>,
    explicit_vector: Option<Vec<f32>>,
    chunk_vectors: Option<Vec<Vec<f32>>>,
    metadata: BTreeMap<String, MetadataScalar>,
    fingerprint: Vec<u8>,
) -> DocumentWrite {
    let mut pages = 1u32;
    let chunks = if let Some(vector) = explicit_vector {
        vec![IngestChunk {
            chunk_index: 0,
            section_id: "s0".to_string(),
            text,
            vector: Some(vector),
            metadata,
            flags: RecordFlags::new(false, 0),
        }]
    } else if sections.is_empty() {
        vec![IngestChunk {
            chunk_index: 0,
            section_id: "s0".to_string(),
            text,
            vector: None,
            metadata,
            flags: RecordFlags::new(false, 0),
        }]
    } else {
        let mut vectors = chunk_vectors.unwrap_or_default().into_iter();
        let mut out = Vec::with_capacity(sections.len());
        for (index, section) in (0u32..).zip(sections) {
            let mut chunk_meta = metadata.clone();
            if let Some(page) = section.page {
                chunk_meta.insert("page".to_string(), MetadataScalar::Int(i64::from(page)));
                pages = pages.max(page);
            }
            let section_id = if section.heading_path.is_empty() {
                format!("s{index}")
            } else {
                section.heading_path.join(" > ")
            };
            out.push(IngestChunk {
                chunk_index: index,
                section_id,
                text: section.text,
                vector: vectors.next(),
                metadata: chunk_meta,
                flags: RecordFlags::new(false, 0),
            });
        }
        out
    };

    DocumentWrite {
        collection,
        doc_key: key,
        chunks,
        source: ManifestSource {
            uri: format!("mcp://{id}"),
            mime: "text/plain".to_string(),
            pages,
        },
        acl_labels: BTreeSet::new(),
        expected_version: ExpectedVersion::Any,
        embedding_fingerprint: fingerprint,
        ingested_at_ms: 0,
    }
}

impl McpServer {
    pub(crate) fn principal(&self) -> Principal {
        Principal::for_tenant(self.db.tenant())
    }

    /// Fingerprint der Collection-Bindung: konfiguriert oder aus Provider und Dimension.
    pub(crate) fn fingerprint_bytes(&self) -> Vec<u8> {
        match &self.fingerprint {
            Some(fp) => fp.clone(),
            None => format!(
                "{}:{}",
                self.embedder.provider_name(),
                self.embedder.embedding_dim()
            )
            .into_bytes(),
        }
    }

    /// Öffnet eine Collection; `Ok(None)`, wenn sie nicht existiert.
    pub(crate) async fn find_collection(
        &self,
        name: &str,
    ) -> Result<Option<CollectionHandle>, McpError> {
        match self.db.collection(&collection_name(name)?).await {
            Ok(col) => Ok(Some(col)),
            Err(ContextraError::NotFound(_)) => Ok(None),
            Err(e) => Err(McpError::from(e)),
        }
    }

    /// Öffnet eine Collection oder legt sie mit der Dimension des Embedders an.
    pub(crate) async fn open_or_create_collection(
        &self,
        name: &str,
    ) -> Result<CollectionHandle, McpError> {
        if let Some(col) = self.find_collection(name).await? {
            return self.bind_if_unbound(col).await.map_err(McpError::from);
        }
        let dim = u32::try_from(self.embedder.embedding_dim())
            .map_err(|_| McpError::internal_error("embedding dimension exceeds u32"))?;
        self.db
            .create_collection(collection_name(name)?, dim, &self.fingerprint_bytes())
            .await
            .map_err(McpError::from)
    }
}
