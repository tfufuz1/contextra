#![allow(
    clippy::cast_possible_truncation, // Grenzwerte passen in u32
    clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing
)]

use super::*;
use contextra_testkit::crash_vfs::{
    for_each_crash_point, CrashPolicy, CrashSeed, CrashVfs, ErrKind, Scenario,
};
use std::cell::Cell;
use std::rc::Rc;

const STORE_ID: [u8; 16] = [7; 16];
const NOW: u64 = 1_700_000_000_000;

fn dir() -> &'static Path {
    Path::new("/d")
}

fn key() -> ManifestMacKey {
    ManifestMacKey::new([9; 32])
}

fn prepare(vfs: &CrashVfs) -> Result<StoreIo> {
    vfs.create_dir_all(dir())?;
    vfs.sync_dir(Path::new("/"))?;
    Ok(StoreIo::new(Arc::new(vfs.clone())))
}

fn fresh(vfs: &CrashVfs, mac_key: Option<ManifestMacKey>) -> ManifestStore {
    let io = prepare(vfs).unwrap();
    ManifestStore::create(io, dir(), STORE_ID, ProfileId::EDGE, mac_key, NOW).unwrap()
}

fn write_sst(store: &mut ManifestStore, content: &[u8]) -> Result<DurableFileWitness> {
    let id = store.allocate_sst_id()?;
    let path = store.dir.join(sst_file_name(id));
    DurableFileWriter::create(Arc::clone(store.io.vfs()), &path)
        .and_then(|mut writer| {
            for piece in content.chunks(5) {
                writer.write(piece)?;
            }
            writer.seal()
        })
        .map_err(|e| e.error)
}

fn cut(seg_id: u32, offset: u64, seq: u64) -> WalCheckpoint {
    WalCheckpoint {
        min_replay_seg_id: seg_id,
        min_replay_offset: offset,
        anchor_tag: [0xA5; 16],
        retired_hwm_seq: CommitSeq::from_wire(seq),
    }
}

/// Ein Manifest, das jedes Feld belegt.
fn full(vfs: &CrashVfs, mac_key: Option<ManifestMacKey>) -> ManifestStore {
    let mut store = fresh(vfs, mac_key);
    let sst = write_sst(&mut store, b"eine SSTable").unwrap();
    let edit = ManifestEdit::default()
        .add_sst(sst, NOW - 5)
        .checkpoint(cut(3, 24, 41))
        .confirmed_wal(WalPosition {
            seg_id: 3,
            offset: 500,
        })
        .epoch_kek_id(NonZeroU64::MIN)
        .extension(EXT_DERIVED_FILES, Some(b"verweise".to_vec()));
    store.publish(edit, NOW).unwrap();
    store
}

fn on_disk(vfs: &CrashVfs) -> Vec<u8> {
    vfs.read(&dir().join(FILE_NAME)).unwrap()
}

/// Berechnet den Digest nach einer gezielten Änderung neu.
fn reseal(bytes: &mut [u8]) {
    let at = bytes.len() - 32;
    let hash = blake3::hash(&bytes[..at]);
    bytes[at..].copy_from_slice(hash.as_bytes());
}

fn load_plain(vfs: &CrashVfs) -> Result<Option<ManifestV3>> {
    load(vfs, dir(), None)
}

fn is_damage(result: Result<ManifestV3>) -> bool {
    matches!(result, Err(ContextraError::SegmentCorrupt(_)))
}

fn is_foreign_version(result: Result<ManifestV3>) -> bool {
    matches!(result, Err(ContextraError::UnsupportedStoreVersion { .. }))
}

#[test]
fn roundtrip_with_and_without_key() {
    for mac_key in [None, Some(key())] {
        let vfs = CrashVfs::new(CrashSeed(1));
        let store = full(&vfs, mac_key.clone());
        let loaded = load(&vfs, dir(), mac_key.as_ref()).unwrap().unwrap();
        assert_eq!(&loaded, store.current());
        assert_eq!(loaded.generation, 2);
        assert_eq!(loaded.store_id, STORE_ID);
        assert_eq!(loaded.profile, ProfileId::EDGE);
        assert_eq!(loaded.checkpoint(), cut(3, 24, 41));
        assert_eq!(loaded.epoch_kek_id, Some(NonZeroU64::MIN));
        assert_eq!(
            loaded.extension(EXT_DERIVED_FILES),
            Some(b"verweise".as_slice())
        );
        assert_eq!(loaded.ssts().len(), 1);
        assert_eq!(loaded.ssts()[0].file_len, 12);
        assert_eq!(
            loaded.ssts()[0].digest,
            *blake3::hash(b"eine SSTable").as_bytes()
        );
        assert_intact(&vfs, &loaded);
    }
}

