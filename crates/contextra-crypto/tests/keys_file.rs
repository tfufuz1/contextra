//! Schritt 4 (`D-63`, `W-92`): `keys.hdr` mit verpacktem DEK und Passphrasenwechsel.

use std::path::Path;

use contextra_crypto::{CryptoError, KdfParams, KeyManager, SecretString};
use contextra_ports::Vfs;
use contextra_testkit::crash_vfs::{
    for_each_crash_point, CrashPolicy, CrashSeed, CrashVfs, Scenario,
};
use contextra_types::ContextraError;

/// Billigste Kosten, die ein neuer Store annimmt.
const SCHNELL: KdfParams = KdfParams::MICRO;

fn pw(s: &str) -> SecretString {
    SecretString::new(s.to_owned())
}

fn dir() -> &'static Path {
    Path::new("/store")
}

/// Verzeichnis dauerhaft anlegen, wie es der Store vor `create` tut.
fn bereite_vor(vfs: &CrashVfs) -> Result<(), String> {
    let e = |e: ContextraError| e.to_string();
    vfs.create_dir_all(dir()).map_err(e)?;
    vfs.sync_dir(Path::new("/")).map_err(e)
}

#[test]
fn anlegen_und_entsperren_liefern_denselben_dek() {
    let vfs = CrashVfs::new(CrashSeed(1));
    bereite_vor(&vfs).expect("Verzeichnis");
    let a = KeyManager::create(&vfs, dir(), &pw("alt"), &SCHNELL).expect("create");
    let (ct, nonce) = a.encrypt_auto_nonce(b"daten").expect("seal");
    let b = KeyManager::unlock(&vfs, dir(), &pw("alt")).expect("unlock");
    assert_eq!(b.decrypt_auto_nonce(&ct, &nonce).expect("open"), b"daten");
    let datei = vfs.read(&dir().join("keys.hdr")).expect("Datei");
    assert_eq!(datei.len(), 94);
    assert_eq!(&datei[..4], b"CKH1");
}

#[test]
fn falsche_passphrase_ist_input_fehler_ohne_hinweis() {
    let vfs = CrashVfs::new(CrashSeed(2));
    bereite_vor(&vfs).expect("Verzeichnis");
    KeyManager::create(&vfs, dir(), &pw("richtig"), &SCHNELL).expect("create");
    let falsch = KeyManager::unlock(&vfs, dir(), &pw("falsch")).expect_err("falsch");
    assert!(matches!(falsch, CryptoError::InvalidInput(_)), "{falsch:?}");
    let ContextraError::InvalidInput(_) = ContextraError::from(falsch) else {
        panic!("Klasse Input erwartet");
    };
}

#[test]
fn fehlende_datei_ist_unsupported_store_version() {
    let vfs = CrashVfs::new(CrashSeed(3));
    bereite_vor(&vfs).expect("Verzeichnis");
    let e = KeyManager::unlock(&vfs, dir(), &pw("x")).expect_err("fehlt");
    assert!(
        matches!(
            e,
            CryptoError::Storage(ContextraError::UnsupportedStoreVersion { .. })
        ),
        "{e:?}"
    );
}

#[test]
fn beschaedigte_datei_wird_abgelehnt() {
    let vfs = CrashVfs::new(CrashSeed(4));
    bereite_vor(&vfs).expect("Verzeichnis");
    KeyManager::create(&vfs, dir(), &pw("p"), &SCHNELL).expect("create");
    let pfad = dir().join("keys.hdr");
    let mut b = vfs.read(&pfad).expect("lesen");
    b[50] ^= 1;
    vfs.write_atomic(&pfad, &b).expect("schreiben");
    assert!(KeyManager::unlock(&vfs, dir(), &pw("p")).is_err());
}

