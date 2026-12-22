//! MCP-Handler für das Löschen über die Engine-Löschkette (`CollectionHandle::erase`, `AP-13`).
//!
//! `contextra_erase` entfernt Dokumente: `await = accepted|gated` blendet sie aus,
//! `await = purged` entfernt sie physisch. Das logische Löschen ohne Bestätigung ist
//! `contextra_delete`. Collection-Scope, `erase_status` und `erase_dry_run` haben kein
//! Engine-Gegenstück und werden mit `CapabilityUnsupported` abgewiesen (`FA-01`).

use crate::store_access::{doc_key, unsupported};
use crate::{protocol::McpError, server::McpServer, validation::validate_collection_name};
use contextra::{CollectionHandle, DerivedPolicy, EraseOptions, EraseStage, ErasureReason};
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

/// Fortschritt einer Stufe; `Restricted` ist keine Löschung.
fn stage_rank(stage: EraseStage) -> u8 {
    match stage {
        EraseStage::Restricted => 0,
        EraseStage::Retired => 1,
        EraseStage::Gated => 2,
        EraseStage::Purging => 3,
        EraseStage::Purged => 4,
    }
}

fn reason(args: &Value) -> Result<ErasureReason, McpError> {
    match args.get("reason").and_then(Value::as_str) {
        Some("user_request") => Ok(ErasureReason::UserRequest),
        Some("legal_request") => Ok(ErasureReason::LegalRequest),
        Some("retention_expiry") => Ok(ErasureReason::RetentionExpiry),
        Some("operator_action") => Ok(ErasureReason::OperatorAction),
        Some("tenant_offboarding") => Ok(ErasureReason::TenantOffboarding),
        _ => Err(McpError::invalid_params("invalid or missing reason")),
    }
}

/// `derived`: Umgang mit Dokumenten, die aus dem gelöschten abgeleitet sind.
fn derived_policy(args: &Value) -> Result<DerivedPolicy, McpError> {
    match args.get("derived").map(Value::as_str) {
        None | Some(Some("reject")) => Ok(DerivedPolicy::Reject),
        Some(Some("cascade")) => Ok(DerivedPolicy::Cascade),
        Some(Some("keep")) => Ok(DerivedPolicy::Keep),
        Some(_) => Err(McpError::invalid_params(
            "derived must be reject, cascade, or keep",
        )),
    }
}

/// Führt den Auftrag aus. Die gemeldete Stufe ist die niedrigste aller Dokumente und `null`,
/// sobald eines gescheitert ist: Teilerfolg heißt nie `purged`.
async fn erase_documents(
    col: &CollectionHandle,
    target: &DocumentErase<'_>,
    level: AwaitLevel,
    options: &EraseOptions,
) -> Result<Value, McpError> {
    let keys = target
        .ids
        .iter()
        .map(|id| doc_key(id))
        .collect::<Result<Vec<_>, _>>()?;
    let items = col
        .erase_batch_with_options(keys.clone(), level, options)
        .await
        .map_err(McpError::from)?;
    let mut stage: Option<EraseStage> = None;
    let mut all_ok = true;
    let (mut affected, mut derived_erased, mut derived_kept) = (0usize, 0usize, 0usize);
    let mut exceptions: Vec<String> = Vec::new();
    let mut results = Vec::with_capacity(items.len());
    for item in items {
        let id = String::from_utf8_lossy(item.doc_key.as_bytes()).into_owned();
        let is_derived = !keys.contains(&item.doc_key);
        let outcome = match item.outcome {
            Ok(outcome) => outcome,
            // Ein einzelnes `id` meldet seinen Fehler direkt.
            Err(e) if !target.batch => return Err(McpError::from(e)),
            Err(e) => {
                all_ok = false;
                results
                    .push(json!({ "id": id, "ok": false, "error": McpError::from(e).to_string() }));
                continue;
            }
        };
        stage = Some(match stage {
            Some(s) if stage_rank(s) <= stage_rank(outcome.stage) => s,
            _ => outcome.stage,
        });
        affected = affected.saturating_add(outcome.affected_slots);
        derived_erased = derived_erased.saturating_add(usize::from(is_derived));
        derived_kept = derived_kept.saturating_add(outcome.derived_kept);
        for exception in &outcome.exceptions {
            let label = format!("{exception:?}");
            if !exceptions.contains(&label) {
                exceptions.push(label);
            }
        }
        results.push(json!({
            "id": id,
            "ok": true,
            "state": stage_label(outcome.stage),
            "affected_slots": outcome.affected_slots,
            "derived": is_derived
        }));
    }
    let stage = stage.filter(|_| all_ok);
    let label = stage.map(stage_label);
    let mut response = json!({
        "ok": all_ok,
        "state": label,
        "guarantee": label,
        "gated": stage.is_some_and(|s| stage_rank(s) >= stage_rank(EraseStage::Gated)),
        "purged": stage == Some(EraseStage::Purged),
        "crypto_erased": false,
        "affected_slots": affected,
        "derived_erased": derived_erased,
        "derived_kept": derived_kept,
        "exceptions": exceptions
    });
    if let (true, Some(map)) = (target.batch, response.as_object_mut()) {
        map.insert("results".to_string(), Value::Array(results));
    }
    Ok(response)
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
        let options = EraseOptions {
            reason: reason(args)?,
            derived: derived_policy(args)?,
            ..EraseOptions::default()
        };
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
        erase_documents(&col, &target, level, &options).await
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