/// Die Stellen stehen im Modulkopf; eine Verschiebung wäre ein Formatwechsel.
#[test]
fn layout_is_fixed() {
    let vfs = CrashVfs::new(CrashSeed(2));
    full(&vfs, None);
    let bytes = on_disk(&vfs);
    let u32_at = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
    let u64_at = |at: usize| u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap());
    assert_eq!(&bytes[..8], b"CMAN0003");
    assert_eq!((u32_at(8), u32_at(12)), (8, 3));
    assert_eq!(u64_at(16), bytes.len() as u64);
    assert_eq!(u64_at(24), 2);
    assert_eq!(bytes[32..48], STORE_ID);
    assert_eq!((u32_at(48), u32_at(52)), (2, 1));
    assert_eq!((u64_at(56), u64_at(64)), (2, 41));
    assert_eq!((u32_at(72), u32_at(76)), (3, 3));
    assert_eq!((u64_at(80), u64_at(88)), (24, 500));
    assert_eq!(bytes[96..112], [0xA5; 16]);
    assert_eq!(u64_at(112), 1);
    assert_eq!(u64_at(120), NOW);
    assert_eq!((u32_at(128), u32_at(132)), (1, 1));
    // SSTable: Kennung, Länge, ältester Grabstein, Digest.
    assert_eq!((u64_at(136), u64_at(144), u64_at(152)), (1, 12, NOW - 5));
    assert_eq!(bytes[160..192], *blake3::hash(b"eine SSTable").as_bytes());
    assert_eq!(bytes.len(), 136 + 56 + 8 + 8 + 64);
}

#[test]
fn every_flipped_bit_is_noticed() {
    for mac_key in [None, Some(key())] {
        let vfs = CrashVfs::new(CrashSeed(3));
        full(&vfs, mac_key.clone());
        let good = on_disk(&vfs);
        for at in 0..good.len() {
            for bit in 0..8 {
                let mut bad = good.clone();
                bad[at] ^= 1 << bit;
                assert!(
                    ManifestV3::decode(&bad, mac_key.as_ref()).is_err(),
                    "Byte {at}, Bit {bit}"
                );
            }
        }
    }
}

#[test]
fn truncated_or_extended_file_is_damage() {
    let vfs = CrashVfs::new(CrashSeed(4));
    full(&vfs, None);
    let good = on_disk(&vfs);
    for len in 0..good.len() {
        assert!(
            is_damage(ManifestV3::decode(&good[..len], None)),
            "Länge {len}"
        );
        vfs.write_atomic(&dir().join(FILE_NAME), &good[..len])
            .unwrap();
        assert!(load_plain(&vfs).is_err(), "Datei der Länge {len}");
    }
    let mut longer = good;
    longer.push(0);
    assert!(is_damage(ManifestV3::decode(&longer, None)));
}

/// Gefälschte Anzahlen mit gültigem Digest: abgelehnt, bevor danach Speicher belegt wird.
#[test]
fn forged_sizes_do_not_allocate() {
    let vfs = CrashVfs::new(CrashSeed(5));
    full(&vfs, None);
    let good = on_disk(&vfs);
    let ext_len_at = FIXED_LEN + SST_ENTRY_LEN + 4;
    for (at, value) in [
        (128, u32::MAX),
        (128, MAX_SST_ENTRIES as u32),
        (128, 2),
        (128, 0),
        (132, u32::MAX),
        (132, MAX_EXTENSIONS as u32),
        (132, 2),
        (132, 0),
        (ext_len_at, u32::MAX),
        (ext_len_at, MAX_LEN as u32),
        (ext_len_at, 7),
        (ext_len_at, 9),
    ] {
        let mut bad = good.clone();
        bad[at..at + 4].copy_from_slice(&value.to_le_bytes());
        reseal(&mut bad);
        assert!(
            is_damage(ManifestV3::decode(&bad, None)),
            "Stelle {at}, Wert {value}"
        );
    }

    let mut huge = MAGIC.to_vec();
    huge.resize(MAX_LEN + 1, 0);
    vfs.write_atomic(&dir().join(FILE_NAME), &huge).unwrap();
    assert!(matches!(
        load_plain(&vfs),
        Err(ContextraError::SegmentCorrupt(_))
    ));
}

