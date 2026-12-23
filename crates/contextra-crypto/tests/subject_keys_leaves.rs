//! `B-307` (`D-221`): Blattdateien `keys/subjects-{nr:04x}.kdb`.
//!
//! Eigenes Testbinary: Volle Tabellen belegen einen großen Teil der Tresor-Obergrenze, die je
//! Prozess gilt. Aus demselben Grund laufen die Tests hier nacheinander.
#![cfg(not(loom))]
#![allow(clippy::expect_used, clippy::indexing_slicing)]

use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use contextra_crypto::{
    CryptoError, KdfParams, KeyContext, KeyKind, RecordContext, SecretString, SubjectKeyStore,
};
use contextra_ports::Vfs;
use contextra_testkit::crash_vfs::{
    for_each_crash_point, CrashPolicy, CrashSeed, CrashVfs, Scenario,
};
use contextra_types::{ContextraError, DeploymentProfile};

const SLOT: usize = 65_536;
/// 512 Einträge der Wurzel ohne Store-DEK und Signatur-Seed.
const ROOT_DEKS: u32 = 510;
const LEAF_DEKS: u32 = 1_021;
/// Zwei Einträge im zweiten Blatt.
const ALL_DEKS: u32 = ROOT_DEKS + LEAF_DEKS + 2;
const IN_ROOT: u32 = 5;
const IN_LEAF_0: u32 = ROOT_DEKS + 7;
const IN_LEAF_1: u32 = ROOT_DEKS + LEAF_DEKS;
const ROOT: &str = "keys/subjects.kdb";
const LEAF_0: &str = "keys/subjects-0000.kdb";
const LEAF_1: &str = "keys/subjects-0001.kdb";

fn alone() -> MutexGuard<'static, ()> {
    static ALONE: Mutex<()> = Mutex::new(());
    ALONE.lock().unwrap_or_else(PoisonError::into_inner)
}

fn dir() -> &'static Path {
    Path::new("/store")
}

fn text<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

fn ctx() -> KeyContext {
    KeyContext {
        store_id: [0x5A; 16],
        boot_epoch: 1,
        profile: DeploymentProfile::Standard,
    }
}

fn pw() -> SecretString {
    SecretString::new("p".to_owned())
}

fn id(n: u32) -> [u8; 16] {
    (u128::from(n) + 1).to_be_bytes()
}

fn read(vfs: &CrashVfs, name: &str) -> Vec<u8> {
    vfs.read(&dir().join(name)).expect("Datei")
}

fn manifest_epoch(vfs: &CrashVfs) -> u64 {
    match vfs.read(&dir().join("MANIFEST")) {
        Ok(bytes) => bytes.try_into().map_or(0, u64::from_le_bytes),
        Err(_) => 0,
    }
}

fn write_manifest(vfs: &CrashVfs, epoch: u64) -> Result<(), ContextraError> {
    vfs.write_atomic(&dir().join("MANIFEST"), &epoch.to_le_bytes())
}

fn anchor(vfs: &CrashVfs, store: &mut SubjectKeyStore) -> Result<(), String> {
    if let Some(rotation) = store.pending_rotation() {
        rotation
            .manifest_written(|epoch| write_manifest(vfs, epoch))
            .map_err(text)?
            .overwrite_previous()
            .map_err(text)?;
    }
    Ok(())
}

fn open(vfs: &CrashVfs) -> Result<SubjectKeyStore, CryptoError> {
    SubjectKeyStore::open(
        Arc::new(vfs.clone()),
        dir(),
        ctx(),
        &pw(),
        manifest_epoch(vfs),
    )
}

fn record() -> RecordContext<'static> {
    RecordContext {
        subject_id_hash: [1; 16],
        record_kind: 1,
        logical_key: b"doc",
    }
}

fn seal(store: &SubjectKeyStore, n: u32) -> Vec<u8> {
    let dek = store.find(KeyKind::Subject, &id(n)).expect("DEK");
    store
        .with_cipher(dek, |c| c.seal(&record(), b"klartext"))
        .expect("seal")
}

fn readable(store: &SubjectKeyStore, n: u32, envelope: &[u8]) -> bool {
    store.find(KeyKind::Subject, &id(n)).is_some_and(|dek| {
        store
            .with_cipher(dek, |c| c.open(&record(), envelope))
            .is_ok_and(|p| p == b"klartext")
    })
}

/// Dateien eines Stores nebst je einem Umschlag aus Wurzel und Blättern.
struct Image {
    files: Vec<(String, Vec<u8>)>,
    envelopes: Vec<(u32, Vec<u8>)>,
}

