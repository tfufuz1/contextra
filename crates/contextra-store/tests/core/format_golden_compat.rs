//! Golden-Fixtures der Persistenzformate (WP-F1, AGENTS.md Regel 3).
//!
//! Die Dateien unter `tests/fixtures/golden/` sind **unveränderlich**: sie belegen, dass
//! der aktuelle Leser Daten früherer Stände liest. Schlägt ein Test hier fehl, ist der
//! Leser zu korrigieren, nicht die Fixture. Neue Formate bekommen neue Dateien plus
//! Zeile in `CHECKSUMS.blake3`. Alle Tests arbeiten auf Kopien.
//!
//! `wal_integrity.key` (32 × `0x42`) und die Passphrase unten sind öffentliche
//! Testwerte, kein Schlüsselmaterial. `sst_mfst_legacy.sst` ist nach dem Layout des
//! Lesers von Hand gebaut: Es gibt keinen Schreiber für `MFST` mehr.

use bytes::Bytes;
use contextra_ports::{CatalogColId, DurableBatch, WalOp};
use contextra_store::manifest::{Manifest, ManifestEntry};
use contextra_store::sstable::{BlockCache, SstableBuilder, SstableReader, SSTABLE_FORMAT_CURRENT};
use contextra_store::wal::mfw5::{replay_segment_streaming, WalTailPolicy};
use contextra_store::wal::KeyManager;
use contextra_types::{
    ChunkSlot, CommitSeq, ContextraError, DurabilityMode, GenerationId, Result, TenantId,
};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tempfile::TempDir;

const PASSPHRASE: &str = "golden-fixture-passphrase";
const SALT: [u8; 32] = [7; 32];

fn golden(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/golden")
        .join(name)
}

fn read_golden(name: &str) -> Vec<u8> {
    std::fs::read(golden(name)).expect("read fixture")
}

#[test]
fn format_golden_checksums_are_unchanged() {
    let sums = String::from_utf8(read_golden("CHECKSUMS.blake3")).expect("utf-8");
    let mut listed = Vec::new();
    for line in sums.lines() {
        let (hash, name) = line.split_once("  ").expect("`<hash>  <name>`");
        let actual = blake3::hash(&read_golden(name)).to_hex().to_string();
        assert_eq!(actual, hash, "fixture {name} wurde verändert");
        listed.push(name.to_owned());
    }
    let mut present: Vec<String> = std::fs::read_dir(golden(""))
        .expect("read_dir")
        .map(|e| e.expect("entry").file_name().into_string().expect("name"))
        .filter(|n| n != "CHECKSUMS.blake3")
        .collect();
    present.sort();
    assert_eq!(present, listed, "jede Fixture braucht eine Prüfsumme");
}

// ---------------------------------------------------------------- WAL (`D-92`: Legacy MFW2/3/4 fail-stop)

const LEGACY_WALS: [(&str, bool); 3] = [
    ("wal_mfw2_plain.wal", false),
    ("wal_mfw3_plain.wal", false),
    ("wal_mfw3_encrypted.wal", true),
];

fn install_wal(bytes: &[u8], encrypted: bool) -> (TempDir, PathBuf, Option<Arc<KeyManager>>) {
    let dir = TempDir::new().expect("tempdir");
    let path = dir.path().join("golden.wal");
    std::fs::write(&path, bytes).expect("write wal");
    let key_manager = if encrypted {
        std::fs::write(
            dir.path().join("golden.wal.uuid"),
            read_golden("wal_mfw3_encrypted.wal.uuid"),
        )
        .expect("write uuid");
        Some(Arc::new(
            KeyManager::try_new(PASSPHRASE, &SALT).expect("key manager"),
        ))
    } else {
        None
    };
    (dir, path, key_manager)
}

