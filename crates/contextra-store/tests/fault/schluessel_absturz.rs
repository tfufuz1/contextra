//! `B-573`, `D-215`: Absturz an jeder Schreibstelle beim Anlegen der Schlüsselregistratur, beim
//! Passphrasenwechsel und bei der ausdrücklichen Übernahme eines v1-Bestands.
//!
//! Danach muss der Store mit genau einer der beiden Passphrasen öffnen, alle quittierten Werte
//! liefern, `keys.hdr` und `MANIFEST` auf derselben Epoche stehen und ein weiterer Wechsel
//! gelingen. Grenze des Modells: wie `fsync_sites`.

use crate::fsync_sites::{Disk, HookVfs, Hooks};
use contextra_ports::{StorageEngine, Vfs};
use contextra_store::{LsmConfig, LsmStorage};
use contextra_testkit::crash_vfs::{CrashPolicy, CrashVfs};
use contextra_types::{ContextraError, DeploymentProfile, TxId};
use std::sync::Arc;

const ALT: &str = "alte-passphrase";
const NEU: &str = "neue-passphrase";
const WERT: &[u8] = b"wert";
/// Politik und Schrittweite: `DropUnsynced` trifft jede Schreibstelle, die beiden anderen
/// jede dritte (Laufzeit).
const POLICIES: [(CrashPolicy, usize); 3] = [
    (CrashPolicy::DropUnsynced, 1),
    (CrashPolicy::KeepAll, 3),
    (CrashPolicy::PartialNamespace, 3),
];
/// Alle Schlüsselschreibstellen liegen davor; danach folgt nur noch der gewöhnliche Schreibweg,
/// den `b528_absturzzyklen` abdeckt.
const DENSE: u64 = 60;

/// Absturzstellen in Operationen nach Beginn: bis [`DENSE`] in `step`, danach jede zehnte.
fn points(step: usize) -> impl Iterator<Item = u64> {
    let sparse = (DENSE..1_000).step_by(10);
    (0..DENSE).step_by(step).chain(sparse)
}

fn secret(s: &str) -> contextra_crypto::SecretString {
    contextra_crypto::SecretString::new(s.to_string())
}

fn config(disk: &Disk, passphrase: &str) -> LsmConfig {
    LsmConfig {
        encryption_passphrase: Some(Arc::new(secret(passphrase))),
        // Kleinste Argon2id-Kosten: Die Schleife öffnet viele hundert Mal.
        profile: Some(DeploymentProfile::Micro),
        ..disk.cfg()
    }
}

/// Ersetzt das Dateisystem durch den Stand `vfs`.
fn mount(disk: &mut Disk, vfs: CrashVfs) {
    disk.vfs = HookVfs {
        inner: vfs,
        hooks: Arc::new(Hooks::default()),
    };
}

/// Absturz: Der bisherige Store schreibt nichts mehr, `policy` bestimmt, was überlebt.
fn crash(disk: &mut Disk, policy: &CrashPolicy) {
    let after = disk.vfs.inner.restart(policy.clone());
    disk.vfs.inner.crash_after(0);
    mount(disk, after);
}

async fn open(disk: &Disk, passphrase: &str) -> Result<LsmStorage, ContextraError> {
    LsmStorage::open(config(disk, passphrase)).await
}

async fn write(store: &LsmStorage, key: &[u8]) -> Result<(), ContextraError> {
    let tx = TxId::new(1);
    store.put(tx, key, WERT).await?;
    store.commit(tx).await
}

async fn assert_value(store: &LsmStorage, key: &[u8], at: &str) {
    let value = store.get(key).await.expect("get");
    assert_eq!(value.as_deref(), Some(WERT), "{at}: {key:?}");
}

fn epochs(disk: &Disk) -> (u64, u64) {
    let word = |name: &str, at: usize| {
        let bytes = disk.vfs.inner.read(&disk.dir().join(name)).expect(name);
        u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap())
    };
    (word("keys.hdr", 32), word("MANIFEST", 112))
}

fn has_v2(disk: &Disk) -> bool {
    let path = disk.dir().join("keys.hdr");
    let bytes = disk.vfs.inner.read(&path).expect("keys.hdr");
    bytes.starts_with(b"CKH2")
}