impl Image {
    fn take(vfs: &CrashVfs, store: &SubjectKeyStore, sealed: &[u32]) -> Self {
        let mut files = Vec::new();
        for name in ["keys.hdr", ROOT, LEAF_0, LEAF_1, "MANIFEST"] {
            if vfs.exists(&dir().join(name)).expect("exists") {
                files.push((name.to_owned(), read(vfs, name)));
            }
        }
        Self {
            files,
            envelopes: sealed.iter().map(|&n| (n, seal(store, n))).collect(),
        }
    }

    /// Legt die Dateien dauerhaft an; `bereit` steht erst danach.
    fn install(&self, vfs: &CrashVfs) -> Result<(), String> {
        vfs.create_dir_all(&dir().join("keys")).map_err(text)?;
        vfs.sync_dir(Path::new("/")).map_err(text)?;
        for (name, bytes) in &self.files {
            vfs.write_atomic(&dir().join(name), bytes).map_err(text)?;
        }
        vfs.write_atomic(&dir().join("bereit"), b"").map_err(text)
    }

    fn mounted(&self, seed: u64) -> CrashVfs {
        let vfs = CrashVfs::new(CrashSeed(seed));
        self.install(&vfs).expect("Abbild");
        vfs
    }

    fn all_readable_except(&self, store: &SubjectKeyStore, gone: Option<u32>) -> bool {
        self.envelopes
            .iter()
            .all(|(n, envelope)| readable(store, *n, envelope) == (Some(*n) != gone))
    }
}

struct Images {
    /// Wurzel mit genau 512 Einträgen, noch ohne Blatt.
    root_full: Image,
    /// Volle Wurzel, volles erstes Blatt, zwei Einträge im zweiten.
    two_leaves: Image,
}

/// Rund 1.500 Einträge anzulegen dauert; alle Tests teilen sich das Ergebnis.
fn images() -> &'static Images {
    static IMAGES: OnceLock<Images> = OnceLock::new();
    IMAGES.get_or_init(|| {
        let vfs = CrashVfs::new(CrashSeed(1));
        vfs.create_dir_all(dir()).expect("Verzeichnis");
        let mut store = SubjectKeyStore::create(
            Arc::new(vfs.clone()),
            dir(),
            ctx(),
            &pw(),
            &KdfParams::MICRO,
            None,
        )
        .expect("create");
        anchor(&vfs, &mut store).expect("MANIFEST");
        for n in 0..ROOT_DEKS {
            store.ensure_key(KeyKind::Subject, &id(n)).expect("Wurzel");
        }
        let root_full = Image::take(&vfs, &store, &[IN_ROOT]);
        for n in ROOT_DEKS..ALL_DEKS {
            store.ensure_key(KeyKind::Subject, &id(n)).expect("Blatt");
        }
        let two_leaves = Image::take(&vfs, &store, &[IN_ROOT, IN_LEAF_0, IN_LEAF_1]);
        Images {
            root_full,
            two_leaves,
        }
    })
}

fn policies() -> [CrashPolicy; 4] {
    [
        CrashPolicy::DropUnsynced,
        CrashPolicy::TornTail { sector: 512 },
        CrashPolicy::ReorderSectors { sector: 512 },
        CrashPolicy::KeepAll,
    ]
}

/// Nach dem Verankern hat jede referenzierte Datei genau einen genullten Platz.
fn check_zeroed(vfs: &CrashVfs, names: &[&str]) -> Result<(), String> {
    for name in names {
        let bytes = vfs.read(&dir().join(name)).map_err(text)?;
        let zero = bytes
            .chunks(SLOT)
            .filter(|slot| slot.iter().all(|&b| b == 0))
            .count();
        if zero != 1 {
            return Err(format!("{name}: {zero} genullte Plätze"));
        }
    }
    Ok(())
}

