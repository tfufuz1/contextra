//! `B-08` und WAL-`ENOSPC` (`D-176`) deterministisch über `CrashVfs`.
//!
//! Invariante: Header und erste Frames eines Segments entstehen in einem Schreibvorgang nach der
//! Null-Vorabfüllung und werden erst nach `sync` + `sync_dir` bestätigt. Ein bestätigter Frame
//! liegt deshalb nie in einem Segment ohne Header.

use contextra_ports::{CommitOutcome, CommitRequest, StorageEngine, Vfs, VfsOpenOptions};
use contextra_store::io_seam::StoreIo;
use contextra_store::{LsmConfig, LsmStorage, StoreEnv};
use contextra_testkit::crash_vfs::{
    for_each_crash_point, CrashPolicy, CrashSeed, CrashVfs, ErrKind, Scenario,
};
use contextra_types::{ContextraError, TxId};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub(crate) fn cfg(dir: &Path, vfs: &CrashVfs) -> LsmConfig {
    LsmConfig {
        path: dir.to_path_buf(),
        env: StoreEnv::with_io(StoreIo::new(Arc::new(vfs.clone()))),
        ..LsmConfig::default()
    }
}

/// Reales Verzeichnis, weil die Verzeichnissperre am VFS vorbei läuft.
pub(crate) fn neues_vfs(dir: &Path) -> CrashVfs {
    let vfs = CrashVfs::new(CrashSeed(0xB008));
    datenverzeichnis(&vfs, dir).expect("mkdir");
    vfs
}

/// Das Datenverzeichnis besteht schon dauerhaft, wie auf einem realen Host.
pub(crate) fn datenverzeichnis(vfs: &CrashVfs, dir: &Path) -> Result<(), ContextraError> {
    vfs.create_dir_all(dir)?;
    for ancestor in dir.ancestors().skip(1) {
        vfs.sync_dir(ancestor)?;
    }
    Ok(())
}

pub(crate) async fn put(
    s: &LsmStorage,
    tx: u64,
    key: &[u8],
    value: &[u8],
) -> Result<(), ContextraError> {
    let tx = TxId::new(tx);
    s.put(tx, key, value).await?;
    s.commit(tx).await.map(drop)
}

pub(crate) async fn lies(s: &LsmStorage, key: &[u8]) -> Option<Vec<u8>> {
    s.get(key).await.expect("get").map(|b| b.to_vec())
}

fn schreibe(vfs: &CrashVfs, path: &Path, bytes: &[u8]) {
    let file = vfs
        .open(path, &VfsOpenOptions::write_create())
        .expect("create");
    let mut off = 0usize;
    while off < bytes.len() {
        off += file.write_at(&bytes[off..], off as u64).expect("write");
    }
    file.sync_all().expect("sync");
    vfs.sync_dir(path.parent().expect("parent"))
        .expect("sync_dir");
}

pub(crate) fn inhalt(vfs: &CrashVfs, path: &Path) -> Vec<u8> {
    vfs.snapshot_tree().files[path]
        .volatile
        .clone()
        .expect("Datei vorhanden")
}

async fn store_mit_einem_commit(dir: &Path, vfs: &CrashVfs) -> PathBuf {
    let s = LsmStorage::open(cfg(dir, vfs)).await.expect("open");
    put(&s, 1, b"k", b"v").await.expect("commit");
    s.close().await.expect("close");
    dir.join("wal_000002.wal")
}

#[tokio::test]
async fn b08_genulltes_neuestes_segment_jeder_laenge_oeffnet() {
    for len in [0usize, 1, 23, 24, 4096, 1 << 20] {
        let tmp = tempfile::tempdir().expect("tempdir");
        let dir = tmp.path();
        let vfs = neues_vfs(dir);
        let seg = store_mit_einem_commit(dir, &vfs).await;
        schreibe(&vfs, &seg, &vec![0u8; len]);

        let s = LsmStorage::open(cfg(dir, &vfs))
            .await
            .unwrap_or_else(|e| panic!("len {len}: {e:?}"));
        assert_eq!(lies(&s, b"k").await.as_deref(), Some(b"v".as_slice()));
        put(&s, 2, b"n", b"w").await.expect("commit nach Heilung");
        s.close().await.expect("close");

        let nach_neustart = vfs.restart(CrashPolicy::DropUnsynced);
        let s = LsmStorage::open(cfg(dir, &nach_neustart))
            .await
            .unwrap_or_else(|e| panic!("len {len}, zweites Öffnen: {e:?}"));
        assert_eq!(lies(&s, b"n").await.as_deref(), Some(b"w".as_slice()));
    }
}

