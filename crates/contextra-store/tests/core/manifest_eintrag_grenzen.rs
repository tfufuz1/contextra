//! Erschöpfende Grenzfälle des Manifest-Formats gegen die echten Decoder und echte Dateien.
//!
//! - v1: Roundtrip je Variante, jede Kürzung, jeder Bitflip, gefälschte Zähler mit gültiger CRC.
//! - v2: Schnitt an jedem Byte-Offset (SPEC §10.2 A-1) und Bitflip an jeder Stelle. Ein Fehler vor
//!   dem letzten Frame darf nie als Tail-Truncation durchgehen, sonst verschwinden bestätigte
//!   Einträge ohne Meldung.

use contextra_store::csg2::Csg2Kind;
use contextra_store::manifest::{FusedFlushArtifacts, Manifest, ManifestEntry, SegmentRef};
use contextra_store::wal::mfw5::WalCheckpoint;
use contextra_types::{CatalogColId, CommitSeq, GenerationId, TenantId};
use std::path::{Path, PathBuf};

fn p(name: &str) -> PathBuf {
    PathBuf::from(name)
}

fn v1_eintraege() -> Vec<ManifestEntry> {
    vec![
        ManifestEntry::Add {
            path: p("a.sst"),
            max_tx: 0,
        },
        ManifestEntry::Add {
            path: p("größe-ä.sst"),
            max_tx: u64::MAX,
        },
        ManifestEntry::Remove { path: p("") },
        ManifestEntry::Remove { path: p("b.sst") },
        ManifestEntry::RollbackComplete { target_tx: 0 },
        ManifestEntry::RollbackComplete {
            target_tx: u64::MAX,
        },
        ManifestEntry::Replace {
            removed: vec![],
            added: p("c.sst"),
            added_max_tx: 1,
        },
        ManifestEntry::Replace {
            removed: vec![p("x.sst"), p(""), p("y.sst")],
            added: p("z.sst"),
            added_max_tx: u64::MAX,
        },
        ManifestEntry::WalCheckpoint { hmac: [0; 32] },
        ManifestEntry::WalCheckpoint { hmac: [0xFF; 32] },
    ]
}

/// `[crc][payload]`, wie `from_bytes` es erwartet, mit korrekter CRC über beliebige Nutzlast.
fn mit_crc(payload: &[u8]) -> Vec<u8> {
    let mut out = crc32fast::hash(payload).to_le_bytes().to_vec();
    out.extend_from_slice(payload);
    out
}

#[test]
fn v1_roundtrip_jeder_variante() {
    for e in v1_eintraege() {
        let bytes = e.to_bytes().unwrap();
        let len = u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
        assert_eq!(len, bytes.len() - 4, "Längenpräfix: {e:?}");
        assert_eq!(ManifestEntry::from_bytes(&bytes[4..]).unwrap(), e);
    }
}

#[test]
fn v1_kann_v2_varianten_nicht_kodieren() {
    let nur_v2 = [
        ManifestEntry::StoreFormat { version: 8 },
        ManifestEntry::WalCheckpointV5(WalCheckpoint {
            min_replay_seg_id: 1,
            min_replay_offset: 2,
            anchor_tag: [3; 16],
            retired_hwm_seq: CommitSeq::from_wire(4),
        }),
        ManifestEntry::FusedFlush {
            applied_seq: CommitSeq::from_wire(1),
            sst_files: vec![],
            artifacts: FusedFlushArtifacts::default(),
        },
    ];
    for e in nur_v2 {
        assert!(e.to_bytes().is_err(), "{e:?}");
    }
}

#[test]
fn v1_jede_kuerzung_und_jeder_anhang_wird_abgelehnt() {
    for e in v1_eintraege() {
        let bytes = e.to_bytes().unwrap();
        let payload = &bytes[8..];
        for cut in 0..payload.len() {
            // Mit passender CRC: die Ablehnung muss aus der Strukturprüfung kommen.
            assert!(
                ManifestEntry::from_bytes(&mit_crc(&payload[..cut])).is_err(),
                "Kürzung auf {cut} angenommen: {e:?}"
            );
        }
        let mut laenger = payload.to_vec();
        laenger.push(0);
        assert!(
            ManifestEntry::from_bytes(&mit_crc(&laenger)).is_err(),
            "Anhang angenommen: {e:?}"
        );
    }
}