#[test]
fn format_golden_legacy_wal_fixtures_fail_stop_with_unsupported_version() {
    for (name, encrypted) in LEGACY_WALS {
        let (dir, path, km) = install_wal(&read_golden(name), encrypted);
        let quarantine = dir.path().join("wal.quarantine");
        let res = replay_segment_streaming(
            &contextra_store::StoreEnv::system(),
            &path,
            &quarantine,
            km.as_ref(),
            WalTailPolicy::Quarantine,
            DurabilityMode::Synced,
            CommitSeq::from_wire(1),
            [0u8; 16],
            |_| Ok(()),
        );
        assert!(
            matches!(res, Err(ContextraError::UnsupportedStoreVersion { .. })),
            "D-92: legacy fixture {name} must fail-stop with UnsupportedStoreVersion, got {res:?}"
        );
    }
}

// ---------------------------------------------------------------- WAL (`D-111`: `MFW5` Version 2, `B-551`)

fn mfw5_golden_batches() -> Vec<DurableBatch> {
    vec![
        DurableBatch {
            commit_seq: CommitSeq::from_wire(1),
            commit_unix_ms: 1_700_000_000_001,
            ops: vec![WalOp::PutRecord {
                tenant: TenantId::SYSTEM,
                col: CatalogColId(1),
                gen: GenerationId::INITIAL,
                slot: ChunkSlot(0),
                record_bytes: Bytes::from_static(b"golden-mfw5-record-0"),
            }],
            applied_bytes: 69,
        },
        DurableBatch {
            commit_seq: CommitSeq::from_wire(2),
            commit_unix_ms: 1_700_000_000_002,
            ops: vec![WalOp::PutRecord {
                tenant: TenantId::SYSTEM,
                col: CatalogColId(1),
                gen: GenerationId::INITIAL,
                slot: ChunkSlot(1),
                record_bytes: Bytes::from_static(b"golden-mfw5-record-1"),
            }],
            applied_bytes: 69,
        },
    ]
}

#[test]
fn format_golden_mfw5_plain_and_aead_replay() {
    let expected = mfw5_golden_batches();
    for (name, encrypted) in [
        ("wal_mfw5_v2_plain.wal", false),
        ("wal_mfw5_v2_aead.wal", true),
    ] {
        let dir = TempDir::new().expect("tempdir");
        let path = dir.path().join(name);
        std::fs::write(&path, read_golden(name)).expect("write wal");
        let quarantine = dir.path().join("wal.quarantine");
        let km = if encrypted {
            Some(Arc::new(
                KeyManager::try_new(PASSPHRASE, &SALT).expect("key manager"),
            ))
        } else {
            None
        };
        let mut decoded = Vec::new();
        let (_hdr, report) = replay_segment_streaming(
            &contextra_store::StoreEnv::system(),
            &path,
            &quarantine,
            km.as_ref(),
            WalTailPolicy::Fail,
            DurabilityMode::Synced,
            CommitSeq::from_wire(1),
            [0u8; 16],
            |batch| {
                decoded.push(batch);
                Ok(())
            },
        )
        .expect(name);
        assert_eq!(report.frames_replayed, 2, "{name}");
        assert_eq!(decoded, expected, "{name}");
    }
}

/// WAL der Version 1 kennt keine bestätigte Grenze: typisierte Ablehnung, Datei unberührt.
#[test]
fn format_golden_mfw5_v1_is_rejected() {
    for name in ["wal_mfw5_plain.wal", "wal_mfw5_aead.wal"] {
        let dir = TempDir::new().expect("tempdir");
        let path = dir.path().join(name);
        std::fs::write(&path, read_golden(name)).expect("write wal");
        let res = replay_segment_streaming(
            &contextra_store::StoreEnv::system(),
            &path,
            &dir.path().join("wal.quarantine"),
            None,
            WalTailPolicy::Quarantine,
            DurabilityMode::Synced,
            CommitSeq::from_wire(1),
            [0u8; 16],
            |_| Ok(()),
        );
        assert!(
            matches!(res, Err(ContextraError::UnsupportedStoreVersion { .. })),
            "{name}: {res:?}"
        );
        assert_eq!(std::fs::read(&path).expect("read wal"), read_golden(name));
    }
}

