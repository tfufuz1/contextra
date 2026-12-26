//! Rot-Proben (`R-12`): Zu jedem Prüffall der Konformitätssuiten gibt es einen Mutanten, an dem
//! genau dieser Fall anschlägt. Ein Fall ohne Zeile hier ist nicht nachgewiesen.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use bytes::Bytes;
use contextra_ports::{
    BoxFuture, Clock, GraphIndex, GraphIndexStats, Rng, SourceScope, StorageEngine, StorageStats,
    TextIndexStats, VectorIndexStats, Vfs, VfsFile, VfsOpenOptions,
};
use contextra_testkit::conformance::*;
use contextra_testkit::{
    FaultVfs, InMemoryGraphIndex, InMemoryStorageEngine, InMemoryTextIndex, InMemoryVectorIndex,
    TextIndexUnderTest, VectorIndexUnderTest,
};
use contextra_types::{DocId, EntityId, PprConfig, Result, ScoredDocument, TxId};
use std::ops::Bound;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

fn assert_red(result: ConformanceResult, case: &str, mutant: impl std::fmt::Debug) {
    match result {
        Err(failure) => assert_eq!(failure.test_case, case, "{mutant:?}: {failure}"),
        Ok(()) => panic!("{mutant:?}: suite stayed green, expected '{case}'"),
    }
}

// ───────────────────────────────────── StorageEngine ─────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq)]
enum StoreBug {
    DeleteIgnored,
    FirstWriteWins,
    ScanReversed,
    PrefixIgnored,
    LargeTruncated,
    EmptyKeyLost,
    BatchDropsLast,
    DirtyWrite,
    SnapshotIgnored,
    PutIfAbsentOverwrites,
    InvertedRangeReturnsAll,
}

struct Store {
    inner: InMemoryStorageEngine,
    bug: StoreBug,
}

impl StorageEngine for Store {
    fn get<'a>(&'a self, key: &'a [u8]) -> BoxFuture<'a, Result<Option<Bytes>>> {
        Box::pin(async move {
            let mut value = self.inner.get(key).await?;
            if self.bug == StoreBug::LargeTruncated {
                value = value.map(|v| v.slice(..v.len().min(1000)));
            }
            Ok(value)
        })
    }
    fn get_at_seq<'a>(&'a self, key: &'a [u8], seq: u64) -> BoxFuture<'a, Result<Option<Bytes>>> {
        if self.bug == StoreBug::SnapshotIgnored {
            self.inner.get(key)
        } else {
            self.inner.get_at_seq(key, seq)
        }
    }
    fn put<'a>(&'a self, tx: TxId, key: &'a [u8], value: &'a [u8]) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            match self.bug {
                StoreBug::EmptyKeyLost if key.is_empty() => Ok(()),
                StoreBug::FirstWriteWins if self.inner.get(key).await?.is_some() => Ok(()),
                StoreBug::DirtyWrite => {
                    self.inner.put(tx, key, value).await?;
                    self.inner.commit(tx).await
                }
                _ => self.inner.put(tx, key, value).await,
            }
        })
    }
    fn put_if_absent<'a>(
        &'a self,
        tx: TxId,
        key: &'a [u8],
        value: &'a [u8],
    ) -> BoxFuture<'a, Result<bool>> {
        Box::pin(async move {
            if self.bug == StoreBug::PutIfAbsentOverwrites {
                self.inner.put(tx, key, value).await?;
                return Ok(true);
            }
            self.inner.put_if_absent(tx, key, value).await
        })
    }
    fn put_batch<'a>(
        &'a self,
        tx: TxId,
        entries: &'a [(Bytes, Bytes)],
    ) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            let drop = usize::from(self.bug == StoreBug::BatchDropsLast);
            for (k, v) in &entries[..entries.len() - drop] {
                self.put(tx, k, v).await?;
            }
            Ok(())
        })
    }
    fn delete<'a>(&'a self, tx: TxId, key: &'a [u8]) -> BoxFuture<'a, Result<()>> {
        if self.bug == StoreBug::DeleteIgnored {
            Box::pin(async { Ok(()) })
        } else {
            self.inner.delete(tx, key)
        }
    }
    fn commit<'a>(&'a self, tx: TxId) -> BoxFuture<'a, Result<()>> {
        self.inner.commit(tx)
    }
    fn rollback<'a>(&'a self, tx: TxId) -> BoxFuture<'a, Result<()>> {
        self.inner.rollback(tx)
    }
    fn rollback_to_tx<'a>(&'a self, tx: TxId) -> BoxFuture<'a, Result<()>> {
        self.inner.rollback_to_tx(tx)
    }
    fn flush<'a>(&'a self) -> BoxFuture<'a, Result<()>> {
        self.inner.flush()
    }
    fn stats<'a>(&'a self) -> BoxFuture<'a, Result<StorageStats>> {
        self.inner.stats()
    }
    fn last_seq_no<'a>(&'a self) -> BoxFuture<'a, Result<u64>> {
        self.inner.last_seq_no()
    }
    fn last_tx_id<'a>(&'a self) -> BoxFuture<'a, Result<TxId>> {
        self.inner.last_tx_id()
    }
    fn pin_checkpoint<'a>(&'a self, seq: u64) -> BoxFuture<'a, Result<()>> {
        self.inner.pin_checkpoint(seq)
    }
    fn unpin_checkpoint<'a>(&'a self, seq: u64) -> BoxFuture<'a, Result<()>> {
        self.inner.unpin_checkpoint(seq)
    }
    fn scan_prefix<'a>(&'a self, prefix: &'a [u8]) -> BoxFuture<'a, Result<Vec<(Bytes, Bytes)>>> {
        Box::pin(async move {
            let prefix = if self.bug == StoreBug::PrefixIgnored {
                &[][..]
            } else {
                prefix
            };
            let mut hits = self.inner.scan_prefix(prefix).await?;
            if self.bug == StoreBug::ScanReversed {
                hits.reverse();
            }
            Ok(hits)
        })
    }
    fn scan<'a>(
        &'a self,
        start: Bound<&'a [u8]>,
        end: Bound<&'a [u8]>,
        limit: Option<usize>,
    ) -> BoxFuture<'a, Result<Vec<(Bytes, Bytes)>>> {
        if self.bug == StoreBug::InvertedRangeReturnsAll {
            self.inner.scan(Bound::Unbounded, Bound::Unbounded, limit)
        } else {
            self.inner.scan(start, end, limit)
        }
    }
}

