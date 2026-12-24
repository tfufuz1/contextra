//! `B-704`: Suche vom Tokio-Executor nehmen. Modultests, sie brauchen die Sicht.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroUsize;
use std::sync::mpsc;
use std::time::Duration;

use contextra_store::record::{ManifestSource, RecordFlags};
use contextra_store::LsmConfig;
use contextra_types::{ChunkSlot, CollectionName, ContextraError, DocKey, TenantId};
use proptest::prelude::*;

use super::*;
use crate::apply::view_slot::{ViewSlotCell, MAX_PINNED_GENERATIONS};
use crate::{DocumentWrite, Engine, EngineConfig, ExpectedVersion, IngestChunk, SearchQuery};

fn doc_write(
    name: &CollectionName,
    key: &str,
    acl: &[&str],
    tainted: bool,
    text: &str,
) -> DocumentWrite {
    DocumentWrite {
        collection: name.clone(),
        doc_key: DocKey::try_new(key.as_bytes().to_vec()).unwrap(),
        chunks: vec![IngestChunk {
            chunk_index: 0,
            section_id: "s".to_string(),
            text: text.to_string(),
            vector: None,
            metadata: BTreeMap::new(),
            flags: RecordFlags::new(tainted, 0),
        }],
        source: ManifestSource {
            uri: format!("mem://{key}"),
            mime: "text/plain".to_string(),
            pages: 1,
        },
        acl_labels: acl
            .iter()
            .map(|s| Box::<str>::from(*s))
            .collect::<BTreeSet<_>>(),
        expected_version: ExpectedVersion::Any,
        embedding_fingerprint: Vec::new(),
        ingested_at_ms: 0,
    }
}

async fn setup(limit: usize) -> (tempfile::TempDir, Engine, CollectionHandle, CollectionName) {
    let dir = tempfile::tempdir().unwrap();
    let cfg = EngineConfig::new(LsmConfig {
        path: dir.path().to_path_buf(),
        ..LsmConfig::default()
    })
    .with_max_concurrent_searches(NonZeroUsize::new(limit).unwrap());
    let engine = Engine::open(cfg).await.unwrap();
    let name = CollectionName::try_new("default").unwrap();
    let col = engine
        .create_collection(TenantId::SYSTEM, name.clone(), 0, &[])
        .await
        .unwrap();
    (dir, engine, col, name)
}

fn text_query(k: usize) -> SearchQuery {
    let mut q = SearchQuery::new(TenantId::SYSTEM, k);
    q.text = Some("hallo".to_string());
    q
}

