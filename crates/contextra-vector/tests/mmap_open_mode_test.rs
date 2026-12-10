// FILE-CONTEXT
// ZWECK: WP-V02 Schritt 3 (V-14) — `OpenMode::{Fast, Full}`, Headergröße aus dem Versionsfeld
// statt Größen-Fallback, typisierte Layoutfehler (`FormatError::{HeaderSize, OffsetOrder,
// SectionBounds}`) statt `Io`/`DocIdWidth` als Sammelfehler.
// Integration test: unwrap/indexing permitted
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation
)]

use contextra_vector::error::{CorruptKind, FormatError, Section, VectorError};
use contextra_vector::persistence::{
    HnswHeader, HnswHeaderFields, MmapIndex, NodeRecord, OpenMode,
};

const DIM: u32 = 4;
const TRAILER: usize = 48;
const COMMIT_MAGIC: u64 = 0x56336D48534E5357;

/// Hängt den V3/V4-Trailer `magic | len | blake3` an.
fn with_trailer(mut payload: Vec<u8>) -> Vec<u8> {
    let len = payload.len() as u64;
    let hash = blake3::hash(&payload);
    payload.extend_from_slice(&COMMIT_MAGIC.to_le_bytes());
    payload.extend_from_slice(&len.to_le_bytes());
    payload.extend_from_slice(hash.as_bytes());
    payload
}

/// Berechnet den Trailer nach einer Mutation neu, damit die Layoutprüfung selbst greift.
fn retrailer(bytes: &[u8]) -> Vec<u8> {
    with_trailer(bytes[..bytes.len() - TRAILER].to_vec())
}

