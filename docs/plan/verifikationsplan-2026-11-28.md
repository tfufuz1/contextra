---
title: "Verifikationsplan 2026-11-28 (Miri, Loom, Befundbehebung)"
kind: plan
status: informativ
source: IMPLEMENTIERUNGSPLAN_VERIFIKATION_UND_FIXES_2026-11-28
---

# Verifikationsplan: vollständige Verifikation (Miri, Loom) und Behebung der Befunde

> **Entscheidungsregister (Rev. 3).** Offene Fachfragen dieses Dokuments sind in [Entscheidungsregister](../decisions/README.md) entschieden (Verweise `D-xx`). Wo dieses Dokument noch „offen“ sagt, ist nur die *Ausführung* gemeint.

| | |
|---|---|
| **Bezug** | `docs/BENCHMARK_EVIDENCE_ANALYSE_2026-11-28.md` (Befunde R1–R13) |
| **Stand des Codes** | `HEAD` des Klons (`c93788a02` plus Analysedokument), Messstand `ff2c2a41c` |
| **Zweck** | Konkrete Arbeitspakete mit Dateien, Codeskizzen, Abnahmekriterien und Reihenfolge |
| **Kennzeichnung** | **[B]** im Code oder in der Evidenz belegt · **[H]** Hypothese, vor Umsetzung per genanntem Schritt prüfen |

---

## 0. Kurzfassung

Die Analyse der Evidenz hat die Symptome gezeigt. Beim Lesen von Runner, Loom-Tests und Quelltext sind **drei strukturelle Ursachen** hinzugekommen, die wichtiger sind als jedes einzelne Messergebnis:

1. **Die Loom-Suite prüft Kopien, nicht den Produktionscode. [B]** Von 11 `loom_*`-Testdateien importieren 6 im Store, 1 in `testkit` **keine** Produktionstypen (`grep contextra_` ergibt 0). `loom_group_commit.rs` definiert eine eigene `GroupCommitQueue`. `loom_snapshot_registry.rs` baut ausdrücklich einen `MockSnapshotRegistry` nach, weil die echte `SnapshotRegistry` `parking_lot::Mutex` und `std`-Atomics nutzt, die Loom nicht abfängt. Ein grüner Loom-Lauf sagt damit nichts über die echten Protokolle. Das ist **schlimmer als fehlende Loom-Tests**, weil es Sicherheit vortäuscht.
2. **Miri deckt nur 2 von 8 Crates mit `unsafe` ab. [B]** Der Runner wählt Crates nach `unsafe_island = true` in `capabilities.toml` (`simd`, `sys`). Unsafe-Zeilen im Quelltext: `simd` 277, `sys` 28, **`crypto` 19, `text` 11, `store` 9, `testkit` 6, `engine` 6, `ports` 5**, also 56 Zeilen ohne Miri. Im gesamten Code gibt es **kein `cfg(miri)`**, daher scheitern Tests mit `mlock`, `mmap`, echtem Dateisystem oder großen Schleifen unter Miri zwangsläufig. Der Miri-Schritt war im Lauf zudem `PENDING`.
3. **Die Messinfrastruktur erkennt eigene Fehlerzustände nicht. [B]** Zwei Benches liefen mit dem falschen Harness, der Stress-Runner kennt nur eine feste Feature-Whitelist, es gibt kein Zeitbudget je Target, keine Prüfung des Messmediums (`fsync` in 2,6 µs wurde als PASS gewertet), und der Lauf wurde bei Swap von 12 GiB nicht abgewiesen.

Die Produktdefekte sind dagegen klein und gut eingrenzbar: ein quadratischer Schreibpfad im Graph (Ursache bekannt), und **zwei der drei roten Tests sind vermutlich veraltete oder falsch spezifizierte Tests** statt Produktfehler (siehe 6.2 und 6.4).

### Arbeitspakete im Überblick

| WP | Inhalt | Löst | Aufwand | Phase |
|---|---|---|---:|---|
| **A** | Sync-Fassade `contextra-sync` und echte Loom-Modelle | R6, Loom-Vortäuschung | 8–10 PT | 2–3 |
| **B** | Miri-Abdeckung für alle `unsafe`-Crates | R6 | 5–7 PT | 2 |
| **C** | Runner- und Harness-Reparatur, Messmedium-Gate | R10, R11, R2 | 3–4 PT | 1 |
| **D** | Benchmark-Neuentwurf (LSM, Journal, `sys`, Vector, Recall) | R5, R8, R9, R12 | 4–5 PT | 1–3 |
| **E** | Code- und Testfixes (Graph, Löschtests, Compliance, Mandanten-Drop) | R1, R3, R4, R7 | 6–9 PT | 1–2 |
| **F** | Crash-Konsistenz-Harness (Durability) | R2 echt | 6–8 PT | 3–4 |
| **G** | CI-Pipelines (PR, Nightly, Bench) und Abnahme-Gates | alle | 3–4 PT | 1–4 |

PT = Personentage, grobe Schätzung bei Vorkenntnis des Codes. Summe ≈ 35–47 PT.

---

## 1. Zielbild: was „korrekt und vollständig getestet“ heißt

Eine Aussage über den Speicherkern gilt als belegt, wenn **alle** Zeilen zutreffen:

| Eigenschaft | Werkzeug | Belegt, wenn |
|---|---|---|
| Logik und Funktionsumfang | Unit-/Integrationstests, Proptest | grün in Debug und Release |
| Speichersicherheit in `unsafe` | **Miri** (Stacked und Tree Borrows), ASan | alle `unsafe`-Crates sauber |
| Interleavings kleiner Protokolle | **Loom** auf **Produktionscode** | Modell nutzt echte Typen, Invarianten geprüft |
| Echte Nebenläufigkeit unter Last | Stress (`par`, `t1`, `t2n`), TSan | 0 rot, 0 flaky bei ≥ 20 Wiederholungen |
| Eingabe-Robustheit | `cargo-fuzz` | je Target ≥ 10 min ohne Crash, Corpus gepflegt |
| Crash-Konsistenz | Fault-VFS mit Crash-Zuständen (VER-F) | alle erlaubten Persistenzzustände erholen konsistent |
| Testqualität | `cargo-mutants` auf Garantien-Crates | Mutationsrate laut `mutants-guarantees.toml` |
| Leistung | Criterion auf dediziertem Host | Median-CV < 15 %, Medium validiert, Regressions-Gate |

Jede Zeile bekommt einen **Gate-Schritt**, der rot wird, wenn sie nicht erfüllt ist. Fehlen von Evidenz ist kein stilles `PENDING`, sondern ein Fehler.

---

## 2. VER-A: Sync-Fassade und echte Loom-Modelle

### 2.1 Problem im Detail **[B]**

Produktionscode nutzt: `parking_lot` (Store 56 Stellen, Engine 37, Graph 15, Vector 13, Checkpoint 11, MVCC 10), `std::sync::atomic` (Store 207, Engine 109, Vector 27), `tokio::sync` (Store 111, Engine 13) und `arc_swap` (Graph 13). Loom fängt **nur** `loom::sync`, `loom::thread`, `loom::cell`, `loom::sync::atomic` ab. Deshalb wurden Mock-Strukturen geschrieben. Zusätzlich führt der Runner unter `RUSTFLAGS=--cfg loom` für jedes Crate, dessen `Cargo.toml` das Wort „loom“ enthält, **alle** Tests aus (`cargo test -p <crate> --release`). Unter `cfg(loom)` laufen Nicht-Loom-Tests mit Loom-Primitiven außerhalb von `loom::model` und können panicken.

### 2.2 Neue Crate `contextra-sync` (Ring 0)

Alle zu modellierenden Crates beziehen Synchronisationsprimitive **ausschließlich** aus dieser Fassade. In normalen Builds sind es Re-Exports (Null-Kosten), unter `cfg(loom)` die Loom-Typen.

`crates/contextra-sync/Cargo.toml`

```toml
[package]
name = "contextra-sync"
version.workspace = true
edition.workspace = true

[dependencies]
parking_lot = { workspace = true }
arc-swap    = { workspace = true }

[target.'cfg(loom)'.dependencies]
loom = "0.7"

[lints]
workspace = true
```

`crates/contextra-sync/src/lib.rs` (Skizze, vor Übernahme kompilieren und gegen die genutzten Methoden abgleichen)