/// Werte, die nur ein fehlerhafter Schreiber mit gültigem Digest erzeugt.
#[test]
fn impossible_content_is_damage() {
    let vfs = CrashVfs::new(CrashSeed(6));
    full(&vfs, None);
    let good = on_disk(&vfs);
    let patches: [(usize, &[u8]); 10] = [
        (24, &[0; 8]),                                // generation 0
        (32, &[0; 16]),                               // store_id fehlt
        (48, &[9, 0, 0, 0]),                          // Profil
        (56, &[1, 0, 0, 0, 0, 0, 0, 0]),              // next_sst_id <= sst_id
        (80, &[23, 0, 0, 0, 0, 0, 0, 0]),             // Schnitt im Kopf
        (88, &[23, 0, 0, 0, 0, 0, 0, 0]),             // Grenze vor dem Schnitt
        (120, &[0; 8]),                               // Grabstein nach der höchsten Uhrzeit
        (FIXED_LEN, &[0; 8]),                         // sst_id 0
        (FIXED_LEN + 8, &[0; 8]),                     // leere SSTable
        (FIXED_LEN + SST_ENTRY_LEN + 8 + 8, &[1; 1]), // MAC ohne Schlüssel
    ];
    for (at, value) in patches {
        let mut bad = good.clone();
        bad[at..at + value.len()].copy_from_slice(value);
        reseal(&mut bad);
        assert!(is_damage(ManifestV3::decode(&bad, None)), "Stelle {at}");
    }
}

#[test]
fn other_versions_are_refused_without_touching_the_directory() {
    let vfs = CrashVfs::new(CrashSeed(7));
    full(&vfs, None);
    let good = on_disk(&vfs);
    for (at, value) in [(8usize, 9u32), (12, 4), (52, 0x0101), (52, 0)] {
        let mut other = good.clone();
        other[at..at + 4].copy_from_slice(&value.to_le_bytes());
        reseal(&mut other);
        assert!(
            is_foreign_version(ManifestV3::decode(&other, None)),
            "Stelle {at}"
        );
    }
    for old in [
        b"CMAN\x02rest".as_slice(),
        b"CMAN\x02",
        b"MFMN\x01",
        b"CMAN0004",
    ] {
        vfs.write_atomic(&dir().join(FILE_NAME), old).unwrap();
        let before = vfs.op_count();
        assert!(matches!(
            load_plain(&vfs),
            Err(ContextraError::UnsupportedStoreVersion { .. })
        ));
        assert_eq!(vfs.op_count(), before, "Ablehnung darf nichts verändern");
    }
}

#[test]
fn mac_cannot_be_switched_off() {
    let vfs = CrashVfs::new(CrashSeed(8));
    full(&vfs, Some(key()));
    let good = on_disk(&vfs);
    let is_crypto = |r: Result<ManifestV3>| matches!(r, Err(ContextraError::Crypto(_)));
    assert!(is_crypto(ManifestV3::decode(&good, None)));
    assert!(is_crypto(ManifestV3::decode(
        &good,
        Some(&ManifestMacKey::new([1; 32]))
    )));

    let mut changed = good.clone();
    changed[24] ^= 1;
    reseal(&mut changed);
    assert!(is_crypto(ManifestV3::decode(&changed, Some(&key()))));

    let mut stripped = good;
    stripped[52..56].copy_from_slice(&INCOMPAT_SINGLE_TRUTH_8R.to_le_bytes());
    let mac_at = stripped.len() - TRAILER_LEN;
    stripped[mac_at..mac_at + MAC_LEN].fill(0);
    reseal(&mut stripped);
    assert!(is_crypto(ManifestV3::decode(&stripped, Some(&key()))));
}

