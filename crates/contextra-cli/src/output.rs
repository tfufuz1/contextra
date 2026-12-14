//! Ausgabeformatierung (JSON und Text) für `ingest`, `search` und `delete`.

use contextra::{
    DiskCheck, EraseReport, EraseStage, IngestReport, NotCheckable, SearchResponse, VerifyReport,
};
use serde::Serialize;

use crate::error::CliError;

#[derive(Serialize)]
struct SearchJson<'a> {
    results: &'a [SearchHitJson<'a>],
    degraded: Vec<&'static str>,
}

#[derive(Serialize)]
struct SearchHitJson<'a> {
    source: &'a str,
    text: &'a str,
    score: f64,
    chunk_index: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    page: Option<u32>,
}

#[derive(Serialize)]
struct IngestJson<'a> {
    added: u32,
    updated: u32,
    unchanged: u32,
    removed: u32,
    skipped: Vec<SkippedJson<'a>>,
}

#[derive(Serialize)]
struct SkippedJson<'a> {
    path: &'a str,
    reason: &'a str,
}

#[derive(Serialize)]
struct DeleteJson {
    stage: String,
    chunks: usize,
    files_scanned: usize,
    occurrences: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    disk_check: Option<&'static str>,
}

#[derive(Serialize)]
struct DeleteReportJson<'a> {
    source_hash: &'a str,
    stage: &'static str,
    chunks: usize,
    files_scanned: usize,
    bytes_scanned: u64,
    hits: usize,
    timestamp: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    disk_check: Option<&'static str>,
}

#[derive(Serialize)]
struct VerifyErasedJson {
    stage: &'static str,
    files_scanned: usize,
    bytes_scanned: u64,
    hits: usize,
    timestamp: u64,
    disk_check: &'static str,
}

fn disk_check_label(check: DiskCheck) -> &'static str {
    match check {
        DiskCheck::NotPossible(NotCheckable::Encrypted) => "not_possible:encrypted",
        DiskCheck::NotPossible(NotCheckable::TextTooShort) => "not_possible:text_too_short",
        DiskCheck::Clean { .. } => "clean",
        DiskCheck::Residue { .. } => "residue",
    }
}

fn stage_label(stage: EraseStage) -> &'static str {
    match stage {
        EraseStage::Retired => "retired",
        EraseStage::Gated => "gated",
        EraseStage::Purging => "purging",
        EraseStage::Purged => "purged",
    }
}

fn to_json<T: Serialize>(value: &T) -> Result<String, CliError> {
    serde_json::to_string(value).map_err(|e| {
        CliError::internal(
            format!("JSON-Serialisierung fehlgeschlagen: {e}"),
            "Ausgabe prüfen".into(),
        )
    })
}

/// Formatiert eine [`SearchResponse`] als JSON oder lesbare Textliste.
///
/// # Errors
/// Bei einem Serialisierungsfehler.
pub fn format_search(response: &SearchResponse, json: bool) -> Result<String, CliError> {
    let hits: Vec<SearchHitJson<'_>> = response
        .hits
        .iter()
        .map(|hit| SearchHitJson {
            source: &hit.source,
            text: &hit.text,
            score: hit.score,
            chunk_index: hit.chunk_index,
            page: hit.page,
        })
        .collect();
    format_search_hits(&hits, response.degraded, json)
}

