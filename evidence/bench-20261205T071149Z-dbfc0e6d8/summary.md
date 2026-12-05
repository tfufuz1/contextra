# Contextra Benchmark und Belastungstest

> **UNVOLLSTAENDIG:** Abbruch durch Benutzer (Strg-C) (ABGEBROCHEN: 1, PENDING: 0)

- Commit `dbfc0e6d8` (2026-12-05 07:24:52 +0100), Branch `main`, ungespeicherte Aenderungen: True, Cargo.lock `e0d18476e9f4`, reproduzierbar: NEIN
- Start 2026-12-05T07:11:49+00:00, Dauer 0.3 min, Profil `standard`, Wiederholungen je Bench 3 (adaptiv bis 5 bei CV > 30 %)
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9 GiB RAM
- CPU: AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx
- Toolchain: rustc 1.89.0 (29483883e 2025-08-04)
- Messverzeichnis: `<REPO>/evidence/bench-20261205T071149Z-dbfc0e6d8/tmp`, fsync wirksam: True
- native: False, Overflow-Checks aus: False, tune: False

## Gesamt

- **ABGEBROCHEN**: 1
- **PASS**: 4

## Rote Schritte, Abbrueche und Luecken

| Schritt | Status | Sek | Detail | Log |
|---|---|---|---|---|
| `messumgebung` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `logs/004_messumgebung.log` |

## Abdeckungsmatrix (schlechtester Status je Crate; `-` = kein Schritt geplant = Evidenzluecke)

| Crate | stress | loom | miri | asan | tsan | fuzz |
|---|---|---|---|---|---|---|
| arch-tests | - | - | - | - | - | - |
| bench | - | - | - | - | - | - |
| checkpoint | - | - | - | - | - | - |
| cli | - | - | - | - | - | - |
| contextra | - | - | - | - | - | - |
| crypto | - | - | - | - | - | - |
| db | - | - | - | - | - | - |
| e2e | - | - | - | - | - | - |
| engine | - | - | - | - | - | - |
| graph | - | - | - | - | - | - |
| gui | - | - | - | - | - | - |
| infer-http | - | - | - | - | - | - |
| mcp | - | - | - | - | - | - |
| mvcc | - | - | - | - | - | - |
| ports | - | - | - | - | - | - |
| rank | - | - | - | - | - | - |
| simd | - | - | - | - | - | - |
| store | - | - | - | - | - | - |
| sync | - | - | - | - | - | - |
| sys | - | - | - | - | - | - |
| testkit | - | - | - | - | - | - |
| text | - | - | - | - | - | - |
| types | - | - | - | - | - | - |
| vector | - | - | - | - | - | - |

## Evidenz-Vollstaendigkeit

| Gruppe | geplant | PASS/INFO | rot (FAIL/TIMEOUT/PARTIAL/UNGUELTIG/ABGEBROCHEN) | Luecke (SKIPPED) |
|---|---|---|---|---|
| setup | 5 | 4 | 1 | 0 |

## Nicht gemessen (aus diesem Lauf nicht ableitbar)

- Hybrid-Retrieval gegen bestes Einzelsignal (P1): kein Korpus mit echten Embeddings
- Recall in der Skalierungsleiter (scale-100k misst nur Vektorsuche: Latenz, Einfuegerate, RSS)
- Reranking (keine ONNX-Inferenz)

## Alle Schritte

| Gruppe | Schritt | Status | Sek | CPU s | RSS MiB | Detail |
|---|---|---|---|---|---|---|
| setup | `system_deps` | PASS | 0.0 | 0.0 | 0.0 | cc, git, curl, make vorhanden |
| setup | `rust_toolchain` | PASS | 0.1 | 0.0 | 0.0 | cargo 1.89.0 (c24e10642 2025-06-23) \| Pin 1.89.0 |
| setup | `workspace_metadata` | PASS | 0.1 | 0.0 | 0.0 | 24 Workspace-Crates, 24 ausgewaehlt, target=<REPO>/target |
| setup | `cargo_fetch` | PASS | 0.1 | 0.0 | 0.0 | Abhaengigkeiten offline im Cache vorhanden |
| setup | `messumgebung` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