#[tokio::test]
async fn storage_suite_every_case_can_fail() {
    use StoreBug::*;
    for (bug, case) in [
        (DeleteIgnored, "put_get_delete"),
        (FirstWriteWins, "overwrite"),
        (ScanReversed, "scan_ordering"),
        (PrefixIgnored, "tenant_prefix_separation"),
        (LargeTruncated, "large_values"),
        (EmptyKeyLost, "empty_keys_values"),
        (BatchDropsLast, "atomic_batches"),
        (DirtyWrite, "uncommitted_isolation"),
        (SnapshotIgnored, "snapshot_history"),
        (PutIfAbsentOverwrites, "put_if_absent"),
        (InvertedRangeReturnsAll, "inverted_range"),
    ] {
        let result = run_storage_engine_suite(|| async move {
            Store {
                inner: InMemoryStorageEngine::new(),
                bug,
            }
        })
        .await;
        assert_red(result, case, bug);
    }
}

// ────────────────────────────────────── VectorIndex ──────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq)]
enum VectorBug {
    OrderReversed,
    DeleteIgnored,
    UpsertIgnored,
    AnyDimension,
    NanAccepted,
    PadsToK,
    HighIdsDropped,
}

struct Vector {
    inner: InMemoryVectorIndex,
    bug: VectorBug,
}

