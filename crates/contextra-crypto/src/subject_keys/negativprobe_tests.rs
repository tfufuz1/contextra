//! Entschlüsselungs-Negativprobe (`B-314`, `T-03`, `SPEC §9.2.1 L-7`).
//!
//! Vor dem Widerruf wird ein Record unter dem Dokument-DEK kopiert. Danach darf ihn kein Schlüssel
//! mehr öffnen, den das aktuelle Medium samt Passphrase hergibt, und kein Platz darf den alten DEK
//! noch enthalten. Die Probe liegt im Crate, weil nur hier die Plätze entschlüsselbar sind.
//!
//! **Grenze:** Geprüft werden die Dateien, wie das Dateisystem sie zeigt. Alte Kopien des
//! Schlüsselmediums öffnen weiterhin (`SPEC §9.2` Nr. 7); genau das nutzt die Positivkontrolle.

use contextra_testkit::crash_vfs::{CrashSeed, CrashVfs};

use super::*;
use crate::record_crypto::{RecordContext, RecordHeader};

const STORE_ID: [u8; 16] = [0x5A; 16];
const DOC: [u8; 16] = [0xD0; 16];
const NEIGHBOUR: [u8; 16] = [0xD1; 16];
const TEXT: &[u8] = b"Kanarie-Klartext des Dokuments";

fn dir() -> &'static Path {
    Path::new("/store")
}

fn context() -> KeyContext {
    KeyContext {
        store_id: STORE_ID,
        boot_epoch: 1,
        profile: DeploymentProfile::Standard,
    }
}

fn passphrase() -> SecretString {
    SecretString::new("p".to_owned())
}

fn record() -> RecordContext<'static> {
    RecordContext {
        subject_id_hash: DOC,
        record_kind: 1,
        logical_key: b"doc",
    }
}

fn anchor(store: &mut SubjectKeyStore) {
    store
        .pending_rotation()
        .expect("offene Rotation")
        .manifest_written(|_| Ok::<(), ContextraError>(()))
        .expect("MANIFEST")
        .overwrite_previous()
        .expect("Nullen");
}

/// Schlüsselmedium als Bytes: `keys.hdr`, Wurzel und alle Blätter.
fn medium(vfs: &CrashVfs, leaves: u16) -> Vec<(PathBuf, Vec<u8>)> {
    let mut paths = vec![keys_path(dir()), kdb_path(dir())];
    paths.extend((0..leaves).map(|nr| leaf_path(dir(), nr)));
    paths
        .into_iter()
        .map(|p| {
            let bytes = vfs.read(&p).expect("Schlüsseldatei");
            (p, bytes)
        })
        .collect()
}

/// Öffnet ein kopiertes Medium in einem frischen Dateisystem.
fn open_copy(files: &[(PathBuf, Vec<u8>)], manifest_epoch: u64) -> SubjectKeyStore {
    let vfs = CrashVfs::new(CrashSeed(2));
    vfs.create_dir_all(&dir().join(KEYS_DIR))
        .expect("Verzeichnis");
    for (path, bytes) in files {
        vfs.write_atomic(path, bytes).expect("Kopie");
    }
    SubjectKeyStore::open(
        Arc::new(vfs),
        dir(),
        context(),
        &passphrase(),
        manifest_epoch,
    )
    .expect("open")
}

/// Jeder 32-Byte-Schlüssel, den der entsperrte Store hergibt: beide KEKs, alle Einträge der Wurzel
/// (DEKs, Store-DEK, Signatur-Seed, Blatt-KEKs) und aller Blätter.
fn all_keys(store: &SubjectKeyStore) -> Vec<[u8; 32]> {
    let mut keys = vec![
        *store.keks.pass().expect("KEK"),
        *store.keks.epoch().expect("KEK"),
    ];
    let mut collect = |table: &KeyTable| {
        for entry in table.entries() {
            keys.push(*entry.expect("Eintrag").key);
        }
    };
    collect(&store.table);
    for nr in 0..store.table.leaf_count().expect("Blätter") {
        collect(&store.open_leaf(nr).expect("Blatt"));
    }
    keys
}

/// Ob `key` die Datenkopie öffnet. Kopfangaben wie `dek_id` kennt der Angreifer aus dem Umschlag,
/// deshalb bekommt jeder Schlüssel sie geschenkt.
fn opens(key: &[u8; 32], envelope: &[u8]) -> bool {
    let head = RecordHeader::parse(envelope).expect("Kopf");
    RecordCipher::new(key, STORE_ID, head.dek_id, head.key_epoch, head.boot_epoch)
        .expect("Cipher")
        .open(&record(), envelope)
        .is_ok_and(|plain| plain == TEXT)
}

