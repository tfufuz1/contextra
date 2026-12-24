//! Decoder dürfen einem Elementzähler von der Platte nicht trauen: Ein Zähler von `u32::MAX`
//! bei gültigen Prüfsummen muss einen typisierten Fehler ergeben und darf keine Reservierung
//! im Gigabyte-Bereich (Prozess-Abort) auslösen.

use bytes::Bytes;
use contextra_store::csg2::{
    decode_csg2_text, decode_csg2_vis, encode_csg2_container, Csg2Header, Csg2Kind,
};
use contextra_types::{CatalogColId, GenerationId, TenantId};

fn container(kind: Csg2Kind, payload: &[u8]) -> Bytes {
    let header = Csg2Header {
        kind,
        version: 0,
        flags: 0,
        tenant: TenantId(1),
        col: CatalogColId(1),
        gen: GenerationId(1),
        slot_lo: 0,
        slot_hi: 0,
        dim: 0,
        count: 0,
        blocks: 0,
        block_size: 0,
    };
    Bytes::from(encode_csg2_container(header, payload, None).unwrap().0)
}

fn words(values: &[u32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

#[test]
fn zaehler_csg2_text_dokumentlaengen() {
    let bytes = container(Csg2Kind::Text, &words(&[u32::MAX]));
    assert!(decode_csg2_text(bytes, "t", None).is_err());
}

#[test]
fn zaehler_csg2_text_terme() {
    let bytes = container(Csg2Kind::Text, &words(&[0, u32::MAX]));
    assert!(decode_csg2_text(bytes, "t", None).is_err());
}

#[test]
fn zaehler_csg2_text_posting_liste() {
    // Keine Dokumentlängen, ein Term der Länge 0, Liste mit u32::MAX Einträgen.
    let bytes = container(Csg2Kind::Text, &words(&[0, 1, 0, u32::MAX]));
    assert!(decode_csg2_text(bytes, "t", None).is_err());
}

#[test]
fn zaehler_csg2_vis() {
    let bytes = container(Csg2Kind::Vis, &words(&[u32::MAX]));
    assert!(decode_csg2_vis(bytes, "v", None).is_err());
}