#[test]
fn format_golden_mfw5_mid_log_corruption_fails_closed() {
    for (name, encrypted) in [
        ("wal_mfw5_v2_plain.wal", false),
        ("wal_mfw5_v2_aead.wal", true),
    ] {
        let dir = TempDir::new().expect("tempdir");
        let path = dir.path().join(name);
        let mut bytes = read_golden(name);
        // Bitflip im ersten Frame (mitten im Log) muss fail-stop `WalCorruption` liefern (R-10).
        *bytes.get_mut(32).expect("offset") ^= 0xFF;
        std::fs::write(&path, &bytes).expect("write corrupt wal");
        let quarantine = dir.path().join("wal.quarantine");
        let km = if encrypted {
            Some(Arc::new(
                KeyManager::try_new(PASSPHRASE, &SALT).expect("key manager"),
            ))
        } else {
            None
        };
        let res = replay_segment_streaming(
            &contextra_store::StoreEnv::system(),
            &path,
            &quarantine,
            km.as_ref(),
            WalTailPolicy::Quarantine,
            DurabilityMode::Synced,
            CommitSeq::from_wire(1),
            [0u8; 16],
            |_| Ok(()),
        );
        assert!(
            matches!(res, Err(ContextraError::WalCorruption { .. })),
            "R-10: mid-log corruption in {name} must fail-stop with WalCorruption, got {res:?}"
        );
    }
}

// ---------------------------------------------------------------- Manifest

fn install_manifest(bytes: &[u8]) -> (TempDir, PathBuf) {
    let dir = TempDir::new().expect("tempdir");
    let path = dir.path().join("MANIFEST");
    std::fs::write(&path, bytes).expect("write manifest");
    (dir, path)
}

fn live(entries: &[ManifestEntry]) -> Vec<PathBuf> {
    Manifest::reconstruct_valid_sstables(entries)
        .into_iter()
        .map(|(path, _rank)| path)
        .collect()
}

fn expected_manifest() -> Vec<PathBuf> {
    vec![PathBuf::from("b.sst")]
}

fn has_add(entries: &[ManifestEntry], name: &str, tx: u64) -> bool {
    entries.iter().any(|e| {
        matches!(e, ManifestEntry::Add { path, max_tx }
            if path == Path::new(name) && *max_tx == tx)
    })
}

#[tokio::test]
async fn format_golden_manifest_v1_and_v2_load() {
    for name in ["manifest_mfmn_v1.bin", "manifest_cman_v2.bin"] {
        let (_dir, path) = install_manifest(&read_golden(name));
        let entries = Manifest::load(&path).await.expect(name);
        assert_eq!(live(&entries), expected_manifest(), "{name}");
        assert!(has_add(&entries, "b.sst", 2), "{name}: max_tx");
    }
}

#[tokio::test]
async fn format_golden_manifest_v1_migrates_to_v2_on_open() {
    let original = read_golden("manifest_mfmn_v1.bin");
    let (dir, path) = install_manifest(&original);
    drop(Manifest::open(&path).await.expect("open v1"));
    let migrated = std::fs::read(&path).expect("read migrated");
    assert_eq!(migrated.get(..5), Some(b"CMAN\x02".as_slice()));
    assert_eq!(
        std::fs::read(dir.path().join("MANIFEST.v1.bak")).expect("backup"),
        original
    );
    let entries = Manifest::load(&path).await.expect("load migrated");
    assert_eq!(live(&entries), expected_manifest());
    assert!(has_add(&entries, "b.sst", 2));
}

#[tokio::test]
async fn format_golden_manifest_torn_tail_and_corruption() {
    for name in ["manifest_mfmn_v1.bin", "manifest_cman_v2.bin"] {
        let mut torn = read_golden(name);
        torn.truncate(torn.len() - 3);
        let (_dir, path) = install_manifest(&torn);
        let entries = Manifest::load(&path).await.expect(name);
        // Der letzte Eintrag (`Remove a.sst`) ist abgerissen.
        assert_eq!(
            live(&entries),
            vec![PathBuf::from("a.sst"), PathBuf::from("b.sst")],
            "{name}"
        );

        let mut corrupt = read_golden(name);
        // Header (5) + Längenfeld (4) + CRC: erstes Byte des ersten Frames danach.
        *corrupt.get_mut(13).expect("offset") ^= 0xFF;
        let (_dir, path) = install_manifest(&corrupt);
        assert!(Manifest::load(&path).await.is_err(), "{name}");
    }
}

