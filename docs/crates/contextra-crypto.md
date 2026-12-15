# Crate `contextra-crypto`

- Ring: Ring 0 · Reife: beta · Pfad: `crates/contextra-crypto`
- Items: 55 (struct 6, enum 1, union 0, trait 0, type 1, impl 10, fn 37)

## `crates/contextra-crypto/src/crypto.rs`

- L32 · pub · `pub fn hkdf_expand(prk: &[u8], info: &[u8], out: &mut [u8]) -> Result<()>`
- L41 · pub · `pub fn ledger_mac(key: &[u8], bytes: &[u8]) -> Result<[u8; 32]>`
### L57 · struct · `KdfParams` · pub
```rust
pub struct KdfParams {
    pub m_kib: u32,
    pub t_cost: u32,
    pub p_cost: u32,
}
```

### L66 · impl · `KdfParams`
```rust
impl KdfParams {
    pub fn validate(&self) -> Result<()>
    pub fn encode(&self) -> [u8; Self::ENCODED_LEN]
    pub fn decode(bytes: &[u8]) -> Result<Self>
}
```

- L138 · pub(crate) · `pub(crate) fn derive_argon2id_key( passphrase: &str, salt: &[u8], params: &KdfParams, ) -> Result<Zeroizing<[u8; 32]>>`
### L172 · struct · `SecretString` · pub
```rust
pub struct SecretString(Zeroizing<String>);
```

### L174 · impl · `SecretString`
```rust
impl SecretString {
    pub fn new(passphrase: String) -> Self
    pub(crate) fn expose(&self) -> &str
}
```

### L186 · impl · `std::fmt::Debug for SecretString`
```rust
impl std::fmt::Debug for SecretString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L196 · struct · `KeysHeader` · pub
```rust
pub struct KeysHeader {
    pub salt: Vec<u8>,
    pub params: KdfParams,
}
```

### L206 · struct · `KeyManager` · pub
```rust
pub struct KeyManager {
    key: Zeroizing<[u8; 32]>,
    cipher: Aes256GcmSiv,
    nonce_base: u128,
    nonce_counter: AtomicU64,
}
```

### L214 · impl · `std::fmt::Debug for KeyManager`
```rust
impl std::fmt::Debug for KeyManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L223 · impl · `KeyManager`
```rust
impl KeyManager {
    pub fn open(passphrase: SecretString, hdr: &KeysHeader) -> Result<Self>
    pub fn try_new(passphrase: &str, salt: &[u8]) -> Result<Self>
    fn try_new_argon2id(passphrase: &str, salt: &[u8], params: &KdfParams) -> Result<Self>
    pub(crate) fn from_key(key_raw: Zeroizing<[u8; 32]>) -> Result<Self>
    pub fn derive_file_key(&self, file_id: &[u8]) -> Result<Self>
    pub fn encrypt_auto_nonce(&self, data: &[u8]) -> Result<(Vec<u8>, [u8; 12])>
    pub fn decrypt_auto_nonce(&self, ciphertext: &[u8], nonce_bytes: &[u8; 12]) -> Result<Vec<u8>>
    pub fn encrypt_with_nonce_and_aad( &self, nonce_bytes: &[u8; 12], aad: &[u8], plaintext: &[u8], ) -> Result<(Vec<u8>, [u8; 16])>
    pub fn decrypt_with_nonce_and_aad( &self, nonce_bytes: &[u8; 12], aad: &[u8], ciphertext: &[u8], tag_bytes: &[u8; 16], ) -> Result<Vec<u8>>
}
```


## `crates/contextra-crypto/src/error.rs`

### L16 · type · `Result` · pub
```rust
pub type Result<T> = std::result::Result<T, CryptoError>;
```

