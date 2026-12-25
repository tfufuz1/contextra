//! `B-703`: Der Löschpfad liest nur die eigenen Datensätze und jede Seite einmal.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::Ordering;

use contextra_store::record::{ManifestSource, RecordFlags};
use contextra_store::LsmConfig;
use contextra_types::{AwaitLevel, CollectionName, DocKey, TenantId};

use super::*;
use crate::{DocumentWrite, Engine, EngineConfig, ExpectedVersion, IngestChunk};

fn write(name: &CollectionName, key: &str, chunks: u32) -> DocumentWrite {
    DocumentWrite {
        collection: name.clone(),
        doc_key: DocKey::try_new(key.as_bytes().to_vec()).unwrap(),
        chunks: (0..chunks)
            .map(|i| IngestChunk {
                chunk_index: i,
                section_id: format!("s{i}"),
                text: format!("inhalt {key} {i}"),
                vector: None,
                metadata: BTreeMap::new(),
                flags: RecordFlags::new(false, 0),
            })
            .collect(),
        source: ManifestSource {
            uri: format!("mem://{key}"),
            mime: "text/plain".to_string(),
            pages: 1,
        },
        acl_labels: BTreeSet::new(),
        expected_version: ExpectedVersion::Any,
        embedding_fingerprint: Vec::new(),
        ingested_at_ms: 0,
    }
}

async fn open() -> (tempfile::TempDir, Engine, CollectionHandle, CollectionName) {
    let dir = tempfile::tempdir().unwrap();
    let engine = Engine::open(EngineConfig::new(LsmConfig {
        path: dir.path().to_path_buf(),
        ..LsmConfig::default()
    }))
    .await
    .unwrap();
    let name = CollectionName::try_new("default").unwrap();
    let col = engine
        .create_collection(TenantId::SYSTEM, name.clone(), 0, &[])
        .await
        .unwrap();
    (dir, engine, col, name)
}

async fn gelesen_bei_erase(fuell: usize) -> u64 {
    let (_dir, _engine, col, name) = open().await;
    col.insert(write(&name, "ziel", 3)).await.unwrap();
    let writes: Vec<_> = (0..fuell)
        .map(|i| write(&name, &format!("fuell{i}"), 1))
        .collect();
    let out = col.bulk_upsert(writes).await;
    assert!(out.failed.is_empty());
    col.records_read.store(0, Ordering::Relaxed);
    let key = DocKey::try_new(b"ziel".to_vec()).unwrap();
    let (_out, _marks) = col.erase_with_marks(key, AwaitLevel::Purged).await.unwrap();
    col.records_read.load(Ordering::Relaxed)
}

/// Generation 0: Die Kosten hängen nicht von der Zahl fremder Dokumente ab.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn erase_liest_nur_eigene_datensaetze() {
    let klein = gelesen_bei_erase(10).await;
    let gross = gelesen_bei_erase(1_000).await;
    assert_eq!(klein, 3, "nur die drei eigenen Datensätze");
    assert_eq!(klein, gross, "Lesezahl hängt von fremden Dokumenten ab");
}

/// Zwei Dokumente mit zusammen 300 Datensätzen (zwei Seiten zu 256): jede Seite einmal.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn older_generations_liest_jede_seite_einmal() {
    let (_dir, engine, col, name) = open().await;
    col.insert(write(&name, "a", 150)).await.unwrap();
    col.insert(write(&name, "b", 150)).await.unwrap();
    engine
        .storage()
        .compact_collection(TenantId::SYSTEM, col.col_id())
        .await
        .unwrap();
    assert_eq!(col.current_gen().0, 1);

    col.records_read.store(0, Ordering::Relaxed);
    let older = col.older_generations(None).await.unwrap();
    assert_eq!(older.len(), 2);
    assert_eq!(col.records_read.load(Ordering::Relaxed), 300);

    let want = BTreeSet::from([DocKey::try_new(b"a".to_vec()).unwrap()]);
    let only_a = col.older_generations(Some(&want)).await.unwrap();
    assert_eq!(only_a.len(), 1);
    let (_, recs) = only_a.into_iter().next().unwrap();
    assert_eq!(recs.keys.len(), 150);
}

fn options() -> crate::EraseOptions {
    crate::EraseOptions::default()
}

/// L-13: Nach einer Verdichtung liest nur die erste Löschung die abgelöste Generation; jede
/// weitere findet ihre alten Fassungen über den Index.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn zweites_erase_liest_die_historie_nicht_erneut() {
    let (_dir, _engine, col, name) = open().await;
    fuelle(&col, &name, 200, 1).await;
    assert!(col.compact_now().await.unwrap());
    let mut gelesen = Vec::new();
    for doc in ["doc0", "doc1", "doc2"] {
        col.records_read.store(0, Ordering::Relaxed);
        col.erase_batch(vec![key(doc)], AwaitLevel::Purged)
            .await
            .unwrap();
        gelesen.push(col.records_read.load(Ordering::Relaxed));
    }
    assert!(gelesen[0] >= 200, "{gelesen:?}");
    // Je eine Fassung in alter und neuer Generation.
    assert_eq!(gelesen[1..], [2, 2], "{gelesen:?}");
}

