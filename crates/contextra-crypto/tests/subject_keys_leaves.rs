//! `B-307` (`D-221`): Blattdateien `keys/subjects-{nr:04x}.kdb`.
//!
//! Eigenes Testbinary: Volle Tabellen belegen einen großen Teil der Tresor-Obergrenze, die je
//! Prozess gilt. Aus demselben Grund laufen die Tests hier nacheinander.
#![cfg(not(loom))]
#![allow(clippy::expect_used, clippy::indexing_slicing)]

use std::collections::BTreeMap;
use std::num::NonZeroU32;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use contextra_crypto::{
    CryptoError, KdfParams, KeyContext, KeyKind, RecordContext, SecretString, SubjectKeyStore,
};
use contextra_ports::{Vfs, VfsFile, VfsOpenOptions};
use contextra_testkit::crash_vfs::{
    for_each_crash_point, CrashPolicy, CrashSeed, CrashVfs, OpKind, Scenario,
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

// --- `B-308`: Sammelanlage, Obergrenze, Sammelöffnen ---

const LEAF_2: &str = "keys/subjects-0002.kdb";

/// Sync-Aufrufe seit Position `from` des Protokolls; `write_atomic` synchronisiert Datei und
/// Verzeichnis.
fn syncs(vfs: &CrashVfs, from: usize) -> usize {
    vfs.last_ops()[from..]
        .iter()
        .map(|op| match op.kind {
            OpKind::SyncData | OpKind::SyncAll | OpKind::SyncDir => 1,
            OpKind::WriteAtomic => 2,
            _ => 0,
        })
        .sum()
}

fn new_ids(count: u32) -> Vec<[u8; 16]> {
    (0..count).map(id).collect()
}

/// `(einzeln, gesammelt)` für 64 neue Dokument-DEKs auf dem Stand, den `vorbereiten` herstellt.
fn sync_count(image: &Image, prepare: fn(&CrashVfs, &mut SubjectKeyStore)) -> (usize, usize) {
    let measure = |seed, batch: bool| {
        let vfs = image.mounted(seed);
        let mut store = open(&vfs).expect("open");
        prepare(&vfs, &mut store);
        let ids = new_ids(64);
        let from = vfs.last_ops().len();
        let deks: Vec<_> = if batch {
            store.ensure_keys(KeyKind::Document, &ids).expect("Sammel")
        } else {
            ids.iter()
                .map(|i| store.ensure_key(KeyKind::Document, i).expect("einzeln"))
                .collect()
        };
        let count = syncs(&vfs, from);
        drop(store);
        let store = open(&vfs).expect("open");
        for (i, dek) in ids.iter().zip(deks) {
            assert_eq!(store.find(KeyKind::Document, i), Some(dek));
        }
        count
    };
    (measure(20, false), measure(21, true))
}

#[test]
#[allow(clippy::print_stderr)]
fn sammelanlage_von_64_deks_braucht_zwei_k_plus_zwei_syncs() {
    let _alone = alone();
    let fresh = CrashVfs::new(CrashSeed(22));
    fresh.create_dir_all(dir()).expect("Verzeichnis");
    let mut store = SubjectKeyStore::create(
        Arc::new(fresh.clone()),
        dir(),
        ctx(),
        &pw(),
        &KdfParams::MICRO,
        None,
    )
    .expect("create");
    anchor(&fresh, &mut store).expect("MANIFEST");
    let empty = Image::take(&fresh, &store, &[]);

    let root = sync_count(&empty, |_, _| {});
    let one_leaf = sync_count(&images().root_full, |_, store| {
        store
            .ensure_key(KeyKind::Hold, &id(0))
            .expect("erstes Blatt");
    });
    let two_leaves = sync_count(&images().two_leaves, |vfs, store| {
        let _ = store
            .revoke(KeyKind::Subject, &id(IN_LEAF_0))
            .expect("Platz in Blatt 0");
        anchor(vfs, store).expect("anchor");
    });
    eprintln!("Syncs (einzeln, gesammelt): Wurzel {root:?}, k=1 {one_leaf:?}, k=2 {two_leaves:?}");
    assert_eq!([root.1, one_leaf.1, two_leaves.1], [2, 4, 6]);
    assert_eq!([root.0, one_leaf.0], [128, 256]);
}

/// Wurzel und beide Blätter haben freie Plätze; die Sammelanlage braucht ein drittes Blatt.
fn with_gaps() -> &'static Image {
    static IMAGE: OnceLock<Image> = OnceLock::new();
    IMAGE.get_or_init(|| {
        let vfs = images().two_leaves.mounted(23);
        let mut store = open(&vfs).expect("open");
        for n in [IN_ROOT, IN_LEAF_0] {
            let _ = store.revoke(KeyKind::Subject, &id(n)).expect("revoke");
            anchor(&vfs, &mut store).expect("anchor");
        }
        Image::take(&vfs, &store, &[IN_ROOT + 1, IN_LEAF_0 + 1, IN_LEAF_1])
    })
}

