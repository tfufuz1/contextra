//! # Modul: collection::doc_locks
//!
//! **Zweck:** Schreibsperre je Dokument (`B-706`, `D-197`). Ein `upsert` hält einen geteilten
//! Guard über seine ganze Wiederholungsschleife. `erase` und der Purge eines Dokuments halten
//! einen exklusiven Guard. So fällt kein bestätigter Schreibvorgang in einen laufenden Löschvorgang.
//!
//! Die Sperre ist gestreift: 256 Locks, je Dokument ausgewählt über das erste Byte von
//! `blake3(tenant ‖ col ‖ doc_key)`. Kollisionen zwischen Dokumenten sind harmlos (nur
//! zusätzliche Wartezeit), entscheidend ist, dass alle Wege dieselbe Funktion verwenden.

use std::sync::Arc;

use contextra_types::{CatalogColId, DocKey, TenantId};
use tokio::sync::{OwnedRwLockReadGuard, OwnedRwLockWriteGuard, RwLock};

/// Anzahl der Streifen (ein Byte des Hashs).
const STRIPES: usize = 256;

/// Streifen der Dokumentsperren. Wird von der `Engine` besessen und an jedes Handle geteilt.
pub(crate) struct DocLocks {
    stripes: Vec<Arc<RwLock<()>>>,
    /// Gemeinsame Rückfallsperre: greift nie, falls ein Index doch fehlt. Sie sperrt
    /// alle Dokumente zusammen, schwächt also die Ausschließung nicht ab.
    fallback: Arc<RwLock<()>>,
}

impl DocLocks {
    /// Legt alle Streifen an.
    pub(crate) fn new() -> Self {
        Self {
            stripes: (0..STRIPES).map(|_| Arc::new(RwLock::new(()))).collect(),
            fallback: Arc::new(RwLock::new(())),
        }
    }

    /// Streifen für ein Dokument. Der Index ist ein Byte, die Liste hat 256 Einträge; ohne
    /// `[]` gelesen, fällt er im Ausnahmefall auf die gemeinsame Rückfallsperre zurück.
    fn stripe(&self, tenant: TenantId, col: CatalogColId, doc: &DocKey) -> Arc<RwLock<()>> {
        let mut hasher = blake3::Hasher::new();
        hasher.update(&tenant.as_u64().to_be_bytes());
        hasher.update(&col.0.to_be_bytes());
        hasher.update(doc.as_bytes());
        let first = hasher.finalize().as_bytes().first().copied().unwrap_or(0);
        self.stripes
            .get(usize::from(first))
            .map_or_else(|| Arc::clone(&self.fallback), Arc::clone)
    }

    /// Geteilter Guard für Schreibvorgänge auf `doc`.
    pub(crate) async fn write(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        doc: &DocKey,
    ) -> OwnedRwLockReadGuard<()> {
        self.stripe(tenant, col, doc).read_owned().await
    }

    /// Exklusiver Guard für Löschvorgänge auf `doc`.
    pub(crate) async fn purge(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        doc: &DocKey,
    ) -> OwnedRwLockWriteGuard<()> {
        self.stripe(tenant, col, doc).write_owned().await
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn doc(s: &str) -> DocKey {
        DocKey::try_new(s.as_bytes().to_vec()).unwrap()
    }

    /// Solange der exklusive Guard lebt, ist kein geteilter zu haben. Zwei geteilte gehen zugleich.
    #[tokio::test]
    async fn exklusiv_sperrt_geteilt_und_geteilte_teilen() {
        let locks = DocLocks::new();
        let (t, c, k) = (TenantId::SYSTEM, CatalogColId(1), doc("a"));
        let excl = locks.purge(t, c, &k).await;
        let versuch = tokio::time::timeout(Duration::from_millis(30), locks.write(t, c, &k)).await;
        assert!(versuch.is_err(), "geteilter Guard trotz exklusivem Guard");
        drop(excl);

        let erster = locks.write(t, c, &k).await;
        let zweiter = tokio::time::timeout(Duration::from_millis(200), locks.write(t, c, &k))
            .await
            .expect("zwei geteilte Guards gleichzeitig");
        drop((erster, zweiter));
    }
}