/// Dateien und KEKs, unter denen Plätze stehen können.
fn slot_keys(store: &SubjectKeyStore) -> Vec<(PathBuf, Role, [u8; 32])> {
    let mut found = vec![(
        kdb_path(dir()),
        Role::Root,
        *store.keks.epoch().expect("KEK"),
    )];
    for nr in 0..store.table.leaf_count().expect("Blätter") {
        let kek = *store.table.leaf_kek(nr).expect("Blatt-KEK").key;
        found.push((leaf_path(dir(), nr), Role::Leaf, kek));
    }
    found
}

/// Entschlüsselt beide Plätze jeder Datei mit allen bekannten KEKs und meldet, ob einer `dek`
/// enthält. Jeder nicht genullte Platz muss sich öffnen lassen, sonst sagte die Suche nichts aus.
fn slots_contain(vfs: &CrashVfs, keks: &[(PathBuf, Role, [u8; 32])], dek: &[u8; 32]) -> bool {
    let mut found = false;
    for (path, role, _) in keks {
        let file = vfs.read(path).expect("Schlüsseldatei");
        for index in [0u8, 1] {
            let slot = kdb::slot_bytes(&file, index).expect("Platz");
            if slot.iter().all(|&b| b == 0) {
                continue;
            }
            let table = keks
                .iter()
                .filter(|(p, ..)| p == path)
                .find_map(|(_, _, kek)| {
                    match kdb::open_slot(kek, slot, *role, VaultPinPolicy::DegradeIfDenied) {
                        Ok(table) => Some(table),
                        Err(CryptoError::IntegrityViolation) => None,
                        Err(other) => {
                            panic!("unerwarteter Fehler beim Öffnen eines Platzes: {other}")
                        }
                    }
                })
                .expect("belegter Platz ohne passenden KEK");
            found |= table.entries().any(|e| e.expect("Eintrag").key == dek);
        }
    }
    found
}

/// `fillers` vorab angelegte Subjekt-DEKs bestimmen, ob der Dokument-DEK in der Wurzel oder in einem
/// Blatt liegt.
fn probe(fillers: u32, in_leaf: bool) {
    let vfs = CrashVfs::new(CrashSeed(1));
    vfs.create_dir_all(dir()).expect("Verzeichnis");
    let mut store = SubjectKeyStore::create(
        Arc::new(vfs.clone()),
        dir(),
        context(),
        &passphrase(),
        &KdfParams::MICRO,
        None,
    )
    .expect("create");
    anchor(&mut store);
    let filler: Vec<[u8; 16]> = (0..fillers).map(|n| u128::from(n).to_le_bytes()).collect();
    store
        .ensure_keys(KeyKind::Subject, &filler)
        .expect("Füllschlüssel");
    let ids = store
        .ensure_keys(KeyKind::Document, &[DOC, NEIGHBOUR])
        .expect("Dokument-DEKs");
    let dek_id = ids[0];
    let leaf = store.directory.leaf_of(dek_id.get()).expect("Ort");
    assert_eq!(leaf.is_some(), in_leaf);

    // Die vorher gezogene Datenkopie und, nur für die Positivkontrolle, das damalige Medium.
    let envelope = store
        .with_cipher(dek_id, |c| c.seal(&record(), TEXT))
        .expect("seal");
    let leaves = store.table.leaf_count().expect("Blätter");
    let old_medium = medium(&vfs, leaves);
    let old_epoch = store.epoch_kek_id();
    let old_slots = slot_keys(&store);
    let dek = {
        let opened = leaf.map(|nr| store.open_leaf(nr).expect("Blatt"));
        let table = opened.as_ref().unwrap_or(&store.table);
        let entry = table
            .find(|e| e.kind == kdb::KIND_DOCUMENT && e.id_hash == DOC)
            .expect("Tabelle")
            .expect("Dokument-DEK");
        *entry.key
    };
    assert!(opens(&dek, &envelope));
    assert!(slots_contain(&vfs, &old_slots, &dek));

    let rotation = store.revoke(KeyKind::Document, &DOC).expect("revoke");
    // Vor dem Verankern steht der alte Platz noch neben dem neuen: Beide Plätze müssen mit dem
    // jeweiligen KEK lesbar sein, und der alte Platz trägt den DEK noch.
    let mut both_keks = slot_keys(rotation.store);
    both_keks.extend(old_slots.iter().cloned());
    assert!(slots_contain(&vfs, &both_keks, &dek));
    rotation
        .manifest_written(|_| Ok::<(), ContextraError>(()))
        .expect("MANIFEST")
        .overwrite_previous()
        .expect("Nullen");

    // Beide Plätze jeder Datei, auch mit den alten KEKs: erst danach wird neu geöffnet, damit
    // `open` nichts nachholt, was `overwrite_previous` versäumt hätte.
    let mut keks = slot_keys(&store);
    keks.extend(old_slots);
    assert!(!slots_contain(&vfs, &keks, &dek));

    let epoch = store.epoch_kek_id();
    assert!(epoch > old_epoch);
    let current = medium(&vfs, leaves);
    drop(store);
    let store = open_copy(&current, epoch);
    assert_eq!(store.find(KeyKind::Document, &DOC), None);
    assert!(store.with_cipher(dek_id, |_| Ok(())).is_err());
    assert!(store.find(KeyKind::Document, &NEIGHBOUR).is_some());
    let keys = all_keys(&store);
    assert!(keys.len() > 4, "Kandidaten fehlen");
    assert!(keys.iter().all(|key| !opens(key, &envelope)));

    // Positivkontrolle: Dieselbe Suche öffnet die Kopie mit dem Medium von vor dem Widerruf.
    let before = open_copy(&old_medium, old_epoch);
    assert!(all_keys(&before).iter().any(|key| opens(key, &envelope)));
}

