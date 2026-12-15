#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Integrationstests für `KeyProvider` und `Engine::change_passphrase` (`B-49b`, `D-191`).

use contextra_crypto::{PassphraseProvider, SameDevicePolicy};
use contextra_engine::{Engine, EngineConfig};
use contextra_types::ContextraError;

#[tokio::test]
async fn key_provider_und_change_passphrase_am_engine_pfad() {
    let dir = tempfile::tempdir().unwrap();
    let p1 = PassphraseProvider::new("erste-passphrase-mindestens-32-zeichen");
    let cfg = EngineConfig::at_path(dir.path())
        .with_key_provider(&p1, SameDevicePolicy::Allow)
        .unwrap();
    let engine = Engine::open(cfg).await.unwrap();

    let p2 = PassphraseProvider::new("zweite-passphrase-mindestens-32-zeichen");
    engine
        .change_passphrase(&p1, &p2, SameDevicePolicy::Allow)
        .await
        .unwrap();

    // Falsche alte Passphrase darf keys.hdr nicht verändern.
    let p_wrong = PassphraseProvider::new("falsche-passphrase-mindestens-32-zeichen");
    let err = engine
        .change_passphrase(&p_wrong, &p1, SameDevicePolicy::Allow)
        .await
        .unwrap_err();
    assert!(matches!(err, ContextraError::InvalidInput(_)), "{err:?}");

    engine.close().await.unwrap();

    // Mit der neuen Passphrase öffnet die Engine wieder; mit der alten nicht.
    let cfg_old = EngineConfig::at_path(dir.path())
        .with_key_provider(&p1, SameDevicePolicy::Allow)
        .unwrap();
    assert!(Engine::open(cfg_old).await.is_err());

    let cfg_new = EngineConfig::at_path(dir.path())
        .with_key_provider(&p2, SameDevicePolicy::Allow)
        .unwrap();
    let reopened = Engine::open(cfg_new).await.unwrap();
    reopened.close().await.unwrap();
}
