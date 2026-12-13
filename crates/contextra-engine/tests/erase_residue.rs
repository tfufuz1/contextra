//! WP1: Ursachenanalyse für Lösch-Restspuren auf der Platte nach `erase(Document, Purged)`.
//!
//! Ablauf:
//! 1. Dokument A mit UUID-basiertem Canary-String (Version 1) einfügen.
//! 2. Dokument A aktualisieren (Version 2 mit zweitem Canary-Marker unter derselben UUID).
//! 3. MemTable flushen (`StorageEngine::flush`) und Checkpoint pinnen/freigeben.
//! 4. `erase(Document { doc_key: A }, AwaitLevel::Purged)` aufrufen.
//! 5. Alle Dateien unter `data_dir` byteweise (sowie dekodierte CSG2-Segmente) scannen und
//!    jeden Treffer mit `(Datei, Offset, Strukturtyp)` ausgeben.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod support;

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use contextra_engine::{EraseStage, EraseTarget, ExpectedVersion, SearchQuery};
use contextra_ports::StorageEngine;
use contextra_store::csg2::{decode_csg2_text, decode_csg2_vector, Csg2Kind};
use contextra_types::{AwaitLevel, TenantId};
use support::*;

/// Eindeutige UUID-Basis für den Canary (kommt sonst nirgends im Korpus vor).
const CANARY_UUID: &str = "7e4b2c1a-9f3d-4e8a-b2c1-5d6e7f8a9b0c";

#[derive(Debug)]
struct ResidueHit {
    file: String,
    offset: usize,
    structure: &'static str,
    detail: String,
}

fn classify_structure(rel_path: &Path) -> &'static str {
    let s = rel_path.to_string_lossy();
    let name = rel_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    if s.contains("wal.quarantine") {
        "WAL-Quarantäne"
    } else if s.contains("quarantine") {
        "Quarantäne"
    } else if s.contains("wal") || name.ends_with(".wal") {
        "WAL-Segment"
    } else if name.ends_with(".sst") {
        "SSTable"
    } else if name.ends_with(".csg") || s.contains("segments") {
        if name.contains("vec") {
            "Vektor-Index (CSG2)"
        } else if name.contains("txt") {
            "Text-Index (CSG2)"
        } else if name.contains("vis") {
            "Vis-Segment (CSG2)"
        } else {
            "Segment (CSG2)"
        }
    } else if name.starts_with("MANIFEST") || name.contains("manifest") {
        "Manifest"
    } else if s.contains("erasure") {
        "Erasure-Journal/Pending"
    } else if s.contains("checkpoint") {
        "Checkpoint"
    } else if name.ends_with(".tmp") || name.contains(".partial") || name.ends_with(".bak") {
        "Temp-/Backup-Datei"
    } else {
        "Sonstiges"
    }
}

fn collect_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in rd {
            let entry = entry.unwrap();
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

fn find_all_offsets(haystack: &[u8], needle: &[u8]) -> Vec<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return Vec::new();
    }
    haystack
        .windows(needle.len())
        .enumerate()
        .filter_map(|(idx, w)| (w == needle).then_some(idx))
        .collect()
}

fn scan_directory(root: &Path, needles: &[(&str, &[u8])]) -> (usize, u64, Vec<ResidueHit>) {
    let files = collect_files(root);
    let mut total_bytes = 0u64;
    let mut hits = Vec::new();

    for path in &files {
        let rel = path.strip_prefix(root).unwrap_or(path);
        let structure = classify_structure(rel);
        let bytes = std::fs::read(path).unwrap();
        total_bytes = total_bytes.saturating_add(bytes.len() as u64);

        // 1. Roher Byte-Scan (inkl. Case-insensitiv für Token-Normalisierung im Textindex).
        let lower = bytes.to_ascii_lowercase();
        for (label, needle) in needles {
            let needle_lower = needle.to_ascii_lowercase();
            for offset in find_all_offsets(&lower, &needle_lower) {
                hits.push(ResidueHit {
                    file: rel.display().to_string(),
                    offset,
                    structure,
                    detail: format!("raw-bytes ({label})"),
                });
            }
        }

        // 2. Dekodierte CSG2-Segmente prüfen (falls Term/Vektor-Nutzlast nicht als Roh-String
        //    erkennbar oder strukturierter Typ genauer bestimmt werden soll).
        if bytes.starts_with(b"CSG2") {
            let file_name = rel.display().to_string();
            if let Ok((hdr, dl, postings)) =
                decode_csg2_text(bytes::Bytes::copy_from_slice(&bytes), &file_name, None)
            {
                if hdr.kind == Csg2Kind::Text {
                    for (term, list) in postings {
                        for (label, needle) in needles {
                            let needle_str = std::str::from_utf8(needle).unwrap_or("");
                            if needle_str.contains(&term) && term.len() >= 4 {
                                hits.push(ResidueHit {
                                    file: file_name.clone(),
                                    offset: 0,
                                    structure: "Text-Index (CSG2-Term)",
                                    detail: format!(
                                        "term='{term}' slots={} ({label})",
                                        list.len()
                                    ),
                                });
                            }
                        }
                    }
                    let _ = dl;
                }
            } else if let Ok((hdr, vecs)) =
                decode_csg2_vector(bytes::Bytes::copy_from_slice(&bytes), &file_name, None)
            {
                if hdr.kind == Csg2Kind::Vector {
                    let non_zero = vecs.iter().filter(|(_, _, v)| !v.is_empty()).count();
                    let _ = non_zero;
                }
            }
        }
    }

    (files.len(), total_bytes, hits)
}

