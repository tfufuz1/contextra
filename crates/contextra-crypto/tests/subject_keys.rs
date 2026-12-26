//! `B-300` (`D-215`): `keys.hdr` v2, `keys/subjects.kdb`, Absturz nach jedem Schritt.

use std::path::Path;
use std::sync::Arc;

use contextra_crypto::{
    inspect_keys_header, CryptoError, DeletionProofInput, DeletionProofV4, KdfParams, KeyContext,
    KeyKind, KeyManager, KeysHeaderKind, NoAnchoredEpoch, RecordContext, SecretString,
    SubjectKeyStore, GUARANTEE_CRYPTO_ERASED, GUARANTEE_GATED, GUARANTEE_PURGED,
};
use contextra_ports::Vfs;
use contextra_testkit::crash_vfs::{
    for_each_crash_point, CrashPolicy, CrashSeed, CrashVfs, ErrKind, Scenario,
};
use contextra_types::{ContextraError, DeploymentProfile};

const ALICE: [u8; 16] = [0xA1; 16];
const BOB: [u8; 16] = [0xB0; 16];
const HOLD: [u8; 16] = [0x0D; 16];
const STORE_ID: [u8; 16] = [0x5A; 16];
const SLOT: usize = 65_536;

fn ctx() -> KeyContext {
    KeyContext {
        store_id: STORE_ID,
        boot_epoch: 1,
        profile: DeploymentProfile::Standard,
    }
}

fn pw(s: &str) -> SecretString {
    SecretString::new(s.to_owned())
}

fn dir() -> &'static Path {
    Path::new("/store")
}

fn text<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

fn prepare(vfs: &CrashVfs) -> Result<(), String> {
    vfs.create_dir_all(dir()).map_err(text)?;
    vfs.sync_dir(Path::new("/")).map_err(text)
}

fn fs(vfs: &CrashVfs) -> Arc<dyn Vfs> {
    Arc::new(vfs.clone())
}

/// Steht für das `MANIFEST` des Stores: nur die Epoche.
fn write_manifest(vfs: &CrashVfs, epoch: u64) -> Result<(), ContextraError> {
    vfs.write_atomic(&dir().join("MANIFEST"), &epoch.to_le_bytes())
}

fn manifest_epoch(vfs: &CrashVfs) -> u64 {
    match vfs.read(&dir().join("MANIFEST")) {
        Ok(bytes) => bytes.try_into().map_or(0, u64::from_le_bytes),
        Err(_) => 0,
    }
}

/// Verankert eine offene Rotation und überschreibt den alten Platz.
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

fn create(vfs: &CrashVfs, passphrase: &str) -> Result<SubjectKeyStore, String> {
    prepare(vfs)?;
    let mut store = SubjectKeyStore::create(
        fs(vfs),
        dir(),
        ctx(),
        &pw(passphrase),
        &KdfParams::MICRO,
        None,
    )
    .map_err(text)?;
    anchor(vfs, &mut store)?;
    Ok(store)
}

fn open(vfs: &CrashVfs, passphrase: &str) -> Result<SubjectKeyStore, CryptoError> {
    SubjectKeyStore::open(fs(vfs), dir(), ctx(), &pw(passphrase), manifest_epoch(vfs))
}

fn record() -> RecordContext<'static> {
    RecordContext {
        subject_id_hash: ALICE,
        record_kind: 1,
        logical_key: b"doc",
    }
}

fn seal(store: &SubjectKeyStore, kind: KeyKind, id: &[u8; 16]) -> Result<Vec<u8>, String> {
    let dek = store.find(kind, id).ok_or("DEK fehlt")?;
    store
        .with_cipher(dek, |c| c.seal(&record(), b"klartext"))
        .map_err(text)
}

fn readable(store: &SubjectKeyStore, kind: KeyKind, id: &[u8; 16], envelope: &[u8]) -> bool {
    match store.find(kind, id) {
        Some(dek) => store
            .with_cipher(dek, |c| c.open(&record(), envelope))
            .is_ok_and(|p| p == b"klartext"),
        None => false,
    }
}

fn file(vfs: &CrashVfs, name: &str) -> Vec<u8> {
    vfs.read(&dir().join(name)).expect("Datei")
}

