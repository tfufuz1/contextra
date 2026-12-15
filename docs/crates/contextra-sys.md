# Crate `contextra-sys`

- Ring: Ring 0 · Reife: beta · Pfad: `crates/contextra-sys`
- Items: 163 (struct 15, enum 6, union 0, trait 1, type 3, impl 25, fn 113)

## `crates/contextra-sys/src/acl_win32.rs`

- L60 · pub · `pub fn set_restrictive_file_acl(path: &Path) -> std::io::Result<()>`
- L83 · pub · `pub fn verify_file_acl_owner_only(path: &Path) -> std::io::Result<()>`
### L115 · struct · `TokenGuard` · privat
```rust
struct TokenGuard(windows_sys::Win32::Foundation::HANDLE);
```

### L118 · impl · `Drop for TokenGuard`
```rust
impl Drop for TokenGuard {
    fn drop(&mut self)
}
```

- L141 · privat · `fn get_process_owner_sid_buffer() -> std::io::Result<(TokenGuard, Vec<u64>)>`
- L197 · pub · `pub fn set_restrictive_file_acl(path: &Path) -> std::io::Result<()>`
- L282 · pub · `pub fn verify_file_acl_owner_only(path: &Path) -> std::io::Result<()>`
### L325 · struct · `SecDescGuard` · privat
```rust
struct SecDescGuard(PSECURITY_DESCRIPTOR);
```

### L326 · impl · `Drop for SecDescGuard`
```rust
impl Drop for SecDescGuard {
    fn drop(&mut self)
}
```

- L413 · pub · `pub fn set_restrictive_file_acl(_path: &Path) -> std::io::Result<()>`
- L420 · pub · `pub fn verify_file_acl_owner_only(_path: &Path) -> std::io::Result<()>`

## `crates/contextra-sys/src/dir.rs`

### L22 · enum · `DirSyncStatus` · pub
```rust
pub enum DirSyncStatus {
    Synced,
    UnsupportedOnPlatform,
}
```

### L32 · enum · `SyncDirError` · pub
```rust
pub enum SyncDirError {
    Poisoned(Poisoned),
    Io(DurableError),
}
```

### L39 · impl · `fmt::Display for SyncDirError`
```rust
impl fmt::Display for SyncDirError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
}
```

### L48 · impl · `std::error::Error for SyncDirError`
```rust
impl std::error::Error for SyncDirError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)>
}
```

- L61 · pub · `pub fn sync_dir(path: &Path) -> io::Result<DirSyncStatus>`
- L66 · privat · `fn sync_dir_step(path: &Path) -> Result<DirSyncStatus, DurableError>`
### L102 · impl · `DurabilityState`
```rust
impl DurabilityState {
    pub fn sync_dir(&self, path: &Path) -> Result<DirSyncStatus, SyncDirError>
}
```


## `crates/contextra-sys/src/dirlock.rs`

### L17 · struct · `DirLock` · pub
```rust
pub struct DirLock {
    _file: File,
}
```

### L21 · impl · `DirLock`
```rust
impl DirLock {
    pub fn try_acquire(dir: &Path) -> Result<Self>
    pub fn try_acquire_file(path: PathBuf) -> Result<Self>
}
```


## `crates/contextra-sys/src/durability.rs`

- L74 · privat · `fn raw_os_sync_file(file: &File, metadata_changed: bool) -> Result<()>`
- L144 · privat · `fn raw_os_sync_file(file: &File, _metadata_changed: bool) -> Result<()>`
- L164 · privat · `fn raw_os_sync_file(_file: &File, _metadata_changed: bool) -> Result<()>`
- L172 · pub · `pub fn durable_flush_file(file: &File, metadata_changed: bool) -> IoResult<()>`
- L177 · pub · `pub fn atomic_rename_durable(src: &Path, dst: &Path) -> IoResult<()>`
- L217 · pub · `pub fn write_atomic(target: &Path, data: &[u8]) -> IoResult<DirSyncStatus>`
- L231 · pub · `pub fn write_all_durable(file: &mut File, mut buf: &[u8]) -> IoResult<()>`
### L257 · struct · `DurableFile` · pub
```rust
pub struct DurableFile {
    file: File,
    poisoned: bool,
}
```