impl VectorIndexUnderTest for Vector {
    fn insert(&self, tx: TxId, id: DocId, v: &[f32]) -> Result<()> {
        match self.bug {
            VectorBug::UpsertIgnored if self.inner.all_doc_ids()?.contains(&id) => Ok(()),
            VectorBug::AnyDimension if v.len() != 3 => Ok(()),
            VectorBug::NanAccepted if v.iter().any(|x| x.is_nan()) => Ok(()),
            _ => self.inner.insert(tx, id, v),
        }
    }
    fn delete(&self, tx: TxId, id: DocId) -> Result<()> {
        if self.bug == VectorBug::DeleteIgnored {
            Ok(())
        } else {
            self.inner.delete(tx, id)
        }
    }
    fn commit(&self, tx: TxId) -> Result<()> {
        self.inner.commit(tx)
    }
    fn rollback(&self, tx: TxId) -> Result<()> {
        self.inner.rollback(tx)
    }
    fn rollback_to_tx(&self, tx: TxId) -> Result<()> {
        self.inner.rollback_to_tx(tx)
    }
    fn last_tx_id(&self) -> Result<TxId> {
        self.inner.last_tx_id()
    }
    fn all_doc_ids(&self) -> Result<Vec<DocId>> {
        self.inner.all_doc_ids()
    }
    fn search(&self, q: &[f32], k: usize) -> Result<Vec<ScoredDocument>> {
        match self.bug {
            VectorBug::AnyDimension if q.len() != 3 => Ok(Vec::new()),
            VectorBug::NanAccepted if q.iter().any(|x| x.is_nan()) => Ok(Vec::new()),
            _ => {
                let mut hits = self.inner.search(q, k)?;
                match self.bug {
                    VectorBug::OrderReversed => hits.reverse(),
                    VectorBug::PadsToK if k == 100 => {
                        hits.push(ScoredDocument::new(DocId(0), 0.0));
                    }
                    VectorBug::HighIdsDropped => {
                        hits.retain(|h| h.doc_id.0 < u64::from(u32::MAX));
                    }
                    _ => {}
                }
                Ok(hits)
            }
        }
    }
    fn len(&self) -> usize {
        self.inner.len()
    }
    fn stats(&self) -> Result<VectorIndexStats> {
        self.inner.stats()
    }
}

#[tokio::test]
async fn vector_suite_every_case_can_fail() {
    use VectorBug::*;
    for (bug, case) in [
        (OrderReversed, "distance_ordering"),
        (DeleteIgnored, "delete_tombstone"),
        (UpsertIgnored, "upsert"),
        (AnyDimension, "dimension_mismatch"),
        (NanAccepted, "nan_rejection"),
        (PadsToK, "top_k_larger_than_size"),
        (HighIdsDropped, "doc_id_handling"),
    ] {
        let result = run_vector_index_suite(|| async move {
            Vector {
                inner: InMemoryVectorIndex::new(3),
                bug,
            }
        })
        .await;
        assert_red(result, case, bug);
    }
}

// ─────────────────────────────────────── TextIndex ───────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq)]
enum TextBug {
    FindsNothing,
    DeleteIgnored,
    NoUmlauts,
    EmptyQueryMatches,
}

struct Text {
    inner: InMemoryTextIndex,
    bug: TextBug,
}

impl TextIndexUnderTest for Text {
    fn insert(&self, tx: TxId, id: DocId, text: &str) -> Result<()> {
        self.inner.insert(tx, id, text)
    }
    fn delete(&self, tx: TxId, id: DocId) -> Result<()> {
        if self.bug == TextBug::DeleteIgnored {
            Ok(())
        } else {
            self.inner.delete(tx, id)
        }
    }
    fn commit(&self, tx: TxId) -> Result<()> {
        self.inner.commit(tx)
    }
    fn rollback(&self, tx: TxId) -> Result<()> {
        self.inner.rollback(tx)
    }
    fn rollback_to_tx(&self, tx: TxId) -> Result<()> {
        self.inner.rollback_to_tx(tx)
    }
    fn last_tx_id(&self) -> Result<TxId> {
        self.inner.last_tx_id()
    }
    fn search(&self, query: &str, k: usize) -> Result<Vec<ScoredDocument>> {
        match self.bug {
            TextBug::FindsNothing => Ok(Vec::new()),
            TextBug::NoUmlauts if !query.is_ascii() => Ok(Vec::new()),
            TextBug::EmptyQueryMatches if query.is_empty() => self.inner.search("sample", k),
            _ => self.inner.search(query, k),
        }
    }
    fn len(&self) -> usize {
        self.inner.len()
    }
    fn stats(&self) -> Result<TextIndexStats> {
        self.inner.stats()
    }
}

