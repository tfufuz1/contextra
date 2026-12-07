# Contextra Benchmark und Belastungstest

- Commit `5e734d857` (2026-12-07 02:19:28 +0100), Branch `main`, ungespeicherte Aenderungen: True, Cargo.lock `6b92645ca5b0`, reproduzierbar: NEIN
- Start 2026-12-07T01:19:34+00:00, Dauer 5.1 min, Profil `laptop`, Wiederholungen je Bench 1 (adaptiv bis 5 bei CV > 30 %)
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9 GiB RAM
- CPU: AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx
- Toolchain: rustc 1.89.0 (29483883e 2025-08-04)
- Messverzeichnis: `<REPO>/evidence/bench-20261207T011934Z-5e734d857/tmp`, fsync wirksam: True
- native: False, Overflow-Checks aus: False, tune: False

## Gesamt

- **FAIL**: 1
- **SKIPPED**: 1
- **PASS**: 4

**MESSUNG UNGUELTIG ODER EINGESCHRAENKT:**
- Umgebung: Swap in Benutzung (7082 MiB, I/O=46 Seiten; --tune versucht swapoff, sonst `sudo swapoff -a`)
- Gate blockiert: bench/harness wurden uebersprungen

**Warnungen zur Messumgebung:**
- Swap in Benutzung (7082 MiB, I/O=46 Seiten; --tune versucht swapoff, sonst `sudo swapoff -a`)
- RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited`)
- Arbeitsbaum dirty: Lauf nicht exakt reproduzierbar (worktree.patch liegt bei)

## Rote Schritte, Abbrueche und Luecken

| Schritt | Status | Sek | Detail | Log |
|---|---|---|---|---|
| `messumgebung` | FAIL | 303.3 | Messumgebung ungueltig, bench/harness werden uebersprungen: Swap in Benutzung (7082 MiB, I/O=46 Seiten; --tune versucht swapoff, sonst `sudo swapoff -a`) \| Abhilfe: --tune (root/sudo), Host beruhigen, oder --allow-dirty-env (Ergebnisse UNGUELTIG) | `logs/004_messumgebung.log` |
| `bench__bench__competitive_kv` | SKIPPED | 0.0 | Messumgebung ungueltig (siehe Schritt `messumgebung`); --tune, Host beruhigen oder --allow-dirty-env | `logs/005_bench__bench__competitive_kv.log` |

## Abdeckungsmatrix (schlechtester Status je Crate; `-` = kein Schritt geplant = Evidenzluecke)

| Crate | stress | loom | miri | asan | tsan | fuzz |
|---|---|---|---|---|---|---|
| bench | - | - | - | - | - | - |

## Evidenz-Vollstaendigkeit

| Gruppe | geplant | PASS/INFO | rot (FAIL/TIMEOUT/PARTIAL/UNGUELTIG/ABGEBROCHEN) | Luecke (SKIPPED) |
|---|---|---|---|---|
| setup | 5 | 4 | 1 | 0 |
| bench | 1 | 0 | 0 | 1 |

## Nicht gemessen (aus diesem Lauf nicht ableitbar)

- Hybrid-Retrieval gegen bestes Einzelsignal (P1): kein Korpus mit echten Embeddings
- Recall in der Skalierungsleiter (scale-100k misst nur Vektorsuche: Latenz, Einfuegerate, RSS)
- Reranking (keine ONNX-Inferenz)

## Alle Schritte

| Gruppe | Schritt | Status | Sek | CPU s | RSS MiB | Detail |
|---|---|---|---|---|---|---|
| setup | `system_deps` | PASS | 0.0 | 0.0 | 0.0 | cc, git, curl, make vorhanden |
| setup | `rust_toolchain` | PASS | 0.1 | 0.0 | 0.0 | cargo 1.89.0 (c24e10642 2025-06-23) \| Pin 1.89.0 |
| setup | `workspace_metadata` | PASS | 0.1 | 0.0 | 0.0 | 23 Workspace-Crates, 23 ausgewaehlt, target=<REPO>/target |
| setup | `cargo_fetch` | PASS | 0.1 | 0.0 | 0.0 | Abhaengigkeiten offline im Cache vorhanden |
| setup | `messumgebung` | FAIL | 303.3 | 0.0 | 0.0 | Messumgebung ungueltig, bench/harness werden uebersprungen: Swap in Benutzung (7082 MiB, I/O=46 Seiten; --tune versucht swapoff, sonst `sudo |
| bench | `bench__bench__competitive_kv` | SKIPPED | 0.0 | 0.0 | 0.0 | Messumgebung ungueltig (siehe Schritt `messumgebung`); --tune, Host beruhigen oder --allow-dirty-env |