/// L-01: Absturz zwischen dauerhaftem Retire und Auftrag. Die Absicht steht im selben Commit,
/// der Neustart löscht ohne erneuten Aufruf zu Ende; eine Wiederholung meldet Erfolg.
/// Eine veraltete Absichtenseite (ein anderer Lauf hat sie schon erledigt) darf keinen neuen
/// Auftrag stellen: Bricht das Schließen ihn ab, bliebe ein belegt gelöschtes Dokument offen.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn veraltete_absicht_stellt_keinen_neuen_auftrag() {
    use contextra_ports::StorageEngine;

    let (_dir, _engine, col, name) = open().await;
    col.insert(write(&name, "ziel", 3)).await.unwrap();
    let (_out, _marks) = col
        .erase_with_marks(key("ziel"), AwaitLevel::Purged)
        .await
        .unwrap();
    let vorher = col.storage.last_seq_no().await.unwrap();

    col.purge_intents(&[key("ziel")], &options()).await.unwrap();

    assert_eq!(col.storage.last_seq_no().await.unwrap(), vorher);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn absicht_ueberbrueckt_die_luecke_vor_dem_auftrag() {
    let (dir, engine, col, name) = open().await;
    fuelle(&col, &name, 2, 3).await;
    col.retire_documents(&[key("doc0")], AwaitLevel::Purged, &options())
        .await
        .unwrap();
    let marks = col.erasure_marks(Some(&key("doc0"))).await.unwrap();
    assert!(!marks.is_empty());
    engine.close().await.unwrap();

    let (engine, col) = reopen(&dir, &name).await;
    for _ in 0..500 {
        if engine.erasure_backlog().await.unwrap().is_empty() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert!(engine.erasure_backlog().await.unwrap().is_empty());
    assert_eq!(marks.scan_dir(dir.path()).unwrap().2, 0);
    let nochmal = col
        .erase_batch(vec![key("doc0")], AwaitLevel::Purged)
        .await
        .unwrap();
    assert_eq!(
        nochmal[0].outcome.as_ref().unwrap().stage,
        EraseStage::Purged
    );
}

/// L-01: Abbruch in jedem Journalzustand. Der gemeinsame Treiber endet immer in `Completed`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn jeder_journalzustand_wird_nach_neustart_beendet() {
    // 3: vor dem Gate gescheitert (`B-726`).
    for schritte in 0..4 {
        let (dir, engine, col, name) = open().await;
        fuelle(&col, &name, 1, 3).await;
        col.erase_batch(vec![key("doc0")], AwaitLevel::Gated)
            .await
            .unwrap();
        let keys = col.current_records(&key("doc0")).await.unwrap().keys;
        let patterns = crate::erasure::kernel::scope_patterns(&keys, []);
        let id =
            crate::erasure::kernel::erasure_id(&col.install_key, col.tenant, 7, &patterns).unwrap();
        let job = crate::erasure::kernel::NewJob {
            id,
            target: contextra_types::EraseTarget::Document {
                tenant: col.tenant,
                collection: "default".to_string(),
                key: "schritt".to_string(),
            },
            patterns,
            options: &options(),
        };
        crate::erasure::kernel::accept_job(&col.storage, job)
            .await
            .unwrap();
        let kernel = col.storage.erasure_kernel();
        if schritte == 1 || schritte == 2 {
            kernel.publish_gate(id).await.unwrap();
        }
        if schritte == 2 {
            kernel.begin_purge(id).await.unwrap();
        }
        if schritte == 3 {
            let state = kernel
                .fail(id, None, contextra_types::LayerErrorKind::Retryable)
                .await
                .unwrap();
            assert!(
                matches!(
                    state,
                    contextra_types::ErasureState::Failed { gated: false, .. }
                ),
                "{state:?}"
            );
        }
        engine.close().await.unwrap();
        let (engine, col) = reopen(&dir, &name).await;
        let rest = engine
            .quiesce(std::time::Duration::from_secs(30))
            .await
            .unwrap();
        assert_eq!(rest.open_erasure_jobs, 0, "nach {schritte} Schritten");
        assert!(engine
            .storage()
            .erasure_kernel()
            .status(id)
            .is_none_or(|s| { s.state == contextra_types::ErasureState::Completed }));
        let rest = col.current_records(&key("doc0")).await.unwrap();
        assert!(rest.keys.is_empty(), "nach {schritte} Schritten");
    }
}

/// Retire von `doc0` und Löschauftrag bis `Completed`, ohne die Folgeschritte.
async fn auftrag_beenden_ohne_beleg(col: &CollectionHandle) {
    let keys = col.current_records(&key("doc0")).await.unwrap().keys;
    col.erase_batch(vec![key("doc0")], AwaitLevel::Gated)
        .await
        .unwrap();
    let patterns = crate::erasure::kernel::scope_patterns(
        &keys,
        [contextra_store::record::manifest_key(
            col.tenant,
            col.col,
            &key("doc0"),
        )],
    );
    let id =
        crate::erasure::kernel::erasure_id(&col.install_key, col.tenant, 9, &patterns).unwrap();
    let job = crate::erasure::kernel::NewJob {
        id,
        target: contextra_types::EraseTarget::Document {
            tenant: col.tenant,
            collection: "default".to_string(),
            key: "beleg".to_string(),
        },
        patterns,
        options: &options(),
    };
    crate::erasure::kernel::accept_job(&col.storage, job)
        .await
        .unwrap();
    crate::erasure::kernel::drive_job(&col.storage, id, &col.erasure)
        .await
        .unwrap();
}

/// `L-2` (`AP1`): Zwischen `Completed` im Journal und dem dauerhaften Löschbeleg bleibt der
/// Auftrag sichtbar offen. Sonst meldet der Rückstand „leer“, während es noch keinen Beleg gibt.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn beendeter_auftrag_ohne_beleg_bleibt_sichtbar_offen() {
    let (_dir, engine, col, name) = open().await;
    fuelle(&col, &name, 1, 3).await;
    // Vor dem Auftrag den Anfangslauf des Wiederaufnahme-Workers abwarten.
    engine.resume_erasures().await.unwrap();
    auftrag_beenden_ohne_beleg(&col).await;

    // Hier fehlen noch die Folgeschritte (`finish_completed`).
    assert!(col.erasure_receipt(&key("doc0")).await.unwrap().is_none());
    assert_eq!(
        col.erasure_evidence(&key("doc0")).await.unwrap(),
        crate::ErasureEvidence::Pending
    );
    assert!(!engine.erasure_backlog().await.unwrap().is_empty());
    let rest = engine.quiesce(std::time::Duration::ZERO).await.unwrap();
    assert_eq!(rest.open_erasure_jobs, 1, "{rest:?}");

    let danach = engine.resume_erasures().await.unwrap();
    assert!(danach.is_empty(), "{danach:?}");
    assert!(col.erasure_receipt(&key("doc0")).await.unwrap().is_some());
}