/// Hält die Schreibsperre der Sicht in einem eigenen Thread, bis `release` gesendet wird.
/// Liefert erst zurück, wenn die Sperre gehalten wird.
fn hold_view_lock(
    view: Arc<crate::apply::views::CollectionView>,
) -> (mpsc::Sender<()>, std::thread::JoinHandle<()>) {
    let (held_tx, held_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let handle = std::thread::spawn(move || {
        let guard = view.state.write();
        held_tx.send(()).unwrap();
        // Blockiert, bis freigegeben oder der Sender fällt.
        let _ = release_rx.recv();
        drop(guard);
    });
    held_rx.recv().unwrap();
    (release_tx, handle)
}

#[tokio::test(flavor = "current_thread")]
async fn suche_blockiert_executor_nicht() {
    let (_dir, _engine, col, name) = setup(4).await;
    col.insert(doc_write(&name, "d", &[], false, "hallo welt"))
        .await
        .unwrap();
    let view = col.applier.view(col.tenant, col.col).unwrap();
    let (release, thread) = hold_view_lock(view);

    // Die Sperre fällt nach 500 ms; der 10-ms-Takt darf bis dahin nicht stehen.
    let freigabe = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(500));
        release.send(()).unwrap();
    });

    let search = col.search(text_query(3));
    tokio::pin!(search);
    let mut ticks = 0u32;
    let res = loop {
        tokio::select! {
            r = &mut search => break r,
            () = tokio::time::sleep(Duration::from_millis(10)) => ticks += 1,
        }
    };
    res.unwrap();
    freigabe.join().unwrap();
    thread.join().unwrap();
    assert!(
        ticks >= 20,
        "Executor stand still: nur {ticks} Takte während die Sicht gesperrt war"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn platz_gehoert_dem_blocking_task() {
    let (_dir, _engine, col, name) = setup(1).await;
    col.insert(doc_write(&name, "d", &[], false, "hallo welt"))
        .await
        .unwrap();
    let view = col.applier.view(col.tenant, col.col).unwrap();
    let (release, thread) = hold_view_lock(view);

    let c = col.clone();
    let first = tokio::spawn(async move { c.search(text_query(3)).await });
    // Warten, bis die Suche den Platz hält.
    for _ in 0..200 {
        if col.search_slots.available_permits() == 0 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert_eq!(col.search_slots.available_permits(), 0);
    // Zeit, damit der Blocking-Task wirklich auf der gesperrten Sicht hängt.
    tokio::time::sleep(Duration::from_millis(50)).await;

    first.abort();
    let _ = first.await;
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(
        col.search_slots.available_permits(),
        0,
        "Platz nach Abbruch des Aufrufers zu früh frei"
    );

    release.send(()).unwrap();
    thread.join().unwrap();
    for _ in 0..400 {
        if col.search_slots.available_permits() == 1 {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("Platz nach Ende des Blocking-Tasks nicht frei");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wartende_suche_haelt_keinen_pin() {
    let (_dir, _engine, col, name) = setup(1).await;
    col.insert(doc_write(&name, "d0", &[], false, "hallo welt"))
        .await
        .unwrap();
    let view = col.applier.view(col.tenant, col.col).unwrap();

    let held = Arc::clone(&col.search_slots).acquire_owned().await.unwrap();
    let c = col.clone();
    let waiting = tokio::spawn(async move { c.search(text_query(3)).await });
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert!(!waiting.is_finished(), "Suche hätte warten müssen");

    // Neue Commits während des Wartens; der Lesestand der Suche darf nicht festhängen.
    for i in 1..4 {
        col.insert(doc_write(&name, &format!("d{i}"), &[], false, "hallo welt"))
            .await
            .unwrap();
        assert!(
            view.oldest_reader().is_none(),
            "wartende Suche hat einen Lesestand angemeldet"
        );
    }
    let head = col.storage.pin_current().commit_seq();

    drop(held);
    let res = waiting.await.unwrap().unwrap();
    assert!(
        res.seq >= head,
        "Suche las den Stand vor dem Warten ({:?} < {head:?})",
        res.seq
    );
}

/// B-712: Ein Cutover zwischen Pin und Sicht darf den Scope nicht leeren.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cutover_zwischen_pin_und_sicht_leert_scope_nicht() {
    let (_dir, _engine, col, name) = setup(1).await;
    for i in 0..3 {
        col.insert(doc_write(&name, &format!("d{i}"), &[], false, "hallo welt"))
            .await
            .unwrap();
    }
    let c = col.clone();
    let rt = tokio::runtime::Handle::current();
    let allowed = tokio::task::spawn_blocking(move || {
        let inner = c.clone();
        super::pin_view_hook::set(move || {
            assert!(rt.block_on(inner.compact_now()).unwrap(), "kein Cutover");
        });
        let principal = Principal::for_tenant(TenantId::SYSTEM);
        let scope = c
            .build_scope(
                &principal,
                ScopeOpts {
                    exclude_tainted: false,
                },
            )
            .unwrap();
        scope.allowed.len()
    })
    .await
    .unwrap();
    assert_eq!(allowed, 3);
    assert_eq!(
        col.applier.view(col.tenant, col.col).unwrap().gen,
        contextra_types::GenerationId(1)
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fremder_mandant_wartet_nicht() {
    let (_dir, _engine, col, _name) = setup(1).await;
    let _held = Arc::clone(&col.search_slots).acquire_owned().await.unwrap();
    let fremd = TenantId::try_new(2).unwrap();
    let q = SearchQuery::new(fremd, 3);
    let res = tokio::time::timeout(Duration::from_secs(2), col.search(q))
        .await
        .expect("fremder Mandant wartet auf einen Platz");
    assert!(matches!(res, Err(ContextraError::NotFound(_))));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    /// `build_points(slots)` gleicht `build().allowed ∩ slots`.
    #[test]
    fn punktpruefung_gleicht_vollem_scope(
        docs in prop::collection::vec((0u8..3, any::<bool>(), any::<bool>()), 1..7),
        label_mask in 0u8..4,
        exclude_tainted in any::<bool>(),
        block_mask in any::<u16>(),
        pick_mask in any::<u16>(),
    ) {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let (_dir, _engine, col, name) = setup(2).await;
            for (i, (acl, tainted, _)) in docs.iter().enumerate() {
                let labels: &[&str] = match acl {
                    0 => &[],
                    1 => &["a"],
                    _ => &["b"],
                };
                col.insert(doc_write(&name, &format!("d{i}"), labels, *tainted, "hallo"))
                    .await
                    .unwrap();
            }
            for (i, (_, _, deleted)) in docs.iter().enumerate() {
                if *deleted {
                    let k = DocKey::try_new(format!("d{i}").into_bytes()).unwrap();
                    col.delete(&k, ExpectedVersion::Any).await.unwrap();
                }
            }
            let view = col.applier.view(col.tenant, col.col).unwrap();
            let max_slot = view.next_slot.load(std::sync::atomic::Ordering::Acquire);
            let blocked: Vec<ChunkSlot> = (0..max_slot)
                .filter(|s| block_mask & (1 << (s % 16)) != 0)
                .map(ChunkSlot)
                .collect();
            col.erasure_gate
                .block_slots(col.tenant, col.col, view.gen, &blocked);

            let mut principal = Principal::for_tenant(TenantId::SYSTEM);
            if label_mask & 1 != 0 {
                principal.labels.insert("a".into());
            }
            if label_mask & 2 != 0 {
                principal.labels.insert("b".into());
            }
            let opts = ScopeOpts { exclude_tainted };

            let full = col
                .build_scope(&principal, opts).unwrap();
            // Auch Slots hinter dem Ende der Sicht anfragen.
            let slots: Vec<ChunkSlot> = (0..max_slot + 2)
                .filter(|s| pick_mask & (1 << (s % 16)) != 0)
                .map(ChunkSlot)
                .collect();
            let points = col
                .build_points_scope(
                    col.acquire_consistent_snapshot().unwrap(),
                    &principal,
                    opts,
                    &slots,
                )
                .unwrap();

            let wanted: roaring::RoaringBitmap = slots.iter().map(|s| s.0).collect();
            let expected = full.allowed() & &wanted;
            prop_assert_eq!(points.allowed(), &expected);
            Ok(())
        })?;
    }
}

/// B-714: 1 Cutover zwischen Pin und Sicht → 0 Retries (Zähler == 0) und `previous` wird genutzt.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cutover_einzel_nutzt_previous_ohne_retry() {
    let (_dir, _engine, col, name) = setup(1).await;
    col.insert(doc_write(&name, "d0", &[], false, "hallo welt"))
        .await
        .unwrap();

    let c = col.clone();
    let rt = tokio::runtime::Handle::current();
    let (seq_before, retries) = tokio::task::spawn_blocking(move || {
        let head_before = c.storage.pin_current().commit_seq();
        let inner = c.clone();
        super::pin_view_hook::set(move || {
            assert!(rt.block_on(inner.compact_now()).unwrap(), "kein Cutover");
        });
        let snap = c.acquire_consistent_snapshot().unwrap();
        let retries = super::snapshot_retry_hook::last();
        assert_eq!(
            snap.pin.commit_seq(),
            head_before,
            "Pin-Sequenz darf bei 1 Cutover nicht springen"
        );
        assert_eq!(
            snap.view.gen,
            contextra_types::GenerationId(0),
            "1 Cutover muss deterministisch previous (Gen 0) wählen"
        );
        (snap.pin.commit_seq(), retries)
    })
    .await
    .unwrap();

    assert_eq!(retries, 0, "1 Cutover darf 0 Retries verursachen");
    assert!(seq_before.as_u64() > 0);
}

/// B-714: ≥ 2 überlappende Cutover zwischen Pin und Sicht → deterministischer Retry;
/// > MAX_CUTOVER_RETRIES (64) → `Err(ContextraError::Conflict)`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cutover_ueberlappend_retry_und_limit_conflict() {
    let (_dir, _engine, col, name) = setup(1).await;
    col.insert(doc_write(&name, "d0", &[], false, "hallo welt"))
        .await
        .unwrap();

    // Fall 1: genau 2 überlappende Cutover beim ersten Versuch → genau 1 Retry, danach Erfolg.
    let c = col.clone();
    let rt = tokio::runtime::Handle::current();
    let retries = tokio::task::spawn_blocking(move || {
        let inner = c.clone();
        super::pin_view_hook::set(move || {
            assert!(rt.block_on(inner.compact_now()).unwrap(), "Cutover 1");
            assert!(rt.block_on(inner.compact_now()).unwrap(), "Cutover 2");
        });
        let snap = c.acquire_consistent_snapshot().unwrap();
        assert_eq!(snap.view.gen, contextra_types::GenerationId(2));
        super::snapshot_retry_hook::last()
    })
    .await
    .unwrap();
    assert_eq!(
        retries, 1,
        "2 überlappende Cutover müssen genau 1 Retry auslösen"
    );

    // Fall 2: dauerhaft ≥ 2 überlappende Cutover > MAX_CUTOVER_RETRIES = 64 → Err(Conflict).
    let slot_cell = col.scope_view_slot();
    let res = crate::apply::view_slot::acquire_consistent_snapshot_with(
        &slot_cell,
        || {
            let pin = col.storage.pin_current();
            // Simuliere bei jedem Versuch einen doppelten Cutover vorwärts, sodass pin < prev.cutover_seq().
            let next_seq = contextra_types::CommitSeq::from_wire(
                slot_cell.current().cutover_seq().as_u64() + 10,
            );
            let v1 = std::sync::Arc::new(crate::apply::views::CollectionView::with_cutover_seq(
                col.tenant,
                col.col,
                contextra_types::GenerationId(10),
                next_seq,
            ));
            let v2 = std::sync::Arc::new(crate::apply::views::CollectionView::with_cutover_seq(
                col.tenant,
                col.col,
                contextra_types::GenerationId(11),
                contextra_types::CommitSeq::from_wire(next_seq.as_u64() + 1),
            ));
            slot_cell.publish_cutover(v1);
            slot_cell.publish_cutover(v2);
            Ok(pin)
        },
        crate::apply::view_slot::MAX_CUTOVER_RETRIES,
    );
    let Err(err) = res else {
        panic!("erwartet Conflict nach > MAX_CUTOVER_RETRIES");
    };
    assert!(
        matches!(err, ContextraError::Conflict(_)),
        "erwartet Conflict nach > MAX_CUTOVER_RETRIES, erhalten: {err:?}"
    );
}

/// B-714: `get()` bleibt bei einem Cutover zwischen Pin und Sicht konsistent.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn get_bleibt_bei_cutover_konsistent() {
    let (_dir, _engine, col, name) = setup(1).await;
    col.insert(doc_write(&name, "d0", &[], false, "hallo welt"))
        .await
        .unwrap();
    let k = DocKey::try_new(b"d0".to_vec()).unwrap();
    let principal = Principal::for_tenant(TenantId::SYSTEM);
    let opts = ScopeOpts {
        exclude_tainted: false,
    };

    let c = col.clone();
    super::pin_view_hook::set(move || {
        // Trigger Cutover synchron über den Handle aus einem eigenen Thread.
        let rt = tokio::runtime::Handle::current();
        let inner = c.clone();
        std::thread::spawn(move || {
            assert!(rt.block_on(inner.compact_now()).unwrap());
        })
        .join()
        .unwrap();
    });

    let loaded = col.get(&k, &principal, opts).await.unwrap();
    assert_eq!(loaded.chunks.len(), 1);
}

/// P09-Nachlauf, L-03: Ein Cutover zwischen Pin und Generation darf weder eine leere Op-Liste
/// liefern (Löschlücke) noch die alten Slotnummern auf die neue Generation anwenden (fremde
/// Daten): Er ergibt `Conflict`, mit der neuen Generation sind die Ops vollständig.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cutover_zwischen_pin_und_sicht_in_slot_owners_ist_konflikt() {
    let (_dir, _engine, col, name) = setup(1).await;
    for i in 0..3 {
        col.insert(doc_write(&name, &format!("d{i}"), &[], false, "hallo welt"))
            .await
            .unwrap();
    }
    let fired = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let fired_hook = Arc::clone(&fired);
    let c = col.clone();
    super::pin_view_hook::set(move || {
        fired_hook.store(true, std::sync::atomic::Ordering::SeqCst);
        let rt = tokio::runtime::Handle::current();
        let inner = c.clone();
        std::thread::spawn(move || {
            assert!(rt.block_on(inner.compact_now()).unwrap(), "kein Cutover");
        })
        .join()
        .unwrap();
    });

    let slots = [ChunkSlot(0)];
    // Der Pin liegt vor dem Cutover: Die Besitzer stammen folgerichtig aus Generation 0.
    let owners = col.slot_owners(GenerationId(0), &slots).await.unwrap();
    assert_eq!(owners.len(), 1);
    assert!(
        fired.load(std::sync::atomic::Ordering::SeqCst),
        "pin_view_hook muss in slot_owners feuern"
    );
    let alt = col.slot_ops(GenerationId(0), &slots, owners).await;
    assert!(matches!(alt, Err(ContextraError::Conflict(_))), "{alt:?}");

    let gen = col.current_gen();
    assert_eq!(gen, GenerationId(1));
    let owners = col.slot_owners(gen, &slots).await.unwrap();
    assert_eq!(owners.len(), 1);
    let ops = col.slot_ops(gen, &slots, owners).await.unwrap();
    assert!(!ops.is_empty(), "leere Ops nach Cutover (Löschlücke!)");
}

