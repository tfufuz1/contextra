//! `STO-004`: Absturz an **jeder** mutierenden Dateisystemoperation eines Commits (`B-914`).
//!
//! Das Dateisystem ist ein [`CrashVfs`], das der Speicher selbst benutzt. Nach dem Neustart
//! muss der Store öffnen, eine Transaktion ganz oder gar nicht enthalten, jede bestätigte
//! Transaktion behalten und nie eine unbestätigte, nicht committete zeigen.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use contextra_ports::{StorageEngine, Vfs};
use contextra_store::{LsmConfig, LsmStorage, StoreEnv, StoreIo};
use contextra_testkit::crash_vfs::{CrashPolicy, CrashSeed, CrashVfs, ErrKind};
use contextra_types::{DurabilityMode, Result, TxId};

const POLICIES: [CrashPolicy; 5] = [
    CrashPolicy::DropUnsynced,
    CrashPolicy::TornTail { sector: 1 },
    CrashPolicy::TornTail { sector: 512 },
    CrashPolicy::PartialNamespace,
    CrashPolicy::KeepAll,
];

fn config(vfs: Arc<dyn Vfs>, dir: &Path) -> LsmConfig {
    LsmConfig {
        path: dir.to_path_buf(),
        env: StoreEnv::with_io(StoreIo::new(vfs)),
        durability_mode: DurabilityMode::Synced,
        ..Default::default()
    }
}

fn prepared_disk(dir: &Path) -> CrashVfs {
    let disk = CrashVfs::new(CrashSeed(0x0914));
    disk.create_dir_all(dir).expect("create dir");
    disk.sync_dir(Path::new("/")).expect("sync root");
    disk
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
}

async fn put_both(store: &LsmStorage, tx: TxId) -> Result<()> {
    store.put(tx, b"key1", b"val1").await?;
    store.put(tx, b"key2", b"val2").await
}

/// Was der erste Lauf erreicht hat.
#[derive(Default)]
struct Reached {
    /// `commit` von `tx1` hat `Ok` gemeldet.
    acked: bool,
}

async fn script(disk: &CrashVfs, dir: &Path, reached: &mut Reached) -> Result<()> {
    let store = LsmStorage::open(config(Arc::new(disk.clone()), dir)).await?;
    put_both(&store, TxId::new(1)).await?;
    store.commit(TxId::new(1)).await?;
    reached.acked = true;
    // Bleibt offen: darf nach keinem Absturz sichtbar werden.
    store.put(TxId::new(2), b"key3", b"val3").await?;
    store.flush().await?;
    Ok(())
}

/// Öffnet den überlebenden Stand und prüft Atomarität, Dauerhaftigkeit und Isolation.
async fn verify(disk: CrashVfs, dir: &Path, acked: bool) -> std::result::Result<(), String> {
    let store = LsmStorage::open(config(Arc::new(disk), dir))
        .await
        .map_err(|e| format!("Öffnen nach Absturz: {e}"))?;
    let k1 = store.get(b"key1").await.map_err(|e| format!("get: {e}"))?;
    let k2 = store.get(b"key2").await.map_err(|e| format!("get: {e}"))?;
    let k3 = store.get(b"key3").await.map_err(|e| format!("get: {e}"))?;
    store.close().await.map_err(|e| format!("close: {e}"))?;
    match (k1.as_deref(), k2.as_deref()) {
        (Some(b"val1"), Some(b"val2")) => {}
        (None, None) if !acked => {}
        (a, b) => return Err(format!("acked={acked}, key1={a:?}, key2={b:?}")),
    }
    match k3 {
        None => Ok(()),
        Some(v) => Err(format!("uncommitteter key3 sichtbar: {v:?}")),
    }
}

#[test]
fn absturz_an_jeder_operation_erhaelt_atomaritaet() {
    let real = tempfile::tempdir().expect("tempdir");
    let dir: PathBuf = real.path().to_path_buf();

    // Probelauf ohne Absturz: liefert die Zahl der Operationen.
    let probe = prepared_disk(&dir);
    let mut reached = Reached::default();
    runtime()
        .block_on(script(&probe, &dir, &mut reached))
        .expect("Probelauf");
    let ops = probe.op_count();
    assert!(reached.acked && ops > 10, "Skript schreibt kaum: {ops}");

    let mut unacked = 0;
    let mut acked = 0;
    for at in 0..=ops {
        for policy in &POLICIES {
            let disk = prepared_disk(&dir);
            disk.crash_after(at);
            let mut reached = Reached::default();
            let rt = runtime();
            let outcome = rt.block_on(script(&disk, &dir, &mut reached));
            drop(rt);
            if let Err(e) = outcome {
                assert!(
                    disk.is_crashed(),
                    "crash_after {at}: Fehler ohne Absturz: {e}"
                );
            }
            if reached.acked {
                acked += 1;
            } else {
                unacked += 1;
            }
            disk.crash_after(0);
            runtime()
                .block_on(verify(disk.restart(policy.clone()), &dir, reached.acked))
                .unwrap_or_else(|e| panic!("crash_after {at} {policy:?}: {e}"));
        }
    }
    // Sonst läge der Commit vor oder hinter allen Absturzstellen und nichts wäre geprüft.
    assert!(acked > 0 && unacked > 0, "acked={acked} unacked={unacked}");
}

#[test]
fn fsync_fehler_beim_commit_meldet_keinen_erfolg() {
    let real = tempfile::tempdir().expect("tempdir");
    let dir: PathBuf = real.path().to_path_buf();
    let disk = prepared_disk(&dir);

    runtime().block_on(async {
        let store = LsmStorage::open(config(Arc::new(disk.clone()), &dir))
            .await
            .expect("open");
        put_both(&store, TxId::new(1)).await.expect("put");
        disk.fail_sync(&dir, 0, ErrKind::Io);
        store
            .commit(TxId::new(1))
            .await
            .expect_err("commit ohne dauerhaften fsync darf nicht Ok melden");
    });

    // Nach dem Neustart: ganz oder gar nicht, nie halb.
    for policy in &POLICIES {
        runtime()
            .block_on(verify(disk.restart(policy.clone()), &dir, false))
            .unwrap_or_else(|e| panic!("{policy:?}: {e}"));
    }
}