// ---------------------------------------------------------------- SSTable

async fn open_sst(path: &Path) -> Result<SstableReader> {
    SstableReader::open(path, Arc::new(BlockCache::new(10))).await
}

fn install_sst(bytes: &[u8]) -> (TempDir, PathBuf) {
    let dir = TempDir::new().expect("tempdir");
    let path = dir.path().join("golden.sst");
    std::fs::write(&path, bytes).expect("write sst");
    (dir, path)
}

/// (Dateiname, Version, Anzahl, Schlüssel eines Eintrags, Wert dazu)
const SSTS: [(&str, u16, usize, &str, &str); 5] = [
    (
        "sst_mfsx_v7.sst",
        7,
        200,
        "golden-key-0123",
        "golden-value-0123",
    ),
    (
        "sst_mfsx_v6.sst",
        6,
        200,
        "golden-key-0123",
        "golden-value-0123",
    ),
    (
        "sst_mfsx_v5.sst",
        5,
        200,
        "golden-key-0123",
        "golden-value-0123",
    ),
    (
        "sst_mfsx_v4.sst",
        4,
        200,
        "golden-key-0123",
        "golden-value-0123",
    ),
    (
        "sst_mfst_legacy.sst",
        0,
        8,
        "legacy-key-5",
        "legacy-value-5",
    ),
];

/// Schreibt die Tabelle aller Fixtures ab V6: 200 Einträge, mit Schlüssel an `name` gebunden.
async fn write_golden_sst(path: &Path, version: u16, key: Option<Arc<KeyManager>>) {
    let mut builder = SstableBuilder::create_with_key_manager(path, key)
        .await
        .expect("create");
    builder.set_format_version(version);
    for i in 0..200u64 {
        let (key, value) = (format!("golden-key-{i:04}"), format!("golden-value-{i:04}"));
        builder
            .add(key.as_bytes(), value.as_bytes(), i + 1, i + 1)
            .await
            .expect("add");
    }
    builder.finish().await.expect("finish");
}

fn golden_key() -> Arc<KeyManager> {
    Arc::new(KeyManager::try_new(PASSPHRASE, &SALT).expect("key manager"))
}

/// Legt fehlende SSTable-Fixtures an, jede mit dem Schreiber ihrer Zeit. Gibt die Zeilen für
/// `CHECKSUMS.blake3` aus (`--nocapture`).
#[tokio::test]
#[ignore = "nur zum einmaligen Erzeugen neuer Fixtures"]
async fn sst_golden_generate_missing() {
    let version = SSTABLE_FORMAT_CURRENT;
    for (suffix, key) in [("", None), ("_sealed", Some(golden_key()))] {
        let name = format!("sst_mfsx_v{version}{suffix}.sst");
        if !golden(&name).exists() {
            write_golden_sst(&golden(&name), version, key).await;
        }
        let hash = blake3::hash(&read_golden(&name)).to_hex();
        println!("{hash}  {name}");
    }
}

/// Der Klartext-Schreiber erzeugt heute byte-identisch die Fixture (Formatdrift fällt auf).
#[tokio::test]
async fn format_golden_sst_writer_is_byte_identical() {
    let name = format!("sst_mfsx_v{SSTABLE_FORMAT_CURRENT}.sst");
    let dir = TempDir::new().expect("tempdir");
    let path = dir.path().join(&name);
    write_golden_sst(&path, SSTABLE_FORMAT_CURRENT, None).await;
    assert_eq!(std::fs::read(&path).expect("read"), read_golden(&name));
}

