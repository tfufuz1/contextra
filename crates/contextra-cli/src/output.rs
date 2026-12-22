//! Ausgabeformatierung (JSON und Text) für `ingest`, `search` und `delete`.

use contextra::{
    BatchEraseReport, DiskCheck, EraseReport, EraseStage, IngestReport, NotCheckable,
    SearchResponse, VerifyReport,
};
use contextra::{DoctorReport, WalSegment};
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
        EraseStage::Restricted => "restricted",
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

/// Formatiert den Bericht von `erase` je Quelle. Ohne `plain` erscheinen nur Quellen-Hashes
/// (für `--report`, ohne Klartext).
///
/// # Errors
/// Bei einem Serialisierungsfehler.
pub fn format_erase_batch(
    batch: &BatchEraseReport,
    json: bool,
    plain: bool,
    timestamp: u64,
) -> Result<String, CliError> {
    let name = |source: &str| {
        if plain {
            source.to_string()
        } else {
            contextra::source_hash(source)
        }
    };
    let report = &batch.report;
    if json {
        let sources: Vec<_> = batch
            .sources
            .iter()
            .map(|s| match &s.outcome {
                Ok(chunks) => serde_json::json!({
                    "source": name(&s.source), "ok": true, "chunks": chunks
                }),
                Err(e) => serde_json::json!({
                    "source": name(&s.source), "ok": false, "error": format!("{:?}", e.class())
                }),
            })
            .collect();
        return to_json(&serde_json::json!({
            "stage": stage_label(report.stage),
            "chunks": report.chunks,
            "files_scanned": report.files_scanned,
            "bytes_scanned": report.bytes_scanned,
            "hits": report.occurrences,
            "timestamp": timestamp,
            "disk_check": report.disk_check.map(disk_check_label),
            "sources": sources,
        }));
    }
    let mut lines: Vec<String> = batch
        .sources
        .iter()
        .map(|s| match &s.outcome {
            Ok(chunks) => format!("ok chunks={chunks} {}", name(&s.source)),
            Err(e) => format!("fehler {} ({e})", name(&s.source)),
        })
        .collect();
    lines.push(format!(
        "stage={} chunks={} files_scanned={} occurrences={}",
        stage_label(report.stage),
        report.chunks,
        report.files_scanned,
        report.occurrences
    ));
    if let Some(check) = report.disk_check {
        lines.push(format!("disk_check={}", disk_check_label(check)));
    }
    Ok(lines.join("\n"))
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

#[derive(Serialize)]
struct WalSegmentJson<'a> {
    seg_id: u32,
    path: String,
    encrypted: bool,
    frames_ok: u64,
    tail_issue: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<&'a str>,
}

fn wal_json(segments: &[WalSegment]) -> Vec<WalSegmentJson<'_>> {
    segments
        .iter()
        .map(|s| WalSegmentJson {
            seg_id: s.seg_id,
            path: s.path.display().to_string(),
            encrypted: s.encrypted,
            frames_ok: s.frames_ok,
            tail_issue: s.tail_issue,
            error: s.error.as_deref(),
        })
        .collect()
}

fn wal_line(s: &WalSegment) -> String {
    let mut line = format!(
        "wal segment={} frames_ok={} encrypted={} tail_issue={}",
        s.seg_id, s.frames_ok, s.encrypted, s.tail_issue
    );
    if let Some(e) = &s.error {
        line.push_str(&format!(" error={e}"));
    }
    line
}

/// `true`, wenn ein WAL-Segment Fehler oder einen auffälligen Tail meldet.
pub fn wal_has_findings(segments: &[WalSegment]) -> bool {
    segments.iter().any(|s| s.error.is_some() || s.tail_issue)
}

