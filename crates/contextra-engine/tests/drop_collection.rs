//! `AP6`: Integrationstests für `Engine::drop_collection`, `Engine::erase_tenant`,
//! Crash-Recovery über `erase-col-intent:` und ABA-Freiheit bei parallelem `upsert`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use bytes::Bytes;
use contextra_engine::{
    DocumentWrite, Engine, EngineConfig, EraseOptions, EraseStage, ExpectedVersion, IngestChunk,
    ManifestSource, MetadataScalar, RecordFlags, SearchQuery,
};
use contextra_ports::{CommitRequest, StorageEngine};
use contextra_store::LsmConfig;
use contextra_types::{
    CollectionName, ContextraError, DocKey, ErasurePolicy, ErasureReason, TenantId,
};

fn doc_key(s: &str) -> DocKey {
    DocKey::try_new(s.as_bytes().to_vec()).unwrap()
}

fn col_name(s: &str) -> CollectionName {
    CollectionName::try_new(s.to_string()).unwrap()
}

fn make_doc(
    collection: &CollectionName,
    key: &str,
    text: &str,
    meta_val: &str,
    uri: &str,
    vector: Option<Vec<f32>>,
    fp: &[u8],
) -> DocumentWrite {
    let mut metadata = BTreeMap::new();
    metadata.insert("tag".to_string(), MetadataScalar::Str(meta_val.to_string()));
    DocumentWrite {
        collection: collection.clone(),
        doc_key: doc_key(key),
        chunks: vec![IngestChunk {
            chunk_index: 0,
            section_id: "sec-0".to_string(),
            text: text.to_string(),
            vector,
            metadata,
            flags: RecordFlags::new(false, 0),
        }],
        source: ManifestSource {
            uri: uri.to_string(),
            mime: "text/plain".to_string(),
            pages: 1,
        },
        acl_labels: BTreeSet::new(),
        expected_version: ExpectedVersion::Any,
        embedding_fingerprint: fp.to_vec(),
        ingested_at_ms: 1_700_000_000_000,
    }
}

fn files_containing(dir: &Path, needle: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&d) else {
            continue;
        };
        for entry in entries {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else if let Ok(bytes) = std::fs::read(&path) {
                if bytes.windows(needle.len()).any(|w| w == needle) {
                    out.push(path.display().to_string());
                }
            }
        }
    }
    out
}

fn engine_cfg(path: &Path, encrypted: bool) -> EngineConfig {
    let cfg = EngineConfig::new(LsmConfig {
        path: path.to_path_buf(),
        ..LsmConfig::default()
    });
    if encrypted {
        cfg.with_passphrase("ap6-secret-passphrase-99".to_string())
    } else {
        cfg
    }
}