/// Wie oben, aber der Prozess endet vor dem Beleg: Der Neustart holt ihn ohne Aufruf nach.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn beleg_wird_nach_neustart_vor_dem_beleg_nachgeholt() {
    let (dir, engine, col, name) = open().await;
    fuelle(&col, &name, 1, 3).await;
    engine.resume_erasures().await.unwrap();
    auftrag_beenden_ohne_beleg(&col).await;
    drop(col);
    engine.close().await.unwrap();

    let (engine, col) = reopen(&dir, &name).await;
    let danach = engine.resume_erasures().await.unwrap();
    assert!(danach.is_empty(), "{danach:?}");
    assert!(col.erasure_receipt(&key("doc0")).await.unwrap().is_some());
}

/// Der Ableitungsindex hält weder als Quelle noch als Ableitung Schlüssel gelöschter Dokumente.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ableitungsindex_vergisst_geloeschte_schluessel() {
    let (_dir, _engine, col, name) = open().await;
    let abgeleitet = |doc: &str, source: &str| {
        let mut w = write(&name, doc, 1);
        let relations = crate::ChunkRelations::default().with_source(&key(source));
        for chunk in &mut w.chunks {
            relations.attach(chunk).unwrap();
        }
        w
    };
    fuelle(&col, &name, 1, 1).await;
    col.insert(abgeleitet("kopie", "doc0")).await.unwrap();
    col.insert(abgeleitet("enkel", "kopie")).await.unwrap();
    let nennt = |gesucht: &str| {
        let gesucht = key(gesucht);
        col.erasure.lineage.lock().values().any(|l| {
            l.by_source.iter().any(|(source, edges)| {
                *source == gesucht || edges.iter().any(|(d, _, _)| *d == gesucht)
            })
        })
    };
    let ableitungen = col.derived_documents(&key("doc0"), true).await.unwrap();
    assert_eq!(ableitungen.len(), 2);
    assert!(nennt("kopie"));

    let mut options = options();
    options.derived = crate::DerivedPolicy::Keep;
    col.erase_batch_with_options(vec![key("kopie")], AwaitLevel::Purged, &options)
        .await
        .unwrap()
        .remove(0)
        .outcome
        .unwrap();
    assert!(!nennt("kopie"));
}

fn key(s: &str) -> DocKey {
    DocKey::try_new(s.as_bytes().to_vec()).unwrap()
}

async fn fuelle(col: &CollectionHandle, name: &CollectionName, docs: usize, chunks: u32) {
    for i in 0..docs {
        col.insert(write(name, &format!("doc{i}"), chunks))
            .await
            .unwrap();
    }
}

async fn reopen(dir: &tempfile::TempDir, name: &CollectionName) -> (Engine, CollectionHandle) {
    let engine = Engine::open(EngineConfig::new(LsmConfig {
        path: dir.path().to_path_buf(),
        ..LsmConfig::default()
    }))
    .await
    .unwrap();
    let col = engine.collection(TenantId::SYSTEM, name).await.unwrap();
    (engine, col)
}

/// F-04: 100 Dokumente sind genau ein Auftrag; Duplikate zählen einmal, ein unbekanntes
/// Dokument bricht nichts ab, und auf der Platte bleibt nichts zurück.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn erase_batch_ist_ein_auftrag_ohne_reste() {
    let (dir, _engine, col, name) = open().await;
    fuelle(&col, &name, 100, 3).await;
    col.insert(write(&name, "bleibt", 1)).await.unwrap();
    let mut keys: Vec<DocKey> = (0..100).map(|i| key(&format!("doc{i}"))).collect();
    keys.push(key("gibt-es-nicht"));
    keys.push(key("doc7"));

    let (items, marks) = col
        .erase_batch_with_marks(keys.clone(), AwaitLevel::Purged, &options())
        .await
        .unwrap();

    assert_eq!(items.len(), 101, "Duplikat zählt einmal");
    for item in &items {
        if item.doc_key == key("gibt-es-nicht") {
            assert!(matches!(item.outcome, Err(ContextraError::NotFound(_))));
        } else {
            let outcome = item.outcome.as_ref().unwrap();
            assert_eq!(outcome.stage, EraseStage::Purged);
            assert_eq!(outcome.affected_slots, 3);
        }
    }
    assert_eq!(
        col.purge_jobs.load(Ordering::Relaxed),
        1,
        "genau ein Auftrag"
    );
    // 300 Texte und 100 URIs (`D-222` Nr. 1).
    assert_eq!(marks.len(), 400);
    let (_, _, occurrences) = marks.scan_dir(dir.path()).unwrap();
    assert_eq!(occurrences, 0, "Reste nach Purge");
    let again = col.erase_batch(keys, AwaitLevel::Purged).await.unwrap();
    assert!(again
        .iter()
        .all(|i| matches!(i.outcome, Err(ContextraError::NotFound(_)))));
}

/// Mehr Operationen als in einen Retire-Commit passen: mehrere Commits, ein Auftrag.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn erase_batch_ueber_mehrere_commits() {
    let (dir, _engine, col, name) = open().await;
    fuelle(&col, &name, 3, 2_000).await;
    let keys: Vec<DocKey> = (0..3).map(|i| key(&format!("doc{i}"))).collect();
    let (items, marks) = col
        .erase_batch_with_marks(keys, AwaitLevel::Purged, &options())
        .await
        .unwrap();
    assert!(items.iter().all(|i| i.outcome.is_ok()));
    assert_eq!(col.purge_jobs.load(Ordering::Relaxed), 1);
    let (_, _, occurrences) = marks.scan_dir(dir.path()).unwrap();
    assert_eq!(occurrences, 0);
}

/// Abbruch nach dem Retire bzw. mit offenem, schon sperrendem Löschauftrag: Nach dem
/// Neustart setzt derselbe Aufruf den Vorgang fort.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn erase_batch_ist_nach_abbruch_wiederaufnehmbar() {
    for offener_auftrag in [false, true] {
        let (dir, engine, col, name) = open().await;
        fuelle(&col, &name, 4, 3).await;
        let keys: Vec<DocKey> = (0..4).map(|i| key(&format!("doc{i}"))).collect();
        let marks = {
            let mut marks = ErasureMarks::default();
            for k in &keys {
                marks.extend(col.erasure_marks(Some(k)).await.unwrap());
            }
            marks
        };
        col.erase_batch(keys.clone(), AwaitLevel::Gated)
            .await
            .unwrap();
        if offener_auftrag {
            accept_without_purge(&col, &keys).await;
        }
        engine.close().await.unwrap();

        let (_engine, col) = reopen(&dir, &name).await;
        let items = col.erase_batch(keys, AwaitLevel::Purged).await.unwrap();
        for item in &items {
            assert_eq!(
                item.outcome.as_ref().unwrap().stage,
                EraseStage::Purged,
                "offener_auftrag={offener_auftrag}"
            );
        }
        let (_, _, occurrences) = marks.scan_dir(dir.path()).unwrap();
        assert_eq!(occurrences, 0, "offener_auftrag={offener_auftrag}");
    }
}

