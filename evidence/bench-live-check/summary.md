# Contextra Benchmark und Belastungstest

- Commit `5e4f2d3af` (2026-12-19 20:27:13 +0100), Branch `main`, ungespeicherte Aenderungen: True, Cargo.lock `7184b8d4c69f`, reproduzierbar: NEIN
- Start 2026-12-19T19:32:38+00:00, Dauer 22.9 min, Profil `laptop`, Wiederholungen je Bench 3 (adaptiv bis 5 bei CV > 30 %) — **nicht entscheidungsfaehig: Messung n=3 < 5**
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9 GiB RAM
- CPU: AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx
- Toolchain: rustc 1.89.0 (29483883e 2025-08-04)
- Messverzeichnis: `<REPO>/evidence/bench-live-check/tmp`, fsync wirksam: True
- native: False, Overflow-Checks aus: False, tune: False

## Gesamt

- **FAIL**: 4
- **INFO**: 1
- **PASS**: 19

**Warnungen zur Messumgebung:**
- Swap belegt (2295 MiB), aber ruhend (0 Seiten I/O -> kein Messabbruch)
- RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited`)
- Arbeitsbaum dirty: Lauf nicht exakt reproduzierbar (worktree.patch liegt bei)

## Rote Schritte, Abbrueche und Luecken

| Schritt | Status | Sek | Detail | Log |
|---|---|---|---|---|
| `clippy` | FAIL | 338.7 | 18/22 Crates gruen; rot: e2e(2), ports(2), store(13), testkit(2) | `logs/009_clippy.log` |
| `arch_gate` | FAIL | 9.1 | error: test failed, to rerun pass `-p contextra-arch-tests --test arch` | `logs/014_arch_gate.log` |
| `gate_docs_consistency` | FAIL | 7.1 | rc=1 | `logs/018_gate_docs_consistency.log` |
| `gate_workspace_map` | FAIL | 0.4 | rc=1 | `logs/019_gate_workspace_map.log` |

## Abdeckungsmatrix (schlechtester Status je Crate; `-` = kein Schritt geplant = Evidenzluecke)

| Crate | stress | loom | miri | asan | tsan | fuzz |
|---|---|---|---|---|---|---|
| store | - | - | - | - | - | - |

Crates mit `unsafe` (Anzahl) und Miri-Abdeckung: simd=369 (OHNE Miri!), sys=55 (OHNE Miri!)

## Ressourcenverbrauch (Top 12 nach CPU-Zeit)

| Schritt | Wand s | CPU user s | CPU sys s | Spitzen-RSS MiB |
|---|---:|---:|---:|---:|
| `gate_release_ohne_fault` | 347.1 | 308.1 | 33.2 | 984.7 |
| `clippy` | 338.7 | 275.4 | 47.4 | 763.8 |
| `zero_panic_clippy` | 199.3 | 173.2 | 18.7 | 685.7 |
| `build__store__lsm_commit_probe_bench` | 177.7 | 169.7 | 4.6 | 965.1 |
| `store_fault_injection` | 51.9 | 52.2 | 7.2 | 808.8 |
| `arch_gate` | 9.1 | 4.5 | 0.3 | 59.2 |
| `fmt` | 4.9 | 4.5 | 0.2 | 81.0 |
| `gate_docs_consistency` | 7.1 | 1.7 | 2.5 | 36.2 |
| `deny` | 2.3 | 1.8 | 1.0 | 150.4 |
| `gate_erasure_gates` | 1.8 | 1.6 | 0.0 | 36.2 |
| `audit` | 2.4 | 0.7 | 0.6 | 101.3 |
| `gate_no_global_faults` | 1.3 | 1.1 | 0.0 | 36.2 |

## Evidenz-Vollstaendigkeit

| Gruppe | geplant | PASS/INFO | rot (FAIL/TIMEOUT/PARTIAL/UNGUELTIG/ABGEBROCHEN) | Luecke (SKIPPED) |
|---|---|---|---|---|
| setup | 5 | 5 | 0 | 0 |
| build | 1 | 1 | 0 | 0 |
| check | 18 | 14 | 4 | 0 |

## Nicht gemessen (aus diesem Lauf nicht ableitbar)

- Hybrid-Retrieval gegen bestes Einzelsignal (P1): kein Korpus mit echten Embeddings
- Hybrid-Recall gegen echte Embeddings (scale-100k nutzt synthetische Zufallsvektoren: Recall@10 der Vektorsuche, Hybrid-Latenz, Reopen)
- Reranking (keine ONNX-Inferenz)

## Alle Schritte

| Gruppe | Schritt | Status | Sek | CPU s | RSS MiB | Detail |
|---|---|---|---|---|---|---|
| setup | `system_deps` | PASS | 0.0 | 0.0 | 0.0 | cc, git, curl, make vorhanden |
| setup | `rust_toolchain` | PASS | 0.1 | 0.0 | 0.0 | cargo 1.89.0 (c24e10642 2025-06-23) \| Pin 1.89.0 |
| setup | `workspace_metadata` | PASS | 0.1 | 0.0 | 0.0 | 22 Workspace-Crates, 22 ausgewaehlt, target=<REPO>/target |
| setup | `cargo_fetch` | PASS | 0.7 | 0.0 | 0.0 | Abhaengigkeiten offline im Cache vorhanden |
| setup | `messumgebung` | INFO | 178.5 | 0.0 | 0.0 | Swap belegt (2295 MiB), aber ruhend (0 Seiten I/O -> kein Messabbruch); RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Complia |
| build | `build__store__lsm_commit_probe_bench` | PASS | 177.7 | 174.3 | 965.1 |  |
| check | `unsafe_inventar` | PASS | 2.3 | 0.0 | 0.0 | 424 unsafe in 2 Crates (nur Inseln; Miri/ASan-Status siehe Abdeckungsmatrix): simd=369, sys=55 |
| check | `panic_flaeche` | PASS | 0.8 | 0.0 | 0.0 | 29 unwrap/expect/panic!/todo im Produktionscode (Slice-Indexierung: siehe clippy): infer-http=29 |
| check | `fmt` | PASS | 4.9 | 4.7 | 81.0 |  |
| check | `clippy` | FAIL | 338.7 | 322.8 | 763.8 | 18/22 Crates gruen; rot: e2e(2), ports(2), store(13), testkit(2) |
| check | `check_tooling` | PASS | 0.2 | 0.0 | 0.0 | cargo-deny, cargo-audit vorhanden |
| check | `deny` | PASS | 2.3 | 2.8 | 150.4 |  |
| check | `audit` | PASS | 2.4 | 1.3 | 101.3 |  |
| check | `zero_panic_clippy` | PASS | 199.3 | 191.9 | 685.7 | Zero-Panic-Gate fuer alle 22 Crates gruen |
| check | `arch_gate` | FAIL | 9.1 | 4.8 | 59.2 | error: test failed, to rerun pass `-p contextra-arch-tests --test arch` |
| check | `gate_erasure_gates` | PASS | 1.8 | 1.6 | 36.2 |  |
| check | `gate_no_global_faults` | PASS | 1.3 | 1.1 | 36.2 |  |
| check | `gate_bench_inventory` | PASS | 0.2 | 0.1 | 36.1 |  |
| check | `gate_docs_consistency` | FAIL | 7.1 | 4.2 | 36.2 | rc=1 |
| check | `gate_workspace_map` | FAIL | 0.4 | 0.3 | 36.2 | rc=1 |
| check | `gate_git_hygiene` | PASS | 0.4 | 0.3 | 36.2 |  |
| check | `gate_release_ohne_fault` | PASS | 347.1 | 341.3 | 984.7 |  |
| check | `store_fault_injection` | PASS | 51.9 | 59.4 | 808.8 |  |
| check | `fsync_syscall_check` | PASS | 40.3 | 0.0 | 0.0 | 11244 Sync-Syscalls, fsync/fdatasync-Median 2117.0 us (Wanduhrzeit, inklusive strace-Overhead) |