/// V0 (`MFSX` ohne Version, Footer 52 Bytes) hat keinen Schreiber mehr. V1 unterscheidet sich
/// nur um die zwei Versionsbytes.
#[tokio::test]
async fn format_v0_and_v1_sstables_read() {
    let v1 = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sst_v1_single_version.sst");
    let mut bytes = std::fs::read(v1).expect("read fixture");
    let (_dir, path) = install_sst(&bytes);
    let v1 = open_sst(&path).await.expect("v1");
    assert_eq!(v1.format_version, 1);
    let expected = v1.iter().await.expect("v1");
    assert!(!expected.is_empty());

    let version_at = bytes.len() - 6;
    bytes.drain(version_at..version_at + 2);
    let (_dir, path) = install_sst(&bytes);
    let v0 = open_sst(&path).await.expect("v0");
    assert_eq!(v0.format_version, 0);
    assert_eq!(v0.iter().await.expect("v0"), expected);
}

#[tokio::test]
async fn format_golden_sstables_read() {
    for (name, version, count, key, value) in SSTS {
        let (_dir, path) = install_sst(&read_golden(name));
        let reader = open_sst(&path).await.expect(name);
        assert_eq!(reader.format_version, version, "{name}");
        assert_eq!(reader.iter().await.expect(name).len(), count, "{name}");
        let (found, ..) = reader
            .get(key.as_bytes())
            .await
            .expect(name)
            .expect("key present");
        assert_eq!(found.as_ref(), value.as_bytes(), "{name}");
    }
}

#[tokio::test]
async fn format_golden_sstables_truncated_fail_to_open() {
    for (name, ..) in SSTS {
        let mut bytes = read_golden(name);
        bytes.truncate(bytes.len() - 3);
        let (_dir, path) = install_sst(&bytes);
        assert!(open_sst(&path).await.is_err(), "{name}");
    }
}

#[tokio::test]
async fn format_golden_sstable_v4_block_corruption_is_detected() {
    // Nur v4 trägt Block-CRCs; `MFST` hat keinen Integritätsschutz je Block.
    let mut bytes = read_golden("sst_mfsx_v4.sst");
    *bytes.get_mut(10).expect("offset") ^= 0xFF;
    let (_dir, path) = install_sst(&bytes);
    let result = match open_sst(&path).await {
        Ok(reader) => reader.iter().await.map(|_| ()),
        Err(e) => Err(e),
    };
    assert!(result.is_err());
}

// ---------------------------------------------------------------- CSG2 v2 (Store PLAN Schritt 3, V-1)

use contextra_store::csg2::{
    decode_csg2_text, decode_csg2_vector, decode_csg2_vis, encode_csg2_text, encode_csg2_vector,
    encode_csg2_vis, SlotCount, TermPostings, VectorEntry, VisEntry,
};
use contextra_types::CatalogColId as Col;
use std::collections::BTreeSet;

const CSG2_TENANT: u64 = 9;

/// Slot 2 ist eine Lücke, Slot 4 ist `D-99`-gesperrt (Bit 0, keine Nutzbytes).
fn csg2_golden_vectors() -> Vec<VectorEntry> {
    vec![
        (ChunkSlot(0), 3, vec![0.0, -1.5, 2.25]),
        (ChunkSlot(1), 3, vec![1.0, 0.5, -2.0]),
        (ChunkSlot(3), 3, vec![-0.25, 3.0, 0.125]),
        (ChunkSlot(4), 3, vec![9.0, 9.0, 9.0]),
    ]
}

fn csg2_golden_gated() -> BTreeSet<ChunkSlot> {
    BTreeSet::from([ChunkSlot(4)])
}

fn csg2_golden_text() -> (Vec<SlotCount>, Vec<TermPostings>) {
    (
        vec![(ChunkSlot(0), 5), (ChunkSlot(1), 3)],
        vec![
            (
                "alpha".to_owned(),
                vec![(ChunkSlot(0), 2), (ChunkSlot(1), 1)],
            ),
            ("beta".to_owned(), vec![(ChunkSlot(1), 1)]),
        ],
    )
}

fn csg2_golden_vis() -> Vec<VisEntry> {
    vec![
        (ChunkSlot(0), CommitSeq::from_wire(1), None),
        (
            ChunkSlot(1),
            CommitSeq::from_wire(2),
            Some(CommitSeq::from_wire(3)),
        ),
    ]
}