### L21 · enum · `CryptoError` · pub
```rust
pub enum CryptoError {
    #[error("encryption failed: {0}")]
    Encryption(String),
    #[error("decryption failed: {0}")]
    Decryption(String),
    #[error("AEAD operation failed: {0}")]
    Aead(String),
    #[error("invalid nonce or key length: {0}")]
    InvalidLength(String),
    #[error("integrity check failed: authentication tag mismatch")]
    IntegrityViolation,
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("crypto error: {0}")]
    Crypto(String),
    #[error("WAL corruption detected at offset {offset}: {reason}")]
    WalCorruption {
        offset: u64,
        reason: String,
    },
    #[error("WAL truncation detected: tail HMAC mismatch")]
    WalTruncationDetected,
    #[error("storage or I/O error: {0}")]
    Storage(#[from] contextra_types::ContextraError),
}
```

### L58 · impl · `CryptoError`
```rust
impl CryptoError {
    pub fn wal_corruption(offset: u64, reason: impl Into<String>) -> Self
}
```

### L68 · impl · `From<CryptoError> for contextra_types::ContextraError`
```rust
impl From<CryptoError> for contextra_types::ContextraError {
    fn from(e: CryptoError) -> Self
}
```


## `crates/contextra-crypto/src/install.rs`

### L24 · struct · `InstallKey` · pub
```rust
pub struct InstallKey(Zeroizing<[u8; KEY_LEN]>);
```

### L26 · impl · `std::fmt::Debug for InstallKey`
```rust
impl std::fmt::Debug for InstallKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L32 · impl · `InstallKey`
```rust
impl InstallKey {
    pub fn load_or_create(vfs: &dyn Vfs, dir: &Path) -> Result<Self>
    pub fn marker(&self, text: &str) -> Result<[u8; 8]>
}
```


## `crates/contextra-crypto/src/keys_file.rs`

- L31 · privat · `fn unlock_failed() -> CryptoError`
- L35 · privat · `fn corrupt(what: &str) -> CryptoError`
### L39 · struct · `Parsed` · privat
```rust
struct Parsed {
    params: KdfParams,
    salt: [u8; SALT_LEN],
    nonce: [u8; NONCE_LEN],
    wrapped: [u8; WRAPPED_LEN],
}
```

- L46 · privat · `fn encode( params: &KdfParams, salt: &[u8; SALT_LEN], nonce: &[u8; NONCE_LEN], wrapped: &[u8], ) -> Vec<u8>`
- L67 · privat · `fn parse(bytes: &[u8]) -> Result<Parsed>`
- L107 · privat · `fn wrap(kek: &[u8; 32], aad: &[u8], nonce: &[u8; NONCE_LEN], dek: &[u8; 32]) -> Result<Vec<u8>>`
- L115 · privat · `fn unwrap_dek(kek: &[u8; 32], aad: &[u8], p: &Parsed) -> Result<Zeroizing<[u8; 32]>>`
- L132 · privat · `fn read_parsed(vfs: &dyn Vfs, path: &Path) -> Result<(Vec<u8>, Parsed)>`
- L145 · privat · `fn unwrap_with_passphrase( bytes: &[u8], parsed: &Parsed, passphrase: &SecretString, ) -> Result<Zeroizing<[u8; 32]>>`
- L155 · privat · `fn seal_file(dek: &[u8; 32], passphrase: &SecretString, params: &KdfParams) -> Result<Vec<u8>>`
### L168 · impl · `KeyManager`
```rust
impl KeyManager {
    pub fn create( vfs: &dyn Vfs, dir: &Path, passphrase: &SecretString, params: &KdfParams, ) -> Result<Self>
    pub fn unlock(vfs: &dyn Vfs, dir: &Path, passphrase: &SecretString) -> Result<Self>
    pub fn change_passphrase( vfs: &dyn Vfs, dir: &Path, old: &SecretString, new: SecretString, ) -> Result<()>
}
```


## `crates/contextra-crypto/src/zufall.rs`

- L14 · pub(crate) · `pub(crate) fn fuellen(buf: &mut [u8]) -> Result<()>`

