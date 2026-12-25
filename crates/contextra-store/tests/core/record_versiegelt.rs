//! `D-229` Teilschritt 3 (`L-7`): versiegelte Records, Vektoren und Manifest-URI/MIME. Alte
//! Dekodierer lehnen die neuen Versionsbytes ab; ein fremder DEK, eine fremde Collection oder
//! ein fremdes Dokument öffnet nichts.

use bytes::Bytes;
use contextra_ports::{CommitOutcome, CommitRequest, DurableBatch, StagedOp, StorageEngine, WalOp};
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_store::record::{
    decode_sealed_value, decode_vector_into, ChunkRecord, ChunkSlotRef, DocumentManifest,
    ManifestSource, RecordFlags, SealedDocumentManifest, StagedDocumentManifest,
    StagedSealedDocumentManifest, SEALED_MANIFEST_VERSION, SEALED_VALUE_VERSION,
};
use contextra_store::wal::mfw5::{
    encode_frame, FrameSite, Mfw5Header, MFW5_FLAG_DERIVED_WAL_KEY, MFW5_FLAG_ENCRYPTED,
    MFW5_FORMAT_VERSION, MFW5_HEADER_LEN,
};
use contextra_store::RealFs;
use contextra_types::{
    CatalogColId, ChunkSlot, CollectionName, CommitSeq, ContextraError, DeploymentProfile, DocKey,
    GenerationId, Result, TenantId,
};
use std::path::Path;
use std::sync::Arc;

const PASS: &str = "passphrase-kanarie-3318";
const TEXT: &str = "text-kanarie-8841-text-kanarie-8841";
const URI: &str = "file:///uri-kanarie-2207.txt";
const T: TenantId = TenantId(1);
const C: CatalogColId = CatalogColId(1);

fn secret() -> contextra_crypto::SecretString {
    contextra_crypto::SecretString::new(PASS.to_string())
}

fn config(dir: &Path) -> LsmConfig {
    LsmConfig {
        path: dir.to_path_buf(),
        encryption_passphrase: Some(Arc::new(secret())),
        ..Default::default()
    }
}

fn key(name: &str) -> DocKey {
    DocKey::try_new(name.as_bytes().to_vec()).unwrap()
}

fn record(doc: &str) -> ChunkRecord {
    ChunkRecord {
        doc_key: key(doc),
        chunk_index: 0,
        section_id: "s".into(),
        flags: RecordFlags::new(false, 1),
        metadata: Default::default(),
        text: TEXT.into(),
    }
}

fn source() -> ManifestSource {
    ManifestSource {
        uri: URI.into(),
        mime: "text/plain".into(),
        pages: 3,
    }
}

struct Sealed {
    record: Vec<u8>,
    vector: Vec<u8>,
    source: Vec<u8>,
}

async fn seal(store: &LsmStorage, doc: &'static str) -> Sealed {
    store.ensure_document_keys(T, C, &[key(doc)]).await.unwrap();
    store
        .with_document_crypto(move |c| {
            Ok(Sealed {
                record: c.seal_record(T, C, &record(doc))?.to_vec(),
                vector: c.seal_vector(T, C, &key(doc), &[1.5, -2.0, 0.25])?.to_vec(),
                source: c.seal_source(T, C, &key(doc), &source())?,
            })
        })
        .await
        .unwrap()
}

async fn ensure_collection(store: &LsmStorage) {
    let outcome = store
        .submit_commit(CommitRequest::CreateCollection {
            tenant: T,
            name: CollectionName::try_new("docs").unwrap(),
            expected_dim: Some(3),
            fingerprint_bytes: Some(b"fp-v1".to_vec()),
        })
        .await;
    assert!(
        matches!(outcome, CommitOutcome::Committed(_)),
        "{outcome:?}"
    );
}

async fn commit_sealed_doc(store: &LsmStorage, doc: &'static str) -> Sealed {
    ensure_collection(store).await;
    let sealed = seal(store, doc).await;
    let staged_manifest = StagedSealedDocumentManifest {
        content_hash: [0x11; 32],
        chunk_slots: vec![ChunkSlotRef::New(0)],
        sealed_source: sealed.source.clone(),
        pages: 3,
        acl_labels: Default::default(),
        embedding_fingerprint: b"fp-v1".to_vec(),
        ingested_at_ms: 1_700_000_000_000,
        version: 1,
    };
    let outcome = store
        .submit_commit(CommitRequest::SubmitBatch {
            ops: vec![
                StagedOp::PutSealedChunk {
                    tenant: T,
                    col: C,
                    record_bytes: Bytes::from(sealed.record.clone()),
                    vector: Some((3, Bytes::from(sealed.vector.clone()))),
                },
                StagedOp::PutManifest {
                    tenant: T,
                    col: C,
                    expected_version: None,
                    doc_key: key(doc),
                    manifest_bytes: Bytes::from(staged_manifest.encode().unwrap()),
                },
            ],
        })
        .await;
    assert!(
        matches!(outcome, CommitOutcome::Committed(_)),
        "{outcome:?}"
    );
    sealed
}

/// `(Record, Vektor, Quelle)` je als Ergebnis, mit den angegebenen Orten geöffnet.
async fn open(
    store: &LsmStorage,
    tenant: TenantId,
    col: CatalogColId,
    doc: &'static str,
    sealed: (Vec<u8>, Vec<u8>, Vec<u8>),
) -> (
    Result<ChunkRecord>,
    Result<Vec<f32>>,
    Result<ManifestSource>,
) {
    let (rec, vec, src) = sealed;
    store
        .with_document_crypto(move |c| {
            let mut values = Vec::new();
            Ok((
                c.open_record(tenant, col, &rec),
                c.open_vector(tenant, col, &key(doc), &vec, &mut values)
                    .map(|_| values),
                c.open_source(tenant, col, &key(doc), &src, 3),
            ))
        })
        .await
        .unwrap()
}