/// `AP6`: `drop_collection` hinterlässt weder im Klartext- noch im verschlüsselten Store
/// Kanarien in Text, Metadaten, Vektor, URI, Altfassung nach Cutover, retired Dokumenten oder
/// im Collection-Namen (WAL, SSTables, `CSG2`, Katalog `0x02`/`0x03`/`0x06`).
/// Neustart + Neuanlage gleichen Namens ergibt eine leere Collection mit neuer `col_id`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ap6_drop_collection_leaves_no_canary_plain_and_encrypted() {
    for encrypted in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let tenant = TenantId::try_new(1).unwrap();
        let target_name = col_name("canary_col_name_9481");
        let keeper_name = col_name("keeper_col");

        let canary_text = "canary_text_payload_7741";
        let canary_meta = "canary_meta_secret_8852";
        let canary_uri = "mem://canary_uri_secret_6630";
        let canary_old_gen = "canary_old_gen_3319";
        let canary_retired_key = "canary_retired_doc_5528";
        let canary_retired_text = "canary_retired_text_4417";
        let canary_vec = vec![0.123_456_7f32, 0.987_654_3, -0.456_789_1, 0.314_159_2];
        let canary_vec_bytes: Vec<u8> = canary_vec.iter().flat_map(|v| v.to_le_bytes()).collect();

        let old_col_id;
        {
            let engine = Engine::open(engine_cfg(dir.path(), encrypted))
                .await
                .unwrap();
            let target = engine
                .create_collection(tenant, target_name.clone(), 4, b"fp-ap6")
                .await
                .unwrap();
            old_col_id = target.col_id();

            // Zweite Collection mit höherer `col_id`, die unberührt bleiben muss.
            let keeper = engine
                .create_collection(tenant, keeper_name.clone(), 0, b"")
                .await
                .unwrap();
            keeper
                .insert(make_doc(
                    &keeper_name,
                    "keeper-doc",
                    "bleibt erhalten",
                    "keep",
                    "mem://keeper",
                    None,
                    b"",
                ))
                .await
                .unwrap();

            // Altfassung + Überschreiben + Cutover (erzeugt alte Generation + aktive Generation).
            target
                .upsert(make_doc(
                    &target_name,
                    "doc-main",
                    canary_old_gen,
                    "old-meta",
                    "mem://old-uri",
                    Some(vec![0.1, 0.2, 0.3, 0.4]),
                    b"fp-ap6",
                ))
                .await
                .unwrap();
            target
                .upsert(make_doc(
                    &target_name,
                    "doc-main",
                    canary_text,
                    canary_meta,
                    canary_uri,
                    Some(canary_vec.clone()),
                    b"fp-ap6",
                ))
                .await
                .unwrap();

            // Weich gelöschtes Dokument für `0x03`-Retired- und `0x06`-Retired-Katalogzeilen.
            target
                .insert(make_doc(
                    &target_name,
                    canary_retired_key,
                    canary_retired_text,
                    "ret-meta",
                    "mem://ret-uri",
                    Some(vec![0.5, 0.5, 0.5, 0.5]),
                    b"fp-ap6",
                ))
                .await
                .unwrap();
            target
                .delete(&doc_key(canary_retired_key), ExpectedVersion::Any)
                .await
                .unwrap();

            // Cutover + Flush: zwingt alte/neue Generationen, SSTables, Katalogzeilen und `CSG2` auf Platte.
            engine.storage().flush().await.unwrap();
            assert!(target.compact_now().await.unwrap());
            engine.storage().flush().await.unwrap();

            if !encrypted {
                // Positivkontrolle: vor dem Drop sind die Kanarien auf Platte vorhanden.
                assert!(!files_containing(dir.path(), canary_text.as_bytes()).is_empty());
                assert!(!files_containing(dir.path(), canary_meta.as_bytes()).is_empty());
                assert!(!files_containing(dir.path(), canary_old_gen.as_bytes()).is_empty());
                assert!(!files_containing(dir.path(), target_name.as_str().as_bytes()).is_empty());
                assert!(!files_containing(dir.path(), &canary_vec_bytes).is_empty());
            }

            let outcome = engine
                .drop_collection(tenant, &target_name, &EraseOptions::default())
                .await
                .unwrap();
            assert_eq!(outcome.stage, EraseStage::Purged, "encrypted={encrypted}");
            assert_eq!(
                outcome.crypto_erased, encrypted,
                "crypto_erased muss im verschlüsselten Store true und im Klartext false sein"
            );
            assert!(
                matches!(
                    engine.collection(tenant, &target_name).await,
                    Err(ContextraError::NotFound(_))
                ),
                "Collection muss sofort unauffindbar sein (encrypted={encrypted})"
            );
            assert!(!engine
                .collections(tenant)
                .await
                .unwrap()
                .contains(&target_name));
            assert!(engine.erasure_backlog().await.unwrap().is_empty());

            // 0 Treffer für alle Kanarien auf der gesamten Platte (inkl. Collection-Name).
            for (label, needle) in [
                ("collection_name", target_name.as_str().as_bytes()),
                ("text", canary_text.as_bytes()),
                ("metadata", canary_meta.as_bytes()),
                ("uri", canary_uri.as_bytes()),
                ("old_gen", canary_old_gen.as_bytes()),
                ("retired_key", canary_retired_key.as_bytes()),
                ("retired_text", canary_retired_text.as_bytes()),
                ("vector", canary_vec_bytes.as_slice()),
            ] {
                let hits = files_containing(dir.path(), needle);
                assert!(
                    hits.is_empty(),
                    "Kanarie '{label}' noch gefunden (encrypted={encrypted}): {hits:?}"
                );
            }

            // Benachbarte Collection bleibt vollständig lesbar.
            let mut q = SearchQuery::new(tenant, 5);
            q.text = Some("bleibt".to_string());
            let resp = keeper.search(q).await.unwrap();
            assert_eq!(resp.hits.len(), 1);

            drop(target);
            drop(keeper);
            engine.close().await.unwrap();
        }

        // Neustart + Neuanlage gleichen Namens -> leere Collection mit neuer `col_id`.
        let engine = Engine::open(engine_cfg(dir.path(), encrypted))
            .await
            .unwrap();
        assert!(matches!(
            engine.collection(tenant, &target_name).await,
            Err(ContextraError::NotFound(_))
        ));
        assert!(
            files_containing(dir.path(), target_name.as_str().as_bytes()).is_empty(),
            "Collection-Name darf nach Neustart nicht zurückkehren (encrypted={encrypted})"
        );

        let recreated = engine
            .create_collection(tenant, target_name.clone(), 4, b"fp-ap6")
            .await
            .unwrap();
        assert_ne!(
            recreated.col_id(),
            old_col_id,
            "Neuanlage muss neue col_id erhalten (kein ABA, encrypted={encrypted})"
        );
        let mut q = SearchQuery::new(tenant, 10);
        q.text = Some(canary_text.to_string());
        assert!(recreated.search(q).await.unwrap().hits.is_empty());

        // `keeper` überlebt Neustart ebenfalls vollständig.
        let keeper = engine.collection(tenant, &keeper_name).await.unwrap();
        let mut qk = SearchQuery::new(tenant, 5);
        qk.text = Some("bleibt".to_string());
        assert_eq!(keeper.search(qk).await.unwrap().hits.len(), 1);

        drop(recreated);
        drop(keeper);
        engine.close().await.unwrap();
    }
}