fn zero_slots(vfs: &CrashVfs) -> usize {
    file(vfs, "keys/subjects.kdb")
        .chunks(SLOT)
        .filter(|s| s.iter().all(|&b| b == 0))
        .count()
}

fn policies() -> [CrashPolicy; 4] {
    [
        CrashPolicy::DropUnsynced,
        CrashPolicy::TornTail { sector: 512 },
        CrashPolicy::ReorderSectors { sector: 512 },
        CrashPolicy::KeepAll,
    ]
}

#[test]
fn anlegen_schreibt_v2_und_oeffnet_wieder() {
    let vfs = CrashVfs::new(CrashSeed(1));
    let mut store = create(&vfs, "p").expect("create");
    let alice = store.ensure_key(KeyKind::Subject, &ALICE).expect("DEK");
    let envelope = seal(&store, KeyKind::Subject, &ALICE).expect("seal");
    let header = file(&vfs, "keys.hdr");
    assert_eq!(header.len(), 256);
    assert_eq!(header.get(..4), Some(&b"CKH2"[..]));
    assert_eq!(file(&vfs, "keys/subjects.kdb").len(), 2 * SLOT);
    assert_eq!(zero_slots(&vfs), 1);
    drop(store);

    let store = open(&vfs, "p").expect("open");
    assert_eq!(store.find(KeyKind::Subject, &ALICE), Some(alice));
    assert!(readable(&store, KeyKind::Subject, &ALICE, &envelope));
    assert!(matches!(
        open(&vfs, "falsch"),
        Err(CryptoError::InvalidInput(_))
    ));
}

#[test]
fn widerruf_entfernt_nur_das_subjekt_und_hold_bleibt_lesbar() {
    let vfs = CrashVfs::new(CrashSeed(2));
    let mut store = create(&vfs, "p").expect("create");
    for (kind, id) in [
        (KeyKind::Subject, ALICE),
        (KeyKind::Subject, BOB),
        (KeyKind::Hold, HOLD),
    ] {
        store.ensure_key(kind, &id).expect("DEK");
    }
    let alice = seal(&store, KeyKind::Subject, &ALICE).expect("seal");
    let bob = seal(&store, KeyKind::Subject, &BOB).expect("seal");
    let held = seal(&store, KeyKind::Hold, &HOLD).expect("seal");
    let alice_dek = store.find(KeyKind::Subject, &ALICE).expect("DEK");
    let _ = store.revoke(KeyKind::Subject, &ALICE).expect("revoke");
    anchor(&vfs, &mut store).expect("anchor");

    assert!(store
        .with_cipher(alice_dek, |c| c.open(&record(), &alice))
        .is_err());
    let store = open(&vfs, "p").expect("open");
    assert!(!readable(&store, KeyKind::Subject, &ALICE, &alice));
    assert!(readable(&store, KeyKind::Subject, &BOB, &bob));
    assert!(readable(&store, KeyKind::Hold, &HOLD, &held));
}

#[test]
fn offene_rotation_sperrt_weitere_aenderungen_und_nullt_nichts() {
    let vfs = CrashVfs::new(CrashSeed(3));
    let mut store = create(&vfs, "p").expect("create");
    store.ensure_key(KeyKind::Subject, &ALICE).expect("DEK");
    let rotation = store.revoke(KeyKind::Subject, &ALICE).expect("revoke");
    let failed = rotation.manifest_written(|_| Err::<(), _>("MANIFEST nicht geschrieben"));
    assert!(failed.is_err());
    assert_eq!(
        zero_slots(&vfs),
        0,
        "der alte Platz bleibt bis zum MANIFEST"
    );
    assert!(store.revoke(KeyKind::Subject, &BOB).is_err());
    assert!(store.ensure_key(KeyKind::Subject, &BOB).is_err());
    drop(store);

    // keys.hdr = MANIFEST + 1: öffnet, nullt noch nicht.
    let mut store = open(&vfs, "p").expect("open");
    assert_eq!(zero_slots(&vfs), 0);
    anchor(&vfs, &mut store).expect("anchor");
    assert_eq!(zero_slots(&vfs), 1);
}