#[test]
fn v1_jeder_einzelbitflip_wird_erkannt() {
    for e in v1_eintraege() {
        let bytes = e.to_bytes().unwrap();
        let daten = &bytes[4..];
        for i in 0..daten.len() {
            for bit in 0..8 {
                let mut kaputt = daten.to_vec();
                kaputt[i] ^= 1 << bit;
                assert!(
                    ManifestEntry::from_bytes(&kaputt).is_err(),
                    "Flip {i}/{bit} angenommen: {e:?}"
                );
            }
        }
    }
}

#[test]
fn v1_unbekannte_tags_werden_abgelehnt() {
    for tag in 5..=u8::MAX {
        assert!(ManifestEntry::from_bytes(&mit_crc(&[tag, 0, 0, 0, 0])).is_err());
    }
}

#[test]
fn v1_gefaelschte_laengen_und_zaehler_mit_gueltiger_crc() {
    let max = u32::MAX.to_le_bytes();
    let add = [&[0u8][..], &[0; 8], &max].concat();
    let remove = [&[1u8][..], &max].concat();
    let added = [&[3u8][..], &[0; 16], &max].concat();
    let count = [&[3u8][..], &[0; 16], &[0; 4], &max].concat();
    let removed_len = [&[3u8][..], &[0; 16], &[0; 4], &1u32.to_le_bytes(), &max].concat();
    for payload in [add, remove, added, count, removed_len] {
        assert!(ManifestEntry::from_bytes(&mit_crc(&payload)).is_err());
    }
}

#[test]
fn v1_ungueltiges_utf8_in_jedem_pfadfeld() {
    let eins = 1u32.to_le_bytes();
    let bad = [0xFFu8];
    let payloads = [
        [&[0u8][..], &[0; 8], &eins, &bad].concat(),
        [&[1u8][..], &eins, &bad].concat(),
        [&[3u8][..], &[0; 16], &eins, &bad, &[0; 4]].concat(),
        [&[3u8][..], &[0; 16], &[0; 4], &eins, &eins, &bad].concat(),
    ];
    for payload in payloads {
        let err = ManifestEntry::from_bytes(&mit_crc(&payload)).unwrap_err();
        assert!(err.to_string().contains("UTF-8"), "{err}");
    }
}

fn segment(kind: Csg2Kind, file: &str) -> SegmentRef {
    SegmentRef {
        kind,
        tenant: TenantId::SYSTEM,
        col: CatalogColId(u32::MAX),
        gen: GenerationId(u64::MAX),
        slot_lo: 0,
        slot_hi: u32::MAX,
        file: file.to_owned(),
        blake3_prefix: [7; 8],
        len: u64::MAX,
    }
}

/// Batches, die zusammen jede v2-Variante und jede Form der Artefaktliste enthalten.
fn v2_batches() -> Vec<Vec<ManifestEntry>> {
    let fused = |hnsw: Vec<(u32, String)>| ManifestEntry::FusedFlush {
        applied_seq: CommitSeq::from_wire(42),
        sst_files: vec![p("f1.sst"), p("f2.sst")],
        artifacts: FusedFlushArtifacts {
            time_index_file: Some("time_index-42.bin".into()),
            actor_state_file: None,
            vis_table_file: Some(String::new()),
            segments: vec![segment(Csg2Kind::from_u8(1).unwrap(), "seg.csg2")],
            hnsw_snapshots: hnsw,
        },
    };
    vec![
        vec![ManifestEntry::Add {
            path: p("sst-1.sst"),
            max_tx: 10,
        }],
        vec![
            ManifestEntry::Add {
                path: p("sst-2.sst"),
                max_tx: u64::MAX,
            },
            ManifestEntry::Remove {
                path: p("sst-1.sst"),
            },
        ],
        vec![ManifestEntry::Replace {
            removed: vec![p("sst-2.sst")],
            added: p("sst-4.sst"),
            added_max_tx: 77,
        }],
        vec![
            ManifestEntry::RollbackComplete { target_tx: 5 },
            ManifestEntry::WalCheckpoint { hmac: [9; 32] },
            ManifestEntry::WalCheckpointV5(WalCheckpoint {
                min_replay_seg_id: u32::MAX,
                min_replay_offset: u64::MAX,
                anchor_tag: [3; 16],
                retired_hwm_seq: CommitSeq::from_wire(4),
            }),
        ],
        vec![fused(vec![])],
        vec![fused(vec![(1, "h1.bin".into())])],
        vec![fused(vec![
            (1, "h1.bin".into()),
            (u32::MAX, "h2.bin".into()),
        ])],
        vec![ManifestEntry::Add {
            path: p("sst-9.sst"),
            max_tx: 99,
        }],
    ]
}

