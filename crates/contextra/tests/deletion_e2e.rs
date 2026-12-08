// FILE-CONTEXT
// ZWECK: E2E-Löschtests (T-DEL-1 und Retire-vs-Purge) für Contextra Facade (Ring 4).
// INVARIANTEN: Nutzt ausschließlich bestehende öffentliche Schnittstellen.

//! # Integrationstest: `deletion_e2e`
//!
//! Prüft End-to-End-Löschanforderungen der Spezifikation (`D-34` Rev. 6):
//! - T-DEL-1 (`D-01`): Physische Abwesenheit der Canary-Bytes nach `erase(…, Purged)` bis `Sealed`/`Completed` bei Erhalt eines Zweitdokuments im selben Tenant.
//! - Norm D-01: `delete` ist Retire (Tombstone), keine physische Entfernung.

use contextra::{
    open_with_config, AwaitLevel, ContextraConfig, EraseOptions, EraseTarget, ErasureReason,
    ErasureState,
};
use contextra_types::{ContextraError, TenantId};
use serde_json::json;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tempfile::TempDir;

const CANARY: &str = "CANARY_SENSITIVE_DATA_987654321_E2E_DELETE_TEST";

fn test_config() -> ContextraConfig {
    ContextraConfig {
        dimension: 4,
        consolidation_enabled: false,
        ..Default::default()
    }
}

// ANCHOR[contextra:TEST-DE2-001]
/// Rekursiver Canary-Scanner: liefert jede Fundstelle als (Datei, Byte-Offset).
/// Lesefehler werden propagiert, damit ein nicht lesbarer Datenort nie als "sauber" gilt.
fn find_canary(dir: &Path, canary: &[u8]) -> std::io::Result<Vec<(PathBuf, usize)>> {
    let mut hits = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            hits.extend(find_canary(&path, canary)?);
        } else if path.is_file() {
            let content = fs::read(&path)?;
            hits.extend(
                content
                    .windows(canary.len())
                    .enumerate()
                    .filter(|(_, window)| *window == canary)
                    .map(|(offset, _)| (path.clone(), offset)),
            );
        }
    }
    Ok(hits)
}

// ANCHOR[contextra:TEST-DE2-002]
/// T-DEL-1 (D-01): Nach `erase(Document, Purged)` ist der Job `Sealed` und die
/// Canary-Bytes sind physisch in keiner Datei des Datenverzeichnisses auffindbar.
// Invariante: G3 gilt nur nach erase bis Sealed (SPEC §5.2 ADR A/F).
#[tokio::test]
async fn test_tdel_1_canary_bytes_erased_after_erase_purged() -> Result<(), Box<dyn Error>> {
    let tmp = TempDir::new()?;
    let tenant = TenantId::try_new(100)?;
    let db = open_with_config(tmp.path(), test_config()).await?;
    let col = db.collection_for_tenant("docs", tenant).await?;
    col.insert(
        "doc_canary_1",
        &[0.1, 0.2, 0.3, 0.4],
        Some(json!({ "secret": CANARY })),
    )
    .await?;
    col.insert(
        "doc_keep_2",
        &[0.9, 0.8, 0.7, 0.6],
        Some(json!({ "note": "sibling document remains intact" })),
    )
    .await?;
    db.flush().await?;

    // Gegenprobe: Ohne diesen Treffer wäre der Scanner blind und der Test wertlos.
    let before = find_canary(tmp.path(), CANARY.as_bytes())?;
    assert!(
        !before.is_empty(),
        "Canary liegt vor erase nicht auf der Platte"
    );

    let handle = tokio::time::timeout(
        Duration::from_secs(60),
        db.erase(
            EraseTarget::Document {
                tenant,
                collection: "docs".into(),
                key: "doc_canary_1".into(),
            },
            EraseOptions {
                reason: ErasureReason::OperatorAction,
                await_level: AwaitLevel::Purged,
                policy: None,
            },
        ),
    )
    .await??;
    assert!(handle.reached.gated, "G1 muss erreicht sein");
    let status = db.erase_status(handle.id).await?;
    assert!(
        matches!(status.state, ErasureState::Sealed | ErasureState::Completed),
        "{status:#?}"
    );
    assert!(col.get("doc_canary_1").await?.is_none());
    assert!(
        col.get("doc_keep_2").await?.is_some(),
        "Zweitdokument im selben Tenant darf durch erase von doc_canary_1 nicht betroffen sein"
    );
    drop(col);
    db.close().await?;

    let hits = find_canary(tmp.path(), CANARY.as_bytes())?;
    assert!(hits.is_empty(), "Canary nach Sealed gefunden: {hits:#?}");
    Ok(())
}

