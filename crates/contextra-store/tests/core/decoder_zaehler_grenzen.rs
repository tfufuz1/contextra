//! Decoder dürfen einem Elementzähler von der Platte nicht trauen: Ein Zähler von `u32::MAX`
//! bei gültigen Prüfsummen muss einen typisierten Fehler ergeben und darf keine Reservierung
//! im Gigabyte-Bereich (Prozess-Abort) auslösen. Dazu Randfälle des `VisTable`-Snapshots.

use bytes::Bytes;
use contextra_ports::FrozenCollectionView;
use contextra_store::csg2::{
    decode_csg2_text, decode_csg2_vis, encode_csg2_container, Csg2Header, Csg2Kind,
};
use contextra_store::vis_table::{
    decode_vis_table_snapshot, encode_vis_table_snapshot, DecodedVisCollection,
};
use contextra_types::{CatalogColId, ChunkSlot, CommitSeq, GenerationId, TenantId};

/// Snapshot-Frame mit beliebigem Rumpf und korrekter CRC.
fn vtab_frame(body: &[u8]) -> Vec<u8> {
    let leer = encode_vis_table_snapshot(&[]).unwrap();
    let mut out = leer[..5].to_vec();
    out.extend_from_slice(body);
    out.extend_from_slice(&crc32fast::hash(body).to_le_bytes());
    out
}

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
fn zaehler_vis_table_collections() {
    assert!(decode_vis_table_snapshot(&vtab_frame(&words(&[u32::MAX]))).is_err());
}

#[test]
fn zaehler_vis_table_eintraege() {
    // 1 Collection: tenant (8), col (4), gen (8), ecount.
    let body = words(&[1, 1, 0, 1, 1, 0, u32::MAX]);
    assert!(decode_vis_table_snapshot(&vtab_frame(&body)).is_err());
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

fn view(
    tenant: u64,
    col: u32,
    gen: u64,
    entries: Vec<(ChunkSlot, CommitSeq, Option<CommitSeq>)>,
) -> FrozenCollectionView {
    FrozenCollectionView {
        tenant: TenantId(tenant),
        col: CatalogColId(col),
        gen: GenerationId(gen),
        next_slot: 0,
        vectors: vec![],
        text_postings: vec![],
        doc_lengths: vec![],
        vis_entries: entries,
        hnsw_snapshot: None,
        text_analyzer_fp: None,
    }
}

fn beispiel() -> Vec<FrozenCollectionView> {
    let seq = CommitSeq::from_wire;
    vec![
        view(0, 0, 0, vec![]),
        view(
            u64::MAX,
            u32::MAX,
            u64::MAX,
            vec![
                (ChunkSlot(0), seq(0), None),
                (ChunkSlot(1), seq(1), Some(seq(0))),
                (ChunkSlot(u32::MAX), seq(u64::MAX), Some(seq(u64::MAX - 1))),
            ],
        ),
    ]
}

#[test]
fn vis_table_roundtrip_an_den_wertgrenzen() {
    let input = beispiel();
    let decoded = decode_vis_table_snapshot(&encode_vis_table_snapshot(&input).unwrap()).unwrap();
    let erwartet: Vec<DecodedVisCollection> = input
        .into_iter()
        .map(|c| DecodedVisCollection {
            tenant: c.tenant,
            col: c.col,
            gen: c.gen,
            entries: c.vis_entries,
        })
        .collect();
    assert_eq!(decoded, erwartet);
}

#[test]
fn vis_table_jeder_abschneidepunkt_wird_abgelehnt() {
    let bytes = encode_vis_table_snapshot(&beispiel()).unwrap();
    for len in 0..bytes.len() {
        assert!(
            decode_vis_table_snapshot(&bytes[..len]).is_err(),
            "Länge {len}"
        );
    }
}

#[test]
fn vis_table_jeder_bitflip_wird_abgelehnt() {
    let bytes = encode_vis_table_snapshot(&beispiel()).unwrap();
    for i in 0..bytes.len() {
        for bit in 0..8 {
            let mut kaputt = bytes.clone();
            kaputt[i] ^= 1 << bit;
            assert!(
                decode_vis_table_snapshot(&kaputt).is_err(),
                "Byte {i}, Bit {bit}"
            );
        }
    }
}

#[test]
fn vis_table_jeder_gekuerzte_rumpf_mit_gueltiger_crc_wird_abgelehnt() {
    let bytes = encode_vis_table_snapshot(&beispiel()).unwrap();
    let body = &bytes[5..bytes.len() - 4];
    for len in 0..body.len() {
        assert!(
            decode_vis_table_snapshot(&vtab_frame(&body[..len])).is_err(),
            "Rumpflänge {len}"
        );
    }
}

#[test]
fn vis_table_ueberhaengende_bytes_werden_abgelehnt() {
    let bytes = encode_vis_table_snapshot(&beispiel()).unwrap();
    let mut body = bytes[5..bytes.len() - 4].to_vec();
    body.push(0);
    assert!(decode_vis_table_snapshot(&vtab_frame(&body)).is_err());
}