#[test]
fn ueberschreiben_verlangt_lesbaren_aktiven_platz() {
    let vfs = CrashVfs::new(CrashSeed(4));
    let mut store = create(&vfs, "p").expect("create");
    store.ensure_key(KeyKind::Subject, &ALICE).expect("DEK");
    let anchored = store
        .revoke(KeyKind::Subject, &ALICE)
        .expect("revoke")
        .manifest_written(|epoch| write_manifest(&vfs, epoch))
        .expect("MANIFEST");
    let before = file(&vfs, "keys/subjects.kdb");
    // Beide Plätze sind belegt; der aktive ist der mit der höheren Generation.
    let generation = |slot: usize| before[slot * SLOT + 40];
    let active = usize::from(generation(1) > generation(0));
    let mut damaged = before.clone();
    damaged[active * SLOT + 200] ^= 1;
    vfs.write_atomic(&dir().join("keys/subjects.kdb"), &damaged)
        .expect("beschädigen");
    assert!(anchored.overwrite_previous().is_err());
    assert_eq!(
        file(&vfs, "keys/subjects.kdb"),
        damaged,
        "nichts überschrieben"
    );
}

#[test]
fn manifest_abstand_ausser_null_und_eins_wird_abgelehnt() {
    let vfs = CrashVfs::new(CrashSeed(5));
    drop(create(&vfs, "p").expect("create"));
    for epoch in [2, 7] {
        write_manifest(&vfs, epoch).expect("MANIFEST");
        assert!(matches!(
            open(&vfs, "p"),
            Err(CryptoError::IntegrityViolation)
        ));
    }
}

#[test]
fn passphrasenwechsel_rotiert_und_alte_passphrase_oeffnet_nicht() {
    let vfs = CrashVfs::new(CrashSeed(6));
    let mut store = create(&vfs, "alt").expect("create");
    store.ensure_key(KeyKind::Subject, &ALICE).expect("DEK");
    let envelope = seal(&store, KeyKind::Subject, &ALICE).expect("seal");
    let old_header = file(&vfs, "keys.hdr");
    let _ = store.change_passphrase(&pw("neu")).expect("Wechsel");
    anchor(&vfs, &mut store).expect("anchor");
    assert_eq!(store.epoch_kek_id(), 2);
    drop(store);

    assert!(open(&vfs, "alt").is_err());
    let store = open(&vfs, "neu").expect("open");
    assert!(readable(&store, KeyKind::Subject, &ALICE, &envelope));
    // Eine alte Kopie von `keys.hdr` samt alter Passphrase wird als Rückfall erkannt.
    vfs.write_atomic(&dir().join("keys.hdr"), &old_header)
        .expect("zurückspielen");
    assert!(matches!(
        open(&vfs, "alt"),
        Err(CryptoError::IntegrityViolation)
    ));
}

#[test]
fn rotation_ohne_recovery_geheimnis_dann_recovery() {
    let vfs = CrashVfs::new(CrashSeed(7));
    let mut store = create(&vfs, "p").expect("create");
    store.ensure_key(KeyKind::Subject, &ALICE).expect("DEK");
    store.ensure_key(KeyKind::Subject, &BOB).expect("DEK");
    let envelope = seal(&store, KeyKind::Subject, &ALICE).expect("seal");
    let secret = store.enable_recovery().expect("Slot").as_hex().to_owned();
    let _ = store.revoke(KeyKind::Subject, &BOB).expect("revoke");
    anchor(&vfs, &mut store).expect("anchor");
    drop(store);

    let recover = |hex: &str| {
        SubjectKeyStore::recover(fs(&vfs), dir(), ctx(), &pw(hex), manifest_epoch(&vfs))
    };
    let wrong = recover(&"11".repeat(32)).expect_err("falsches Geheimnis");
    let passphrase = open(&vfs, "falsch").expect_err("falsche Passphrase");
    assert_eq!(wrong.to_string(), passphrase.to_string());

    let mut store = recover(&secret)
        .expect("Recovery")
        .set_passphrase(&pw("neu"))
        .expect("neue Passphrase");
    anchor(&vfs, &mut store).expect("anchor");
    drop(store);
    assert!(open(&vfs, "p").is_err());
    let store = open(&vfs, "neu").expect("open");
    assert!(readable(&store, KeyKind::Subject, &ALICE, &envelope));
    drop(store);
    assert!(recover(&secret).is_ok(), "der Slot bleibt gültig");
}

