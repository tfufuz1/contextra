# Contextra Benchmark und Belastungstest

> **UNVOLLSTAENDIG:** Zwischenstand (Lauf noch aktiv) (ABGEBROCHEN: 0, PENDING: 1)

- Commit `5e734d857` (2026-12-07 02:19:28 +0100), Branch `main`, ungespeicherte Aenderungen: True, Cargo.lock `6b92645ca5b0`, reproduzierbar: NEIN
- Start 2026-12-07T01:26:43+00:00, Dauer 1.4 min, Profil `laptop`, Wiederholungen je Bench 1 (adaptiv bis 5 bei CV > 30 %)
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9 GiB RAM
- CPU: AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx
- Toolchain: rustc 1.89.0 (29483883e 2025-08-04)
- Messverzeichnis: `<REPO>/evidence/bench-20261207T012643Z-5e734d857/tmp`, fsync wirksam: True
- native: False, Overflow-Checks aus: False, tune: False

## Gesamt

- **PENDING**: 1
- **INFO**: 1
- **PASS**: 4

**MESSUNG UNGUELTIG ODER EINGESCHRAENKT:**
- Umgebung: Swap in Benutzung (6478 MiB, I/O=11 Seiten; --tune versucht swapoff, sonst `sudo swapoff -a`)

**Warnungen zur Messumgebung:**
- Swap in Benutzung (6478 MiB, I/O=11 Seiten; --tune versucht swapoff, sonst `sudo swapoff -a`)
- RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited`)
- Arbeitsbaum dirty: Lauf nicht exakt reproduzierbar (worktree.patch liegt bei)

## Rote Schritte, Abbrueche und Luecken

Keine.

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
| setup | `cargo_fetch` | PASS | 0.2 | 0.0 | 0.0 | Abhaengigkeiten offline im Cache vorhanden |
| setup | `messumgebung` | INFO | 83.0 | 0.0 | 0.0 | UNGUELTIG-Modus (--allow-dirty-env): Swap in Benutzung (6478 MiB, I/O=11 Seiten; --tune versucht swapoff, sonst `sudo swapoff -a`); RLIMIT_M |
| bench | `bench__bench__competitive_kv` | PENDING | 0.0 | 0.0 | 0.0 |  |