/// 1 in die Wurzel, 1 in Blatt 0, 1 019 in Blatt 1, 4 in das neue Blatt 2.
const BATCH: u32 = 1_025;

#[test]
fn absturz_an_jeder_stelle_der_sammelanlage_ist_ganz_oder_gar_nicht() {
    let _alone = alone();
    let image = with_gaps();
    // Zahl der Operationen, nach der `ensure_keys` zurückgekehrt ist.
    let returned = Arc::new(Mutex::new(u64::MAX));
    let seen = Mutex::new([false; 2]);
    let report = for_each_crash_point(
        |v| {
            let v = v.clone();
            let returned = Arc::clone(&returned);
            Scenario::new(move || {
                image.install(&v)?;
                let mut store = open(&v).map_err(text)?;
                store
                    .ensure_keys(KeyKind::Document, &new_ids(BATCH))
                    .map_err(text)?;
                let mut at = returned.lock().unwrap_or_else(PoisonError::into_inner);
                if !v.is_crashed() {
                    *at = v.op_count();
                }
                Ok(())
            })
        },
        &policies(),
        |r, point| {
            if !r.exists(&dir().join("bereit")).map_err(text)? {
                return Ok(());
            }
            let at = |e: String| format!("{e} (n={}, {:?})", point.n, point.policy);
            let mut store = open(r).map_err(text).map_err(at)?;
            let found = |store: &SubjectKeyStore| {
                new_ids(BATCH)
                    .iter()
                    .filter(|i| store.find(KeyKind::Document, i).is_some())
                    .count()
            };
            let count = found(&store);
            if count != 0 && count != BATCH as usize {
                return Err(at(format!("{count} von {BATCH} Kennungen")));
            }
            let new = count != 0;
            let durable = *returned.lock().unwrap_or_else(PoisonError::into_inner);
            if point.n >= durable && !new {
                return Err(at("nach Rückkehr verloren".into()));
            }
            if !image.all_readable_except(&store, None) {
                return Err(at("vorhandener Eintrag verloren".into()));
            }
            check_zeroed(r, &[ROOT, LEAF_0, LEAF_1]).map_err(at)?;
            if new {
                check_zeroed(r, &[LEAF_2]).map_err(at)?;
            }
            seen.lock().unwrap_or_else(PoisonError::into_inner)[usize::from(new)] = true;
            // Der wiederholte Auftrag gelingt und bleibt über das nächste Öffnen erhalten.
            let deks = store
                .ensure_keys(KeyKind::Document, &new_ids(BATCH))
                .map_err(text)
                .map_err(at)?;
            drop(store);
            let store = open(r).map_err(text).map_err(at)?;
            let same = new_ids(BATCH)
                .iter()
                .zip(&deks)
                .all(|(i, &dek)| store.find(KeyKind::Document, i) == Some(dek));
            if !same || !image.all_readable_except(&store, None) {
                return Err(at("Stand nach Wiederholung falsch".into()));
            }
            Ok(())
        },
    )
    .expect("Absturzschleife");
    assert!(!report.sampled);
    assert_eq!(
        *seen.lock().unwrap_or_else(PoisonError::into_inner),
        [true; 2]
    );
}