fn all(s: &Sealed) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    (s.record.clone(), s.vector.clone(), s.source.clone())
}

fn crypto_error<T: std::fmt::Debug>(r: Result<T>) {
    assert!(matches!(r, Err(ContextraError::Crypto(_))), "{r:?}");
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

#[tokio::test]
async fn versiegeltes_laesst_sich_auch_nach_neustart_oeffnen() {
    let tmp = tempfile::tempdir().unwrap();
    let store = LsmStorage::open(config(tmp.path())).await.unwrap();
    let a = commit_sealed_doc(&store, "doc-a").await;
    for bytes in [&a.record, &a.vector] {
        assert_eq!(bytes.first(), Some(&SEALED_VALUE_VERSION));
    }
    assert!(!contains(&a.record, TEXT.as_bytes()));
    assert!(!contains(&a.record, b"doc-a"));
    assert!(!contains(&a.source, URI.as_bytes()));
    assert!(!contains(&a.source, b"text/plain"));
    store.close().await.unwrap();
    drop(store);

    let store = LsmStorage::open(config(tmp.path())).await.unwrap();
    assert_eq!(store.open_report().orphan_deks_collected, 0);
    let (rec, vec, src) = open(&store, T, C, "doc-a", all(&a)).await;
    assert_eq!(rec.unwrap(), record("doc-a"));
    assert_eq!(vec.unwrap(), vec![1.5, -2.0, 0.25]);
    assert_eq!(src.unwrap(), source());
    store.close().await.unwrap();
}

#[tokio::test]
async fn alte_dekodierer_lehnen_versiegeltes_ab() {
    let tmp = tempfile::tempdir().unwrap();
    let store = LsmStorage::open(config(tmp.path())).await.unwrap();
    let a = seal(&store, "doc-a").await;
    store.close().await.unwrap();

    assert!(ChunkRecord::decode(&a.record).is_err());
    let mut values = Vec::new();
    assert!(decode_vector_into(&a.vector, &mut values).is_err());
    assert!(values.is_empty());

    let manifest = SealedDocumentManifest {
        content_hash: [7; 32],
        chunk_slots: vec![ChunkSlot(4), ChunkSlot(9)],
        gen: GenerationId(2),
        sealed_source: a.source.clone(),
        pages: 3,
        acl_labels: ["intern".to_string()].into(),
        embedding_fingerprint: vec![1, 2],
        ingested_at_ms: 11,
        version: 5,
    };
    let bytes = manifest.encode().unwrap();
    assert_eq!(bytes.first(), Some(&SEALED_MANIFEST_VERSION));
    assert_eq!(SealedDocumentManifest::decode(&bytes).unwrap(), manifest);
    assert!(DocumentManifest::decode(&bytes).is_err());
    assert!(StagedDocumentManifest::decode(&bytes).is_err());
    for len in 0..bytes.len() {
        assert!(SealedDocumentManifest::decode(&bytes[..len]).is_err());
    }
    let mut long = bytes.clone();
    long.push(0);
    assert!(SealedDocumentManifest::decode(&long).is_err());
    assert!(decode_sealed_value(&[SEALED_VALUE_VERSION]).is_err());
    assert!(decode_sealed_value(&[1, 2, 3]).is_err());
}

#[tokio::test]
async fn fremdes_dokument_fremde_collection_und_falscher_dek_scheitern() {
    let tmp = tempfile::tempdir().unwrap();
    let store = LsmStorage::open(config(tmp.path())).await.unwrap();
    let a = seal(&store, "doc-a").await;
    let b = seal(&store, "doc-b").await;

    // Fremdes Dokument: Vektor und URI von `doc-a` sind nicht die von `doc-b`.
    let (_, vec, src) = open(&store, T, C, "doc-b", all(&a)).await;
    crypto_error(vec);
    crypto_error(src);

    for (tenant, col) in [(T, CatalogColId(2)), (TenantId(2), C)] {
        let (rec, vec, src) = open(&store, tenant, col, "doc-a", all(&a)).await;
        crypto_error(rec);
        crypto_error(vec);
        crypto_error(src);
    }

    // Falscher DEK: die `dek_id` im Umschlagkopf zeigt auf den Schlüssel von `doc-b`.
    let graft = |mine: &[u8], other: &[u8], at: usize| {
        let mut out = mine.to_vec();
        out[at..at + 4].copy_from_slice(&other[at..at + 4]);
        assert_ne!(out, mine);
        out
    };
    // Record und Vektor: Versionsbyte vor dem Umschlag, die Quelle ist der nackte Umschlag.
    let wrong = (
        graft(&a.record, &b.record, 2),
        graft(&a.vector, &b.vector, 2),
        graft(&a.source, &b.source, 1),
    );
    let (rec, vec, src) = open(&store, T, C, "doc-a", wrong).await;
    crypto_error(rec);
    crypto_error(vec);
    crypto_error(src);

    // Die Arten sind nicht tauschbar.
    let swapped = (a.vector.clone(), a.record.clone(), a.source.clone());
    let (rec, vec, _) = open(&store, T, C, "doc-a", swapped).await;
    crypto_error(rec);
    crypto_error(vec);
    store.close().await.unwrap();
}

#[tokio::test]
async fn ohne_dek_wird_nicht_versiegelt() {
    let tmp = tempfile::tempdir().unwrap();
    let store = LsmStorage::open(config(tmp.path())).await.unwrap();
    let err = store
        .with_document_crypto(|c| c.seal_record(T, C, &record("doc-a")))
        .await
        .unwrap_err();
    assert!(matches!(err, ContextraError::Conflict(_)), "{err:?}");
    store.close().await.unwrap();
    for err in [
        store.ensure_document_keys(T, C, &[key("doc-a")]).await,
        store.with_document_crypto(|_| Ok(())).await,
    ] {
        assert!(err.is_err(), "nach close");
    }
}

#[tokio::test]
async fn ohne_registratur_ist_die_faehigkeit_nicht_vorhanden() {
    let plain = tempfile::tempdir().unwrap();
    let v1 = tempfile::tempdir().unwrap();
    contextra_crypto::KeyManager::create(
        &RealFs,
        v1.path(),
        &secret(),
        &contextra_crypto::KdfParams::DEFAULT,
    )
    .unwrap();
    let unencrypted = LsmConfig {
        path: plain.path().to_path_buf(),
        ..Default::default()
    };
    for cfg in [unencrypted, config(v1.path())] {
        let dir = cfg.path.clone();
        let store = LsmStorage::open(cfg).await.unwrap();
        for err in [
            store.ensure_document_keys(T, C, &[key("doc-a")]).await,
            store.with_document_crypto(|_| Ok(())).await,
        ] {
            assert!(
                matches!(err, Err(ContextraError::CapabilityUnsupported(_))),
                "{err:?}"
            );
        }
        store.close().await.unwrap();
        assert!(!dir.join("keys").exists());
    }
}

#[tokio::test]
async fn open_records_gemischter_stapel_isoliert_fehler_und_haelt_reihenfolge() {
    let tmp = tempfile::tempdir().unwrap();
    let store = LsmStorage::open(config(tmp.path())).await.unwrap();

    let plain = Bytes::from(record("doc-plain").encode().unwrap());
    let a = seal(&store, "doc-a").await;
    let b = seal(&store, "doc-b").await;
    let c = seal(&store, "doc-c").await;

    let broken_envelope = Bytes::from_static(&[SEALED_VALUE_VERSION, 0x01, 0x02]);

    // Unbekannter/widerrufener DEK: `dek_id` im Kopf auf nicht vergebene Kennung setzen.
    let mut unknown_dek = a.record.clone();
    unknown_dek[2..6].copy_from_slice(&0xFFFF_FFFE_u32.to_le_bytes());

    // Fremder Dokument-DEK: `dek_id` von `doc-b` in den Umschlag von `doc-a` einsetzen
    // (Schlüssel und AAD passen nicht zusammen).
    let mut foreign_dek = a.record.clone();
    foreign_dek[2..6].copy_from_slice(&b.record[2..6]);
    assert_ne!(foreign_dek, a.record);

    // Fremde Collection: gültig versiegelt in `CatalogColId(2)`, aber geöffnet in `C`.
    let other_col = CatalogColId(2);
    store
        .ensure_document_keys(T, other_col, &[key("doc-foreign")])
        .await
        .unwrap();
    let foreign_col = store
        .with_document_crypto(move |c| c.seal_record(T, other_col, &record("doc-foreign")))
        .await
        .unwrap();

    let batch = vec![
        plain,
        Bytes::from(a.record),
        broken_envelope,
        Bytes::from(unknown_dek),
        Bytes::from(foreign_dek),
        foreign_col,
        Bytes::from(c.record),
    ];

    let out = store
        .with_document_crypto(move |crypto| crypto.open_records(T, C, &batch))
        .await
        .unwrap();

    assert_eq!(out.len(), 7);
    let mut results = out.into_iter();
    assert_eq!(results.next().unwrap().unwrap(), record("doc-plain"));
    assert_eq!(results.next().unwrap().unwrap(), record("doc-a"));
    crypto_error(results.next().unwrap());
    crypto_error(results.next().unwrap());
    crypto_error(results.next().unwrap());
    crypto_error(results.next().unwrap());
    assert_eq!(results.next().unwrap().unwrap(), record("doc-c"));
    assert!(results.next().is_none());

    store.close().await.unwrap();
}

/// `AP3-7` (`D-229` §3): Ein vor dem Absturz angelegter Dokument-DEK ohne Commit (`orphan`) wird
/// beim nächsten Öffnen nach WAL-Replay eingesammelt; ein nur im WAL stehender Commit (`live`,
/// ohne Flush) behält seinen DEK und bleibt lesbar.
#[tokio::test]
async fn orphan_dek_wird_beim_oeffnen_nach_replay_eingesammelt() {
    let tmp = tempfile::tempdir().unwrap();
    let store = LsmStorage::open(config(tmp.path())).await.unwrap();
    let orphan_sealed = seal(&store, "orphan").await;
    let live_sealed = commit_sealed_doc(&store, "live").await;
    store.close().await.unwrap();
    drop(store);

    let store = LsmStorage::open(config(tmp.path())).await.unwrap();
    assert_eq!(store.open_report().orphan_deks_collected, 1);

    // `live` ist weiterhin vorhanden und lesbar.
    let (rec, vec, src) = open(&store, T, C, "live", all(&live_sealed)).await;
    assert_eq!(rec.unwrap(), record("live"));
    assert_eq!(vec.unwrap(), vec![1.5, -2.0, 0.25]);
    assert_eq!(src.unwrap(), source());

    // `orphan` wurde widerrufen: Öffnen scheitert mit `Crypto`, Versiegeln mit `Conflict`.
    let (rec, vec, src) = open(&store, T, C, "orphan", all(&orphan_sealed)).await;
    crypto_error(rec);
    crypto_error(vec);
    crypto_error(src);
    let seal_err = store
        .with_document_crypto(|c| c.seal_record(T, C, &record("orphan")))
        .await
        .unwrap_err();
    assert!(
        matches!(seal_err, ContextraError::Conflict(_)),
        "{seal_err:?}"
    );
    store.close().await.unwrap();
    drop(store);

    // Zweites Öffnen ist idempotent: kein weiterer verwaister DEK vorhanden.
    let store = LsmStorage::open(config(tmp.path())).await.unwrap();
    assert_eq!(store.open_report().orphan_deks_collected, 0);
    store.close().await.unwrap();
}

/// `AP3-7` Fail-Safe: Liegen Dateien in `quarantine/` oder `orphan/` (außer `.open_gen`),
/// bricht die Bereinigung konservativ mit `orphan_deks_collected == 0` ab und behält jeden DEK.
#[tokio::test]
async fn orphan_dek_bleibt_bei_quarantaene_datei_erhalten() {
    for (sub, filename) in [("quarantine", "rest.bin"), ("orphan", "rest.csg")] {
        let tmp = tempfile::tempdir().unwrap();
        let store = LsmStorage::open(config(tmp.path())).await.unwrap();
        let orphan_sealed = seal(&store, "orphan").await;
        store.close().await.unwrap();
        drop(store);

        let dir = tmp.path().join(sub);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(filename), b"blocker").unwrap();

        let store = LsmStorage::open(config(tmp.path())).await.unwrap();
        assert_eq!(
            store.open_report().orphan_deks_collected,
            0,
            "Fail-Safe in {sub}/{filename}"
        );
        let (rec, vec, src) = open(&store, T, C, "orphan", all(&orphan_sealed)).await;
        assert_eq!(rec.unwrap(), record("orphan"));
        assert_eq!(vec.unwrap(), vec![1.5, -2.0, 0.25]);
        assert_eq!(src.unwrap(), source());
        store.close().await.unwrap();
    }
}