/// P09-Nachlauf: Ein Cutover zwischen Pin und Generation in `upsert_batch_once`
/// muss über denselben atomaren Snapshot laufen.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cutover_zwischen_pin_und_sicht_in_upsert_batch_konsistent() {
    let (_dir, _engine, col, name) = setup(1).await;
    col.insert(doc_write(&name, "d0", &[], false, "basis"))
        .await
        .unwrap();
    let fired = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let fired_hook = Arc::clone(&fired);
    let c = col.clone();
    super::pin_view_hook::set(move || {
        fired_hook.store(true, std::sync::atomic::Ordering::SeqCst);
        let rt = tokio::runtime::Handle::current();
        let inner = c.clone();
        std::thread::spawn(move || {
            assert!(rt.block_on(inner.compact_now()).unwrap(), "kein Cutover");
        })
        .join()
        .unwrap();
    });

    let writes = vec![
        doc_write(&name, "d1", &[], false, "eins"),
        doc_write(&name, "d2", &[], false, "zwei"),
    ];
    let outcomes = col.upsert_batch_once(&writes).await.unwrap();
    assert!(
        fired.load(std::sync::atomic::Ordering::SeqCst),
        "pin_view_hook muss in upsert_batch_once feuern"
    );
    assert_eq!(outcomes.len(), 2);
}

