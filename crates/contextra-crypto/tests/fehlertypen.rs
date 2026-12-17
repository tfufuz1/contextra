//! Fehlertypen der AEAD-Prüfung (F8): Jede fehlgeschlagene Authentifizierung ist eine
//! `IntegrityViolation`, unabhängig davon, welches Feld manipuliert wurde.

use contextra_crypto::{CryptoError, KeyManager};

#[test]
fn falsche_aad_chiffrat_tag_und_nonce_sind_integrity_violation() {
    let km = KeyManager::try_new("fehlertypen-passphrase", b"fehlertypen-salt").unwrap();
    let nonce = [7u8; 12];
    let (ct, tag) = km
        .encrypt_with_nonce_and_aad(&nonce, b"richtig", b"nutzdaten")
        .unwrap();

    let mut ct_falsch = ct.clone();
    ct_falsch[0] ^= 1;
    let mut tag_falsch = tag;
    tag_falsch[0] ^= 1;

    let faelle = [
        km.decrypt_with_nonce_and_aad(&nonce, b"falsch", &ct, &tag),
        km.decrypt_with_nonce_and_aad(&nonce, b"richtig", &ct_falsch, &tag),
        km.decrypt_with_nonce_and_aad(&nonce, b"richtig", &ct, &tag_falsch),
        km.decrypt_with_nonce_and_aad(&[8u8; 12], b"richtig", &ct, &tag),
    ];
    for fall in faelle {
        assert!(
            matches!(fall, Err(CryptoError::IntegrityViolation)),
            "{:?}",
            fall.err()
        );
    }
}