/// Führt `change` an jedem Absturzpunkt aus. `check` bekommt den geöffneten Stand und meldet, ob er
/// der neue ist; danach wird verankert, neu geöffnet und derselbe Stand verlangt.
fn crash_loop(
    image: &'static Image,
    change: fn(&CrashVfs, &mut SubjectKeyStore) -> Result<(), String>,
    check: fn(&CrashVfs, &SubjectKeyStore) -> Result<bool, String>,
) {
    let seen = Mutex::new([false; 2]);
    let report = for_each_crash_point(
        |v| {
            let v = v.clone();
            Scenario::new(move || {
                image.install(&v)?;
                let mut store = open(&v).map_err(text)?;
                change(&v, &mut store)
            })
        },
        &policies(),
        |r, point| {
            if !r.exists(&dir().join("bereit")).map_err(text)? {
                return Ok(());
            }
            let at = |e: String| format!("{e} (n={})", point.n);
            let mut store = open(r).map_err(text).map_err(at)?;
            let new = check(r, &store).map_err(at)?;
            seen.lock().unwrap_or_else(PoisonError::into_inner)[usize::from(new)] = true;
            anchor(r, &mut store).map_err(at)?;
            drop(store);
            let store = open(r).map_err(text).map_err(at)?;
            if check(r, &store).map_err(at)? != new {
                return Err(at("Stand wechselt beim erneuten Öffnen".into()));
            }
            Ok(())
        },
    )
    .expect("Absturzschleife");
    assert!(!report.sampled);
    assert_eq!(
        *seen.lock().unwrap_or_else(PoisonError::into_inner),
        [true; 2],
        "alter und neuer Stand müssen beide vorkommen"
    );
}

#[test]
fn eintrag_513_landet_in_einem_blatt_und_alle_bleiben_auffindbar() {
    let _alone = alone();
    let vfs = images().root_full.mounted(2);
    let mut store = open(&vfs).expect("open");
    assert!(!vfs.exists(&dir().join(LEAF_0)).expect("exists"));
    let dek = store
        .ensure_key(KeyKind::Subject, &id(ROOT_DEKS))
        .expect("DEK");
    assert_eq!(read(&vfs, LEAF_0).len(), 2 * SLOT);
    let envelope = seal(&store, ROOT_DEKS);
    drop(store);
    let store = open(&vfs).expect("open");
    assert_eq!(store.find(KeyKind::Subject, &id(ROOT_DEKS)), Some(dek));
    assert!(readable(&store, ROOT_DEKS, &envelope));
    drop(store);

    let vfs = images().two_leaves.mounted(3);
    let store = open(&vfs).expect("open");
    assert!((0..ALL_DEKS).all(|n| store.find(KeyKind::Subject, &id(n)).is_some()));
    assert!(images().two_leaves.all_readable_except(&store, None));
}

#[test]
fn widerruf_in_einem_blatt_laesst_andere_blaetter_unberuehrt_und_der_platz_wird_neu_belegt() {
    let _alone = alone();
    let image = &images().two_leaves;
    let vfs = image.mounted(4);
    let mut store = open(&vfs).expect("open");
    let (leaf_0, leaf_1) = (read(&vfs, LEAF_0), read(&vfs, LEAF_1));
    let dek = store
        .find(KeyKind::Subject, &id(IN_LEAF_0))
        .expect("DEK im Blatt");
    let _ = store
        .revoke(KeyKind::Subject, &id(IN_LEAF_0))
        .expect("revoke");
    anchor(&vfs, &mut store).expect("anchor");
    assert_eq!(read(&vfs, LEAF_1), leaf_1);
    assert_ne!(read(&vfs, LEAF_0), leaf_0);
    check_zeroed(&vfs, &[ROOT, LEAF_0, LEAF_1]).expect("genullt");
    assert!(store.with_cipher(dek, |_| Ok(())).is_err());
    assert!(image.all_readable_except(&store, Some(IN_LEAF_0)));

    // Der frei gewordene Platz liegt im ersten Blatt.
    store
        .ensure_key(KeyKind::Document, &id(0))
        .expect("Dokument-DEK");
    assert_eq!(read(&vfs, LEAF_1), leaf_1);
    drop(store);

    // Eine alte Kopie des Blatts passt zu keinem KEK der Wurzel.
    vfs.write_atomic(&dir().join(LEAF_0), &leaf_0)
        .expect("zurückspielen");
    assert!(matches!(open(&vfs), Err(CryptoError::IntegrityViolation)));
}

#[test]
fn geleertes_blatt_bleibt_gueltig() {
    let _alone = alone();
    let vfs = images().root_full.mounted(5);
    let mut store = open(&vfs).expect("open");
    store
        .ensure_key(KeyKind::Subject, &id(ROOT_DEKS))
        .expect("DEK");
    let _ = store
        .revoke(KeyKind::Subject, &id(ROOT_DEKS))
        .expect("revoke");
    anchor(&vfs, &mut store).expect("anchor");
    drop(store);
    let mut store = open(&vfs).expect("open");
    assert!(store.find(KeyKind::Subject, &id(ROOT_DEKS)).is_none());
    store
        .ensure_key(KeyKind::Subject, &id(ROOT_DEKS))
        .expect("wieder belegt");
    assert!(!vfs.exists(&dir().join(LEAF_1)).expect("exists"));
}