```rust
//! Einheitliche Sync-Primitive. Normal: parking_lot/std/arc-swap. Unter `cfg(loom)`: Loom.
#![forbid(unsafe_code)]

#[cfg(not(loom))]
mod imp {
    pub use parking_lot::{Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};
    pub use std::sync::{atomic, Arc};
    pub use std::thread;
    pub use arc_swap::ArcSwap;

    /// Gleiche Schnittstelle wie `loom::cell::UnsafeCell` (`with`/`with_mut`).
    #[derive(Debug, Default)]
    pub struct UnsafeCell<T>(std::cell::UnsafeCell<T>);
    impl<T> UnsafeCell<T> {
        pub const fn new(v: T) -> Self { Self(std::cell::UnsafeCell::new(v)) }
        #[inline] pub fn with<R>(&self, f: impl FnOnce(*const T) -> R) -> R { f(self.0.get()) }
        #[inline] pub fn with_mut<R>(&self, f: impl FnOnce(*mut T) -> R) -> R { f(self.0.get()) }
    }
}

#[cfg(loom)]
mod imp {
    pub use loom::sync::{atomic, Arc, MutexGuard, RwLockReadGuard, RwLockWriteGuard};
    pub use loom::{cell::UnsafeCell, thread};
    use std::ops::Deref;

    /// parking_lot-kompatible API (kein Poisoning) über `loom::sync::Mutex`.
    pub struct Mutex<T>(loom::sync::Mutex<T>);
    impl<T> Mutex<T> {
        pub fn new(v: T) -> Self { Self(loom::sync::Mutex::new(v)) }
        pub fn lock(&self) -> MutexGuard<'_, T> { self.0.lock().expect("loom mutex") }
        pub fn try_lock(&self) -> Option<MutexGuard<'_, T>> { self.0.try_lock().ok() }
    }
    pub struct RwLock<T>(loom::sync::RwLock<T>);
    impl<T> RwLock<T> {
        pub fn new(v: T) -> Self { Self(loom::sync::RwLock::new(v)) }
        pub fn read(&self) -> RwLockReadGuard<'_, T> { self.0.read().expect("loom rwlock") }
        pub fn write(&self) -> RwLockWriteGuard<'_, T> { self.0.write().expect("loom rwlock") }
    }

    /// `ArcSwap` wird von Loom nicht modelliert: als `RwLock<Arc<T>>` nachbilden.
    pub struct ArcSwap<T>(loom::sync::RwLock<Arc<T>>);
    pub struct Guard<T>(Arc<T>);
    impl<T> Deref for Guard<T> { type Target = Arc<T>; fn deref(&self) -> &Arc<T> { &self.0 } }
    impl<T> ArcSwap<T> {
        pub fn new(v: Arc<T>) -> Self { Self(loom::sync::RwLock::new(v)) }
        pub fn load(&self) -> Guard<T> { Guard(self.0.read().expect("loom arcswap").clone()) }
        pub fn store(&self, v: Arc<T>) { *self.0.write().expect("loom arcswap") = v; }
    }
}

pub use imp::*;
```

Entwurfsentscheidungen:

- **Kein `Condvar`** in der Fassade: `parking_lot::Condvar::wait(&mut guard)` und `loom::sync::Condvar::wait(guard)` haben unvereinbare Signaturen. Modellierte Kerne nutzen `Mutex` plus Atomics und `thread::park`, Async-Wartepunkte (`tokio::sync::Notify`) bleiben außerhalb des Kerns (2.4).
- **`ArcSwap::load` liefert in beiden Modi ein `Deref<Target = Arc<T>>`**, damit die Aufrufstellen im Graph (`inner_read()` gibt heute `arc_swap::Guard<Arc<GraphInner>>` zurück) unverändert bleiben.
- **Kosten-Gate:** `ssi_commit_throughput`, `snapshot_registry_register_drop` und `block_cache`-Bench vor und nach der Migration. Median darf nicht um mehr als 3 % schlechter werden (Re-Exports sind `#[inline]`-neutral, trotzdem messen).
- **Layering:** Die Crate muss in `capabilities.toml`, `tests/layering.rs` und `deny.toml` eingetragen werden. Ring 0, keine Abhängigkeit auf andere Contextra-Crates.

### 2.3 Migrationsreihenfolge (klein nach groß)

| Schritt | Crate / Modul | Umfang | Modell (Invariante) |
|---|---|---|---|
| A1 | `contextra-mvcc` `snapshot.rs` | 10 `parking_lot`-Stellen, 3 Atomics | **M1** `min_active_seqno` ist nie größer als der kleinste lebende Snapshot; monoton unter `register`/`drop` |
| A2 | `contextra-engine` `collection/kv_lock.rs` | Loom-Tests liegen schon in `src` | **M6** Sperrreihenfolge, kein Deadlock bei zwei Schlüsselmengen |
| A3 | `contextra-graph` Schreibpfad | `ArcSwap`, `parking_lot` (nach WP-ERA-01) | **M5** Leser sieht nie Kante doppelt oder fehlend über eine Compaction hinweg |
| A4 | `contextra-store` `lsm/group_commit.rs`, `commit.rs`, `flush.rs`, `guard.rs` | Kern extrahieren (2.4) | **M2** Group-Commit, **M3** Sichtbarkeit, **M9** Guard-Rollback |
| A5 | `contextra-store` Memtable-Shards, Block-Cache | 56+207 Stellen, nur die betroffenen Module | **M7** Put/Freeze/Rotation, **M8** Evict gegen Get |
| A6 | `contextra-store` Erasure-Gate, `erasure/gate.rs` | Gate-Setzen gegen Lesen | **M4** nach Gate `G1` liefert kein Leser mehr Daten |
| A7 | `contextra-checkpoint` `hardlink_cloner.rs` | hat schon `cfg(loom)` | **M10** Klon gegen Schreiber |
| A8 | `contextra-engine` `contextra_impl/collections.rs` | `tenant_collections` Insert gegen Remove in `drop_collection_with_erasure` | **M11** nach `Gated` kann kein Handle neu in den Cache gelangen |
| A9 | `RankedMutex` (SPEC WP-STO-07.3, laut Spec offen) | `lsm/lock_order.rs` | **M12** Lock-Rang wird zur Laufzeit geprüft, in Loom erschöpfend |

Jeder Schritt endet mit: (a) Mock gelöscht, (b) Modell importiert echte Typen, (c) Mutationsprobe (2.5).

### 2.4 Store-Kern ohne `tokio` modellierbar machen **[H]**

Loom unterstützt keine `tokio`-Tasks. Der Store ist async (`tokio::sync` 111 Stellen). Lösung nach „Sans-IO“-Muster: Den **Zustandsautomaten** des Group-Commit als synchronen Kern abtrennen, die async-Hülle bleibt dünn.

```rust
// crates/contextra-store/src/lsm/group_commit_core.rs  (neu, nur contextra-sync-Primitive)
pub(crate) enum Role { Leader(Batch), Follower(Ticket) }

pub(crate) struct GroupCommitCore { /* Mutex<Queue>, AtomicU64 next_seq, ... */ }
impl GroupCommitCore {
    /// Reiht eine Anfrage ein; erster Aufrufer einer leeren Queue wird Leader.
    pub(crate) fn enqueue(&self, req: CommitReq) -> Role { /* ... */ }
    /// Leader meldet Ergebnis; weckt alle Follower des Batches (über Ticket-Slots, kein Notify).
    pub(crate) fn complete(&self, batch: Batch, result: BatchResult) { /* ... */ }
    pub(crate) fn poll(&self, t: &Ticket) -> Option<BatchResult> { /* ... */ }
}
```

Die async-Hülle ruft `enqueue`, wartet über `Notify`/Oneshot auf `poll`. Loom modelliert nur den Kern mit 2–3 Threads und prüft: jeder Waiter erhält sein Ergebnis **genau einmal**, kein verlorenes Wecken (Leader beendet vor dem Einreihen des Followers), Reihenfolge der HMAC-Kette entspricht der Commit-Reihenfolge.

Falls die Extraktion für einzelne Module zu invasiv ist, ist **`shuttle`** (zufällige, aber reproduzierbare Schedules, unterstützt async) ein vertretbarer zweiter Weg. Er ersetzt Loom dort nicht, ergänzt es. Entscheidung je Modul in A4, nicht pauschal.

### 2.5 Schutz gegen Rückfall und gegen „grüne Attrappen“

**Gate 1: kein Mock.** `tools/loom_gate.py` (neu, läuft in jeder PR):