/// Kodiert alle `CSG2`-Golden-Segmente mit dem aktuellen Schreiber: `(Dateiname, Bytes)`.
fn csg2_golden_encode() -> Vec<(String, Vec<u8>)> {
    let tenant = TenantId::try_new(CSG2_TENANT).expect("tenant");
    let km = KeyManager::try_new(PASSPHRASE, &SALT).expect("key manager");
    let (dl, postings) = csg2_golden_text();
    let mut out = Vec::new();
    for (suffix, key) in [("plain", None), ("aead", Some(&km))] {
        let (vec, _, _) = encode_csg2_vector(
            tenant,
            Col(1),
            GenerationId(2),
            &csg2_golden_vectors(),
            &csg2_golden_gated(),
            key,
        )
        .expect("vec");
        let (txt, _, _) = encode_csg2_text(
            tenant,
            Col(1),
            GenerationId(2),
            &dl,
            &postings,
            &BTreeSet::new(),
            key,
        )
        .expect("txt");
        let (vis, _, _) =
            encode_csg2_vis(tenant, Col(1), GenerationId(2), &csg2_golden_vis(), key).expect("vis");
        out.push((format!("csg2_v2_vec_{suffix}.csg"), vec));
        out.push((format!("csg2_v2_txt_{suffix}.csg"), txt));
        out.push((format!("csg2_v2_vis_{suffix}.csg"), vis));
    }
    out
}

/// Legt fehlende `CSG2`-Fixtures an (einmalig; vorhandene Dateien bleiben unberührt).
/// Gibt die Zeilen für `CHECKSUMS.blake3` aus (`--nocapture`).
#[test]
#[ignore = "nur zum einmaligen Erzeugen neuer Fixtures"]
fn csg2_golden_generate_missing() {
    for (name, bytes) in csg2_golden_encode() {
        let path = golden(&name);
        if !path.exists() {
            std::fs::write(&path, bytes).expect("write fixture");
        }
        let hash = blake3::hash(&read_golden(&name)).to_hex();
        println!("{hash}  {name}");
    }
}

#[test]
fn format_golden_csg2_v2_decode_plain_and_aead() {
    let km = KeyManager::try_new(PASSPHRASE, &SALT).expect("key manager");
    let expected_vec: Vec<VectorEntry> = csg2_golden_vectors()
        .into_iter()
        .filter(|(s, _, _)| !csg2_golden_gated().contains(s))
        .collect();
    let (dl, postings) = csg2_golden_text();
    for (suffix, key) in [("plain", None), ("aead", Some(&km))] {
        let name = format!("csg2_v2_vec_{suffix}.csg");
        let (hdr, v) =
            decode_csg2_vector(Bytes::from(read_golden(&name)), &name, key).expect(&name);
        assert_eq!((hdr.slot_lo, hdr.slot_hi, hdr.dim, hdr.count), (0, 5, 3, 3));
        assert_eq!(v, expected_vec, "{name}");

        let name = format!("csg2_v2_txt_{suffix}.csg");
        let (_, d, p) = decode_csg2_text(Bytes::from(read_golden(&name)), &name, key).expect(&name);
        assert_eq!((d, p), (dl.clone(), postings.clone()), "{name}");

        let name = format!("csg2_v2_vis_{suffix}.csg");
        let (_, vis) = decode_csg2_vis(Bytes::from(read_golden(&name)), &name, key).expect(&name);
        assert_eq!(vis, csg2_golden_vis(), "{name}");
    }
}

/// Der Klartext-Schreiber erzeugt heute byte-identisch die Fixtures (Formatdrift fällt auf).
#[test]
fn format_golden_csg2_v2_plain_writer_is_byte_identical() {
    for (name, bytes) in csg2_golden_encode() {
        if name.ends_with("_plain.csg") {
            assert_eq!(
                bytes,
                read_golden(&name),
                "{name}: Schreiber weicht vom Format ab"
            );
        }
    }
}