#[test]
fn unknown_extension_blocks_only_when_critical() {
    let vfs = CrashVfs::new(CrashSeed(9));
    let mut store = fresh(&vfs, None);
    store.current.extensions.push(Extension {
        tag: 0x7000,
        flags: 0,
        value: b"spaeter".to_vec(),
    });
    store.publish(ManifestEdit::default(), NOW).unwrap();
    let loaded = load_plain(&vfs).unwrap().unwrap();
    assert_eq!(loaded.extension(0x7000), Some(b"spaeter".as_slice()));

    let mut bytes = on_disk(&vfs);
    bytes[FIXED_LEN + 2] = 1;
    reseal(&mut bytes);
    assert!(is_foreign_version(ManifestV3::decode(&bytes, None)));

    let unknown = ManifestEdit::default().extension(0x7001, Some(Vec::new()));
    assert!(
        store.publish(unknown, NOW).is_err(),
        "nie Unlesbares schreiben"
    );
    assert_eq!(store.poison_cause(), None);
}

#[test]
fn publication_order_may_differ_from_allocation_order() {
    let vfs = CrashVfs::new(CrashSeed(10));
    let mut store = fresh(&vfs, None);
    let compaction = write_sst(&mut store, b"verdichtet").unwrap();
    let flush = write_sst(&mut store, b"geflusht").unwrap();
    store
        .publish(ManifestEdit::default().add_sst(flush, 0), NOW)
        .unwrap();
    store
        .publish(ManifestEdit::default().add_sst(compaction, 0), NOW)
        .unwrap();
    let ids: Vec<u64> = store.current().ssts().iter().map(|e| e.sst_id).collect();
    assert_eq!(ids, [1, 2]);
}

#[test]
fn refused_edits_change_nothing() {
    let vfs = CrashVfs::new(CrashSeed(11));
    let mut store = full(&vfs, None);
    let before = (vfs.op_count(), store.current().clone());
    let backwards = [
        ManifestEdit::default().remove_sst(99),
        ManifestEdit::default().checkpoint(cut(2, 24, 50)),
        ManifestEdit::default().checkpoint(cut(4, 24, 40)),
    ];
    for edit in backwards {
        assert!(store.publish(edit, NOW).is_err());
    }
    assert_eq!((vfs.op_count(), store.current().clone()), before);

    let mut seal_at = |path: &str| {
        let mut writer = DurableFileWriter::create(Arc::new(vfs.clone()), Path::new(path))
            .map_err(|e| e.error)
            .unwrap();
        writer.write(b"x").map_err(|e| e.error).unwrap();
        writer.seal().map_err(|e| e.error).unwrap()
    };
    vfs.create_dir_all(Path::new("/e")).unwrap();
    // Nie vergeben, schon veröffentlicht, falscher Name, falsches Verzeichnis.
    let foreign = [
        "/d/sst-0000000000000063.sst",
        "/d/sst-0000000000000001.sst",
        "/d/sst-2.sst",
        "/e/sst-0000000000000002.sst",
    ]
    .map(&mut seal_at);
    store.allocate_sst_id().unwrap();
    for witness in foreign {
        assert!(store
            .publish(ManifestEdit::default().add_sst(witness, 0), NOW)
            .is_err());
    }
    assert_eq!(store.current(), &before.1);
    assert_eq!(store.poison_cause(), None);
}

#[test]
fn ids_on_disk_are_not_reused() {
    let vfs = CrashVfs::new(CrashSeed(12));
    let store = full(&vfs, None);
    let io = store.io.clone();
    drop(store);
    let loaded = load_plain(&vfs).unwrap().unwrap();
    let mut store = ManifestStore::resume(io, dir(), loaded, None, Some(17), NOW).unwrap();
    assert_eq!(store.allocate_sst_id().unwrap(), 18);
}

#[test]
fn short_writes_keep_length_and_digest() {
    let vfs = CrashVfs::new(CrashSeed(13));
    let mut store = fresh(&vfs, None);
    vfs.short_write(dir(), 0, 3);
    let sst = write_sst(&mut store, b"in kleinen Stuecken").unwrap();
    assert_eq!(sst.len, 19);
    store
        .publish(ManifestEdit::default().add_sst(sst, 0), NOW)
        .unwrap();
    let loaded = load_plain(&vfs).unwrap().unwrap();
    assert_intact(&vfs, &loaded);
}

/// Jede genannte SSTable ist da und trägt genau den Inhalt, den ihr Digest nennt.
fn assert_intact(vfs: &CrashVfs, manifest: &ManifestV3) {
    manifest.verify_ssts(vfs, dir()).unwrap();
    for entry in manifest.ssts() {
        let bytes = vfs.read(&dir().join(entry.file_name())).unwrap();
        assert_eq!(blake3::hash(&bytes), blake3::Hash::from(entry.digest));
    }
}

