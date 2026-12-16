use contextra_store::tenant_codec::TenantKeyCodec;
use contextra_types::{CollectionId, DocId, TenantId};
use proptest::prelude::*;

proptest! {
    #[test]
    fn prop_tenant_codec_chunk_key_injective(
        tenant_val in 1u64..10000,
        col_val in 0u64..10000,
        doc_val in 0u64..10000,
    ) {
        let tenant = TenantId::try_new(tenant_val).unwrap();
        let col = CollectionId(col_val);
        let doc = DocId::from(doc_val);
        let codec = TenantKeyCodec::new(tenant);

        let encoded = codec.encode_chunk_key(&col, doc);
        let decoded = TenantKeyCodec::decode_chunk_key(&encoded);

        prop_assert_eq!(decoded, Some((tenant, col, doc)));
    }
}

/// INV-TENANT-2: Ein Schlüssel darf nur dann Mandant N zugeordnet werden, wenn er
/// auch unter dessen `scan_prefix` liegt. `u64::from_str` nimmt `+7` und `07` an.
#[test]
fn decode_tenant_id_lehnt_nichtkanonische_zahlen_ab() {
    for key in [
        &b"t:07:x"[..],
        b"t:+7:x",
        b"t:007:x",
        b"t:+007:x",
        b"t:-7:x",
        b"t: 7:x",
        b"t::x",
        b"t:18446744073709551616:x",
    ] {
        assert_eq!(
            TenantKeyCodec::decode_tenant_id(key),
            None,
            "{:?}",
            String::from_utf8_lossy(key)
        );
    }
}

#[test]
fn decode_chunk_key_lehnt_nichtkanonische_und_verstuemmelte_schluessel_ab() {
    for key in [
        &b"t:07:42:chunk:9"[..],
        b"t:+7:42:chunk:9",
        b"t:7:042:chunk:9",
        b"t:7:+42:chunk:9",
        b"t:7:42:chunk:09",
        b"t:7:42:chunk:+9",
        b"t:7:42:chunk:",
        b"t:7:42:chunk",
        b"t:7:42:chunk:9:",
        b"t:7:42:chunk:9:x",
        b"t:7:42:CHUNK:9",
        b"t:7:42:meta:9",
        b"t:0:42:chunk:9",
        b"T:7:42:chunk:9",
        b"7:42:chunk:9",
        b"t:7::chunk:9",
        b"t:7:42:chunk:\xff",
        b"",
    ] {
        assert_eq!(
            TenantKeyCodec::decode_chunk_key(key),
            None,
            "{:?}",
            String::from_utf8_lossy(key)
        );
    }
}

#[test]
fn chunk_key_roundtrip_an_den_wertgrenzen() {
    for t in [1, 9, 10, u64::MAX] {
        for c in [0, 1, 10, u64::MAX] {
            for d in [0, 1, 10, u64::MAX] {
                let tenant = TenantId::try_new(t).unwrap();
                let key =
                    TenantKeyCodec::new(tenant).encode_chunk_key(&CollectionId(c), DocId::from(d));
                assert_eq!(
                    TenantKeyCodec::decode_chunk_key(&key),
                    Some((tenant, CollectionId(c), DocId::from(d)))
                );
            }
        }
    }
}

proptest! {
    /// Alles, was der Decoder annimmt, ist byteidentisch mit dem, was der Encoder erzeugt.
    #[test]
    fn prop_angenommene_chunk_keys_sind_kanonisch(
        key in "t:[+0]{0,2}[0-9]{1,3}:[+0]{0,2}[0-9]{1,3}:chunk:[+0]{0,2}[0-9]{1,3}"
    ) {
        if let Some((t, c, d)) = TenantKeyCodec::decode_chunk_key(key.as_bytes()) {
            prop_assert_eq!(TenantKeyCodec::new(t).encode_chunk_key(&c, d), key.as_bytes());
        }
    }
}
