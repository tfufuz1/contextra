# Fehlerauszuege (letzte 200 Zeilen je nicht gruenem Schritt)

## `clippy` - FAIL

18/22 Crates gruen; rot: e2e(2), ports(2), store(13), testkit(2)

```
    Checking contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
error: `panic` should not be present in production code
   --> crates/contextra-ports/tests/vfs_io_hinweise.rs:111:9
    |
111 |         panic!("open_direct muss Io(Unsupported) liefern");
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#panic
    = note: requested on the command line with `-D clippy::panic`

error: could not compile `contextra-ports` (test "vfs_io_hinweise") due to 1 previous error

$ cargo clippy -p contextra-simd --no-deps --all-targets --locked -- -D warnings
    Checking contextra-simd v0.1.0 (<REPO>/crates/contextra-simd)
    Finished `dev` profile [unoptimized] target(s) in 3.33s

$ cargo clippy -p contextra-store --no-deps --all-targets --locked --features fault-injection,test-hooks -- -D warnings
    Checking contextra-types v0.1.0 (<REPO>/crates/contextra-types)
    Checking contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
    Checking contextra-sys v0.1.0 (<REPO>/crates/contextra-sys)
    Checking contextra-crypto v0.1.0 (<REPO>/crates/contextra-crypto)
    Checking contextra-testkit v0.1.0 (<REPO>/crates/contextra-testkit)
    Checking contextra-store v0.1.0 (<REPO>/crates/contextra-store)
error: used `expect()` on a `Result` value
  --> crates/contextra-store/tests/scan_alloc.rs:17:19
   |
17 |       let storage = LsmStorage::new(LsmConfig {
   |  ___________________^
18 | |         path: dir.to_path_buf(),
19 | |         ..Default::default()
20 | |     })
21 | |     .await
22 | |     .expect("open");
   | |___________________^
   |
   = note: if this value is an `Err`, it will panic
   = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#expect_used
   = note: requested on the command line with `-D clippy::expect-used`

error: used `expect()` on a `Result` value
  --> crates/contextra-store/tests/scan_alloc.rs:27:13
   |
27 | /             storage
28 | |                 .put(tx, k.as_bytes(), b"wert-wert-wert")
29 | |                 .await
30 | |                 .expect("put");
   | |______________________________^
   |
   = note: if this value is an `Err`, it will panic
   = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#expect_used

error: used `expect()` on a `Result` value
  --> crates/contextra-store/tests/scan_alloc.rs:32:9
   |
32 |         storage.commit(tx).await.expect("commit");
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: if this value is an `Err`, it will panic
   = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#expect_used

error: used `expect()` on a `Result` value
  --> crates/contextra-store/tests/scan_alloc.rs:34:5
   |
34 |     storage.flush().await.expect("flush");
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: if this value is an `Err`, it will panic
   = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#expect_used

error: used `expect()` on a `Result` value
  --> crates/contextra-store/tests/scan_alloc.rs:40:15
   |
40 |     let dir = tempfile::tempdir().expect("tmp");
   |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: if this value is an `Err`, it will panic
   = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#expect_used

error: used `expect()` on a `Result` value
  --> crates/contextra-store/tests/scan_alloc.rs:42:20
   |
42 |     let mut scan = storage.borrowing_scan_probe(b"p/").await.expect("scan");
   |                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: if this value is an `Err`, it will panic
   = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#expect_used

error: used `expect()` on a `Result` value
  --> crates/contextra-store/tests/scan_alloc.rs:46:11
   |
46 |     while scan.advance_lens().expect("advance").is_some() {
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: if this value is an `Err`, it will panic
   = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#expect_used

error: used `expect()` on a `Result` value
  --> crates/contextra-store/tests/scan_alloc.rs:61:15
   |
61 |     let dir = tempfile::tempdir().expect("tmp");
   |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: if this value is an `Err`, it will panic
   = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#expect_used

error: used `expect()` on a `Result` value
  --> crates/contextra-store/tests/scan_alloc.rs:63:20
   |
63 |     let mut scan = storage.borrowing_scan_probe(b"p/").await.expect("scan");
   |                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: if this value is an `Err`, it will panic
   = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#expect_used

error: used `expect()` on a `Result` value
  --> crates/contextra-store/tests/scan_alloc.rs:64:5
   |
64 |     scan.seek(b"p/005000").expect("seek");
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: if this value is an `Err`, it will panic
   = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#expect_used

error: used `expect()` on a `Result` value
  --> crates/contextra-store/tests/scan_alloc.rs:65:13
   |
65 |     assert!(scan.advance_lens().expect("adv").is_some());
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: if this value is an `Err`, it will panic
   = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#expect_used

error: used `expect()` on a `Result` value
  --> crates/contextra-store/tests/scan_alloc.rs:67:13
   |
67 |     assert!(scan.advance_lens().expect("adv").is_some());
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: if this value is an `Err`, it will panic
   = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#expect_used

error: could not compile `contextra-store` (test "scan_alloc") due to 12 previous errors

$ cargo clippy -p contextra-sys --no-deps --all-targets --locked -- -D warnings
    Checking contextra-types v0.1.0 (<REPO>/crates/contextra-types)
    Checking contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
    Checking contextra-testkit v0.1.0 (<REPO>/crates/contextra-testkit)
    Checking contextra-sys v0.1.0 (<REPO>/crates/contextra-sys)
    Finished `dev` profile [unoptimized] target(s) in 6.22s

$ cargo clippy -p contextra-testkit --no-deps --all-targets --locked -- -D warnings
    Checking contextra-types v0.1.0 (<REPO>/crates/contextra-types)
    Checking contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
    Checking contextra-testkit v0.1.0 (<REPO>/crates/contextra-testkit)
error: use of a disallowed method `core::result::Result::ok`
   --> crates/contextra-testkit/tests/fault_fs.rs:181:68
    |
181 |                     let raw = u64::from_le_bytes(c[..8].try_into().ok()?);
    |                                                                    ^^
    |
    = note: D-93: Kein stilles Verwerfen von Fehlern mit .ok(); Fehler weiterreichen oder #[expect(..., reason = "D-93/<kategorie>: ...")] verwenden.
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#disallowed_methods
    = note: `-D clippy::disallowed-methods` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::disallowed_methods)]`