#[test]
fn missing_or_shortened_sst_is_reported() {
    let vfs = CrashVfs::new(CrashSeed(14));
    let store = full(&vfs, None);
    let path = dir().join(store.current().ssts()[0].file_name());
    let check = || store.current().verify_ssts(&vfs, dir());
    check().unwrap();
    vfs.write_atomic(&path, b"eine SSTabl").unwrap();
    assert!(matches!(check(), Err(ContextraError::SegmentCorrupt(_))));
    vfs.remove_file(&path).unwrap();
    assert!(matches!(check(), Err(ContextraError::SegmentCorrupt(_))));
}

/// Veröffentlichung = anlegen, schreiben, `fsync`, `rename`, `sync_dir`. Je Stelle: Wer darf es
/// erneut versuchen, wer ist vergiftet, und bleibt es danach bei keinem weiteren `fsync`?
#[test]
fn failure_at_every_step_poisons_or_leaves_the_old_generation() {
    use PoisonCauseKind::{FsyncFailed, WriteFailed};
    let expected = [
        (1, None, None),
        (2, None, Some(WriteFailed)),
        (3, None, Some(FsyncFailed)),
        (4, Some(WriteFailed), Some(WriteFailed)),
        (5, Some(FsyncFailed), Some(FsyncFailed)),
    ];
    for (step, on_full_disk, on_io_error) in expected {
        for (kind, poison) in [
            (ErrKind::NoSpace, on_full_disk),
            (ErrKind::Quota, on_full_disk),
            (ErrKind::Io, on_io_error),
        ] {
            let vfs = CrashVfs::new(CrashSeed(15));
            let mut store = full(&vfs, None);
            vfs.fail_op(vfs.op_count() + step, kind);
            let error = store.publish(ManifestEdit::default(), NOW).unwrap_err();
            assert_eq!(store.poison_cause(), poison, "Schritt {step}, {kind:?}");
            assert_eq!(
                crate::io_seam::is_replaced_sync_open(&error),
                step == 5,
                "Schritt {step}, {kind:?}"
            );
            let ops = vfs.op_count();
            let again = store.publish(ManifestEdit::default(), NOW);
            if poison.is_some() {
                assert!(matches!(again, Err(ContextraError::Poisoned { .. })));
                assert_eq!(vfs.op_count(), ops, "kein Zugriff nach dem Vergiften");
            } else {
                again.unwrap();
                assert_eq!(load_plain(&vfs).unwrap().unwrap().generation, 3);
            }
        }
    }
}

/// Nach gescheitertem `sync_dir` ist die neue Fassung lesbar, aber nicht dauerhaft. Erst das
/// Neuschreiben beim Öffnen macht sie es.
#[test]
fn resume_makes_an_ambiguous_generation_durable() {
    let vfs = CrashVfs::new(CrashSeed(16));
    let mut store = full(&vfs, None);
    vfs.fail_op(vfs.op_count() + 5, ErrKind::Io);
    assert!(store.publish(ManifestEdit::default(), NOW).is_err());
    let generation = |vfs: &CrashVfs| load_plain(vfs).unwrap().unwrap().generation;
    assert_eq!(generation(&vfs), 3);
    assert_eq!(generation(&vfs.restart(CrashPolicy::DropUnsynced)), 2);

    let loaded = load_plain(&vfs).unwrap().unwrap();
    ManifestStore::resume(store.io.clone(), dir(), loaded, None, None, NOW).unwrap();
    assert_eq!(generation(&vfs.restart(CrashPolicy::DropUnsynced)), 4);
}

#[test]
fn full_disk_does_not_prevent_opening() {
    let vfs = CrashVfs::new(CrashSeed(17));
    let store = full(&vfs, None);
    let loaded = load_plain(&vfs).unwrap().unwrap();
    vfs.fail_write(dir(), 0, ErrKind::NoSpace);
    let resumed =
        ManifestStore::resume(store.io.clone(), dir(), loaded.clone(), None, None, NOW).unwrap();
    assert_eq!(resumed.current(), &loaded);
    assert_eq!(resumed.poison_cause(), None);
}

