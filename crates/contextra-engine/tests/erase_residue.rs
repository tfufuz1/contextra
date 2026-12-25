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
        let bytes = contextra_testkit::canary::read_file(path).unwrap();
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
                                    detail: format!("term='{term}' slots={} ({label})", list.len()),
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
        assert!(
            !resp.hits.is_empty(),
            "Canary muss vor delete auffindbar sein"
        );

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
        assert_eq!(
            out.stage,
            EraseStage::Purged,
            "Erwartete Stufe Purged, erhalten: {out:?}"
        );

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
            eprintln!(
                "[WP1-live] Gefundene Restspuren:\n{}",
                format_hits(&live_hits)
            );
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

/// D-91: Eine nicht prüfbare Quarantäne-Datei entsorgt die ausdrückliche Löschung selbst.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wp2_nicht_pruefbare_quarantaenedatei_wird_entsorgt() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    col.insert(write("doc-q", CANARY_UUID, 1, ExpectedVersion::Absent))
        .await
        .unwrap();

    let orphan = dir.path().join("quarantine").join("orphan.sst");
    std::fs::create_dir_all(orphan.parent().unwrap()).unwrap();
    std::fs::write(&orphan, CANARY_UUID.as_bytes()).unwrap();

    col.erase(
        EraseTarget::Document {
            doc_key: key("doc-q"),
        },
        AwaitLevel::Purged,
    )
    .await
    .unwrap();
    assert!(!orphan.exists(), "Quarantäne-Datei blieb liegen");

    drop(col);
    engine.close().await.unwrap();
}