#[test]
fn widerrufener_dokument_dek_aus_der_wurzel_oeffnet_die_kopie_nicht_mehr() {
    probe(0, false);
}

#[test]
fn widerrufener_dokument_dek_aus_einem_blatt_oeffnet_die_kopie_nicht_mehr() {
    probe(512, true);
}

#[test]
fn revoke_many_ueber_wurzel_und_zwei_blaetter_rotiert_einmal_und_raeumt_beide_plaetze() {
    let vfs = CrashVfs::new(CrashSeed(3));
    vfs.create_dir_all(dir()).expect("Verzeichnis");
    let mut store = SubjectKeyStore::create(
        Arc::new(vfs.clone()),
        dir(),
        context(),
        &passphrase(),
        &KdfParams::MICRO,
        None,
    )
    .expect("create");
    anchor(&mut store);

    // 510 DEKs füllen die Wurzel, 1021 füllen Blatt 0, 4 weitere landen in Blatt 1.
    let ids: Vec<[u8; 16]> = (0u32..(510 + 1_021 + 4))
        .map(|n| (u128::from(n) + 1).to_le_bytes())
        .collect();
    store
        .ensure_keys(KeyKind::Subject, &ids)
        .expect("Füllschlüssel");

    // Ziel je Datei plus Nachbar je Datei.
    let root_rev = ids[5];
    let root_keep = ids[6];
    let leaf0_rev = ids[510 + 7];
    let leaf0_keep = ids[510 + 8];
    let leaf1_rev = ids[510 + 1_021];
    let leaf1_keep = ids[510 + 1_021 + 1];
    let missing = [0xFF; 16];

    assert_eq!(
        store
            .directory
            .locate(kdb::KIND_SUBJECT, &root_rev)
            .unwrap()
            .leaf,
        None
    );
    assert_eq!(
        store
            .directory
            .locate(kdb::KIND_SUBJECT, &leaf0_rev)
            .unwrap()
            .leaf,
        Some(0)
    );
    assert_eq!(
        store
            .directory
            .locate(kdb::KIND_SUBJECT, &leaf1_rev)
            .unwrap()
            .leaf,
        Some(1)
    );

    // contains_any: RAM-Prüfung.
    assert!(!store.contains_any(&[(KeyKind::Subject, missing)]));
    assert!(store.contains_any(&[(KeyKind::Subject, missing), (KeyKind::Subject, leaf1_rev)]));

    // Verschlüssle je einen Record unter den widerrufenen und behaltenen DEKs.
    let seal_for = |store: &SubjectKeyStore, hash: &[u8; 16]| -> Vec<u8> {
        let dek_id = store.find(KeyKind::Subject, hash).expect("DEK");
        store
            .with_cipher(dek_id, |c| c.seal(&record(), TEXT))
            .expect("seal")
    };
    let rev_envelopes: Vec<([u8; 16], Vec<u8>)> = [root_rev, leaf0_rev, leaf1_rev]
        .into_iter()
        .map(|h| (h, seal_for(&store, &h)))
        .collect();
    let keep_envelopes: Vec<([u8; 16], Vec<u8>)> = [root_keep, leaf0_keep, leaf1_keep]
        .into_iter()
        .map(|h| (h, seal_for(&store, &h)))
        .collect();

    // Merke Roh-DEKs der drei widerrufenen Ziele zur Slot-Prüfung.
    let read_dek = |store: &SubjectKeyStore, hash: &[u8; 16]| -> [u8; 32] {
        let leaf = store
            .directory
            .locate(kdb::KIND_SUBJECT, hash)
            .expect("Ort")
            .leaf;
        let opened = leaf.map(|nr| store.open_leaf(nr).expect("Blatt"));
        let table = opened.as_ref().unwrap_or(&store.table);
        *table
            .find(|e| e.kind == kdb::KIND_SUBJECT && &e.id_hash == hash)
            .expect("Tabelle")
            .expect("DEK")
            .key
    };
    let old_deks: Vec<[u8; 32]> = [root_rev, leaf0_rev, leaf1_rev]
        .iter()
        .map(|h| read_dek(&store, h))
        .collect();
    let old_slots = slot_keys(&store);
    let old_epoch = store.epoch_kek_id();
    let leaves = store.table.leaf_count().expect("Blätter");
    assert_eq!(leaves, 2);

    // Einziger Widerruf über Wurzel + Blatt 0 + Blatt 1 (mit Duplikat und fehlender Kennung).
    let targets = [
        (KeyKind::Subject, root_rev),
        (KeyKind::Subject, leaf0_rev),
        (KeyKind::Subject, leaf1_rev),
        (KeyKind::Subject, leaf0_rev),
        (KeyKind::Subject, missing),
    ];
    let rotation = store.revoke_many(&targets).expect("revoke_many");
    assert_eq!(rotation.epoch_kek_id(), old_epoch + 1);
    rotation
        .manifest_written(|_| Ok::<(), ContextraError>(()))
        .expect("MANIFEST")
        .overwrite_previous()
        .expect("Nullen");

    // Epoche genau um 1 gestiegen.
    assert_eq!(store.epoch_kek_id(), old_epoch + 1);

    // Kein alter DEK mehr in irgendeinem Platz von Wurzel, Blatt 0 oder Blatt 1.
    let mut all_slot_keks = slot_keys(&store);
    all_slot_keks.extend(old_slots);
    for dek in &old_deks {
        assert!(!slots_contain(&vfs, &all_slot_keks, dek));
    }

    // Neu öffnen aus aktuellem Medium: widerrufene DEKs weg, Nachbarn lesbar.
    let current = medium(&vfs, leaves);
    let epoch = store.epoch_kek_id();
    drop(store);
    let store = open_copy(&current, epoch);
    for (h, env) in &rev_envelopes {
        assert_eq!(store.find(KeyKind::Subject, h), None);
        assert!(all_keys(&store).iter().all(|k| !opens(k, env)));
    }
    for (h, env) in &keep_envelopes {
        let dek_id = store.find(KeyKind::Subject, h).expect("Nachbar");
        let plain = store
            .with_cipher(dek_id, |c| c.open(&record(), env))
            .expect("Nachbar lesbar");
        assert_eq!(plain, TEXT);
    }
}