/// Gültige V4-Datei mit einem Knoten: Header | NodeRecord | Vektor | Verbindungen | Trailer.
fn valid_v4() -> Vec<u8> {
    let nodes_offset = HnswHeader::SIZE as u64;
    let vector_offset = nodes_offset + NodeRecord::SIZE as u64;
    let connections_offset = vector_offset + u64::from(DIM) * 4;
    let header = HnswHeader::v4(HnswHeaderFields {
        dimension: DIM,
        m: 16,
        metric: 0,
        quantized: 0,
        q_min: 0.0,
        q_max: 0.0,
        node_count: 1,
        entry_point: 0,
        nodes_offset,
        connections_offset,
        last_tx_id: 1,
        quant_calibration_offset: 0,
        quant_calibration_len: 0,
        sq8_bias_mean: 0.0,
        sq8_bias_variance: 0.0,
    });
    let mut bytes = header.to_bytes().to_vec();
    let rec = NodeRecord {
        doc_id: 7,
        max_layer: 0,
        vector_offset,
        connections_offset,
    };
    bytes.extend_from_slice(&rec.to_bytes());
    for v in [1.0f32, 2.0, 3.0, 4.0] {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    bytes.push(1); // num_layers
    bytes.extend_from_slice(&0u32.to_le_bytes()); // Layer 0 ohne Nachbarn
    with_trailer(bytes)
}

fn write(dir: &tempfile::TempDir, name: &str, bytes: &[u8]) -> std::path::PathBuf {
    let path = dir.path().join(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn valid_v4_opens_in_both_modes() {
    let dir = tempfile::tempdir().unwrap();
    let path = write(&dir, "ok.hnsw", &valid_v4());
    for mode in [OpenMode::Fast, OpenMode::Full] {
        let idx = MmapIndex::open_with(&path, mode).unwrap();
        assert_eq!(idx.header().node_count(), 1);
        idx.verify_integrity().unwrap();
    }
}

#[test]
fn fast_skips_full_checksum_full_and_verify_integrity_detect_it() {
    let dir = tempfile::tempdir().unwrap();
    let mut bytes = valid_v4();
    // Bitflip im Vektorbereich, Trailer bleibt alt ⇒ nur der volle Hash bemerkt es.
    let vec_byte = HnswHeader::SIZE + NodeRecord::SIZE + 1;
    bytes[vec_byte] ^= 0x40;
    let path = write(&dir, "flip.hnsw", &bytes);

    let fast =
        MmapIndex::open_with(&path, OpenMode::Fast).expect("Fast prüft keinen Volltext-Hash");
    let err = fast
        .verify_integrity()
        .expect_err("verify_integrity muss den Bitflip finden");
    assert!(
        matches!(
            err,
            VectorError::Corrupt {
                section: Section::Trailer,
                kind: CorruptKind::Checksum,
                ..
            }
        ),
        "got {err:?}"
    );

    for err in [
        MmapIndex::open_with(&path, OpenMode::Full).err(),
        MmapIndex::open(&path).err(),
    ] {
        let err = err.expect("Full (und Standard-open) muss den Bitflip finden");
        assert!(
            matches!(
                err,
                VectorError::Corrupt {
                    section: Section::Trailer,
                    kind: CorruptKind::Checksum,
                    ..
                }
            ),
            "got {err:?}"
        );
    }
}

#[test]
fn fast_still_detects_missing_trailer() {
    let dir = tempfile::tempdir().unwrap();
    let bytes = valid_v4();
    let path = write(&dir, "cut.hnsw", &bytes[..bytes.len() - 10]);
    let err = MmapIndex::open_with(&path, OpenMode::Fast)
        .err()
        .expect("abgeschnittener Trailer");
    assert!(
        matches!(
            err,
            VectorError::Corrupt {
                section: Section::Trailer,
                ..
            }
        ),
        "got {err:?}"
    );
}

#[test]
fn v3_file_shorter_than_its_header_is_truncated_header() {
    // V3 verlangt 84 Header-Bytes; die Datei hat nur 80. Früher griff der 76-Byte-Fallback.
    let dir = tempfile::tempdir().unwrap();
    let header = HnswHeader::v3(HnswHeaderFields {
        dimension: DIM,
        m: 16,
        metric: 0,
        quantized: 0,
        q_min: 0.0,
        q_max: 0.0,
        node_count: 0,
        entry_point: -1,
        nodes_offset: 84,
        connections_offset: 84,
        last_tx_id: 1,
        quant_calibration_offset: 0,
        quant_calibration_len: 0,
        sq8_bias_mean: 0.0,
        sq8_bias_variance: 0.0,
    });
    let path = write(&dir, "v3short.hnsw", &header.to_bytes()[..80]);
    let err = MmapIndex::open_with(&path, OpenMode::Fast)
        .err()
        .expect("V3-Header zu kurz");
    assert!(
        matches!(
            err,
            VectorError::Corrupt {
                section: Section::Header,
                kind: CorruptKind::Truncated,
                ..
            }
        ),
        "got {err:?}"
    );
}

#[test]
fn v2_pre_bias_layout_does_not_read_node_bytes_as_bias() {
    // Historisches V2-Layout: 76 Byte Header + 4 Byte Füllung, Knoten ab Offset 80.
    // Die Bias-Felder (76..84) existieren dort nicht; Bytes 80..84 gehören dem NodeRecord.
    let dir = tempfile::tempdir().unwrap();
    let nodes_offset = 80u64;
    let vector_offset = nodes_offset + NodeRecord::SIZE as u64;
    let connections_offset = vector_offset + u64::from(DIM) * 4;
    let header = HnswHeader::v2(HnswHeaderFields {
        dimension: DIM,
        m: 16,
        metric: 0,
        quantized: 0,
        q_min: 0.0,
        q_max: 0.0,
        node_count: 1,
        entry_point: 0,
        nodes_offset,
        connections_offset,
        last_tx_id: 1,
        ..Default::default()
    });
    let mut bytes = header.to_bytes()[..76].to_vec();
    bytes.extend_from_slice(&[0u8; 4]);
    let rec = NodeRecord {
        doc_id: 0x4142_4344,
        max_layer: 0,
        vector_offset,
        connections_offset,
    };
    bytes.extend_from_slice(&rec.to_bytes());
    bytes.extend_from_slice(&[0u8; 16]);
    bytes.push(1);
    bytes.extend_from_slice(&0u32.to_le_bytes());
    let path = write(&dir, "v2_80.hnsw", &bytes);

    let idx = MmapIndex::open(&path).expect("historisches V2-Layout muss öffnen");
    assert_eq!(idx.header().version(), 2);
    assert_eq!(idx.header().sq8_bias_mean(), 0.0);
    assert_eq!(
        idx.header().sq8_bias_variance(),
        0.0,
        "NodeRecord-Bytes dürfen nicht als Bias gelesen werden"
    );
}

fn assert_format(bytes: &[u8], expected: &FormatError) {
    let dir = tempfile::tempdir().unwrap();
    let path = write(&dir, "bad.hnsw", bytes);
    for mode in [OpenMode::Fast, OpenMode::Full] {
        let err = MmapIndex::open_with(&path, mode)
            .err()
            .expect("Layoutfehler muss abgewiesen werden");
        assert!(
            matches!(&err, VectorError::Format(f) if f == expected),
            "{mode:?}: expected Format({expected:?}), got {err:?}"
        );
    }
}

#[test]
fn nodes_offset_inside_header_is_header_size() {
    let mut bytes = valid_v4();
    bytes[40..48].copy_from_slice(&40u64.to_le_bytes());
    assert_format(&retrailer(&bytes), &FormatError::HeaderSize);
}

#[test]
fn connections_before_node_region_end_is_offset_order() {
    let mut bytes = valid_v4();
    let inside_nodes = (HnswHeader::SIZE + 4) as u64;
    bytes[48..56].copy_from_slice(&inside_nodes.to_le_bytes());
    assert_format(&retrailer(&bytes), &FormatError::OffsetOrder);
}

#[test]
fn node_region_beyond_payload_is_section_bounds() {
    let mut bytes = valid_v4();
    bytes[24..32].copy_from_slice(&1_000_000u64.to_le_bytes());
    assert_format(&retrailer(&bytes), &FormatError::SectionBounds);
}

#[test]
fn calibration_beyond_payload_is_section_bounds() {
    let mut bytes = valid_v4();
    bytes[64..72].copy_from_slice(&(HnswHeader::SIZE as u64).to_le_bytes());
    bytes[72..76].copy_from_slice(&1_000_000u32.to_le_bytes());
    assert_format(&retrailer(&bytes), &FormatError::SectionBounds);
}
