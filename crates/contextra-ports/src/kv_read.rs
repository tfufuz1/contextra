//! Synchroner Lese-Port `KvRead` und leihender Cursor `KvCursor` (`SPEC §5.9`, `D-209`, `B-152`).
//!
//! Beide Traits sind strikt synchron und frei von `tokio`, `async fn` und `BoxFuture`
//! (`INV-LAYER-2`). Die Signatur von [`KvCursor::advance`] ist identisch zu
//! `BorrowingScan::advance` in `contextra-store` (`B-549`), damit der Store sie ohne
//! Adapter übernehmen kann.

use std::ops::{Bound, Range};
use std::sync::Arc;

use contextra_types::{CommitSeq, Result};

/// Synchroner, leihender Cursor über einen sortierten Schlüsselbereich (`SPEC §5.9`, `B-152`).
///
/// Die Signatur von [`Self::advance`] entspricht exakt `BorrowingScan::advance` im Store
/// (`B-549`), sodass keine Adapterschicht erforderlich ist.
pub trait KvCursor {
    /// Nächster sichtbarer, nicht gelöschter Eintrag; `None` am Ende.
    fn advance(&mut self) -> Result<Option<(&[u8], &[u8])>>;

    /// Wie [`Self::advance`], bricht aber ab, sobald `should_stop` `true` liefert.
    ///
    /// Bewusst ohne Standardumsetzung: Nur der Cursor sieht die Einträge, die er überspringt.
    /// Eine Prüfung je Aufruf fände den Abbruch nicht, solange ein einziger Aufruf durch eine
    /// lange Folge von Grabsteinen läuft.
    ///
    /// # Vertrag
    ///
    /// - `should_stop` wird spätestens nach je
    ///   [`DEADLINE_CHECK_STRIDE`](contextra_types::DEADLINE_CHECK_STRIDE) besuchten Schlüsseln
    ///   geprüft, gelöschte und durch das Löschgate verdeckte eingeschlossen.
    /// - Der Zähler läuft über Aufrufe hinweg weiter. Sonst würde bei dichten Treffern nie geprüft.
    /// - Liefert `should_stop` nie `true`, ist das Ergebnis dasselbe wie bei [`Self::advance`].
    /// - Nach einem Abbruch ist die Position unbestimmt. Wer weiterlesen will, ruft zuerst
    ///   [`Self::seek`] auf.
    ///
    /// Erster Aufrufer ist `contextra-engine` nach der Umstellung auf [`KvRead`] (`B-713`); im
    /// Store gibt es dafür `BorrowingScan::advance_stoppable` (`B-549`).
    ///
    /// # Fehler
    /// [`ContextraError::Timeout`](contextra_types::ContextraError::Timeout) bei Abbruch, sonst
    /// wie [`Self::advance`].
    fn advance_stoppable(
        &mut self,
        should_stop: &dyn Fn() -> bool,
    ) -> Result<Option<(&[u8], &[u8])>>;

    /// Setzt den Cursor auf den ersten Schlüssel `>= target` innerhalb des Bereichs.
    fn seek(&mut self, target: &[u8]) -> Result<()>;
}

/// Synchroner Lese-Port des Zielkerns (`SPEC §5.9`, `D-207`, `D-209`, `B-152`).
///
/// Aufrufer übergeben wiederverwendbare Puffer, um im Heißpfad Allokationen zu vermeiden.
/// Dieser Trait bleibt objektsicher (`Box<dyn KvRead>`, `Arc<dyn KvRead>`).
pub trait KvRead: Send + Sync {
    /// Commit-Sequenz der konsistenten Lesesicht.
    fn seq(&self) -> CommitSeq;

    /// Liest den Wert zu `key` in den Aufrufer-Puffer `out`.
    ///
    /// Bei Treffer enthält `out` ausschließlich den Wert und die Methode liefert `Ok(true)`.
    /// Fehlt `key`, wird `out` geleert und `Ok(false)` zurückgegeben. Bei ausreichender
    /// Kapazität von `out` entstehen keine Heap-Allokationen.
    fn get(&self, key: &[u8], out: &mut Vec<u8>) -> Result<bool>;

    /// Liest mehrere aufsteigend sortierte Schlüssel in einen gemeinsamen Aufrufer-Puffer.
    ///
    /// `buf` und `ranges` werden zu Beginn geleert. Für jeden Schlüssel in `keys` wird in
    /// `ranges` entweder `Some(start..end)` (Bytebereich in `buf`) oder `None` abgelegt.
    /// Bei wiederverwendeten Puffern mit ausreichender Kapazität entstehen keine Allokationen.
    fn get_many_sorted(
        &self,
        keys: &[&[u8]],
        buf: &mut Vec<u8>,
        ranges: &mut Vec<Option<Range<usize>>>,
    ) -> Result<()>;

    /// Öffnet einen leihenden Cursor über den Schlüsselbereich `[start, end]`.
    fn cursor(&self, start: Bound<&[u8]>, end: Bound<&[u8]>) -> Result<Box<dyn KvCursor + '_>>;
}

impl<T: KvRead + ?Sized> KvRead for Arc<T> {
    fn seq(&self) -> CommitSeq {
        (**self).seq()
    }

    fn get(&self, key: &[u8], out: &mut Vec<u8>) -> Result<bool> {
        (**self).get(key, out)
    }

    fn get_many_sorted(
        &self,
        keys: &[&[u8]],
        buf: &mut Vec<u8>,
        ranges: &mut Vec<Option<Range<usize>>>,
    ) -> Result<()> {
        (**self).get_many_sorted(keys, buf, ranges)
    }

    fn cursor(&self, start: Bound<&[u8]>, end: Bound<&[u8]>) -> Result<Box<dyn KvCursor + '_>> {
        (**self).cursor(start, end)
    }
}