#[test]
fn ausgetauschtes_recovery_public_laesst_entsperren_scheitern() {
    let vfs = CrashVfs::new(CrashSeed(8));
    let mut store = create(&vfs, "p").expect("create");
    store.enable_recovery().expect("Slot");
    drop(store);
    let mut header = file(&vfs, "keys.hdr");
    header[128] ^= 1;
    let crc = crc32fast::hash(&header[..252]);
    header[252..].copy_from_slice(&crc.to_le_bytes());
    vfs.write_atomic(&dir().join("keys.hdr"), &header)
        .expect("schreiben");
    assert!(matches!(open(&vfs, "p"), Err(CryptoError::InvalidInput(_))));
}

#[test]
fn kopf_prueft_flags_und_slot_widerspruch() {
    let vfs = CrashVfs::new(CrashSeed(9));
    drop(create(&vfs, "p").expect("create"));
    let original = file(&vfs, "keys.hdr");
    let write = |offset: usize, value: u8| {
        let mut header = original.clone();
        header[offset] = value;
        let crc = crc32fast::hash(&header[..252]);
        header[252..].copy_from_slice(&crc.to_le_bytes());
        vfs.write_atomic(&dir().join("keys.hdr"), &header)
            .expect("schreiben");
        open(&vfs, "p")
    };
    assert!(matches!(
        write(12, 2),
        Err(CryptoError::Storage(
            ContextraError::UnsupportedStoreVersion { .. }
        ))
    ));
    // Recovery-Bytes ohne Flag, reserviertes Byte.
    assert!(matches!(write(130, 1), Err(CryptoError::Crypto(_))));
    assert!(matches!(write(42, 1), Err(CryptoError::Crypto(_))));
}

#[test]
fn emergency_wipe_verhindert_auch_die_recovery() {
    let vfs = CrashVfs::new(CrashSeed(10));
    let mut store = create(&vfs, "p").expect("create");
    let secret = store.enable_recovery().expect("Slot").as_hex().to_owned();
    store.emergency_wipe().expect("wipe");
    assert!(!vfs.exists(&dir().join("keys.hdr")).expect("exists"));
    assert!(!vfs
        .exists(&dir().join("keys/subjects.kdb"))
        .expect("exists"));
    assert!(SubjectKeyStore::recover(fs(&vfs), dir(), ctx(), &pw(&secret), 1).is_err());
}

/// `B-315`: Ein früherer Lauf hat die Einträge entfernt, aber nicht synchronisiert. `Ok` der
/// Wiederholung muss trotzdem bedeuten, dass nach einem Stromausfall nichts wiederkehrt.
#[test]
fn wiederholte_vernichtung_macht_auch_frueher_entfernte_eintraege_dauerhaft() {
    let vfs = CrashVfs::new(CrashSeed(21));
    drop(create(&vfs, "p").expect("create"));
    let names = ["keys.hdr", "keys/subjects.kdb"];
    for name in names {
        vfs.remove_file(&dir().join(name)).expect("entfernen");
    }
    SubjectKeyStore::wipe_medium(&vfs, dir()).expect("wipe");
    let restarted = vfs.restart(CrashPolicy::DropUnsynced);
    for name in names {
        assert!(
            !restarted.exists(&dir().join(name)).expect("exists"),
            "{name}"
        );
    }
}

fn proof_input(key_epoch: u64) -> DeletionProofInput {
    DeletionProofInput {
        erasure_id: [1; 16],
        store_id: STORE_ID,
        subject_hash: [2; 32],
        gated_seq: 3,
        purged_seq: 4,
        key_epoch,
        guarantee_flags: GUARANTEE_GATED | GUARANTEE_PURGED | GUARANTEE_CRYPTO_ERASED,
        timestamp_utc_ms: 5,
        witness_merkle_root: [6; 32],
        exceptions: Vec::new(),
    }
}

