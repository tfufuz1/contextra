//! # Eigenständiges Baukasten-Beispiel für `contextra-crypto`
//!
//! Dieses Beispiel demonstriert die vollständig autarke Nutzung von `contextra-crypto`
//! ohne Abhängigkeit zu höheren Contextra-Ringen:
//! 1. Deterministische Nonce-basierte AEAD-Verschlüsselung (AES-256-GCM-SIV).
//! 2. Ableitung dateispezifischer Teilschlüssel (HKDF-Expand).

use contextra_crypto::KeyManager;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== contextra-crypto Standalone Building Block Demo ===");

    // 1. Initialisierung des KeyManagers und AEAD-Verschlüsselung
    let passphrase = "correct-horse-battery-staple-secure-passphrase";
    let km = KeyManager::try_new(passphrase, b"random_salt_1234")?;
    let plaintext = b"Autarker kryptographischer Baustein fuer lokale Vektoren und Dokumente";

    let (ciphertext, nonce) = km.encrypt_auto_nonce(plaintext)?;
    println!(
        "✓ Block verschlüsselt: {} Bytes Klartext -> {} Bytes Chiffretext (12-Byte Nonce)",
        plaintext.len(),
        ciphertext.len()
    );

    let decrypted = km.decrypt_auto_nonce(&ciphertext, &nonce)?;
    assert_eq!(plaintext, decrypted.as_slice());
    println!("✓ Entschlüsselung und Integritätsvalidierung verifiziert");

    // 3. Dateispezifische Schlüsselableitung zur Vermeidung von Nonce-Reuse
    let file_km = km.derive_file_key(b"segment_001.sst")?;
    let (file_ct, file_nonce) = file_km.encrypt_auto_nonce(b"SSTable Block 001 Payload")?;
    let file_pt = file_km.decrypt_auto_nonce(&file_ct, &file_nonce)?;
    assert_eq!(b"SSTable Block 001 Payload", file_pt.as_slice());
    println!("✓ Dateispezifischer Teilschlüssel isoliert und verifiziert");

    println!("=== Alle Baustein-Primitiven erfolgreich abgeschlossen ===");
    Ok(())
}