struct Stufe {
    /// Dateilänge nach diesem Frame.
    ende: usize,
    /// Was `load` bei genau dieser Länge liefert.
    eintraege: Vec<ManifestEntry>,
}

/// Schreibt das Manifest über die Produktions-API und hält nach jedem Frame den Stand fest.
async fn baue(path: &Path) -> (Vec<u8>, Vec<Stufe>) {
    let manifest = Manifest::open(path).await.unwrap();
    let mut stufen = vec![Stufe {
        ende: std::fs::read(path).unwrap().len(),
        eintraege: Manifest::load(path).await.unwrap(),
    }];
    let mut erwartet = stufen[0].eintraege.clone();
    for batch in v2_batches() {
        manifest.append_batch(&batch).await.unwrap();
        erwartet.extend(batch);
        let geladen = Manifest::load(path).await.unwrap();
        assert_eq!(geladen, erwartet, "Roundtrip über die Datei");
        stufen.push(Stufe {
            ende: std::fs::read(path).unwrap().len(),
            eintraege: geladen,
        });
    }
    drop(manifest);
    (std::fs::read(path).unwrap(), stufen)
}

#[tokio::test]
async fn v2_schnitt_an_jedem_byte_liefert_genau_die_vollstaendigen_frames() {
    let dir = tempfile::tempdir().unwrap();
    let (raw, stufen) = baue(&dir.path().join("MANIFEST")).await;
    let ziel = dir.path().join("schnitt");
    let mut fehler = Vec::new();
    for cut in stufen[0].ende..=raw.len() {
        std::fs::write(&ziel, &raw[..cut]).unwrap();
        let soll = stufen.iter().rev().find(|s| s.ende <= cut).unwrap();
        match Manifest::load(&ziel).await {
            Ok(ist) if ist == soll.eintraege => {}
            Ok(ist) => fehler.push(format!(
                "Schnitt {cut}: {} statt {} Einträge",
                ist.len(),
                soll.eintraege.len()
            )),
            Err(e) => fehler.push(format!("Schnitt {cut}: {e}")),
        }
    }
    assert!(
        fehler.is_empty(),
        "{} Abweichungen:\n{}",
        fehler.len(),
        fehler.join("\n")
    );
}

#[tokio::test]
async fn v2_nach_schnitt_repariert_open_und_nimmt_neue_eintraege_an() {
    let dir = tempfile::tempdir().unwrap();
    let (raw, stufen) = baue(&dir.path().join("MANIFEST")).await;
    let ziel = dir.path().join("reparatur");
    let neu = ManifestEntry::Add {
        path: p("nachher.sst"),
        max_tx: 1234,
    };
    for paar in stufen.windows(2) {
        let (vor, nach) = (&paar[0], &paar[1]);
        for cut in [vor.ende + 1, (vor.ende + nach.ende) / 2, nach.ende - 1] {
            std::fs::write(&ziel, &raw[..cut]).unwrap();
            let manifest = Manifest::open(&ziel).await.unwrap();
            manifest.append(&neu).await.unwrap();
            drop(manifest);
            let mut soll = vor.eintraege.clone();
            soll.push(neu.clone());
            assert_eq!(Manifest::load(&ziel).await.unwrap(), soll, "Schnitt {cut}");
        }
    }
}

#[tokio::test]
async fn v2_bitflip_verliert_nie_still_einen_frame_vor_dem_letzten() {
    let dir = tempfile::tempdir().unwrap();
    let (raw, stufen) = baue(&dir.path().join("MANIFEST")).await;
    let ziel = dir.path().join("flip");
    let alle = &stufen.last().unwrap().eintraege;
    let ohne_letzten = &stufen[stufen.len() - 2];
    let mut fehler = Vec::new();
    for i in stufen[0].ende..raw.len() {
        for maske in [0x01u8, 0x10, 0x80, 0xFF] {
            let mut kaputt = raw.clone();
            kaputt[i] ^= maske;
            std::fs::write(&ziel, &kaputt).unwrap();
            match Manifest::load(&ziel).await {
                Err(_) => {}
                Ok(ist) if i >= ohne_letzten.ende && ist == ohne_letzten.eintraege => {}
                Ok(ist) => fehler.push(format!(
                    "Offset {i}, Maske {maske:#04x}: Ok mit {} von {} Einträgen",
                    ist.len(),
                    alle.len()
                )),
            }
        }
    }
    assert!(
        fehler.is_empty(),
        "{} stille Abweichungen:\n{}",
        fehler.len(),
        fehler.join("\n")
    );
}