/// Legt einen Löschauftrag an und veröffentlicht seine Sperre, ohne zu löschen.
async fn accept_without_purge(col: &CollectionHandle, keys: &[DocKey]) {
    use contextra_ports::erasure::{EraseRequest, KeyScope, ResolvedScope, Verdict};
    let mut records = BTreeSet::new();
    for k in keys {
        records.extend(col.current_records(k).await.unwrap().keys);
    }
    let target = contextra_types::EraseTarget::Document {
        tenant: col.tenant,
        collection: col.name.as_str().to_string(),
        key: "abbruch".to_string(),
    };
    let patterns = crate::erasure::kernel::scope_patterns(&records, []);
    let id =
        crate::erasure::kernel::erasure_id(&col.install_key, col.tenant, 0, &patterns).unwrap();
    let rules = patterns.into_iter().map(|p| (p, Verdict::In)).collect();
    let scope = ResolvedScope::new(
        id,
        contextra_types::TargetKind::Document,
        &target,
        KeyScope::new(rules).unwrap(),
        vec![],
        0,
    );
    let request = EraseRequest {
        id,
        target,
        reason: contextra_types::ErasureReason::UserRequest,
        policy: contextra_types::ErasurePolicy::default(),
    };
    let kernel = col.storage.erasure_kernel();
    kernel.accept(&request, &scope).await.unwrap();
    kernel.publish_gate(id).await.unwrap();
}

/// Ein nebenläufiges `upsert` fällt nie in den Löschvorgang: Es ist danach entweder
/// vollständig da oder wurde vorher samt Altstand gelöscht.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn erase_batch_und_upsert_auf_dasselbe_dokument() {
    let (_dir, _engine, col, name) = open().await;
    for round in 0..20 {
        col.upsert(write(&name, "umstritten", 2)).await.unwrap();
        let eraser = col.clone();
        let erase = tokio::spawn(async move {
            eraser
                .erase_batch(vec![key("umstritten")], AwaitLevel::Purged)
                .await
        });
        let mut neu = write(&name, "umstritten", 3);
        neu.chunks[0].text = format!("neu {round}");
        col.upsert(neu).await.unwrap();
        let items = erase.await.unwrap().unwrap();
        assert!(items[0].outcome.is_ok(), "{:?}", items[0].outcome);
        match col
            .get(
                &key("umstritten"),
                &crate::Principal::for_tenant(col.tenant()),
                crate::ScopeOpts::default(),
            )
            .await
        {
            Ok(doc) => assert_eq!(doc.chunks.len(), 3),
            Err(e) => assert!(matches!(e, ContextraError::NotFound(_)), "{e:?}"),
        }
    }
}

/// `purge_retired` bündelt ebenfalls.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn purge_retired_ist_ein_auftrag() {
    let (_dir, _engine, col, name) = open().await;
    fuelle(&col, &name, 10, 2).await;
    for i in 0..10 {
        col.delete(&key(&format!("doc{i}")), ExpectedVersion::Any)
            .await
            .unwrap();
    }
    let outcome = col.purge_retired().await.unwrap();
    assert_eq!(outcome.affected_slots, 20);
    assert_eq!(col.purge_jobs.load(Ordering::Relaxed), 1);
}

/// Messlauf F-04: 100 Dokumente mit zusammen 30.000 Chunks in einem Stapel.
/// Aufruf: `cargo test --release -p contextra-engine --lib messlauf_erase_batch -- --ignored --nocapture`
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "Messlauf, nur im Release-Build aussagekräftig"]
async fn messlauf_erase_batch_100_dokumente_30k_chunks() {
    let (dir, _engine, col, name) = open().await;
    fuelle(&col, &name, 100, 300).await;
    let keys: Vec<DocKey> = (0..100).map(|i| key(&format!("doc{i}"))).collect();
    #[allow(clippy::disallowed_methods)] // Messlauf: nur die Wanduhr zählt.
    let start = std::time::Instant::now();
    let (items, marks) = col
        .erase_batch_with_marks(keys, AwaitLevel::Purged, &options())
        .await
        .unwrap();
    let dauer = start.elapsed();
    assert!(items.iter().all(|i| i.outcome.is_ok()));
    let (_, _, occurrences) = marks.scan_dir(dir.path()).unwrap();
    println!(
        "erase_batch 100 Dokumente / 30000 Chunks: {dauer:?}, Aufträge={}, Reste={occurrences}",
        col.purge_jobs.load(Ordering::Relaxed)
    );
}

/// `B-732`: Ein nicht lesbarer Datensatz hält nur das eigene Dokument auf.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn defekter_datensatz_haelt_nur_das_eigene_dokument_auf() {
    use contextra_ports::{CommitRequest, StagedOp};

    let (_dir, engine, col, name) = open().await;
    col.insert(write(&name, "defekt", 1)).await.unwrap();
    col.insert(write(&name, "gut", 1)).await.unwrap();
    let docs = [
        DocKey::try_new(b"defekt".to_vec()).unwrap(),
        DocKey::try_new(b"gut".to_vec()).unwrap(),
    ];
    // Der Worker darf erst nach der Beschädigung arbeiten.
    let run = col.erasure.run.lock().await;
    col.retire_documents(&docs, AwaitLevel::Purged, &options())
        .await
        .unwrap();
    col.erasure.unreadable.lock().insert(docs[0].clone());
    // Eine nicht lesbare Absicht: ihr Schlüssel ist ein freier KV-Schlüssel.
    let garbled = DocKey::try_new(b"absicht".to_vec()).unwrap();
    let ops = vec![StagedOp::KvPut {
        key: crate::erasure::driver::intent_key(col.tenant, col.col, &garbled),
        value: bytes::Bytes::from_static(b"kaputt"),
    }];
    col.storage
        .submit_commit(CommitRequest::SubmitBatch { ops })
        .await
        .into_result()
        .unwrap();
    drop(run);

    assert!(engine.resume_erasures().await.is_err());
    let backlog = engine.erasure_backlog().await.unwrap();
    assert_eq!(
        (backlog.pending_documents, backlog.stuck_documents),
        (2, 2),
        "{backlog:?}"
    );
    let good = col.erasure_evidence(&docs[1]).await.unwrap();
    // Abgeschlossen, aber ohne Plattenscan (`B-747`).
    assert_eq!(good, crate::ErasureEvidence::Unscanned);
}