#[tokio::test]
async fn text_suite_every_case_can_fail() {
    use TextBug::*;
    for (bug, case) in [
        (FindsNothing, "indexing_and_search"),
        (DeleteIgnored, "delete_never_retrievable"),
        (NoUmlauts, "umlaute_ß_normalization"),
        (EmptyQueryMatches, "empty_query"),
    ] {
        let result = run_text_index_suite(|| async move {
            Text {
                inner: InMemoryTextIndex::new(),
                bug,
            }
        })
        .await;
        assert_red(result, case, bug);
    }
}

// ────────────────────────────────────── GraphIndex ───────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq)]
enum GraphBug {
    OneHop,
    PhantomOnSelfLoop,
    MultiAscending,
    PprToEveryone,
    ScopeBlind,
    StatsOffByOne,
}

struct Graph {
    inner: InMemoryGraphIndex,
    bug: GraphBug,
}

impl GraphIndex for Graph {
    fn traverse_at(
        &self,
        start: EntityId,
        hops: usize,
        scope: &dyn SourceScope,
    ) -> Result<Vec<(EntityId, f32)>> {
        let hops = if self.bug == GraphBug::OneHop {
            1
        } else {
            hops
        };
        let scope: &dyn SourceScope = if self.bug == GraphBug::ScopeBlind {
            &contextra_ports::AllSources
        } else {
            scope
        };
        let mut hits = self.inner.traverse_at(start, hops, scope)?;
        if self.bug == GraphBug::PhantomOnSelfLoop && start.inner() == 50 {
            hits.push((EntityId::try_new(999).unwrap(), 0.1));
        }
        Ok(hits)
    }
    fn multi_traverse_at(
        &self,
        starts: &[EntityId],
        hops: usize,
        scope: &dyn SourceScope,
    ) -> Result<Vec<(EntityId, f32)>> {
        let mut all = Vec::new();
        for start in starts {
            all.extend(self.traverse_at(*start, hops, scope)?);
        }
        all.sort_by(|a, b| b.1.total_cmp(&a.1));
        if self.bug == GraphBug::MultiAscending {
            all.push((EntityId::try_new(999).unwrap(), 2.0));
        }
        Ok(all)
    }
    fn personalized_page_rank_at(
        &self,
        seeds: &[EntityId],
        config: &PprConfig,
        scope: &dyn SourceScope,
    ) -> Result<Vec<(EntityId, f32)>> {
        let mut hits = self.inner.personalized_page_rank_at(seeds, config, scope)?;
        if self.bug == GraphBug::PprToEveryone {
            hits.push((EntityId::try_new(12).unwrap(), 0.1));
        }
        Ok(hits)
    }
    fn stats(&self) -> Result<GraphIndexStats> {
        let mut stats = self.inner.stats()?;
        if self.bug == GraphBug::StatsOffByOne {
            stats.num_edges += 1;
        }
        Ok(stats)
    }
}

#[test]
fn graph_suite_every_case_can_fail() {
    use GraphBug::*;
    for (bug, case) in [
        (OneHop, "traversal"),
        (PhantomOnSelfLoop, "self_loop"),
        (MultiAscending, "multi_traverse"),
        (PprToEveryone, "ppr"),
        (ScopeBlind, "source_scope"),
        (StatsOffByOne, "stats"),
    ] {
        let result = run_graph_index_suite(|entities, edges| Graph {
            inner: InMemoryGraphIndex::from_parts(entities, edges),
            bug,
        });
        assert_red(result, case, bug);
    }
}

// ────────────────────────────────────── Clock und Rng ────────────────────────────────────

struct ZeroWallClock;

