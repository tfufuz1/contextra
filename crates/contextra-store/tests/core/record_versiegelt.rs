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

/// `AP3-6` (`B-304`): Neue verschlüsselte WAL-Segmente tragen Flag `0x03`; ein bestehendes
/// Altsegment mit Flag `0x01` (roher Store-DEK) wird beim Öffnen versiegelt und neue Commits
/// landen im Folgesegment `seg_id + 1` mit Flag `0x03`.
#[tokio::test]
async fn wal_altsegment_0x01_bleibt_versiegelt_und_folge_segment_nutzt_0x03() {
    let tmp = tempfile::tempdir().unwrap();
    let store = LsmStorage::open(config(tmp.path())).await.unwrap();
    store.close().await.unwrap();
    drop(store);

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
        commit_unix_ms: 1_700_000_000_000,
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