/// `B-731`: Ausnahmen und behaltene Ableitungen überstehen die Wiederaufnahme.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn beleg_behaelt_ausnahmen_und_ableitungen_nach_wiederaufnahme() {
    let (_dir, engine, col, name) = open().await;
    col.insert(write(&name, "quelle", 1)).await.unwrap();
    let doc = DocKey::try_new(b"quelle".to_vec()).unwrap();
    // Ein gelesener älterer Stand wird zur Ausnahme im Siegel.
    let pin = col.storage.pin_current();
    // Der Worker darf erst nach der Marke arbeiten.
    let run = col.erasure.run.lock().await;
    col.remember_kept(&BTreeMap::from([(doc.clone(), 2)]))
        .await
        .unwrap();
    col.retire_documents(std::slice::from_ref(&doc), AwaitLevel::Purged, &options())
        .await
        .unwrap();
    drop(run);
    engine.resume_erasures().await.unwrap();

    let receipt = col.erasure_receipt(&doc).await.unwrap().expect("Beleg");
    assert!(
        receipt.exceptions.iter().flatten().any(|e| matches!(
            e,
            contextra_types::ErasureException::OverlappingSnapshotPinned { .. }
        )),
        "{receipt:?}"
    );
    assert_eq!(receipt.derived_kept, Some(2));
    drop(pin);
}

/// `B-733`: Die Vorschau schreibt nichts und nennt dieselben Ableitungen wie `Reject`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn vorschau_schreibt_nichts() {
    let (_dir, _engine, col, name) = open().await;
    col.insert(write(&name, "quelle", 3)).await.unwrap();
    let source = DocKey::try_new(b"quelle".to_vec()).unwrap();
    let mut derived = write(&name, "auszug", 1);
    let relations = crate::ChunkRelations::default().with_source(&source);
    relations.attach(&mut derived.chunks[0]).unwrap();
    col.insert(derived).await.unwrap();

    let before = col.storage.pin_current().commit_seq();
    let preview = col
        .erase_preview(std::slice::from_ref(&source), &options())
        .await
        .unwrap();
    assert_eq!(col.storage.pin_current().commit_seq(), before);
    let [item] = preview.as_slice() else {
        panic!("{preview:?}");
    };
    assert!(item.found && item.rejected, "{item:?}");
    assert_eq!(item.records, 3);
    assert_eq!(item.derived, [DocKey::try_new(b"auszug".to_vec()).unwrap()]);
}

/// `B-578`: Entfernt der WAL-Schnitt die Quelle, bevor die Datensätze weg sind, nennt die
/// Absicht die Slots.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rest_nach_dem_wal_schnitt_wird_gemeldet_und_entfernt() {
    let (_dir, engine, col, name) = open().await;
    col.insert(write(&name, "quelle", 3)).await.unwrap();
    let doc = DocKey::try_new(b"quelle".to_vec()).unwrap();
    // Der Worker darf erst nach dem eingeschleusten Rest arbeiten.
    let run = col.erasure.run.lock().await;
    col.retire_documents(std::slice::from_ref(&doc), AwaitLevel::Purged, &options())
        .await
        .unwrap();
    let keys = col.current_records(&doc).await.unwrap().keys;
    assert_eq!(keys.len(), 3);
    // Wie nach dem Schnitt: Der Katalog kennt die Quelle nicht mehr, die Datensätze liegen noch.
    col.storage
        .mark_source_purged(col.tenant, col.col, &doc)
        .await
        .unwrap();
    let preview = col
        .erase_preview(std::slice::from_ref(&doc), &options())
        .await
        .unwrap();
    assert_eq!(preview[0].records, 3, "{preview:?}");
    drop(run);

    engine.resume_erasures().await.unwrap();
    for key in keys {
        let left = col.storage.get_tracked(TxId::new(0), &key).await.unwrap();
        assert!(left.is_none(), "Rest nach dem Beleg");
    }
}

/// `B-744`: Ein Rest im Plattenscan widerlegt den Beleg.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rest_im_plattenscan_widerlegt_den_beleg() {
    use crate::erasure::ErasureEvidence;

    let (_dir, _engine, col, name) = open().await;
    col.insert(write(&name, "quelle", 1)).await.unwrap();
    let doc = DocKey::try_new(b"quelle".to_vec()).unwrap();
    col.erase_batch(vec![doc.clone()], AwaitLevel::Purged)
        .await
        .unwrap();
    col.record_disk_check(std::slice::from_ref(&doc), crate::DiskFinding::Residue)
        .await
        .unwrap();
    let evidence = col.erasure_evidence(&doc).await.unwrap();
    assert_eq!(evidence, ErasureEvidence::Pending);
    col.record_disk_check(std::slice::from_ref(&doc), crate::DiskFinding::Clean)
        .await
        .unwrap();
    let evidence = col.erasure_evidence(&doc).await.unwrap();
    assert!(
        matches!(evidence, ErasureEvidence::Purged { .. }),
        "{evidence:?}"
    );
}