fn format_hits(hits: &[ResidueHit]) -> String {
    let mut out = String::new();
    for h in hits {
        let _ = writeln!(
            out,
            "  - Datei: {} | Offset: {} | Strukturtyp: {} | Detail: {}",
            h.file, h.offset, h.structure, h.detail
        );
    }
    out
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wp1_erase_residue_scan_after_update_flush_checkpoint() {
    let dir = tempfile::tempdir().unwrap();
    let v1_tag = format!("canary-v1-{CANARY_UUID}");
    let v2_tag = format!("canary-v2-{CANARY_UUID}");

    {
        let (engine, col) = open_with(disk_cfg(dir.path())).await;

        // 1. Dokument A (Version 1) + Nachbar B einfügen.
        col.insert(write("doc-a", &v1_tag, 2, ExpectedVersion::Absent))
            .await
            .unwrap();
        col.insert(write("doc-b", "nachbar-bleibt", 1, ExpectedVersion::Absent))
            .await
            .unwrap();

        // Zwischen-Flush nach Version 1, damit Version 1 in SST + Segment landet.
        engine.storage().flush().await.unwrap();

        // 2. Dokument A aktualisieren (Version 2).
        col.upsert(write("doc-a", &v2_tag, 2, ExpectedVersion::Any))
            .await
            .unwrap();

        // 3. Flushen und Checkpoint pinnen/freigeben.
        engine.storage().flush().await.unwrap();
        let seq = engine.storage().last_seq_no().await.unwrap();
        engine.storage().pin_checkpoint(seq).await.unwrap();
        engine.storage().unpin_checkpoint(seq).await.unwrap();

        // Suche vor dem Löschen ausführen (baut/nutzt Indizes).
        let mut q = SearchQuery::new(TenantId::SYSTEM, 5);
        q.text = Some(CANARY_UUID.to_string());
        let resp = col.search(q).await.unwrap();
        assert!(!resp.hits.is_empty(), "Canary muss vor delete auffindbar sein");

        // 4. delete(A, Purged).
        let out = col
            .erase(
                EraseTarget::Document {
                    doc_key: key("doc-a"),
                },
                AwaitLevel::Purged,
            )
            .await
            .unwrap();
        assert_eq!(out.stage, EraseStage::Purged, "Erwartete Stufe Purged, erhalten: {out:?}");

        // Scan direkt nach erase(Purged), noch vor close().
        let needles_live: &[(&str, &[u8])] = &[
            ("uuid", CANARY_UUID.as_bytes()),
            ("v1", v1_tag.as_bytes()),
            ("v2", v2_tag.as_bytes()),
        ];
        let (live_files, live_bytes, live_hits) = scan_directory(dir.path(), needles_live);
        eprintln!(
            "[WP1-live] files_scanned={live_files}, bytes_scanned={live_bytes}, hits={}",
            live_hits.len()
        );
        if !live_hits.is_empty() {
            eprintln!("[WP1-live] Gefundene Restspuren:\n{}", format_hits(&live_hits));
        }

        drop(col);
        engine.close().await.unwrap();
    }

    // 5. Alle Dateien unter data_dir byteweise scannen.
    let needles: &[(&str, &[u8])] = &[
        ("uuid", CANARY_UUID.as_bytes()),
        ("v1", v1_tag.as_bytes()),
        ("v2", v2_tag.as_bytes()),
    ];
    let (files_scanned, bytes_scanned, hits) = scan_directory(dir.path(), needles);
    eprintln!(
        "[WP1] files_scanned={files_scanned}, bytes_scanned={bytes_scanned}, hits={}",
        hits.len()
    );
    if !hits.is_empty() {
        eprintln!("[WP1] Gefundene Restspuren:\n{}", format_hits(&hits));
    }
    assert!(
        hits.is_empty(),
        "WP1 Canary-Restspuren nach erase(Purged) gefunden ({} Treffer in {files_scanned} Dateien / {bytes_scanned} Bytes):\n{}",
        hits.len(),
        format_hits(&hits)
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wp2_quarantine_blocker_returns_outcome_unknown_never_silent_ok() {
    use contextra_types::ErrorClass;

    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    col.insert(write("doc-q", CANARY_UUID, 1, ExpectedVersion::Absent))
        .await
        .unwrap();

    // Eine verwaiste SST-Datei in quarantine/ simuliert einen Blocker bei Standard-Retention.
    let q_dir = dir.path().join("quarantine");
    std::fs::create_dir_all(&q_dir).unwrap();
    std::fs::write(q_dir.join("orphan.sst"), b"blocker").unwrap();

    let err = col
        .erase(
            EraseTarget::Document {
                doc_key: key("doc-q"),
            },
            AwaitLevel::Purged,
        )
        .await
        .unwrap_err();
    assert_eq!(
        err.class(),
        ErrorClass::OutcomeUnknown,
        "Erwartete ErrorClass::OutcomeUnknown bei Quarantäne-Blocker, erhalten: {err:?}"
    );

    drop(col);
    engine.close().await.unwrap();
}
