---
name: contextra-rust-guardrails
description: >-
  Use this skill when designing, writing, or refactoring Rust production code,
  concurrency/locks, WAL/filesystem durability, SIMD/FFI unsafe blocks, or
  deterministic tests in Contextra.
---

# Contextra Rust-Guardrails (7 atomare Kategorien)

Abgestimmt auf `Cargo.toml` `[workspace.lints]`, `clippy.toml` und `docs/SPEC.md` §4 (`R-1`–`R-9`).

## 1. Soundness & `unsafe`-Inseln (`R-2`)
- `unsafe` ist ausschließlich in `contextra-sys` und `contextra-simd` erlaubt; alle anderen Crates erzwingen `#![forbid(unsafe_code)]`.
- Jeder `unsafe`-Block trägt unmittelbar davor `// SAFETY:` mit Vorbedingungen, Alignment- und Bounds-Nachweis.
- SIMD/OS-Tests erhalten `#[cfg(not(miri))]` plus Schattentest über den sicheren Scalar-Fallback; keine panikenden `Drop`-Implementierungen.

## 2. Zero-Panic & Fehlerdesign (`R-1`, `R-6`)
- Produktionscode ohne `unwrap()`, `expect()`, `panic!()`, `todo!()`, `unimplemented!()`, `dbg!()` und ohne `[]`-Indexierung (`.get()` / checked Arithmetik nutzen).
- `ContextraError` kompakt halten (Ziel ≤ 24 B, große Fehler-Payloads boxen).
- `Poisoned` und `DurabilityError::DirSyncUnavailable` typsicher durchreichen; Fehler in Recovery/I/O niemals mit `let _ = ...` oder `unwrap_or_default()` verschlucken.

## 3. Nebenläufigkeit, Atomics & Cancel-Safety (`R-5`)
- Snapshot-Sichtbarkeit über `last_applied_seq` mit kausaler `Release`-/`Acquire`-Synchronisation (niemals `u64::MAX` im Query-Pfad).
- Lock-Hierarchie (`lsm/lock_order.rs`) strikt einhalten; keine `parking_lot`-Locks über `.await`-Punkte (`await_holding_lock = deny`).
- Synchrone Cancel-Guards im `Drop` ohne fehlbares `try_lock()` (verhindert Livelocks wie `S-03`).

## 4. Durable-Write-Protokoll & Prüfsummen (`R-4`, `R-8`)
- Atomares Schreiben: `.{ziel}.{pid}.{counter}.tmp` (`create_new`) → `write_all` → `sync_all` → `rename` → `sync_dir` (zentral in `contextra-sys`).
- Nach fehlgeschlagenem `fsync` ist der Handle irreversibel vergiftet (`INV-FSYNC-1`).
- CRC-32 IEEE (`crc32fast`) für WAL/Manifest/SSTable/Vector-Header; `blake3` für Snapshot-Vollintegrität.

## 5. Speicher-, Cache- & Scan-Effizienz (P2)
- `Bytes` statt `Vec<u8>`-Kopien an Port-Grenzen (`StorageEngine`).
- Fixe Arrays als `Box<[T]>`; wiederverwendete Scratch-Buffer per `.clear()` statt Re-Allokation.
- Caches (z. B. `ResidentPostingIndex`) mit explizitem Byte-Budget + LRU-Eviction; Base+Delta statt `Arc::make_mut` auf großen Kollektionen.

## 6. Determinismus & Port-Disziplin (`R-3`, P28)
- Zeit ausschließlich über `Clock`, Zufall über `Rng`, Umgebungsvariablen nicht in Kernlogik (`clippy.toml`).
- Deterministische Strukturen nutzen `BTreeMap`/`BTreeSet` (oder `ahash`, wo Reihenfolge irrelevant ist) statt `std::collections::HashMap`/`HashSet`.
- Ring 0 bleibt strikt frei von `tokio`.

## 7. Test-Engineering (Verifikationsleiter Level 2–4)
- Bugfix immer mit rotem Reproduktionstest beginnen.
- Schreib-/Recovery-Pfade mit `CrashVfs`/`FaultVfs` (`--features fault-injection`) testen.
- Latches, Barrieren oder virtuelle `Clock` statt `sleep()` verwenden (null Timing-Flakes).
- `proptest` (Modelltests gegen Referenz) und `loom` (`RUSTFLAGS="--cfg loom"`) für nebenläufige Invarianten einsetzen.