/// `AP3-6` (`B-304`): Neue verschlüsselte WAL-Segmente tragen Flag `0x03`; in einem migrierten
/// v1→v2-Store (ohne `SEALED_SINCE_GENESIS`) wird ein bestehendes Altsegment mit Flag `0x01`
/// (roher Store-DEK) beim Öffnen versiegelt und neue Commits landen im Folgesegment `seg_id + 1`
/// mit Flag `0x03`. Ein neuer `SEALED_SINCE_GENESIS`-Store lehnt `0x01` hingegen fail-closed ab.
#[tokio::test]
async fn wal_altsegment_0x01_bleibt_versiegelt_und_folge_segment_nutzt_0x03() {
    let tmp = tempfile::tempdir().unwrap();
    contextra_crypto::KeyManager::create(
        &RealFs,
        tmp.path(),
        &secret(),
        &contextra_crypto::KdfParams::DEFAULT,
    )
    .unwrap();
    let store = LsmStorage::open(config(tmp.path())).await.unwrap();
    store.close().await.unwrap();
    drop(store);
    LsmStorage::migrate_keys_v1(config(tmp.path()))
        .await
        .unwrap();

    // Store-DEK aus der Registratur laden und ein Altsegment (`wal_000001.wal`, Flag `0x01`) bauen.
    let manifest = std::fs::read(tmp.path().join("MANIFEST")).unwrap();
    let store_id: [u8; 16] = manifest[32..48].try_into().unwrap();
    let epoch = u64::from_le_bytes(manifest[112..120].try_into().unwrap());
    let store_km = contextra_crypto::SubjectKeyStore::open(
        Arc::new(RealFs),
        tmp.path(),
        contextra_crypto::KeyContext {
            store_id,
            boot_epoch: 0,
            profile: DeploymentProfile::Standard,
        },
        &secret(),
        epoch,
    )
    .unwrap()
    .store_key_manager()
    .unwrap();

    let old_hdr = Mfw5Header {
        version: MFW5_FORMAT_VERSION,
        flags: MFW5_FLAG_ENCRYPTED,
        first_seq: CommitSeq::from_wire(1),
        seg_id: 1,
    };
    let batch1 = DurableBatch {
        commit_seq: CommitSeq::from_wire(1),
        // Aktuelle Zeit: Aus ihr folgt das Alter der eingespielten MemTable. Ein alter Stempel
        // wäre überfällig, der Fristtakt flushte sofort und entfernte das Altsegment (`B-593`).
        commit_unix_ms: contextra_ports::Clock::now_unix_nanos(
            contextra_store::io_seam::StoreEnv::system().clock.as_ref(),
        ) / 1_000_000,
        ops: vec![WalOp::KvPut {
            key: Bytes::from_static(b"alt-key"),
            value: Bytes::from_static(b"alt-val"),
        }],
        applied_bytes: 32,
    };
    let (frame1, _) = encode_frame(
        &batch1,
        FrameSite::after_confirmed(1, MFW5_HEADER_LEN as u64, &[0u8; 16]),
        &[0x33u8; 8],
        0,
        Some(&store_km),
    )
    .unwrap();
    let mut seg1_bytes = old_hdr.encode().to_vec();
    seg1_bytes.extend_from_slice(&frame1);
    std::fs::write(tmp.path().join("wal_000001.wal"), &seg1_bytes).unwrap();

    // Öffnen: Altsegment `0x01` wird eingespielt, neuer Commit startet auf `wal_000002.wal` (`0x03`).
    let store = LsmStorage::open(config(tmp.path())).await.unwrap();
    assert!(store.uses_document_keys());
    assert!(!store.is_sealed_since_genesis());
    assert_eq!(
        store.get(b"alt-key").await.unwrap(),
        Some(Bytes::from_static(b"alt-val"))
    );
    let outcome = store
        .submit_commit(CommitRequest::SubmitBatch {
            ops: vec![StagedOp::KvPut {
                key: Bytes::from_static(b"neu-key"),
                value: Bytes::from_static(b"neu-val"),
            }],
        })
        .await;
    assert!(
        matches!(outcome, CommitOutcome::Committed(_)),
        "{outcome:?}"
    );
    // Vor `close()` (das geflushte WAL-Segmente entfernt) liegen beide Segmente nebeneinander:
    // das Altsegment bleibt unverändert auf `0x01`, das neue trägt `0x03`.
    let seg1_hdr =
        Mfw5Header::decode(&std::fs::read(tmp.path().join("wal_000001.wal")).unwrap()).unwrap();
    assert_eq!(seg1_hdr.flags, MFW5_FLAG_ENCRYPTED);
    let mut newer_segs: Vec<_> = std::fs::read_dir(tmp.path())
        .unwrap()
        .map(|e| e.unwrap())
        .map(|e| e.path())
        .filter(|p| {
            p.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                n.starts_with("wal_") && n.ends_with(".wal") && n != "wal_000001.wal"
            })
        })
        .collect();
    newer_segs.sort();
    assert!(
        !newer_segs.is_empty(),
        "erwartetes neues WAL-Segment (> 1) fehlt"
    );
    for seg_path in &newer_segs {
        let hdr = Mfw5Header::decode(&std::fs::read(seg_path).unwrap()).unwrap();
        assert_eq!(
            hdr.flags,
            MFW5_FLAG_ENCRYPTED | MFW5_FLAG_DERIVED_WAL_KEY,
            "Segment {seg_path:?} muss Flag 0x03 tragen"
        );
    }
    drop(store);

    // Neustart nach Absturz (ohne Flush) liest beide Segmente (Alt `0x01` + Neu `0x03`) nahtlos.
    let store = LsmStorage::open(config(tmp.path())).await.unwrap();
    assert_eq!(
        store.get(b"alt-key").await.unwrap(),
        Some(Bytes::from_static(b"alt-val"))
    );
    assert_eq!(
        store.get(b"neu-key").await.unwrap(),
        Some(Bytes::from_static(b"neu-val"))
    );
    store.close().await.unwrap();
}