#[test]
fn passphrasenwechsel_behaelt_den_dek() {
    let vfs = CrashVfs::new(CrashSeed(5));
    bereite_vor(&vfs).expect("Verzeichnis");
    let a = KeyManager::create(&vfs, dir(), &pw("alt"), &SCHNELL).expect("create");
    let (ct, nonce) = a.encrypt_auto_nonce(b"daten").expect("seal");
    KeyManager::change_passphrase(&vfs, dir(), &pw("alt"), pw("neu")).expect("wechsel");
    assert!(KeyManager::unlock(&vfs, dir(), &pw("alt")).is_err());
    let b = KeyManager::unlock(&vfs, dir(), &pw("neu")).expect("neu");
    assert_eq!(b.decrypt_auto_nonce(&ct, &nonce).expect("open"), b"daten");
}

#[test]
fn falsche_alte_passphrase_laesst_datei_unveraendert() {
    let vfs = CrashVfs::new(CrashSeed(6));
    bereite_vor(&vfs).expect("Verzeichnis");
    KeyManager::create(&vfs, dir(), &pw("alt"), &SCHNELL).expect("create");
    let vorher = vfs.read(&dir().join("keys.hdr")).expect("lesen");
    assert!(KeyManager::change_passphrase(&vfs, dir(), &pw("falsch"), pw("neu")).is_err());
    assert_eq!(vfs.read(&dir().join("keys.hdr")).expect("lesen"), vorher);
}

/// Absturz an jeder Operation: danach öffnet die alte oder die neue Passphrase, nie keine.
#[test]
fn absturz_beim_passphrasenwechsel_laesst_alt_oder_neu_offen() {
    let e = |e: CryptoError| e.to_string();
    // Operationen bis zum Ende des Anlegens bestimmen (ab dort muss die Datei existieren).
    let referenz = CrashVfs::new(CrashSeed(0xC0DE));
    bereite_vor(&referenz).expect("Verzeichnis");
    KeyManager::create(&referenz, dir(), &pw("alt"), &SCHNELL).expect("referenz");
    let ops_anlegen = referenz.op_count();

    let policies = [
        CrashPolicy::DropUnsynced,
        CrashPolicy::TornTail { sector: 1 },
        CrashPolicy::PartialNamespace,
        CrashPolicy::KeepAll,
    ];
    let report = for_each_crash_point(
        |v| {
            let v = v.clone();
            Scenario::new(move || {
                bereite_vor(&v)?;
                KeyManager::create(&v, dir(), &pw("alt"), &SCHNELL).map_err(e)?;
                KeyManager::change_passphrase(&v, dir(), &pw("alt"), pw("neu")).map_err(e)?;
                Ok(())
            })
        },
        &policies,
        |r, punkt| {
            let alt = KeyManager::unlock(r, dir(), &pw("alt")).is_ok();
            let neu = KeyManager::unlock(r, dir(), &pw("neu")).is_ok();
            if alt && neu {
                return Err("beide Passphrasen öffnen".into());
            }
            if punkt.n >= ops_anlegen && !(alt || neu) {
                return Err(format!(
                    "nach Anlegen: keine Passphrase öffnet (n={})",
                    punkt.n
                ));
            }
            Ok(())
        },
    )
    .expect("Crash-Schleife");
    assert!(report.runs > 0);
}

/// Zwei gleichzeitige Wechsel mit derselben alten Passphrase: höchstens einer darf Erfolg melden,
/// und dessen neue Passphrase muss öffnen.
#[test]
fn gleichzeitige_wechsel_melden_nur_einen_erfolg() {
    const LANGSAM: KdfParams = KdfParams {
        m_kib: 19 * 1024,
        t_cost: 4,
        p_cost: 1,
    };
    let vfs = CrashVfs::new(CrashSeed(7));
    bereite_vor(&vfs).expect("Verzeichnis");
    KeyManager::create(&vfs, dir(), &pw("alt"), &LANGSAM).expect("create");
    let start = std::sync::Barrier::new(2);
    let erfolg: Vec<bool> = std::thread::scope(|s| {
        let laeufe: Vec<_> = ["neu-a", "neu-b"]
            .into_iter()
            .map(|neu| {
                let (vfs, start) = (&vfs, &start);
                s.spawn(move || {
                    start.wait();
                    KeyManager::change_passphrase(vfs, dir(), &pw("alt"), pw(neu)).is_ok()
                })
            })
            .collect();
        laeufe
            .into_iter()
            .map(|l| l.join().expect("Thread"))
            .collect()
    });
    assert_eq!(erfolg.iter().filter(|ok| **ok).count(), 1, "{erfolg:?}");
    for (neu, ok) in ["neu-a", "neu-b"].into_iter().zip(erfolg) {
        assert_eq!(
            KeyManager::unlock(&vfs, dir(), &pw(neu)).is_ok(),
            ok,
            "{neu}"
        );
    }
}

