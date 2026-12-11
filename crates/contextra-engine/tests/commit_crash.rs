//! Klasse C (Crash und Durability) nach Wurzel-PLAN Anhang C, engine `PLAN.md` Schritt 8.
//!
//! Nachfolger von `commit_crash_consistency`, `engine_commit_crash_points`,
//! `engine_recovery_crash_windows` und `v0_red_hypotheses` (A-01, A-02, A-07). Statt
//! Fehlerattrappen um einen Alt-Speicher läuft der echte Store über die `CrashVfs` und
//! stürzt nach jeder mutierenden Operation ab. Geprüft wird das Verhalten (I-4, I-5, `D-89`):
//!
//! - **Atomarität je Dokument:** Nach dem Neustart ist ein Dokument ganz da oder ganz weg,
//!   in `get`, Text- und Vektorsignal übereinstimmend; nie einzelne Chunks.
//! - **Dauerhaftigkeit:** Meldet `insert`/`upsert` Erfolg, übersteht das Ergebnis jeden Absturz.
//! - **Ersetzen:** Ein abgestürztes `upsert` hinterlässt alte oder neue Fassung, nie eine Mischung,
//!   und nie den Verlust der alten (A-07).
//! - **Ein `fsync` je Dokument** (`one_fsync_per_document`).
//!
//! A-13 (defekter Datensatz) deckt `decode_tests` (Schritt 6) ab.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use contextra_engine::{CollectionHandle, Engine, ExpectedVersion};
use contextra_testkit::crash_vfs::{CrashPolicy, CrashVfs, OpKind};
use contextra_types::TenantId;
use support::*;

const POLICIES: [CrashPolicy; 3] = [
    CrashPolicy::DropUnsynced,
    CrashPolicy::TornTail { sector: 512 },
    CrashPolicy::PartialNamespace,
];

/// Öffnet nach dem Absturz neu und liefert die Collection.
async fn reopen(after: &CrashVfs, dir: &std::path::Path, ctx: &str) -> (Engine, CollectionHandle) {
    let engine = Engine::open(crash_cfg(after, dir))
        .await
        .unwrap_or_else(|e| panic!("{ctx}: Reopen fehlgeschlagen: {e}"));
    let col = engine
        .collection(TenantId::SYSTEM, &name())
        .await
        .unwrap_or_else(|e| panic!("{ctx}: Collection fehlt: {e}"));
    (engine, col)
}

/// Prüft, dass `doc` in allen Sichten übereinstimmend ganz sichtbar ist (`Some(tag)`)
/// oder ganz fehlt (`None`), und liefert den Befund.
async fn assert_whole(col: &CollectionHandle, doc: &str, ctx: &str) -> Option<String> {
    let t = texts(col, doc).await;
    let in_text = text_hits(col, "alt neu").await.contains(&key(doc));
    let in_vec = vector_hits(col).await.contains(&key(doc));
    match &t {
        None => {
            assert!(!in_text && !in_vec, "{ctx}: Geisttreffer ohne Dokument");
            None
        }
        Some(chunks) => {
            assert!(
                in_text && in_vec,
                "{ctx}: Dokument ohne Treffer ({chunks:?})"
            );
            let tag = chunks
                .first()
                .and_then(|c| c.split(' ').next())
                .unwrap_or_else(|| panic!("{ctx}: Dokument ohne Chunks"))
                .to_string();
            let n = if tag == "alt" { 2 } else { 3 };
            assert_eq!(chunks.len(), n, "{ctx}: Teilzustand {chunks:?}");
            assert!(
                chunks.iter().all(|c| c.starts_with(&tag)),
                "{ctx}: gemischte Fassungen {chunks:?}"
            );
            Some(tag)
        }
    }
}

/// Op-Spanne eines Schritts im Probelauf ohne Absturz.
async fn probe_span(with_old: bool) -> (u64, u64) {
    let (vfs, dir) = fresh_vfs(0xC0DE);
    let (engine, col) = open_with(crash_cfg(&vfs, dir.path())).await;
    if with_old {
        col.insert(write("doc", "alt", 2, ExpectedVersion::Absent))
            .await
            .unwrap();
    }
    let base = vfs.op_count();
    col.upsert(write("doc", "neu", 3, ExpectedVersion::Any))
        .await
        .unwrap();
    let total = vfs.op_count();
    drop(col);
    engine.close().await.unwrap();
    (base, total)
}

/// Absturz nach jeder Op eines Schreibvorgangs; `with_old` legt vorher `alt` (2 Chunks) an.
async fn crash_matrix(with_old: bool) {
    let (base, total) = probe_span(with_old).await;
    assert!(total > base, "Probelauf ohne I/O");
    for point in base..=total {
        for policy in POLICIES {
            let ctx = format!("Op {point}/{total} {policy:?} alt={with_old}");
            let (vfs, dir) = fresh_vfs(0xC0DE);
            let (engine, col) = open_with(crash_cfg(&vfs, dir.path())).await;
            if with_old {
                col.insert(write("doc", "alt", 2, ExpectedVersion::Absent))
                    .await
                    .unwrap();
            }
            vfs.crash_after(point);
            let res = col
                .upsert(write("doc", "neu", 3, ExpectedVersion::Any))
                .await;
            drop(col);
            drop(engine);
            let after = vfs.restart(policy);
            let (engine, col) = reopen(&after, dir.path(), &ctx).await;
            let state = assert_whole(&col, "doc", &ctx).await;
            if res.is_ok() {
                assert_eq!(
                    state.as_deref(),
                    Some("neu"),
                    "{ctx}: bestätigter Commit verloren"
                );
            }
            if with_old {
                assert!(state.is_some(), "{ctx}: alte Fassung verloren (A-07)");
            }
            drop(col);
            drop(engine);
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn insert_is_atomic_and_durable_at_every_crash_point() {
    crash_matrix(false).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn upsert_crash_keeps_old_or_new_never_mixed() {
    crash_matrix(true).await;
}

/// `one_fsync_per_document`: Ein Dokument mit mehreren Chunks kostet genau einen
/// Daten-`fsync` (ein Commit = ein WAL-Frame, SPEC §6.9).
#[tokio::test]
async fn one_fsync_per_document() {
    let (vfs, dir) = fresh_vfs(0xF5);
    let (engine, col) = open_with(crash_cfg(&vfs, dir.path())).await;
    // Erster Schreibvorgang kann Segmentdateien anlegen; gemessen wird der zweite.
    col.insert(write("warm", "alt", 1, ExpectedVersion::Absent))
        .await
        .unwrap();
    let before = vfs.last_ops().len();
    col.insert(write("doc", "neu", 8, ExpectedVersion::Absent))
        .await
        .unwrap();
    let syncs = vfs
        .last_ops()
        .iter()
        .skip(before)
        .filter(|op| matches!(op.kind, OpKind::SyncData | OpKind::SyncAll))
        .count();
    assert_eq!(syncs, 1, "fsync je Dokument mit 8 Chunks");
    drop(col);
    engine.close().await.unwrap();
}