#[tokio::test]
async fn b08_nicht_null_bytes_ohne_header_bleiben_fail_closed() {
    let mut kurz_mitte = vec![0u8; 23];
    kurz_mitte[11] = 7;
    let mut lang = vec![0u8; 4096];
    lang[0] = b'X';
    for (name, bytes) in [
        ("1 Byte", vec![1u8]),
        ("kurz, Byte in der Mitte", kurz_mitte),
        ("volle Länge, fremde Magic", lang),
    ] {
        let tmp = tempfile::tempdir().expect("tempdir");
        let dir = tmp.path();
        let vfs = neues_vfs(dir);
        let seg = store_mit_einem_commit(dir, &vfs).await;
        schreibe(&vfs, &seg, &bytes);

        let res = LsmStorage::open(cfg(dir, &vfs)).await;
        assert!(
            matches!(res, Err(ContextraError::WalCorruption { .. })),
            "{name}: {:?}",
            res.map(|_| "geöffnet")
        );
        assert_eq!(inhalt(&vfs, &seg), bytes, "{name}: Datei unangetastet");
    }
}

/// Absturz nach jeder mutierenden Operation über zwei Segmente: Jeder bestätigte Commit
/// überlebt, und `open` scheitert nie (Prozessabbruch und Verlust ungesyncter Daten).
#[test]
fn b08_crashpunkte_verlieren_nie_bestaetigte_commits() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path().to_path_buf();
    let acked: Arc<Mutex<Vec<u64>>> = Arc::default();

    let setup_dir = dir.clone();
    let setup_acked = Arc::clone(&acked);
    let report = for_each_crash_point(
        move |vfs| {
            let (dir, vfs, acked) = (setup_dir.clone(), vfs.clone(), Arc::clone(&setup_acked));
            acked.lock().expect("lock").clear();
            Scenario::new(move || {
                let rt = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .map_err(|e| e.to_string())?;
                rt.block_on(async {
                    datenverzeichnis(&vfs, &dir).map_err(|e| e.to_string())?;
                    let s = LsmStorage::open(cfg(&dir, &vfs))
                        .await
                        .map_err(|e| e.to_string())?;
                    for i in 1..=4u64 {
                        put(&s, i, format!("k{i}").as_bytes(), b"v")
                            .await
                            .map_err(|e| e.to_string())?;
                        acked.lock().expect("lock").push(i);
                        if i % 2 == 0 {
                            // Rotiert das WAL: Der nächste Commit legt ein neues Segment an.
                            s.flush().await.map_err(|e| e.to_string())?;
                        }
                    }
                    Ok(())
                })
            })
        },
        &[
            CrashPolicy::KeepAll,
            CrashPolicy::DropUnsynced,
            CrashPolicy::TornTail { sector: 1 },
            CrashPolicy::TornTail { sector: 512 },
            CrashPolicy::PartialNamespace,
        ],
        |vfs, _point| {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|e| e.to_string())?;
            rt.block_on(async {
                datenverzeichnis(vfs, &dir).map_err(|e| e.to_string())?;
                let s = LsmStorage::open(cfg(&dir, vfs))
                    .await
                    .map_err(|e| format!("open: {e:?}"))?;
                let bestaetigt = acked.lock().expect("lock").clone();
                for i in &bestaetigt {
                    let got = lies(&s, format!("k{i}").as_bytes()).await;
                    if got.as_deref() != Some(b"v".as_slice()) {
                        return Err(format!("bestätigter Commit {i} fehlt: {got:?}"));
                    }
                }
                Ok(())
            })
        },
    )
    .unwrap_or_else(|f| panic!("{f}"));
    assert!(report.total_ops > 10 && !report.sampled, "{report:?}");
}