/// `AP6`: Paralleles `upsert` auf einem alten Handle während/nach `drop_collection` liefert
/// `NotFound` oder wird vom Drop vollständig mitbereinigt; Neuanlage gleichen Namens verhindert
/// ABA für das alte Handle.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn ap6_drop_collection_rejects_concurrent_upsert_no_aba() {
    let dir = tempfile::tempdir().unwrap();
    let tenant = TenantId::try_new(1).unwrap();
    let name = col_name("race_drop_col");
    let engine = Arc::new(Engine::open(engine_cfg(dir.path(), false)).await.unwrap());
    let old_handle = engine
        .create_collection(tenant, name.clone(), 0, b"")
        .await
        .unwrap();
    let old_id = old_handle.col_id();

    old_handle
        .insert(make_doc(
            &name,
            "seed",
            "seed_canary_1001",
            "m",
            "mem://seed",
            None,
            b"",
        ))
        .await
        .unwrap();

    // Parallele Schreiber laufen gegen `drop_collection`.
    let writer_handle = old_handle.clone();
    let writer_name = name.clone();
    let writer = tokio::spawn(async move {
        let mut saw_not_found = false;
        for i in 0..32u32 {
            let res = writer_handle
                .upsert(make_doc(
                    &writer_name,
                    &format!("race-doc-{i}"),
                    &format!("race_canary_payload_{i}"),
                    "race",
                    &format!("mem://race-{i}"),
                    None,
                    b"",
                ))
                .await;
            match res {
                Ok(_) => {}
                Err(ContextraError::NotFound(_)) | Err(ContextraError::Erased) => {
                    saw_not_found = true;
                }
                Err(other) => panic!("unerwarteter Fehler bei parallelem upsert: {other:?}"),
            }
        }
        saw_not_found
    });

    let outcome = engine
        .drop_collection(tenant, &name, &EraseOptions::default())
        .await
        .unwrap();
    assert_eq!(outcome.stage, EraseStage::Purged);
    let _saw_not_found = writer.await.unwrap();

    // Nach Abschluss von `drop_collection` muss jedes `upsert` auf dem alten Handle `NotFound` liefern.
    let after_drop = old_handle
        .upsert(make_doc(
            &name,
            "late-doc",
            "late_canary_9999",
            "late",
            "mem://late",
            None,
            b"",
        ))
        .await;
    assert!(
        matches!(after_drop, Err(ContextraError::NotFound(_))),
        "erwartet NotFound auf altem Handle nach Drop, erhalten: {after_drop:?}"
    );

    // Weder Seed noch irgendein paralleler Schreibrest darf auf Platte überleben.
    assert!(files_containing(dir.path(), b"seed_canary_1001").is_empty());
    assert!(files_containing(dir.path(), b"race_canary_payload_").is_empty());

    // Neuanlage gleichen Namens vergibt neue `col_id` (`old_id + 1`), altes Handle bleibt tot (kein ABA).
    let new_handle = engine
        .create_collection(tenant, name.clone(), 0, b"")
        .await
        .unwrap();
    assert!(
        new_handle.col_id().as_u32() > old_id.as_u32(),
        "neue col_id ({}) muss größer als alte ({}) sein",
        new_handle.col_id().as_u32(),
        old_id.as_u32()
    );

    let aba_attempt = old_handle
        .upsert(make_doc(
            &name,
            "aba-doc",
            "aba_payload_should_fail",
            "aba",
            "mem://aba",
            None,
            b"",
        ))
        .await;
    assert!(
        matches!(aba_attempt, Err(ContextraError::NotFound(_))),
        "altes Handle darf nach Neuanlage nicht schreiben (ABA): {aba_attempt:?}"
    );

    // Die neu angelegte Collection bleibt leer.
    let mut q = SearchQuery::new(tenant, 10);
    q.text = Some("aba_payload_should_fail".to_string());
    assert!(new_handle.search(q).await.unwrap().hits.is_empty());

    drop(old_handle);
    drop(new_handle);
    Arc::try_unwrap(engine)
        .map_err(|_| "engine still referenced")
        .unwrap()
        .close()
        .await
        .unwrap();
}