/// `AP3-8`: Neue verschlüsselte Stores tragen `DOC_DEK | SEALED_SINCE_GENESIS`, unverschlüsselte
/// keines davon, und ein migrierter v1→v2-Store trägt nur `DOC_DEK` (ohne `SEALED_SINCE_GENESIS`)
/// und liest alte Klartext-Records neben neuen versiegelten.
#[tokio::test]
async fn neuer_verschluesselter_store_traegt_doc_dek_und_sealed_since_genesis() {
    // 1. Neuer verschlüsselter Store -> beide Flags aktiv.
    let enc_dir = tempfile::tempdir().unwrap();
    let enc = LsmStorage::open(config(enc_dir.path())).await.unwrap();
    assert!(enc.uses_document_keys());
    assert!(enc.is_sealed_since_genesis());
    assert!(enc.seals_documents());
    enc.close().await.unwrap();
    drop(enc);

    let enc_reopened = LsmStorage::open(config(enc_dir.path())).await.unwrap();
    assert!(enc_reopened.uses_document_keys());
    assert!(enc_reopened.is_sealed_since_genesis());
    enc_reopened.close().await.unwrap();

    // 2. Neuer unverschlüsselter Store -> beide Flags aus.
    let plain_dir = tempfile::tempdir().unwrap();
    let plain = LsmStorage::open(LsmConfig {
        path: plain_dir.path().to_path_buf(),
        ..Default::default()
    })
    .await
    .unwrap();
    assert!(!plain.uses_document_keys());
    assert!(!plain.is_sealed_since_genesis());
    assert!(!plain.seals_documents());
    plain.close().await.unwrap();

    // 3. v1-Bestand -> erst ohne Flags, schreibt Klartext-Record, nach `migrate_keys_v1`
    //    `uses_document_keys() && !is_sealed_since_genesis()`, liest Alt-Klartext neben Neu-Versiegelt.
    let v1_dir = tempfile::tempdir().unwrap();
    contextra_crypto::KeyManager::create(
        &RealFs,
        v1_dir.path(),
        &secret(),
        &contextra_crypto::KdfParams::DEFAULT,
    )
    .unwrap();
    let v1 = LsmStorage::open(config(v1_dir.path())).await.unwrap();
    assert!(!v1.uses_document_keys());
    assert!(!v1.is_sealed_since_genesis());
    ensure_collection(&v1).await;
    let plain_rec_bytes = Bytes::from(record("alt-plain").encode().unwrap());
    let plain_manifest = StagedDocumentManifest {
        content_hash: [0x22; 32],
        chunk_slots: vec![ChunkSlotRef::New(0)],
        source: source(),
        acl_labels: Default::default(),
        embedding_fingerprint: b"fp-v1".to_vec(),
        ingested_at_ms: 1_700_000_000_000,
        version: 1,
    };
    let out = v1
        .submit_commit(CommitRequest::SubmitBatch {
            ops: vec![
                StagedOp::PutChunk {
                    tenant: T,
                    col: C,
                    record_bytes: plain_rec_bytes.clone(),
                    vector: None,
                },
                StagedOp::PutManifest {
                    tenant: T,
                    col: C,
                    expected_version: None,
                    doc_key: key("alt-plain"),
                    manifest_bytes: Bytes::from(plain_manifest.encode().unwrap()),
                },
            ],
        })
        .await;
    assert!(matches!(out, CommitOutcome::Committed(_)), "{out:?}");
    v1.close().await.unwrap();
    drop(v1);

    LsmStorage::migrate_keys_v1(config(v1_dir.path()))
        .await
        .unwrap();
    let migrated = LsmStorage::open(config(v1_dir.path())).await.unwrap();
    assert!(migrated.uses_document_keys());
    assert!(!migrated.is_sealed_since_genesis());

    let sealed_new = commit_sealed_doc(&migrated, "neu-sealed").await;
    let old_key = contextra_store::record::record_key(T, C, GenerationId(0), ChunkSlot(0));
    let new_key = contextra_store::record::record_key(T, C, GenerationId(0), ChunkSlot(1));
    let old_raw = migrated.get(&old_key).await.unwrap().unwrap();
    let new_raw = migrated.get(&new_key).await.unwrap().unwrap();
    assert_eq!(old_raw, plain_rec_bytes);
    assert_eq!(new_raw.as_ref(), sealed_new.record.as_slice());

    let opened = migrated
        .with_document_crypto(move |c| c.open_records(T, C, &[old_raw, new_raw]))
        .await
        .unwrap();
    assert_eq!(opened.len(), 2);
    assert_eq!(opened[0].as_ref().unwrap(), &record("alt-plain"));
    assert_eq!(opened[1].as_ref().unwrap(), &record("neu-sealed"));
    migrated.close().await.unwrap();
}

