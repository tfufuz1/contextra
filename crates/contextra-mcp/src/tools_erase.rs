//! MCP-Handler für das Löschen über die Engine-Löschkette (`CollectionHandle::erase`, `AP-13`).
//!
//! `contextra_erase` entfernt Dokumente: `await = accepted|gated` blendet sie aus,
//! `await = purged` entfernt sie physisch. Das logische Löschen ohne Bestätigung ist
//! `contextra_delete`. Collection-Scope, `erase_status` und `erase_dry_run` haben kein
//! Engine-Gegenstück und werden mit `CapabilityUnsupported` abgewiesen (`FA-01`).

use crate::store_access::{doc_key, unsupported};
use crate::{protocol::McpError, server::McpServer, validation::validate_collection_name};
use contextra::{CollectionHandle, EraseStage, EraseTarget};
use contextra_types::AwaitLevel;
use serde_json::{json, Value};

/// Höchstzahl der `ids` je Aufruf.
const MAX_ERASE_IDS: usize = 256;

/// Validierter Löschauftrag (nur Dokument-Scope ist ausführbar).
struct DocumentErase<'a> {
    collection: &'a str,
    ids: Vec<&'a str>,
    /// `true`, wenn `ids` statt `id` angegeben war; die Antwort trägt dann `results`.
    batch: bool,
}

fn check_id(id: &str) -> Result<&str, McpError> {
    if id.is_empty() || id.len() > 4096 || id.as_bytes().contains(&0) {
        return Err(McpError::invalid_params(
            "id must be 1..4096 bytes without NUL",
        ));
    }
    Ok(id)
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
            let (ids, batch) = match (args.get("id"), args.get("ids")) {
                (Some(_), Some(_)) => {
                    return Err(McpError::invalid_params("use either id or ids, not both"))
                }
                (_, Some(list)) => {
                    let list = list
                        .as_array()
                        .filter(|l| !l.is_empty() && l.len() <= MAX_ERASE_IDS)
                        .ok_or_else(|| {
                            McpError::invalid_params("ids must be an array of 1..256 strings")
                        })?;
                    let ids = list
                        .iter()
                        .map(|v| {
                            v.as_str()
                                .ok_or_else(|| McpError::invalid_params("ids must be strings"))
                                .and_then(check_id)
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    (ids, true)
                }
                (id, None) => {
                    let id = id
                        .and_then(Value::as_str)
                        .ok_or_else(|| McpError::invalid_params("document scope requires id"))?;
                    (vec![check_id(id)?], false)
                }
            };
            Ok(DocumentErase {
                collection,
                ids,
                batch,
            })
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

/// `contextra_erase` mit `ids`: ein Stapelauftrag, je Dokument ein Eintrag in `results`.
async fn erase_many(
    col: &CollectionHandle,
    ids: &[&str],
    level: AwaitLevel,
) -> Result<Value, McpError> {
    let keys = ids
        .iter()
        .map(|id| doc_key(id))
        .collect::<Result<Vec<_>, _>>()?;
    let items = col.erase_batch(keys, level).await.map_err(McpError::from)?;
    let mut affected = 0usize;
    let mut results = Vec::with_capacity(items.len());
    let mut all_ok = true;
    for item in items {
        let id = String::from_utf8_lossy(item.doc_key.as_bytes()).into_owned();
        results.push(match item.outcome {
            Ok(outcome) => {
                affected = affected.saturating_add(outcome.affected_slots);
                json!({
                    "id": id,
                    "ok": true,
                    "state": stage_label(outcome.stage),
                    "affected_slots": outcome.affected_slots
                })
            }
            Err(e) => {
                all_ok = false;
                json!({ "id": id, "ok": false, "error": McpError::from(e).to_string() })
            }
        });
    }
    let state = match level {
        AwaitLevel::Accepted => EraseStage::Retired,
        AwaitLevel::Gated => EraseStage::Gated,
        AwaitLevel::Purged => EraseStage::Purged,
    };
    Ok(json!({
        "ok": all_ok,
        "state": stage_label(state),
        "guarantee": stage_label(state),
        "gated": state != EraseStage::Retired,
        "purged": state == EraseStage::Purged,
        "crypto_erased": false,
        "affected_slots": affected,
        "results": results,
        "exceptions": []
    }))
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
        if target.batch {
            return erase_many(&col, &target.ids, level).await;
        }
        let id = target
            .ids
            .first()
            .ok_or_else(|| McpError::invalid_params("document scope requires id"))?;
        let outcome = col
            .erase(
                EraseTarget::Document {
                    doc_key: doc_key(id)?,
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