/// Lässt sich der Blocker nicht entfernen (hier: ein Verzeichnis), meldet die Löschung nie Erfolg.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wp2_quarantine_blocker_returns_outcome_unknown_never_silent_ok() {
    use contextra_types::ErrorClass;

    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    col.insert(write("doc-q", CANARY_UUID, 1, ExpectedVersion::Absent))
        .await
        .unwrap();

    std::fs::create_dir_all(dir.path().join("quarantine").join("orphan.sst")).unwrap();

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

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wp5a_canary_zero_hits_after_restart() {
    let dir = tempfile::tempdir().unwrap();
    let tag = format!("wp5a-restart-{CANARY_UUID}");
    {
        let (engine, col) = open_with(disk_cfg(dir.path())).await;
        col.insert(write("doc-a", &tag, 2, ExpectedVersion::Absent))
            .await
            .unwrap();
        col.insert(write("doc-b", "nachbar", 1, ExpectedVersion::Absent))
            .await
            .unwrap();
        engine.storage().flush().await.unwrap();
        let out = col
            .erase(
                EraseTarget::Document {
                    doc_key: key("doc-a"),
                },
                AwaitLevel::Purged,
            )
            .await
            .unwrap();
        assert_eq!(out.stage, EraseStage::Purged);
        drop(col);
        engine.close().await.unwrap();
    }

    // Neustart (close + open) und erneute Prüfung.
    let (engine, col) = reopen(disk_cfg(dir.path())).await;
    assert!(texts(&col, "doc-a").await.is_none());
    assert_eq!(texts(&col, "doc-b").await.unwrap(), ["nachbar 0"]);
    let mut q = SearchQuery::new(TenantId::SYSTEM, 5);
    q.text = Some(CANARY_UUID.to_string());
    let resp = col.search(q).await.unwrap();
    assert!(resp.hits.is_empty(), "Nach Neustart keine Treffer erlaubt");
    drop(col);
    engine.close().await.unwrap();

    let needles: &[(&str, &[u8])] = &[("uuid", CANARY_UUID.as_bytes()), ("tag", tag.as_bytes())];
    let (_files, _bytes, hits) = scan_directory(dir.path(), needles);
    assert!(
        hits.is_empty(),
        "Canary nach Neustart gefunden:\n{}",
        format_hits(&hits)
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn wp5b_parallel_delete_and_search_never_returns_erased_after_gated() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    let target_tag = format!("wp5b-parallel-{CANARY_UUID}");
    col.insert(write("doc-del", &target_tag, 3, ExpectedVersion::Absent))
        .await
        .unwrap();
    col.insert(write(
        "doc-keep",
        "nachbar bleibt sichtbar",
        2,
        ExpectedVersion::Absent,
    ))
    .await
    .unwrap();

    let gated_done = Arc::new(AtomicBool::new(false));
    let stop = Arc::new(AtomicBool::new(false));
    let col = Arc::new(col);

    let mut handles = Vec::new();
    for _ in 0..4 {
        let col = Arc::clone(&col);
        let gated_done = Arc::clone(&gated_done);
        let stop = Arc::clone(&stop);
        handles.push(tokio::spawn(async move {
            while !stop.load(Ordering::Acquire) {
                let was_gated = gated_done.load(Ordering::Acquire);
                let mut q = SearchQuery::new(TenantId::SYSTEM, 10);
                q.text = Some(CANARY_UUID.to_string());
                q.vector = Some(vec![1.0, 0.0]);
                let resp = col.search(q).await.unwrap();
                if was_gated {
                    for hit in &resp.hits {
                        assert_ne!(
                            hit.doc_key,
                            key("doc-del"),
                            "Nach Rückkehr von Gated darf kein Treffer des Gelöschten erscheinen"
                        );
                    }
                }
                tokio::task::yield_now().await;
            }
        }));
    }

    tokio::task::yield_now().await;
    let gated = col
        .erase(
            EraseTarget::Document {
                doc_key: key("doc-del"),
            },
            AwaitLevel::Gated,
        )
        .await
        .unwrap();
    assert_eq!(gated.stage, EraseStage::Gated);
    gated_done.store(true, Ordering::Release);

    for _ in 0..20 {
        tokio::task::yield_now().await;
    }

    let purged = col
        .erase(
            EraseTarget::Document {
                doc_key: key("doc-del"),
            },
            AwaitLevel::Purged,
        )
        .await
        .unwrap();
    assert_eq!(purged.stage, EraseStage::Purged);

    stop.store(true, Ordering::Release);
    for h in handles {
        h.await.unwrap();
    }

    drop(col);
    engine.close().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wp5c_crash_during_delete_resumes_to_zero_hits() {
    let (vfs, real) = fresh_vfs(42);
    let tag = format!("wp5c-crash-{CANARY_UUID}");

    {
        let (engine, col) = open_with(crash_cfg(&vfs, real.path())).await;
        col.insert(write("doc-crash", &tag, 2, ExpectedVersion::Absent))
            .await
            .unwrap();
        col.insert(write("doc-keep", "nachbar", 1, ExpectedVersion::Absent))
            .await
            .unwrap();
        engine.storage().flush().await.unwrap();

        // Simuliert Abbruch nach Retire/Accepted mitten im Löschablauf.
        let accepted = col
            .erase(
                EraseTarget::Document {
                    doc_key: key("doc-crash"),
                },
                AwaitLevel::Accepted,
            )
            .await
            .unwrap();
        assert_eq!(accepted.stage, EraseStage::Retired);
        drop(col);
        engine.close().await.unwrap();
    }

    // Neustart nach Crash + Wiederaufnahme der physischen Bereinigung.
    let (engine, col) = reopen(crash_cfg(&vfs, real.path())).await;
    assert!(texts(&col, "doc-crash").await.is_none());
    let resumed = col
        .erase(
            EraseTarget::Document {
                doc_key: key("doc-crash"),
            },
            AwaitLevel::Purged,
        )
        .await
        .unwrap();
    assert_eq!(resumed.stage, EraseStage::Purged);
    drop(col);
    engine.close().await.unwrap();

    // Alle Dateien auf dem CrashVfs prüfen (0 Canary-Treffer).
    use contextra_ports::{Vfs, VfsOpenOptions};
    let needles = [
        CANARY_UUID.to_ascii_lowercase().into_bytes(),
        tag.to_ascii_lowercase().into_bytes(),
    ];
    let mut hits = 0usize;
    let mut stack = vec![real.path().to_path_buf()];
    let read_opts = VfsOpenOptions {
        read: true,
        write: false,
        create: false,
        create_new: false,
        truncate: false,
        append: false,
    };
    while let Some(dir) = stack.pop() {
        for name in vfs.list_dir(&dir).unwrap() {
            let p = dir.join(&name);
            if vfs.list_dir(&p).is_ok() {
                stack.push(p);
            } else if let Ok(f) = vfs.open(&p, &read_opts) {
                let len = usize::try_from(f.len().unwrap()).unwrap();
                let mut buf = vec![0u8; len];
                if len > 0 {
                    f.read_at(&mut buf, 0).unwrap();
                }
                let lower = buf.to_ascii_lowercase();
                for n in &needles {
                    hits += find_all_offsets(&lower, n).len();
                }
            }
        }
    }
    assert_eq!(
        hits, 0,
        "Nach Crash-Wiederaufnahme dürfen keine Canary-Bytes bleiben"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wp5_negative_probe_without_purge_detects_canary() {
    let dir = tempfile::tempdir().unwrap();
    let tag = format!("neg-probe-{CANARY_UUID}");
    {
        let (engine, col) = open_with(disk_cfg(dir.path())).await;
        col.insert(write("doc-neg", &tag, 2, ExpectedVersion::Absent))
            .await
            .unwrap();
        engine.storage().flush().await.unwrap();

        // Absichtlich nur Gated (ohne physische Bereinigung Purged).
        let out = col
            .erase(
                EraseTarget::Document {
                    doc_key: key("doc-neg"),
                },
                AwaitLevel::Gated,
            )
            .await
            .unwrap();
        assert_eq!(out.stage, EraseStage::Gated);
        drop(col);
        engine.close().await.unwrap();
    }

    let needles: &[(&str, &[u8])] = &[("uuid", CANARY_UUID.as_bytes())];
    let (_files, _bytes, hits) = scan_directory(dir.path(), needles);
    assert!(
        !hits.is_empty(),
        "Gegenprobe: Ohne Purged muss der Canary-Scan Treffer melden (hits={})",
        hits.len()
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn erase_unter_64_toten_eintraegen_hinterlaesst_keine_csg2_reste_nach_flush() {
    let dir = tempfile::tempdir().unwrap();
    let canary_term = "b24canaryterm7e4b";
    // Eigener Vektor je Dokument, damit sein Rest in jeder Datei byteweise erkennbar ist.
    let canary_vector = [0.618_034_f32, 0.754_877_f32];
    let vector_bytes: Vec<u8> = canary_vector.iter().flat_map(|v| v.to_le_bytes()).collect();
    let needles: [(&str, &[u8]); 2] = [
        ("b24", canary_term.as_bytes()),
        ("b24-vektor", &vector_bytes),
    ];

    {
        let (engine, col) = open_with(disk_cfg(dir.path())).await;
        // Weniger als 64 (PURGE_MIN_DEAD) Chunks einfügen und flushen.
        let mut erased = write("doc-erased", canary_term, 4, ExpectedVersion::Absent);
        for chunk in &mut erased.chunks {
            chunk.vector = Some(canary_vector.to_vec());
        }
        col.insert(erased).await.unwrap();
        col.insert(write(
            "doc-live",
            "lebendes-dokument",
            2,
            ExpectedVersion::Absent,
        ))
        .await
        .unwrap();
        engine.storage().flush().await.unwrap();
        let (_, _, before) = scan_directory(dir.path(), &needles);
        assert!(
            before.iter().any(|h| h.detail.contains("b24-vektor")),
            "Positivkontrolle: Vektorbytes vor dem Löschen nicht gefunden"
        );

        let out = col
            .erase(
                EraseTarget::Document {
                    doc_key: key("doc-erased"),
                },
                AwaitLevel::Purged,
            )
            .await
            .unwrap();
        assert_eq!(out.stage, EraseStage::Purged);

        // Erneuter Flush nach erase: Weder die gelöschten Terme noch die Vektorbytes dürfen
        // zurückkehren.
        engine.storage().flush().await.unwrap();
        drop(col);
        engine.close().await.unwrap();
    }

    let (_files, _bytes, hits) = scan_directory(dir.path(), &needles);
    assert!(
        hits.is_empty(),
        "B-24: Roh-/CSG2-Scan darf nach erase + flush keine Reste finden:\n{}",
        format_hits(&hits)
    );

    let mut csg2_text_checked = 0usize;
    for path in collect_files(dir.path()) {
        let bytes = contextra_testkit::canary::read_file(&path).unwrap();
        if !bytes.starts_with(b"CSG2") {
            continue;
        }
        let name = path.display().to_string();
        // `B-717`: Vektoren stehen nur im Store, ein Vektorsegment darf es nicht geben.
        assert!(
            decode_csg2_vector(bytes::Bytes::copy_from_slice(&bytes), &name, None).is_err(),
            "Vektorsegment {name}"
        );
        if let Ok((hdr, dl, postings)) =
            decode_csg2_text(bytes::Bytes::copy_from_slice(&bytes), &name, None)
        {
            assert_eq!(hdr.kind, Csg2Kind::Text);
            csg2_text_checked += 1;
            assert!(
                !postings.iter().any(|(term, _)| term.contains("b24canary")),
                "B-24: Gelöschter Term noch in CSG2-Textsegment {name}"
            );
            assert!(
                dl.len() <= 2,
                "B-24: Gelöschte Slots noch in CSG2-Textsegment {name}: dl={}",
                dl.len()
            );
        }
    }
    assert!(
        csg2_text_checked > 0,
        "Erwartete mindestens ein CSG2-Textsegment"
    );
}

#[cfg(target_os = "linux")]
fn peak_rss_kib() -> u64 {
    let Ok(status) = std::fs::read_to_string("/proc/self/status") else {
        return 0;
    };
    let Some(val) = status
        .lines()
        .find(|l| l.starts_with("VmHWM:"))
        .and_then(|l| l.split_whitespace().nth(1))
    else {
        return 0;
    };
    val.parse::<u64>().unwrap_or(0)
}

#[cfg(not(target_os = "linux"))]
fn peak_rss_kib() -> u64 {
    0
}

#[ignore = "Release-Messung für Akzeptanz 5 (10.000 / 100.000 Abschnitte)"]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn bench_erase_10k_100k_release() {
    for &chunks in &[10_000u32, 100_000u32] {
        let dir = tempfile::tempdir().unwrap();
        let (engine, col) = open_with(disk_cfg(dir.path())).await;
        // Pro Dokument max_chunks_per_doc beachten: in 1.000er-Dokumente aufteilen und 1 Dokument
        // (1.000 Chunks) bei Bestand von `chunks` Gesamtabschnitten löschen, oder 1 Dokument mit
        // `chunks` falls erlaubt.
        let batch_size = 1_000u32;
        let docs = chunks / batch_size;
        for d in 0..docs {
            col.insert(write(
                &format!("doc-{d}"),
                &format!("inhalt-{d}-{CANARY_UUID}"),
                batch_size,
                ExpectedVersion::Absent,
            ))
            .await
            .unwrap();
        }
        engine.storage().flush().await.unwrap();

        let clock = contextra_ports::clock::SystemClock::new();
        let t0_ns = contextra_ports::clock::Clock::monotonic_nanos(&clock);
        let out = col
            .erase(
                EraseTarget::Document {
                    doc_key: key("doc-0"),
                },
                AwaitLevel::Purged,
            )
            .await
            .unwrap();
        let elapsed_ms = (contextra_ports::clock::Clock::monotonic_nanos(&clock)
            .saturating_sub(t0_ns)) as f64
            / 1_000_000.0;
        assert_eq!(out.stage, EraseStage::Purged);
        let rss_mib = peak_rss_kib() as f64 / 1024.0;
        eprintln!(
            "[Akzeptanz-5] total_chunks={chunks} erased_slots={} duration_ms={elapsed_ms:.2} peak_rss_mib={rss_mib:.1}",
            out.affected_slots,
        );
        drop(col);
        engine.close().await.unwrap();
    }
}