/// `AP3-8` Strict-Mode: Ein `SEALED_SINCE_GENESIS`-Store lehnt unversiegelte `PutChunk`- und
/// unversiegelte `PutManifest`-Operationen im Aktor mit `Rejected(Crypto(_))` ab.
#[tokio::test]
async fn sealed_since_genesis_lehnt_unversiegelten_record_ab() {
    let tmp = tempfile::tempdir().unwrap();
    let store = LsmStorage::open(config(tmp.path())).await.unwrap();
    assert!(store.is_sealed_since_genesis());
    ensure_collection(&store).await;

    let plain_rec_bytes = Bytes::from(record("unsealed").encode().unwrap());
    let outcome = store
        .submit_commit(CommitRequest::SubmitBatch {
            ops: vec![StagedOp::PutChunk {
                tenant: T,
                col: C,
                record_bytes: plain_rec_bytes,
                vector: None,
            }],
        })
        .await;
    assert!(
        matches!(outcome, CommitOutcome::Rejected(ContextraError::Crypto(_))),
        "erwartet Rejected(Crypto(_)), erhalten: {outcome:?}"
    );

    let plain_manifest = StagedDocumentManifest {
        content_hash: [0x33; 32],
        chunk_slots: vec![],
        source: source(),
        acl_labels: Default::default(),
        embedding_fingerprint: b"fp-v1".to_vec(),
        ingested_at_ms: 1_700_000_000_000,
        version: 1,
    };
    let manifest_outcome = store
        .submit_commit(CommitRequest::SubmitBatch {
            ops: vec![StagedOp::PutManifest {
                tenant: T,
                col: C,
                expected_version: None,
                doc_key: key("unsealed-m"),
                manifest_bytes: Bytes::from(plain_manifest.encode().unwrap()),
            }],
        })
        .await;
    assert!(
        matches!(
            manifest_outcome,
            CommitOutcome::Rejected(ContextraError::Crypto(_))
        ),
        "erwartet Rejected(Crypto(_)) für unversiegeltes Manifest, erhalten: {manifest_outcome:?}"
    );

    store.close().await.unwrap();
}