/// `AP6`: `"default"` bleibt bei `drop_collection` geschützt; ein Absturz nach
/// `CommitRequest::DropCollection` und vor `accept_job` wird beim Neustart über
/// `erase-col-intent:` restlos zu Ende bereinigt.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ap6_drop_collection_protects_default_and_recovers_crash_intent() {
    let dir = tempfile::tempdir().unwrap();
    let tenant = TenantId::try_new(1).unwrap();
    let default_name = col_name("default");
    let crash_name = col_name("crash_col_canary_6123");

    {
        let engine = Engine::open(engine_cfg(dir.path(), false)).await.unwrap();
        let def_col = engine
            .create_collection(tenant, default_name.clone(), 0, b"")
            .await
            .unwrap();
        def_col
            .insert(make_doc(
                &default_name,
                "def-doc",
                "default bleibt",
                "d",
                "mem://def",
                None,
                b"",
            ))
            .await
            .unwrap();

        // `drop_collection` auf `"default"` wird vor jeder Mutation abgewiesen.
        let err = engine
            .drop_collection(tenant, &default_name, &EraseOptions::default())
            .await
            .expect_err("default-Collection darf nicht einzeln gedroppt werden");
        assert!(matches!(err, ContextraError::InvalidInput(_)), "{err:?}");
        assert!(engine.collection(tenant, &default_name).await.is_ok());

        let crash_col = engine
            .create_collection(tenant, crash_name.clone(), 0, b"")
            .await
            .unwrap();
        let crash_id = crash_col.col_id();
        crash_col
            .insert(make_doc(
                &crash_name,
                "crash-doc",
                "crash_text_canary_7234",
                "crash-meta",
                "mem://crash",
                None,
                b"",
            ))
            .await
            .unwrap();
        engine.storage().flush().await.unwrap();

        // Simuliert Absturz exakt nach `CommitRequest::DropCollection` und vor `accept_job`:
        // `encode_intent`-Format: `[ver=1, reason=1 (UserRequest), reinsert=0 (Deny), allow_g2=0, sla=0u64le, name..]`
        let intent_key = Bytes::from(
            format!("erase-col-intent:{}:{}", tenant.as_u64(), crash_id.as_u32()).into_bytes(),
        );
        let mut intent_val = vec![1u8, 1, 0, 0];
        intent_val.extend_from_slice(&0u64.to_le_bytes());
        intent_val.extend_from_slice(crash_name.as_str().as_bytes());
        engine
            .storage()
            .submit_commit(CommitRequest::DropCollection {
                tenant,
                name: crash_name.clone(),
                intent_key,
                intent_value: Bytes::from(intent_val),
            })
            .await
            .into_result()
            .unwrap();

        // Vor Neustart liegen die Kanarien noch in den SSTables.
        assert!(!files_containing(dir.path(), b"crash_text_canary_7234").is_empty());

        drop(def_col);
        drop(crash_col);
        engine.close().await.unwrap();
    }

    // Neustart: `Engine::open` führt `resume_col_intents()` aus und bereinigt alle Reste.
    let engine = Engine::open(engine_cfg(dir.path(), false)).await.unwrap();
    let backlog = engine.resume_erasures().await.unwrap();
    assert!(backlog.is_empty(), "{backlog:?}");
    assert!(matches!(
        engine.collection(tenant, &crash_name).await,
        Err(ContextraError::NotFound(_))
    ));
    assert!(files_containing(dir.path(), b"crash_text_canary_7234").is_empty());
    assert!(files_containing(dir.path(), crash_name.as_str().as_bytes()).is_empty());

    // `"default"` blieb vollständig unberührt.
    let def_col = engine.collection(tenant, &default_name).await.unwrap();
    let mut q = SearchQuery::new(tenant, 5);
    q.text = Some("default".to_string());
    assert_eq!(def_col.search(q).await.unwrap().hits.len(), 1);
    drop(def_col);
    engine.close().await.unwrap();
}

