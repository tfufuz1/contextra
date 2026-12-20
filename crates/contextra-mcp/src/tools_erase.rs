//! MCP-Handler für das Löschen über die Engine-Löschkette (`CollectionHandle::erase`, `AP-13`).
//!
//! Die V3E-Engine bietet heute nur `EraseTarget::Document` bis zur Stufe `Retired`.
//! Collection-Scope, `await: purged`, `erase_status` und `erase_dry_run` haben kein
//! Engine-Gegenstück und werden mit `CapabilityUnsupported` abgewiesen (`FA-01`).

use crate::store_access::{doc_key, unsupported};
use crate::{protocol::McpError, server::McpServer, validation::validate_collection_name};
use contextra::{EraseStage, EraseTarget};
use contextra_types::AwaitLevel;
use serde_json::{json, Value};

/// Validierter Löschauftrag (nur Dokument-Scope ist ausführbar).
struct DocumentErase<'a> {
    collection: &'a str,
    id: &'a str,
}

fn target(args: &Value) -> Result<DocumentErase<'_>, McpError> {
    let scope = args
        .get("scope")
        .and_then(Value::as_str)
        .ok_or_else(|| McpError::invalid_params("missing or invalid scope"))?;
    let collection = args
        .get("collection")
        .and_then(Value::as_str)
        .unwrap_or("default");
    match scope {
        "document" => {
            validate_collection_name(collection)?;
            let id = args
                .get("id")
                .and_then(Value::as_str)
                .ok_or_else(|| McpError::invalid_params("document scope requires id"))?;
            if id.is_empty() || id.len() > 4096 || id.as_bytes().contains(&0) {
                return Err(McpError::invalid_params(
                    "id must be 1..4096 bytes without NUL",
                ));
            }
            Ok(DocumentErase { collection, id })
        }
        "collection" => {
            validate_collection_name(collection)?;
            if collection == "default" {
                return Err(McpError::invalid_params(
                    "default collection cannot be erased as collection",
                ));
            }
            Err(McpError::from(unsupported(
                "mcp.erase.collection",
                "die Engine kann Collections noch nicht löschen (FA-01)",
            )))
        }
        "tenant" => Err(McpError::invalid_params(
            "tenant erase requires a configured confirmation token",
        )),
        _ => Err(McpError::invalid_params(
            "scope must be document or collection",
        )),
    }
}

fn stage_label(stage: EraseStage) -> &'static str {
    match stage {
        EraseStage::Retired => "retired",
        EraseStage::Gated => "gated",
        EraseStage::Purging => "purging",
        EraseStage::Purged => "purged",
        EraseStage::Restricted => "restricted",
    }
}

impl McpServer {
    pub(crate) async fn handle_erase(&self, args: &Value) -> Result<Value, McpError> {
        if !self.allow_erase {
            return Err(McpError::invalid_params("erase disabled"));
        }
        if args.get("confirm").and_then(Value::as_bool) != Some(true) {
            return Err(McpError::invalid_params("confirm must be explicitly true"));
        }
        let target = target(args)?;
        match args.get("reason").and_then(Value::as_str) {
            Some(
                "user_request" | "legal_request" | "retention_expiry" | "operator_action"
                | "tenant_offboarding",
            ) => {}
            _ => return Err(McpError::invalid_params("invalid or missing reason")),
        }
        let level = match args.get("await").and_then(Value::as_str).unwrap_or("gated") {
            "accepted" => AwaitLevel::Accepted,
            "gated" => AwaitLevel::Gated,
            "purged" => AwaitLevel::Purged,
            _ => {
                return Err(McpError::invalid_params(
                    "await must be accepted, gated, or purged",
                ))
            }
        };
        let col = self
            .find_collection(target.collection)
            .await?
            .ok_or_else(|| {
                McpError::invalid_params(format!("collection not found: {}", target.collection))
            })?;
        let outcome = col
            .erase(
                EraseTarget::Document {
                    doc_key: doc_key(target.id)?,
                },
                level,
            )
            .await
            .map_err(McpError::from)?;
        Ok(json!({
            "ok": true,
            "state": stage_label(outcome.stage),
            "guarantee": stage_label(outcome.stage),
            "gated": outcome.stage != EraseStage::Retired,
            "purged": outcome.stage == EraseStage::Purged,
            "crypto_erased": false,
            "affected_slots": outcome.affected_slots,
            "exceptions": []
        }))
    }

    pub(crate) async fn handle_erase_status(&self, _args: &Value) -> Result<Value, McpError> {
        Err(McpError::from(unsupported(
            "mcp.erase_status",
            "die Engine führt keine abfragbaren Löschaufträge (FA-01)",
        )))
    }

    pub(crate) async fn handle_erase_dry_run(&self, args: &Value) -> Result<Value, McpError> {
        target(args)?;
        Err(McpError::from(unsupported(
            "mcp.erase_dry_run",
            "die Engine bietet keine Löschvorschau (FA-01)",
        )))
    }
}