```python
#!/usr/bin/env python3
"""Loom-Tests müssen Produktionscode ausüben. Schlägt fehl bei Mock-Nachbauten."""
import re, sys, pathlib
bad = []
for f in pathlib.Path("crates").glob("*/tests/loom_*.rs"):
    src = f.read_text(encoding="utf-8")
    crate = f.parts[1].replace("-", "_")
    if not re.search(rf"\b{crate}::|\bcrate::", src):
        bad.append(f"{f}: importiert keinen Produktionscode aus {crate}")
    if re.search(r"struct\s+(Mock\w+|\w*Model\w*)", src):
        bad.append(f"{f}: definiert Mock-/Model-Struktur statt echter Typen")
scope = pathlib.Path("loom-scope.toml")  # Liste der Module, die nur contextra-sync nutzen dürfen
for line in scope.read_text().splitlines() if scope.exists() else []:
    m = re.match(r'path\s*=\s*"(.+)"', line)
    if m and re.search(r"parking_lot::|std::sync::(atomic|Mutex|RwLock)", pathlib.Path(m[1]).read_text()):
        bad.append(f"{m[1]}: nutzt parking_lot/std::sync direkt statt contextra-sync")
print("\n".join(bad) or "ok"); sys.exit(1 if bad else 0)
```

**Gate 2: Mutationsprobe.** Für jedes Modell existiert ein Test `loom_..._detects_seeded_bug`, der mit `--features seed-bug-<name>` einen absichtlich eingebauten Ordnungsfehler (z. B. `Release`→`Relaxed`, Lock-Reihenfolge vertauscht) einschaltet und **fehlschlagen muss**. So beweist jedes Modell, dass es Fehler überhaupt finden kann.

### 2.6 Loom-Ausführung

```bash
# Nur Modelle, getrenntes Target-Verzeichnis (cfg(loom) invalidiert sonst jeden Cache)
RUSTFLAGS="--cfg loom" CARGO_TARGET_DIR=target/loom \
LOOM_MAX_PREEMPTIONS=2 \
cargo test -p contextra-mvcc --release --locked --lib --test 'loom_*' -- loom
```

Konventionen: Testnamen enthalten `loom`; höchstens 3 Threads je Modell; `LOOM_MAX_PREEMPTIONS=2` in der PR-Pipeline, `3` bis `4` nachts, `LOOM_CHECKPOINT_FILE` bei langen Läufen; Zeitlimit je Crate 20 min (PR) bzw. 90 min (nachts). Der Runner `contextra_full_audit.py` (Zeilen ≈ 1150) wird auf diese Kommandozeile umgestellt statt auf `cargo test -p <crate> --release`.

### 2.7 Abnahme VER-A

1. `tools/loom_gate.py` grün, `loom-scope.toml` listet alle migrierten Module.
2. 12 Modelle M1–M12 laufen gegen Produktionscode.
3. Jedes Modell hat einen Seeded-Bug-Test, der rot wird.
4. Bench-Kostengate (±3 %) bestanden.
5. Alte `Mock*`-Strukturen sind gelöscht.

---

## 3. VER-B: Miri für alle `unsafe`-Crates

### 3.1 Ausgangslage **[B]**

- `unsafe`-Verteilung: `simd` 277, `sys` 28, `crypto` 19, `text` 11, `store` 9, `testkit` 6, `engine` 6, `ports` 5. Nur `simd` und `sys` sind in `capabilities.toml` als `unsafe_island` markiert und damit im Miri-Schritt.
- Kein `cfg(miri)` im Code. Der Runner startet `cargo +nightly miri test -p <crate> --lib` ohne `MIRIFLAGS`.
- `sys_bench` und vermutlich Teile der `sys`-Tests nutzen `mlock` mit `FailClosed` und `mmap` (Datei), die Miri nicht ausführt **[H]**. Beim Einführen mit `cargo miri test -p contextra-sys` prüfen, welche Aufrufe „unsupported operation“ melden.

### 3.2 Toolchain und Scope

```text
tools/nightly-version      # z. B. nightly-2026-11-20, gepinnt; monatlicher Bump-Job
tools/miri-scope.toml      # Liste der Crates; wird gegen den echten unsafe-Bestand geprüft
```

**Scope-Gate** (`tools/miri_scope_gate.py`, in jeder PR): Zählt `unsafe` je Crate (die vorhandenen Werkzeuge `unsafe_boundary_auditor.py` und `tests/unsafe_islands.rs` liefern das Inventar). **Jedes Crate mit `unsafe` muss in `miri-scope.toml` stehen**, sonst rot. Das ersetzt die Handpflege von `unsafe_island` für die Miri-Auswahl.

### 3.3 Läufe

```bash
N=$(cat tools/nightly-version)
rustup toolchain install "$N" --profile minimal -c miri -c rust-src
cargo +$N miri setup

# Pass 1: Stacked Borrows, strikt
MIRIFLAGS="-Zmiri-strict-provenance -Zmiri-symbolic-alignment-check -Zmiri-backtrace=full" \
  cargo +$N miri test -p contextra-simd --lib

# Pass 2: Tree Borrows (strengere/andere Aliasing-Regeln, beide müssen sauber sein)
MIRIFLAGS="-Zmiri-strict-provenance -Zmiri-tree-borrows" \
  cargo +$N miri test -p contextra-simd --lib

# Nebenläufigkeit: viele Seeds, nur Tests mit echten Threads
MIRIFLAGS="-Zmiri-many-seeds=0..16 -Zmiri-strict-provenance" \
  cargo +$N miri test -p contextra-store --test campaign_fuzzregress_memtable_concurrent

# Dateisystem-Tests (sys, durable-fs, store): Isolation aus, getrennter Schritt
MIRIFLAGS="-Zmiri-disable-isolation -Zmiri-strict-provenance" \
  cargo +$N miri test -p contextra-durable-fs --lib
```

### 3.4 Code-Anpassungen für Miri

Regeln, damit Miri **sinnvoll** läuft und nicht mit Ausnahmen verwässert wird:

| Problem | Maßnahme |
|---|---|
| Zu langsame Schleifen (Miri ≈ 100–1000× langsamer) | `const ITERS: usize = if cfg!(miri) { 8 } else { 10_000 };` in Tests; Proptest: `PROPTEST_CASES=4` unter Miri |
| `mlock`/`mmap`(Datei)/Syscalls ohne Miri-Shim **[H]** | im Produktionscode **nicht** ändern. Test mit `#[cfg_attr(miri, ignore = "braucht mlock; abgedeckt durch ASan + sys_integration")]`. Die Auslassung steht in `tools/miri-exceptions.toml` mit Begründung und Gegenmaßnahme, das Scope-Gate zählt Ausnahmen und warnt ab 5 je Crate |
| `tokio` | `#[tokio::test(flavor = "current_thread")]`, kein Netzwerk, `start_paused = true` wo Zeit nötig |
| Echte Dateien | Isolation aus (siehe oben), Temp-Verzeichnis aus `TMPDIR` |
| `is_x86_feature_detected!` | Kernel einzeln mit `#[target_feature]`-Eintritt testen (3.5), Dispatch separat |

### 3.5 SIMD: Differenzialtest als Kern der Verifikation

277 `unsafe`-Zeilen in `contextra-simd` sind der größte Einzelposten. Miri unterstützt viele x86-Intrinsics, aber nach meiner Kenntnis nicht alle **[H]**; ein „unsupported operation“ darf **nicht** zum Auslassen des Kernels führen. Stattdessen:

1. **Differenzialtest** (läuft nativ, unter Miri, unter ASan): jede Kernel-Variante gegen die skalare Referenz.

```rust
// crates/contextra-simd/tests/kernel_matrix.rs
fn lens() -> impl Iterator<Item = usize> { (0..=70).chain([127, 128, 129, 255, 256, 257, 767, 768, 769, 1536]) }
fn offsets() -> [usize; 4] { [0, 1, 2, 3] } // unausgerichtete Starts: häufigste UB-Quelle

#[test]
fn every_kernel_matches_scalar() {
    for len in lens().filter(|l| !cfg!(miri) || *l <= 70) {
        for off in offsets() {
            let (a, b) = test_vectors(len, off);          // mit Padding vor/nach dem Slice (Canary)
            for k in registered_kernels() {                 // Registry: Name, fn-Zeiger, benötigte CPU-Features
                if !k.supported() { continue; }
                assert_close(k.euclid(&a, &b), scalar_euclid(&a, &b), tol(len), &k.name, len, off);
            }
        }
    }
}
```