/// Vier Generationen: leer, eine SSTable, Verdichtung mit Entfernen der alten Datei, Schnitt.
fn lifecycle(vfs: &CrashVfs, acked: &Cell<u64>) -> Result<()> {
    let io = prepare(vfs)?;
    let mut store = ManifestStore::create(io, dir(), STORE_ID, ProfileId::EDGE, None, NOW)?;
    acked.set(1);
    let first = write_sst(&mut store, b"erste Fassung")?;
    let first_path = first.path.clone();
    store.publish(ManifestEdit::default().add_sst(first, 0), NOW)?;
    acked.set(2);
    let second = write_sst(&mut store, b"zweite Fassung")?;
    store.publish(
        ManifestEdit::default().add_sst(second, 0).remove_sst(1),
        NOW,
    )?;
    acked.set(3);
    vfs.remove_file(&first_path)?;
    vfs.sync_dir(dir())?;
    store.publish(ManifestEdit::default().checkpoint(cut(2, 24, 9)), NOW)?;
    acked.set(4);
    Ok(())
}

#[test]
fn crash_at_every_step_yields_a_complete_generation() {
    let acked = Rc::new(Cell::new(0));
    let report = for_each_crash_point(
        |vfs| {
            let (vfs, acked) = (vfs.clone(), Rc::clone(&acked));
            acked.set(0);
            Scenario::new(move || lifecycle(&vfs, &acked).map_err(|e| e.to_string()))
        },
        &[
            CrashPolicy::DropUnsynced,
            CrashPolicy::KeepAll,
            CrashPolicy::PartialNamespace,
            CrashPolicy::TornTail { sector: 1 },
            CrashPolicy::ReorderSectors { sector: 64 },
        ],
        |vfs, _| {
            let acked = acked.get();
            let text = |e: ContextraError| e.to_string();
            let Some(loaded) = load_plain(vfs).map_err(text)? else {
                return if acked == 0 {
                    Ok(())
                } else {
                    Err(format!("Generation {acked} war bestätigt, MANIFEST fehlt"))
                };
            };
            let generation = loaded.generation;
            if generation != acked && generation != acked + 1 {
                return Err(format!("Generation {generation}, bestätigt {acked}"));
            }
            loaded.verify_ssts(vfs, dir()).map_err(text)?;
            assert_intact(vfs, &loaded);
            let ids: Vec<u64> = loaded.ssts().iter().map(|e| e.sst_id).collect();
            let expected: &[u64] = match generation {
                1 => &[],
                2 => &[1],
                _ => &[2],
            };
            if ids != expected {
                return Err(format!("Generation {generation} nennt {ids:?}"));
            }
            let io = StoreIo::new(Arc::new(vfs.clone()));
            ManifestStore::resume(io, dir(), loaded, None, None, NOW).map_err(text)?;
            let again = load_plain(vfs).map_err(text)?;
            if again.map(|m| m.generation) != Some(generation + 1) {
                return Err("nach dem Öffnen nicht neu geschrieben".into());
            }
            Ok(())
        },
    )
    .unwrap();
    assert!(!report.sampled);
    // 2 Verzeichnis, 4 Veröffentlichungen zu 5, 2 SSTables mit 3 Schreibstücken, 2 Entfernen.
    assert_eq!(report.total_ops, 2 + 4 * 5 + 2 * 7 + 2);
}

/// `B-551`: Nur was unter der bestätigten Grenze liegt, ist sicher Schaden.
#[test]
fn confirmed_boundary_separates_damage_from_torn_tail() {
    let vfs = CrashVfs::new(CrashSeed(18));
    let mut store = fresh(&vfs, None);
    let at = |seg_id, offset| WalPosition { seg_id, offset };
    let edit = ManifestEdit::default()
        .checkpoint(cut(3, 24, 9))
        .confirmed_wal(at(4, 500));
    store.publish(edit, NOW).unwrap();
    let confirmed = |store: &ManifestStore| store.current().confirmed_wal();
    assert_eq!(confirmed(&store), at(4, 500));

    // Ein neues Segment ohne Frame behauptet nichts über sich.
    let edit = ManifestEdit::default().confirmed_wal(at(5, 24));
    store.publish(edit, NOW).unwrap();
    assert_eq!(confirmed(&store), at(5, 0));

    // Der Schnitt zieht die Grenze mit; rückwärts läuft sie nie.
    let edit = ManifestEdit::default().checkpoint(cut(6, 24, 20));
    store.publish(edit, NOW).unwrap();
    let edit = ManifestEdit::default().confirmed_wal(at(3, 30));
    store.publish(edit, NOW).unwrap();
    assert_eq!(confirmed(&store), at(6, 0));
}