error: could not compile `contextra-testkit` (test "fault_fs") due to 1 previous error

$ cargo clippy -p contextra-text --no-deps --all-targets --locked --features inspect -- -D warnings
    Checking contextra-types v0.1.0 (<REPO>/crates/contextra-types)
    Checking contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
    Checking contextra-text v0.1.0 (<REPO>/crates/contextra-text)
    Finished `dev` profile [unoptimized] target(s) in 15.66s

$ cargo clippy -p contextra-types --no-deps --all-targets --locked -- -D warnings
    Checking contextra-types v0.1.0 (<REPO>/crates/contextra-types)
    Finished `dev` profile [unoptimized] target(s) in 12.19s

$ cargo clippy -p contextra-vector --no-deps --all-targets --locked -- -D warnings
    Checking contextra-types v0.1.0 (<REPO>/crates/contextra-types)
    Checking contextra-sys v0.1.0 (<REPO>/crates/contextra-sys)
    Checking contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
    Checking contextra-simd v0.1.0 (<REPO>/crates/contextra-simd)
    Checking contextra-vector v0.1.0 (<REPO>/crates/contextra-vector)
    Finished `dev` profile [unoptimized] target(s) in 13.18s

$ cargo clippy -p storebench --no-deps --all-targets --locked -- -D warnings
    Checking contextra-types v0.1.0 (<REPO>/crates/contextra-types)
    Checking contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
    Checking contextra-sys v0.1.0 (<REPO>/crates/contextra-sys)
    Checking contextra-crypto v0.1.0 (<REPO>/crates/contextra-crypto)
    Checking contextra-simd v0.1.0 (<REPO>/crates/contextra-simd)
    Checking contextra-vector v0.1.0 (<REPO>/crates/contextra-vector)
    Checking contextra-store v0.1.0 (<REPO>/crates/contextra-store)
    Checking contextra-text v0.1.0 (<REPO>/crates/contextra-text)
    Checking contextra-ingest v0.1.0 (<REPO>/crates/contextra-ingest)
    Checking contextra-engine v0.1.0 (<REPO>/crates/contextra-engine)
    Checking contextra-infer-http v0.1.0 (<REPO>/crates/contextra-infer-http)
    Checking contextra v0.1.0 (<REPO>/crates/contextra)
    Checking storebench v0.1.0 (<REPO>/tools/storebench)
    Finished `dev` profile [unoptimized] target(s) in 15.14s
