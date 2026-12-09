//! Schritt 2 (`AU-S02b`): Passphrase nur als `SecretString`, `open` mit Kopf.

use contextra_crypto::{KdfParams, KeyManager, KeysHeader, SecretString};

fn schneller_kopf() -> KeysHeader {
    KeysHeader {
        salt: b"salt-fuer-den-test-0123456789ab".to_vec(),
        params: KdfParams {
            m_kib: 8 * 1024,
            t_cost: 1,
            p_cost: 1,
        },
    }
}

#[test]
fn open_ist_deterministisch_und_trennt_passphrasen() {
    let hdr = schneller_kopf();
    let a = KeyManager::open(SecretString::new("richtig".to_owned()), &hdr).expect("a");
    let b = KeyManager::open(SecretString::new("richtig".to_owned()), &hdr).expect("b");
    let c = KeyManager::open(SecretString::new("falsch".to_owned()), &hdr).expect("c");
    let (ct, nonce) = a.encrypt_auto_nonce(b"nutzlast").expect("seal");
    assert_eq!(
        b.decrypt_auto_nonce(&ct, &nonce).expect("open"),
        b"nutzlast"
    );
    assert!(c.decrypt_auto_nonce(&ct, &nonce).is_err());
}

#[test]
fn leere_passphrase_wird_abgelehnt() {
    let r = KeyManager::open(SecretString::new(String::new()), &schneller_kopf());
    assert!(r.is_err());
}

#[test]
fn debug_zeigt_kein_geheimnis() {
    let s = SecretString::new("sehr-geheim-123".to_owned());
    let text = format!("{s:?}");
    assert!(!text.contains("sehr-geheim"), "{text}");
}