2. **Canary-Padding:** Der Testpuffer ist größer als der Slice und mit Muster gefüllt. Nach dem Aufruf muss das Muster unverändert sein (fängt Schreibzugriffe über das Ende hinaus). Lesezugriffe über das Ende fängt Miri bzw. ASan.
3. **Registry der Kernel** (`registered_kernels()`): Wer einen Kernel hinzufügt, ohne ihn zu registrieren, scheitert an einem Test, der per `cargo metadata`/Grep alle `#[target_feature]`-Funktionen zählt.
4. **Nicht von Miri ausführbare Intrinsics:** je Kernel in `tools/miri-exceptions.toml` mit Begründung; für sie laufen **zusätzlich** ASan und UBSan-ähnliche Prüfungen über `cargo +nightly test -Zsanitizer=address` (der Audit hat den Schritt bereits).

### 3.6 Abnahme VER-B

1. `miri-scope.toml` deckt alle Crates mit `unsafe`; Scope-Gate grün.
2. Pass 1 und Pass 2 grün für `simd`, `sys`, `crypto`, `text`, `store`, `testkit`, `engine`, `ports`.
3. Ausnahmenliste ≤ 5 je Crate, jede mit Gegenmaßnahme.
4. `kernel_matrix` grün unter Miri (kleine Längen), nativ und ASan (alle Längen).
5. Nachtlauf-Zeit Miri gesamt ≤ 90 min.

---

## 4. VER-C: Runner- und Harness-Reparatur

Dateien: `tools/contextra_bench_all.py` (1 178 Zeilen), `tools/contextra_full_audit.py` (1 746 Zeilen), `crates/contextra-vector/Cargo.toml`.

### C1. `acorn_vs_post_filter` und `overfetch_selectivity` **[B]**

**Ursache:** Beide Dateien nutzen Criterion (`criterion_main!`), haben aber **keinen** `[[bench]]`-Eintrag mit `harness = false`. Cargo entdeckt sie automatisch mit dem Standard-`libtest`-Harness, der `--warm-up-time` nicht kennt. Der Runner erkennt Criterion nur per Textsuche (`"criterion" in read(src)`).

```toml
# crates/contextra-vector/Cargo.toml
[[bench]]
name = "acorn_vs_post_filter"
harness = false

[[bench]]
name = "overfetch_selectivity"
harness = false
```

**Gate gegen Wiederholung** (`tools/bench_inventory_gate.py`, PR): Jede `benches/*.rs`, die `criterion_main!` enthält, braucht einen `[[bench]]`-Eintrag mit `harness = false`. Der Audit-Schritt `befund_bench_inventar` existiert bereits und wird von Info auf **FAIL** gestellt.

### C2. Feature-Ableitung im Stress-Runner **[B]**

**Ursache:** `make_stress` (um Zeile 596) filtert Features über die feste Liste `STRESS_FEATURES`. `required-features` von Test-Targets (`diskann_collection_fallback` → `experimental-diskann`) bleiben unberücksichtigt, der Build bricht ab.

```python
# in make_stress(), nach der Berechnung von `feats`
req = {f for t in pkg["targets"] if t["kind"] == "test" for f in (t.get("req") or [])}
feats = sorted(set(feats) | (req & set(pkg["features"])))
```

(Feldnamen `targets`/`req`/`kind` entsprechen dem Aufbau an Zeile ≈ 425; vor Übernahme dort bestätigen.) Zusätzlich: Targets mit nicht erfüllbaren Features **melden** statt wegzulassen, damit nie wieder ein Crate stillschweigend ohne Stress-Evidenz bleibt.

### C3. Zeitbudget je Target statt eines Pauschal-Timeouts

`benchmarks/budget.toml` (neu):

```toml
[default]
timeout_min = 20
[competitive_kv]
timeout_min = 30
args = ["--sample-size", "10", "--measurement-time", "2", "--warm-up-time", "1"]
partial_results = true
[lsm_concurrency_bench]
timeout_min = 25
[binary_edge_regression]
timeout_min = 30        # nach WP-ERA-01 deutlich darunter erwartet
[harness_scale]
timeout_min = 120
mem_limit_gib = 6
```

Der Runner beendet bei Überschreitung die **Prozessgruppe** (`os.killpg`), wertet bereits geschriebene Criterion-Ergebnisse trotzdem aus (Status `PARTIAL` statt `TIMEOUT` ohne Daten) und protokolliert die Ursache. Damit kostet `competitive_kv` nie wieder 3 h.

### C4. Speicherlimit statt OOM-Kill **[H]**

`harness_scale__100000` endete mit `rc=-9`. Der Runner startet rechenintensive Harness-Binaries unter Limit, damit ein Überschreiten als klarer Fehler mit Peak-RSS sichtbar wird:

```bash
systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- <cmd>
# ohne systemd: prlimit --as=$((6*1024**3)) -- <cmd>
```

Zusätzlich vor dem Lauf `dmesg --since "-30min" | grep -i oom` bzw. `journalctl -k -g oom`, um die OOM-Hypothese für den bereits aufgetretenen Abbruch zu bestätigen.

### C5. Messumgebungs-Gate (macht ungültige Läufe sichtbar)

Neuer Schritt `messumgebung` vor allen Messungen. Verletzung **bricht ab** (`--allow-dirty-env` nur für lokale Läufe, dann sind alle Ergebnisse als `UNGÜLTIG` markiert):

| Prüfung | Grenze | Ursache im aktuellen Lauf |
|---|---|---|
| Swap in Benutzung | 0 MiB | 12 292 MiB |
| Last (1 min) je CPU | < 0,25 | 3,55 bei 8 CPUs |
| CPU-Governor | `performance` | ungeprüft |
| Dateisystem des Messverzeichnisses | kein `tmpfs`; `fsync`-Probe | ungeprüft |
| Arbeitsbaum | clean | dirty |
| `Cargo.lock`-Hash | vorhanden | leer im Audit-`env.txt` |

**`fsync`-Probe** (Python, wenige Sekunden):

```python
def fsync_probe(d: Path, n: int = 200) -> dict:
    p = d / ".fsync_probe"
    lat = []
    fd = os.open(p, os.O_WRONLY | os.O_CREAT, 0o600)
    try:
        for _ in range(n):
            os.pwrite(fd, b"x" * 4096, 0)
            t = time.perf_counter_ns(); os.fsync(fd); lat.append(time.perf_counter_ns() - t)
    finally:
        os.close(fd); p.unlink()
    lat.sort()
    fstype = subprocess.run(["findmnt", "-no", "FSTYPE", "-T", str(d)], capture_output=True, text=True).stdout.strip()
    return {"median_us": lat[n // 2] / 1e3, "p99_us": lat[int(n * .99)] / 1e3, "fstype": fstype}

# Bewertung: median_us < 20 oder fstype in {"tmpfs", "ramfs"} -> Durability-Benches = UNGÜLTIG
```

Das Messverzeichnis wird über `BENCH_DATA_DIR` auf ein echtes Blockgerät gelegt und als `TMPDIR` an alle Benches gereicht. Die Probe-Ergebnisse stehen in `env.txt` und `summary.md`.

**Rust-Seite** (`contextra-testkit`, `bench_support`): Jede Durability-Bench ruft `require_real_fsync()` im Setup auf und bricht bei < 20 µs Median mit klarer Meldung ab, außer `CONTEXTRA_BENCH_ALLOW_FAST_FS=1`.

### C6. Evidenz vollständig ablegen

- `logs/` komprimiert (`logs.tar.zst`) in den Evidenzordner, mindestens die letzten 200 Zeilen **jedes** nicht grünen Schritts im `summary.md`.
- `env.txt`: `Cargo.lock sha256` (der Bench-Runner berechnet `lock_sha256` bereits in Zeile ≈ 1020, der Audit nicht, angleichen), Nightly-Version, Governor, `fsync`-Probe, Dateisystemtyp.
- Bei dirty-Baum: `git diff` als `worktree.patch` ablegen.
- Beim Abbruch eines Laufs: Abbruchgrund und Zeitpunkt in `summary.md`, damit `PENDING` immer erklärt ist.

### C7. Auswertung statt Mittelwerten

Berichte zeigen **Median, Minimum und MAD**. Regressions-Gate: Fehler, wenn `median_neu > median_basis * 1,10` **und** `median_neu − median_basis > 3 × MAD`. Benches mit CV > 30 % werden automatisch mit 5 statt 3 Wiederholungen wiederholt; bleiben sie darüber, erhalten sie das Label `NICHT BELASTBAR` und gehen in kein Gate ein.

### C8. Abnahme VER-C

