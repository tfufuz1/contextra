//! MCP-Handler für das Löschen über die Löschkette der Fassade (`Contextra::erase_batch`).
//!
//! `contextra_erase` entfernt Dokumente: `await = accepted|gated` blendet sie aus,
//! `await = purged` (Standard, Art. 25 Abs. 2 DSGVO) entfernt sie physisch. Das logische
//! Löschen ohne Bestätigung ist `contextra_delete`, der Zustand je Dokument
//! `contextra_erase_status`, die Vorschau `contextra_erase_dry_run`. Collection- und
//! Tenant-Scope haben noch kein Engine-Gegenstück und werden mit `CapabilityUnsupported`
//! abgewiesen (`FA-01`).

use crate::store_access::{collection_name, doc_key, unsupported};
use crate::{protocol::McpError, server::McpServer, validation::validate_collection_name};
use contextra::DocKey;
use contextra::{
    CollectionHandle, Contextra, DerivedPolicy, DiskCheck, EraseOptions, EraseReport, EraseStage,
    ErasureEvidence, ErasureReason, NotCheckable, PurgeBasis, SourceEraseOptions,
};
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
        "tenant" => Err(McpError::from(unsupported(
            "mcp.erase.tenant",
            "die Engine unterstützt mandantenweites Löschen noch nicht",
        ))),
        _ => Err(McpError::invalid_params(
            "scope must be document or collection",
        )),
    }
}

fn stage_label(stage: EraseStage) -> &'static str {
    match stage {
        EraseStage::Retired => "retired",
        EraseStage::Gated => "gated",
        EraseStage::CryptoErased => "crypto_erased",
        EraseStage::Purging => "purging",
        EraseStage::Purged => "purged",
        EraseStage::Restricted => "restricted",
    }
}