/// `B-316`: Der Nachweis gilt nur für diesen Store, eine erreichte Epoche und einen bekannten
/// Stand auf dem Medium.
#[test]
fn loeschnachweis_nur_fuer_erreichte_epoche_und_nie_nach_schreibfehler() {
    let vfs = CrashVfs::new(CrashSeed(22));
    let mut store = create(&vfs, "p").expect("create");
    let key = store.proof_verifying_key().expect("Prüfschlüssel");
    let epoch = store.epoch_kek_id();

    let proof = store
        .sign_deletion_proof(proof_input(epoch))
        .expect("Nachweis");
    DeletionProofV4::decode_and_verify(proof.as_bytes(), &key, &STORE_ID).expect("prüft");

    assert!(matches!(
        store.sign_deletion_proof(proof_input(epoch + 1)),
        Err(CryptoError::InvalidInput(_))
    ));
    let mut fremd = proof_input(epoch);
    fremd.store_id = [0; 16];
    assert!(matches!(
        store.sign_deletion_proof(fremd),
        Err(CryptoError::InvalidInput(_))
    ));

    store.ensure_key(KeyKind::Subject, &ALICE).expect("DEK");
    vfs.fail_sync(&dir().join("keys/subjects.kdb"), 0, ErrKind::Io);
    assert!(store.revoke(KeyKind::Subject, &ALICE).is_err());
    assert!(store.sign_deletion_proof(proof_input(epoch)).is_err());
}

/// Beim Öffnen mit offener Rotation wird `keys.hdr` neu geschrieben: Ein `rename` vor
/// gescheitertem `sync_dir` stünde sonst nur im Seitencache.
#[test]
fn oeffnen_mit_offener_rotation_schreibt_den_kopf_neu() {
    let vfs = CrashVfs::new(CrashSeed(23));
    let mut store = create(&vfs, "p").expect("create");
    {
        let _offen = store.change_passphrase(&pw("q")).expect("Rotation");
    }
    drop(store);
    let before = file(&vfs, "keys.hdr");
    let from = vfs.last_ops().len();
    let mut store = open(&vfs, "q").expect("open");
    assert!(store.pending_rotation().is_some());
    assert!(
        vfs.last_ops().len() > from,
        "kein Schreibzugriff beim Öffnen"
    );
    assert_eq!(file(&vfs, "keys.hdr"), before);
}

/// Weder mit Passphrase noch mit Recovery-Geheimnis öffnet der Bestand, und es entsteht kein neuer.
fn gesperrt(vfs: &CrashVfs, secret: &str) {
    assert!(open(vfs, "p").is_err(), "Passphrase");
    assert!(
        SubjectKeyStore::recover(fs(vfs), dir(), ctx(), &pw(secret), 1).is_err(),
        "Recovery"
    );
    assert!(inspect_keys_header(vfs, dir()).is_err(), "Kopf lesen");
    assert!(
        SubjectKeyStore::create(
            fs(vfs),
            dir(),
            ctx(),
            &pw("p"),
            &KdfParams::MICRO,
            NoAnchoredEpoch::from_manifest(0),
        )
        .is_err(),
        "Neuanlegen"
    );
}

/// `B-320`: Lassen sich Kopf und Wurzel nicht überschreiben, bleiben sie für den nächsten Versuch
/// liegen, jede Wiederholung meldet den Fehler, und der Bestand öffnet auch nach Neustart nicht.
#[test]
fn gescheitertes_ueberschreiben_ist_nie_erfolg_und_sperrt_den_bestand() {
    let vfs = CrashVfs::new(CrashSeed(24));
    let mut store = create(&vfs, "p").expect("create");
    let secret = store.enable_recovery().expect("Slot").as_hex().to_owned();
    drop(store);
    let names = ["keys.hdr", "keys/subjects.kdb"];
    for name in names {
        vfs.fail_write(&dir().join(name), 0, ErrKind::Io);
    }
    for attempt in 1..=2 {
        assert!(
            matches!(
                SubjectKeyStore::wipe_medium(&vfs, dir()),
                Err(CryptoError::WipeIncomplete { locked: true, .. })
            ),
            "Versuch {attempt}"
        );
        for name in names {
            assert!(vfs.exists(&dir().join(name)).expect("exists"), "{name}");
        }
        gesperrt(&vfs, &secret);
    }
    // Neustart: Die Fehler sind weg, die Sperre ist es nicht.
    let restarted = vfs.restart(CrashPolicy::DropUnsynced);
    gesperrt(&restarted, &secret);
    SubjectKeyStore::wipe_medium(&restarted, dir()).expect("zweiter Versuch");
    for name in ["keys.hdr", "keys/subjects.kdb", "keys.wipe"] {
        assert!(
            !restarted.exists(&dir().join(name)).expect("exists"),
            "{name}"
        );
    }
    assert!(open(&restarted, "p").is_err());
}

