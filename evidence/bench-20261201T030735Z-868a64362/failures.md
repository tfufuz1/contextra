# Fehlerauszuege (letzte 200 Zeilen je nicht gruenem Schritt)

## `messumgebung` - FAIL

Messumgebung ungueltig, bench/harness werden uebersprungen: Swap in Benutzung (939 MiB; --tune versucht swapoff, sonst `sudo swapoff -a`) | Abhilfe: --tune (root/sudo), Host beruhigen, oder --allow-dirty-env (Ergebnisse UNGUELTIG)

```
BLOCKIEREND:
Swap in Benutzung (939 MiB; --tune versucht swapoff, sonst `sudo swapoff -a`)
WARNUNGEN:
nur 22.0 GiB frei: Release-Builds aller Benches brauchen leicht 15-25 GiB
RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited`)
INFO:
FSYNC: {"overwrite": {"min_us": 2883.225, "median_us": 4592.179, "p99_us": 26831.957}, "append": {"min_us": 4323.625, "median_us": 4884.226, "p99_us": 14159.182}, "fstype": "ext4", "source": "/dev/nvme0n1p3", "options": "rw,noatime", "eatmydata": false}
```

## `fmt` - FAIL

rc=1

```
(B[m[32m+                let mut hasher = blake3::Hasher::new();
(B[m[32m+                hasher.update(key);
(B[m[32m+                hasher.update(value);
(B[m                 session.record_unit(*hasher.finalize().as_bytes(), residual);
             }
[31m-            let resident_terms = if allowed_terms.is_empty() { self.index.resident_index.terms().into_iter().collect::<HashSet<_>>() } else { allowed_terms.into_iter().collect() };
(B[m[32m+            let resident_terms = if allowed_terms.is_empty() {
(B[m[32m+                self.index
(B[m[32m+                    .resident_index
(B[m[32m+                    .terms()
(B[m[32m+                    .into_iter()
(B[m[32m+                    .collect::<HashSet<_>>()
(B[m[32m+            } else {
(B[m[32m+                allowed_terms.into_iter().collect()
(B[m[32m+            };
(B[m             for term in resident_terms {
                 if let Some(list) = self.index.resident_index.get(&term) {
[31m-                    let residual = whole_collection || list.as_slice().iter().any(|p| scope_docs.contains(&p.doc_id()));
(B[m[31m-                    let mut hasher = blake3::Hasher::new(); hasher.update(b"resident:"); hasher.update(term.as_bytes());
(B[m[32m+                    let residual = whole_collection
(B[m[32m+                        || list
(B[m[32m+                            .as_slice()
(B[m[32m+                            .iter()
(B[m[32m+                            .any(|p| scope_docs.contains(&p.doc_id()));
(B[m[32m+                    let mut hasher = blake3::Hasher::new();
(B[m[32m+                    hasher.update(b"resident:");
(B[m[32m+                    hasher.update(term.as_bytes());
(B[m                     session.record_unit(*hasher.finalize().as_bytes(), residual);
                 }
             }
Diff in <REPO>/crates/contextra-text/src/inverted/tests/search_tests.rs:90:
     let index = InvertedIndex::new(storage.clone(), "erase_filter");
     let tx = TxId::new(1001);
     for id in [10u64, 20, 30] {
[31m-        index.upsert_document(tx, DocId::new(id), "shared token").await?;
(B[m[32m+        index
(B[m[32m+            .upsert_document(tx, DocId::new(id), "shared token")
(B[m[32m+            .await?;
(B[m     }
     index.commit_stats(tx).await?;
     storage.commit(tx).await?;
Diff in <REPO>/crates/contextra-text/src/inverted.rs:37:
 pub use morph_index::BM25MorphIndex;
 pub use purge::{text_purger, PurgeReport, TextPurger};
 pub use scanner::{text_scanner, ParsedTextTarget, TextScanner};
[31m-pub use types::{Language, TextIndexMetadata};
(B[m pub(crate) use types::RemovedDocStats;
[32m+pub use types::{Language, TextIndexMetadata};
(B[m 
Diff in <REPO>/crates/contextra-text/src/lib.rs:67:
 pub use bm25::{score_term_bm25f, FieldId, FieldWeight, BM25, BM25F};
 pub use domain::{DomainVocabulary, LegalDomainVocabulary, MedicalDomainVocabulary};
 #[cfg(feature = "types-compat")]
[32m+pub use erasure::{TextErasure, TextErasureConfig, TextTxSource};
(B[m[32m+#[cfg(feature = "types-compat")]
(B[m pub use inverted::{
     text_purger, text_scanner, BM25MorphIndex, InvertedIndex, Language, PurgeReport, TextPurger,
     TextScanner,
Diff in <REPO>/crates/contextra-text/src/lib.rs:73:
 };
[31m-#[cfg(feature = "types-compat")]
(B[m[31m-pub use erasure::{TextErasure, TextErasureConfig, TextTxSource};
(B[m pub use morphology::{normalize_umlauts, GermanCompoundSplitter, MorphologicalTokenizer};
 pub use posting_list::{Posting, PostingList, ResidentPostingIndex};
 #[cfg(feature = "types-compat")]
Diff in <REPO>/crates/contextra-text/src/morphology/compound_splitter.rs:386:
                                         if fuge_end_orig != INVALID_ORIG_OFFSET {
                                             let jf = fuge_end_orig as usize;
                                             if jf < n && jf >= i_orig + 2 {
[31m-                                                let sub_chars =
(B[m[31m-                                                    (char_prefix[jf] - char_prefix[i_orig]) as usize;
(B[m[32m+                                                let sub_chars = (char_prefix[jf]
(B[m[32m+                                                    - char_prefix[i_orig])
(B[m[32m+                                                    as usize;
(B[m                                                 try_update_dp(
                                                     &mut dp,
                                                     i_orig,
Diff in <REPO>/crates/contextra-text/tests/wand_tie_break_threshold.rs:184:
 
     // (ii) Tie-break rule: Smaller DocId comes first
     #[allow(clippy::cast_possible_truncation)]
[31m-    let returned_doc_ids: Vec<u64> = wand_results.iter().map(|(id, _)| id.inner() as u64).collect();
(B[m[32m+    let returned_doc_ids: Vec<u64> = wand_results
(B[m[32m+        .iter()
(B[m[32m+        .map(|(id, _)| id.inner() as u64)
(B[m[32m+        .collect();
(B[m     assert_eq!(
         returned_doc_ids,
         vec![10, 20, 30],
Diff in <REPO>/crates/contextra-text/tests/wand_tie_break_threshold.rs:262:
     assert_eq!(wand_results, reference);
 
     #[allow(clippy::cast_possible_truncation)]
[31m-    let doc_ids: Vec<u64> = wand_results.iter().map(|(id, _)| id.inner() as u64).collect();
(B[m[32m+    let doc_ids: Vec<u64> = wand_results
(B[m[32m+        .iter()
(B[m[32m+        .map(|(id, _)| id.inner() as u64)
(B[m[32m+        .collect();
(B[m     assert_eq!(
         doc_ids,
         vec![5, 10, 20],
Diff in <REPO>/crates/contextra-types/src/erasure.rs:348:
     ///
     /// # Crash
     /// Reine Konstruktion ohne Seiteneffekte.
[31m-    pub const fn new(
(B[m[31m-        gated: bool,
(B[m[31m-        purged: bool,
(B[m[31m-        crypto_erased: bool,
(B[m[31m-    ) -> Result<Self, ErasureError> {
(B[m[32m+    pub const fn new(gated: bool, purged: bool, crypto_erased: bool) -> Result<Self, ErasureError> {
(B[m         if (purged || crypto_erased) && !gated {
             return Err(ErasureError::InvalidTransition);
         }
Diff in <REPO>/crates/contextra-types/src/erasure.rs:717:
 impl From<ErasureError> for ContextraError {
     fn from(err: ErasureError) -> Self {
         match err {
[31m-            ErasureError::Busy { .. } => {
(B[m[31m-                ContextraError::Storage("erasure worker busy".to_string())
(B[m[31m-            }
(B[m[32m+            ErasureError::Busy { .. } => ContextraError::Storage("erasure worker busy".to_string()),
(B[m             ErasureError::Io(_) => ContextraError::Storage("erasure io error".to_string()),
             ErasureError::InsufficientSpace { .. } => {
                 ContextraError::Storage("erasure insufficient space".to_string())
Diff in <REPO>/crates/contextra-types/tests/erasure_types.rs:349:
     // 10: Quarantined
     let expected_allowed: [[bool; 11]; 11] = [
         // To: Req, Pla, Gat, Gtd, Key, Prg, Ver, Sea, Cmp, Fai, Qua
[31m-        [false, true, false, false, false, false, false, false, false, true, false], // 0 Requested
(B[m[31m-        [false, false, true, false, false, false, false, false, false, true, false], // 1 Planned
(B[m[31m-        [false, false, false, true, false, false, false, false, false, true, false], // 2 Gating
(B[m[31m-        [false, false, false, false, true, true, false, false, false, false, false], // 3 Gated
(B[m[31m-        [false, false, false, false, false, true, false, false, false, false, false], // 4 KeysDestroying
(B[m[31m-        [false, false, false, false, false, false, true, false, false, true, false], // 5 Purging
(B[m[31m-        [false, false, false, false, false, true, false, true, false, true, false], // 6 Verifying
(B[m[31m-        [false, false, false, false, false, false, false, false, true, false, false], // 7 Sealed
(B[m[31m-        [false, false, false, false, false, false, false, false, false, false, false], // 8 Completed
(B[m[31m-        [false, false, false, false, false, true, true, false, false, false, true], // 9 Failed
(B[m[31m-        [false, false, false, false, false, true, false, false, false, false, false], // 10 Quarantined
(B[m[32m+        [
(B[m[32m+            false, true, false, false, false, false, false, false, false, true, false,
(B[m[32m+        ], // 0 Requested
(B[m[32m+        [
(B[m[32m+            false, false, true, false, false, false, false, false, false, true, false,
(B[m[32m+        ], // 1 Planned
(B[m[32m+        [
(B[m[32m+            false, false, false, true, false, false, false, false, false, true, false,
(B[m[32m+        ], // 2 Gating
(B[m[32m+        [
(B[m[32m+            false, false, false, false, true, true, false, false, false, false, false,
(B[m[32m+        ], // 3 Gated
(B[m[32m+        [
(B[m[32m+            false, false, false, false, false, true, false, false, false, false, false,
(B[m[32m+        ], // 4 KeysDestroying
(B[m[32m+        [
(B[m[32m+            false, false, false, false, false, false, true, false, false, true, false,
(B[m[32m+        ], // 5 Purging
(B[m[32m+        [
(B[m[32m+            false, false, false, false, false, true, false, true, false, true, false,
(B[m[32m+        ], // 6 Verifying
(B[m[32m+        [
(B[m[32m+            false, false, false, false, false, false, false, false, true, false, false,
(B[m[32m+        ], // 7 Sealed
(B[m[32m+        [
(B[m[32m+            false, false, false, false, false, false, false, false, false, false, false,
(B[m[32m+        ], // 8 Completed
(B[m[32m+        [
(B[m[32m+            false, false, false, false, false, true, true, false, false, false, true,
(B[m[32m+        ], // 9 Failed
(B[m[32m+        [
(B[m[32m+            false, false, false, false, false, true, false, false, false, false, false,
(B[m[32m+        ], // 10 Quarantined
(B[m     ];
 
     for (from, row) in states.iter().zip(expected_allowed.iter()) {
Diff in <REPO>/crates/contextra-types/tests/erasure_types.rs:392:
     .gate_active());
     assert!(!ErasureState::Completed.gate_active());
 
[31m-    assert_eq!(ErasureState::KeysDestroying.reached(), ErasureState::Gated.reached());
(B[m[32m+    assert_eq!(
(B[m[32m+        ErasureState::KeysDestroying.reached(),
(B[m[32m+        ErasureState::Gated.reached()
(B[m[32m+    );
(B[m     assert!(ErasureState::Sealed.reached().purged);
     assert!(ErasureState::Completed.reached().purged);
 }
Diff in <REPO>/crates/contextra-types/tests/erasure_types.rs:474:
         (ErasureError::InvalidTransition, LayerErrorKind::Permanent),
         (ErasureError::JournalPoisoned, LayerErrorKind::Poisoned),
         (ErasureError::LedgerCorrupt, LayerErrorKind::Permanent),
[31m-        (
(B[m[31m-            ErasureError::Busy { active: 4 },
(B[m[31m-            LayerErrorKind::Retryable,
(B[m[31m-        ),
(B[m[32m+        (ErasureError::Busy { active: 4 }, LayerErrorKind::Retryable),
(B[m         (
             ErasureError::InsufficientSpace {
                 needed: 100,
```

## `clippy` - FAIL

error: use of deprecated tuple variant `contextra_types::ContextraError::GraphRepairFailed`: Indexspezifische Fehler gehören in das Crate contextra-vector | error: casting `usize` to `u32` may truncate the value on targets with 64-bit wide pointers | error: doc list item without indentation

```
    |                                             ^^^^^^^^^^^^
    |
    = help: consider using `.get(n..m)` or `.get_mut(n..m)` instead
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#indexing_slicing

error: slicing may panic
   --> crates/contextra-crypto/src/kdf.rs:224:32
    |
224 |             u32::from_be_bytes(bytes[10..14].try_into().map_err(|_| {
    |                                ^^^^^^^^^^^^^
    |
    = help: consider using `.get(n..m)` or `.get_mut(n..m)` instead
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#indexing_slicing

error: slicing may panic
   --> crates/contextra-crypto/src/kdf.rs:228:32
    |
228 |             u32::from_be_bytes(bytes[14..18].try_into().map_err(|_| {
    |                                ^^^^^^^^^^^^^
    |
    = help: consider using `.get(n..m)` or `.get_mut(n..m)` instead
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#indexing_slicing

error: slicing may panic
   --> crates/contextra-crypto/src/kdf.rs:233:32
    |
233 |             u32::from_be_bytes(bytes[18..22].try_into().map_err(|_| {
    |                                ^^^^^^^^^^^^^
    |
    = help: consider using `.get(n..m)` or `.get_mut(n..m)` instead
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#indexing_slicing

error: slicing may panic
   --> crates/contextra-crypto/src/kdf.rs:257:20
    |
257 |         let salt = bytes[MIN_HEADER_LEN..MIN_HEADER_LEN + salt_len].to_vec();
    |                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: consider using `.get(n..m)` or `.get_mut(n..m)` instead
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#indexing_slicing

error: doc list item without indentation
  --> crates/contextra-crypto/src/kv_shredding.rs:16:5
   |
16 | //! Envelope encryption and thread-safe key registry for KV crypto-shredding.
   |     ^
   |
   = help: if this is supposed to be its own paragraph, add a blank line
   = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#doc_lazy_continuation
help: indent this line
   |
16 | //!   Envelope encryption and thread-safe key registry for KV crypto-shredding.
   |     ++

error: doc list item without indentation
  --> crates/contextra-crypto/src/revocation_log.rs:18:5
   |
18 | //! Persistierter Ed25519-signierter Append-Only Widerrufslog (v17 Teil 16.1).
   |     ^
   |
   = help: if this is supposed to be its own paragraph, add a blank line
   = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#doc_lazy_continuation
help: indent this line
   |
18 | //!   Persistierter Ed25519-signierter Append-Only Widerrufslog (v17 Teil 16.1).
   |     ++

error: doc list item without indentation
  --> crates/contextra-crypto/src/wal_completeness.rs:15:5
   |
15 | //! Modul zur Verifikation der WAL-Ketten-Vollständigkeit.
   |     ^
   |
   = help: if this is supposed to be its own paragraph, add a blank line
   = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#doc_lazy_continuation
help: indent this line
   |
15 | //!   Modul zur Verifikation der WAL-Ketten-Vollständigkeit.
   |     ++

error: doc list item without indentation
  --> crates/contextra-crypto/src/wal_crypto.rs:19:5
   |
19 | //! Encryption at Rest layer for LSM/WAL components (WP-3.2)
   |     ^
   |
   = help: if this is supposed to be its own paragraph, add a blank line
   = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#doc_lazy_continuation
help: indent this line
   |
19 | //!   Encryption at Rest layer for LSM/WAL components (WP-3.2)
   |     ++

error: casting `usize` to `u32` may truncate the value on targets with 64-bit wide pointers
   --> crates/contextra-crypto/src/wal_crypto.rs:442:25
    |
442 |             mac.update(&(entry.key.len() as u32).to_le_bytes());
    |                         ^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: if this is intentional allow the lint with `#[allow(clippy::cast_possible_truncation)]` ...
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#cast_possible_truncation
help: ... or use `try_from` and handle the error accordingly
    |
442 -             mac.update(&(entry.key.len() as u32).to_le_bytes());
442 +             mac.update(&u32::try_from(entry.key.len()).to_le_bytes());
    |

error: casting `usize` to `u32` may truncate the value on targets with 64-bit wide pointers
   --> crates/contextra-crypto/src/wal_crypto.rs:444:25
    |
444 |             mac.update(&(entry.value.len() as u32).to_le_bytes());
    |                         ^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: if this is intentional allow the lint with `#[allow(clippy::cast_possible_truncation)]` ...
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#cast_possible_truncation
help: ... or use `try_from` and handle the error accordingly
    |
444 -             mac.update(&(entry.value.len() as u32).to_le_bytes());
444 +             mac.update(&u32::try_from(entry.value.len()).to_le_bytes());
    |

error: casting `usize` to `u32` may truncate the value on targets with 64-bit wide pointers
   --> crates/contextra-crypto/src/wal_crypto.rs:449:25
    |
449 |             mac.update(&(entry.key.len() as u32).to_le_bytes());
    |                         ^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: if this is intentional allow the lint with `#[allow(clippy::cast_possible_truncation)]` ...
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#cast_possible_truncation
help: ... or use `try_from` and handle the error accordingly
    |
449 -             mac.update(&(entry.key.len() as u32).to_le_bytes());
449 +             mac.update(&u32::try_from(entry.key.len()).to_le_bytes());
    |

error: doc list item without indentation
   --> crates/contextra-crypto/src/wal_crypto.rs:490:9
    |
490 |     /// Verifiziert und aktualisiert die HMAC-Kette im V2-Format (Rückwärtskompatibilität).
    |         ^
    |
    = help: if this is supposed to be its own paragraph, add a blank line
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#doc_lazy_continuation
help: indent this line
    |
490 |     ///   Verifiziert und aktualisiert die HMAC-Kette im V2-Format (Rückwärtskompatibilität).
    |         ++

error: could not compile `contextra-crypto` (lib) due to 34 previous errors
warning: build failed, waiting for other jobs to finish...
error: using `contains()` instead of `iter().any()` is more efficient
   --> crates/contextra-testkit/src/canary.rs:250:28
    |
250 |         .filter(|encoded| !originals.iter().any(|needle| *needle == encoded.as_slice()))
    |                            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ help: try: `originals.contains(&encoded.as_slice())`
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#manual_contains
    = note: `-D clippy::manual-contains` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::manual_contains)]`

error: this boolean expression can be simplified
   --> crates/contextra-testkit/src/fault_vfs.rs:253:12
    |
253 |         if !exists && !(options.create || options.create_new) {
    |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ help: try: `!(exists || options.create || options.create_new)`
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#nonminimal_bool
    = note: `-D clippy::nonminimal-bool` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::nonminimal_bool)]`

error: use of a disallowed method `std::env::var`
  --> crates/contextra-testkit/src/bench_support.rs:18:25
   |
18 |     let allow_fast_fs = std::env::var("CONTEXTRA_BENCH_ALLOW_FAST_FS").as_deref() == Ok("1");
   |                         ^^^^^^^^^^^^^
   |
   = note: P28: Umgebungsvariablen nicht in Kernlogik.
   = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#disallowed_methods
   = note: `-D clippy::disallowed-methods` implied by `-D warnings`
   = help: to override `-D warnings` add `#[allow(clippy::disallowed_methods)]`

error: use of a disallowed method `std::env::var_os`
  --> crates/contextra-testkit/src/bench_support.rs:48:25
   |
48 |     if let Some(path) = std::env::var_os("BENCH_DATA_DIR") {
   |                         ^^^^^^^^^^^^^^^^
   |
   = note: P28: Umgebungsvariablen nicht in Kernlogik.
   = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#disallowed_methods

error: use of a disallowed method `std::time::Instant::now`
  --> crates/contextra-testkit/src/bench_support.rs:87:21
   |
87 |         let start = Instant::now();
   |                     ^^^^^^^^^^^^
   |
   = note: P28: Zeit nur über Clock-Port. Verwende contextra_ports::clock::Clock.
   = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#disallowed_methods

error: could not compile `contextra-testkit` (lib) due to 5 previous errors
```

## `deny` - FAIL

error[unmaintained]: Bincode is unmaintained | error[vulnerability]: Scalar Multiplication Arithmetic Bug in AVX-512 Backend | error[unmaintained]: fxhash - no longer maintained

```
                 ├── (dev) contextra-db v0.1.0
                 │   ├── contextra v0.1.0
                 │   │   └── contextra-mcp v0.1.0 (*)
                 │   └── contextra-bench v0.1.0 (*)
                 └── contextra-engine v0.1.0
                     └── contextra-db v0.1.0 (*)

error[unmaintained]: fxhash - no longer maintained
   ┌─ <REPO>/Cargo.lock:96:1
   │
96 │ fxhash 0.2.1 registry+https://github.com/rust-lang/crates.io-index
   │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ unmaintained advisory detected
   │
   ├ ID: RUSTSEC-2025-0057
   ├ Advisory: https://rustsec.org/advisories/RUSTSEC-2025-0057
   ├ The fxhash crate is no longer maintained.
     
     The repository is stale and owner is no longer active on GitHub.
     
     Please take a look at [rustc-hash](https://github.com/rust-lang/rustc-hash) instead.
     ```
   ├ Announcement: https://github.com/cbreeden/fxhash/issues/20
   ├ Solution: No safe upgrade is available!
   ├ fxhash v0.2.1
     └── sled v0.34.7
         └── (dev) contextra-bench v0.1.0

error[unsound]: Potential use-after-free due to lack of panic safety in `LruCache::pop()`
    ┌─ <REPO>/Cargo.lock:121:1
    │
121 │ lru 0.16.4 registry+https://github.com/rust-lang/crates.io-index
    │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ unsound advisory detected
    │
    ├ ID: RUSTSEC-2026-0253
    ├ Advisory: https://rustsec.org/advisories/RUSTSEC-2026-0253
    ├ `LruCache::pop()` in `lru` was not panic-safe. If the `Drop` implementation of a stored key panics during `pop()`, `self.detach()` is never called, leaving dangling pointers in the internal doubly-linked list.
      
      A subsequent cache operation that triggers eviction can then dereference these dangling pointers:
      - The node is freed from the map, but remains linked in the LRU list due to the skipped `detach()` call
      - When a new insertion causes eviction, the LRU traversal encounters the dangling pointer
      - This results in a write to already-freed memory during the eviction process
      
      ## Impact
      
      - **CWE-416 (Use-After-Free):** memory corruption when subsequent cache operations access freed node pointers in the linked list
      - **CWE-415 (Double Free):** potential heap corruption when the same memory is freed multiple times
      
      Both types of undefined behavior can be invoked in safe Rust, but only if unwinding panics are enabled and `std::panic::catch_unwind` is used with key types that have potentially-panicking `Drop` implementations.
      
      ## Fix
      
      Fixed in `lru` 0.18.2 by detaching the node from the linked list before freeing it and dropping the key ([lru-rs#238](https://github.com/jeromefroe/lru-rs/pull/238)).
    ├ Announcement: https://github.com/jeromefroe/lru-rs/pull/238
    ├ Solution: Upgrade to >=0.18.2 (try `cargo update -p lru`)
    ├ lru v0.16.4
      ├── contextra-crypto v0.1.0
      │   ├── contextra-mcp v0.1.0
      │   └── contextra-store v0.1.0
      │       ├── contextra-bench v0.1.0
      │       ├── (dev) contextra-db v0.1.0
      │       │   ├── contextra v0.1.0
      │       │   │   └── contextra-mcp v0.1.0 (*)
      │       │   └── contextra-bench v0.1.0 (*)
      │       └── contextra-engine v0.1.0
      │           └── contextra-db v0.1.0 (*)
      └── contextra-store v0.1.0 (*)

error[unsound]: `AsyncFd::new` and related constructors violate I/O safety
    ┌─ <REPO>/Cargo.lock:201:1
    │
201 │ tokio 1.53.1 registry+https://github.com/rust-lang/crates.io-index
    │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ unsound advisory detected
    │
    ├ ID: RUSTSEC-2026-0386
    ├ Advisory: https://rustsec.org/advisories/RUSTSEC-2026-0386
    ├ `tokio::io::unix::AsyncFd` provides safe constructors (`new`, `with_interest`, `try_new`, and `try_with_interest`) that accept any `T: AsRawFd` rather than requiring proof of ownership or validity of the file descriptor. Because `RawFd` implements `AsRawFd`, safe code can construct an `AsyncFd` from an arbitrary or closed file descriptor, or close/replace the underlying file descriptor while the `AsyncFd` is still alive.
      
      This violates I/O safety in two ways:
      
      1. `AsyncFd<T>` implements `AsFd` for all `T: AsRawFd` by calling `BorrowedFd::borrow_raw(self.as_raw_fd())`, allowing safe code to obtain an arbitrary `BorrowedFd<'_>` without owning the file descriptor.
      2. Tokio's I/O driver stores a pointer to an internal allocation in the `epoll`/`kqueue` user data for registered file descriptors. If the underlying file descriptor is duplicated and then closed while an `AsyncFd` is alive, and the OS reuses that file descriptor number for a another IO resource on the same runtime, dropping the first `AsyncFd` deregisters the reused file descriptor number and frees the first while the original file description remains registered in `epoll`, leading to a use-after-free when a readiness event fires.
      
      Starting in Tokio 1.51.6, 1.53.3, and 1.54.0, `AsyncFd::new`, `AsyncFd::with_interest`, `AsyncFd::try_new`, and `AsyncFd::try_with_interest` are deprecated in favor of the `unsafe` constructors `AsyncFd::register` and `AsyncFd::register_with_interest`. Callers must ensure that the file descriptor remains valid, open, and unchanged for the lifetime of the `AsyncFd`.
    ├ Announcement: https://github.com/tokio-rs/tokio/pull/8587
    ├ Solution: Upgrade to >=1.51.6, <1.52.0 OR >=1.53.3 (try `cargo update -p tokio`)
    ├ tokio v1.53.1
      ├── contextra v0.1.0
      │   └── contextra-mcp v0.1.0
      ├── contextra-bench v0.1.0
      ├── contextra-checkpoint v0.1.0
      │   ├── (dev) contextra-db v0.1.0
      │   │   ├── contextra v0.1.0 (*)
      │   │   └── contextra-bench v0.1.0 (*)
      │   └── contextra-engine v0.1.0
      │       └── contextra-db v0.1.0 (*)
      ├── (dev) contextra-crypto v0.1.0
      │   ├── contextra-mcp v0.1.0 (*)
      │   └── contextra-store v0.1.0
      │       ├── contextra-bench v0.1.0 (*)
      │       ├── (dev) contextra-db v0.1.0 (*)
      │       └── contextra-engine v0.1.0 (*)
      ├── (dev) contextra-db v0.1.0 (*)
      ├── (dev) contextra-engine v0.1.0 (*)
      ├── (dev) contextra-graph v0.1.0
      │   ├── (dev) contextra-db v0.1.0 (*)
      │   └── contextra-engine v0.1.0 (*)
      ├── contextra-mcp v0.1.0 (*)
      ├── (dev) contextra-ports v0.1.0
      │   ├── contextra v0.1.0 (*)
      │   ├── contextra-bench v0.1.0 (*)
      │   ├── contextra-checkpoint v0.1.0 (*)
      │   ├── contextra-crypto v0.1.0 (*)
      │   ├── contextra-db v0.1.0 (*)
      │   ├── contextra-engine v0.1.0 (*)
      │   ├── contextra-graph v0.1.0 (*)
      │   ├── contextra-mcp v0.1.0 (*)
      │   ├── contextra-mvcc v0.1.0
      │   │   ├── contextra-engine v0.1.0 (*)
      │   │   └── contextra-store v0.1.0 (*)
      │   ├── contextra-rank v0.1.0
      │   │   ├── contextra-bench v0.1.0 (*)
      │   │   ├── (dev) contextra-db v0.1.0 (*)
      │   │   ├── contextra-engine v0.1.0 (*)
      │   │   └── contextra-mcp v0.1.0 (*)
      │   ├── contextra-store v0.1.0 (*)
      │   ├── contextra-testkit v0.1.0
      │   │   ├── (dev) contextra-checkpoint v0.1.0 (*)
      │   │   ├── (dev) contextra-crypto v0.1.0 (*)
      │   │   ├── (dev) contextra-db v0.1.0 (*)
      │   │   ├── (dev) contextra-durable-fs v0.1.0
      │   │   ├── (dev) contextra-engine v0.1.0 (*)
      │   │   ├── (dev) contextra-mvcc v0.1.0 (*)
      │   │   ├── (dev) contextra-store v0.1.0 (*)
      │   │   └── (dev) contextra-sys v0.1.0
      │   │       ├── (dev) contextra-bench v0.1.0 (*)
      │   │       └── contextra-store v0.1.0 (*)
      │   ├── contextra-text v0.1.0
      │   │   ├── contextra-bench v0.1.0 (*)
      │   │   ├── (dev) contextra-db v0.1.0 (*)
      │   │   └── contextra-engine v0.1.0 (*)
      │   └── contextra-vector v0.1.0
      │       ├── contextra-bench v0.1.0 (*)
      │       ├── (dev) contextra-db v0.1.0 (*)
      │       └── (dev) contextra-engine v0.1.0 (*)
      ├── (dev) contextra-rank v0.1.0 (*)
      ├── (dev) contextra-store v0.1.0 (*)
      ├── (dev) contextra-testkit v0.1.0 (*)
      ├── (dev) contextra-text v0.1.0 (*)
      ├── (dev) contextra-vector v0.1.0 (*)
      ├── criterion v0.5.1
      │   ├── (dev) contextra-bench v0.1.0 (*)
      │   ├── (dev) contextra-checkpoint v0.1.0 (*)
      │   ├── (dev) contextra-crypto v0.1.0 (*)
      │   ├── (dev) contextra-db v0.1.0 (*)
      │   ├── (dev) contextra-durable-fs v0.1.0 (*)
      │   ├── (dev) contextra-graph v0.1.0 (*)
      │   ├── (dev) contextra-mvcc v0.1.0 (*)
      │   ├── (dev) contextra-rank v0.1.0 (*)
      │   ├── (dev) contextra-simd v0.1.0
      │   │   └── contextra-vector v0.1.0 (*)
      │   ├── (dev) contextra-store v0.1.0 (*)
      │   ├── (dev) contextra-sys v0.1.0 (*)
      │   ├── (dev) contextra-testkit v0.1.0 (*)
      │   ├── (dev) contextra-text v0.1.0 (*)
      │   ├── (dev) contextra-types v0.1.0
      │   │   ├── contextra v0.1.0 (*)
      │   │   ├── contextra-bench v0.1.0 (*)
      │   │   ├── contextra-checkpoint v0.1.0 (*)
      │   │   ├── contextra-crypto v0.1.0 (*)
      │   │   ├── contextra-db v0.1.0 (*)
      │   │   ├── contextra-engine v0.1.0 (*)
      │   │   ├── contextra-graph v0.1.0 (*)
      │   │   ├── contextra-mcp v0.1.0 (*)
      │   │   ├── contextra-mvcc v0.1.0 (*)
      │   │   ├── contextra-ports v0.1.0 (*)
      │   │   ├── contextra-rank v0.1.0 (*)
      │   │   ├── contextra-store v0.1.0 (*)
      │   │   ├── contextra-testkit v0.1.0 (*)
      │   │   ├── contextra-text v0.1.0 (*)
      │   │   └── contextra-vector v0.1.0 (*)
      │   └── (dev) contextra-vector v0.1.0 (*)
      └── tokio-util v0.7.19
          ├── contextra-db v0.1.0 (*)
          ├── contextra-engine v0.1.0 (*)
          ├── contextra-mcp v0.1.0 (*)
          └── contextra-store v0.1.0 (*)

warning[advisory-not-detected]: advisory was not encountered
   ┌─ <REPO>/deny.toml:10:6
   │
10 │     "RUSTSEC-2024-0436", # paste
   │      ━━━━━━━━━━━━━━━━━ no crate matched advisory criteria

warning[advisory-not-detected]: advisory was not encountered
   ┌─ <REPO>/deny.toml:11:6
   │
11 │     "RUSTSEC-2026-0285", # rustls
   │      ━━━━━━━━━━━━━━━━━ no crate matched advisory criteria

advisories FAILED, bans ok, licenses ok, sources ok
```

## `audit` - FAIL

error: 1 vulnerability found!

```
$ cargo audit
# cwd=<REPO> wiederholungen=1 timeout=1800s speicherlimit=0.0GiB TMPDIR=<REPO>/evidence/bench-20261201T030735Z-868a64362/tmp

    Fetching advisory database from `https://github.com/RustSec/advisory-db.git`
      Loaded 1591 security advisories (from <HOME>/.cargo/advisory-db)
    Updating crates.io index
    Scanning Cargo.lock for vulnerabilities (252 crate dependencies)
Crate:     curve25519-dalek
Version:   4.1.3
Title:     Scalar Multiplication Arithmetic Bug in AVX-512 Backend
Date:      2026-11-29
ID:        RUSTSEC-2026-0620
URL:       https://rustsec.org/advisories/RUSTSEC-2026-0620
Solution:  Upgrade to >=5.1.0

Crate:     bincode
Version:   1.3.3
Warning:   unmaintained
Title:     Bincode is unmaintained
Date:      2025-12-16
ID:        RUSTSEC-2025-0141
URL:       https://rustsec.org/advisories/RUSTSEC-2025-0141

Crate:     fxhash
Version:   0.2.1
Warning:   unmaintained
Title:     fxhash - no longer maintained
Date:      2025-09-05
ID:        RUSTSEC-2025-0057
URL:       https://rustsec.org/advisories/RUSTSEC-2025-0057

Crate:     instant
Version:   0.1.13
Warning:   unmaintained
Title:     `instant` is unmaintained
Date:      2024-09-01
ID:        RUSTSEC-2024-0384
URL:       https://rustsec.org/advisories/RUSTSEC-2024-0384

Crate:     lru
Version:   0.16.4
Warning:   unsound
Title:     Potential use-after-free due to lack of panic safety in `LruCache::pop()`
Date:      2026-05-12
ID:        RUSTSEC-2026-0253
URL:       https://rustsec.org/advisories/RUSTSEC-2026-0253

Crate:     rustix
Version:   1.1.4
Warning:   unsound
Title:     xattr functions mark unwritten bytes as initialized when given a zero-length buffer
Date:      2026-10-27
ID:        RUSTSEC-2026-0486
URL:       https://rustsec.org/advisories/RUSTSEC-2026-0486

Crate:     scc
Version:   2.4.0
Warning:   unsound
Title:     `Array::insert` violates exception safety if compare function panics, leading to potential Double-Free
Date:      2026-07-06
ID:        RUSTSEC-2026-0205
URL:       https://rustsec.org/advisories/RUSTSEC-2026-0205

Crate:     tokio
Version:   1.53.1
Warning:   unsound
Title:     `AsyncFd::new` and related constructors violate I/O safety
Date:      2026-10-13
ID:        RUSTSEC-2026-0386
URL:       https://rustsec.org/advisories/RUSTSEC-2026-0386

error: 1 vulnerability found!
warning: 7 allowed warnings found
```

## `stress__store` - FAIL

Build der Tests fehlgeschlagen: Timeout/unbekannt

```

$ cargo test --release -p contextra-store --locked --no-fail-fast --features fault-injection,inspect,legacy-wal-key,test-hooks --no-run --lib --test adaptive_compaction_determinism --test adaptive_compaction_regression --test adaptive_compaction_tombstone --test amplification_benchmark --test append_failure_no_deadlock --test blocking_util_pool_measurement --test budget_drift --test campaign_fuzzregress_memtable_concurrent --test campaign_j11_h3 --test campaign_j11_memory_deletion --test campaign_j21_hypotheses --test campaign_j41_store --test campaign_j42_audit --test campaign_prop_lsm_ops --test campaign_stress_store --test chaos_bitflip_sstable --test chaos_dropped_write --test chaos_matrix --test chaos_memory_pressure --test chaos_power_cut --test chaos_task_massacre --test commit_cancel_chain_consistency --test commit_cancellation_atomicity --test commit_core_batch_rollback --test commit_core_cancel_safety --test commit_linger_wp_s10 --test commit_paths_equivalence --test commit_read_lock_concurrency --test commit_rollback_batch_scoped --test compaction_contiguous_selection --test compaction_correctness_and_pinning --test compaction_io_rate_limit --test compaction_key_range_selection --test compaction_merge_operator --test compaction_noncontiguous_shadowing --test compaction_overlap_scan_and_tombstone --test compaction_sst_name_restart --test crash_kill_durability --test crash_prefix_enumeration --test crash_recovery --test determinism_injection_test --test differential_redb --test disk_full_during_write --test docid_128_kv_engine --test durability_mode_feature_gate --test encryption_test --test erasure_canary_matrix --test erasure_kernel_e2e --test executor_starvation_test --test failed_commit_seq_gap_restart --test fault_injection_recovery --test fault_instance_isolation --test filename_uniqueness_test --test flush_crash_simulation --test flush_durability --test flush_mvcc_versions --test flush_recovery_lifecycle --test flush_threshold_boundary --test fsync_syscall_verification --test fsync_timeout_rollback --test group_commit_fault_injection --test group_commit_flush_race --test group_commit_follower_timeout_chain --test group_commit_leader_cancel_chain --test group_commit_overlapping_batch_rollback --test group_commit_stress --test group_commit_test --test group_commit_timeout --test hmac_legacy_key_migration --test loom_gate --test lsm_robustness_fixes --test lsm_storage_merge_operator --test manifest_compaction_audit --test manifest_corruption --test manifest_crash_no_resurrection --test manifest_replace_rank_compat --test memory_only_crash_semantics --test memtable_shard_distribution --test memtable_shard_prefix_distribution --test metrics_sink_test --test model_based_mvcc_flush --test no_direct_fs_in_production --test no_encryption_feature --test no_test_hooks_in_release_api --test observer_blocking_failopen --test observer_deadline_no_runtime_block --test proptest_model_based --test proptest_sstable_zero_copy_block_decode --test read_path_audit --test recovery_fd_exhaustion_regression --test recovery_pending_delete_ordering --test recovery_salt_dirlock --test replay_accepts_seq_gaps --test resource_leaks --test rollback_sstables --test scan_limits_and_ranges --test spec_invariants_agents_sec4 --test ssi_tracked_read_seq_clamp --test ssi_tracked_reads_via_trait --test ssi_unbounded_snapshot_seq --test ssi_write_skew_integration --test sstable_audit --test sstable_block_bloom_fpr --test sstable_format_v2_compat --test sstable_format_v3_to_v4_compat --test tenant_codec_properties --test tenant_scoped_storage --test test_wp02_flush_mvcc_bug --test tmp_file_naming_determinism --test toctou_put_if_absent --test tombstone_scan --test vfs_sstable_recovery_lifecycle --test wal_backpressure --test wal_boundary_and_mutation_hardening --test wal_flusher_rollback --test wal_frame_limits --test wal_fuzzing --test wal_hmac_binding_attack_tests --test wal_hmac_chain_ordering --test wal_hmac_rollback_race --test wal_key_lifecycle --test wal_legacy_key_forced_migration --test wal_legacy_key_migration_store --test wal_legacy_key_retirement_marker --test wal_legacy_key_tests --test wal_legacy_migration_crash --test wal_lifecycle_crash_point_matrix --test wal_no_hmac_replay --test wal_observer --test wal_observer_contract --test wal_observer_integration --test wal_observer_test --test wal_open_heal --test wal_poison_causes --test wal_recovery_runtime_stall --test wal_replay_parity --test wal_robustness --test wal_spec_pending --test wal_systematic_crash --test wal_torn_write_fault_injection --test wal_truncate_ordering --test wal_truncation_and_legacy_isolation
warning: use of deprecated tuple variant `contextra_types::ContextraError::GraphRepairFailed`: Indexspezifische Fehler gehören in das Crate contextra-vector
   --> crates/contextra-crypto/src/deletion_proof/creation.rs:398:40
    |
398 |             return Err(ContextraError::GraphRepairFailed(
    |                                        ^^^^^^^^^^^^^^^^^
    |
    = note: `#[warn(deprecated)]` on by default

warning: `contextra-crypto` (lib) generated 1 warning
   Compiling contextra-store v0.1.0 (<REPO>/crates/contextra-store)
warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
  --> crates/contextra-store/src/scanner/mod.rs:84:39
   |
84 |             contextra_ports::scanner::ScanTarget::new("default", *blake3::hash(key).as_bytes());
   |                                       ^^^^^^^^^^
   |
   = note: `#[warn(deprecated)]` on by default

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
  --> crates/contextra-store/src/scanner/tests.rs:16:32
   |
16 | use contextra_ports::scanner::{ScanTarget, ScanTechnique};
   |                                ^^^^^^^^^^

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
  --> crates/contextra-store/src/scanner/tests.rs:65:18
   |
65 |     let target = ScanTarget::new(format!("t:{}:", tenant_id.inner()), [0xAA; 32]);
   |                  ^^^^^^^^^^

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
   --> crates/contextra-store/src/scanner/tests.rs:207:18
    |
207 |     let target = ScanTarget::new(format!("t:{}:", tenant_id.inner()), [0xBB; 32]);
    |                  ^^^^^^^^^^

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
   --> crates/contextra-store/src/scanner/tests.rs:246:18
    |
246 |     let target = ScanTarget::new(format!("t:{}:", tenant_id.inner()), [0xCC; 32]);
    |                  ^^^^^^^^^^

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
   --> crates/contextra-store/src/scanner/tests.rs:283:26
    |
283 |             let target = ScanTarget::new(format!("t:{}:", tenant_id.inner()), [0xDD; 32]);
    |                          ^^^^^^^^^^

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
   --> crates/contextra-store/src/scanner/tests.rs:317:18
    |
317 |     let target = ScanTarget::new(format!("t:{}:", tenant_id.inner()), [0xEE; 32]);
    |                  ^^^^^^^^^^

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
   --> crates/contextra-store/src/scanner/tests.rs:366:18
    |
366 |     let target = ScanTarget::new("t:99:".to_string(), [0x99; 32]);
    |                  ^^^^^^^^^^

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
   --> crates/contextra-store/src/scanner/tests.rs:408:18
    |
408 |     let target = ScanTarget::new("t:42:".to_string(), [0x42; 32]);
    |                  ^^^^^^^^^^

warning: use of deprecated associated function `contextra_ports::TenantId::new`: Nutze TenantId::try_new() oder TenantId::SYSTEM — new() umgeht INV-TENANT-1 und wird in einer künftigen Version entfernt.
  --> crates/contextra-store/src/scanner/mod.rs:86:40
   |
86 |             contextra_types::TenantId::new(0),
   |                                        ^^^

warning: `contextra-store` (lib) generated 2 warnings
warning: `contextra-store` (lib test) generated 10 warnings (2 duplicates)
warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
 --> crates/contextra-store/tests/determinism_injection_test.rs:9:46
  |
9 | use contextra_ports::scanner::{LayerScanner, ScanTarget, ScanTechnique};
  |                                              ^^^^^^^^^^
  |
  = note: `#[warn(deprecated)]` on by default

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
   --> crates/contextra-store/tests/determinism_injection_test.rs:136:18
    |
136 |     let target = ScanTarget::new("tenant_system", [0x42; 32]);
    |                  ^^^^^^^^^^

warning: `contextra-store` (test "determinism_injection_test") generated 2 warnings
warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
  --> crates/contextra-store/tests/erasure_kernel_e2e.rs:12:32
   |
12 | use contextra_ports::scanner::{ScanTarget, ScanTechnique};
   |                                ^^^^^^^^^^
   |
   = note: `#[warn(deprecated)]` on by default

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
   --> crates/contextra-store/tests/erasure_kernel_e2e.rs:448:18
    |
448 |     let target = ScanTarget::new(format!("t:{}:", t_victim.inner()), [0xAA; 32]);
    |                  ^^^^^^^^^^

warning: `contextra-store` (test "erasure_kernel_e2e") generated 2 warnings
warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
  --> crates/contextra-store/tests/erasure_canary_matrix.rs:14:32
   |
14 | use contextra_ports::scanner::{ScanTarget, ScanTechnique};
   |                                ^^^^^^^^^^
   |
   = note: `#[warn(deprecated)]` on by default

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
   --> crates/contextra-store/tests/erasure_canary_matrix.rs:118:18
    |
118 |     let target = ScanTarget::new(format!("t:{}:", tenant.inner()), [id_byte; 32]);
    |                  ^^^^^^^^^^

warning: `contextra-store` (test "erasure_canary_matrix") generated 2 warnings
warning: function `run_differential_large` is never used
   --> crates/contextra-store/tests/differential/redb_operation_sequence.rs:387:10
    |
387 | async fn run_differential_large(ops: Vec<Op>) -> Result<(), TestCaseError> {
    |          ^^^^^^^^^^^^^^^^^^^^^^
    |
    = note: `#[warn(dead_code)]` on by default

warning: enum `SimpleOp` is never used
   --> crates/contextra-store/tests/differential/redb_operation_sequence.rs:643:6
    |
643 | enum SimpleOp {
    |      ^^^^^^^^

warning: function `task_op_strategy` is never used
   --> crates/contextra-store/tests/differential/redb_operation_sequence.rs:650:4
    |
650 | fn task_op_strategy(prefix: u8) -> impl Strategy<Value = SimpleOp> {
    |    ^^^^^^^^^^^^^^^^

warning: function `run_concurrent_differential` is never used
   --> crates/contextra-store/tests/differential/redb_operation_sequence.rs:665:10
    |
665 | async fn run_concurrent_differential(tasks_ops: Vec<Vec<SimpleOp>>) -> Result<(), TestCaseError> {
    |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^

warning: `contextra-store` (test "differential_redb") generated 4 warnings
warning: unused import: `ContextraError`
 --> crates/contextra-store/tests/group_commit_test.rs:7:23
  |
7 | use contextra_types::{ContextraError, TxId};
  |                       ^^^^^^^^^^^^^^
  |
  = note: `#[warn(unused_imports)]` on by default

warning: `contextra-store` (test "group_commit_test") generated 1 warning (run `cargo fix --test "group_commit_test"` to apply 1 suggestion)
warning: use of deprecated method `contextra_store::lsm::DurabilityMode::validate_against_features`: use validate_durability(integrity_chain_required, require_persistence) instead (DEBT-01)
  --> crates/contextra-store/tests/durability_mode_feature_gate.rs:22:35
   |
22 |                 let result = mode.validate_against_features(dp_active, ring);
   |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: `#[warn(deprecated)]` on by default

warning: `contextra-store` (test "durability_mode_feature_gate") generated 1 warning
```

## `stress__vector` - FAIL

Build der Tests fehlgeschlagen: error[E0308]: mismatched types | error: could not compile `contextra-vector` (lib) due to 1 previous error | error: could not compile `contextra-vector` (lib test) due to 1 previous error

```

$ cargo test --release -p contextra-vector --locked --no-fail-fast --features docid-128,experimental-diskann,inspect,ports-compat --no-run --lib --test acorn_hnsw_differential --test acorn_naive_recall --test acorn_selectivity_edge_cases_test --test adaptive_ef_recall --test campaign_hnsw_backoff --test campaign_j23_vector_index --test campaign_j24_test --test campaign_j41_vector --test connectivity_regression --test deleted_nodes_lock_contention --test deletion_ghost_pointer_proptest --test deletion_zeroize_test --test determinism_test --test differential_testing --test diskann_corruption_fallback_test --test diskann_docid128_tombstones --test diskann_fault_injection_test --test diskann_recall_test --test diskann_search_filtered --test distance_determinism --test distance_determinism_test --test docid_128_hnsw --test durable_gate --test durable_save --test filtered_selectivity_recall --test golden_distance_oracle --test header_v4_migration_test --test hnsw_edge_cases --test hnsw_layer_determinism --test hnsw_rebuild_connectivity_test --test hnsw_rebuild_search_consistency --test hnsw_scanner_purge_test --test hnsw_seed_determinism --test hnsw_snapshot_delete_test --test k02_snapshot_rebuild_determinism --test loom_quantizer_race_test --test loom_quantizer_test --test mmap_malformed_data_test --test mmap_neighbor_validation --test mmap_toctou_test --test nan_validation_policy --test nan_validation_test --test partial_rebuild_recall --test partial_rebuild_recall_regression --test partial_rebuild_veto_f02_guard --test persistence_mutation_matrix_test --test poisoning --test proptest_distance_quantize --test quantize_persistence_audit --test quantizer_encapsulation_regression --test rabitq_calibration_recall --test rabitq_recall_calibration --test rabitq_recall_calibration_test --test ram_reduction --test recalibration --test recall --test recall_audit --test recall_vs_brute_force --test reconstruction_attack_test --test rollback --test simd_numerical_audit --test sq8_bias_calibration --test sq8_error_bound_proptest --test sq8_rerank_recall --test vector_candidate_stream
   Compiling contextra-vector v0.1.0 (<REPO>/crates/contextra-vector)
error[E0308]: mismatched types
   --> crates/contextra-vector/src/diskann/vector_index_impl.rs:184:58
    |
184 |         let deleted_count = crate::casting::u64_to_usize(self.inner.tombstones.read().len())?;
    |                             ---------------------------- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `u64`, found `usize`
    |                             |
    |                             arguments to this function are incorrect
    |
note: function defined here
   --> crates/contextra-vector/src/casting.rs:23:8
    |
23  | pub fn u64_to_usize(val: u64) -> Result<usize> {
    |        ^^^^^^^^^^^^ --------
help: you can convert a `usize` to a `u64` and panic if the converted value doesn't fit
    |
184 |         let deleted_count = crate::casting::u64_to_usize(self.inner.tombstones.read().len().try_into().unwrap())?;
    |                                                                                            ++++++++++++++++++++

For more information about this error, try `rustc --explain E0308`.
error: could not compile `contextra-vector` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
error: could not compile `contextra-vector` (lib test) due to 1 previous error
```

## `stress__graph` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

```
test provenance::tests::test_record_provenance_empty_docs ... ok
test purger::tests::test_graph_purger_empty_target ... ok
test session_dag::tests::test_append_step_sequential ... ok
test session_dag::tests::test_children_of_CASE_leaf_node_returns_empty ... ok
test session_dag::tests::test_dag_root_creation ... ok
test session_dag::tests::test_get_node_CASE_existent_and_nonexistent ... ok
test session_dag::tests::test_invalid_parent_branching_fails ... ok
test session_dag::tests::test_linear_append ... ok
test session_dag::tests::test_append_step_concurrent_atomicity ... ok
test session_dag::tests::test_load_CASE_non_existent_namespace_returns_not_found ... ok
test session_dag::tests::test_session_dag_branch_from_arbitrary_node ... ok
test session_dag::tests::test_path_to_head_detects_cycle ... ok
test session_dag::tests::test_serialization_roundtrip_CASE_agent_state_node_and_dag_edge ... ok
test session_dag::tests::test_load_CASE_corrupt_data_returns_serialization_error ... ok
test csr::tests::persistence_tests::test_prop_add_edge_rollback_no_index_growth ... ok
test session_dag::tests::test_new_CASE_empty_and_unicode_strings ... ok
test session_dag::tests::test_session_dag_survives_restart ... ok
test session_dag::tests::test_set_active_head ... ok
test session_dag::tests::test_set_active_head_invalid_node_returns_error ... ok
test tl_hfd::lovasz::tests::test_lovasz_extension_basic ... ok
test tl_hfd::lovasz::tests::test_lovasz_extension_equal_x ... ok
test tl_hfd::params::tests::test_default_params_valid ... ok
test tl_hfd::lovasz::tests::test_lovasz_tie_breaker ... ok
test tl_hfd::tests::test_thresholded_local_hfd_diagnostic_path ... ok
test tl_hfd::lovasz::tests::test_truncation ... ok
test tl_hfd::params::tests::test_invalid_params ... ok
test session_dag::tests::test_append_step_CASE_oversized_prompt_returns_invalid_input ... ok
test community::tests::test_prop_community_detection_every_node_assigned ... ok
test ppr::tests::algo_tests::test_prop_ppr_rank_mass_conservation ... ok
test session_dag::tests::test_path_to_head_depth_limit ... ok
test ppr::tests::algo_tests::test_auto_ppr_cost_model_few_seeds_large_graph_selects_forward_push ... ok
test community::tests::test_prop_community_detection_never_panics ... ok
test csr::tests::bitemporal_tests::test_rcu_concurrent_readers_never_block_during_compaction ... ok
test csr::tests::graph_index_tests::test_hub_node_1m_neighbors_bfs_capped ... ok
test ppr::tests::context_tests::test_forward_push_performance_benchmark_vs_dense ... FAILED

failures:

---- csr::tests::basic_tests::test_sentinel_txid_zero_debug_assert_panics stdout ----
note: test did not panic as expected at crates/contextra-graph/src/csr/tests/basic_tests.rs:605:10
---- csr::tests::basic_tests::test_wallclock_txid_debug_assert_panics stdout ----
note: test did not panic as expected at crates/contextra-graph/src/csr/tests/basic_tests.rs:586:10
---- ppr::tests::context_tests::test_forward_push_performance_benchmark_vs_dense stdout ----
PPR Benchmark (5 seeds on 50,000 nodes): Forward-Push = 1.29ms, Dense = 3.31ms, Speedup = 2.56x

thread 'ppr::tests::context_tests::test_forward_push_performance_benchmark_vs_dense' panicked at crates/contextra-graph/src/ppr/tests/context_tests.rs:780:5:
Forward-push must achieve significant speedup over dense power iteration (expected >= 50x, got 2.56x)
stack backtrace:
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.


failures:
    csr::tests::basic_tests::test_sentinel_txid_zero_debug_assert_panics
    csr::tests::basic_tests::test_wallclock_txid_debug_assert_panics
    ppr::tests::context_tests::test_forward_push_performance_benchmark_vs_dense

test result: FAILED. 217 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.74s

error: test failed, to rerun pass `-p contextra-graph --lib`
     Running tests/algorithm_test_doubles.rs (target/release/deps/algorithm_test_doubles-5ff12355c7d11ba4)

running 1 test
test test_path_rag_engine_with_mock_double ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/apprh_determinism_permutation.rs (target/release/deps/apprh_determinism_permutation-8b078d01cfef231a)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/apprh_gate_monitor.rs (target/release/deps/apprh_gate_monitor-89d00505c33d81b7)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/apprh_selector_shadow_to_production.rs (target/release/deps/apprh_selector_shadow_to_production-d88918a5717b87f9)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/apprh_tests.rs (target/release/deps/apprh_tests-ce4f704a4db0a1cb)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/budgeted_k_path_hub_entity.rs (target/release/deps/budgeted_k_path_hub_entity-6f91388f5b1afd14)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/community_hyperedges_included_flag.rs (target/release/deps/community_hyperedges_included_flag-f039b02c2ab99d18)

running 1 test
test test_community_hyperedges_included_flag_effect ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/csr_benchmark.rs (target/release/deps/csr_benchmark-7af011ca778a2361)

running 2 tests
test test_add_edge_median_latency_10k_nodes_100k_edges ... ok
test test_csr_delta_buffer_incremental_benchmark ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 19.72s

     Running tests/csr_complexity_bench.rs (target/release/deps/csr_complexity_bench-94ca64cacf3d27ea)

running 2 tests
test bench_amortized_1m_edge_inserts has been running for over 60 seconds
test bench_single_compaction_scaling has been running for over 60 seconds
test bench_single_compaction_scaling ... ok
test bench_amortized_1m_edge_inserts ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 70.07s

     Running tests/dangling_nodes_audit_test.rs (target/release/deps/dangling_nodes_audit_test-3db1af0dd7bd6137)

running 3 tests
test test_ppr_graph_3_group_of_dangling_nodes ... ok
test test_ppr_graph_1_single_dangling_node ... ok
test test_ppr_graph_2_extreme_90_percent_dangling_nodes ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/diffusion_shadow_gate_thresholds.rs (target/release/deps/diffusion_shadow_gate_thresholds-b64ef780ef54f093)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/docid_128_path_rag.rs (target/release/deps/docid_128_path_rag-7f083845c14a02d3)

running 1 test
test test_path_rag_to_rrf_signal_docid_conversion_and_sorting ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/entity_extraction_benchmark.rs (target/release/deps/entity_extraction_benchmark-aa008711d6bc74fd)

running 1 test
test test_measure_entity_extraction_gold_standard ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/entity_extraction_edge_cases.rs (target/release/deps/entity_extraction_edge_cases-0fabfe0007b91066)

running 5 tests
test test_empty_and_whitespace_and_punctuation_only_input ... ok
test test_unicode_umlauts_accents_emojis_and_multilingual ... ok
test test_strict_confidence_boundary_precision ... ok
test test_extraction_determinism_repeated_runs ... ok
test test_very_long_input_stress_and_bounded_execution ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/entity_extraction_tests.rs (target/release/deps/entity_extraction_tests-22b03375fbd061fc)

running 3 tests
test test_confidence_filtering ... ok
test test_ingest_extracted_relations_to_graph ... ok
test test_rule_based_entity_extractor_sample_cases ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/golden_ports_type_compatibility.rs (target/release/deps/golden_ports_type_compatibility-2c63d67eb1c7f580)

running 3 tests
test test_golden_hyperedge_id_serde_bincode_compatibility ... ok
test test_golden_role_binding_serde_bincode_compatibility ... ok
test test_golden_role_id_serde_bincode_compatibility ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/graph_collection_mutation_trait_test.rs (target/release/deps/graph_collection_mutation_trait_test-642d3f97a9bede7c)

running 1 test
test test_csr_graph_collection_mutation_via_dyn_trait ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/graph_persist_robustness.rs (target/release/deps/graph_persist_robustness-98f4c3eae14c9fcf)

running 4 tests
test test_load_from_storage_handles_corrupt_entity_bincode ... ok
test test_load_from_storage_handles_truncated_and_legacy_edge_payloads ... ok
test test_load_from_storage_handles_corrupt_edge_key ... ok
test test_bit_flip_fuzz_simulation_on_serialized_payloads ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/hub_node_benchmark.rs (target/release/deps/hub_node_benchmark-c73808bf76b8bc5e)

running 1 test
test test_hub_node_bfs_scaling_benchmark has been running for over 60 seconds
```

## `stress__sys` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `stress__db` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `stress__engine` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `stress__bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `stress__checkpoint` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `stress__contextra` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `stress__crypto` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `stress__durable-fs` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `stress__mcp` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `stress__ports` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `stress__rank` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `stress__sync` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `stress__testkit` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `stress__text` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `stress__types` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__bench__competitive_kv` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__checkpoint__checkpoint_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__crypto__crypto_benchmarks` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__crypto__deletion_proof_latency_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__durable-fs__fs_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__graph__binary_edge_regression` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__graph__csr_traversal_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__mvcc__mvcc_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__rank__rank_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__simd__simd_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__store__block_cache_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__store__lsm_commit_probe_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__store__lsm_concurrency_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__store__memtable_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__store__redb_comparative_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__store__sstable_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__store__wal_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__sys__sys_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__testkit__testkit_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__text__text_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__types__types_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__vector__acorn_vs_post_filter` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__vector__audit_benchmarks` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__vector__distance_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__vector__distance_nan_impact_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__vector__filtered_search_selectivity_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__vector__flush_threshold_amplification` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__vector__hnsw_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__vector__hnsw_delete_search_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__vector__overfetch_selectivity` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__vector__partial_rebuild_recall_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__vector__sq8_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `harness_build` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `harness_cli_probe` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `harness_synthetisch` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `harness_ann_synthetisch` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `harness_scale__10000` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `harness_scale__20000x768` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `harness_scale__100000` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `loom__crypto` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `loom__engine` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `loom__graph` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `loom__mvcc` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `loom__store` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `loom__sync` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `loom__testkit` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `loom__vector` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `nightly_tooling` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `miri__simd__sb` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `miri__simd__tb` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `san__asan__simd` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `miri__store__sb` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `miri__store__tb` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `miri__store__seeds__campaign_fuzzregress_memtable_concurrent` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `miri__store__seeds__group_commit_flush_race` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `miri__store__seeds__wal_hmac_rollback_race` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `san__asan__store` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `miri__sys__sb` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `miri__sys__tb` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `san__asan__sys` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `san__tsan__engine` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `san__tsan__graph` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `san__tsan__mvcc` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `san__tsan__store` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `san__tsan__vector` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz_tooling` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__crypto__deletion_proof_tamper` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__crypto__deletion_proof_verify_external_fuzz` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__crypto__wal_hmac_chain_verify_fuzz` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__db__rrf_fusion` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__graph__fuzz_graph_persist` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__mcp__fuzz_jsonrpc_parsing` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__mcp__fuzz_prompt_injection_guard` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__store__fuzz_compaction_interleave` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__store__fuzz_manifest_load` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__store__fuzz_memtable_concurrent` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__store__fuzz_recovery_arbitrary_state` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__store__fuzz_sstable_binary_search` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__store__fuzz_sstable_block_footer` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__store__fuzz_tenant_codec` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__store__fuzz_wal_replay` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__store__wal_mutation_chaos` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__store__wal_roundtrip` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__text__fuzz_bm25_tokenize` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__text__fuzz_tokenizer_smoke` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__vector__fuzz_hnsw_persistence` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__vector__hnsw_insert_search` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

