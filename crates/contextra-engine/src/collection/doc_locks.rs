//! # Modul: collection::doc_locks
//!
//! **Zweck:** Schreibsperre je Dokument (`B-706`, `D-197`). Ein `upsert` hält einen geteilten
//! Guard über seine ganze Wiederholungsschleife. `erase` und der Purge eines Dokuments halten
//! einen exklusiven Guard. So fällt kein bestätigter Schreibvorgang in einen laufenden Löschvorgang.
//!
//! Die Sperre ist gestreift: 256 Locks, je Dokument ausgewählt über das erste Byte von
//! `blake3(tenant ‖ col ‖ doc_key)`. Kollisionen zwischen Dokumenten sind harmlos (nur
//! zusätzliche Wartezeit), entscheidend ist, dass alle Wege dieselbe Funktion verwenden.

use std::collections::BTreeSet;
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

    /// Deterministischer Streifenindex (`0..256`) für ein Dokument.
    fn stripe_index(tenant: TenantId, col: CatalogColId, doc: &DocKey) -> usize {
        let mut hasher = blake3::Hasher::new();
        hasher.update(&tenant.as_u64().to_be_bytes());
        hasher.update(&col.0.to_be_bytes());
        hasher.update(doc.as_bytes());
        usize::from(hasher.finalize().as_bytes().first().copied().unwrap_or(0))
    }

    fn stripe_at(&self, index: usize) -> Arc<RwLock<()>> {
        self.stripes
            .get(index)
            .map_or_else(|| Arc::clone(&self.fallback), Arc::clone)
    }

    /// Streifen für ein Dokument. Der Index ist ein Byte, die Liste hat 256 Einträge; ohne
    /// `[]` gelesen, fällt er im Ausnahmefall auf die gemeinsame Rückfallsperre zurück.
    fn stripe(&self, tenant: TenantId, col: CatalogColId, doc: &DocKey) -> Arc<RwLock<()>> {
        self.stripe_at(Self::stripe_index(tenant, col, doc))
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

    /// Exklusiver Guard für ein einzelnes Dokument; die Löschwege nutzen [`Self::purge_many`].
    #[cfg(test)]
    pub(crate) async fn purge(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        doc: &DocKey,
    ) -> OwnedRwLockWriteGuard<()> {
        self.stripe(tenant, col, doc).write_owned().await
    }

    /// Deduplizierte, streng aufsteigend sortierte Streifenindizes für einen Stapel (`B-712`, `SPEC §8.2`).
    ///
    /// Verhindert Selbst-Deadlocks bei doppelten oder kollidierenden Schlüsseln im selben Stapel
    /// sowie AB-BA-Deadlocks zwischen nebenläufigen Stapelaufrufen.
    fn unique_sorted_stripes<'a>(
        tenant: TenantId,
        col: CatalogColId,
        docs: impl IntoIterator<Item = &'a DocKey>,
    ) -> BTreeSet<usize> {
        docs.into_iter()
            .map(|doc| Self::stripe_index(tenant, col, doc))
            .collect()
    }

    /// Geteilte Guards für einen Dokumentstapel in streng aufsteigender Streifenordnung ohne Duplikate.
    pub(crate) async fn write_many<'a>(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        docs: impl IntoIterator<Item = &'a DocKey>,
    ) -> Vec<OwnedRwLockReadGuard<()>> {
        let indices = Self::unique_sorted_stripes(tenant, col, docs);
        let mut guards = Vec::with_capacity(indices.len());
        for idx in indices {
            guards.push(self.stripe_at(idx).read_owned().await);
        }
        guards
    }

    /// Exklusive Guards für einen Dokumentstapel in streng aufsteigender Streifenordnung ohne Duplikate.
    pub(crate) async fn purge_many<'a>(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        docs: impl IntoIterator<Item = &'a DocKey>,
    ) -> Vec<OwnedRwLockWriteGuard<()>> {
        let indices = Self::unique_sorted_stripes(tenant, col, docs);
        let mut guards = Vec::with_capacity(indices.len());
        for idx in indices {
            guards.push(self.stripe_at(idx).write_owned().await);
        }
        guards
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

    /// Doppelte Schlüssel oder Streifenkollisionen im selben Stapel führen nie zum Selbst-Deadlock (`B-712`).
    #[tokio::test]
    async fn purge_many_dedupliziert_streifen_ohne_selbst_deadlock() {
        let locks = DocLocks::new();
        let (t, c) = (TenantId::SYSTEM, CatalogColId(1));
        let keys: Vec<DocKey> = (0..64).map(|i| doc(&format!("k_{i}"))).collect();
        // Doppelte Einträge + garantiert > 0 Kollisionen bei 256 Streifen (Geburtstagsparadoxon)
        let mut doubled = keys.clone();
        doubled.extend(keys.iter().cloned());

        let guards = tokio::time::timeout(
            Duration::from_secs(1),
            locks.purge_many(t, c, doubled.iter()),
        )
        .await
        .expect("purge_many darf bei doppelten Streifen nicht blockieren");
        assert!(guards.len() <= keys.len());
        drop(guards);
    }

    /// Zwei parallele `purge_many`-Aufrufe in umgekehrter Reihenfolge bleiben deadlock-frei.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn purge_many_gegenlaeufige_reihenfolge_ohne_deadlock() {
        let locks = Arc::new(DocLocks::new());
        let (t, c) = (TenantId::SYSTEM, CatalogColId(7));
        let fwd: Vec<DocKey> = (0..16).map(|i| doc(&format!("d_{i}"))).collect();
        let mut rev = fwd.clone();
        rev.reverse();

        let l1 = Arc::clone(&locks);
        let l2 = Arc::clone(&locks);
        let h1 = tokio::spawn(async move {
            for _ in 0..50 {
                let g = l1.purge_many(t, c, fwd.iter()).await;
                tokio::task::yield_now().await;
                drop(g);
            }
        });
        let h2 = tokio::spawn(async move {
            for _ in 0..50 {
                let g = l2.purge_many(t, c, rev.iter()).await;
                tokio::task::yield_now().await;
                drop(g);
            }
        });
        tokio::time::timeout(Duration::from_secs(5), async {
            h1.await.unwrap();
            h2.await.unwrap();
        })
        .await
        .expect("gegenläufiges purge_many darf nicht verklemmen");
    }
}