/// B-R2-1: Ein Cutover zwischen `source_record` und `pin_current` in `current_records`
/// darf keinen Datensatz verlieren (Löschlücke im Erase-Pfad).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cutover_zwischen_source_record_und_pin_in_current_records_konsistent() {
    let (_dir, _engine, col, name) = setup(1).await;
    col.insert(doc_write(&name, "d0", &[], false, "zu loeschender inhalt"))
        .await
        .unwrap();
    let k = DocKey::try_new(b"d0".to_vec()).unwrap();
    let fired = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let fired_hook = Arc::clone(&fired);
    let c = col.clone();
    super::purge::current_records_hook::set(move || {
        fired_hook.store(true, std::sync::atomic::Ordering::SeqCst);
        let rt = tokio::runtime::Handle::current();
        let inner = c.clone();
        std::thread::spawn(move || {
            assert!(rt.block_on(inner.compact_now()).unwrap(), "kein Cutover");
        })
        .join()
        .unwrap();
    });

    let records = col.current_records(&k).await.unwrap();
    assert!(
        fired.load(std::sync::atomic::Ordering::SeqCst),
        "current_records_hook muss in current_records_except feuern"
    );
    assert!(
        !records.keys.is_empty(),
        "current_records darf bei Cutover zwischen source_record und pin_current nicht leer sein"
    );
}

/// `DR2-10`: Sind alle Vorgänger-Plätze gepinnt, wird der nächste Cutover vor dem Commit
/// abgelehnt.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cutover_bei_vollen_generationen_ist_overloaded() {
    let (_dir, _engine, col, name) = setup(1).await;
    col.insert(doc_write(&name, "d", &[], false, "hallo welt"))
        .await
        .unwrap();
    let slot = col.scope_view_slot();
    let mut held = Vec::new();
    for _ in 0..MAX_PINNED_GENERATIONS {
        let pin = col.storage.pin_current();
        assert!(col.compact_now().await.unwrap());
        let Ok(snapshot) = ViewSlotCell::try_acquire(&slot, pin) else {
            panic!("Vorgänger-Generation nicht mehr vorgehalten");
        };
        assert!(snapshot.used_previous());
        held.push(snapshot);
    }
    let gen = col.current_gen();

    let res = col.compact_now().await;
    assert!(
        matches!(res, Err(ContextraError::Overloaded { .. })),
        "{res:?}"
    );
    assert_eq!(col.current_gen(), gen, "abgelehnt heißt nicht eingereicht");

    held.pop();
    assert!(col.compact_now().await.unwrap());
}