### L262 · impl · `DurableFile`
```rust
impl DurableFile {
    pub fn new(file: File) -> Self
    pub fn is_poisoned(&self) -> bool
    pub fn get_ref(&self) -> Result<&File>
    pub fn write_all(&mut self, buf: &[u8]) -> Result<()>
    pub fn sync_all(&mut self) -> Result<()>
    pub fn sync_data(&mut self) -> Result<()>
}
```


## `crates/contextra-sys/src/durable.rs`

### L26 · enum · `DurableStep` · pub
```rust
pub enum DurableStep {
    Create,
    Write,
    SyncFile,
    Rename,
    DirOpen,
    DirSync,
    Remove,
}
```

### L45 · struct · `DurableError` · pub
```rust
pub struct DurableError {
    pub step: DurableStep,
    pub source: io::Error,
}
```

### L55 · impl · `DurableError`
```rust
impl DurableError {
    pub fn poisons(&self) -> bool
}
```

### L69 · impl · `fmt::Display for DurableError`
```rust
impl fmt::Display for DurableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
}
```

### L79 · impl · `std::error::Error for DurableError`
```rust
impl std::error::Error for DurableError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)>
}
```

### L85 · impl · `From<DurableError> for io::Error`
```rust
impl From<DurableError> for io::Error {
    fn from(e: DurableError) -> Self
}
```

- L91 · pub(crate) · `pub(crate) fn err(step: DurableStep) -> impl FnOnce(io::Error) -> DurableError`
### L96 · trait · `FsOps`
```rust
pub trait FsOps {
    fn create_new(&self, path: &Path, private: bool) -> io::Result<File>;
    fn before_write(&self) -> io::Result<()>;
    fn sync_file(&self, file: &File) -> io::Result<()>;
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>;
    fn open_dir(&self, dir: &Path) -> io::Result<File>;
    fn sync_dir(&self, dir: &File) -> io::Result<()>;
    fn remove_file(&self, path: &Path) -> io::Result<()>;
    fn dir_sync_supported(&self) -> bool
}
```

### L121 · struct · `RealFs` · pub
```rust
pub struct RealFs;
```

### L123 · impl · `FsOps for RealFs`
```rust
impl FsOps for RealFs {
    fn create_new(&self, path: &Path, private: bool) -> io::Result<File>
    fn before_write(&self) -> io::Result<()>
    fn sync_file(&self, file: &File) -> io::Result<()>
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>
    fn open_dir(&self, dir: &Path) -> io::Result<File>
    fn sync_dir(&self, dir: &File) -> io::Result<()>
    fn remove_file(&self, path: &Path) -> io::Result<()>
}
```

### L174 · enum · `TmpScheme` · pub
```rust
pub enum TmpScheme {
    #[default]
    Hidden,
    NewSuffix,
}
```

### L182 · impl · `TmpScheme`
```rust
impl TmpScheme {
    pub fn tmp_path(self, dest: &Path) -> PathBuf
    fn writer_pid(self, file_name: &str, stem: &str) -> Option<u32>
    pub fn sweep(self, dir: &Path, stem: &str) -> io::Result<usize>
}
```

### L247 · struct · `AtomicWriteOptions` · pub
```rust
pub struct AtomicWriteOptions {
    pub private: bool,
    pub tmp_scheme: TmpScheme,
}
```

- L258 · pub · `pub fn unique_tmp_path(dest: &Path) -> PathBuf`
- L263 · pub · `pub fn sync_file(file: &File) -> io::Result<()>`
- L271 · pub · `pub fn sync_file_all(file: &File) -> io::Result<()>`
- L279 · pub · `pub fn sync_file_data(file: &File) -> io::Result<()>`
- L285 · privat · `fn sync_parent<F: FsOps>(fs: &F, dest: &Path) -> Result<DirSyncStatus, DurableError>`
- L300 · pub · `pub fn publish_with<F: FsOps>( fs: &F, tmp: &Path, dest: &Path, ) -> Result<DirSyncStatus, DurableError>`
- L320 · pub · `pub fn publish(tmp: &Path, dest: &Path) -> Result<DirSyncStatus, DurableError>`
- L326 · pub · `pub fn unlink_with<F: FsOps>(fs: &F, path: &Path) -> Result<(), DurableError>`
- L332 · pub · `pub fn unlink_durable(path: &Path) -> Result<(), DurableError>`
- L337 · pub · `pub fn sync_and_publish(tmp: &Path, dest: &Path) -> Result<(), DurableError>`
### L352 · struct · `CommitReceipt` · pub
```rust
pub struct CommitReceipt {
    pub dest: PathBuf,
    pub bytes: u64,
    pub dir_sync: DirSyncStatus,
}
```

