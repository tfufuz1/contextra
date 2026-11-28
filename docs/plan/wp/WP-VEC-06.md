---
title: "WP-VEC-06 Fehlermodell und Panic-Safety (FND-VEC-06, FND-VEC-07)"
kind: wp
status: offen
id: WP-VEC-06
verified_at: null
spec_basis: d9ebd1192
source: Vector-Spez.
---

# WP-VEC-06 — Fehlermodell und Panic-Safety (FND-VEC-06, FND-VEC-07)

```rust
#[derive(Debug, thiserror::Error)]
pub enum VecError {
    #[error("io: {0}")] Io(#[from] std::io::Error),
    #[error("format: {0}")] Format(FormatError),      // UnsupportedVersion, UnsupportedFlags, DocIdWidth, BadMagic
    #[error("corrupt: {section} @{offset}")] Corrupt { section: Section, offset: u64, kind: CorruptKind }, // Truncated, Checksum, OutOfBounds, BadNeighbor
    #[error("config: {0}")] Config(ConfigError),
    #[error("limit: {0}")] Limit(LimitError),
    #[error("durability poisoned")] DurabilityPoisoned,
    #[error("index needs repair")] Poisoned,
}
```

- `VecError::is_recoverable_by_rebuild()` entscheidet für DiskANN-Fallback (`DiskAnnFallbackPolicy`) typisiert statt per String-Match.
- `From<VecError> for ContextraError` liegt in `compat`.
- **Mutations-Guard:** Mehrstufige Graphmutationen laufen in `MutationGuard<'a>`. Wird er ohne `finish()` gedroppt (Panic/Unwind), setzt `Drop` das Flag `needs_repair`. Alle Folgeoperationen prüfen das Flag (einzelner relaxed Atomic-Load) und liefern `VecError::Poisoned`. `repair()` baut aus dem letzten validen Snapshot neu auf oder validiert/heilt Nachbarschaften.
- Lint-Hygiene: `#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing, clippy::todo, clippy::unimplemented, clippy::unreachable))]`; alle `allow(...)` in Nicht-Test-Code entfernen oder mit Begründungskommentar und Ticket versehen; wirkungsloses `cfg_attr(test, allow)` auf `pub use` in `lib.rs` entfernen.
- Deprecated-Re-Exports (`hnsw_scanner`, `hnsw_purger`, …): `#[deprecated(since = "0.1", note = "…")]`, Entfernung in 0.2, `#[allow(deprecated)]` nur an einer Stelle.

**Akzeptanz:** Test, der per Fault-Injection (`fault_injection_insert_target` existiert bereits) einen Panic mitten im Insert auslöst: danach `Err(Poisoned)` statt stiller Inkonsistenz; `repair()` stellt Recall-Gleichheit zum Referenz-Rebuild her.