/// Uhr, die mit jeder Abfrage um 1 ns vorrückt: Eine Frist von `n` ns trifft damit die `n`-te
/// Prüfung, egal in welcher Phase.
struct StepClock(std::sync::atomic::AtomicU64);

/// Über der Laufzeit jeder Systemuhr, damit die Zeit beim Uhrenwechsel nicht rückwärts läuft.
const CLOCK_START: u64 = 1 << 60;

impl contextra_ports::Clock for StepClock {
    fn now_unix_nanos(&self) -> u64 {
        contextra_ports::SystemClock::new().now_unix_nanos()
    }
    fn monotonic_nanos(&self) -> u64 {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
    }
}

/// `B-45e`: Wo auch immer die Frist zuschlägt, die Antwort ist gültig, gekennzeichnet und
/// enthält nichts Verborgenes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn frist_liefert_in_jeder_phase_ein_gueltiges_teilergebnis() {
    let (_dir, _engine, col, name) = setup(2).await;
    for i in 0..70 {
        let acl: &[&str] = if i % 2 == 0 { &[] } else { &["geheim"] };
        col.insert(doc_write(&name, &format!("d{i}"), acl, false, "hallo welt"))
            .await
            .unwrap();
    }
    let mut query = text_query(10);
    query.filter = Some(FilterExpr::Not(Box::new(FilterExpr::Exists {
        field: "fehlt".to_string(),
        exists: true,
    })));
    let full = col.search(query.clone()).await.unwrap();
    assert_eq!(full.hits.len(), 10);
    assert!(!full.deadline_hit && !full.underfilled && full.degraded_signals.is_empty());

    let clock: Arc<dyn contextra_ports::Clock> =
        Arc::new(StepClock(std::sync::atomic::AtomicU64::new(CLOCK_START)));
    col.storage.set_clock(Arc::clone(&clock));
    let timer = contextra_ports::ManualTimer::new(Arc::clone(&clock));
    let full_keys: Vec<_> = full.hits.iter().map(|h| h.doc_key.clone()).collect();
    let mut phases = BTreeSet::new();
    let mut complete = false;
    for total in 0..200 {
        let budget = SearchBudget::new(clock.monotonic_nanos(), Duration::from_nanos(total));
        let r = col
            .search_within(query.clone(), &budget, &timer)
            .await
            .unwrap();
        assert_eq!(r.degraded, !r.degraded_signals.is_empty());
        assert_eq!(r.deadline_hit, r.degraded, "nur die Frist stört hier");
        assert_eq!(r.underfilled, r.deadline_hit && r.hits.len() < 10);
        for hit in &r.hits {
            let nr: u32 = std::str::from_utf8(&hit.doc_key.as_bytes()[1..])
                .unwrap()
                .parse()
                .unwrap();
            assert_eq!(nr % 2, 0, "Treffer ohne Leserecht nach {total} ns");
        }
        if r.degraded_signals.contains(&DegradedSignal::AdmissionQueue) {
            assert_eq!(r.seq, CommitSeq::ZERO);
        }
        if !r.deadline_hit {
            let keys: Vec<_> = r.hits.iter().map(|h| h.doc_key.clone()).collect();
            assert_eq!(keys, full_keys);
            complete = true;
        }
        phases.extend(r.degraded_signals);
    }
    assert!(complete, "auch eine lange Frist lief ab");
    assert_eq!(
        phases,
        BTreeSet::from([
            DegradedSignal::AdmissionQueue,
            DegradedSignal::Scope,
            DegradedSignal::Text,
            DegradedSignal::Hydration,
        ])
    );
}

/// `B-45e`: Das Warten auf einen Platz zählt in die Frist und belegt danach nichts.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn frist_endet_in_der_warteschlange() {
    let (_dir, _engine, col, _name) = setup(1).await;
    let manual = Arc::new(contextra_testkit::ManualClock::new(CLOCK_START));
    let clock: Arc<dyn contextra_ports::Clock> = manual.clone();
    col.storage.set_clock(Arc::clone(&clock));
    let timer = contextra_ports::ManualTimer::new(clock);
    let held = Arc::clone(&col.search_slots).acquire_owned().await.unwrap();

    let budget = SearchBudget::new(CLOCK_START, Duration::from_millis(20));
    let (c, t) = (col.clone(), timer.clone());
    let waiting = tokio::spawn(async move { c.search_within(text_query(3), &budget, &t).await });
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert!(!waiting.is_finished(), "vor der Frist zurückgekehrt");
    manual.advance(Duration::from_millis(20));
    timer.wake();
    let r = tokio::time::timeout(Duration::from_secs(5), waiting)
        .await
        .expect("Frist weckt die wartende Suche nicht")
        .unwrap()
        .unwrap();
    assert!(r.deadline_hit && r.underfilled && r.hits.is_empty());
    assert_eq!(r.seq, CommitSeq::ZERO);
    assert_eq!(
        r.degraded_signals,
        BTreeSet::from([DegradedSignal::AdmissionQueue])
    );
    drop(held);
    assert_eq!(col.search_slots.available_permits(), 1);
}