/// `AP6`: `erase_tenant(A)` entfernt alle Collections (inkl. `"default"`) und Daten von
/// Mandant A ohne Reste, während Mandant B (`TenantId(10)` — testet zugleich die Präfixfalle
/// `t:1:` vs `t:10:`) vollständig lesbar bleibt.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ap6_erase_tenant_isolates_other_tenant() {
    let dir = tempfile::tempdir().unwrap();
    let tenant_a = TenantId::try_new(1).unwrap();
    let tenant_b = TenantId::try_new(10).unwrap();
    let default_name = col_name("default");
    let col_a_extra = col_name("tenant_a_secret_col_5192");
    let col_b_extra = col_name("tenant_b_keep_col");

    {
        let engine = Engine::open(engine_cfg(dir.path(), false)).await.unwrap();

        let a_def = engine
            .create_collection(tenant_a, default_name.clone(), 0, b"")
            .await
            .unwrap();
        let a_ext = engine
            .create_collection(tenant_a, col_a_extra.clone(), 2, b"fp-a")
            .await
            .unwrap();
        let b_def = engine
            .create_collection(tenant_b, default_name.clone(), 0, b"")
            .await
            .unwrap();
        let b_ext = engine
            .create_collection(tenant_b, col_b_extra.clone(), 2, b"fp-b")
            .await
            .unwrap();

        a_def
            .insert(make_doc(
                &default_name,
                "a-def-doc",
                "tenant_a_default_canary_1111",
                "meta_a_def",
                "mem://a-def",
                None,
                b"",
            ))
            .await
            .unwrap();
        a_ext
            .insert(make_doc(
                &col_a_extra,
                "a-ext-doc",
                "tenant_a_extra_canary_2222",
                "meta_a_ext_canary_3333",
                "mem://a-ext",
                Some(vec![1.0, 0.0]),
                b"fp-a",
            ))
            .await
            .unwrap();

        b_def
            .insert(make_doc(
                &default_name,
                "b-def-doc",
                "tenant_b_stays_alive_4444",
                "meta_b_def",
                "mem://b-def",
                None,
                b"",
            ))
            .await
            .unwrap();
        b_ext
            .insert(make_doc(
                &col_b_extra,
                "b-ext-doc",
                "tenant_b_vector_stays_5555",
                "meta_b_ext",
                "mem://b-ext",
                Some(vec![0.0, 1.0]),
                b"fp-b",
            ))
            .await
            .unwrap();

        engine.storage().flush().await.unwrap();

        let opts = EraseOptions {
            reason: ErasureReason::TenantOffboarding,
            policy: ErasurePolicy::default(),
            derived: contextra_engine::DerivedPolicy::Reject,
        };
        let outcome = engine.erase_tenant(tenant_a, &opts).await.unwrap();
        assert_eq!(outcome.stage, EraseStage::Purged);
        assert!(engine.collections(tenant_a).await.unwrap().is_empty());
        assert!(engine.erasure_backlog().await.unwrap().is_empty());

        // 0 Reste von Mandant A auf Platte (inkl. Collection-Name und "default"-Dokument).
        for (label, needle) in [
            ("a_col_name", col_a_extra.as_str().as_bytes()),
            ("a_default_text", b"tenant_a_default_canary_1111".as_slice()),
            ("a_extra_text", b"tenant_a_extra_canary_2222".as_slice()),
            ("a_extra_meta", b"meta_a_ext_canary_3333".as_slice()),
        ] {
            let hits = files_containing(dir.path(), needle);
            assert!(
                hits.is_empty(),
                "Mandant-A-Kanarie '{label}' noch vorhanden: {hits:?}"
            );
        }

        // Mandant B bleibt vollständig lesbar (Text + Vektor).
        let mut qb1 = SearchQuery::new(tenant_b, 5);
        qb1.text = Some("tenant_b_stays_alive_4444".to_string());
        assert_eq!(b_def.search(qb1).await.unwrap().hits.len(), 1);

        let mut qb2 = SearchQuery::new(tenant_b, 5);
        qb2.vector = Some(vec![0.0, 1.0]);
        assert_eq!(b_ext.search(qb2).await.unwrap().hits.len(), 1);

        drop(a_def);
        drop(a_ext);
        drop(b_def);
        drop(b_ext);
        engine.close().await.unwrap();
    }

    // Neustart: Mandant A bleibt leer, Mandant B bleibt vollständig lesbar.
    let engine = Engine::open(engine_cfg(dir.path(), false)).await.unwrap();
    assert!(engine.collections(tenant_a).await.unwrap().is_empty());
    let b_cols = engine.collections(tenant_b).await.unwrap();
    assert!(b_cols.contains(&default_name));
    assert!(b_cols.contains(&col_b_extra));

    let b_def = engine.collection(tenant_b, &default_name).await.unwrap();
    let mut qb1 = SearchQuery::new(tenant_b, 5);
    qb1.text = Some("tenant_b_stays_alive_4444".to_string());
    assert_eq!(b_def.search(qb1).await.unwrap().hits.len(), 1);

    let b_ext = engine.collection(tenant_b, &col_b_extra).await.unwrap();
    let mut qb2 = SearchQuery::new(tenant_b, 5);
    qb2.vector = Some(vec![0.0, 1.0]);
    assert_eq!(b_ext.search(qb2).await.unwrap().hits.len(), 1);

    drop(b_def);
    drop(b_ext);
    engine.close().await.unwrap();
}