/// Formatiert den Befund von `wal inspect` (ohne Klartext, nur Metadaten).
///
/// # Errors
/// Bei einem Serialisierungsfehler.
pub fn format_wal_inspect(segments: &[WalSegment], json: bool) -> Result<String, CliError> {
    if json {
        return to_json(&serde_json::json!({
            "findings": wal_has_findings(segments),
            "segments": wal_json(segments),
        }));
    }
    if segments.is_empty() {
        return Ok("wal segments=0".to_string());
    }
    Ok(segments.iter().map(wal_line).collect::<Vec<_>>().join("\n"))
}

/// Formatiert den Bericht von `doctor`. Nicht geprüfte Punkte stehen ausdrücklich als
/// `nicht_geprueft`, nie als gesund.
///
/// # Errors
/// Bei einem Serialisierungsfehler.
pub fn format_doctor(report: &DoctorReport, json: bool) -> Result<String, CliError> {
    let provider = if report.provider_ready {
        "bereit"
    } else if report.provider_unreachable {
        "nicht_erreichbar"
    } else {
        "deaktiviert"
    };
    if json {
        return to_json(&serde_json::json!({
            "healthy": report.healthy(),
            "store_open": "ok",
            "collections": report.collections,
            "provider": provider,
            "wal_findings": wal_has_findings(&report.wal),
            "wal": wal_json(&report.wal),
            "free_space": "nicht_geprueft",
            "lost_vector_segments": report.lost_vector_segments,
            "documents_without_vector": report.documents_without_vector,
        }));
    }
    let mut lines = vec![
        format!("healthy={}", report.healthy()),
        "store_open=ok (Format und Schlüsselkopf beim Öffnen geprüft)".to_string(),
        format!("collections={}", report.collections),
        format!("provider={provider}"),
        "free_space=nicht_geprueft (Reserve von der Fassade nicht angeboten)".to_string(),
    ];
    if report.lost_vector_segments > 0 {
        lines.push(format!(
            "lost_vector_segments={} documents_without_vector={} (Quellen neu einlesen)",
            report.lost_vector_segments, report.documents_without_vector
        ));
    }
    lines.extend(report.wal.iter().map(wal_line));
    Ok(lines.join("\n"))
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

    fn seg(tail_issue: bool, error: Option<&str>) -> WalSegment {
        let mut s = WalSegment::default();
        s.seg_id = 1;
        s.path = "/d/wal/1".into();
        s.encrypted = false;
        s.frames_ok = 3;
        s.tail_issue = tail_issue;
        s.error = error.map(str::to_string);
        s
    }

    #[test]
    fn wal_inspect_json_flags_findings() {
        let clean = format_wal_inspect(&[seg(false, None)], true).unwrap();
        let v: Value = serde_json::from_str(&clean).unwrap();
        assert_eq!(v["findings"], false);
        assert_eq!(v["segments"][0]["frames_ok"], 3);
        let bad = format_wal_inspect(&[seg(true, Some("kaputt"))], true).unwrap();
        let v: Value = serde_json::from_str(&bad).unwrap();
        assert_eq!(v["findings"], true);
        assert_eq!(v["segments"][0]["error"], "kaputt");
    }

    #[test]
    fn doctor_never_claims_unchecked_free_space() {
        let mut report = DoctorReport::default();
        report.collections = 2;
        report.provider_ready = false;
        report.provider_unreachable = true;
        report.wal = vec![seg(false, None)];
        let v: Value = serde_json::from_str(&format_doctor(&report, true).unwrap()).unwrap();
        assert_eq!(v["healthy"], false);
        assert_eq!(v["provider"], "nicht_erreichbar");
        assert_eq!(v["free_space"], "nicht_geprueft");
        let text = format_doctor(&report, false).unwrap();
        assert!(text.contains("free_space=nicht_geprueft"));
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
        let mut skip = SkippedFile::default();
        skip.path = "/tmp/a.bin".to_string();
        skip.reason = "Dateityp wird nicht unterstützt".to_string();
        let mut report = IngestReport::default();
        report.added = 2;
        report.updated = 1;
        report.unchanged = 3;
        report.removed = 1;
        report.skipped = vec![skip];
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
