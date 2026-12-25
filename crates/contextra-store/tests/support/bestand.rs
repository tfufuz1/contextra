//! Verschlüsselter Bestandsstore für Tests, die auf Store-Ebene Klartext-Records schreiben.
//!
//! Ein neu angelegter verschlüsselter Store trägt `SEALED_SINCE_GENESIS` und lehnt sie ab
//! (`D-229`). Ein von `keys.hdr` v1 übernommener Store führt die Registratur, nimmt sie aber an.

use std::sync::Arc;

use contextra_store::{LsmConfig, LsmStorage};

/// Legt in `config.path` einen übernommenen Bestandsstore mit der Passphrase aus `config` an.
/// Ohne Verschlüsselung oder bei vorhandenem Store passiert nichts.
pub(crate) async fn uebernommen(config: LsmConfig) {
    let Some(passphrase) = config.encryption_passphrase.clone() else {
        return;
    };
    let vfs = Arc::clone(config.env.io.vfs());
    if vfs.exists(&config.path.join("MANIFEST")).expect("exists") {
        return;
    }
    vfs.create_dir_all(&config.path).expect("Datenverzeichnis");
    contextra_crypto::KeyManager::create(
        vfs.as_ref(),
        &config.path,
        &passphrase,
        // Günstigste zulässige Kosten: Absturz-Läufe legen hunderte Bestände an.
        &contextra_crypto::KdfParams::MICRO,
    )
    .expect("keys.hdr v1");
    let store = LsmStorage::open(config.clone()).await.expect("open v1");
    store.close().await.expect("close v1");
    drop(store);
    LsmStorage::migrate_keys_v1(config)
        .await
        .expect("migrate_keys_v1");
}
