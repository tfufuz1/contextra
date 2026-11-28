---
title: "Changelog Spezifikation"
kind: meta
status: informativ
---

# Changelog Spezifikation

## 2026-11-28 — Neuordnung der docs/

Die Dokumente wurden getrennt in Norm (`spec/`, `decisions/`), Status (`status/`), Plan (`plan/`), Referenz (`reference/`) und Analyse (`analysis/`). Statusangaben wurden aus den Normtexten entfernt. Alt-IDs sind in [MIGRATION](MIGRATION.md) geführt.

Inhaltliche Korrekturen dieses Schrittes:

- INV-M1…M5, INV-IO1, INV-C1/C2 waren doppelt definiert (MSA §6.1 und Store-Spezifikation §3). Die Definition steht jetzt einmal in [invariants.md](spec/store/invariants.md).
- INV-VEC-* waren doppelt (MSA §7.3 und Vector-Spezifikation §3). Die Tabelle ist kanonisch in [invariants.md](spec/vector/invariants.md).
- Verzeichnis-Sync unter Windows: typisierter Fehler statt No-op (siehe DEC-047).

## Vorherige Stände

Die bisherigen Stände sind in der Git-Historie des Repos erhalten. Der Anhang B der MSA v2.0 (Änderungen gegenüber MSA v1.1) folgt unverändert.

### Anhang B – Änderungen gegenüber MSA v1.1

| Nr | Korrektur | Beleg |
| --- | --- | --- |
| B-1 | HEAD `4bce39fc4` ⇒ `d9ebd1192`; Erasure-Dokumente Rev. 2 (`00`–`14`, Befunde K-1…K-60) eingearbeitet. v1.1 kannte nur K-1…K-30, A-1…A-3 | `docs/erasure/00`, `14` |
| B-2 | v1.1 §6.1 „übrige Layer … noch nicht gebaut“ ist falsch: Store-Kernel, Engine-Treiber, MCP-Werkzeuge, Testkit, `TextErasure`, `HnswErasure` existieren. Ersetzt durch §5.3 | `store/src/erasure/`, `engine/src/erasure/` |
| B-3 | A-3 ist erledigt (`LAYER_TEXT`, `LAYER_CHECKPOINTS`). A-1, A-2, A-4…A-8 neu aufgenommen | `ports/src/scanner/layer.rs`, Commit `71c7a9135` |
| B-4 | v1.1 nannte Gates L1/U/P/D/B „bestehend“. Tatsächlich laufen nur Erasure-Gates, Testkit/Loom und Release-Grenze in CI; L1/U sind wirkungslos, D und L2 existieren nicht, es gibt keinen Build/Test/Clippy/Deny-CI | §8.1, E-29 |
| B-5 | HashMap/HashSet sind **workspace-weit** verboten (`clippy.toml`), nicht nur in der Löschkette | `clippy.toml` |
| B-6 | `onnx` aus der Liste erlaubter `cfg`-Werte entfernt | Root-`Cargo.toml` `check-cfg` |
| B-7 | WP-S1/S2/S3 präzisiert: `wal/file.rs` auf `VfsFile`, `ManifestState`, `CURRENT_MANIFEST_VERSION = 2`, `rollover(&self)`, `RecoveryPolicy` existieren; verbleibend sind `tokio::fs` in `wal/mod.rs:66`, `lsm/engine.rs`, `scanner/*` und globale Fault-`static`s | §6.2 |
| B-8 | CRC32C-Doku im Code behoben, Rest nur `store/README.md`; Temp-Namen (E-09) sind in keinem der drei Writer umgesetzt | R-8, R-9 |
| B-9 | KV-Cache-Rückbau (#6094) berücksichtigt: Matrix-Zeile 15, `05` §3 | E-32 |
| B-10 | Neu: fehlende Quellen (Konzept, `governance/`, `PLAN.md`, `VETOES.md`), Facade-Zählung unklar (PA-20) | §2, E-30, E-33 |
| B-11 | Struktur: Lesekarte, Crate-Karte, ein globaler Arbeitsplan (§9) statt WP-Listen je Abschnitt; Anhang D (Widersprüche W-1…W-25) entfällt, da jede Zeile bereits in Anhang A steht; Rollout-/Hotfix-Tabelle v1.1 §10.2 durch §9 ersetzt | – |
| B-12 | Aussagen zu `cargo check`/Testläufen (v1.1 §0.5) entfernt, da hier nicht reproduzierbar | Verifikationsgrenze |

| B-13 | Rev. 3: alle offenen Fachfragen in Entscheidungsregister entschieden; E-16/E-22 geschlossen; E-35…E-38 neu; PA-02…PA-09, PA-14…PA-17, PA-20, PA-21 beantwortet | Entscheidungsregister §1–§3 |

---