/// `B-45e`: Ein abgebrochenes Budget beendet auch `recall`, ohne „nichts vorhanden“ zu melden.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn recall_meldet_die_frist() {
    let (_dir, _engine, col, name) = setup(2).await;
    col.insert(doc_write(&name, "d", &[], false, "hallo welt"))
        .await
        .unwrap();
    let clock = col.storage.clock();
    let budget = SearchBudget::new(clock.monotonic_nanos(), Duration::from_secs(3_600));
    let timer = contextra_ports::ManualTimer::new(clock);
    let opts = RecallOptions::default;
    let full = col
        .recall_within(text_query(3), opts(), &budget, &timer)
        .await
        .unwrap();
    assert!(!full.deadline_hit && full.evidence.len() == 1);

    budget
        .cancel
        .store(true, std::sync::atomic::Ordering::Release);
    let cut = col
        .recall_within(text_query(3), opts(), &budget, &timer)
        .await
        .unwrap();
    assert!(cut.deadline_hit && cut.degraded && cut.evidence.is_empty());
}

/// `B-45e`: Hybridsuchen lassen immer einen Platz für Suchen mit einem Signal.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn hybridsuchen_verdraengen_textsuchen_nicht() {
    let (_dir, engine, _col, _name) = setup(2).await;
    let name = CollectionName::try_new("hybrid").unwrap();
    let col = engine
        .create_collection(TenantId::SYSTEM, name.clone(), 2, b"fp")
        .await
        .unwrap();
    let mut doc = doc_write(&name, "d", &[], false, "hallo welt");
    doc.embedding_fingerprint = b"fp".to_vec();
    doc.chunks[0].vector = Some(vec![1.0, 0.0]);
    col.insert(doc).await.unwrap();
    let hybrid = || {
        let mut q = text_query(3);
        q.vector = Some(vec![1.0, 0.0]);
        q
    };

    // Eine laufende Hybridsuche.
    let running = col.acquire_search_slots(true).await.unwrap();
    let c = col.clone();
    let q = hybrid();
    let second = tokio::spawn(async move { c.search(q).await });
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert!(!second.is_finished(), "zweite Hybridsuche läuft mit");
    let text = tokio::time::timeout(Duration::from_secs(5), col.search(text_query(3)))
        .await
        .expect("Textsuche wartet auf eine Hybridsuche")
        .unwrap();
    assert_eq!(text.hits.len(), 1);
    drop(running);
    assert_eq!(second.await.unwrap().unwrap().hits.len(), 1);
}

/// Jeder Leseweg mit `Principal`, mit dem Fehler, den er liefert. Ein neuer Leseweg gehört
/// hier hinein.
async fn readers(
    col: &CollectionHandle,
    principal: &Principal,
) -> Vec<(&'static str, Option<ContextraError>)> {
    let key = DocKey::try_new(b"d".to_vec()).unwrap();
    let opts = ScopeOpts::default;
    let time = crate::TimeScope::default();
    let path = crate::PathQuery::default();
    let starts = BTreeSet::from(["x".to_string()]);
    vec![
        ("get", col.get(&key, principal, opts()).await.err()),
        ("explain", col.explain(&key, principal, opts()).err()),
        ("sources", col.sources(principal).err()),
        (
            "documents_without_vector",
            col.documents_without_vector(principal).err(),
        ),
        (
            "relations_of",
            col.relations_of("x", principal, opts(), &time).err(),
        ),
        (
            "find_paths",
            col.find_paths(&starts, &path, principal, opts(), &time)
                .err(),
        ),
    ]
}

/// `B-736`: Fremder Mandant, abgelaufener Pin und Sicherheitsindex im Aufbau beenden jeden
/// Leseweg.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn jeder_leseweg_prueft_mandant_pin_und_sicherheitsindex() {
    let (_dir, _engine, col, name) = setup(1).await;
    col.insert(doc_write(&name, "d", &[], false, "hallo welt"))
        .await
        .unwrap();
    let own = Principal::for_tenant(TenantId::SYSTEM);
    for (reader, err) in readers(&col, &own).await {
        assert!(err.is_none(), "{reader}: {err:?}");
    }

    let foreign = Principal::for_tenant(TenantId::try_new(7).unwrap());
    for (reader, err) in readers(&col, &foreign).await {
        assert!(
            matches!(err, Some(ContextraError::NotFound(_))),
            "{reader}: {err:?}"
        );
    }

    let view = col.applier.view(col.tenant, col.col).unwrap();
    view.set_security_index_ready(false);
    for (reader, err) in readers(&col, &own).await {
        assert!(
            matches!(err, Some(ContextraError::Overloaded { .. })),
            "{reader}: {err:?}"
        );
    }
    view.set_security_index_ready(true);

    // Der Pin verfällt zwischen seiner Entnahme und dem Bau des Scopes. Der Haltepunkt gilt
    // nur einmal, daher vor jedem Leseweg neu.
    let registry = Arc::clone(&col.storage.snapshot_registry);
    let expire_next_pin = move || {
        let registry = Arc::clone(&registry);
        super::pin_view_hook::set(move || {
            let max_age = contextra_store::txn::ReapPolicy {
                max_pin_age: Duration::ZERO,
                max_guard_age: Some(Duration::ZERO),
            };
            registry.reap_expired(max_age, u64::MAX);
        });
    };
    let key = DocKey::try_new(b"d".to_vec()).unwrap();
    let time = crate::TimeScope::default();
    expire_next_pin();
    let got = col.get(&key, &own, ScopeOpts::default()).await;
    assert!(
        matches!(got, Err(ContextraError::SnapshotExpired { .. })),
        "{got:?}"
    );
    expire_next_pin();
    let got = col.sources(&own);
    assert!(
        matches!(got, Err(ContextraError::SnapshotExpired { .. })),
        "{got:?}"
    );
    expire_next_pin();
    let got = col.relations_of("x", &own, ScopeOpts::default(), &time);
    assert!(
        matches!(got, Err(ContextraError::SnapshotExpired { .. })),
        "{got:?}"
    );
}

