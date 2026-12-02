//! Adapters between engine primitives and the erasure ports.

use contextra_ports::erasure::{Bytes, PrivilegedRead};
use contextra_ports::scanner::WitnessLayer;
use contextra_ports::{BoxFuture, Cancel, ErasureKernel, ProgressSink};
use contextra_types::{ErasureError, ErasureId, LayerProgress};
use std::sync::Arc;
use tokio_util::sync::CancellationToken;

/// `PrivilegedRead` adapter that prepends a fixed tenant prefix to physical keys and strips it from
/// scanned key results so collection-scoped layers (e.g., `TextErasure`) match LSM-level scopes.
pub(crate) struct PrefixedPrivilegedRead {
    inner: Arc<dyn PrivilegedRead>,
    prefix: Vec<u8>,
}

impl PrefixedPrivilegedRead {
    pub(crate) fn new(inner: Arc<dyn PrivilegedRead>, prefix: Vec<u8>) -> Self {
        Self { inner, prefix }
    }

    fn prefixed(&self, raw: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.prefix.len() + raw.len());
        out.extend_from_slice(&self.prefix);
        out.extend_from_slice(raw);
        out
    }
}

impl PrivilegedRead for PrefixedPrivilegedRead {
    fn get<'a>(&'a self, raw_key: &'a [u8]) -> BoxFuture<'a, Result<Option<Bytes>, ErasureError>> {
        let key = self.prefixed(raw_key);
        Box::pin(async move { self.inner.get(&key).await })
    }

    fn scan_prefix<'a>(
        &'a self,
        prefix: &'a [u8],
        after: Option<&'a [u8]>,
        limit: usize,
    ) -> BoxFuture<'a, Result<Vec<(Bytes, Bytes)>, ErasureError>> {
        let full_prefix = self.prefixed(prefix);
        let full_after = after.map(|a| self.prefixed(a));
        let strip_len = self.prefix.len();
        Box::pin(async move {
            let rows = self
                .inner
                .scan_prefix(&full_prefix, full_after.as_deref(), limit)
                .await?;
            Ok(rows
                .into_iter()
                .map(|(k, v)| {
                    let stripped = if k.starts_with(&self.prefix) {
                        k.slice(strip_len..)
                    } else {
                        k
                    };
                    (stripped, v)
                })
                .collect())
        })
    }
}

/// `ProgressSink` that persists layer progress through the kernel (write-ahead).
pub struct KernelProgress {
    /// Kernel receiving the progress records.
    pub kernel: Arc<dyn ErasureKernel>,
    /// Job the progress belongs to.
    pub id: ErasureId,
}

impl ProgressSink for KernelProgress {
    fn record<'a>(
        &'a self,
        layer: &'a WitnessLayer,
        p: &'a LayerProgress,
    ) -> BoxFuture<'a, Result<(), ErasureError>> {
        Box::pin(async move { self.kernel.record_layer(self.id, layer, p).await })
    }
}

/// `Cancel` port backed by a `tokio_util` token.
#[derive(Clone)]
pub struct TokenCancel(pub CancellationToken);

impl Cancel for TokenCancel {
    fn is_cancelled(&self) -> bool {
        self.0.is_cancelled()
    }

    fn cancelled(&self) -> BoxFuture<'_, ()> {
        Box::pin(self.0.cancelled())
    }
}