#[test]
fn absturz_nach_jedem_schritt_eines_widerrufs_im_blatt() {
    let _alone = alone();
    crash_loop(
        &images().two_leaves,
        |v, store| {
            let _ = store
                .revoke(KeyKind::Subject, &id(IN_LEAF_0))
                .map_err(text)?;
            anchor(v, store)
        },
        |r, store| {
            let gone = store.find(KeyKind::Subject, &id(IN_LEAF_0)).is_none();
            if gone != (store.epoch_kek_id() == 2) {
                return Err("Blatt und Epoche passen nicht zusammen".into());
            }
            let complete = (0..ALL_DEKS).all(|n| {
                store.find(KeyKind::Subject, &id(n)).is_some() != (gone && n == IN_LEAF_0)
            });
            if !complete
                || !images()
                    .two_leaves
                    .all_readable_except(store, gone.then_some(IN_LEAF_0))
            {
                return Err("weder alter noch neuer Stand".into());
            }
            if manifest_epoch(r) == store.epoch_kek_id() {
                check_zeroed(r, &[ROOT, LEAF_0, LEAF_1])?;
            }
            Ok(gone)
        },
    );
}

#[test]
fn absturz_beim_ergaenzen_eines_blatts() {
    let _alone = alone();
    crash_loop(
        &images().two_leaves,
        |_, store| {
            store
                .ensure_key(KeyKind::Hold, &id(0))
                .map(drop)
                .map_err(text)
        },
        |r, store| {
            if !images().two_leaves.all_readable_except(store, None) {
                return Err("vorhandener Eintrag verloren".into());
            }
            check_zeroed(r, &[ROOT, LEAF_0, LEAF_1])?;
            Ok(store.find(KeyKind::Hold, &id(0)).is_some())
        },
    );
}

#[test]
fn absturz_beim_anlegen_des_ersten_blatts() {
    let _alone = alone();
    crash_loop(
        &images().root_full,
        |_, store| {
            store
                .ensure_key(KeyKind::Subject, &id(ROOT_DEKS))
                .map(drop)
                .map_err(text)
        },
        |r, store| {
            if !images().root_full.all_readable_except(store, None) {
                return Err("vorhandener Eintrag verloren".into());
            }
            let new = store.find(KeyKind::Subject, &id(ROOT_DEKS)).is_some();
            check_zeroed(r, if new { &[ROOT, LEAF_0] } else { &[ROOT] })?;
            Ok(new)
        },
    );
}

#[test]
fn unbekanntes_flag_wird_in_wurzel_und_blatt_abgelehnt() {
    let _alone = alone();
    for name in [ROOT, LEAF_1] {
        let vfs = images().two_leaves.mounted(6);
        let mut bytes = read(&vfs, name);
        let start = if bytes[..8] == *b"CTXKDB01" { 0 } else { SLOT };
        bytes[start + 13] |= 0x08;
        let hash = blake3::hash(&bytes[start..start + 65_504]);
        bytes[start + 65_504..start + SLOT].copy_from_slice(hash.as_bytes());
        vfs.write_atomic(&dir().join(name), &bytes)
            .expect("schreiben");
        assert!(
            matches!(
                open(&vfs),
                Err(CryptoError::Storage(
                    ContextraError::UnsupportedStoreVersion { .. }
                ))
            ),
            "{name}"
        );
    }
}

#[test]
fn vernichtung_erfasst_blaetter_und_laesst_sich_fortsetzen() {
    let _alone = alone();
    let vfs = images().two_leaves.mounted(7);
    let temp = dir().join("keys/.subjects-0002.kdb.1.1.tmp");
    vfs.write_atomic(&temp, b"rest").expect("Temp-Datei");
    // Eine frühere Vernichtung kam nur bis `keys.hdr`: Öffnen geht nicht mehr, Vernichten schon.
    vfs.remove_file(&dir().join("keys.hdr")).expect("entfernen");
    assert!(open(&vfs).is_err());
    SubjectKeyStore::wipe_medium(&vfs, dir()).expect("wipe");
    assert!(vfs
        .list_dir(&dir().join("keys"))
        .expect("Verzeichnis")
        .is_empty());
    SubjectKeyStore::wipe_medium(&vfs, dir()).expect("wiederholbar");
}