1. `cargo bench -p contextra-vector --bench acorn_vs_post_filter` liefert Criterion-Daten.
2. `stress__db` baut und läuft mit `experimental-diskann`.
3. Ein künstlich gestarteter Lauf auf `tmpfs` wird als `UNGÜLTIG` für Durability markiert.
4. `competitive_kv` bricht nach 30 min ab und liefert Teilergebnisse.
5. Evidenzordner enthält Logs, Lock-Hash, Probe und Abbruchgründe.

---

## 5. VER-D: Benchmark-Neuentwurf

### D1. `lsm_concurrency_bench`: Commits statt Setup messen **[B]**

Aktuell liegt Verzeichnis-Anlage, `LsmStorage::new` und Freigabe **in** der Messschleife (Zeit ≈ 286–307 ms unabhängig von der Writer-Zahl). Neu: `iter_custom`, Setup und Teardown **außerhalb** der Zeitnahme.

```rust
group.throughput(Throughput::Elements(nw as u64));        // ein Commit je Writer und Iteration
group.bench_with_input(BenchmarkId::new("commit_tps", nw), &nw, |b, &nw| {
    b.to_async(&rt).iter_custom(|iters| async move {
        let tmp = TempDir::new_in(bench_data_dir()).unwrap();
        let engine = Arc::new(LsmStorage::new(cfg(tmp.path())).await.unwrap());
        let next_tx = Arc::new(AtomicU64::new(1));

        let start = Instant::now();
        let handles: Vec<_> = (0..nw).map(|w| {
            let (e, n) = (engine.clone(), next_tx.clone());
            tokio::spawn(async move {
                for i in 0..iters {
                    let tx = TxId::new(n.fetch_add(1, Ordering::Relaxed));
                    e.put(tx, &key(w, i), b"v").await.unwrap();
                    e.commit(tx).await.unwrap();
                }
            })
        }).collect();
        for h in handles { h.await.unwrap(); }
        let elapsed = start.elapsed();
        drop(engine);                                       // Teardown nicht gemessen
        elapsed
    })
});
```

Zusätzlich ein eigener Bench `lsm_open_close` für den bisherigen Fixanteil (≈ 280 ms), der selbst ein Befund ist (siehe 6.5). Die im Quelltext als Kommentar stehende Baseline wird in `benchmarks/baselines/lsm_concurrency.json` überführt und vom Gate (C7) ausgewertet. Die Zahlen (12 000 … 180 000 TPS) sind **neu zu bestimmen**, weil sie nachweislich nicht aus diesem Bench stammen.

### D2. Journal- und `sys`-Benches mit echter Last

- `append_manual_sync`: ruft nie `flush()` auf und misst nur den Puffer-Append. Umbenennen in `append_no_sync` und ergänzen: `append_manual_flush_every_64` (Sync alle 64 Appends).
- `durable_flush_file_*`: schreibt **vor jedem Flush** 4 KiB in die Datei (sonst No-Op auf sauberer Datei):

```rust
b.iter(|| {
    file.write_all_at(&PAGE, 0).unwrap();          // Datei verschmutzen
    durable_flush_file(black_box(&file), false).unwrap();
});
```

- Beide rufen `require_real_fsync()` (C5) im Setup.

### D3. `sys_bench`: `mlock` ohne Abbruch **[H]**

Der Lauf brach nach den ersten beiden Benches ab. Wahrscheinlichste Ursache: `VaultBuffer::allocate` nutzt `MemLockPolicy::FailClosed` und scheitert unter `RLIMIT_MEMLOCK`. Prüfen: `ulimit -l`, `cargo bench -p contextra-sys --bench sys_bench 2>&1 | tail`. Danach:

- Bench nutzt `Tolerant` und meldet im Setup, ob `mlock` gelang (`eprintln!` plus `black_box`-Zähler), **oder**
- `FailClosed`-Variante übersprungen mit `SKIPPED (RLIMIT_MEMLOCK=<n>)`, Runner setzt in der Messumgebung `ulimit -l unlimited` (C5).

Kein `expect()` mehr in Bench-Setup, das den gesamten Binary-Lauf beendet.

### D4. Vector-Distanzen: Dispatch sichtbar machen und fair vergleichen **[B] + [H]**

Befund: Der öffentliche Pfad ist für Cosine und Dot 2,8–3,3× langsamer als die skalare Variante (Median), obwohl die eigenen Kernel in `simd_bench` 2–5× schneller sind.

1. `contextra_vector::distance::active_backend() -> Backend` (Avx2/Avx512/Neon/Scalar), vom Bench im Header ausgegeben und in `results.json` gespeichert.
2. `distance_bench` je Dimension (128, 384, 768, 1536) als Gruppe, mit `Throughput::Elements(dim)`, derselben Eingabe für öffentlichen Pfad, Kernel direkt und Skalar.
3. Profil: `perf record` auf `cosine_distance` 1536. Verdächtige **[H]**: Eingabevalidierung (`Result`, NaN-Scan, Längenprüfung), Dispatch ohne Inlining, unausgerichtete Allokation der Testvektoren.
4. Matrix: Standardbuild und `RUSTFLAGS="-C target-cpu=native"` als getrennte Läufe.
5. Der `distance_nan_impact_bench` wird in zwei Fälle getrennt (`compute_distance` mit/ohne NaN-Scan als Feature oder Parameter), damit der Overhead (2–3,5×) eindeutig zugeordnet ist.
6. Slice-Eintritt gegen Bytes-Eintritt (`euclidean_f32_own_simd` ≈ 2,5–3,5× langsamer als `..._bytes_own_simd`): Disassembly beider (`cargo asm`), Instruktionsanzahl per `perf stat`. Ziel: gleiche Leistung oder dokumentierter Grund.

### D5. Recall exportieren, nicht nur Zeit

`partial_rebuild_recall_bench` und `hnsw_delete_search_bench` messen derzeit nur Laufzeiten. Jeder dieser Benches schreibt zusätzlich `target/criterion/<name>/recall.json` mit `{recall_at_10, n, dim, seed, deleted_pct}`; der Runner sammelt die Dateien in `data/`. Feste Seeds, n = 10 000, dim = 128. HNSW-Delete wird mit 0/10/30/50 % verglichen und der Recall-Verlauf geprüft (nicht nur Latenz). Die Monotonie „mehr Selektivität → ähnliche oder niedrigere Latenz“ wird als **Test** (nicht als Bench) mit Operationszählern geprüft, nicht mit Zeiten.

### D6. Graph-Regression: Größen und deterministisches Gate

Größen erweitern auf n = 1k, 5k, 20k, 100k (`sample_size(10)`). **Primäres Gate ist deterministisch**: ein Testzähler für Publikationen/Klone (E1), keine Zeitmessung. Die Zeit-Steigung (Exponent) wird nur auf dem dedizierten Host als Nachtjob ausgewertet.

### D7. Retrieval-Harness

- Ergebnisse tragen den echten Lauf-Zeitstempel und die Commit-ID, kein statisches Fixture im Repo.
- Mindestens 200 Abfragen; Konfidenzintervall (Wilson, 95 %) in jeder Tabelle.
- Szenario B (Reranking) wird bei deaktiviertem Cross-Encoder als `SKIPPED` ausgewiesen, **nie** als 0,0 %.
- Plausibilitätstest: `total_queries` in der JSON muss der Kopfzeile des Berichts entsprechen.

### D8. Abnahme VER-D

1. LSM-Bench: TPS wächst mit Writer-Zahl messbar; `lsm_open_close` getrennt.
2. Journal/`sys` melden `UNGÜLTIG` auf `tmpfs`, liefern auf Blockgerät Latenzen ≥ 20 µs.
3. `sys_bench` läuft vollständig oder meldet `SKIPPED` mit Grund.
4. `active_backend` ist in jedem Vector-Bericht enthalten; öffentlicher Pfad ≤ 1,2× des Kernels.
5. Recall-Dateien vorhanden, Harness-Berichte konsistent.

---

## 6. VER-E: Code- und Testfixes

### 6.1 E1: Graph-Schreibpfad **[B]**

**Ursache** (`crates/contextra-graph/src/csr/inner/mod.rs`): `impl Drop for InnerWriteGuard` führt **unbedingt** `arc_swap.store(Arc::new((*guard).clone()))` aus. Jede `inner_write()`-Sektion kopiert tief das gesamte `GraphInner` (`id_map`, `entities`, `pending_edges`, `edge_store`, `doc_to_edges`, …).

**Wichtig:** Ein „Quick Win“ per `Arc<Vec<…>>` und `Arc::make_mut` **funktioniert nicht**, solange nach jedem Schreibzugriff publiziert wird: Der veröffentlichte Snapshot hält die Referenz, der nächste Schreiber muss kopieren. Es gibt zwei tragfähige Wege.