/// Nach einem Absturz: genau eine Passphrase öffnet, der Bestand ist vollständig und der Store
/// kann weiter wechseln.
async fn assert_recovers(disk: &Disk, keys: &[&[u8]], at: &str) {
    let (store, current) = match open(disk, ALT).await {
        Ok(store) => (store, ALT),
        Err(ContextraError::InvalidInput(_)) => (open(disk, NEU).await.expect(at), NEU),
        Err(e) => panic!("{at}: {e:?}"),
    };
    for key in keys {
        assert_value(&store, key, at).await;
    }
    if has_v2(disk) {
        let (header, manifest) = epochs(disk);
        assert_eq!(header, manifest, "{at}: Epoche nicht verankert");
    }
    // Ein weiterer Wechsel muss gelingen; eine nicht verankerte Rotation davor liefe hier auf
    // „keys.hdr zwei Epochen voraus“ und ließe das Öffnen scheitern.
    let next = if current == ALT { NEU } else { ALT };
    store
        .change_passphrase(secret(current), secret(next))
        .await
        .expect(at);
    store.close().await.expect(at);
    drop(store);
    let store = open(disk, next).await.expect(at);
    for key in keys {
        assert_value(&store, key, at).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn absturz_beim_anlegen_der_registratur() {
    let mut disk = Disk::new();
    let empty = disk.vfs.inner.restart(CrashPolicy::KeepAll);
    for (policy, step) in &POLICIES {
        for n in points(*step) {
            mount(&mut disk, empty.restart(CrashPolicy::KeepAll));
            // Der echte Ordner trägt nur die Sperrdatei; der Inhalt liegt im `CrashVfs`.
            let vfs = disk.vfs.inner.clone();
            vfs.crash_after(vfs.op_count() + n);
            let mut written = false;
            if let Ok(store) = open(&disk, ALT).await {
                written = write(&store, b"a").await.is_ok();
                drop(store);
            }
            let done = !vfs.is_crashed();
            crash(&mut disk, policy);
            let at = format!("Anlegen, Operation {n}, {policy:?}");
            let keys: &[&[u8]] = if written { &[b"a"] } else { &[] };
            assert_recovers(&disk, keys, &at).await;
            if done {
                eprintln!("{at}: letzte Stelle");
                break;
            }
            assert!(n < 980, "{at}: Schleife endet nicht");
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn absturz_beim_passphrasenwechsel() {
    let mut disk = Disk::new();
    let store = open(&disk, ALT).await.expect("anlegen");
    write(&store, b"a").await.expect("write");
    store.force_flush().await.expect("flush");
    write(&store, b"b").await.expect("write");
    store.close().await.expect("close");
    drop(store);
    let filled = disk.vfs.inner.restart(CrashPolicy::KeepAll);

    for (policy, step) in &POLICIES {
        for n in points(*step) {
            mount(&mut disk, filled.restart(CrashPolicy::KeepAll));
            let store = open(&disk, ALT).await.expect("open");
            let vfs = disk.vfs.inner.clone();
            vfs.crash_after(vfs.op_count() + n);
            let changed = store.change_passphrase(secret(ALT), secret(NEU)).await;
            let done = !vfs.is_crashed();
            crash(&mut disk, policy);
            drop(store);
            let at = format!("Wechsel, Operation {n}, {policy:?}");
            if changed.is_ok() {
                assert!(open(&disk, NEU).await.is_ok(), "{at}: quittiert, aber alt");
            }
            assert_recovers(&disk, &[b"a", b"b"], &at).await;
            if done {
                assert!(changed.is_ok(), "{at}: {changed:?}");
                break;
            }
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn absturz_bei_der_uebernahme_eines_v1_bestands() {
    let mut disk = Disk::new();
    contextra_crypto::KeyManager::create(
        &disk.vfs,
        disk.dir(),
        &secret(ALT),
        &contextra_crypto::KdfParams::DEFAULT,
    )
    .expect("keys.hdr v1");
    disk.vfs.sync_dir(disk.dir()).expect("sync");
    let store = open(&disk, ALT).await.expect("Bestand");
    write(&store, b"a").await.expect("write");
    store.force_flush().await.expect("flush");
    write(&store, b"b").await.expect("write");
    store.close().await.expect("close");
    drop(store);
    let filled = disk.vfs.inner.restart(CrashPolicy::KeepAll);

    for (policy, step) in &POLICIES {
        for n in points(*step) {
            mount(&mut disk, filled.restart(CrashPolicy::KeepAll));
            let vfs = disk.vfs.inner.clone();
            vfs.crash_after(vfs.op_count() + n);
            let migrated = LsmStorage::migrate_keys_v1(config(&disk, ALT)).await;
            let done = !vfs.is_crashed();
            crash(&mut disk, policy);
            let at = format!("Übernahme, Operation {n}, {policy:?}");
            if migrated.is_ok() {
                assert!(has_v2(&disk), "{at}: quittiert, aber v1");
            }
            assert_recovers(&disk, &[b"a", b"b"], &at).await;
            if done {
                assert!(migrated.is_ok(), "{at}: {migrated:?}");
                break;
            }
        }
    }
}