/// Ist-Verhalten nach `SPEC R-10`/`D-176`: `ENOSPC` beim WAL-Anhang vergiftet den Store (bis
/// `RESERVE` gebaut ist). Nichts Bestätigtes geht verloren, nach Platzgewinn öffnet er wieder.
async fn enospc_beim_wal(value: Vec<u8>, erfolgreiche_writes: u64) {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();
    let vfs = neues_vfs(dir);
    let s = LsmStorage::open(cfg(dir, &vfs)).await.expect("open");
    put(&s, 1, b"k", b"v").await.expect("commit");
    let seg = dir.join("wal_000001.wal");
    assert!(vfs.snapshot_tree().files.contains_key(&seg));
    vfs.fail_write(&seg, erfolgreiche_writes, ErrKind::NoSpace);

    let outcome = s
        .submit_commit(CommitRequest::SubmitBatch {
            ops: vec![contextra_ports::StagedOp::KvPut {
                key: b"voll".to_vec().into(),
                value: value.into(),
            }],
        })
        .await;
    assert!(
        matches!(outcome, CommitOutcome::DurabilityOutcomeUnknown { .. }),
        "{outcome:?}"
    );
    assert!(s.is_poisoned());
    assert_eq!(lies(&s, b"k").await.as_deref(), Some(b"v".as_slice()));
    assert_eq!(lies(&s, b"voll").await, None);
    drop(s);

    let mit_platz = vfs.restart(CrashPolicy::KeepAll);
    let s = LsmStorage::open(cfg(dir, &mit_platz))
        .await
        .expect("reopen nach Platzgewinn");
    assert_eq!(lies(&s, b"k").await.as_deref(), Some(b"v".as_slice()));
    assert_eq!(lies(&s, b"voll").await, None);
    put(&s, 3, b"neu", b"w").await.expect("commit nach reopen");
}

#[tokio::test]
async fn enospc_beim_anhang_im_vorgefuellten_bereich() {
    enospc_beim_wal(b"klein".to_vec(), 0).await;
}

/// Wachstum über die Vorabfüllung: Der erste Null-Block gelingt, der zweite nicht.
#[tokio::test]
async fn enospc_beim_wachstum_des_segments() {
    enospc_beim_wal(vec![0x5A; 3 << 20], 1).await;
}

/// `B-526`: `Buffered` synct nicht je Commit. Ein abgelöstes Segment muss trotzdem vor dem
/// ersten Frame des Nachfolgers dauerhaft sein, sonst kann ein Stromausfall Segment N zerreißen
/// und N+1 erhalten. Die Lücke zwischen den Segmenten macht den Store unlesbar.
#[tokio::test]
async fn b526_buffered_rotation_macht_das_abgeloeste_segment_dauerhaft() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();
    let vfs = neues_vfs(dir);
    let config = |vfs: &CrashVfs| LsmConfig {
        durability_mode: contextra_store::lsm::DurabilityMode::Buffered,
        memtable_size_limit: 256 * 1024,
        ..cfg(dir, vfs)
    };
    // Zählt nur Segmente mit geschriebenem Kopf. Das Pre-Warming (`B-544`) legt das nächste
    // Segment schon bei halber Füllung vorab an (nur Nullen); das ist noch keine Rotation.
    let segmente = || {
        vfs.snapshot_tree()
            .files
            .iter()
            .filter(|(p, _)| p.extension().is_some_and(|e| e == "wal"))
            .filter(|(_, f)| {
                f.volatile
                    .as_deref()
                    .is_some_and(|b| b.starts_with(contextra_store::wal::mfw5::MFW5_MAGIC))
            })
            .count()
    };
    let s = LsmStorage::open(config(&vfs)).await.expect("open");
    // Viele winzige Commits direkt an der Pipeline: Der Frame-Overhead füllt das Segment, lange
    // bevor die Memtable ihr Limit erreicht. Ein Flush machte die Daten ohne WAL dauerhaft.
    let mut commits = 0u32;
    let vorher = segmente();
    while segmente() < vorher.max(1) + 1 {
        assert!(commits < 6000, "Vorbedingung: keine Rotation");
        let outcome = s
            .submit_commit(CommitRequest::SubmitBatch {
                ops: vec![contextra_ports::StagedOp::KvPut {
                    key: commits.to_be_bytes().to_vec().into(),
                    value: b"w".to_vec().into(),
                }],
            })
            .await;
        assert!(
            matches!(outcome, CommitOutcome::Committed(_)),
            "{outcome:?}"
        );
        commits += 1;
    }
    assert!(commits > 2, "Vorbedingung: Segment trägt mehrere Frames");

    let nach_stromausfall = vfs.restart(CrashPolicy::DropUnsynced);
    drop(s);
    let s = LsmStorage::open(config(&nach_stromausfall))
        .await
        .expect("öffnen nach Stromausfall");
    // Alles vor dem Commit, der die Rotation auslöste, liegt im abgelösten Segment.
    for i in 0..commits - 1 {
        assert!(
            lies(&s, &i.to_be_bytes()).await.is_some(),
            "Commit {i} von {commits} fehlt"
        );
    }
}