// ANCHOR[contextra:TEST-DE2-004]
/// D-01: `delete` ist Retire (Tombstone). Der Schlüssel ist danach nicht lesbar;
/// physische Entfernung wird ausdrücklich NICHT zugesagt. Canary-Bytes dürfen
/// weiter auf der Platte liegen, deshalb gibt es hier bewusst keine Assertion darüber.
#[tokio::test]
async fn test_delete_is_retire_not_purge() -> Result<(), Box<dyn Error>> {
    let tmp = TempDir::new()?;
    {
        let db = open_with_config(tmp.path(), test_config()).await?;
        db.insert(
            "doc_canary_1",
            &[0.1, 0.2, 0.3, 0.4],
            Some(json!({ "secret": CANARY })),
        )
        .await?;
        db.flush().await?;
        assert!(db.get("doc_canary_1").await?.is_some());

        db.delete("doc_canary_1").await?;
        db.flush().await?;
        assert!(db.get("doc_canary_1").await?.is_none());
        db.close().await?;
    }

    // Auch nach Neustart bleibt der Tombstone wirksam.
    let db = open_with_config(tmp.path(), test_config()).await?;
    assert!(db.get("doc_canary_1").await?.is_none());
    db.close().await?;
    Ok(())
}

/// `T-QUAR-1` (`D-91`, Rev. 11 `V0` Rot-Test): Liegt eine unmanifestierte/quarantänisierte
/// SST mit Kanarienwort unter `quarantine/`, darf `erase(..., Purged)` nicht still
/// `Sealed`/`Completed` melden, solange die Kanarien-Bytes dort liegen.
#[tokio::test]
async fn v0_red_t_quar_1_quarantine_blocks_erase_until_discarded() -> Result<(), Box<dyn Error>> {
    let tmp = TempDir::new()?;
    let tenant = TenantId::try_new(100)?;
    let mut cfg = test_config();
    cfg.erasure.coalesce_window = Duration::from_millis(25);
    cfg.erasure.recheck_interval = Duration::from_millis(25);

    {
        let db = open_with_config(tmp.path(), cfg.clone()).await?;
        let col = db.collection_for_tenant("docs", tenant).await?;
        col.insert(
            "doc_quarantine_canary",
            &[0.1, 0.2, 0.3, 0.4],
            Some(json!({ "secret": CANARY })),
        )
        .await?;
        db.flush().await?;
        drop(col);
        db.close().await?;
    }

    // Simuliere eine unmanifestierte SSTable in `quarantine/` mit Kanarien-Bytes (`D-91`).
    let quarantine_dir = tmp.path().join("quarantine");
    fs::create_dir_all(&quarantine_dir)?;
    let orphan = quarantine_dir.join("orphan_canary.sst");
    fs::write(&orphan, CANARY.as_bytes())?;

    let handle_id = {
        let db = open_with_config(tmp.path(), cfg.clone()).await?;
        let _col = db.collection_for_tenant("docs", tenant).await?;
        let handle = db
            .erase(
                EraseTarget::Document {
                    tenant,
                    collection: "docs".into(),
                    key: "doc_quarantine_canary".into(),
                },
                EraseOptions {
                    reason: ErasureReason::OperatorAction,
                    await_level: AwaitLevel::Gated,
                    policy: None,
                },
            )
            .await?;

        // Warte mehrere Driver-Recheck-Zyklen: solange quarantine/ nicht geleert ist,
        // darf erase NICHT auf Sealed/Completed wechseln (`D-91`, `T-QUAR-1`).
        tokio::time::sleep(Duration::from_millis(250)).await;
        let status = db.erase_status(handle.id).await?;
        assert!(
            !matches!(status.state, ErasureState::Sealed | ErasureState::Completed),
            "T-QUAR-1 (D-91): erase must not seal/complete while quarantine/ holds files: {:?}",
            status.state
        );
        assert!(
            !find_canary(&quarantine_dir, CANARY.as_bytes())?.is_empty(),
            "quarantine file must still exist prior to discard"
        );
        db.close().await?;
        handle.id
    };

    // Quarantäne explizit verwerfen; beim erneuten Öffnen schließt der Treiber auf Sealed/Completed ab.
    fs::remove_file(&orphan)?;
    let db = open_with_config(tmp.path(), cfg).await?;
    let _col = db.collection_for_tenant("docs", tenant).await?;
    let mut completed = false;
    for _ in 0..80 {
        let st = db.erase_status(handle_id).await?;
        if matches!(st.state, ErasureState::Sealed | ErasureState::Completed) {
            completed = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(
        completed,
        "T-QUAR-1: erase must finish once quarantine blocker is discarded"
    );
    db.close().await?;

    let hits = find_canary(tmp.path(), CANARY.as_bytes())?;
    assert!(
        hits.is_empty(),
        "Canary bytes must be completely absent after discard + completion: {hits:#?}"
    );
    Ok(())
}
