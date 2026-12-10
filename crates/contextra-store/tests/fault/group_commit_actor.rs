//! SB-18 / WPS-07: Group-Commit über den Aktorpfad (`submit_commit`).
//!
//! Ersetzt `group_commit_test.rs` und `wal_lifecycle_crash_point_matrix.rs`, die nur den
//! entfernten Altpfad (`put`/`commit`, `Wal`-Typ, HMAC-Kette) prüften (`D-118`).
//! Geprüfte Eigenschaft (`D-89`): `Committed` ist nach Neustart sichtbar, `Rejected`
//! nie; ein Fehler in einer Gruppe quittiert kein Mitglied als `Committed`.

use contextra_ports::{CommitOutcome, CommitRequest};
use contextra_store::wal::{Action, Latch, TxMatch};
use contextra_store::{LsmConfig, LsmStorage};
use contextra_types::{CollectionName, TenantId};
use std::ops::Bound;
use std::sync::Arc;

fn create(name: &str) -> CommitRequest {
    CommitRequest::CreateCollection {
        tenant: TenantId::SYSTEM,
        name: CollectionName::try_new(name.to_owned()).expect("name"),
    }
}

/// Liegt der Katalogeintrag der Collection nach dem Neustart vor?
async fn exists(store: &LsmStorage, name: &str) -> bool {
    let key = contextra_store::record::catalog_key(TenantId::SYSTEM, name);
    let hits = store
        .scan_bytes(Bound::Included(&key), Bound::Included(&key), Some(1))
        .await
        .expect("scan");
    !hits.is_empty()
}

#[tokio::test]
async fn parallel_commits_all_durable_after_reopen() {
    let dir = tempfile::tempdir().expect("tempdir");
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let store = Arc::new(LsmStorage::open(cfg.clone()).await.expect("open"));

    const N: usize = 200;
    let mut set = tokio::task::JoinSet::new();
    for i in 0..N {
        let s = Arc::clone(&store);
        set.spawn(async move { s.submit_commit(create(&format!("gc{i:04}"))).await });
    }
    while let Some(res) = set.join_next().await {
        let out = res.expect("join");
        assert!(matches!(out, CommitOutcome::Committed(_)), "{out:?}");
    }
    let seq = store.last_applied_seq();
    store.close().await.expect("close");
    drop(store);

    let reopened = LsmStorage::open(cfg).await.expect("reopen");
    assert_eq!(reopened.last_applied_seq(), seq, "Replay-Parität");
    for i in (0..N).step_by(17) {
        assert!(
            exists(&reopened, &format!("gc{i:04}")).await,
            "gc{i:04} fehlt"
        );
    }
    reopened.close().await.expect("close");
}

#[tokio::test]
async fn failed_group_append_outcomes_agree_with_restart() {
    let dir = tempfile::tempdir().expect("tempdir");
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let store = Arc::new(LsmStorage::open(cfg.clone()).await.expect("open"));
    assert!(matches!(
        store.submit_commit(create("base")).await,
        CommitOutcome::Committed(_)
    ));

    // Erster Append hält am Latch; die folgenden Anfragen stauen sich zu einer Gruppe,
    // deren Append (der zweite nach Scharfschalten) vor dem ersten Byte fehlschlägt.
    let latch = Latch::new();
    let _hold = store
        .faults()
        .arm(TxMatch::Nth(1), Action::Block(latch.clone()));
    let _fail = store
        .faults()
        .arm(TxMatch::Nth(2), Action::Fail(std::io::ErrorKind::Other));

    let first = {
        let s = Arc::clone(&store);
        tokio::spawn(async move { s.submit_commit(create("held")).await })
    };
    latch.entered().await;

    const N: usize = 10;
    let mut set = tokio::task::JoinSet::new();
    for i in 0..N {
        let s = Arc::clone(&store);
        set.spawn(async move {
            let name = format!("grp{i}");
            (name.clone(), s.submit_commit(create(&name)).await)
        });
    }
    // Gruppe bilden lassen; die Eigenschaft unten hängt nicht von der Gruppengröße ab.
    for _ in 0..64 {
        tokio::task::yield_now().await;
    }
    latch.release();

    let mut outcomes = vec![("held".to_owned(), first.await.expect("join"))];
    while let Some(res) = set.join_next().await {
        outcomes.push(res.expect("join"));
    }
    let failed = outcomes
        .iter()
        .filter(|(_, o)| !matches!(o, CommitOutcome::Committed(_)))
        .count();
    assert!(
        failed >= 1,
        "der fehlerhafte Append muss mindestens einen Commit treffen"
    );

    drop(store);
    let reopened = LsmStorage::open(cfg).await.expect("reopen nach Poison");
    assert!(exists(&reopened, "base").await, "base verloren");
    // `D-89`: `Committed` ⇒ dauerhaft, `Rejected` ⇒ nichts geschrieben,
    // `DurabilityOutcomeUnknown` ⇒ Replay entscheidet (beides zulässig).
    for (name, out) in &outcomes {
        let present = exists(&reopened, name).await;
        match out {
            CommitOutcome::Committed(_) => assert!(present, "{name}: quittiert, aber verloren"),
            CommitOutcome::Rejected(_) => assert!(!present, "{name}: abgewiesen, aber sichtbar"),
            CommitOutcome::DurabilityOutcomeUnknown { .. } => {}
        }
    }
    reopened.close().await.expect("close");
}

/// Ersatz für `wal_torn_write_fault_injection.rs`: Ein Torn Write im Aktorpfad
/// hinterlässt einen abgeschnittenen Frame; Open kürzt den Schwanz, frühere Commits
/// bleiben, der zerrissene Commit ist weder quittiert noch nach Neustart sichtbar.
#[tokio::test]
async fn torn_write_tail_is_cut_and_never_acked() {
    for bytes in [1usize, 7, 40] {
        let dir = tempfile::tempdir().expect("tempdir");
        let cfg = LsmConfig {
            path: dir.path().to_path_buf(),
            ..Default::default()
        };
        let store = LsmStorage::open(cfg.clone()).await.expect("open");
        assert!(matches!(
            store.submit_commit(create("before")).await,
            CommitOutcome::Committed(_)
        ));
        let _torn = store
            .faults()
            .arm(TxMatch::Any, Action::PartialWrite { bytes });
        let out = store.submit_commit(create("torn")).await;
        assert!(
            !matches!(out, CommitOutcome::Committed(_)),
            "Torn Write ({bytes} B) darf nicht quittiert werden: {out:?}"
        );
        drop(store);

        let reopened = LsmStorage::open(cfg).await.expect("reopen nach Torn Write");
        assert!(
            exists(&reopened, "before").await,
            "before verloren ({bytes} B)"
        );
        assert!(
            !exists(&reopened, "torn").await,
            "torn sichtbar ({bytes} B)"
        );
        reopened.close().await.expect("close");
    }
}
