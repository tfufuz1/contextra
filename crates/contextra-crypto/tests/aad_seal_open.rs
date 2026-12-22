//! AP2: `seal`/`open` binden den Kontext; Tausch → `IntegrityViolation`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
use contextra_crypto::{Aad, CryptoError, Domain, KeyManager, MAX_SEALS_PER_KEY};

fn km() -> KeyManager {
    KeyManager::try_new("pw", b"salt-salt-salt-salt").expect("km") // expect: Test
}
fn aad(file: &[u8], pos: u64) -> Aad<'_> {
    Aad {
        domain: Domain::Sst,
        store_id: [7; 16],
        format_version: 9,
        class: b"data",
        file,
        position: pos,
    }
}

#[test]
fn roundtrip_und_tausch() {
    let k = km().domain_key(Domain::Sst).expect("dk"); // expect: Test
    let s = k.seal(&aad(b"a.sst", 0), b"hallo").expect("seal"); // expect: Test
    assert_eq!(
        k.open_sealed(&aad(b"a.sst", 0), &s).expect("open"),
        b"hallo"
    ); // expect: Test
    for bad in [
        aad(b"b.sst", 0),
        aad(b"a.sst", 1),
        Aad {
            store_id: [8; 16],
            ..aad(b"a.sst", 0)
        },
        Aad {
            format_version: 10,
            ..aad(b"a.sst", 0)
        },
        Aad {
            class: b"idx",
            ..aad(b"a.sst", 0)
        },
    ] {
        assert!(matches!(
            k.open_sealed(&bad, &s),
            Err(CryptoError::IntegrityViolation)
        ));
    }
    let mut t = s.clone();
    *t.last_mut().unwrap() ^= 1;
    assert!(matches!(
        k.open_sealed(&aad(b"a.sst", 0), &t),
        Err(CryptoError::IntegrityViolation)
    ));
    assert!(matches!(
        k.open_sealed(&aad(b"a.sst", 0), &s[..10]),
        Err(CryptoError::IntegrityViolation)
    ));
}

#[test]
fn domaenen_getrennt_und_dek_versiegelt_nicht() {
    let root = km();
    assert!(root.seal(&aad(b"a", 0), b"x").is_err());
    let sst = root.domain_key(Domain::Sst).expect("a"); // expect: Test
    let wal = root.domain_key(Domain::Wal).expect("b"); // expect: Test
    let s = sst.seal(&aad(b"a", 0), b"x").expect("s"); // expect: Test
    assert!(wal.open_sealed(&aad(b"a", 0), &s).is_err());
    let w = Aad {
        domain: Domain::Wal,
        ..aad(b"a", 0)
    };
    assert!(wal.open_sealed(&w, &s).is_err());
}

#[test]
fn zaehlergrenze() {
    assert_eq!(MAX_SEALS_PER_KEY, 1 << 30);
}