```

## `arch_gate` - FAIL

error: test failed, to rerun pass `-p contextra-arch-tests --test arch`

```
$ cargo test -p contextra-arch-tests --locked
# cwd=<REPO> wiederholungen=1 timeout=3600s speicherlimit=0.0GiB TMPDIR=<REPO>/evidence/bench-live-check/tmp

    Finished `test` profile [unoptimized] target(s) in 0.25s
     Running unittests src/lib.rs (target/debug/deps/contextra_arch_tests-73e837169dcac153)

running 16 tests
test tests::datumsparser_zaehlt_tage_korrekt ... ok
test tests::ausnahmeliste_ist_gueltig_und_nicht_abgelaufen ... ok
test tests::abgelaufene_und_fehlerhafte_ausnahmen_sind_rot ... ok
test tests::erkennt_aufwaerts_abhaengigkeit ... ok
test tests::erkennt_tokio_in_ring0 ... ok
test tests::erkennt_tooling_dev_dependency_in_produktcrate ... ok
test tests::erlaubt_abwaerts_abhaengigkeit ... ok
test tests::selbstbezug_ist_keine_kante ... ok
test tests::strip_comments_and_strings_ignoriert_falschpositive_und_erhaelt_zeilen ... ok
test tests::capabilities_erkennt_verbotene_interne_abhaengigkeit ... ok
test tests::d93_prueft_geschlossene_kategorien ... ok
test tests::dependency_kinds_werden_gesammelt ... ok
test tests::loader_liest_benchmarks_mit ... ok
test tests::d94_erkennt_u64_max_und_from_wire_verstoesse ... ok
test tests::r3_osrng_gate_erkennt_verstoesse_und_veraltete_eintraege ... ok
test tests::d109_erkennt_sync_all_ausserhalb_sys_und_veraltete_ausnahmen ... ok

test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/arch.rs (target/debug/deps/arch-379962262cd7a49f)

running 22 tests
test ports_ohne_testfeatures_und_vertragsmodule ... ok
test r2_gate_erkennt_verstoesse ... ok
test f15_ports_ohne_config_fingerprint ... ok
test r2_schluesseltypen_ohne_clone_default_serialize ... ok
test engine_hat_keinen_zweiten_tokenizer ... ok
test ring_regeln_gelten ... ok
test capabilities_kanten_gelten ... ok
test v0_red_d94_kein_u64_max_in_seq_pfad ... ignored, V1: S-0 D-94 — Scanner-Treffer (Stand B-16, verifiziert): store memtable.rs, lsm/recovery.rs, lsm/ops/compaction.rs, lsm/actor.rs, wal/mfw5.rs, sstable/reader.rs, txn/pins.rs, txn/buffer.rs; text inverted/index_struct.rs, erasure.rs. Einträge B-503…B-510 (store), B-401/B-402 (text). Das Ausgangsbeispiel insert.rs/export.rs/builder_exec.rs existiert nicht mehr.
test vec_wp01_allow_gate_erkennt_verstoesse ... ok
test ig10_ingest_rueckbau_bleibt_absent ... ok
test vec_wp01_kein_allow_im_produktionscode ... FAILED
test vec_wp10_port_typ_gate_erkennt_verstoesse ... ok
test vec_wp11_async_gate_erkennt_verstoesse ... ok
test vec_wp10_no_local_port_types ... ok
test wp1_abgeschlossene_entfernungen_bleiben_absent ... ok
test vec_wp11_kein_async_im_kern ... ok
test d109_kein_sync_all_ausserhalb_sys ... ok
test d93_expect_kategorien_gelten ... ok
test st15_store_umgebung_nur_injiziert ... FAILED
test r3_osrng_nur_in_allowlist ... ok