struct Ap5Cancel;
impl contextra_ports::erasure::Cancel for Ap5Cancel {
    fn is_cancelled(&self) -> bool {
        false
    }
    fn cancelled(&self) -> contextra_ports::BoxFuture<'_, ()> {
        Box::pin(std::future::pending())
    }
}

struct Ap5Budget;
impl contextra_ports::erasure::IoBudget for Ap5Budget {
    fn acquire(
        &self,
        _class: contextra_ports::erasure::IoClass,
        _bytes: u64,
    ) -> contextra_ports::BoxFuture<'_, std::result::Result<(), contextra_types::ErasureError>>
    {
        Box::pin(async { Ok(()) })
    }
    fn pressure(&self) -> contextra_ports::erasure::PressureHint {
        contextra_ports::erasure::PressureHint::Normal
    }
}

struct Ap5Progress<'a> {
    kernel: &'a dyn contextra_ports::ErasureKernel,
    id: contextra_types::ErasureId,
}
impl contextra_ports::erasure::ProgressSink for Ap5Progress<'_> {
    fn record<'a>(
        &'a self,
        layer: &'a contextra_ports::scanner::WitnessLayer,
        p: &'a contextra_types::LayerProgress,
    ) -> contextra_ports::BoxFuture<'a, std::result::Result<(), contextra_types::ErasureError>>
    {
        self.kernel.record_layer(self.id, layer, p)
    }
}

