//! Neutraler Mess-Harness zum Vergleich von `contextra-store` (Backend A)
//! und `SQLite` mit FTS5 + Vektor-BLOB (Backend B).
//!
//! Alle Fehler werden über [`contextra_types::ContextraError`] weitergereicht;
//! Produktionscode verzichtet auf `unwrap`/`expect`/`panic!`/Indexierung per `[]`.

#![forbid(unsafe_code)]

pub mod backend;
pub mod canary;
pub mod corpus;
pub mod measure;
pub mod report;

pub use backend::{Backend, BackendKind, ChunkInput, SearchHit};