**Stufe 0 (Stunden): Nicht kopieren, wenn nichts geändert wurde.** Ein `changed`-Flag im Guard, gesetzt von allen mutierenden Zugriffen; `Drop` publiziert nur bei `changed`. Vorher prüfen, ob es lesende `inner_write()`-Aufrufer gibt **[H]** (`rg "inner_write\(\)" crates/contextra-graph`). Behebt das Quadrat nicht, entfernt aber unnötige Klone.

**Stufe 1 (empfohlen, 3–5 PT): Basis + Delta.** Unveränderliche CSR-Basis und kleines veränderliches Delta trennen:

```rust
pub struct CsrGraph {
    base:  ArcSwap<GraphBase>,      // CSR: offsets/targets/weights/…, id_map, entities (nur bei Compaction neu)
    delta: RwLock<GraphDelta>,      // pending_edges, tombstones, neue Entitäten, out_weight_delta, Zähler
    compact_lock: Mutex<()>,
}

// Schreiber: O(1) amortisiert, kein Klon
fn add_edge(&self, ..) { let mut d = self.delta.write(); d.pending_edges.entry(from).or_default().push(p); d.pending_edge_count += 1; }

// Leser: Reihenfolge delta→base unter Delta-Lesesperre, damit Compaction atomar erscheint
fn neighbors(&self, n: EntityId) -> impl Iterator<Item = Edge> {
    let d = self.delta.read();
    let b = self.base.load();
    merge(&b, &d, n)
}

// Compaction: neue Basis aus alter Basis + Delta bauen, dann unter Delta-Schreibsperre tauschen
fn compact(&self) {
    let _c = self.compact_lock.lock();
    let new_base = { let d = self.delta.read(); build_base(&self.base.load(), &d) };   // teuer, ohne Schreibsperre
    let mut d = self.delta.write();
    let applied = d.take_applied_up_to(new_base.epoch);    // nur das übernommene Delta entfernen
    self.base.store(Arc::new(new_base));
    *d = d.rebase(applied);
}
```

Diese Struktur erhält **Read-your-writes** (Leser sehen sofort alles Eingefügte) und macht den Schreibpfad O(1). Die Invariante „nie doppelt, nie fehlend über eine Compaction“ ist das Loom-Modell **M5** (WP-A3).

**Stufe 2 (optional): Batch-API** `insert_edges_direct(&[…])` und `write_batch(|w| …)` für Bulk-Loads, damit auch das Delta-Locking nur einmal je Batch anfällt.

**Deterministisches Gate** (kein Zeit-Flackern):

```rust
// im Crate, nur mit feature = "test-utils"
pub static PUBLISH_CLONES: AtomicU64 = AtomicU64::new(0);   // in der Publikations-Stelle hochgezählt

#[test]
fn edge_inserts_do_not_clone_the_graph() {
    let g = build_graph(1_000);
    let before = PUBLISH_CLONES.load(Relaxed);
    for e in random_edges(10_000) { block_on(g.insert_edge_direct(e.0, e.1, 1.0)).unwrap(); }
    assert_eq!(PUBLISH_CLONES.load(Relaxed) - before, 0, "Insert darf nicht publizieren/klonen");
}
```

**Abnahme E1:** Gate-Test grün; `binary_edge_insert/n=5000_e=15000` von 17,8 s auf < 0,5 s (Ziel; Exponent ≤ 1,2 über 1k…100k); alle bestehenden Graph-Tests grün; Loom-Modell M5 grün; `scale_100k_smoke` stabil.

### 6.2 E2: Löschtests korrigieren und Semantik festschreiben **[B] + [H]**

**Befund aus dem Quelltext:** Die Spezifikation (`docs/SPEC.md`, Zeile 60) bindet die Zusage „physisch nicht auffindbar (G3, Canary `T-DEL-1`)“ an den Zustand **`Sealed` nach einem Erase-Job** (`Contextra::erase(…, AwaitLevel::Purged)`). Der Test `test_tdel_1_canary_bytes_erased_after_compaction` ruft aber nur das einfache `db.delete()` plus `flush()` auf, **ohne** Erase-Kette, **ohne** auf `Sealed` zu warten und ohne Compaction. Er prüft damit eine Eigenschaft, die die Spezifikation für `delete` gar nicht zusagt. Der Kommentar „schlägt auf aktuellem Stand fehl“ passt dazu. **Das ist sehr wahrscheinlich ein Testfehler, kein Produktfehler**, solange nicht beschlossen wird, dass `delete` im Compliance-Profil automatisch erased.

**Schritt 1: Entscheidung (entschieden, DEC-001).** **Option A** gilt: `delete` = Retire (Tombstone); physisches Entfernen nur über `erase(…, Purged)` bis `Sealed`. Das ist DEC-023/F der SPEC (§5.2), kein neuer ADR. **Option B ist verworfen:** `PerformanceProfile::Compliance` und `ErasureProfile::Regulated` sind getrennte Achsen; nur `Regulated` ändert das Löschverhalten (DEC-028). Zusätzlich wird ein zweiter Test `test_delete_is_retire_not_purge` ergänzt, der die Norm dokumentiert.

**Schritt 2: Tests ersetzen.**

```rust
#[tokio::test]
async fn test_tdel_1_canary_bytes_erased_after_erase_purged() -> Result<(), ContextraError> {
    let tmp = TempDir::new()?;
    let cfg = ContextraConfig { dimension: 4, consolidation_enabled: false, ..Default::default() };
    let canary = b"CANARY_SENSITIVE_DATA_987654321_E2E_DELETE_TEST";

    let db = open_with_config(tmp.path(), cfg.clone()).await?;
    db.insert("doc_canary_1", &[0.1, 0.2, 0.3, 0.4], Some(json!({"secret": from_utf8(canary)?}))).await?;
    db.flush().await?;

    // Tenant/Collection der Default-Collection einsetzen (Feldnamen gegen EraseTarget::Document prüfen)
    let h = db.erase(
        EraseTarget::Document { tenant: default_tenant(), collection: "default".into(), key: "doc_canary_1".into() },
        EraseOptions { reason: ErasureReason::OperatorAction, await_level: AwaitLevel::Purged, policy: None },
    ).await?;
    assert!(h.reached.gated, "G1 muss erreicht sein");
    // G3: Zustand laut ErasureState prüfen (Spezifikation: Sealed)
    assert_eq!(db.erase_status(h.id).await?.state, ErasureState::Sealed);
    db.close().await?;

    let hits = find_canary(tmp.path(), canary);          // liefert Datei + Offset, nicht nur eine Zahl
    assert!(hits.is_empty(), "Canary nach Sealed gefunden: {hits:#?}");
    Ok(())
}

#[tokio::test]
async fn plain_delete_is_logical_only() -> Result<(), ContextraError> {
    // dokumentiert den Vertrag: nach delete nicht mehr lesbar, physische Spuren erlaubt
    /* insert, delete, flush, assert get() == None, KEIN Assert auf Canary */
    Ok(())
}
```

Verbesserungen am Canary-Scanner: Fundstelle (Datei, Offset, Dateityp WAL/SSTable/Manifest/Vektorindex/Log) ausgeben; Varianten suchen (UTF-8, JSON-escaped); Test nur **ohne** `encryption-at-rest` aussagekräftig (sonst steht kein Klartext auf der Platte), deshalb eine zweite Variante mit aktiver Verschlüsselung, die stattdessen den **Schlüssel-Erase** prüft.

**`test_tdel_3_proof_verification_fails_with_invalid_key`** prüft heute nichts Zugehöriges (nur `drop_collection`). Entweder echten Test schreiben (Proof erzeugen, mit falschem Schlüssel verifizieren, `Err` erwarten) oder löschen. Ein Test, dessen Name eine Zusage macht, die er nicht prüft, ist schädlicher als keiner.

**Abnahme E2:** ADR liegt vor; T-DEL-1 grün unter der festgelegten Semantik; Scanner meldet Fundstellen; kein Test mit Zusage-Namen ohne Assertion (Grep-Gate: Testname enthält `fails_with`/`erased` ⇒ Assertion auf `Err`/Abwesenheit).

### 6.3 E3: Compliance-Profil öffnet nicht **[H]**

Ursache aus der Evidenz nicht ableitbar. **Diagnose wählt nur die Zeile des Entscheidungsbaums; die Folgen sind festgelegt (DEC-005).** FailClosed bleibt bei `MemoryLockFailed`. **Diagnose zuerst, dann Fix:**

