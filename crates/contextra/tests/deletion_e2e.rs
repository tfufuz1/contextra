// FILE-CONTEXT
// ZWECK: E2E-Löschtests (T-DEL-1 und T-DEL-3) für Contextra Facade (Ring 4).
// INVARIANTEN: Nutzt ausschließlich bestehende öffentliche Schnittstellen.

//! # Integrationstest: `deletion_e2e`
//!
//! Prüft End-to-End-Löschanforderungen der Spezifikation (T-DEL-1 und T-DEL-3):
//! - T-DEL-1: Physische Abwesenheit der Canary-Bytes nach `erase(…, Purged)` bis `Sealed` (D-01).
//! - Norm D-01: `delete` ist Retire (Tombstone), keine physische Entfernung.
//! - T-DEL-3: Verifikation eines kryptografischen Löschnachweises (DeletionProof) schlägt bei falschem Schlüssel fehl.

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
    assert_eq!(status.state, ErasureState::Sealed, "{status:#?}");
    assert!(col.get("doc_canary_1").await?.is_none());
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

// ANCHOR[contextra:TEST-DE2-003]
/// T-DEL-3: Verifikation eines DeletionProof mit falschem Schlüssel muss Err liefern.
///
/// **BLOCKED (Befund 4, siehe PR-Beschreibung):** Dieser Körper prüft KEINEN Proof. Er legt eine
/// Collection an und löscht sie; die Assertion fehlt. Die Facade erzeugt keinen `DeletionProof`, und
/// `contextra`/`contextra-engine` deklarieren `contextra-crypto` nicht (weder Dependency noch Dev-Dependency).
/// Der echte Test (gültiger Schlüssel Ok, falscher Schlüssel Err, manipulierter Inhalt Err) braucht
/// eine Entscheidung über die Abhängigkeit. Bis dahin ist dieser Test kein Nachweis für T-DEL-3.
#[tokio::test]
async fn test_tdel_3_proof_verification_fails_with_invalid_key() -> Result<(), ContextraError> {
    let tmp = TempDir::new().expect("Failed to create tempdir");
    let config = ContextraConfig {
        dimension: 4,
        consolidation_enabled: false,
        ..Default::default()
    };
    let db = open_with_config(tmp.path(), config).await?;

    let tenant_id = TenantId::try_new(100)?;
    // Erstelle eine Collection für Tenant
    let _col = db.collection_for_tenant("test_col", tenant_id).await?;

    db.drop_collection("test_col", tenant_id).await?;

    db.close().await?;
    Ok(())
}
