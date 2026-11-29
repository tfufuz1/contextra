// FILE-CONTEXT
// ZWECK: Autarker Transaktions-Staging-Puffer für Vektoroperationen (Klasse A, kein `contextra-mvcc`).
// INVARIANTEN: Zero-Panic-Doktrin. Budgets (Operationen je Tx, Bytes je Tx, Bytes global) sind
//              dieselben Grenzwerte wie der frühere `contextra_mvcc::TxBuffer` mit Defaults.
//              Nicht übernommen: Shard-Anzahl und Transaktions-Timeout des früheren Puffers.
//              Der Index hat beide nie aktiv ausgewertet (kein Reaper-Aufruf).

use ahash::AHashMap;
use parking_lot::Mutex;

use crate::error::{Result, VectorError};
use crate::types::{DocId, TxId};

/// Maximale Anzahl gepufferter Operationen je Transaktion.
pub const MAX_OPS_PER_TX: usize = 10_000;
/// Maximales Byte-Budget je Transaktion (16 MiB).
pub const MAX_TX_STAGED_BYTES: usize = 16 * 1024 * 1024;
/// Globales Byte-Budget über alle Transaktionen (256 MiB).
pub const MAX_TOTAL_STAGED_BYTES: usize = 256 * 1024 * 1024;
/// Pauschaler Overhead je gepufferter Operation.
const ENTRY_OVERHEAD_BYTES: usize = 32;

/// Operation within a transactional staging buffer.
#[derive(Debug, Clone, PartialEq)]
pub enum VectorStagingOp {
    /// Insertion or update of a vector for a document.
    Insert { doc_id: DocId, embedding: Vec<f32> },
    /// Deletion of a document vector.
    Delete { doc_id: DocId },
}

impl VectorStagingOp {
    fn estimated_bytes(&self) -> usize {
        ENTRY_OVERHEAD_BYTES
            + match self {
                Self::Insert { embedding, .. } => {
                    embedding.len() * std::mem::size_of::<f32>()
                }
                Self::Delete { .. } => 0,
            }
    }
}

#[derive(Debug, Default)]
struct TxOps {
    ops: Vec<VectorStagingOp>,
    bytes: usize,
}

#[derive(Debug, Default)]
struct StagingState {
    per_tx: AHashMap<TxId, TxOps>,
    total_bytes: usize,
}

/// Transaktions-Staging-Puffer für Vektoroperationen.
#[derive(Debug, Default)]
pub struct VectorTxBuffer {
    state: Mutex<StagingState>,
}

impl VectorTxBuffer {
    /// Erstellt einen leeren Puffer mit den Standardbudgets.
    pub fn new() -> Self {
        Self::default()
    }

    /// Puffert eine Operation. Verletzt sie ein Budget, bleibt der Puffer unverändert.
    pub fn stage(&self, tx: TxId, op: VectorStagingOp) -> Result<()> {
        let op_bytes = op.estimated_bytes();
        let mut state = self.state.lock();
        let (tx_ops, tx_bytes) = {
            let entry = state.per_tx.get(&tx);
            (
                entry.map_or(0, |t| t.ops.len()),
                entry.map_or(0, |t| t.bytes),
            )
        };
        if tx_ops + 1 > MAX_OPS_PER_TX {
            return Err(VectorError::Limit(format!(
                "transaction {tx:?} exceeds {MAX_OPS_PER_TX} staged operations"
            )));
        }
        if tx_bytes + op_bytes > MAX_TX_STAGED_BYTES {
            return Err(VectorError::Limit(format!(
                "transaction {tx:?} staging budget exceeded: {tx_bytes} + {op_bytes} > {MAX_TX_STAGED_BYTES}"
            )));
        }
        if state.total_bytes + op_bytes > MAX_TOTAL_STAGED_BYTES {
            return Err(VectorError::Limit(format!(
                "global staging budget exceeded: {} + {op_bytes} > {MAX_TOTAL_STAGED_BYTES}",
                state.total_bytes
            )));
        }
        let entry = state.per_tx.entry(tx).or_default();
        entry.ops.push(op);
        entry.bytes += op_bytes;
        state.total_bytes += op_bytes;
        Ok(())
    }

    /// Entnimmt alle gepufferten Operationen einer Transaktion und gibt deren Budget frei.
    pub fn drain(&self, tx: TxId) -> Vec<VectorStagingOp> {
        let mut state = self.state.lock();
        match state.per_tx.remove(&tx) {
            Some(tx_ops) => {
                state.total_bytes = state.total_bytes.saturating_sub(tx_ops.bytes);
                tx_ops.ops
            }
            None => Vec::new(),
        }
    }

    /// Verwirft alle gepufferten Operationen einer Transaktion.
    pub fn discard(&self, tx: TxId) {
        drop(self.drain(tx));
    }
}