```bash
RUST_BACKTRACE=1 cargo test -p contextra --test wiring_matrix \
  open_compliance_profile_succeeds_without_license -- --nocapture
ulimit -l
rg "Compliance" crates/contextra/src crates/contextra-db/src crates/contextra-engine/src | rg -i "lock|vault|key|license|require"
```

Entscheidungsbaum:

| Fehlermeldung | Ursache | Fix |
|---|---|---|
| `MemoryLockFailed` | `FailClosed` und niedriges `RLIMIT_MEMLOCK` | Test setzt das Limit oder erwartet bewusst `Err`; Produktcode behält FailClosed, liefert aber eine **handlungsleitende** Fehlermeldung (Limit, Wert, Hinweis). Runner setzt `ulimit -l`. Gleicher Fix wie D3 |
| fehlender Schlüssel/KMS | neue Pflichtkonfiguration nach Entfernen des Lizenz-Gates | Test liefert Testschlüssel (`with_test_key`) oder Builder bekommt Default für Tests |
| Rest des Lizenz-Gates | Codepfad nicht entfernt | entfernen, `rg -i license` |

### 6.4 E4: Mandanten-Drop (`test_tenant_drop_collection_invalidates_cache_and_clears_data`) **[B] + [H]**

**Befund im Code** (`contextra_impl/collections.rs`): `drop_collection` ruft seit FND-ERA-44 `drop_collection_with_erasure` auf. Das setzt `AwaitLevel::Gated` (nicht `Purged`), entfernt das Handle **nach** dem Gate aus dem Cache und gibt die Layer-Registrierung erst nach `Completed` frei. Der Test erwartet danach ein **neues, leeres** Handle und `get(..) == None`. **[H]** Nach `Gated` liegt der Namensraum im gesperrten Erase-Scope. Ein sofortiges `collection_for_tenant` kann deshalb `Err(Gated)` liefern oder das ReadGate lässt `get` mit `Err` statt `None` scheitern. Der Test stammt vermutlich aus der Zeit vor der Erase-Kette.

Prüfschritte: `--nocapture`, ermitteln welche Zeile fehlschlägt (`collection_for_tenant`? `ptr_eq`? `get`?). Dann entscheiden:

- **Entschieden (DEC-006):** Namens-Wiederverwendung ist **erst nach `Completed`** erlaubt (G3 braucht die Layer-Registrierung bis dahin, sonst Scope-Kollision, I-8). Davor liefert `collection_for_tenant` `Err(ContextraError::Erased)` (bestehende Variante, keine neue). Der Test wird auf `drop_collection_with_erasure` + `wait_completed` umgestellt; ein zweiter Test prüft `Err(Erased)` **vor** `Completed`. Die Alternative „sofortige Wiederverwendung“ ist verworfen.

Zusätzlich Loom-Modell **M11** (A8): zwischen `erase` und `tenant_collections.write().remove(..)` darf kein paralleles `collection_for_tenant` ein altes Handle neu einsetzen.

### 6.5 E5: LSM-Öffnen kostet ≈ 280 ms **[H]**

Der konstante Anteil in `lsm_concurrency` (TempDir + `LsmStorage::new` + Freigabe) ist selbst auffällig. Nach D1 mit `lsm_open_close` getrennt messen und per `strace -c`/`perf` zerlegen (Verzeichnis-`fsync`, Manifest-Schreiben, Threadstart, WAL-Vorallokation). Ziel: < 50 ms oder dokumentierte Begründung.

### 6.6 E6: Store-Schreibpfad 20–30× hinter `redb` **[B] + [H]**

Erst **messen**, dann ändern: (1) Bench auf Blockgerät wiederholen (C5), (2) `samply`/`perf` auf `sequential_write`: Kostenanteile `put` / WAL-Append / Verschlüsselung / HMAC / Commit, (3) prüfen, ob WAL-Verschlüsselung und HMAC-Kette im Bench aktiv sind (Äquivalenz zum `redb`-Lauf herstellen oder getrennt ausweisen), (4) Hypothese ≈ 80 µs je `put`: pro `put` ein WAL-Eintrag mit Allokation und `await`. Mögliche Maßnahmen: Batch-Put-API, Wiederverwendung von Puffern, WAL-Eintrag erst beim `commit` serialisieren. Jede Maßnahme mit Vorher/Nachher auf dem validierten Host.

---

## 7. VER-F: Crash-Konsistenz-Harness (Durability)

Loom und Stress zeigen keine Fehler nach Stromausfall. Der Code hat eine VFS-Naht (`contextra_ports::Vfs`, `contextra-testkit` mit `fault_vfs`), die dafür genutzt wird.

### 7.1 Aufbau

```rust
// contextra-testkit/src/crash.rs
pub struct RecordingVfs<V: Vfs> { inner: V, log: Mutex<Vec<Op>> }
pub enum Op { Create(P), Write { p: P, off: u64, data: Vec<u8> }, Fsync(P), FsyncDir(P), Rename(P, P), Remove(P), Truncate(P, u64) }

/// Alle nach einem Absturz an Stelle k erlaubten Plattenzustände:
/// - alles bis zum letzten Fsync einer Datei ist sicher
/// - jeder Write nach dem letzten Fsync darf fehlen, vollständig oder teilweise (sektorweise) vorliegen
/// - Renames/Creates ohne FsyncDir dürfen verloren gehen
pub fn crash_states(log: &[Op], at: usize, mode: CrashMode) -> impl Iterator<Item = DiskImage>;
```

### 7.2 Prüfregeln (Invarianten)

1. Jeder **bestätigte** Commit (`commit().await` kehrte zurück) überlebt jeden erlaubten Crash-Zustand.
2. Es erscheinen keine nicht bestätigten Daten teilweise (Atomarität je Transaktion).
3. Die HMAC-Kette ist nach Recovery lückenlos oder wird sauber an der letzten gültigen Stelle abgeschnitten (`FailClosed` bei Manipulation, Abschneiden nur am Ende).
4. Ein `Sealed`-Erase-Job bleibt nach Crash versiegelt; kein erased Canary taucht wieder auf (verbindet E2 mit Durability).
5. Recovery ist idempotent (zweimal öffnen ergibt denselben Zustand).

### 7.3 Läufe

- **Exhaustiv** für kleine Szenarien (≤ 8 Operationen: 2 Commits, 1 Flush, 1 Erase): alle Prefix-Punkte × alle Teilschreib-Varianten.
- **Zufällig** (Proptest, Seed in der Fehlermeldung) für größere Szenarien.
- Zusätzlich die **`fsync`-lügt-Variante**: Fsync wirkungslos → Test muss die Verletzung von Invariante 1 *erkennen*. Das ist der Beweis, dass der Harness Fehler findet (Mutationsprobe).

### 7.4 Abnahme VER-F

Harness deckt WAL-Commit, Flush/SSTable, Manifest-Wechsel und Erase-Journal ab; Invarianten 1–5 grün; die `fsync`-lügt-Variante schlägt erwartungsgemäß fehl.

---

## 8. VER-G: CI-Pipelines und Gates

### 8.1 PR-Pipeline (Ziel ≤ 25 min)

| Job | Inhalt |
|---|---|
| `fmt-clippy` | `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` |
| `test` | `cargo test --workspace --locked` (Debug), Release für Garantien-Crates |
| `gates` | `erasure_gates.py`, `loom_gate.py`, `miri_scope_gate.py`, `bench_inventory_gate.py`, `layering` |
| `loom-fast` | A1, A2, A4 (kleine Modelle), `LOOM_MAX_PREEMPTIONS=2` |
| `miri-smoke` | `simd` und `sys` mit Pass 1, nur `kernel_matrix` und `--lib` |

### 8.2 Nightly (Ziel ≤ 6 h)

| Job | Inhalt |
|---|---|
| `loom-deep` | alle Modelle, `LOOM_MAX_PREEMPTIONS=3`, Checkpoint-Datei |
| `miri-full` | alle Crates in Scope, Pass 1 und Pass 2, `many-seeds` für Thread-Tests |
| `sanitizers` | ASan (`simd`, `sys`, `crypto`), **TSan** (`store`, `engine`, `mvcc` Stress) |
| `stress` | alle Crates, 20 Wiederholungen, drei Modi, Speicherlimit |
| `fuzz` | 21 Targets × 10 min, Corpus als Cache-Artefakt |
| `crash` | VER-F exhaustiv + 5 000 Zufallsfälle |

