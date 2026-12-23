//! `B-301` (`D-216`): Löschnachweis v4, kanonisches TLV und Vertrauensanker.

use contextra_crypto::{
    CryptoError, DeletionProofInput, DeletionProofV4, ProofException, GUARANTEE_CRYPTO_ERASED,
    GUARANTEE_GATED, GUARANTEE_HW_ROOT_BACKED, GUARANTEE_PURGED, GUARANTEE_RESTRICTED_LEGAL_HOLD,
};
use ed25519_dalek::{Signer, SigningKey};

const SEED: [u8; 32] = [7; 32];
const STORE: [u8; 16] = [3; 16];
const BASE: u32 = GUARANTEE_GATED | GUARANTEE_PURGED;

fn public(seed: &[u8; 32]) -> [u8; 32] {
    SigningKey::from_bytes(seed).verifying_key().to_bytes()
}

fn input() -> DeletionProofInput {
    DeletionProofInput {
        erasure_id: [1; 16],
        store_id: STORE,
        subject_hash: [2; 32],
        gated_seq: 10,
        purged_seq: 12,
        key_epoch: 2,
        guarantee_flags: BASE,
        timestamp_utc_ms: 1_700_000_000_000,
        witness_merkle_root: [4; 32],
        exceptions: Vec::new(),
    }
}

fn verify(bytes: &[u8]) -> Result<DeletionProofV4, CryptoError> {
    DeletionProofV4::decode_and_verify(bytes, &public(&SEED), &STORE)
}

fn exception(code: u8, fill: u8) -> ProofException {
    ProofException {
        code,
        detail_hash: [fill; 32],
    }
}

/// Unterschreibt veränderte TLVs neu, damit nur die Formatprüfung ablehnen kann.
fn resign(mut bytes: Vec<u8>) -> Vec<u8> {
    bytes.truncate(bytes.len() - 67);
    let message = [b"CTX-DEL-PROOF-V4".as_slice(), &bytes].concat();
    let signature = SigningKey::from_bytes(&SEED).sign(&message);
    bytes.extend_from_slice(&[0x0D, 64, 0]);
    bytes.extend_from_slice(&signature.to_bytes());
    bytes
}

fn invalid_format(bytes: &[u8]) -> bool {
    matches!(verify(bytes), Err(CryptoError::InvalidInput(_)))
}

#[test]
fn beleg_ist_270_byte_und_pruefbar() {
    let proof = DeletionProofV4::sign(&SEED, input()).expect("sign");
    assert_eq!(proof.as_bytes().len(), 270);
    assert_eq!(verify(proof.as_bytes()).expect("verify"), proof);
    assert_eq!(resign(proof.as_bytes().to_vec()), proof.as_bytes());
}

#[test]
fn gleicher_sachverhalt_ergibt_gleiche_bytes() {
    let mut a = input();
    a.exceptions = vec![exception(3, 9), exception(1, 8)];
    let mut b = input();
    b.exceptions = vec![exception(1, 8), exception(3, 9)];
    let a = DeletionProofV4::sign(&SEED, a).expect("a");
    let b = DeletionProofV4::sign(&SEED, b).expect("b");
    assert_eq!(a.as_bytes(), b.as_bytes());
}

#[test]
fn fremder_schluessel_und_fremder_store_werden_abgelehnt() {
    let foreign = DeletionProofV4::sign(&[8; 32], input()).expect("fremd");
    assert!(matches!(
        verify(foreign.as_bytes()),
        Err(CryptoError::IntegrityViolation)
    ));
    let own = DeletionProofV4::sign(&SEED, input()).expect("eigen");
    assert!(matches!(
        DeletionProofV4::decode_and_verify(own.as_bytes(), &public(&SEED), &[9; 16]),
        Err(CryptoError::IntegrityViolation)
    ));
    // Fremd unterschrieben, aber mit dem erwarteten Schlüssel im Tag 0x0C.
    let mut forged = foreign.as_bytes().to_vec();
    forged[171..203].copy_from_slice(&public(&SEED));
    assert!(matches!(
        verify(&forged),
        Err(CryptoError::IntegrityViolation)
    ));
}

#[test]
fn jedes_veraenderte_byte_und_jede_kuerzung_scheitert() {
    let proof = DeletionProofV4::sign(&SEED, input()).expect("sign");
    let bytes = proof.as_bytes();
    for i in 0..bytes.len() {
        let mut bad = bytes.to_vec();
        bad[i] ^= 1;
        assert!(verify(&bad).is_err(), "Byte {i}");
        assert!(verify(&bytes[..i]).is_err(), "Länge {i}");
    }
}

#[test]
fn vertauschte_tags_unbekanntes_tag_und_ein_byte_zu_viel() {
    let bytes = DeletionProofV4::sign(&SEED, input())
        .expect("sign")
        .as_bytes()
        .to_vec();
    // Tags 0x02 und 0x03 (je 19 Byte, ab Offset 4) tauschen.
    let mut swapped = bytes.clone();
    swapped[4..23].copy_from_slice(&bytes[23..42]);
    swapped[23..42].copy_from_slice(&bytes[4..23]);
    assert!(invalid_format(&resign(swapped)));
    let mut unknown = bytes.clone();
    unknown[4] = 0x7F;
    assert!(invalid_format(&resign(unknown)));
    let mut longer = bytes;
    longer.push(0);
    assert!(invalid_format(&longer));
}

#[test]
fn unzulaessige_flags_und_reihenfolge_werden_weder_unterschrieben_noch_angenommen() {
    let cases = [
        0,
        GUARANTEE_GATED,
        GUARANTEE_PURGED,
        BASE | GUARANTEE_HW_ROOT_BACKED,
        BASE | GUARANTEE_RESTRICTED_LEGAL_HOLD,
        BASE | (1 << 5),
    ];
    let valid = DeletionProofV4::sign(&SEED, input()).expect("sign");
    for flags in cases {
        let mut bad = input();
        bad.guarantee_flags = flags;
        assert!(
            DeletionProofV4::sign(&SEED, bad).is_err(),
            "sign {flags:#x}"
        );
        let mut bytes = valid.as_bytes().to_vec();
        // Wert von Tag 0x08: Offset 113..117.
        bytes[113..117].copy_from_slice(&flags.to_le_bytes());
        assert!(invalid_format(&resign(bytes)), "verify {flags:#x}");
    }
    let mut hold_without_flag = input();
    hold_without_flag.exceptions = vec![exception(2, 1)];
    assert!(DeletionProofV4::sign(&SEED, hold_without_flag).is_err());
    let mut duplicate = input();
    duplicate.exceptions = vec![exception(1, 1), exception(1, 1)];
    assert!(DeletionProofV4::sign(&SEED, duplicate).is_err());
    let mut backwards = input();
    backwards.purged_seq = 9;
    assert!(DeletionProofV4::sign(&SEED, backwards).is_err());
    let mut full = input();
    full.guarantee_flags =
        BASE | GUARANTEE_CRYPTO_ERASED | GUARANTEE_HW_ROOT_BACKED | GUARANTEE_RESTRICTED_LEGAL_HOLD;
    full.exceptions = vec![exception(2, 1)];
    let full = DeletionProofV4::sign(&SEED, full).expect("zulässig");
    assert_eq!(verify(full.as_bytes()).expect("verify"), full);
}