/// `B-747`: Ohne Plattenscan gibt es kein `Purged`, auch wenn der Löschlauf fertig ist.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ohne_plattenscan_kein_purged() {
    let (_dir, _engine, col, name) = open().await;
    col.insert(write(&name, "quelle", 1)).await.unwrap();
    let doc = DocKey::try_new(b"quelle".to_vec()).unwrap();
    col.erase_batch(vec![doc.clone()], AwaitLevel::Purged)
        .await
        .unwrap();
    let evidence = col.erasure_evidence(&doc).await.unwrap();
    assert_eq!(evidence, crate::ErasureEvidence::Unscanned);
    col.record_disk_check(std::slice::from_ref(&doc), crate::DiskFinding::NotCheckable)
        .await
        .unwrap();
    let evidence = col.erasure_evidence(&doc).await.unwrap();
    assert_eq!(evidence, crate::ErasureEvidence::Unscanned);
}

/// `B-745`: Namen zählen nicht als geprüfter Text, auch nach dem Zusammenführen.
#[test]
fn namensmarken_sind_kein_text() {
    use crate::collection::purge::ErasureMarks;

    let mut names = ErasureMarks::default();
    names.push_name(b"gemeinsamer-name");
    assert_eq!((names.len(), names.text_len()), (1, 0));
    let mut texts = ErasureMarks::default();
    texts.push_text("gemeinsamer-name");
    names.extend(texts);
    assert_eq!((names.len(), names.text_len()), (1, 1));
}

/// `B-742`: Teilt sich ein Plan in mehrere Aufträge, trägt jeder Beleg alle Ausnahmen.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn geteilte_ausnahmen_stehen_in_allen_belegen() {
    use contextra_types::ErasureException;

    let (_dir, _engine, col, name) = open().await;
    let docs = [
        DocKey::try_new(b"erstes".to_vec()).unwrap(),
        DocKey::try_new(b"zweites".to_vec()).unwrap(),
    ];
    for doc in ["erstes", "zweites"] {
        col.insert(write(&name, doc, 1)).await.unwrap();
    }
    let injected = ErasureException::ExternalHardlink { files: 7 };
    *col.erasure.injected.lock() = Some(injected.clone());
    col.erase_batch(docs.to_vec(), AwaitLevel::Purged)
        .await
        .unwrap();
    assert!(col.purge_jobs.load(Ordering::Relaxed) > 1, "nicht geteilt");
    for doc in &docs {
        let receipt = col.erasure_receipt(doc).await.unwrap().expect("Beleg");
        assert!(
            receipt.exceptions.iter().flatten().any(|e| *e == injected),
            "{receipt:?}"
        );
    }
}

/// Durchsucht ein Verzeichnis, das nur `rest` enthält.
fn treffer_im_rest(marks: &crate::ErasureMarks, rest: &[u8]) -> usize {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("rest.bin"), rest).unwrap();
    marks.scan_dir(dir.path()).unwrap().2
}

fn langer_text() -> String {
    (0..60).map(|i| format!("Wörtchen{i:03} ")).collect()
}

/// `B-760`: Ein Rest nur vom Anfang oder aus der Mitte eines Textes wird erkannt.
#[test]
fn rest_vom_anfang_oder_aus_der_mitte_wird_erkannt() {
    let text = langer_text();
    let mut marks = crate::ErasureMarks::default();
    marks.push_text(&text);
    let bytes = text.as_bytes();
    let mitte = bytes.len() / 2;
    assert!(treffer_im_rest(&marks, &bytes[..100]) > 0, "Anfang");
    assert!(
        treffer_im_rest(&marks, &bytes[mitte - 80..mitte + 80]) > 0,
        "Mitte"
    );
    assert!(
        treffer_im_rest(&marks, &bytes[bytes.len() - 100..]) > 0,
        "Ende"
    );
}

/// `B-760`: Eine kleingeschriebene Kopie ist ein Rest, auch mit Umlauten.
#[test]
fn kleingeschriebener_rest_wird_erkannt() {
    let mut marks = crate::ErasureMarks::default();
    marks.push_text("Über Ärger Mit MÜLLER");
    assert!(treffer_im_rest(&marks, "über ärger mit müller".as_bytes()) > 0);
}

/// `B-760`: War eine Marke vor dem Purge nicht auffindbar, darf der Scan nicht als sauber gelten.
#[test]
fn unbestaetigte_marke_ergibt_keine_textpruefung() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("daten"), b"nur der erste text").unwrap();
    let mut marks = crate::ErasureMarks::default();
    marks.push_text("nur der erste text");
    marks.push_text("steht nirgends im Klartext");
    marks.confirm_on_disk(dir.path()).unwrap();
    assert_eq!((marks.len(), marks.unconfirmed_count()), (1, 1));
    assert_eq!(marks.text_len(), 0);
}

fn vektor() -> Vec<f32> {
    vec![
        0.125_73, -0.732_11, 0.518_27, 0.904_63, -0.261_09, 0.377_41, -0.846_55, 0.059_87,
    ]
}

/// `B-760`: Auch Vektorbytes sind ein Rest; der gleiche Vektor eines lebenden Dokuments nicht.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn vektorbytes_sind_marken() {
    let (_dir, engine, _, _) = open().await;
    let name = CollectionName::try_new("vektoren").unwrap();
    let col = engine
        .create_collection(TenantId::SYSTEM, name.clone(), 8, &[])
        .await
        .unwrap();
    let mit_vektor = |key: &str| {
        let mut doc = write(&name, key, 1);
        doc.chunks[0].vector = Some(vektor());
        doc
    };
    let weg = DocKey::try_new(b"weg".to_vec()).unwrap();
    col.insert(mit_vektor("weg")).await.unwrap();
    let mut marks = col.erasure_marks(Some(&weg)).await.unwrap();
    let rest: Vec<u8> = vektor().iter().flat_map(|v| v.to_le_bytes()).collect();
    assert!(treffer_im_rest(&marks, &rest) > 0, "Vektorbytes ohne Marke");

    col.insert(mit_vektor("lebt")).await.unwrap();
    let _ = col.erase_with_marks(weg, AwaitLevel::Purged).await.unwrap();
    col.exclude_stored_texts(&mut marks).await.unwrap();
    assert_eq!(
        treffer_im_rest(&marks, &rest),
        0,
        "lebender Vektor zählt als Rest"
    );
}

