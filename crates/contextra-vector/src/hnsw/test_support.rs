//! Test-Hilfen für `HnswIndex` ohne Transaktions-Staging.
//!
//! Ersetzt die frühere Testschicht `insert_core`/`commit_core` mit `TxId`-Puffer (Altpfad,
//! `D-118`). Einfügen läuft über `insert_sync`, Suchen über `search_allowed_sync` mit allen
//! Slots als `allowed`.

use std::sync::atomic::Ordering;

use roaring::RoaringBitmap;

use crate::error::Result;
use crate::types::ChunkSlot;

use super::types::HnswIndex;

/// Obergrenze der Slots, die Tests verwenden.
const TEST_SLOT_LIMIT: u32 = 1 << 20;

impl HnswIndex {
    /// Markiert `id` als gelöscht und repariert die Nachbarn, ohne einen Neuaufbau zu starten.
    pub(crate) fn retire_for_test(&self, id: ChunkSlot) -> Result<()> {
        let _guard = self.inner.hot.write_mutex.lock();
        self.inner.do_delete(id)
    }

    /// Ungefilterte Suche (alle Test-Slots `< 2^20` erlaubt, auch mmap-Knoten); Ergebnis
    /// `(slot, distance)`. Nicht `RoaringBitmap::full()`: das legt ~512 MiB Container an.
    pub(crate) fn search_for_test(&self, query: &[f32], k: usize) -> Result<Vec<(ChunkSlot, f32)>> {
        let mut allowed = RoaringBitmap::new();
        allowed.insert_range(0..TEST_SLOT_LIMIT);
        self.search_allowed_sync(query, k, &allowed, None)
    }

    /// Trainiert Quantisierer und SQ8-Bias auf `samples`, bevor Knoten eingefügt werden.
    /// (Produktiv kalibriert nur der Neuaufbau; die frühere Staging-Schicht trainierte beim Commit.)
    pub(crate) fn install_quantizer_for_test(&self, samples: &[&[f32]]) {
        let cold = &self.inner.cold;
        let q = crate::quantize::ScalarQuantizer::train(samples, cold.config.dimension);
        *cold.sq8_bias.write() =
            super::sq8_bias::Sq8Bias::calibrate(samples, &q, cold.config.distance_metric);
        *cold.quantizer.write() = Some(q);
    }

    /// Anzahl lebender Knoten (RAM und mmap, abzüglich gelöschter).
    pub(crate) fn live_len(&self) -> usize {
        let mmap_count = self
            .inner
            .cold
            .mmap_index
            .read()
            .as_ref()
            .and_then(|m| contextra_types::try_narrow::<_, usize>(m.header().node_count()))
            .unwrap_or(0);
        let total = mmap_count + self.inner.hot.nodes.read().len();
        let deleted = usize::try_from(self.inner.hot.deleted_count.load(Ordering::SeqCst))
            .unwrap_or(usize::MAX);
        total.saturating_sub(deleted)
    }
}