/// `DR2-10`: Ein ungepinnter Vorgänger belegt keinen Platz.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ungepinnter_vorgaenger_blockiert_keinen_cutover() {
    let (_dir, _engine, col, name) = setup(1).await;
    col.insert(doc_write(&name, "d", &[], false, "hallo welt"))
        .await
        .unwrap();
    let slot = col.scope_view_slot();
    let mut held = Vec::new();
    for _ in 1..MAX_PINNED_GENERATIONS {
        let pin = col.storage.pin_current();
        assert!(col.compact_now().await.unwrap());
        let Ok(snapshot) = ViewSlotCell::try_acquire(&slot, pin) else {
            panic!("Vorgänger-Generation nicht mehr vorgehalten");
        };
        held.push(snapshot);
    }
    // Hinterlässt neben den gepinnten einen ungepinnten Vorgänger.
    assert!(col.compact_now().await.unwrap());
    assert!(col.compact_now().await.unwrap());
}

/// `B-738` (4): Unter `FailFast` ist auch der Fristablauf im Scope ein Fehler.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn failfast_meldet_jeden_fristablauf() {
    let (_dir, _engine, col, name) = setup(2).await;
    col.insert(doc_write(&name, "d", &[], false, "hallo welt"))
        .await
        .unwrap();
    let clock: Arc<dyn contextra_ports::Clock> =
        Arc::new(StepClock(std::sync::atomic::AtomicU64::new(CLOCK_START)));
    col.storage.set_clock(Arc::clone(&clock));
    let timer = contextra_ports::ManualTimer::new(Arc::clone(&clock));
    let mut query = text_query(10);
    query.degrade_policy = crate::search::signals::DegradePolicy::FailFast;
    let (mut failed, mut complete) = (0, false);
    for total in 0..200 {
        let budget = SearchBudget::new(clock.monotonic_nanos(), Duration::from_nanos(total));
        match col.search_within(query.clone(), &budget, &timer).await {
            Ok(response) => {
                assert!(!response.deadline_hit, "nach {total} ns");
                complete = true;
            }
            Err(_) => failed += 1,
        }
    }
    assert!(complete && failed > 0);
}

/// `DR2-07`: Der Leser liefert je Slot den gespeicherten Vektor. Ein fehlender Vektor und eine
/// falsche Dimension sind Fehler, ein vom Löschgate gesperrter Slot ist `None`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rescore_liest_vektoren_aus_dem_store() {
    use contextra_vector::RescoreReader;

    let (_dir, engine, _, _) = setup(2).await;
    let name = CollectionName::try_new("vektoren").unwrap();
    let col = engine
        .create_collection(TenantId::SYSTEM, name.clone(), 2, &[])
        .await
        .unwrap();
    let mut write = doc_write(&name, "d", &[], false, "hallo welt");
    for chunk in &mut write.chunks {
        chunk.vector = Some(vec![0.25, -1.5]);
    }
    col.insert(write).await.unwrap();
    let batch = col.storage.open_batch_reader(u64::MAX).await;
    let gate = crate::erasure::ErasureGate::default();
    let reader = |dim| crate::search::rescore::StoreRescoreReader {
        batch: &batch,
        gate: &gate,
        tenant: col.tenant,
        col: col.col,
        gen: col.current_gen(),
        dim,
        cause: parking_lot::Mutex::new(None),
    };
    let mut out = vec![None; 7];
    reader(2)
        .read_vectors_batch(&[ChunkSlot(0)], &mut out)
        .unwrap();
    assert_eq!(out, vec![Some(vec![0.25, -1.5])]);

    for (dim, slot, want) in [(2, 99, "fehlt"), (3, 0, "Dimension")] {
        let failing = reader(dim);
        assert!(failing
            .read_vectors_batch(&[ChunkSlot(slot)], &mut out)
            .is_err());
        let cause = failing.cause.lock().take();
        assert!(
            matches!(&cause, Some(ContextraError::Storage(reason)) if reason.contains(want)),
            "{cause:?}"
        );
    }

    gate.block_slots(col.tenant, col.col, col.current_gen(), &[ChunkSlot(99)]);
    reader(2)
        .read_vectors_batch(&[ChunkSlot(0), ChunkSlot(99)], &mut out)
        .unwrap();
    assert_eq!(out, vec![Some(vec![0.25, -1.5]), None]);
}