/// `B-762`: Ein gefundener Rest bleibt sichtbar, bis ein Scan ihn widerlegt.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wiederholung_nach_rest_meldet_nicht_purged() {
    let (_dir, _engine, col, name) = open().await;
    let doc = DocKey::try_new(b"ziel".to_vec()).unwrap();
    col.insert(write(&name, "ziel", 1)).await.unwrap();
    let _ = col
        .erase_with_marks(doc.clone(), AwaitLevel::Purged)
        .await
        .unwrap();
    let docs = std::slice::from_ref(&doc);
    col.record_disk_check(docs, crate::DiskFinding::Residue)
        .await
        .unwrap();
    let (again, _) = col
        .erase_with_marks(doc.clone(), AwaitLevel::Purged)
        .await
        .unwrap();
    assert_eq!(again.stage, crate::EraseStage::Purging);
    // Ohne Scan widerlegt nichts den Fund.
    col.record_disk_check(docs, crate::DiskFinding::NotCheckable)
        .await
        .unwrap();
    assert_eq!(
        col.erasure_evidence(&doc).await.unwrap(),
        crate::ErasureEvidence::Pending
    );
}

/// `D-226`: Endet die Instanz vor dem Scan, trägt nach dem Öffnen das Siegel den Beleg. Eine
/// Wiederholung ohne Marken stuft ihn nicht zurück, ein gefundener Rest widerlegt ihn.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn verlorener_scan_ergibt_nach_dem_oeffnen_das_siegel_als_grundlage() {
    use crate::erasure::{ErasureEvidence, PurgeBasis};

    let (_dir, _engine, col, name) = open().await;
    col.insert(write(&name, "quelle", 1)).await.unwrap();
    let doc = DocKey::try_new(b"quelle".to_vec()).unwrap();
    col.erase_batch(vec![doc.clone()], AwaitLevel::Purged)
        .await
        .unwrap();
    assert_eq!(
        col.erasure_evidence(&doc).await.unwrap(),
        ErasureEvidence::Unscanned
    );
    // Wie nach dem Neustart: Niemand hält mehr Marken.
    col.erasure.awaiting_scan.lock().clear();
    let docs = std::slice::from_ref(&doc);
    col.record_disk_check(docs, crate::DiskFinding::NotCheckable)
        .await
        .unwrap();
    assert!(matches!(
        col.erasure_evidence(&doc).await.unwrap(),
        ErasureEvidence::Purged {
            basis: PurgeBasis::Seal,
            ..
        }
    ));
    col.record_disk_check(docs, crate::DiskFinding::Residue)
        .await
        .unwrap();
    assert_eq!(
        col.erasure_evidence(&doc).await.unwrap(),
        ErasureEvidence::Pending
    );
}

/// `B-742` (1): Die URI eines schon weich gelöschten Dokuments gehört zu den Marken.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn uri_weich_geloeschter_dokumente_ist_marke() {
    let (_dir, _engine, col, name) = open().await;
    let mut doc = write(&name, "eigen", 1);
    doc.source.uri = "mem://geheime-akte-4711".to_string();
    col.insert(doc).await.unwrap();
    let key = DocKey::try_new(b"eigen".to_vec()).unwrap();
    col.delete(&key, ExpectedVersion::Any).await.unwrap();
    let (_, marks) = col.erase_with_marks(key, AwaitLevel::Purged).await.unwrap();
    assert!(
        treffer_im_rest(&marks, b"mem://geheime-akte-4711") > 0,
        "URI ohne Marke"
    );
}

/// `B-742` (2): Ein Beleg ohne Ausnahmenliste heißt „unbekannt“, nicht „keine“.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn beleg_ohne_ausnahmenliste_ist_unbekannt() {
    let (_dir, _engine, col, name) = open().await;
    col.insert(write(&name, "quelle", 1)).await.unwrap();
    let doc = DocKey::try_new(b"quelle".to_vec()).unwrap();
    let first = col
        .erase_batch(vec![doc.clone()], AwaitLevel::Purged)
        .await
        .unwrap();
    assert!(!first[0].outcome.as_ref().unwrap().exceptions_unknown);
    // Wie ein Beleg der Fassung 1 nach einer Wiederaufnahme.
    col.amend_receipts(std::slice::from_ref(&doc), |receipt| {
        receipt.exceptions = None;
        receipt.resumed = true;
    })
    .await
    .unwrap();
    let again = col
        .erase_batch(vec![doc], AwaitLevel::Purged)
        .await
        .unwrap();
    let outcome = again[0].outcome.as_ref().unwrap();
    assert!(outcome.exceptions_unknown, "{outcome:?}");
}

/// `B-742` (3): Bricht ein geteilter Plan nach einem Teilauftrag ab, behält der Beleg dessen
/// Ausnahmen.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn abbruch_zwischen_teilauftraegen_erhaelt_ausnahmen() {
    use contextra_types::ErasureException;

    let (_dir, engine, col, name) = open().await;
    col.insert(write(&name, "quelle", 2)).await.unwrap();
    let doc = DocKey::try_new(b"quelle".to_vec()).unwrap();
    // Nur der erste Teilauftrag läuft unter dem gelesenen älteren Stand.
    let pin = col.storage.pin_current();
    *col.erasure.injected.lock() = Some(ErasureException::ExternalHardlink { files: 7 });
    let erasure = Arc::clone(&col.erasure);
    *col.erasure.crash_after_part.lock() = Some(Box::new(move || {
        drop(pin);
        erasure.injected.lock().take();
    }));
    let outcome = col.erase_batch(vec![doc.clone()], AwaitLevel::Purged).await;
    assert!(outcome.is_err(), "{outcome:?}");
    engine.resume_erasures().await.unwrap();

    let receipt = col.erasure_receipt(&doc).await.unwrap().expect("Beleg");
    assert!(
        receipt
            .exceptions
            .iter()
            .flatten()
            .any(|e| matches!(e, ErasureException::OverlappingSnapshotPinned { .. })),
        "{receipt:?}"
    );
}

/// Nimmt eine Löschung an und vergisst, dass diese Instanz es war: wie ein Abbruch vor dem
/// Löschlauf mit Neustart.
async fn nach_abbruch_angenommen(col: &CollectionHandle, doc: &DocKey) {
    let run = col.erasure.run.lock().await;
    col.retire_documents(std::slice::from_ref(doc), AwaitLevel::Purged, &options())
        .await
        .unwrap();
    col.erasure.awaiting_scan.lock().clear();
    drop(run);
}