#[test]
fn revoke_many_if_present_liefert_none_wenn_nichts_da_ist() {
    let vfs = CrashVfs::new(CrashSeed(4));
    vfs.create_dir_all(dir()).expect("Verzeichnis");
    let mut store = SubjectKeyStore::create(
        Arc::new(vfs.clone()),
        dir(),
        context(),
        &passphrase(),
        &KdfParams::MICRO,
        None,
    )
    .expect("create");
    anchor(&mut store);

    let epoch_before = store.epoch_kek_id();
    let res = store
        .revoke_many_if_present(KeyKind::Document, &[DOC, NEIGHBOUR])
        .expect("revoke_many_if_present");
    assert!(res.is_none());
    assert_eq!(store.epoch_kek_id(), epoch_before);
    assert!(!store.contains_any(&[(KeyKind::Document, DOC)]));

    store.ensure_key(KeyKind::Document, &DOC).expect("ensure");
    assert!(store.contains_any(&[(KeyKind::Document, DOC)]));
    let rot = store
        .revoke_many_if_present(KeyKind::Document, &[NEIGHBOUR, DOC])
        .expect("revoke_many_if_present")
        .expect("Rotation erwartet");
    assert_eq!(rot.epoch_kek_id(), epoch_before + 1);
    rot.manifest_written(|_| Ok::<(), ContextraError>(()))
        .expect("MANIFEST")
        .overwrite_previous()
        .expect("Nullen");
    assert_eq!(store.find(KeyKind::Document, &DOC), None);
    assert!(!store.contains_any(&[(KeyKind::Document, DOC)]));
}