/// WAL-Replay mit Zwischen-Flushes (`T-APPLY-1`): Absturz an jeder schreibenden Operation des
/// Öffnens, danach Öffnen mit gleicher und geänderter Flush-Schwelle. Der Zähler der
/// SST-Namen beginnt je Öffnen neu; kein bestätigter Wert darf dadurch ersetzt werden.
#[tokio::test]
async fn crash_waehrend_replay_spill_verliert_nichts() {
    const COMMITS: u64 = 48;
    let wert = |i: u64| vec![u8::try_from(i % 251).unwrap(); 16 * 1024];
    let knapp = |dir: &Path, vfs: &CrashVfs, max_ram_mb: u64| LsmConfig {
        max_ram_mb,
        ..cfg(dir, vfs)
    };
    let vorbereiten = || async {
        let tmp = tempfile::tempdir().expect("tempdir");
        let vfs = neues_vfs(tmp.path());
        let s = LsmStorage::open(cfg(tmp.path(), &vfs)).await.expect("open");
        for i in 1..=COMMITS {
            put(&s, i, format!("k{i:03}").as_bytes(), &wert(i))
                .await
                .expect("commit");
        }
        drop(s); // ohne close: alles liegt nur im WAL
        (tmp, vfs)
    };

    let (tmp, vfs) = vorbereiten().await;
    let base = vfs.op_count();
    let s = LsmStorage::open(knapp(tmp.path(), &vfs, 1))
        .await
        .expect("Replay");
    let ende = vfs.op_count();
    assert!(std::fs::read_dir(tmp.path()).is_ok() && s.open_report().frames_replayed == COMMITS);
    let spills = vfs
        .list_dir(tmp.path())
        .expect("list")
        .iter()
        .filter(|n| n.ends_with(".sst"))
        .count();
    assert!(
        spills >= 2,
        "Vorbedingung: mehrere Zwischen-Flushes ({spills})"
    );
    drop(s);

    for point in base..ende {
        for zweites_budget in [1u64, 2] {
            let (tmp, vfs) = vorbereiten().await;
            vfs.crash_after(point);
            drop(LsmStorage::open(knapp(tmp.path(), &vfs, 1)).await);
            let nach = vfs.restart(CrashPolicy::DropUnsynced);
            for lauf in 0..2 {
                let s = LsmStorage::open(knapp(tmp.path(), &nach, zweites_budget))
                    .await
                    .unwrap_or_else(|e| panic!("Op {point}, {zweites_budget} MiB, {lauf}: {e:?}"));
                for i in 1..=COMMITS {
                    assert_eq!(
                        lies(&s, format!("k{i:03}").as_bytes()).await,
                        Some(wert(i)),
                        "Op {point}, {zweites_budget} MiB, Lauf {lauf}: k{i:03}"
                    );
                }
                s.close().await.expect("close");
            }
        }
    }
}
