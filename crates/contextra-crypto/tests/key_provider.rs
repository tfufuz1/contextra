#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Integrationstests für `KeyProvider` (`D-191`, `B-49a`).

use std::fs;
use std::path::Path;

use contextra_crypto::{
    CallbackKeyProvider, CredentialFileProvider, KdfParams, KeyManager, KeyProvider,
    KeyResolveContext, KeysHeader, PassphraseProvider, SameDevicePolicy, SecretString,
};
use contextra_types::ContextraError;

const VALID_SECRET: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn create_secret_file(dir: &Path, name: &str, content: &[u8], mode: u32) -> std::path::PathBuf {
    let path = dir.join(name);
    fs::write(&path, content).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
    }
    let _ = mode;
    path
}

#[test]
fn passphrase_und_credential_file_liefern_gleichen_schluessel() {
    let data_dir = tempfile::tempdir().unwrap();
    let cred_dir = tempfile::tempdir().unwrap();
    let cred_path = create_secret_file(
        cred_dir.path(),
        "cred.txt",
        format!("{VALID_SECRET}\n").as_bytes(),
        0o600,
    );

    let ctx = KeyResolveContext {
        data_dir: data_dir.path(),
        same_device: SameDevicePolicy::Allow,
    };
    let pass_provider = PassphraseProvider::new(VALID_SECRET);
    let file_provider = CredentialFileProvider::new(&cred_path);

    let s_pass = pass_provider.secret(&ctx).unwrap();
    let s_file = file_provider.secret(&ctx).unwrap();

    // Gleiche Bytes: derselbe Salt erzeugt exakt denselben abgeleiteten Schlüssel.
    let hdr = KeysHeader {
        salt: vec![0x42; 16],
        params: KdfParams::DEFAULT,
    };
    let km_pass = KeyManager::open(s_pass, &hdr).unwrap();
    let km_file = KeyManager::open(s_file, &hdr).unwrap();
    let pt = b"geheime-daten-d191";
    let (ct, nonce) = km_pass.encrypt_auto_nonce(pt).unwrap();
    let dec = km_file.decrypt_auto_nonce(&ct, &nonce).unwrap();
    assert_eq!(dec, pt);
}

#[test]
fn callback_key_provider_liefert_geheimnis() {
    let data_dir = tempfile::tempdir().unwrap();
    let ctx = KeyResolveContext {
        data_dir: data_dir.path(),
        same_device: SameDevicePolicy::Reject,
    };
    let cb = CallbackKeyProvider::new(|| Ok(SecretString::new(VALID_SECRET.to_owned())));
    let s = cb.secret(&ctx).unwrap();
    let hdr = KeysHeader {
        salt: vec![0x24; 16],
        params: KdfParams::DEFAULT,
    };
    let km = KeyManager::open(s, &hdr).unwrap();
    let (ct, nonce) = km.encrypt_auto_nonce(b"abc").unwrap();
    let s2 = cb.secret(&ctx).unwrap();
    assert_eq!(
        KeyManager::open(s2, &hdr)
            .unwrap()
            .decrypt_auto_nonce(&ct, &nonce)
            .unwrap(),
        b"abc"
    );
}

#[cfg(unix)]
#[test]
fn credential_file_lehnt_zu_offene_rechte_ab() {
    let data_dir = tempfile::tempdir().unwrap();
    let cred_dir = tempfile::tempdir().unwrap();
    let cred_path = create_secret_file(cred_dir.path(), "open.txt", VALID_SECRET.as_bytes(), 0o644);

    let ctx = KeyResolveContext {
        data_dir: data_dir.path(),
        same_device: SameDevicePolicy::Allow,
    };
    let err = CredentialFileProvider::new(&cred_path)
        .secret(&ctx)
        .unwrap_err();
    assert!(matches!(err, ContextraError::PolicyViolation(_)), "{err:?}");
}