/// SQ8-Region der Vektor-Fixture: Parameter und Codes nach dem dokumentierten Layout.
#[test]
fn format_golden_csg2_v2_vector_sq8_region() {
    let name = "csg2_v2_vec_plain.csg";
    let reader = contextra_store::csg2::Csg2Reader::open(Bytes::from(read_golden(name)), name)
        .expect("open");
    let payload = reader.read_all_payload(None).expect("payload");
    // rows = 5, dim = 3: Bitmap @0, Parameter (16 B je Zeile) @64, Codes @192, f32 @256.
    assert_eq!(payload.len(), 256 + 5 * 3 * 4);
    assert_eq!(payload[0], 0b0000_1011, "Slots 0, 1, 3 belegt");
    let f = |off: usize| f32::from_le_bytes(payload[off..off + 4].try_into().unwrap());
    // Slot 0 = [0.0, -1.5, 2.25]: lo = -1.5, step = 3.75 / 255, Codes [102, 0, 255], csum 357.
    assert_eq!(f(64), -1.5);
    assert_eq!(f(68), 3.75 / 255.0);
    assert_eq!(f(72), 357.0);
    assert_eq!(&payload[192..195], &[102, 0, 255]);
    // Lücke (Slot 2) und gesperrter Slot 4: Parameter und Codes nur Nullen.
    for row in [2usize, 4] {
        assert!(payload[64 + row * 16..64 + row * 16 + 16]
            .iter()
            .all(|&b| b == 0));
        assert!(payload[192 + row * 3..192 + row * 3 + 3]
            .iter()
            .all(|&b| b == 0));
    }
}

// ---------------------------------------------------------------- Format 8 (B-20, B-21, D-175)

/// B-21: SST mit versiegeltem Index und Bloom (`CSB1`). Mit Schlüssel lesbar, ohne Schlüssel
/// fail-closed, und die Schlüsselgrenzen stehen nicht im Klartext.
#[tokio::test]
async fn format_golden_sst_sealed_index_reads_with_key_only() {
    for (name, count, key, value) in [
        ("sst_mfsx_v5_sealed.sst", 5, "golden-key-3", "wert-3"),
        (
            "sst_mfsx_v6_sealed.sst",
            200,
            "golden-key-0123",
            "golden-value-0123",
        ),
        (
            "sst_mfsx_v7_sealed.sst",
            200,
            "golden-key-0123",
            "golden-value-0123",
        ),
    ] {
        let bytes = read_golden(name);
        assert!(
            !bytes.windows(10).any(|w| w == b"golden-key"),
            "{name}: Schlüsselgrenzen dürfen nicht im Klartext stehen"
        );
        // Der Dateischlüssel wird aus dem Dateinamen abgeleitet: Name wie bei der Erzeugung.
        let dir = TempDir::new().expect("tempdir");
        let path = dir.path().join(name);
        std::fs::write(&path, &bytes).expect("write sst");
        let cache = Arc::new(BlockCache::new(10));
        let reader = SstableReader::open_with_key_manager(&path, cache, Some(golden_key()))
            .await
            .expect(name);
        assert_eq!(reader.iter().await.expect(name).len(), count, "{name}");
        let (found, ..) = reader
            .get(key.as_bytes())
            .await
            .expect(name)
            .expect("key present");
        assert_eq!(found.as_ref(), value.as_bytes(), "{name}");
        assert!(open_sst(&path).await.is_err(), "{name}: ohne Schlüssel");
    }
}

/// B-20: Katalog-Snapshot `ACT7` (Quelle `Retired` mit Slots) bleibt dekodierbar.
#[test]
fn format_golden_actor_state_act7_decodes() {
    use contextra_store::lsm::catalog_state::CatalogState;
    let bytes = read_golden("actor_state_act7.bin");
    assert_eq!(bytes.get(..4), Some(&b"ACT7"[..]));
    let state = CatalogState::decode(&bytes).expect("ACT7 decode");
    let again = state.encode().expect("encode");
    assert_eq!(
        again.get(..4),
        Some(&b"ACT8"[..]),
        "neu geschrieben wird ACT8"
    );
    assert_eq!(CatalogState::decode(&again).expect("ACT8 decode"), state);
}