### L365 · struct · `AtomicFileWriter` · pub
```rust
pub struct AtomicFileWriter<F: FsOps = RealFs> {
    fs: F,
    tmp: PathBuf,
    dest: PathBuf,
    file: Option<File>,
    bytes: u64,
    write_failed: Option<(io::ErrorKind, Option<i32>)>,
    committed: bool,
}
```

### L376 · impl · `AtomicFileWriter<RealFs>`
```rust
impl AtomicFileWriter<RealFs> {
    pub fn create(dest: &Path) -> Result<Self, DurableError>
}
```

### L383 · impl · `<F: FsOps> AtomicFileWriter<F>`
```rust
impl<F: FsOps> AtomicFileWriter<F> {
    pub fn create_with(fs: F, dest: &Path) -> Result<Self, DurableError>
    pub fn create_with_opts( fs: F, dest: &Path, opts: &AtomicWriteOptions, ) -> Result<Self, DurableError>
    pub fn tmp_path(&self) -> &Path
    pub fn seek(&mut self, pos: io::SeekFrom) -> io::Result<u64>
    fn remember_failure(&mut self, e: &io::Error)
    fn write_counted(&mut self, buf: &[u8]) -> io::Result<usize>
    pub fn commit(mut self) -> Result<CommitReceipt, DurableError>
}
```

### L492 · impl · `<F: FsOps> Write for AtomicFileWriter<F>`
```rust
impl<F: FsOps> Write for AtomicFileWriter<F> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize>
    fn flush(&mut self) -> io::Result<()>
}
```

### L506 · impl · `<F: FsOps> Drop for AtomicFileWriter<F>`
```rust
impl<F: FsOps> Drop for AtomicFileWriter<F> {
    fn drop(&mut self)
}
```

- L520 · pub · `pub fn write_atomic_bytes(dest: &Path, data: &[u8]) -> Result<CommitReceipt, DurableError>`
- L525 · pub · `pub fn write_atomic_with( dest: &Path, data: &[u8], opts: &AtomicWriteOptions, ) -> Result<CommitReceipt, DurableError>`
- L536 · pub · `pub fn sweep_stale_tmp(dir: &Path, stem: &str) -> io::Result<usize>`
### L542 · struct · `Poisoned` · pub
```rust
pub struct Poisoned;
```

### L544 · impl · `fmt::Display for Poisoned`
```rust
impl fmt::Display for Poisoned {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
}
```

### L550 · impl · `std::error::Error for Poisoned`
```rust
impl std::error::Error for Poisoned {
}
```

### L554 · struct · `DurabilityState` · pub
```rust
pub struct DurabilityState {
    poisoned: AtomicBool,
}
```

### L558 · impl · `DurabilityState`
```rust
impl DurabilityState {
    pub const fn new() -> Self
    pub fn is_poisoned(&self) -> bool
    pub fn observe(&self, e: &DurableError)
    pub fn clear(&self)
}
```


## `crates/contextra-sys/src/error.rs`

### L17 · enum · `Error` · pub
```rust
pub enum Error {
    #[error("durability sync failed (errno {0})")]
    SyncFailed(i32),
    #[error("permission denied: {0}")]
    PermissionDenied(String),
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("operation unsupported on this platform: {0}")]
    Unsupported(&'static str),
    #[error("file handle is permanently poisoned due to previous write or sync failure")]
    HandlePoisoned,
    #[error("already locked: {path}")]
    AlreadyLocked {
        path: std::path::PathBuf,
    },
}
```

### L52 · type · `Result` · pub
```rust
pub type Result<T> = std::result::Result<T, Error>;
```

### L54 · impl · `From<Error> for std::io::Error`
```rust
impl From<Error> for std::io::Error {
    fn from(err: Error) -> Self
}
```