#[test]
fn sammelanlage_ist_idempotent_und_schreibt_ohne_neue_kennung_nichts() {
    let _alone = alone();
    let vfs = images().two_leaves.mounted(24);
    let mut store = open(&vfs).expect("open");
    let [a, b] = [id(0), id(1)];
    let first = store
        .ensure_keys(KeyKind::Document, &[a, b, a])
        .expect("Sammel");
    assert_eq!(first[0], first[2]);
    assert_ne!(first[0], first[1]);
    assert_eq!(store.ids(KeyKind::Document).count(), 2);
    assert_eq!(store.id_of(KeyKind::Document, first[0]), Some(a));
    assert_eq!(store.id_of(KeyKind::Document, first[1]), Some(b));
    assert_eq!(store.id_of(KeyKind::Subject, first[0]), None);
    let before = vfs.op_count();
    assert_eq!(
        store
            .ensure_keys(KeyKind::Document, &[b, a])
            .expect("Sammel"),
        [first[1], first[0]]
    );
    assert!(store
        .ensure_keys(KeyKind::Document, &[])
        .expect("leer")
        .is_empty());
    assert_eq!(vfs.op_count(), before);
}

/// Alle 520 199 DEK-Plätze: 519 178 für Dokumente und Subjekte, 1 021 für Holds (`D-229` Nr. 3).
#[test]
fn obergrenze_wird_vor_jedem_schreibzugriff_gemeldet_und_haelt_die_hold_reserve_frei() {
    const WITHOUT_HOLD: u32 = 519_178;
    const HOLD_RESERVE: u32 = 1_021;
    let _alone = alone();
    let vfs = CrashVfs::new(CrashSeed(25));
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

    let limit = |result: Result<Vec<NonZeroU32>, CryptoError>, expected: u32| {
        let found = match &result {
            Err(CryptoError::Storage(ContextraError::LimitExceeded(d))) => Some(d.limit),
            _ => None,
        };
        assert_eq!(found, Some(expected as usize), "LimitExceeded erwartet");
    };
    let before = vfs.op_count();
    limit(
        store.ensure_keys(KeyKind::Document, &new_ids(WITHOUT_HOLD + 1)),
        WITHOUT_HOLD,
    );
    assert_eq!(vfs.op_count(), before, "nichts geschrieben");

    store
        .ensure_keys(KeyKind::Document, &new_ids(WITHOUT_HOLD))
        .expect("bis zur Grenze");
    let before = vfs.op_count();
    for kind in [KeyKind::Document, KeyKind::Subject] {
        limit(store.ensure_keys(kind, &[id(WITHOUT_HOLD)]), WITHOUT_HOLD);
    }
    limit(
        store
            .ensure_key(KeyKind::Document, &id(WITHOUT_HOLD))
            .map(|d| vec![d]),
        WITHOUT_HOLD,
    );
    limit(
        store.ensure_keys(KeyKind::Hold, &new_ids(HOLD_RESERVE + 1)),
        WITHOUT_HOLD + HOLD_RESERVE,
    );
    assert_eq!(vfs.op_count(), before, "nichts geschrieben");
    // Vorhandene Kennungen zählen nicht gegen die Grenze.
    store
        .ensure_keys(KeyKind::Document, &[id(0)])
        .expect("vorhanden");

    store
        .ensure_keys(KeyKind::Hold, &new_ids(HOLD_RESERVE))
        .expect("Hold-Reserve");
    let before = vfs.op_count();
    limit(
        store.ensure_keys(KeyKind::Hold, &[id(HOLD_RESERVE)]),
        WITHOUT_HOLD + HOLD_RESERVE,
    );
    assert_eq!(vfs.op_count(), before);
    drop(store);
    let store = open(&vfs).expect("open");
    assert_eq!(store.ids(KeyKind::Document).count(), WITHOUT_HOLD as usize);
    assert_eq!(store.ids(KeyKind::Hold).count(), HOLD_RESERVE as usize);
    assert!(store.ids(KeyKind::Subject).next().is_none());
}

/// Zählt die Lesezugriffe je Datei; sonst `CrashVfs`.
struct CountingVfs {
    inner: CrashVfs,
    reads: Arc<Mutex<BTreeMap<String, usize>>>,
}