/// Lässt das Medium gar nichts schreiben, gibt es auch keine Sperre; der Fehler sagt das.
#[test]
fn vernichtung_auf_nicht_beschreibbarem_medium_meldet_fehlende_sperre() {
    let vfs = CrashVfs::new(CrashSeed(25));
    drop(create(&vfs, "p").expect("create"));
    vfs.fail_write(dir(), 0, ErrKind::Io);
    assert!(matches!(
        SubjectKeyStore::wipe_medium(&vfs, dir()),
        Err(CryptoError::WipeIncomplete { locked: false, .. })
    ));
}

/// Dieselbe Sperre gilt für `keys.hdr` v1.
#[test]
fn unvollstaendige_vernichtung_sperrt_auch_v1() {
    let vfs = CrashVfs::new(CrashSeed(26));
    prepare(&vfs).expect("Verzeichnis");
    drop(KeyManager::create(&vfs, dir(), &pw("p"), &KdfParams::MICRO).expect("v1"));
    vfs.fail_write(&dir().join("keys.hdr"), 0, ErrKind::Io);
    assert!(SubjectKeyStore::wipe_medium(&vfs, dir()).is_err());
    assert!(KeyManager::unlock(&vfs, dir(), &pw("p")).is_err());
    assert!(KeyManager::change_passphrase(&vfs, dir(), &pw("p"), pw("q")).is_err());
    assert!(SubjectKeyStore::migrate_v1(fs(&vfs), dir(), ctx(), &pw("p"), 0).is_err());
}

/// `inspect_keys_header` wählt ohne Passphrase den Öffnungsweg.
#[test]
fn kopf_ohne_passphrase_unterscheidet_fehlend_v1_und_v2() {
    let vfs = CrashVfs::new(CrashSeed(27));
    prepare(&vfs).expect("Verzeichnis");
    assert_eq!(inspect_keys_header(&vfs, dir()).expect("leer"), None);

    drop(KeyManager::create(&vfs, dir(), &pw("p"), &KdfParams::MICRO).expect("v1"));
    assert_eq!(
        inspect_keys_header(&vfs, dir()).expect("v1"),
        Some(KeysHeaderKind::V1)
    );
    assert!(matches!(
        KeyManager::create(&vfs, dir(), &pw("p"), &KdfParams::MICRO),
        Err(CryptoError::InvalidInput(_))
    ));
    assert!(matches!(
        open(&vfs, "p"),
        Err(CryptoError::Storage(
            ContextraError::UnsupportedStoreVersion { .. }
        ))
    ));

    let vfs = CrashVfs::new(CrashSeed(28));
    let store = create(&vfs, "p").expect("create");
    assert_eq!(store.store_id(), STORE_ID);
    assert_eq!(
        inspect_keys_header(&vfs, dir()).expect("v2"),
        Some(KeysHeaderKind::V2 {
            store_id: STORE_ID,
            epoch_kek_id: store.epoch_kek_id(),
        })
    );
    assert!(matches!(
        SubjectKeyStore::create(fs(&vfs), dir(), ctx(), &pw("p"), &KdfParams::MICRO, None),
        Err(CryptoError::InvalidInput(_))
    ));
}

#[test]
fn passphrase_pruefen_kennungen_und_recovery_entfernen() {
    let vfs = CrashVfs::new(CrashSeed(29));
    let mut store = create(&vfs, "p").expect("create");
    store.verify_passphrase(&pw("p")).expect("richtig");
    assert!(store.verify_passphrase(&pw("falsch")).is_err());

    let dek = store.ensure_key(KeyKind::Subject, &ALICE).expect("DEK");
    assert_eq!(store.id_of(KeyKind::Subject, dek), Some(ALICE));
    assert_eq!(store.id_of(KeyKind::Hold, dek), None);
    assert_eq!(
        store.ids(KeyKind::Subject).collect::<Vec<_>>(),
        [(ALICE, dek)]
    );
    let debug = format!("{store:?}");
    assert!(debug.contains("REDACTED"), "{debug}");

    let secret = store.enable_recovery().expect("Slot").as_hex().to_owned();
    store.remove_recovery().expect("entfernen");
    drop(store);
    assert!(SubjectKeyStore::recover(fs(&vfs), dir(), ctx(), &pw(&secret), 1).is_err());
    open(&vfs, "p").expect("Passphrase bleibt");
}