/// `B-762`: Die Wiederaufnahme sammelt Marken aus den noch vorhandenen Datensätzen und prüft
/// die Platte.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wiederaufnahme_prueft_die_platte() {
    use crate::erasure::{ErasureEvidence, PurgeBasis};

    let (_dir, engine, col, name) = open().await;
    col.insert(write(&name, "quelle", 1)).await.unwrap();
    let doc = DocKey::try_new(b"quelle".to_vec()).unwrap();
    nach_abbruch_angenommen(&col, &doc).await;
    engine.resume_erasures().await.unwrap();
    let evidence = col.erasure_evidence(&doc).await.unwrap();
    assert!(
        matches!(
            evidence,
            ErasureEvidence::Purged {
                basis: PurgeBasis::ContentScan,
                ..
            }
        ),
        "{evidence:?}"
    );
}

/// `B-762`: Findet die Prüfung der Wiederaufnahme eine Kopie, gibt es kein `Purged`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wiederaufnahme_mit_rest_meldet_nicht_purged() {
    let (_dir, engine, col, name) = open().await;
    col.insert(write(&name, "quelle", 1)).await.unwrap();
    let doc = DocKey::try_new(b"quelle".to_vec()).unwrap();
    let ops = vec![StagedOp::KvPut {
        key: bytes::Bytes::from_static(b"fremd:kopie"),
        value: bytes::Bytes::from_static(b"inhalt quelle 0"),
    }];
    col.storage
        .submit_commit(CommitRequest::SubmitBatch { ops })
        .await
        .into_result()
        .unwrap();
    nach_abbruch_angenommen(&col, &doc).await;
    engine.resume_erasures().await.unwrap();
    assert_eq!(
        col.erasure_evidence(&doc).await.unwrap(),
        crate::ErasureEvidence::Pending
    );
}

/// `B-762`: Ohne eigene Textmarke wurde nach dem Dokument nicht gesucht. Sein Beleg darf den
/// Plattenscan eines anderen Dokuments nicht als Grundlage nennen.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wiederaufnahme_ohne_textmarke_bleibt_beim_siegel() {
    use crate::erasure::{ErasureEvidence, PurgeBasis};

    let (_dir, engine, col, name) = open().await;
    col.insert(write(&name, "quelle", 1)).await.unwrap();
    let mut without_text = write(&name, "leer", 1);
    for chunk in &mut without_text.chunks {
        chunk.text = String::new();
    }
    col.insert(without_text).await.unwrap();
    let doc = DocKey::try_new(b"quelle".to_vec()).unwrap();
    let empty = DocKey::try_new(b"leer".to_vec()).unwrap();
    nach_abbruch_angenommen(&col, &doc).await;
    nach_abbruch_angenommen(&col, &empty).await;
    engine.resume_erasures().await.unwrap();

    let basis = |evidence: ErasureEvidence| match evidence {
        ErasureEvidence::Purged { basis, .. } => basis,
        other => panic!("{other:?}"),
    };
    let scanned = basis(col.erasure_evidence(&doc).await.unwrap());
    let unscanned = basis(col.erasure_evidence(&empty).await.unwrap());
    assert!(matches!(scanned, PurgeBasis::ContentScan), "{scanned:?}");
    assert!(matches!(unscanned, PurgeBasis::Seal), "{unscanned:?}");
}

/// `B-746`: Scheitern die Folgeschritte nach bereinigter Absicht, geht ein gefundener Rest nicht
/// verloren; der nachgeholte Beleg trägt ihn.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn restfund_uebersteht_gescheiterte_folgeschritte() {
    let (_dir, engine, col, name) = open().await;
    col.insert(write(&name, "quelle", 1)).await.unwrap();
    let doc = DocKey::try_new(b"quelle".to_vec()).unwrap();
    let ops = vec![StagedOp::KvPut {
        key: bytes::Bytes::from_static(b"fremd:kopie"),
        value: bytes::Bytes::from_static(b"inhalt quelle 0"),
    }];
    col.storage
        .submit_commit(CommitRequest::SubmitBatch { ops })
        .await
        .into_result()
        .unwrap();
    nach_abbruch_angenommen(&col, &doc).await;
    // Abbruch zwischen dem beendeten Auftrag und seinem Beleg.
    *col.erasure.crash_after_part.lock() = Some(Box::new(|| {}));
    engine.resume_erasures().await.unwrap_err();
    assert!(col.receipt(&doc).await.unwrap().is_none(), "Aufbau");
    engine.resume_erasures().await.unwrap();
    assert!(col.receipt(&doc).await.unwrap().is_some(), "Aufbau");
    assert_eq!(
        col.erasure_evidence(&doc).await.unwrap(),
        crate::ErasureEvidence::Pending
    );
}

/// `B-769`: Der Markenscan öffnet leere Dateien nicht (unter Linux steht Modus 0 für die
/// verbindliche Sperre unter Windows); mit Inhalt ist eine nicht lesbare Datei ein Fehler.
#[cfg(unix)]
#[test]
#[cfg_attr(miri, ignore = "requires OS permissions")]
fn markenscan_nicht_lesbare_datei_nur_leer_sauber() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let lock = dir.path().join("LOCK");
    let modus = |m| std::fs::set_permissions(&lock, std::fs::Permissions::from_mode(m)).unwrap();
    let mut marks = ErasureMarks::default();
    marks.push_text("kanarie-sperrdatei-7f3a");

    std::fs::write(&lock, b"").unwrap();
    modus(0);
    assert_eq!(marks.scan_dir(dir.path()).unwrap(), (1, 0, 0));

    modus(0o600);
    std::fs::write(&lock, b"kanarie-sperrdatei-7f3a").unwrap();
    assert_eq!(marks.scan_dir(dir.path()).unwrap().2, 1);
    modus(0);
    // Wer trotz Modus 0 lesen darf (root), kann den Fall nicht nachstellen.
    if std::fs::File::open(&lock).is_err() {
        marks.scan_dir(dir.path()).unwrap_err();
    }
}