impl Vfs for CountingVfs {
    fn open(
        &self,
        path: &Path,
        opts: &VfsOpenOptions,
    ) -> contextra_types::Result<Box<dyn VfsFile>> {
        self.inner.open(path, opts)
    }
    fn read(&self, path: &Path) -> contextra_types::Result<Vec<u8>> {
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned());
        *self
            .reads
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry(name.unwrap_or_default())
            .or_default() += 1;
        self.inner.read(path)
    }
    fn write_atomic(&self, path: &Path, data: &[u8]) -> contextra_types::Result<()> {
        self.inner.write_atomic(path, data)
    }
    fn write_atomic_private(&self, path: &Path, data: &[u8]) -> contextra_types::Result<()> {
        self.inner.write_atomic_private(path, data)
    }
    fn create_dir_all(&self, path: &Path) -> contextra_types::Result<()> {
        self.inner.create_dir_all(path)
    }
    fn remove_file(&self, path: &Path) -> contextra_types::Result<()> {
        self.inner.remove_file(path)
    }
    fn exists(&self, path: &Path) -> contextra_types::Result<bool> {
        self.inner.exists(path)
    }
    fn len(&self, path: &Path) -> contextra_types::Result<u64> {
        self.inner.len(path)
    }
    fn list_dir(&self, path: &Path) -> contextra_types::Result<Vec<String>> {
        self.inner.list_dir(path)
    }
    fn sync_dir(&self, path: &Path) -> contextra_types::Result<()> {
        self.inner.sync_dir(path)
    }
}

#[test]
fn sammeloeffnen_liest_jedes_blatt_einmal() {
    let _alone = alone();
    let image = &images().two_leaves;
    let vfs = image.mounted(26);
    let reads = Arc::new(Mutex::new(BTreeMap::new()));
    let counting = CountingVfs {
        inner: vfs.clone(),
        reads: Arc::clone(&reads),
    };
    let store = SubjectKeyStore::open(
        Arc::new(counting),
        dir(),
        ctx(),
        &pw(),
        manifest_epoch(&vfs),
    )
    .expect("open");
    let listed: BTreeMap<_, _> = store.ids(KeyKind::Subject).collect();
    assert_eq!(listed.len(), ALL_DEKS as usize);
    assert!(
        (0..ALL_DEKS).all(|n| listed.get(&id(n)).copied() == store.find(KeyKind::Subject, &id(n)))
    );
    assert!(store.ids(KeyKind::Document).next().is_none());

    let mut wanted: Vec<NonZeroU32> = listed.values().copied().collect();
    wanted.push(wanted[0]);
    reads.lock().unwrap_or_else(PoisonError::into_inner).clear();
    let envelopes: BTreeMap<NonZeroU32, &[u8]> = image
        .envelopes
        .iter()
        .map(|(n, e)| (listed[&id(*n)], e.as_slice()))
        .collect();
    let (mut calls, mut opened) = (0usize, 0usize);
    store
        .with_ciphers(&wanted, |dek, cipher| {
            calls += 1;
            if let Some(envelope) = envelopes.get(&dek) {
                assert_eq!(cipher.open(&record(), envelope)?, b"klartext");
                opened += 1;
            }
            Ok(())
        })
        .expect("Sammelöffnen");
    assert_eq!((calls, opened), (ALL_DEKS as usize, envelopes.len()));
    let expected = [
        ("subjects-0000.kdb".to_owned(), 1),
        ("subjects-0001.kdb".to_owned(), 1),
    ];
    assert_eq!(
        *reads.lock().unwrap_or_else(PoisonError::into_inner),
        BTreeMap::from(expected)
    );

    // Eine unbekannte Kennung scheitert, bevor etwas geöffnet wird.
    let unknown = NonZeroU32::new(u32::MAX - 1).expect("Kennung");
    assert!(!listed.values().any(|&d| d == unknown));
    let mut called = false;
    let result = store.with_ciphers(&[wanted[0], unknown], |_, _| {
        called = true;
        Ok(())
    });
    assert!(matches!(result, Err(CryptoError::IntegrityViolation)));
    assert!(!called);
}
