#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Fassadentests für `KeyProvider` und `Contextra::change_passphrase` (`B-49c`, `D-191`).

use std::sync::Arc;

use contextra::{PassphraseProvider, SameDevicePolicy};

#[tokio::test]
async fn builder_key_provider_und_change_passphrase() {
    let dir = tempfile::tempdir().unwrap();
    let p1 = Arc::new(PassphraseProvider::new(
        "erste-passphrase-mindestens-32-zeichen",
    ));
    let db = contextra::builder(dir.path())
        .with_key_provider(p1.clone(), SameDevicePolicy::Allow)
        .build()
        .await
        .unwrap();

    let p2 = PassphraseProvider::new("zweite-passphrase-mindestens-32-zeichen");
    db.change_passphrase(p1.as_ref(), &p2).await.unwrap();
    db.close().await.unwrap();

    // Mit alter Passphrase scheitert das Öffnen; mit neuer gelingt es.
    assert!(contextra::builder(dir.path())
        .with_key_provider(p1, SameDevicePolicy::Allow)
        .build()
        .await
        .is_err());

    let p2_arc = Arc::new(p2);
    let reopened = contextra::builder(dir.path())
        .with_key_provider(p2_arc, SameDevicePolicy::Allow)
        .build()
        .await
        .unwrap();
    reopened.close().await.unwrap();
}
