use contextra_ports::VfsFile;
use std::io;

/// Anhängen mit `fsync` je Aufruf; füllt die Platzreserve, wo `preallocate` fehlt.
pub(crate) struct AppendFile {
    file: Box<dyn VfsFile>,
    committed_len: u64,
    poisoned: bool,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum IoFault {
    #[error("partial append failed after {written} bytes: {source}")]
    PartialWrite { written: usize, source: io::Error },
    #[error("append ran out of space after {written} bytes")]
    NoSpace { written: usize },
    #[error("sync failed after append: {0}")]
    SyncFailed(io::Error),
    #[error("append file handle is poisoned")]
    Poisoned,
    #[error("append returned zero bytes after {written} bytes")]
    WriteZero { written: usize },
}

impl AppendFile {
    pub(crate) fn new(file: Box<dyn VfsFile>, committed_len: u64) -> Self {
        Self {
            file,
            committed_len,
            poisoned: false,
        }
    }

    pub(crate) fn committed_len(&self) -> u64 {
        self.committed_len
    }

    pub(crate) fn append_durable(&mut self, bytes: &[u8]) -> Result<(), IoFault> {
        if self.poisoned {
            return Err(IoFault::Poisoned);
        }

        let byte_len = u64::try_from(bytes.len()).map_err(|_| IoFault::Poisoned)?;
        let new_len = self
            .committed_len
            .checked_add(byte_len)
            .ok_or(IoFault::Poisoned)?;
        let mut written = 0usize;
        while written < bytes.len() {
            let offset = self
                .committed_len
                .checked_add(u64::try_from(written).map_err(|_| IoFault::Poisoned)?)
                .ok_or(IoFault::Poisoned)?;
            let chunk = bytes.get(written..).ok_or(IoFault::Poisoned)?;
            match self.file.write_at(chunk, offset) {
                Ok(0) => return self.rollback_error(IoFault::WriteZero { written }, written),
                Ok(count) if count <= chunk.len() => written += count,
                Ok(_) => {
                    self.poisoned = true;
                    return Err(IoFault::Poisoned);
                }
                Err(error) if error.kind() == io::ErrorKind::WriteZero => {
                    return self.rollback_error(IoFault::WriteZero { written }, written)
                }
                Err(error) if error.kind() == io::ErrorKind::StorageFull => {
                    return self.rollback_error(IoFault::NoSpace { written }, written)
                }
                Err(source) => {
                    return self.rollback_error(IoFault::PartialWrite { written, source }, written)
                }
            }
        }

        if let Err(error) = self.file.sync_data() {
            self.poisoned = true;
            return Err(IoFault::SyncFailed(error));
        }
        self.committed_len = new_len;
        Ok(())
    }

    fn rollback_error(&mut self, error: IoFault, _written: usize) -> Result<(), IoFault> {
        // H-01 (fsyncgate): Nach einem unklaren Schreibfehler (`EIO`, Kurzschreiben) kann der
        // Kernel Seiten schon als sauber markiert haben. Ein weiteres `fsync` auf demselben
        // Deskriptor dürfte dann „Erfolg" melden, ohne dass Daten dauerhaft sind. Darum nur bei
        // eindeutigem Platzmangel (`NoSpace`, kein Write-back-Fehler) zurückrollen; sonst
        // vergiftet der Handle sofort, der Ursprungsfehler bleibt sichtbar.
        if !matches!(error, IoFault::NoSpace { .. }) {
            self.poisoned = true;
            return Err(error);
        }
        if self.file.set_len(self.committed_len).is_err() || self.file.sync_data().is_err() {
            self.poisoned = true;
            return Err(IoFault::Poisoned);
        }
        Err(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    struct ScriptedFile {
        write_err: Option<io::ErrorKind>,
        sync_data_calls: Arc<AtomicUsize>,
        set_len_calls: Arc<AtomicUsize>,
    }

    impl VfsFile for ScriptedFile {
        fn read_at(&self, _buf: &mut [u8], _offset: u64) -> io::Result<usize> {
            Ok(0)
        }
        fn write_at(&self, buf: &[u8], _offset: u64) -> io::Result<usize> {
            if let Some(kind) = self.write_err {
                return Err(io::Error::new(kind, "injected"));
            }
            Ok(buf.len())
        }
        fn sync_data(&self) -> io::Result<()> {
            self.sync_data_calls.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
        fn sync_all(&self) -> io::Result<()> {
            Ok(())
        }
        fn set_len(&self, _size: u64) -> io::Result<()> {
            self.set_len_calls.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
        fn len(&self) -> io::Result<u64> {
            Ok(0)
        }
    }

    /// `B-55c` (fsyncgate): Nach `EIO` wird das Handle sofort vergiftet; es folgt kein
    /// maskierendes `sync_data` und spätere Aufrufe liefern `IoFault::Poisoned`.
    #[test]
    fn eio_vergiftet_handle_ohne_rollback_sync() {
        let sync_data = Arc::new(AtomicUsize::new(0));
        let set_len = Arc::new(AtomicUsize::new(0));
        let mut af = AppendFile::new(
            Box::new(ScriptedFile {
                write_err: Some(io::ErrorKind::Other),
                sync_data_calls: Arc::clone(&sync_data),
                set_len_calls: Arc::clone(&set_len),
            }),
            16,
        );

        let err = af
            .append_durable(b"payload")
            .expect_err("EIO muss scheitern");
        assert!(matches!(err, IoFault::PartialWrite { .. }));
        assert_eq!(
            sync_data.load(Ordering::SeqCst),
            0,
            "kein maskierendes sync_data"
        );
        assert_eq!(set_len.load(Ordering::SeqCst), 0, "kein rollback nach EIO");
        assert!(matches!(af.append_durable(b"x"), Err(IoFault::Poisoned)));
    }

    /// `B-55c`: Eindeutiges `ENOSPC` rollt zurück und hält das Handle benutzbar.
    #[test]
    fn enospc_rollt_zurueck_ohne_handle_zu_vergiften() {
        let sync_data = Arc::new(AtomicUsize::new(0));
        let set_len = Arc::new(AtomicUsize::new(0));
        let mut af = AppendFile::new(
            Box::new(ScriptedFile {
                write_err: Some(io::ErrorKind::StorageFull),
                sync_data_calls: Arc::clone(&sync_data),
                set_len_calls: Arc::clone(&set_len),
            }),
            16,
        );

        let err = af
            .append_durable(b"payload")
            .expect_err("ENOSPC muss scheitern");
        assert!(matches!(err, IoFault::NoSpace { .. }));
        assert_eq!(set_len.load(Ordering::SeqCst), 1);
        assert_eq!(sync_data.load(Ordering::SeqCst), 1);
        assert_eq!(af.committed_len(), 16);
        assert!(
            matches!(af.append_durable(b"x"), Err(IoFault::NoSpace { .. })),
            "Handle darf nach erfolgreichem ENOSPC-Rollback nicht vergiftet sein"
        );
    }
}