/// `AP5` (`B-573`, `L-7`): End-to-End Crypto-Shred im Store-Löschkern:
/// - `accept_with_keys` schreibt `Requested` + `Planned` + `KeyPlan` atomar
/// - `begin_purge` VOR `destroy_keys` scheitert fail-closed mit `InvalidTransition`
/// - `destroy_keys` widerruft DEK, erhöht `epoch_kek_id` im `MANIFEST`, überschreibt Altplätze
///   und ist sowohl live als auch nach `close` + `open` idempotent
/// - `begin_purge` + `purge_store` + `seal` + `complete` liefern `CompletedErasure` mit
///   `guarantee.crypto_erased == true`, `key_epoch > 0`, `witness_root != [0; 32]`,
///   `purged_seq >= gated_seq`, `completed_at_ns > 0`, bitgleich über Neustart
/// - `sign_deletion_proof` + `DeletionProofV4::decode_and_verify` sind grün.
#[tokio::test]
async fn ap5_destroy_keys_widerruft_dek_verankert_manifest_und_ist_nach_neustart_idempotent() {
    use contextra_crypto::{
        DeletionProofInput, DeletionProofV4, ProofException, GUARANTEE_CRYPTO_ERASED,
        GUARANTEE_GATED, GUARANTEE_PURGED,
    };
    use contextra_ports::clock::SystemClock;
    use contextra_ports::erasure::{
        EraseRequest, EraseTarget, KeyPattern, KeyRevocationTarget, KeyScope, PurgeCx,
        ResolvedScope, Verdict,
    };
    use contextra_ports::scanner::ScanTechnique;
    use contextra_store::record::{manifest_key, record_key, vector_key};
    use contextra_types::{
        ErasureError, ErasureId, ErasurePolicy, ErasureReason, RequestContext, TargetKind, TxId,
    };

    let tmp = tempfile::tempdir().unwrap();
    let store = LsmStorage::open(config(tmp.path())).await.unwrap();
    assert!(store.supports_crypto_erased());
    let store_id = store.store_id();
    assert_ne!(store_id, [0u8; 16]);

    let sealed = commit_sealed_doc(&store, "doc-shred").await;
    let doc_hash = store.document_key_hash(T, C, &key("doc-shred")).unwrap();

    // Positivkontrolle: vor Widerruf lässt sich das Dokument entschlüsseln.
    let (rec_before, vec_before, src_before) = open(&store, T, C, "doc-shred", all(&sealed)).await;
    assert_eq!(rec_before.unwrap(), record("doc-shred"));
    assert_eq!(vec_before.unwrap(), vec![1.5, -2.0, 0.25]);
    assert_eq!(src_before.unwrap(), source());

    // Quelle retiren, damit der Manifestschlüssel gelöscht werden darf (`B-502`).
    let src_rec = store
        .source_record(T, C, &key("doc-shred"))
        .await
        .unwrap()
        .unwrap();
    let mut retire_ops: Vec<StagedOp> = src_rec
        .slots
        .iter()
        .map(|slot| StagedOp::Retire {
            tenant: T,
            col: C,
            gen: src_rec.gen,
            slot: *slot,
        })
        .collect();
    retire_ops.push(StagedOp::DeleteManifest {
        tenant: T,
        col: C,
        expected_version: src_rec.version,
        doc_key: key("doc-shred"),
    });
    let retire_out = store
        .submit_commit(CommitRequest::SubmitBatch { ops: retire_ops })
        .await;
    assert!(
        matches!(retire_out, CommitOutcome::Committed(_)),
        "{retire_out:?}"
    );

    let id = ErasureId([0xA5; 16]);
    let target = EraseTarget::Document {
        tenant: T,
        collection: "docs".to_string(),
        key: "doc-shred".to_string(),
    };
    let mut rules = vec![(
        KeyPattern::Exact(manifest_key(T, C, &key("doc-shred")).to_vec()),
        Verdict::In,
    )];
    for slot in &src_rec.slots {
        rules.push((
            KeyPattern::Exact(record_key(T, C, src_rec.gen, *slot).to_vec()),
            Verdict::In,
        ));
        rules.push((
            KeyPattern::Exact(vector_key(T, C, src_rec.gen, *slot).to_vec()),
            Verdict::In,
        ));
    }
    let key_scope = KeyScope::new(rules).unwrap();
    let plan = ResolvedScope::new(id, TargetKind::Document, &target, key_scope, Vec::new(), 0);
    let req = EraseRequest {
        id,
        target,
        reason: ErasureReason::UserRequest,
        policy: ErasurePolicy::default(),
    };
    let rev_targets = vec![KeyRevocationTarget {
        kind: KeyRevocationTarget::KIND_DOCUMENT,
        id_hash: doc_hash,
    }];

    let kernel = store.erasure_kernel();
    let accept_receipt = kernel
        .accept_with_keys(&req, &plan, &rev_targets)
        .await
        .unwrap();
    assert!(!accept_receipt.existing);
    assert!(
        kernel
            .accept_with_keys(&req, &plan, &rev_targets)
            .await
            .unwrap()
            .existing
    );

    let gate_receipt = kernel.publish_gate(id).await.unwrap();

    // Fail-Closed-Guard: `begin_purge` VOR `destroy_keys` muss abgelehnt werden.
    let early = kernel.begin_purge(id).await;
    assert!(
        matches!(early, Err(ErasureError::InvalidTransition)),
        "begin_purge vor destroy_keys muss InvalidTransition liefern, erhalten: {early:?}"
    );

    // `destroy_keys` erhöht `epoch_kek_id` und entfernt den Dokument-DEK.
    let epoch_after = kernel.destroy_keys(id).await.unwrap();
    assert!(
        epoch_after >= 2,
        "epoch_kek_id muss erhöht worden sein, erhalten: {epoch_after}"
    );
    assert_eq!(
        kernel.destroy_keys(id).await.unwrap(),
        epoch_after,
        "wiederholtes destroy_keys muss idempotent sein"
    );

    let (rec_rev, vec_rev, src_rev) = open(&store, T, C, "doc-shred", all(&sealed)).await;
    crypto_error(rec_rev);
    crypto_error(vec_rev);
    crypto_error(src_rev);

    // Neustart vor `begin_purge`: `destroy_keys` bleibt idempotent und DEK bleibt entfernt.
    store.close().await.unwrap();
    drop(store);

    let store = LsmStorage::open(config(tmp.path())).await.unwrap();
    let kernel = store.erasure_kernel();
    assert_eq!(
        kernel.destroy_keys(id).await.unwrap(),
        epoch_after,
        "destroy_keys muss nach Neustart idempotent dieselbe Epoche liefern"
    );
    let (rec_reopen, vec_reopen, src_reopen) = open(&store, T, C, "doc-shred", all(&sealed)).await;
    crypto_error(rec_reopen);
    crypto_error(vec_reopen);
    crypto_error(src_reopen);

    // Physische Bereinigung, Versiegelung und Abschluss.
    kernel.begin_purge(id).await.unwrap();
    let reader = kernel.privileged_reader(id).unwrap();
    let clock = SystemClock::new();
    let cancel = Ap5Cancel;
    let budget = Ap5Budget;
    let progress = Ap5Progress {
        kernel: kernel.as_ref(),
        id,
    };
    let mut cursor = None;
    loop {
        let cx = PurgeCx {
            erasure_id: id,
            clock: &clock,
            cancel: &cancel,
            budget: &budget,
            cursor: cursor.take(),
            reader: reader.as_ref(),
            progress: &progress,
            max_units: 8,
        };
        let out = kernel.purge_store(id, &cx).await.unwrap();
        if out.progress.cursor.is_none() {
            break;
        }
        cursor = out.progress.cursor;
    }

    let ctx = RequestContext::new(TenantId::SYSTEM, TxId(99));
    let witnesses: Vec<_> = kernel
        .store_scanners()
        .into_iter()
        .map(|s| {
            s.scan(&ctx, &plan, ScanTechnique::Structural, &clock)
                .unwrap()
        })
        .collect();
    let seal_receipt = kernel.seal(id, &witnesses).await.unwrap();
    assert!(seal_receipt.guarantee.gated);
    assert!(seal_receipt.guarantee.purged);
    assert!(seal_receipt.guarantee.crypto_erased);

    kernel.complete(id).await.unwrap();

    let completed_before = store.completed_erasures().await;
    assert_eq!(completed_before.len(), 1);
    let done = completed_before[0].clone();
    assert_eq!(done.id, id);
    assert!(done.guarantee.gated);
    assert!(done.guarantee.purged);
    assert!(done.guarantee.crypto_erased);
    assert_eq!(done.key_epoch, epoch_after);
    assert!(done.key_epoch > 0);
    assert_ne!(done.witness_root, [0u8; 32]);
    assert_eq!(done.gated_seq, gate_receipt.gated_seq.0);
    assert!(done.purged_seq >= done.gated_seq);
    assert!(done.completed_at_ns > 0);

    // Überlebt `close` + `open` bitgleich.
    store.close().await.unwrap();
    drop(store);

    let store = LsmStorage::open(config(tmp.path())).await.unwrap();
    let completed_after = store.completed_erasures().await;
    assert_eq!(completed_after.len(), 1);
    assert_eq!(
        completed_after[0], done,
        "CompletedErasure muss close + open bitgleich überleben"
    );

    // `DeletionProofV4` signieren und unabhängig verifizieren.
    let vk = store.proof_verifying_key().await.unwrap();
    let proof_input = DeletionProofInput {
        erasure_id: done.id.0,
        store_id: store.store_id(),
        subject_hash: *blake3::hash(b"doc-shred").as_bytes(),
        gated_seq: done.gated_seq,
        purged_seq: done.purged_seq,
        key_epoch: done.key_epoch,
        guarantee_flags: GUARANTEE_GATED | GUARANTEE_PURGED | GUARANTEE_CRYPTO_ERASED,
        timestamp_utc_ms: done.completed_at_ns / 1_000_000,
        witness_merkle_root: done.witness_root,
        exceptions: vec![ProofException {
            code: 1,
            detail_hash: [0u8; 32],
        }],
    };
    let proof = store
        .sign_deletion_proof(proof_input.clone())
        .await
        .unwrap();
    let verified = DeletionProofV4::decode_and_verify(proof.as_bytes(), &vk, &store_id).unwrap();
    assert_eq!(verified.claim(), &proof_input);

    store.close().await.unwrap();
}