fn hex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).expect("Hex"))
        .collect()
}

/// `keys.hdr` und Chiffrat, erzeugt mit dem Stand `6dcb1f4a2` (`DEFAULT` noch `p = 1`):
/// Bestände öffnen mit ihren gespeicherten Kosten, auch nach einem Passphrasenwechsel.
#[test]
fn bestand_mit_p1_oeffnet_weiter() {
    let kopf = hex("434b4831010000010003000000018187ef3b9fbc668ad50ea16b2565c80ce375010cd99d0f0b11164c539535c7e10acc75b28d19d9168c2ee834e0de9085bf4d9ed65cb79031307843bd31fa4130ab454ab23600e3e0eacf8aa2411f3e03");
    let chiffrat =
        hex("ac20a17246169e14de9332b6f422d3f0d8e2675d447ac032fdbcb5a1dc2b7d43f5d8225f90d61b4644");
    let nonce: [u8; 12] = hex("8ad959a17fd6fe3587cbbab5").try_into().expect("Nonce");
    let vfs = CrashVfs::new(CrashSeed(8));
    bereite_vor(&vfs).expect("Verzeichnis");
    let pfad = dir().join("keys.hdr");
    vfs.write_atomic_private(&pfad, &kopf).expect("Bestand");
    let pruefe = |passphrase: &str| {
        let km = KeyManager::unlock(&vfs, dir(), &pw(passphrase)).expect("öffnet");
        assert_eq!(
            km.decrypt_auto_nonce(&chiffrat, &nonce).expect("Daten"),
            b"daten aus dem alten stand"
        );
    };
    pruefe("alter-bestand");
    KeyManager::change_passphrase(&vfs, dir(), &pw("alter-bestand"), pw("neu")).expect("Wechsel");
    pruefe("neu");
    let neu = vfs.read(&pfad).expect("lesen");
    assert_eq!(neu.get(5..14), kopf.get(5..14), "Kosten bleiben erhalten");
}

/// Die Untergrenze gilt nur beim Anlegen; `bestand_mit_p1_oeffnet_weiter` belegt, dass Bestände
/// unter anderen Kosten weiter öffnen.
#[test]
fn zu_schwache_kosten_legen_keinen_store_an() {
    let vfs = CrashVfs::new(CrashSeed(10));
    bereite_vor(&vfs).expect("Verzeichnis");
    for schwach in [
        KdfParams {
            m_kib: 19 * 1024 - 1,
            ..KdfParams::MICRO
        },
        KdfParams {
            t_cost: 2,
            ..KdfParams::MICRO
        },
    ] {
        let r = KeyManager::create(&vfs, dir(), &pw("p"), &schwach);
        assert!(matches!(r, Err(CryptoError::InvalidInput(_))), "{r:?}");
    }
    assert!(!vfs.exists(&dir().join("keys.hdr")).expect("exists"));
}

#[test]
fn neuer_store_traegt_die_kosten_aus_spec_9_1() {
    let vfs = CrashVfs::new(CrashSeed(9));
    bereite_vor(&vfs).expect("Verzeichnis");
    KeyManager::create(&vfs, dir(), &pw("p"), &KdfParams::DEFAULT).expect("create");
    let kopf = vfs.read(&dir().join("keys.hdr")).expect("lesen");
    // m = 65 536 KiB, t = 3, p = 4 (little-endian, ab Byte 5).
    assert_eq!(kopf.get(5..14), Some(&[0, 0, 1, 0, 3, 0, 0, 0, 4][..]));
}