#[cfg(unix)]
#[test]
fn credential_file_lehnt_nicht_regulaere_datei_ab() {
    let data_dir = tempfile::tempdir().unwrap();
    let cred_dir = tempfile::tempdir().unwrap();
    let sub = cred_dir.path().join("kein_file");
    fs::create_dir(&sub).unwrap();

    let ctx = KeyResolveContext {
        data_dir: data_dir.path(),
        same_device: SameDevicePolicy::Allow,
    };
    let err = CredentialFileProvider::new(&sub).secret(&ctx).unwrap_err();
    assert!(matches!(err, ContextraError::PolicyViolation(_)), "{err:?}");
}

#[cfg(unix)]
#[test]
fn credential_file_lehnt_pfad_innerhalb_data_dir_ab() {
    let data_dir = tempfile::tempdir().unwrap();
    let cred_path = create_secret_file(
        data_dir.path(),
        "inside.cred",
        VALID_SECRET.as_bytes(),
        0o600,
    );

    let ctx = KeyResolveContext {
        data_dir: data_dir.path(),
        same_device: SameDevicePolicy::Allow,
    };
    let err = CredentialFileProvider::new(&cred_path)
        .secret(&ctx)
        .unwrap_err();
    assert!(matches!(err, ContextraError::PolicyViolation(_)), "{err:?}");
}

#[cfg(unix)]
#[test]
fn credential_file_lehnt_gleiches_geraet_bei_reject_ab() {
    // Zwei Tempdirs in /tmp liegen auf demselben Dateisystem (dev == dev).
    let data_dir = tempfile::tempdir().unwrap();
    let cred_dir = tempfile::tempdir().unwrap();
    let cred_path = create_secret_file(
        cred_dir.path(),
        "same_dev.cred",
        VALID_SECRET.as_bytes(),
        0o600,
    );

    let ctx = KeyResolveContext {
        data_dir: data_dir.path(),
        same_device: SameDevicePolicy::Reject,
    };
    let err = CredentialFileProvider::new(&cred_path)
        .secret(&ctx)
        .unwrap_err();
    assert!(matches!(err, ContextraError::PolicyViolation(_)), "{err:?}");
}

#[cfg(unix)]
#[test]
fn credential_file_lehnt_datei_ueber_4_kib_ab() {
    let data_dir = tempfile::tempdir().unwrap();
    let cred_dir = tempfile::tempdir().unwrap();
    let big = vec![b'a'; 4097];
    let cred_path = create_secret_file(cred_dir.path(), "big.cred", &big, 0o600);

    let ctx = KeyResolveContext {
        data_dir: data_dir.path(),
        same_device: SameDevicePolicy::Allow,
    };
    let err = CredentialFileProvider::new(&cred_path)
        .secret(&ctx)
        .unwrap_err();
    assert!(matches!(err, ContextraError::InvalidInput(_)), "{err:?}");
}

#[cfg(unix)]
#[test]
fn credential_file_lehnt_zu_kurzes_geheimnis_ab() {
    let data_dir = tempfile::tempdir().unwrap();
    let cred_dir = tempfile::tempdir().unwrap();
    let cred_path = create_secret_file(
        cred_dir.path(),
        "short.cred",
        b"nur-31-bytes-kurz-secret-123456",
        0o600,
    );

    let ctx = KeyResolveContext {
        data_dir: data_dir.path(),
        same_device: SameDevicePolicy::Allow,
    };
    let err = CredentialFileProvider::new(&cred_path)
        .secret(&ctx)
        .unwrap_err();
    assert!(matches!(err, ContextraError::InvalidInput(_)), "{err:?}");
}

#[cfg(not(unix))]
#[test]
fn credential_file_meldet_capability_unsupported_ausserhalb_unix() {
    let data_dir = tempfile::tempdir().unwrap();
    let ctx = KeyResolveContext {
        data_dir: data_dir.path(),
        same_device: SameDevicePolicy::Allow,
    };
    let err = CredentialFileProvider::new("unused.cred")
        .secret(&ctx)
        .unwrap_err();
    assert!(
        matches!(err, ContextraError::CapabilityUnsupported(_)),
        "{err:?}"
    );
}
