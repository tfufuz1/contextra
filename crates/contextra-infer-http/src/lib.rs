#![deny(dead_code)]
#![forbid(unsafe_code)]
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod client;
#[cfg(feature = "client")]
mod embedding;
pub mod error;
#[cfg(all(feature = "client", feature = "ports-compat"))]
pub mod factory;
pub mod model_info;
pub mod traits;

pub use client::{build_rag_prompt, xml_escape};
#[cfg(feature = "client")]
pub use client::{
    read_response_bytes, read_response_text, CircuitBreaker, Dialect, EgressAuditSink,
    EndpointPolicy, NoopEgressAuditSink, OllamaClient, OllamaConfig, PayloadGate,
    PermissivePayloadGate, DEFAULT_BASE_URL, DEFAULT_EMBED_MODEL,
};

#[cfg(feature = "client")]
pub use embedding::OllamaEmbedder;
pub use error::{OllamaError, Result};
// Clock/Rng kommen ausschließlich aus `contextra-ports` (B-25, D-178).
pub use contextra_ports::{Clock, Rng, SeededRng, SystemClock};
pub use model_info::{known_dimension, ModelInfo};
pub use traits::{AsyncEmbedder, BoxFuture, Embedder, TextGenerator};