# [THERMAL] Pause bei 88.0 C >= 85.0 C

# [THERMAL] Fortgesetzt bei 76.5 C nach 7 s
test d94_from_wire_allowlist_gilt ... ok
test unsafe_nur_in_inseln ... ok

failures:

---- vec_wp01_kein_allow_im_produktionscode stdout ----

thread 'vec_wp01_kein_allow_im_produktionscode' panicked at tests/arch/tests/arch.rs:316:5:
allow-Verstöße:
<REPO>/tests/arch/../../crates/contextra-vector/src/flat.rs:460: #[allow] im Produktionscode
<REPO>/tests/arch/../../crates/contextra-vector/src/hnsw/acorn_filtered.rs:230: #[allow] im Produktionscode
stack backtrace:
   0: __rustc::rust_begin_unwind
   1: core::panicking::panic_fmt
   2: arch::vec_wp01_kein_allow_im_produktionscode
   3: arch::vec_wp01_kein_allow_im_produktionscode::{{closure}}
   4: core::ops::function::FnOnce::call_once
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

---- st15_store_umgebung_nur_injiziert stdout ----

thread 'st15_store_umgebung_nur_injiziert' panicked at tests/arch/tests/arch.rs:100:5:
ST-15 Verstöße:
crates/contextra-store/src/wal/mfw5.rs:926: `SystemClock` nur in io_seam/ (ST-15)
crates/contextra-store/src/wal/mfw5.rs:999: `SystemClock` nur in io_seam/ (ST-15)
stack backtrace:
   0: __rustc::rust_begin_unwind
   1: core::panicking::panic_fmt
   2: arch::st15_store_umgebung_nur_injiziert
   3: arch::st15_store_umgebung_nur_injiziert::{{closure}}
   4: core::ops::function::FnOnce::call_once
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.


failures:
    st15_store_umgebung_nur_injiziert
    vec_wp01_kein_allow_im_produktionscode

test result: FAILED. 19 passed; 2 failed; 1 ignored; 0 measured; 0 filtered out; finished in 8.65s

error: test failed, to rerun pass `-p contextra-arch-tests --test arch`
```

## `gate_docs_consistency` - FAIL

rc=1

```
$ bash -c python3 tools/checks/docs_consistency.py --self-test && python3 tools/checks/docs_consistency.py
# cwd=<REPO> wiederholungen=1 timeout=1800s speicherlimit=0.0GiB TMPDIR=<REPO>/evidence/bench-live-check/tmp

Selbsttest grün: saubere Fixture ohne Befund, 16 Rot-Proben schlagen an.
[K3] docs/WORKSPACE_MAP.md: veraltet gegenüber cargo metadata / capabilities.toml
[K10] Backlog: crates/contextra-ports/BACKLOG.md: B-150 hat unbekannte Evidenz `Umgesetzt, ungetestet (siehe Übergabe)`
[K10] Backlog: crates/contextra-vector/BACKLOG.md: B-354 hat unbekannte Evidenz `Übergabe: Messung durch `tools/bench/bench_all.py` (Modul und 5 Unit-Tests grün, kein Konsument in Index/Bench; Verdrahtung in den Bench ist Teil der Messung, nur echte Werte)`
docs_consistency: 3 Befund(e)
```

## `gate_workspace_map` - FAIL

rc=1

```
$ bash -c python3 tools/extract/generate_workspace_map.py --check
# cwd=<REPO> wiederholungen=1 timeout=1800s speicherlimit=0.0GiB TMPDIR=<REPO>/evidence/bench-live-check/tmp

FEHLER: docs/WORKSPACE_MAP.md ist veraltet. Aktualisieren mit: python3 tools/extract/generate_workspace_map.py
```