/// Unverschlüsselter Store ohne Schlüsselregistratur meldet `supports_crypto_erased() == false`
/// und lehnt `document_key_hash`, `proof_verifying_key` und `sign_deletion_proof` mit
/// `CapabilityUnsupported` ab.
#[tokio::test]
async fn ap5_unverschluesselter_store_lehnt_crypto_shred_und_proof_ab() {
    let tmp = tempfile::tempdir().unwrap();
    let store = LsmStorage::open(LsmConfig {
        path: tmp.path().to_path_buf(),
        ..Default::default()
    })
    .await
    .unwrap();
    assert!(!store.supports_crypto_erased());
    assert_ne!(store.store_id(), [0u8; 16]);

    assert!(matches!(
        store.document_key_hash(T, C, &key("d")),
        Err(ContextraError::CapabilityUnsupported { .. })
    ));
    assert!(matches!(
        store.proof_verifying_key().await,
        Err(ContextraError::CapabilityUnsupported { .. })
    ));
    let input = contextra_crypto::DeletionProofInput {
        erasure_id: [1; 16],
        store_id: store.store_id(),
        subject_hash: [2; 32],
        gated_seq: 1,
        purged_seq: 2,
        key_epoch: 0,
        guarantee_flags: contextra_crypto::GUARANTEE_GATED | contextra_crypto::GUARANTEE_PURGED,
        timestamp_utc_ms: 1,
        witness_merkle_root: [3; 32],
        exceptions: Vec::new(),
    };
    assert!(matches!(
        store.sign_deletion_proof(input).await,
        Err(ContextraError::CapabilityUnsupported { .. })
    ));

    store.close().await.unwrap();
}