/// `DR2-07`: Ohne Rohvektoren im RAM entscheidet der Suchpfad nach den Vektoren des Stores.
/// Die Codes im Index werden vertauscht; nur wer nachliest, findet das richtige Dokument.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn suche_ohne_rohvektoren_bewertet_aus_dem_store_nach() {
    let (_dir, engine, _, _) = setup(2).await;
    let name = CollectionName::try_new("vektoren").unwrap();
    let col = engine
        .create_collection(TenantId::SYSTEM, name.clone(), 2, &[])
        .await
        .unwrap();
    let view = col.applier.view(col.tenant, col.col).unwrap();
    view.state.write().vectors = crate::apply::views::VectorState::sq8_only();
    for (key, vector) in [("daneben", [1.0, 0.0]), ("treffer", [0.0, 1.0])] {
        let mut write = doc_write(&name, key, &[], false, key);
        for chunk in &mut write.chunks {
            chunk.vector = Some(vector.to_vec());
        }
        col.insert(write).await.unwrap();
    }
    {
        let mut state = view.state.write();
        state.vectors.put(ChunkSlot(0), &[0.0, 1.0]).unwrap();
        state.vectors.put(ChunkSlot(1), &[1.0, 0.0]).unwrap();
    }
    let mut query = SearchQuery::new(TenantId::SYSTEM, 1);
    query.vector = Some(vec![0.0, 1.0]);
    let found = col.search(query).await.unwrap();
    let expected = DocKey::try_new(b"treffer".to_vec()).unwrap();
    assert_eq!(found.hits[0].doc_key, expected);
}

/// Uhr, die die erste Fristprüfung des Rechenauftrags anhält, bis der Test sie freigibt.
struct GateClock {
    reached: mpsc::Sender<()>,
    release: parking_lot::Mutex<mpsc::Receiver<()>>,
    armed: std::sync::atomic::AtomicBool,
}

impl contextra_ports::Clock for GateClock {
    fn now_unix_nanos(&self) -> u64 {
        contextra_ports::SystemClock::new().now_unix_nanos()
    }
    fn monotonic_nanos(&self) -> u64 {
        if rayon::current_thread_index().is_some()
            && self.armed.swap(false, std::sync::atomic::Ordering::SeqCst)
        {
            self.reached.send(()).unwrap();
            self.release.lock().recv().unwrap();
        }
        CLOCK_START
    }
}

/// `B-748`: Leser und Scope haben denselben Stand. Ein Upsert, während der Suchauftrag läuft,
/// liefert keinen Slot, dessen Vektor der Leser nicht kennt.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn paralleler_upsert_liegt_nicht_hinter_dem_leser() {
    let (_dir, engine, _, _) = setup(2).await;
    let name = CollectionName::try_new("vektoren").unwrap();
    let col = engine
        .create_collection(TenantId::SYSTEM, name.clone(), 2, &[])
        .await
        .unwrap();
    let view = col.applier.view(col.tenant, col.col).unwrap();
    view.state.write().vectors = crate::apply::views::VectorState::sq8_only();
    let write = |key: &str| {
        let mut write = doc_write(&name, key, &[], false, key);
        for chunk in &mut write.chunks {
            chunk.vector = Some(vec![0.0, 1.0]);
        }
        write
    };
    col.insert(write("vorher")).await.unwrap();

    let (reached_tx, reached) = mpsc::channel();
    let (release, release_rx) = mpsc::channel();
    let clock: Arc<dyn contextra_ports::Clock> = Arc::new(GateClock {
        reached: reached_tx,
        release: parking_lot::Mutex::new(release_rx),
        armed: std::sync::atomic::AtomicBool::new(true),
    });
    col.storage.set_clock(Arc::clone(&clock));
    let searching = {
        let col = col.clone();
        tokio::spawn(async move {
            let timer = contextra_ports::ManualTimer::new(Arc::clone(&clock));
            let budget = SearchBudget::new(CLOCK_START, Duration::from_secs(3600));
            let mut query = SearchQuery::new(TenantId::SYSTEM, 5);
            query.vector = Some(vec![0.0, 1.0]);
            col.search_within(query, &budget, &timer).await
        })
    };
    tokio::task::spawn_blocking(move || reached.recv().unwrap())
        .await
        .unwrap();
    col.insert(write("danach")).await.unwrap();
    release.send(()).unwrap();

    let found = searching.await.unwrap().unwrap();
    let docs: Vec<_> = found.hits.iter().map(|h| h.doc_key.clone()).collect();
    assert_eq!(docs, vec![DocKey::try_new(b"vorher".to_vec()).unwrap()]);
}

/// `B-717`: Ein Slot mit Vektor im Index, aber ohne Vektor im Store, ist ein Fehler. Liefert der
/// Leser dafür still `None`, behielte der Treffer seine Schätzdistanz.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fehlender_vektor_im_store_ist_ein_fehler() {
    let (_dir, engine, _, _) = setup(2).await;
    let name = CollectionName::try_new("vektoren").unwrap();
    let col = engine
        .create_collection(TenantId::SYSTEM, name.clone(), 2, &[])
        .await
        .unwrap();
    let view = col.applier.view(col.tenant, col.col).unwrap();
    view.state.write().vectors = crate::apply::views::VectorState::sq8_only();
    col.insert(doc_write(&name, "ohne", &[], false, "hallo"))
        .await
        .unwrap();
    {
        let mut state = view.state.write();
        state.vectors.put(ChunkSlot(0), &[0.0, 1.0]).unwrap();
        state.has_vector.insert(0);
    }
    let mut query = SearchQuery::new(TenantId::SYSTEM, 1);
    query.vector = Some(vec![0.0, 1.0]);
    let result = col.search(query).await;
    assert!(
        matches!(&result, Err(ContextraError::Storage(reason)) if reason.contains("fehlt")),
        "{result:?}"
    );
}
