# Crate `contextra-checkpoint`

- Ring: Ring 1 · Reife: alpha · Pfad: `crates/contextra-checkpoint`
- Items: 62 (struct 5, enum 1, union 0, trait 3, type 0, impl 7, fn 46)

## `crates/contextra-checkpoint/src/hardlink_cloner.rs`

### L40 · trait · `SnapshotPinner`
```rust
pub trait SnapshotPinner: Send + Sync {
    fn pin_seq_no(&self, seq_no: u64) -> Box<dyn std::any::Any + Send + Sync>;
}
```

### L45 · impl · `<F> SnapshotPinner for F where F: Fn(u64) -> Box<dyn std::any::Any + Send + Sync> + Send + Sync,`
```rust
impl<F> SnapshotPinner for F where F: Fn(u64) -> Box<dyn std::any::Any + Send + Sync> + Send + Sync, {
    fn pin_seq_no(&self, seq_no: u64) -> Box<dyn std::any::Any + Send + Sync>
}
```

### L54 · impl · `SnapshotPinner for ()`
```rust
impl SnapshotPinner for () {
    fn pin_seq_no(&self, _seq_no: u64) -> Box<dyn std::any::Any + Send + Sync>
}
```

### L68 · enum · `EntryKind` · privat
```rust
enum EntryKind {
    File,
    Dir,
}
```

### L74 · trait · `CloneFs`
```rust
trait CloneFs {
    fn resolve(&self, path: &Path) -> io::Result<PathBuf>;
    fn kind(&self, path: &Path) -> io::Result<Option<EntryKind>>;
    fn list(&self, dir: &Path) -> io::Result<Vec<OsString>>;
    fn create_dir(&self, dir: &Path) -> io::Result<()>;
    fn hard_link(&self, from: &Path, to: &Path) -> io::Result<()>;
    fn copy(&self, from: &Path, to: &Path) -> io::Result<()>;
    fn sync_file(&self, path: &Path) -> io::Result<()>;
    fn sync_dir(&self, dir: &Path) -> io::Result<()>;
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>;
    fn remove_file(&self, path: &Path) -> io::Result<()>;
    fn remove_dir(&self, dir: &Path) -> io::Result<()>;
}
```

### L92 · struct · `RealFs` · privat
```rust
struct RealFs;
```

### L94 · impl · `CloneFs for RealFs`
```rust
impl CloneFs for RealFs {
    fn resolve(&self, path: &Path) -> io::Result<PathBuf>
    fn kind(&self, path: &Path) -> io::Result<Option<EntryKind>>
    fn list(&self, dir: &Path) -> io::Result<Vec<OsString>>
    fn create_dir(&self, dir: &Path) -> io::Result<()>
    fn hard_link(&self, from: &Path, to: &Path) -> io::Result<()>
    fn copy(&self, from: &Path, to: &Path) -> io::Result<()>
    fn sync_file(&self, path: &Path) -> io::Result<()>
    fn sync_dir(&self, dir: &Path) -> io::Result<()>
    fn sync_dir(&self, _dir: &Path) -> io::Result<()>
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>
    fn remove_file(&self, path: &Path) -> io::Result<()>
    fn remove_dir(&self, dir: &Path) -> io::Result<()>
}
```

- L170 · privat · `fn parent_of(path: &Path) -> &Path`
- L178 · privat · `fn finished_sstables<F: CloneFs>(fs: &F, source: &Path) -> Result<Vec<OsString>>`
- L192 · privat · `fn create_dirs_durably<F: CloneFs>(fs: &F, dir: &Path) -> Result<()>`
- L212 · privat · `fn create_staging<F: CloneFs>(fs: &F, target: &Path) -> Result<PathBuf>`
- L240 · privat · `fn fill_staging<F: CloneFs>( fs: &F, source: &Path, names: &[OsString], staging: &Path, ) -> Result<()>`
- L267 · privat · `fn publish<F: CloneFs>(fs: &F, staging: &Path, target: &Path, replace_empty: bool) -> Result<()>`
- L289 · privat · `fn discard_staging<F: CloneFs>(fs: &F, staging: &Path, names: &[OsString])`
- L312 · privat · `fn clone_into<F: CloneFs>(fs: &F, source: &Path, target: &Path) -> Result<Vec<PathBuf>>`
- L341 · privat · `fn link_or_copy_error( from: &Path, to: &Path, link_err: &io::Error, copy_err: io::Error, ) -> ContextraError`
- L355 · privat · `async fn run_blocking<T: Send + 'static>( work: impl FnOnce() -> Result<T> + Send + 'static, ) -> Result<T>`
- L364 · privat · `async fn run_blocking<T: Send + 'static>( work: impl FnOnce() -> Result<T> + Send + 'static, ) -> Result<T>`
### L383 · struct · `HardlinkCloneResult` · pub
```rust
pub struct HardlinkCloneResult {
    pub source_seq_no: u64,
    pub linked_files: Vec<PathBuf>,
}
```

### L399 · trait · `CheckpointHardlinkCloner`
```rust
pub trait CheckpointHardlinkCloner: Send + Sync {
    fn clone_sstable_hardlinks<'a>( &'a self, seq_no: u64, source_dir: &'a Path, target_dir: &'a Path, snapshot_pinner: &'a (dyn SnapshotPinner + 'a), ) -> contextra_ports::BoxFuture<'a, Result<HardlinkCloneResult>>;
}
```

### L428 · struct · `DefaultHardlinkCloner` · pub
```rust
pub struct DefaultHardlinkCloner;
```

### L430 · impl · `DefaultHardlinkCloner`
```rust
impl DefaultHardlinkCloner {
    pub fn new() -> Self
}
```

### L437 · impl · `CheckpointHardlinkCloner for DefaultHardlinkCloner`
```rust
impl CheckpointHardlinkCloner for DefaultHardlinkCloner {
    fn clone_sstable_hardlinks<'a>( &'a self, seq_no: u64, source_dir: &'a Path, target_dir: &'a Path, snapshot_pinner: &'a (dyn SnapshotPinner + 'a), ) -> contextra_ports::BoxFuture<'a, Result<HardlinkCloneResult>>
}
```

- L471 · privat · `fn is_cross_device_error(err: &std::io::Error) -> bool`

## `crates/contextra-checkpoint/src/manifest.rs`

### L32 · struct · `CheckpointManifest` · pub
```rust
pub struct CheckpointManifest {
    pub meta: CheckpointMeta,
    pub components: Vec<String>,
    pub checksum: String,
}
```

### L38 · impl · `CheckpointManifest`
```rust
impl CheckpointManifest {
    pub fn new(meta: CheckpointMeta, components: Vec<String>) -> Result<Self>
    pub fn verify(&self) -> Result<()>
}
```


## `crates/contextra-checkpoint/src/meta.rs`

- L31 · pub(crate) · `pub(crate) fn validate_identifier(field_name: &str, value: &str) -> Result<()>`
### L64 · struct · `CheckpointMeta` · pub
```rust
pub struct CheckpointMeta {
    pub name: String,
    pub collection_id: String,
    pub seq_no: u64,
    pub tx_id: TxId,
    pub metadata: serde_json::Value,
    pub created_at: u64,
}
```

### L73 · impl · `CheckpointMeta`
```rust
impl CheckpointMeta {
    pub fn into_workflow_state(&self) -> WorkflowState
    pub fn to_workflow_state(&self) -> WorkflowState
}
```