impl Clock for ZeroWallClock {
    fn now_unix_nanos(&self) -> u64 {
        0
    }
    fn monotonic_nanos(&self) -> u64 {
        1
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum RngBug {
    Constant,
    ZeroBytes,
}

struct BrokenRng {
    next: std::sync::atomic::AtomicU64,
    bug: RngBug,
}

impl Rng for BrokenRng {
    fn next_u64(&self) -> u64 {
        if self.bug == RngBug::Constant {
            7
        } else {
            self.next.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
        }
    }
    fn fill_bytes(&self, dest: &mut [u8]) {
        dest.fill(u8::from(self.bug != RngBug::ZeroBytes));
    }
    fn next_unit_f64(&self) -> f64 {
        0.5
    }
}

#[test]
fn clock_and_rng_cases_can_fail() {
    assert_red(
        run_clock_suite(&ZeroWallClock),
        "valid_unix_nanos",
        "ZeroWallClock",
    );
    for (bug, case) in [
        (RngBug::Constant, "next_u64_non_constant"),
        (RngBug::ZeroBytes, "fill_bytes_non_zero"),
    ] {
        let rng = BrokenRng {
            next: std::sync::atomic::AtomicU64::new(1),
            bug,
        };
        assert_red(run_rng_suite(&rng), case, bug);
    }
}

// ────────────────────────────────────────── Vfs ──────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq)]
enum VfsBug {
    MissingReadsEmpty,
    ExistsFails,
    MkdirFails,
    SyncDirFails,
    WriteFails,
    LenWrong,
    ReadTruncates,
    ListEmpty,
    OverwriteIgnored,
    RemoveIgnored,
    // Ab hier nur für die Handle-Suite.
    OpenCreates,
    EmptyWriteExtends,
    AlwaysWritable,
    CreateNewIgnored,
    AppendIgnored,
    PathBoundHandles,
    Resurrects,
    UnlinkedReadsNothing,
    RemoveMissingOk,
}

#[derive(Clone)]
struct BrokenVfs {
    inner: FaultVfs,
    bug: VfsBug,
    removed: Arc<Mutex<Option<PathBuf>>>,
}

impl BrokenVfs {
    fn new(bug: VfsBug) -> Self {
        Self {
            inner: FaultVfs::new(),
            bug,
            removed: Arc::default(),
        }
    }
}

fn injected<T>() -> Result<T> {
    Err(contextra_types::ContextraError::Io(std::io::Error::other(
        "mutant",
    )))
}

impl Vfs for BrokenVfs {
    fn open(&self, path: &Path, opts: &VfsOpenOptions) -> Result<Box<dyn VfsFile>> {
        let mut opts = opts.clone();
        match self.bug {
            VfsBug::OpenCreates => {
                opts.write = true;
                opts.create = true;
            }
            VfsBug::AlwaysWritable => opts.write = true,
            VfsBug::CreateNewIgnored if opts.create_new => {
                opts.create_new = false;
                opts.create = true;
            }
            VfsBug::AppendIgnored if opts.append => {
                opts.append = false;
                opts.write = true;
            }
            _ => {}
        }
        Ok(Box::new(BrokenFile {
            file: self.inner.open(path, &opts)?,
            vfs: self.clone(),
            path: path.to_path_buf(),
            creating: opts.create,
        }))
    }
    fn read(&self, path: &Path) -> Result<Vec<u8>> {
        match self.inner.read(path) {
            Err(_) if self.bug == VfsBug::MissingReadsEmpty => Ok(Vec::new()),
            Ok(mut data) if self.bug == VfsBug::ReadTruncates => {
                data.pop();
                Ok(data)
            }
            other => other,
        }
    }
    fn write_atomic(&self, path: &Path, data: &[u8]) -> Result<()> {
        match self.bug {
            VfsBug::WriteFails => injected(),
            VfsBug::OverwriteIgnored if self.inner.exists(path)? => Ok(()),
            _ => self.inner.write_atomic(path, data),
        }
    }
    fn create_dir_all(&self, path: &Path) -> Result<()> {
        if self.bug == VfsBug::MkdirFails {
            injected()
        } else {
            self.inner.create_dir_all(path)
        }
    }
    fn sync_dir(&self, path: &Path) -> Result<()> {
        if self.bug == VfsBug::SyncDirFails {
            injected()
        } else {
            self.inner.sync_dir(path)
        }
    }
    fn remove_file(&self, path: &Path) -> Result<()> {
        match self.bug {
            VfsBug::RemoveIgnored => Ok(()),
            VfsBug::RemoveMissingOk if !self.inner.exists(path)? => Ok(()),
            _ => {
                self.inner.remove_file(path)?;
                *self.removed.lock().unwrap() = Some(path.to_path_buf());
                Ok(())
            }
        }
    }
    fn rename(&self, from: &Path, to: &Path) -> Result<()> {
        self.inner.rename(from, to)
    }
    fn exists(&self, path: &Path) -> Result<bool> {
        if self.bug == VfsBug::ExistsFails {
            injected()
        } else {
            self.inner.exists(path)
        }
    }
    fn len(&self, path: &Path) -> Result<u64> {
        let len = self.inner.len(path)?;
        Ok(len + u64::from(self.bug == VfsBug::LenWrong))
    }
    fn list_dir(&self, path: &Path) -> Result<Vec<String>> {
        if self.bug == VfsBug::ListEmpty {
            Ok(Vec::new())
        } else {
            self.inner.list_dir(path)
        }
    }
}

struct BrokenFile {
    file: Box<dyn VfsFile>,
    vfs: BrokenVfs,
    path: PathBuf,
    creating: bool,
}

impl VfsFile for BrokenFile {
    fn read_at(&self, buf: &mut [u8], offset: u64) -> std::io::Result<usize> {
        if self.vfs.bug == VfsBug::UnlinkedReadsNothing
            && self.vfs.removed.lock().unwrap().is_some()
        {
            return Ok(0);
        }
        self.file.read_at(buf, offset)
    }
    fn write_at(&self, buf: &[u8], offset: u64) -> std::io::Result<usize> {
        match self.vfs.bug {
            VfsBug::EmptyWriteExtends if buf.is_empty() => {
                self.file.set_len(offset)?;
                Ok(0)
            }
            // Das alte Fehlbild: Schreiben über den Pfad legt einen verschwundenen Namen neu an.
            VfsBug::PathBoundHandles if self.creating => {
                let opts = VfsOpenOptions::write_create();
                let file = self
                    .vfs
                    .inner
                    .open(&self.path, &opts)
                    .map_err(std::io::Error::other)?;
                file.write_at(buf, offset)
            }
            VfsBug::Resurrects => {
                let removed = self.vfs.removed.lock().unwrap().clone();
                if let Some(path) = removed {
                    self.vfs
                        .inner
                        .write_atomic(&path, buf)
                        .map_err(std::io::Error::other)?;
                }
                self.file.write_at(buf, offset)
            }
            _ => self.file.write_at(buf, offset),
        }
    }
    fn set_len(&self, len: u64) -> std::io::Result<()> {
        self.file.set_len(len)
    }
    fn len(&self) -> std::io::Result<u64> {
        self.file.len()
    }
    fn sync_data(&self) -> std::io::Result<()> {
        self.file.sync_data()
    }
    fn sync_all(&self) -> std::io::Result<()> {
        self.file.sync_all()
    }
}

#[test]
fn vfs_suite_every_case_can_fail() {
    use VfsBug::*;
    for (bug, case) in [
        (MissingReadsEmpty, "non_existent_read_fails"),
        (ExistsFails, "non_existent_exists_false"),
        (MkdirFails, "create_dir_all"),
        (SyncDirFails, "sync_dir"),
        (WriteFails, "write_atomic"),
        (LenWrong, "file_len_and_exists"),
        (ReadTruncates, "write_atomic_and_read"),
        (ListEmpty, "directory_lifecycle"),
        (OverwriteIgnored, "overwrite_atomic"),
        (RemoveIgnored, "remove_and_unlink"),
    ] {
        assert_red(run_vfs_suite(&BrokenVfs::new(bug)), case, bug);
    }
}

#[test]
fn vfs_file_suite_every_case_can_fail() {
    use VfsBug::*;
    for (bug, case) in [
        (OpenCreates, "open_missing"),
        (EmptyWriteExtends, "empty_write"),
        (AlwaysWritable, "read_only_handle"),
        (CreateNewIgnored, "create_new"),
        (AppendIgnored, "append"),
        (PathBoundHandles, "handle_follows_rename"),
        (Resurrects, "no_resurrection"),
        (UnlinkedReadsNothing, "handle_survives_unlink"),
        (RemoveMissingOk, "missing_after_remove"),
    ] {
        assert_red(run_vfs_file_suite(&BrokenVfs::new(bug)), case, bug);
    }
}