## `crates/contextra-sys/src/fsclass.rs`

### L7 · enum · `SysFsClass` · pub
```rust
pub enum SysFsClass {
    Local,
    Tmpfs,
    CowWithHint,
    Network,
    Fuse,
    CloudSync,
    FatExfat,
    Unknown,
}
```

- L32 · pub · `pub fn classify_filesystem(path: &Path) -> SysFsClass`
- L47 · privat · `fn has_cloud_sync_component(path: &Path) -> bool`
- L60 · privat · `fn classify_os_fs(path: &Path) -> SysFsClass`
- L96 · privat · `fn classify_os_fs(path: &Path) -> SysFsClass`
- L128 · privat · `fn classify_os_fs(path: &Path) -> SysFsClass`
- L174 · privat · `fn classify_os_fs(_path: &Path) -> SysFsClass`

## `crates/contextra-sys/src/memory.rs`

- L5 · pub · `pub fn physical_memory_bytes() -> Option<u64>`
- L11 · pub(super) · `pub(super) fn physical_memory_bytes() -> Option<u64>`
- L29 · pub(super) · `pub(super) fn physical_memory_bytes() -> Option<u64>`
- L45 · pub(super) · `pub(super) fn physical_memory_bytes() -> Option<u64>`

## `crates/contextra-sys/src/mmap.rs`

### L30 · type · `ReadOnlyMap` · pub
```rust
pub type ReadOnlyMap = memmap2::Mmap;
```

- L40 · pub · `pub fn mmap_readonly(file: &File) -> io::Result<ReadOnlyMap>`
### L50 · struct · `SealedReadOnly` · pub
```rust
pub struct SealedReadOnly;
```

### L54 · struct · `Unsealed` · pub
```rust
pub struct Unsealed;
```

### L59 · struct · `SealedFile` · pub
```rust
pub struct SealedFile<State = SealedReadOnly> {
    file: File,
    expected_len: u64,
    _marker: std::marker::PhantomData<State>,
}
```

### L65 · impl · `SealedFile<SealedReadOnly>`
```rust
impl SealedFile<SealedReadOnly> {
    pub fn new_verified(file: File, expected_len: u64) -> io::Result<Self>
    pub fn as_file(&self) -> &File
    pub fn verified_len(&self) -> u64
    pub fn map_readonly(&self) -> io::Result<SealedMap>
}
```

### L105 · struct · `SealedMap` · pub
```rust
pub struct SealedMap {
    inner: memmap2::Mmap,
}
```

### L109 · impl · `SealedMap`
```rust
impl SealedMap {
    pub fn map_sealed(file: &SealedFile<SealedReadOnly>) -> io::Result<Self>
    pub fn get_subslice(&self, offset: usize, len: usize) -> Result<&[u8]>
    pub fn as_slice(&self) -> &[u8]
    pub fn advise_random(&self) -> io::Result<()>
    pub fn advise_will_need(&self) -> io::Result<()>
    pub fn len(&self) -> usize
    pub fn is_empty(&self) -> bool
}
```

### L168 · impl · `std::ops::Deref for SealedMap`
```rust
impl std::ops::Deref for SealedMap {
    type Target = [u8];
    fn deref(&self) -> &Self::Target
}
```

### L176 · impl · `AsRef<[u8]> for SealedMap`
```rust
impl AsRef<[u8]> for SealedMap {
    fn as_ref(&self) -> &[u8]
}
```


## `crates/contextra-sys/src/posix.rs`

- L21 · pub · `pub fn ensure_fd_limit(min_fds: u64) -> bool`
- L44 · privat · `fn nofile_limit() -> Option<libc::rlimit>`
- L54 · pub · `pub fn set_fd_limit(limit: u64) -> bool`
- L74 · pub · `pub fn available_space(path: &Path) -> std::io::Result<u64>`
- L141 · pub(crate) · `pub(crate) fn process_is_alive(pid: u32) -> bool`
- L155 · pub(crate) · `pub(crate) fn process_is_alive(_pid: u32) -> bool`

## `crates/contextra-sys/src/probe.rs`

- L7 · pub(crate) · `pub(crate) fn nearest_existing(path: &Path) -> &Path`