### 8.3 Wöchentlich (dedizierter Host, `runs-on: [self-hosted, bench]`)

`messumgebung`-Gate, danach alle Benches mit 5 Wiederholungen, `cargo-mutants` auf `mutants-guarantees.toml`, `cargo llvm-cov` mit Schwelle je Garantien-Crate, Regressions-Gate (C7), Evidenz als Artefakt **inklusive Logs, Lock-Hash, Patch**.

### 8.4 YAML-Skelett (PR)

```yaml
name: verify-pr
on: { pull_request: {}, push: { branches: [main] } }
jobs:
  gates:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: python3 tools/erasure_gates.py --self-test && python3 tools/erasure_gates.py
      - run: python3 tools/loom_gate.py && python3 tools/miri_scope_gate.py && python3 tools/bench_inventory_gate.py
  loom-fast:
    runs-on: ubuntu-latest
    env: { RUSTFLAGS: "--cfg loom", CARGO_TARGET_DIR: target/loom, LOOM_MAX_PREEMPTIONS: "2" }
    steps:
      - uses: actions/checkout@v4
      - run: |
          for c in contextra-mvcc contextra-engine contextra-store; do
            cargo test -p $c --release --locked --lib --test 'loom_*' -- loom
          done
  miri-smoke:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: |
          N=$(cat tools/nightly-version)
          rustup toolchain install "$N" --profile minimal -c miri -c rust-src
          MIRIFLAGS="-Zmiri-strict-provenance" cargo +$N miri test -p contextra-simd --lib
```

Hinweis zur Entwicklungsumgebung: `CLAUDE.md` nennt für die Toolchain 1.89 den Umweg über conda-forge, weil `conda.anaconda.org` auf der Allowlist steht. Nightly mit Miri ist darüber nicht verfügbar. Miri und Loom laufen daher in GitHub Actions bzw. lokal mit freiem Netz, nicht in der eingeschränkten Sandbox.

---

## 9. Reihenfolge und Abhängigkeiten

```
Phase 1 (Woche 1)        C1–C6 ─┬─> D1–D3 (Benches gültig messen)
                         E2, E3, E4 Diagnose (Tests korrigieren) 
                         E1 Stufe 0 + Gate-Test
                         G: PR-Gates (loom_gate, bench_inventory)

Phase 2 (Woche 2–3)      B (Miri) ──────────────┐
                         A1, A2 (Fassade, MVCC, kv_lock) ─> A3 braucht E1 Stufe 1
                         E1 Stufe 1 (Basis+Delta)

Phase 3 (Woche 3–5)      A4–A9 (Store-Kern, Erasure-Gate, Cache) 
                         D4–D7 (Vector, Recall, Harness)
                         E6 (Store vs redb, nach C5 auf Blockgerät)

Phase 4 (Woche 5–6)      F (Crash-Harness), G Nightly/Weekly, Baselines festschreiben
```

Kritischer Pfad: **C5 (Messumgebung) → D1/E6** (ohne gültiges Medium sind alle Durability-Zahlen Obergrenzen) und **E1 → A3** (Loom-Modell des Graph braucht die neue Struktur).

Parallelisierbar ohne Abhängigkeit: B, A1/A2, E2/E3/E4, C1–C4.

---

## 10. Abnahme des Gesamtplans (Definition of Done)

| # | Kriterium | Prüfung |
|---|---|---|
| 1 | Alle Loom-Tests laufen gegen Produktionscode | `loom_gate.py` grün, keine `Mock*` |
| 2 | Jedes Loom-Modell hat einen Seeded-Bug-Test, der rot wird | CI-Job `loom-mutation` |
| 3 | Jedes Crate mit `unsafe` steht in `miri-scope.toml`, beide Aliasing-Modelle sauber | `miri_scope_gate.py`, Nightly |
| 4 | `kernel_matrix` vergleicht alle SIMD-Kernel mit der Referenz inklusive Unausgerichtetheit | Test grün unter Miri, ASan, nativ |
| 5 | Kein Benchmark scheitert am Harness; jedes Target hat Zeitbudget | Evidenz: 0 TIMEOUT ohne Teilergebnis |
| 6 | Durability-Benches laufen nur auf validiertem Medium | `fsync`-Probe im `env.txt`, sonst `UNGÜLTIG` |
| 7 | Graph-Insert skaliert linear (Exponent ≤ 1,2) und der Gate-Test zählt 0 Klone | Test + Nachtbench |
| 8 | Löschsemantik per ADR festgelegt, T-DEL-1 grün, kein Zusage-Test ohne Assertion | Tests + Grep-Gate |
| 9 | Compliance-Profil und Mandanten-Drop-Tests grün unter dokumentierter Semantik | Tests |
| 10 | Crash-Harness: Invarianten 1–5 grün, „fsync lügt“ wird erkannt | `crash`-Job |
| 11 | Evidenzlauf vollständig: 0 PENDING, Logs, Lock-Hash, sauberer Baum | Abschlussbericht des Runners |

---

## 11. Risiken des Plans

| Risiko | Wirkung | Gegenmaßnahme |
|---|---|---|
| Loom-Zustandsexplosion | Läufe nicht terminierend | max. 3 Threads, Preemption-Bound, minimale Modelle, Modell je Invariante statt Gesamtmodell |
| Fassade ändert Verhalten (Fairness, Poisoning) | subtile Regressionen | `parking_lot`-API 1:1, Bench-Gate ±3 %, Migration je Modul mit Stress davor und danach |
| `tokio`-Anteile nicht modellierbar | Lücke bleibt | Sans-IO-Kern (2.4), sonst `shuttle`, Rest per TSan und Stress, Lücke im Gate-Bericht ausweisen |
| Miri-Laufzeit | Nightly zu lang | Iterationen per `cfg!(miri)` kürzen, Seeds nur für Thread-Tests, Scope nach Risiko staffeln |
| Nightly-Drift | Miri bricht nach Update | Datum pinnen, monatlicher Bump-Job mit Review |
| Miri-Ausnahmen wuchern | Scheinsicherheit | Ausnahmenliste mit Begründung und Gegenmaßnahme, Warnung ab 5 je Crate |
| Basis+Delta-Umbau im Graph | Konsistenzfehler | Deterministisches Gate, Loom M5, differenzieller Test gegen die alte Implementierung (Referenzmodell als `#[cfg(test)]`) |
| Dedizierter Bench-Host fehlt | Gates bleiben rot | Übergangsweise lokal mit `messumgebung`-Gate; Läufe ohne Gate nur als `UNGÜLTIG` kennzeichnen |

---

## 12. Entschiedene Punkte vor Umsetzungsbeginn

Alle fünf ehemals offenen Punkte sind entschieden ([Entscheidungsregister](../decisions/README.md)):

1. **Löschsemantik** → **Option A** (DEC-001). Blockade von E2 aufgehoben; die Compliance-Frage ist beantwortet (getrennte Achsen).
2. **Ort der Fassade** → **neue Crate `contextra-sync`**, Ring 0, Klasse A, `may_depend_on = []`, ohne `tokio` (DEC-002). Änderungen: Workspace-Mitglied, `capabilities.toml`, Layering-Test (nach DEC-037); `deny.toml` unverändert.
3. **Zielmedium** → validiertes Blockgerät (ext4/xfs, nicht tmpfs/overlay), zwei getrennt berichtete Klassen **M-PLP** und **M-CONSUMER**, dedizierter Runner `[self-hosted, bench]`; Defaults ändern sich nur nach der Regel in DEC-003.
4. **Hypothesen [H]** → Folge je Hypothese unabhängig vom Diagnoseergebnis festgelegt (DEC-005, DEC-006); `store` nicht im Miri-Scope (`forbid(unsafe_code)`).
5. **Feldnamen** → gegen `contextra-types` abgeglichen: `EraseTarget::{Document{tenant,collection,key}, Collection{tenant,collection}, Tenant{tenant}}`; `Guarantee{gated,purged,crypto_erased}`; `ErasureState::{Requested,Planned,Gating,Gated,KeysDestroying,Purging,Verifying,Sealed,Completed,Failed{layer,attempt},Quarantined{layer}}`; `ErasureProfile::{Standard,Regulated}`; `AwaitLevel::{Accepted,Gated,Purged}`. `EraseOptions` liegt in `contextra-engine` (`erasure/api.rs`), **nicht** in `types`. Die Beispielcodes bleiben Skizzen und werden beim Schreiben der Tests gegen diese Typen compiliert (das Feld `h.reached.gated` des Beispiels ist ungeprüft).
