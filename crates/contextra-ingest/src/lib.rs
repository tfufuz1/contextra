//! `contextra-ingest`: aus Dateibytes deterministisch Chunks (Ring 2, `D-139`).
//!
//! Format erkennen (`detect`), Text und Struktur extrahieren (`formats`: Text, PDF,
//! DOCX, E-Mail), kanonisieren (`canonical`) und in Abschnitte schneiden (`sections`).
//! Das Crate besitzt den einzigen Chunker des Workspace.
//!
//! # Invarianten
//! - Kein `unsafe`, kein Panic im Produktionscode, kein I/O außer den übergebenen Bytes.
//! - Gleiche Bytes und gleiche Konfiguration ergeben gleiche Chunks.

#![forbid(unsafe_code)]

pub mod canonical;
pub mod detect;
pub mod error;
pub mod extractor;
pub mod format;
pub mod formats;
pub mod ir;
pub mod limits;
pub mod registry;
pub mod safe;
pub mod sections;

pub use error::{IngestError, LimitKind};

#[doc(hidden)]
pub mod fuzz_support;
