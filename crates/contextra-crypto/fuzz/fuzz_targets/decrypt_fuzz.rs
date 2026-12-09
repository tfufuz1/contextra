//! Fuzz: Entschlüsselung beliebiger Bytes darf nie panicken, nur `Err` liefern.
#![no_main]

use contextra_crypto::KeyManager;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(km) = KeyManager::try_new("fuzz-passphrase-fuzz", b"fuzz-salt-123456") {
        let nonce = [0u8; 12];
        std::hint::black_box(km.decrypt_auto_nonce(data, &nonce));
        std::hint::black_box(km.decrypt_with_nonce_and_aad(&nonce, b"aad", data, &[0u8; 16]));
    }
});