fn format_search_hits(
    hits: &[SearchHitJson<'_>],
    degraded: bool,
    json: bool,
) -> Result<String, CliError> {
    if json {
        let payload = SearchJson {
            results: hits,
            degraded: if degraded { vec!["vector"] } else { Vec::new() },
        };
        return to_json(&payload);
    }

    if hits.is_empty() {
        return Ok("Keine Treffer.\n".to_string());
    }
    let mut out = String::new();
    for (idx, hit) in hits.iter().enumerate() {
        format_hit_text(&mut out, idx + 1, hit);
    }
    if degraded {
        out.push_str("Hinweis: Suche degradiert (ohne Vektorsignal).\n");
    }
    Ok(out)
}

fn format_hit_text(out: &mut String, rank: usize, hit: &SearchHitJson<'_>) {
    let page = hit
        .page
        .map_or_else(String::new, |p| format!(", Seite {p}"));
    out.push_str(&format!(
        "{rank}. {} (Chunk {}{page}, Score {:.4})\n{}\n\n",
        hit.source, hit.chunk_index, hit.score, hit.text
    ));
}

/// Formatiert einen [`IngestReport`] als JSON oder Zusammenfassung.
///
/// # Errors
/// Bei einem Serialisierungsfehler.
pub fn format_ingest(report: &IngestReport, json: bool) -> Result<String, CliError> {
    if json {
        let payload = IngestJson {
            added: report.added,
            updated: report.updated,
            unchanged: report.unchanged,
            removed: report.removed,
            skipped: report
                .skipped
                .iter()
                .map(|s| SkippedJson {
                    path: &s.path,
                    reason: &s.reason,
                })
                .collect(),
        };
        return to_json(&payload);
    }

    let mut out = format!(
        "added={} updated={} unchanged={} removed={} skipped={}",
        report.added,
        report.updated,
        report.unchanged,
        report.removed,
        report.skipped.len()
    );
    for skipped in &report.skipped {
        out.push_str(&format!(
            "\n  skipped: {} ({})",
            skipped.path, skipped.reason
        ));
    }
    Ok(out)
}

/// Formatiert einen [`EraseReport`] als JSON oder Zusammenfassung.
///
/// # Errors
/// Bei einem Serialisierungsfehler.
pub fn format_delete(report: &EraseReport, json: bool) -> Result<String, CliError> {
    let disk_check = report.disk_check.map(disk_check_label);
    if json {
        let payload = DeleteJson {
            stage: format!("{:?}", report.stage),
            chunks: report.chunks,
            files_scanned: report.files_scanned,
            occurrences: report.occurrences,
            disk_check,
        };
        return to_json(&payload);
    }

    let suffix = disk_check.map_or_else(String::new, |label| format!(" disk_check={label}"));
    Ok(format!(
        "stage={:?} chunks={} files_scanned={} occurrences={}{suffix}",
        report.stage, report.chunks, report.files_scanned, report.occurrences
    ))
}

/// Formatiert den Löschbericht für `--report` als JSON ohne Klartext (WP4).
///
/// # Errors
/// Bei einem Serialisierungsfehler.
pub fn format_delete_report(
    source_hash: &str,
    report: &EraseReport,
    timestamp: u64,
) -> Result<String, CliError> {
    let payload = DeleteReportJson {
        source_hash,
        stage: stage_label(report.stage),
        chunks: report.chunks,
        files_scanned: report.files_scanned,
        bytes_scanned: report.bytes_scanned,
        hits: report.occurrences,
        timestamp,
        disk_check: report.disk_check.map(disk_check_label),
    };
    serde_json::to_string_pretty(&payload).map_err(|e| {
        CliError::internal(
            format!("JSON-Serialisierung fehlgeschlagen: {e}"),
            "Ausgabe prüfen".into(),
        )
    })
}

/// Formatiert einen [`VerifyReport`] als JSON oder Zusammenfassung (WP4).
///
/// # Errors
/// Bei einem Serialisierungsfehler.
pub fn format_verify_erased(report: &VerifyReport, json: bool) -> Result<String, CliError> {
    let stage = stage_label(report.stage);
    let disk_check = disk_check_label(report.disk_check);
    if json {
        let payload = VerifyErasedJson {
            stage,
            files_scanned: report.files_scanned,
            bytes_scanned: report.bytes_scanned,
            hits: report.hits,
            timestamp: report.timestamp,
            disk_check,
        };
        return to_json(&payload);
    }

    Ok(format!(
        "stage={stage} files_scanned={} bytes_scanned={} hits={} timestamp={} disk_check={disk_check}",
        report.files_scanned, report.bytes_scanned, report.hits, report.timestamp
    ))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use contextra::SkippedFile;
    use serde_json::Value;

    fn sample_hit(page: Option<u32>) -> SearchHitJson<'static> {
        SearchHitJson {
            chunk_index: 2,
            text: "Abschnittstext",
            score: 0.75,
            source: "/tmp/docs/kanarie.md",
            page,
        }
    }

    #[test]
    fn search_json_matches_contract() {
        let hits = [sample_hit(None), sample_hit(Some(3))];
        let raw = format_search_hits(&hits, true, true).unwrap();
        let v: Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(v["degraded"], serde_json::json!(["vector"]));
        let results = v["results"].as_array().unwrap();
        assert_eq!(results.len(), 2);
        assert_eq!(results[0]["source"], "/tmp/docs/kanarie.md");
        assert_eq!(results[0]["text"], "Abschnittstext");
        assert_eq!(results[0]["score"], 0.75);
        assert_eq!(results[0]["chunk_index"], 2);
        assert!(results[0].get("page").is_none());
        assert_eq!(results[1]["page"], 3);
    }

    #[test]
    fn search_text_is_readable() {
        let hits = [sample_hit(Some(4))];
        let text = format_search_hits(&hits, false, false).unwrap();
        assert!(text.contains("/tmp/docs/kanarie.md"));
        assert!(text.contains("Seite 4"));
        assert!(text.contains("Abschnittstext"));
    }

    #[test]
    fn ingest_json_matches_contract() {
        let report = IngestReport {
            added: 2,
            updated: 1,
            unchanged: 3,
            removed: 1,
            skipped: vec![SkippedFile {
                path: "/tmp/a.bin".to_string(),
                reason: "Dateityp wird nicht unterstützt".to_string(),
            }],
        };
        let raw = format_ingest(&report, true).unwrap();
        let v: Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(v["added"], 2);
        assert_eq!(v["updated"], 1);
        assert_eq!(v["unchanged"], 3);
        assert_eq!(v["removed"], 1);
        assert_eq!(v["skipped"][0]["path"], "/tmp/a.bin");
        assert_eq!(v["skipped"][0]["reason"], "Dateityp wird nicht unterstützt");
    }
}