#[test]
fn schreibfehler_sperrt_die_instanz_und_alter_stand_bleibt() {
    let vfs = CrashVfs::new(CrashSeed(11));
    let mut store = create(&vfs, "p").expect("create");
    store.ensure_key(KeyKind::Subject, &ALICE).expect("DEK");
    let envelope = seal(&store, KeyKind::Subject, &ALICE).expect("seal");
    vfs.fail_sync(&dir().join("keys/subjects.kdb"), 0, ErrKind::Io);
    assert!(store.revoke(KeyKind::Subject, &ALICE).is_err());
    assert!(store.ensure_key(KeyKind::Subject, &BOB).is_err());
    drop(store);
    let restarted = vfs.restart(CrashPolicy::DropUnsynced);
    let store = open(&restarted, "p").expect("open");
    assert!(readable(&store, KeyKind::Subject, &ALICE, &envelope));
}

/// `fsyncgate`: Der neue Platz steht nach dem gescheiterten `fdatasync` nur im Seitencache. Das
/// Öffnen liest ihn, darf den alten aber erst nullen, wenn der neue wirklich auf dem Medium ist.
#[test]
fn nach_gescheitertem_fsync_nullt_oeffnen_nicht_den_letzten_dauerhaften_stand() {
    let vfs = CrashVfs::new(CrashSeed(13));
    let mut store = create(&vfs, "p").expect("create");
    store.ensure_key(KeyKind::Subject, &BOB).expect("DEK");
    let bob = seal(&store, KeyKind::Subject, &BOB).expect("seal");
    vfs.fail_sync_and_drop_dirty(&dir().join("keys/subjects.kdb"), 0);
    assert!(store.ensure_key(KeyKind::Subject, &ALICE).is_err());
    drop(store);
    // Neuer Prozess, gleicher Seitencache; danach Stromausfall.
    drop(open(&vfs, "p").expect("open"));
    let restarted = vfs.restart(CrashPolicy::DropUnsynced);
    let store = open(&restarted, "p").expect("open nach Stromausfall");
    assert!(readable(&store, KeyKind::Subject, &BOB, &bob));
    assert_eq!(zero_slots(&restarted), 1);
}

/// Jeder Absturzpunkt von Anlegen, Schlüsselanlage, Widerruf, Verankern und Überschreiben:
/// Danach ist genau der alte oder der neue Stand zu finden.
#[test]
fn absturz_nach_jedem_schritt_des_widerrufs() {
    let report = for_each_crash_point(
        |v| {
            let v = v.clone();
            Scenario::new(move || {
                let mut store = create(&v, "p")?;
                store.ensure_key(KeyKind::Subject, &BOB).map_err(text)?;
                store.ensure_key(KeyKind::Subject, &ALICE).map_err(text)?;
                v.mark("vor-widerruf");
                let _ = store.revoke(KeyKind::Subject, &ALICE).map_err(text)?;
                anchor(&v, &mut store)
            })
        },
        &policies(),
        |r, point| {
            let anchored = manifest_epoch(r);
            if !r.exists(&dir().join("keys.hdr")).map_err(text)? {
                return if anchored == 0 {
                    Ok(())
                } else {
                    Err("MANIFEST ohne keys.hdr".into())
                };
            }
            let mut store = open(r, "p").map_err(text)?;
            let epoch = store.epoch_kek_id();
            let alice = store.find(KeyKind::Subject, &ALICE);
            let bob = store.find(KeyKind::Subject, &BOB);
            if epoch == 2 && (alice.is_some() || bob.is_none()) {
                return Err(format!("neuer Stand unvollständig (n={})", point.n));
            }
            anchor(r, &mut store)?;
            drop(store);
            open(r, "p").map_err(text)?;
            if zero_slots(r) != 1 {
                return Err(format!("zweiter Platz nicht überschrieben (n={})", point.n));
            }
            Ok(())
        },
    )
    .expect("Absturzschleife");
    assert!(report.total_ops > 10);
}

