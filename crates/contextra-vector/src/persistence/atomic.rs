// FILE-CONTEXT
// ZWECK: Kompatibilitäts-Wrapper um die einheitliche Durable-Write-Primitive.
// INVARIANTEN: INV-VEC-FSYNC-1 (Fehler aus fsync/rename/Dir-Sync werden propagiert).

use std::io;
use std::path::Path;

/// Schreibt `data` atomar nach `destination`.
///
/// Dünner Wrapper um [`super::durable::write_atomic_bytes`]; Verzeichnis-Sync-Fehler werden
/// auf Unix propagiert statt verschluckt.
#[deprecated(since = "0.1.0", note = "use persistence::durable::write_atomic_bytes")]
pub fn write_atomic(destination: &Path, data: &[u8]) -> io::Result<()> {
    super::durable::write_atomic_bytes(destination, data)
        .map(|_| ())
        .map_err(io::Error::from)
}