#[test]
fn sst_names_are_canonical() {
    for id in [1, 0xAB, u64::MAX] {
        assert_eq!(parse_sst_file_name(&sst_file_name(id)), Some(id));
    }
    for name in [
        "sst-1.sst",
        "sst-00000000000000AB.sst",
        "sst-+000000000000001.sst",
        "sst-00000000000000001.sst",
        "sst-0000000000000001.sst.tmp",
        "sst-00000000000000000001-000000.sst",
    ] {
        assert_eq!(parse_sst_file_name(name), None, "{name}");
    }
}

/// Der Beleg des `SstableBuilder` beschreibt genau die Bytes auf der Platte, und nach einem
/// Fehler an beliebiger Stelle bleibt weder Ziel- noch Temp-Datei liegen.
#[tokio::test]
async fn built_sst_matches_its_witness_or_leaves_nothing() {
    async fn build(vfs: &CrashVfs, path: &Path) -> Result<DurableFileWitness> {
        let mut builder =
            crate::sstable::SstableBuilder::create_with_vfs(path, None, Arc::new(vfs.clone()))
                .await?;
        for i in 0..2_000u32 {
            let key = format!("k{i:05}");
            builder.add(key.as_bytes(), &[7; 40], 9, 9).await?;
        }
        builder.finish_durable().map(|(_, witness)| witness)
    }
    let vfs = CrashVfs::new(CrashSeed(21));
    let mut store = fresh(&vfs, None);
    let path = dir().join(sst_file_name(store.allocate_sst_id().unwrap()));
    let before = vfs.op_count();
    let witness = build(&vfs, &path).await.unwrap();
    let steps = vfs.op_count() - before;
    store
        .publish(ManifestEdit::default().add_sst(witness, 0), NOW)
        .unwrap();
    assert_intact(&vfs, store.current());

    // Ohne `sync_dir` als letzten Schritt: Danach steht der Name schon.
    for step in 1..steps {
        let vfs = CrashVfs::new(CrashSeed(22));
        vfs.create_dir_all(dir()).unwrap();
        vfs.fail_op(vfs.op_count() + step, ErrKind::NoSpace);
        assert!(build(&vfs, &path).await.is_err(), "Schritt {step}");
        assert!(vfs.read_dir(dir()).unwrap().is_empty(), "Schritt {step}");
    }
}

/// Die Uhr eines Geräts ohne Batterie beginnt bei null: Die veröffentlichte Zeit fällt nie, und
/// kein Grabstein datiert in die Zukunft, sonst liefe seine Frist zu lang.
#[test]
fn clock_never_runs_backwards() {
    let vfs = CrashVfs::new(CrashSeed(21));
    let mut store = fresh(&vfs, None);
    store.publish(ManifestEdit::default(), NOW + 10).unwrap();
    let sst = write_sst(&mut store, b"mit Grabstein").unwrap();
    store
        .publish(ManifestEdit::default().add_sst(sst, NOW + 99), 3)
        .unwrap();
    let loaded = load_plain(&vfs).unwrap().unwrap();
    assert_eq!(loaded.clock_hwm_unix_ms, NOW + 10);
    let stamps: Vec<u64> = loaded
        .ssts()
        .iter()
        .map(|e| e.oldest_tombstone_unix_ms)
        .collect();
    assert_eq!(stamps, [NOW + 10]);

    let io = store.io.clone();
    let resumed = ManifestStore::resume(io, dir(), loaded, None, None, 0).unwrap();
    assert_eq!(resumed.current().clock_hwm_unix_ms, NOW + 10);
}

#[test]
fn schluesselkennung_ohne_mac_liest_dieselben_felder() {
    let vfs = CrashVfs::new(CrashSeed(1));
    assert_eq!(peek_key_identity(&vfs, dir()).unwrap(), None);
    full(&vfs, Some(key()));
    let identity = peek_key_identity(&vfs, dir()).unwrap().unwrap();
    assert_eq!(identity.store_id, STORE_ID);
    assert_eq!(identity.epoch_kek_id, 1);
}
