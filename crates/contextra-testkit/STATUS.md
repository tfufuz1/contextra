# `contextra-testkit` — Status & Entwickler-Kommunikation (`STATUS.md`)

> Normative Basis: [`docs/SPEC.md`](../../docs/SPEC.md) (MSA v3.1) · Stand: 2026-12-01

## 1. Aktueller Gesamtstand

- **Phase:** Spezifikations-Synchronisation auf MSA v3.1 (`R0`–`R4` Vorbereitung).
- **Letzter verifizierter Build-/Test-Stand:** Statischer Audit am `HEAD` (`a4dfa1e79`). **Aktiver Blocker:** `tests/invariant_coverage.rs` schlägt fehl (`E-DOC-04`: `docs/erasure/13-contextra-testkit.md` fehlt), da der Rückbau `WP R0.3a` (`D-34`) noch aussteht.
- **Nächster Meilenstein:** `WP-TK-01` im Rahmen von `WP R0.3a` umsetzen.

---

## 2. Work-Package-Board

| WP-ID | Titel | Status | Owner/Lock | Berührte Dateien | Abhängigkeiten | Nächster Schritt |
| --- | --- | --- | --- | --- | --- | --- |
| **WP-TK-01** | `CrashVfs` entkoppeln & Erasure-Altlasten zurückbauen (`R0.3a`) | `TODO` | – | `Cargo.toml`, `src/lib.rs`, `src/conformance/mod.rs`, Erasure-Module, `tests/invariant_coverage.rs` | `contextra-ports` (`R0.3a`) | Nach Port-Rückbau `CrashVfs`-Gate entfernen & Erasure-Dateien löschen |
| **WP-TK-02** | `InMemoryStorageEngine` & `conformance::storage` auf `KvPair` (`R2.1`) | `TODO` | – | `src/in_memory_store.rs`, `src/conformance/storage.rs` | `WP-TK-01`, `contextra-ports` (`R2.1`) | Warten auf `KvPair = (Bytes, Bytes)` in `ports` |
| **WP-TK-03** | `TestMetricsSink` auf `parking_lot::Mutex` umstellen | `TODO` | – | `src/mocks.rs` | – | Optionaler Cleanup-PR |

---

## 3. Offene Übergaben / Handoff-Notizen

- `[2026-12-01] [Principal-Eng] [WP-TK-01]:` `docs/SPEC.md` §3.1 behält `CrashVfs` explizit als Kernbestandteil von `contextra-testkit`, während §3.2 (`D-34`) alle Erasure-Mocks/Gates/Canary/Erasure-Modelle streicht. Beim Ausführen von `R0.3a` **zuerst** `#[cfg(feature = "erasure-conformance")]` von `pub mod crash_vfs` entfernen, bevor das Feature gelöscht wird.
- `[2026-12-01] [Principal-Eng] [WP-TK-02]:` `InMemoryStorageEngine` nutzt bereits `bytes::Bytes` als Import, speichert intern aber noch `Vec<u8>`. Bei `R2.1` Signaturen synchron mit `contextra-ports` auf `KvPair = (Bytes, Bytes)` ziehen.