#[test]
fn absturz_beim_passphrasenwechsel_laesst_genau_eine_passphrase() {
    for_each_crash_point(
        |v| {
            let v = v.clone();
            Scenario::new(move || {
                let mut store = create(&v, "alt")?;
                let _ = store.change_passphrase(&pw("neu")).map_err(text)?;
                anchor(&v, &mut store)
            })
        },
        &policies(),
        |r, point| {
            if !r.exists(&dir().join("keys.hdr")).map_err(text)? {
                return Ok(());
            }
            match (open(r, "alt").is_ok(), open(r, "neu").is_ok()) {
                (true, false) | (false, true) => Ok(()),
                both => Err(format!("alt/neu = {both:?} (n={})", point.n)),
            }
        },
    )
    .expect("Absturzschleife");
}

#[test]
fn migration_von_v1_an_jedem_absturzpunkt() {
    for_each_crash_point(
        |v| {
            let v = v.clone();
            Scenario::new(move || {
                prepare(&v)?;
                let old =
                    KeyManager::create(&v, dir(), &pw("p"), &KdfParams::MICRO).map_err(text)?;
                let (ct, nonce) = old.encrypt_auto_nonce(b"bestand").map_err(text)?;
                let mut saved = nonce.to_vec();
                saved.extend_from_slice(&ct);
                v.write_atomic(&dir().join("daten"), &saved).map_err(text)?;
                let mut store =
                    SubjectKeyStore::migrate_v1(fs(&v), dir(), ctx(), &pw("p"), 0).map_err(text)?;
                anchor(&v, &mut store)
            })
        },
        &policies(),
        |r, point| {
            if !r.exists(&dir().join("daten")).map_err(text)? {
                return Ok(());
            }
            let saved = r.read(&dir().join("daten")).map_err(text)?;
            let (nonce, ct) = saved.split_first_chunk::<12>().ok_or("Daten")?;
            let header = r.read(&dir().join("keys.hdr")).map_err(text)?;
            let km = if header.starts_with(b"CKH1") {
                KeyManager::unlock(r, dir(), &pw("p")).map_err(text)?
            } else {
                open(r, "p")
                    .map_err(text)?
                    .store_key_manager()
                    .map_err(text)?
            };
            let plain = km.decrypt_auto_nonce(ct, nonce).map_err(text)?;
            if plain == b"bestand" {
                Ok(())
            } else {
                Err(format!("Store-DEK verloren (n={})", point.n))
            }
        },
    )
    .expect("Absturzschleife");
}

#[test]
fn migration_bei_vorhandener_manifest_epoche_wird_abgelehnt() {
    let vfs = CrashVfs::new(CrashSeed(12));
    prepare(&vfs).expect("Verzeichnis");
    KeyManager::create(&vfs, dir(), &pw("p"), &KdfParams::MICRO).expect("v1");
    let r = SubjectKeyStore::migrate_v1(fs(&vfs), dir(), ctx(), &pw("p"), 3);
    assert!(matches!(r, Err(CryptoError::IntegrityViolation)), "{r:?}");
}

#[test]
fn anlegen_ersetzt_eine_vorhandene_tabelle_nur_mit_ausdruecklicher_aussage() {
    let vfs = CrashVfs::new(CrashSeed(14));
    drop(create(&vfs, "p").expect("create"));
    vfs.remove_file(&dir().join("keys.hdr")).expect("entfernen");
    let before = file(&vfs, "keys/subjects.kdb");
    let again = |unanchored| {
        SubjectKeyStore::create(
            fs(&vfs),
            dir(),
            ctx(),
            &pw("p"),
            &KdfParams::MICRO,
            unanchored,
        )
    };
    assert!(matches!(again(None), Err(CryptoError::SubjectKeysExist)));
    assert_eq!(file(&vfs, "keys/subjects.kdb"), before);
    assert!(!vfs.exists(&dir().join("keys.hdr")).expect("exists"));
    // Ein `MANIFEST` mit Epoche liefert die Aussage nicht.
    assert!(NoAnchoredEpoch::from_manifest(manifest_epoch(&vfs)).is_none());
    // Abgebrochenes Anlegen: ohne verankerte Epoche darf die Tabelle weichen.
    drop(again(NoAnchoredEpoch::from_manifest(0)).expect("neu anlegen"));
    assert_ne!(file(&vfs, "keys/subjects.kdb"), before);
}