/// Ergebnis des Plattenscans. Er sucht nur Stichproben der gelöschten Texte, deshalb nie
/// ein bloßes `clean`.
fn disk_check_label(check: DiskCheck) -> &'static str {
    match check {
        DiskCheck::NotPossible(NotCheckable::Encrypted) => "not_possible:encrypted",
        DiskCheck::NotPossible(NotCheckable::TextTooShort) => "not_possible:text_too_short",
        DiskCheck::NotPossible(NotCheckable::NotConfirmed) => "not_possible:not_confirmed",
        DiskCheck::NotPossible(NotCheckable::SharedText) => "not_possible:shared_text",
        DiskCheck::Clean { .. } => "sample_clean",
        DiskCheck::Residue { .. } => "residue",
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

/// Ausnahmen eines Löschberichts (wie CLI `output.rs`): Ein Beleg ohne Liste macht die
/// Aufzählung unvollständig, sodass `"unknown"` enthalten ist statt einer leeren Liste (`B-742`,
/// `B-813`).
fn report_exceptions(report: &EraseReport) -> Vec<String> {
    let mut labels: Vec<String> = report.exceptions.iter().map(|e| format!("{e:?}")).collect();
    if report.exceptions_unknown {
        labels.push("unknown".to_string());
    }
    labels
}

/// Formatiert den [`EraseReport`] eines Löschauftrags als JSON-Antwort.
pub(crate) fn format_erase_response(
    report: &EraseReport,
    all_ok: bool,
    results: Option<Vec<Value>>,
) -> Value {
    let label = report.stage.map(stage_label);
    let mut response = json!({
        "ok": all_ok,
        "state": label,
        "guarantee": label,
        "gated": matches!(
            report.stage,
            Some(
                EraseStage::Gated
                    | EraseStage::Restricted
                    | EraseStage::Purging
                    | EraseStage::Purged
                    | EraseStage::CryptoErased
            )
        ),
        "restricted": report.stage == Some(EraseStage::Restricted),
        "purged": report.stage == Some(EraseStage::Purged),
        "crypto_erased": report.stage == Some(EraseStage::CryptoErased),
        "affected_slots": report.chunks,
        "derived_erased": report.derived_erased,
        "derived_kept": report.derived_kept,
        "residue_hits": report.occurrences,
        "disk_check": report.disk_check.map(disk_check_label),
        "exceptions": report_exceptions(report),
        "exceptions_unknown": report.exceptions_unknown
    });
    if let (Some(results), Some(map)) = (results, response.as_object_mut()) {
        map.insert("results".to_string(), Value::Array(results));
    }
    response
}

/// Führt den Auftrag über den geprüften Weg der Fassade aus (wie die CLI, samt Plattenscan).
/// Die gemeldete Stufe ist die niedrigste aller Dokumente und `null`, sobald eines gescheitert
/// ist: Teilerfolg heißt nie `purged`, ein gefundener Rest auch nicht.
async fn erase_documents(
    db: &Contextra,
    target: &DocumentErase<'_>,
    options: SourceEraseOptions,
) -> Result<Value, McpError> {
    let keys = target
        .ids
        .iter()
        .map(|id| doc_key(id))
        .collect::<Result<Vec<_>, _>>()?;
    let batch = db
        .erase_batch(&collection_name(target.collection)?, keys, options)
        .await
        .map_err(McpError::from)?;
    let mut all_ok = true;
    let mut results = Vec::with_capacity(batch.sources.len());
    for entry in batch.sources {
        let id = entry.source;
        match entry.outcome {
            // Ein einzelnes `id` meldet seinen Fehler direkt.
            Err(e) if !target.batch => return Err(McpError::from(e)),
            Err(e) => {
                all_ok = false;
                results
                    .push(json!({ "id": id, "ok": false, "error": McpError::from(e).to_string() }));
            }
            Ok(affected) => results.push(json!({
                "id": id,
                "ok": true,
                "state": entry.detail.map(|d| stage_label(d.stage)),
                "affected_slots": affected,
                "derived": entry.derived
            })),
        }
    }
    Ok(format_erase_response(
        &batch.report,
        all_ok,
        target.batch.then_some(results),
    ))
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
        let reason = reason(args)?;
        let derived = derived_policy(args)?;
        // Privacy by Default (Art. 25 Abs. 2 DSGVO): ohne Angabe physisch bereinigen (`#A1`).
        let level = match args.get("await").map(Value::as_str) {
            None | Some(Some("purged")) => AwaitLevel::Purged,
            Some(Some("accepted")) => AwaitLevel::Accepted,
            Some(Some("gated")) => AwaitLevel::Gated,
            Some(Some("crypto_erased")) => {
                return Err(McpError::from(unsupported(
                    "mcp.erase_crypto",
                    "Kryptolöschung ist noch nicht umgesetzt",
                )))
            }
            Some(_) => {
                return Err(McpError::invalid_params(
                    "await must be accepted, gated, or purged",
                ))
            }
        };
        self.require_collection(target.collection).await?;
        let options = SourceEraseOptions {
            reason,
            derived,
            await_level: level,
            ..SourceEraseOptions::default()
        };
        erase_documents(&self.db, &target, options).await
    }

    async fn require_collection(&self, name: &str) -> Result<CollectionHandle, McpError> {
        self.find_collection(name)
            .await?
            .ok_or_else(|| McpError::invalid_params(format!("collection not found: {name}")))
    }

    /// Löschzustand eines Dokuments aus Journal und Bestand. Bei `purged` kommen Ausnahmen und
    /// behaltene Ableitungen aus dem Beleg; `"unknown"` heißt nicht „keine“.
    pub(crate) async fn handle_erase_status(&self, args: &Value) -> Result<Value, McpError> {
        let id = args
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| McpError::invalid_params("erase_status requires id"))?;
        let collection = args
            .get("collection")
            .and_then(Value::as_str)
            .unwrap_or("default");
        validate_collection_name(collection)?;
        let col = self.require_collection(collection).await?;
        let key = doc_key(check_id(id)?)?;
        let evidence = col.erasure_evidence(&key).await.map_err(McpError::from)?;
        let mut basis = None;
        let (state, erasure_id, completed_at_ms) = match evidence {
            ErasureEvidence::Unknown => ("unknown", None, None),
            ErasureEvidence::Active => ("active", None, None),
            ErasureEvidence::Retired { .. } => ("retired", None, None),
            ErasureEvidence::Pending => ("pending", None, None),
            // Gelöscht, aber der Plattenscan steht aus oder konnte nichts prüfen: nie `purged`.
            ErasureEvidence::Unscanned => ("unscanned", None, None),
            ErasureEvidence::Purged {
                erasure_id,
                completed_at_ms,
                basis: found,
            } => {
                basis = Some(match found {
                    PurgeBasis::ContentScan => "content_scan",
                    PurgeBasis::Seal => "seal",
                    _ => "unbekannt",
                });
                ("purged", Some(erasure_id), Some(completed_at_ms))
            }
            other => {
                return Err(McpError::internal_error(format!(
                    "unbekannter Löschbeleg {other:?}"
                )))
            }
        };
        let (mut exceptions, mut derived_kept) = (Value::Null, Value::Null);
        if state == "purged" {
            let receipt = col.erasure_receipt(&key).await.map_err(McpError::from)?;
            let (found, kept) = receipt.map_or((None, None), |r| (r.exceptions, r.derived_kept));
            exceptions = found.map_or_else(
                || json!("unknown"),
                |all| json!(all.iter().map(|e| format!("{e:?}")).collect::<Vec<_>>()),
            );
            derived_kept = kept.map_or_else(|| json!("unknown"), |n| json!(n));
        }
        let unchecked_own_keys = if state == "unknown" {
            col.has_erasure_receipts().await.map_err(McpError::from)?
        } else {
            false
        };
        // Hängende Dokumente zählt nur der Rückstand der ganzen Instanz.
        let stuck_documents = if state == "pending" {
            let doctor = self.db.doctor().await.map_err(McpError::from)?;
            Some(doctor.erasures.stuck_documents)
        } else {
            None
        };
        let purge_error = self.purge_failure.lock().await.clone();
        Ok(json!({
            "id": id,
            "state": state,
            "pending": state == "pending",
            "purged": state == "purged",
            "basis": basis,
            "erasure_id": erasure_id,
            "completed_at_ms": completed_at_ms,
            "exceptions": exceptions,
            "derived_kept": derived_kept,
            "unchecked_own_keys": unchecked_own_keys,
            "stuck_documents": stuck_documents,
            "purge_error": purge_error
        }))
    }

    /// Vorschau auf `contextra_erase`: schreibt nichts.
    pub(crate) async fn handle_erase_dry_run(&self, args: &Value) -> Result<Value, McpError> {
        let target = target(args)?;
        let options = EraseOptions {
            derived: derived_policy(args)?,
            ..EraseOptions::default()
        };
        let keys = target
            .ids
            .iter()
            .map(|id| doc_key(id))
            .collect::<Result<Vec<_>, _>>()?;
        let col = self.require_collection(target.collection).await?;
        let previews = col
            .erase_preview(&keys, &options)
            .await
            .map_err(McpError::from)?;
        let text = |k: &DocKey| String::from_utf8_lossy(k.as_bytes()).into_owned();
        let results: Vec<_> = previews
            .iter()
            .map(|p| {
                json!({
                    "id": text(&p.doc_key),
                    "found": p.found,
                    "records": p.records,
                    "derived": p.derived.iter().map(text).collect::<Vec<_>>(),
                    "rejected": p.rejected
                })
            })
            .collect();
        Ok(json!({ "dry_run": true, "results": results }))
    }
}
