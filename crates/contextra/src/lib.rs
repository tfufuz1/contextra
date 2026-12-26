//! # Contextra — Fassade (Ring 4, Klasse C)
//!
//! Composition Root nach `D-141`: Die Fassade baut den Embedding-Provider über die
//! Fabrik (Feature `http-embeddings`), öffnet die Engine intern (ohne sie zu re-exportieren)
//! und reicht Collections als [`CollectionHandle`] heraus. `cli` und `mcp` haben keine Kante
//! zu Engine, Store oder `infer-http` (I-FAS-1).
//!
//! Auf der Engine-API (`CollectionHandle::{insert, upsert, delete, get, search, recall,
//! erase_with_marks, purge_retired_with_marks, explain}`) koordinieren `ingest` und `erase`
//! das idempotente Einlesen von Dateien (`D-160`) sowie das Löschen samt ehrlichem
//! Plattenscan (`D-158`, [`DiskCheck`]).
//!
//! ## Invarianten
//! - `#![forbid(unsafe_code)]`, keine Panics im Produktionscode.
//! - Fehler aus Store und Engine werden unverändert als [`ContextraError`] weitergereicht.
//! - Alle Collections einer Instanz liegen unter genau einem Tenant (Builder, Default
//!   [`TenantId::SYSTEM`]).
//!
//! ## Beispiel
//! ```no_run
//! # async fn run() -> Result<(), contextra::ContextraError> {
//! let db = contextra::open("./meine_db").await?;
//! let name = contextra::CollectionName::try_new("notizen".to_string())?;
//! let col = db.create_collection(name, 384, b"modell-v1").await?;
//! # let _ = col;
//! db.close().await
//! # }
//! ```

#![forbid(unsafe_code)]

pub mod builder;
mod erase;
mod health;
mod ingest;
pub mod provider;
mod purge_schedule;
mod wal;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub use builder::ContextraBuilder;
use contextra_engine::Engine;
pub use contextra_engine::{
    BatchEraseItem, DerivedPolicy, DiskFinding, EraseOptions, ErasePreview, ErasureBacklog,
    ErasureEvidence, ErasureReceipt, PurgeBasis, QuiesceReport, RetiredBacklog,
    MAX_ERASE_BATCH_DOCS,
};
pub use contextra_engine::{
    BulkOutcome, CallbackKeyProvider, ChunkRecord, CollectionHandle, CredentialFileProvider,
    DegradePolicy, DegradedSignal, DeletionProofInput, DeletionProofV4, DocumentManifest,
    DocumentWrite, DurabilityMode, EraseOutcome, EraseStage, EraseTarget, ErasureConfig,
    ExpectedVersion, ExplainResponse, HydratedHit, IngestChunk, KeyProvider, KeyResolveContext,
    KeyVersion, LoadedDocument, ManifestSource, MetadataScalar, PassphraseProvider, Principal,
    ProofException, RecallContext, RecallEvidence, RecallOptions, RecordFlags, SameDevicePolicy,
    ScopeOpts, SearchQuery, SearchResponse, SecretString, WriteOutcome, DELETION_PROOF_VERSION,
    GUARANTEE_CRYPTO_ERASED, GUARANTEE_GATED, GUARANTEE_HW_ROOT_BACKED, GUARANTEE_PURGED,
    GUARANTEE_RESTRICTED_LEGAL_HOLD,
};
pub use contextra_engine::{
    CascadeOutcome, ChunkRelations, PathQuery, Relation, RelationHit, RelationPath, RelationScope,
    TimeScope, RELATIONS_KEY,
};
pub use contextra_ingest::sections::Section;
pub use contextra_ports::clock::Clock;
pub use contextra_store::{OpenReport, WalTailLossReport, WalTailPolicy};
pub use contextra_types::{
    AwaitLevel, CollectionName, ContextraError, DocKey, ErasureException, ErasurePolicy,
    ErasureReason, ErrorClass, TenantId,
};
pub use erase::{
    deletion_proof, drop_collection, erase_preview, erase_tenant, hardlinked_files,
    proof_verifying_key, scan_bytes, store_id, unix_timestamp_s, verify_deletion_proof,
    BatchEraseReport, ByteScanReport, DiskCheck, EraseReport, EraseSelection, NotCheckable,
    SourceEraseOptions, SourceErasure, VerifyReport,
};
pub use health::text_index_incomplete;
pub use ingest::{chunk_text, FileWarning, IngestReport, SkippedFile, CHUNKER_VERSION};
pub use provider::ProviderStatus;
pub use purge_schedule::{PurgeDeadline, PurgeSchedule};
pub use wal::{wal_inspect, wal_repair, WalSegment};

/// Ergebnis von [`Contextra::doctor`].
#[derive(Debug, Default, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DoctorReport {
    /// Anzahl der Collections dieses Tenants.
    pub collections: usize,
    /// Provider ist bereit (`false` bei `Disabled` oder `Unreachable`).
    pub provider_ready: bool,
    /// Provider war konfiguriert, aber nicht erreichbar (BM25-only-Betrieb).
    pub provider_unreachable: bool,
    /// Befund je WAL-Segment (rein lesend; bei laufendem Schreiber kann der aktive Tail
    /// vorübergehend als `tail_issue` erscheinen).
    pub wal: Vec<WalSegment>,
    /// Öffnungs- und WAL-Recovery-Bericht der Instanz (`B-41b`, `B-752`).
    pub open_report: OpenReport,
    /// Unlesbare Vektorsegmente (`F-01`); die betroffenen Dokumente müssen neu eingebettet werden.
    pub lost_vector_segments: usize,
    /// Dokumente mit Abschnitten ohne Vektor; nur ermittelt, wenn Segmente verloren sind.
    pub documents_without_vector: usize,
    /// Gescheiterte Nachzüge des Textindex seit dem Öffnen; die betroffene Collection ist bis
    /// zum nächsten Öffnen unvollständig durchsuchbar.
    pub text_rebuild_failures: u64,
    /// Rückstand der Löschkette: angenommene, noch nicht abgeschlossene Löschungen.
    pub erasures: ErasureBacklog,
    /// Weich gelöschte und überschriebene Fassungen, die noch physisch vorhanden sind.
    pub retired_records: u64,
    /// Ältester Beginn einer Löschfrist (`INV-DELETE-5`) darunter, Unix-Millisekunden.
    pub oldest_retired_at_ms: Option<u64>,
    /// Davon ohne bekanntes Alter; sie gelten als fällig.
    pub retired_age_unknown: u64,
    /// Eindeutige 16-Byte-Kennung des Stores aus dem `MANIFEST` (`AP5`).
    pub store_id: [u8; 16],
    /// Öffentlicher Ed25519-Prüfschlüssel für [`DeletionProofV4`] bei verschlüsseltem
    /// v2-Store (`None` bei unverschlüsseltem Store oder `keys.hdr` v1).
    pub proof_verifying_key: Option<[u8; 32]>,
}

impl DoctorReport {
    /// `true`, wenn kein Segment Fehler oder Tail-Auffälligkeiten meldet, der Öffnungsbericht
    /// keinen Verlust oder Aufräumfehler ausweist, keine Löschung offen ist und ein konfigurierter Provider erreichbar ist.
    pub fn healthy(&self) -> bool {
        !self.provider_unreachable
            && self.wal.iter().all(|s| s.error.is_none() && !s.tail_issue)
            && !self.open_report.recovered_with_loss
            && self.open_report.wal_tail_loss.is_none()
            && self.open_report.wal_torn_tail_total == 0
            && self.open_report.cleanup_failed_total == 0
            && self.lost_vector_segments == 0
            && self.text_rebuild_failures == 0
            && self.erasures.is_empty()
    }
}

/// Geöffnete Contextra-Instanz.
pub struct Contextra {
    pub(crate) engine: Engine,
    tenant: TenantId,
    provider: ProviderStatus,
    data_dir: PathBuf,
    encrypted: bool,
    same_device: SameDevicePolicy,
}

impl Contextra {
    /// Tenant dieser Instanz.
    pub fn tenant(&self) -> TenantId {
        self.tenant
    }

    /// Embedding-Provider, wie er beim Öffnen gebaut wurde.
    pub fn provider(&self) -> &ProviderStatus {
        &self.provider
    }

    /// Öffnungs- und WAL-Recovery-Bericht der Instanz (`B-41b`, `B-752`).
    pub fn open_report(&self) -> &OpenReport {
        self.engine.open_report()
    }

    /// Wechselt die Verschlüsselungspassphrase über `old` und `new` (`B-49c`, `D-191`).
    pub async fn change_passphrase(
        &self,
        old: &dyn KeyProvider,
        new: &dyn KeyProvider,
    ) -> Result<(), ContextraError> {
        self.engine
            .change_passphrase(old, new, self.same_device)
            .await
    }

    /// Legt eine Collection an und bindet Dimension und Embedding-Fingerprint.
    ///
    /// `dim == 0` legt eine reine Text-Collection ohne Fingerprint an.
    pub async fn create_collection(
        &self,
        name: CollectionName,
        dim: u32,
        fingerprint: &[u8],
    ) -> Result<CollectionHandle, ContextraError> {
        self.engine
            .create_collection(self.tenant, name, dim, fingerprint)
            .await
    }

    /// Öffnet eine bestehende Collection (`NotFound`, wenn sie fehlt).
    pub async fn collection(
        &self,
        name: &CollectionName,
    ) -> Result<CollectionHandle, ContextraError> {
        self.engine.collection(self.tenant, name).await
    }

    /// Namen aller Collections dieses Tenants.
    pub async fn collections(&self) -> Result<Vec<CollectionName>, ContextraError> {
        self.engine.collections(self.tenant).await
    }

    /// Liest eine Datei oder einen Ordner ein (TXT, Markdown, RST, AsciiDoc; mit Feature
    /// `ingest-office` auch PDF, DOCX, RTF, LaTeX, EML und MBOX).
    ///
    /// Idempotent je Quelle: Unveränderte Dateien werden übersprungen, geänderte ersetzt,
    /// fehlende zurückgezogen. Die Collection wird bei Bedarf angelegt.
    pub async fn ingest_path(
        &self,
        collection: &CollectionName,
        root: impl AsRef<Path>,
    ) -> Result<IngestReport, ContextraError> {
        let handle = match self.collection(collection).await {
            Err(ContextraError::NotFound(_)) => {
                let (dim, fingerprint) = match &self.provider {
                    ProviderStatus::Ready {
                        dim, fingerprint, ..
                    } => (*dim, fingerprint.as_slice()),
                    ProviderStatus::Disabled => (0, &[][..]),
                    ProviderStatus::Unreachable(_) => {
                        return Err(ContextraError::Overloaded {
                            retry_after_ms: 1000,
                        });
                    }
                };
                let dim = u32::try_from(dim).map_err(|_| {
                    ContextraError::InvalidInput("embedding dimension too large".into())
                })?;
                match self
                    .create_collection(collection.clone(), dim, fingerprint)
                    .await
                {
                    Ok(handle) => handle,
                    Err(ContextraError::Conflict(_) | ContextraError::AlreadyLocked { .. }) => {
                        self.collection(collection).await?
                    }
                    Err(err) => return Err(err),
                }
            }
            found => found?,
        };
        ingest::run(&handle, &self.provider, &self.data_dir, root.as_ref()).await
    }

    /// Sucht mit reinem Text. Mit Embedding-Provider läuft die Suche hybrid; scheitert die
    /// Anfrage an den Provider, ist das Ergebnis `degraded`.
    pub async fn search_text(
        &self,
        collection: &CollectionName,
        query: &str,
        k: usize,
    ) -> Result<SearchResponse, ContextraError> {
        let handle = self.collection(collection).await?;
        let (search, degraded) = self.build_query(&handle, query, k).await;
        let mut response = handle.search(search).await?;
        self.mark_degraded(degraded, &mut response.degraded_signals);
        response.degraded = !response.degraded_signals.is_empty();
        Ok(response)
    }

    /// Trägt nach, was nur die Fassade weiß: ausgefallenes Embedding, unvollständiger Textindex.
    fn mark_degraded(&self, embedder: bool, signals: &mut BTreeSet<DegradedSignal>) {
        if embedder {
            signals.insert(DegradedSignal::Embedder);
        }
        if text_index_incomplete(self) {
            signals.insert(DegradedSignal::Text);
        }
    }

    /// Baut aus Text eine Suchanfrage; Providerfehler geben `degraded = true` zurück
    /// (BM25-only, keine stille Verschleierung).
    async fn build_query(
        &self,
        handle: &CollectionHandle,
        query: &str,
        k: usize,
    ) -> (SearchQuery, bool) {
        let mut search = SearchQuery::new(self.tenant, k);
        search.text = Some(query.to_string());
        let mut degraded = false;
        if let Some((embedder, _)) = self.provider.ready().filter(|_| handle.dimension() > 0) {
            match embedder.embed(query).await {
                Ok(vector) => search.vector = Some(vector),
                Err(_) => degraded = true,
            }
        }
        (search, degraded)
    }

    /// Packt die besten Treffer zu einem budgetierten Kontext mit Belegen und
    /// `install.key`-Rahmung (`D-123`, `D-177`; die Rahmung erzeugt der Packer der Engine).
    ///
    /// Fehler: `NotFound` (Collection fehlt), sonst unverändert aus der Engine.
    pub async fn recall(
        &self,
        collection: &CollectionName,
        query: &str,
        opts: RecallOptions,
    ) -> Result<RecallContext, ContextraError> {
        let handle = self.collection(collection).await?;
        let (search, degraded) = self.build_query(&handle, query, opts.candidate_k).await;
        let mut context = handle.recall(search, opts).await?;
        self.mark_degraded(degraded, &mut context.degraded_signals);
        context.degraded = !context.degraded_signals.is_empty();
        Ok(context)
    }

    /// Verdichtet die Collection, sobald der Schwellwert `compact_retired_ratio` erreicht ist
    /// (`D-95`). `Ok(true)`: verdichtet; `Ok(false)`: kein Bedarf, paralleler Schreiber oder
    /// offene Löschung (dann läuft sie nach deren Abschluss von selbst). Gelöschte Bytes
    /// entfernt erst [`Self::purge`] oder [`Self::erase_batch`], nicht die Verdichtung.
    pub async fn compact(&self, collection: &CollectionName) -> Result<bool, ContextraError> {
        self.collection(collection).await?.compact_if_due().await
    }

    /// Verdichtet die Collection sofort unabhängig vom Schwellwert (`B-37b`, `D-95`).
    pub async fn compact_now(&self, collection: &CollectionName) -> Result<bool, ContextraError> {
        self.collection(collection).await?.compact_now().await
    }

    /// Löscht eine Quelle (Pfad wie beim Einlesen). Mit `soft` wird sie nur ausgeblendet,
    /// sonst physisch entfernt und der Datenordner nachgeprüft.
    ///
    /// # Betreiberpflicht (`B-766`)
    /// Die Bibliothek kennt keine Personen- oder Betroffenenkennungen und löscht
    /// ausschließlich nach Quelle oder Dokumentschlüssel. Die Zuordnung betroffener Personen
    /// zu allen relevanten Quellen und Dokumentschlüsseln (einschließlich beiläufiger
    /// Erwähnungen) führt die Host-Anwendung selbst; Originaldateien außerhalb des `data_dir`
    /// entfernt Contextra nicht.
    pub async fn delete_source(
        &self,
        collection: &CollectionName,
        source: &str,
        options: impl Into<SourceEraseOptions>,
    ) -> Result<EraseReport, ContextraError> {
        let options = options.into();
        erase::check_keep_derived_confirmation(&options)?;
        if !options.soft && options.await_level == AwaitLevel::CryptoErased && !self.encrypted {
            return Err(ContextraError::capability_unsupported(
                "erase.crypto_erased",
                "Kryptolöschung erfordert einen verschlüsselten Store",
            ));
        }
        let handle = self.collection(collection).await?;
        let scan = self.scan_context().await?;
        erase::delete_source(&handle, scan, source, options).await
    }

    async fn scan_context(&self) -> Result<erase::ScanContext<'_>, ContextraError> {
        let mut collections = Vec::new();
        for name in self.collections().await? {
            collections.push(self.collection(&name).await?);
        }
        Ok(erase::ScanContext {
            data_dir: &self.data_dir,
            encrypted: self.encrypted,
            collections,
        })
    }

    /// Belegt den Löschzustand einer Quelle aus Manifest, Löschjournal und Datensätzen, in
    /// einer Collection oder (`None`) in allen. Ohne Löschbeleg ist das Ergebnis „unbekannt“,
    /// nie `Purged`.
    ///
    /// # Betreiberpflicht (`B-766`)
    /// Geprüft wird ausschließlich nach Quelle oder Dokumentschlüssel, nicht nach Personen.
    /// Dokumente, die mit eigenem [`DocKey`] gespeichert wurden, sind nach der Löschung nur
    /// über diesen Schlüssel als `source` prüfbar ([`VerifyReport::unchecked_own_keys`]).
    ///
    /// # Fehler
    /// `InvalidInput` bei leerer Quelle, `NotFound` für eine unbekannte Collection.
    pub async fn verify_erased(
        &self,
        collection: Option<&CollectionName>,
        source: &str,
    ) -> Result<VerifyReport, ContextraError> {
        let collections = match collection {
            Some(name) => vec![self.collection(name).await?],
            None => self.scan_context().await?.collections,
        };
        erase::verify_erased(collections, &self.data_dir, source).await
    }

    /// Setzt alle angenommenen, noch offenen Löschungen sofort fort (für Betreiber; im
    /// Hintergrund geschieht dasselbe von selbst).
    ///
    /// # Fehler
    /// Der erste Grund, aus dem eine Löschung offen bleibt.
    pub async fn resume_erasures(&self) -> Result<ErasureBacklog, ContextraError> {
        self.engine.resume_erasures().await
    }

    /// Löscht mehrere Quellen: physisch in **einem** Löschauftrag (`soft = false`) oder nur
    /// logisch. Eine unbekannte Quelle bricht den Stapel nicht ab.
    ///
    /// # Betreiberpflicht (`B-766`)
    /// Contextra bietet keine personenbezogene Suche: Die Zuordnung betroffener Personen zu
    /// den zu löschenden Quellen oder Dokumentschlüsseln (`EraseSelection`) führt die
    /// Host-Anwendung selbst. Originaldateien außerhalb des `data_dir` bleiben unberührt.
    ///
    /// # Fehler
    /// `InvalidInput` bei mehr als [`MAX_ERASE_BATCH_DOCS`] Quellen oder Schlüsseln; Commit- und Kernfehler
    /// gelten für den ganzen Aufruf, ein Wiederholen ist gefahrlos.
    pub async fn erase_batch(
        &self,
        collection: &CollectionName,
        selection: impl Into<EraseSelection>,
        options: impl Into<SourceEraseOptions>,
    ) -> Result<BatchEraseReport, ContextraError> {
        let options = options.into();
        erase::check_keep_derived_confirmation(&options)?;
        if !options.soft && options.await_level == AwaitLevel::CryptoErased && !self.encrypted {
            return Err(ContextraError::capability_unsupported(
                "erase.crypto_erased",
                "Kryptolöschung erfordert einen verschlüsselten Store",
            ));
        }
        let handle = self.collection(collection).await?;
        let scan = self.scan_context().await?;
        erase::erase_batch(&handle, scan, selection.into(), options).await
    }

    /// Wartet höchstens `timeout` auf Hintergrundarbeit und meldet die Reste (`B-750`).
    /// Danach kann weitergearbeitet werden; ein Zeitüberschreiten ist kein Fehler.
    pub async fn quiesce(&self, timeout: Duration) -> Result<QuiesceReport, ContextraError> {
        self.engine.quiesce(timeout).await
    }

    /// Entfernt alle weich gelöschten Quellen und überschriebenen Fassungen physisch. Die
    /// Löschfrist (`INV-DELETE-5`) hält [`PurgeSchedule`] ein; von selbst läuft nichts.
    pub async fn purge(&self) -> Result<EraseReport, ContextraError> {
        erase::purge(self.scan_context().await?).await
    }

    /// Zurückgezogene, noch vorhandene Daten aller Collections dieses Tenants.
    pub(crate) async fn retired_backlog(&self) -> Result<RetiredBacklog, ContextraError> {
        let mut out = RetiredBacklog::default();
        for col in self.scan_context().await?.collections {
            out.absorb(col.retired_backlog().await?);
        }
        Ok(out)
    }

    /// Entfernt abgelaufene Löschbelege und -nachweise aller Collections (`B-764`, `B-779`).
    pub(crate) async fn purge_expired_receipts(&self) -> Result<(), ContextraError> {
        for col in self.scan_context().await?.collections {
            col.purge_expired_receipts().await?;
        }
        Ok(())
    }

    /// Betriebsprüfung: Provider, Collections und WAL (rein lesend, `B-32`).
    ///
    /// Befunde stehen im Bericht; Fehler nur, wenn die Prüfung selbst scheitert.
    pub async fn doctor(&self) -> Result<DoctorReport, ContextraError> {
        let names = self.collections().await?;
        let collections = names.len();
        let health = self.engine.health();
        let lost_vector_segments = health.lost_vector_segments;
        let mut documents_without_vector = 0usize;
        if lost_vector_segments > 0 {
            let principal = Principal::for_tenant(self.tenant);
            for name in &names {
                let handle = self.collection(name).await?;
                documents_without_vector = documents_without_vector
                    .saturating_add(handle.documents_without_vector(&principal)?.len());
            }
        }
        let wal = wal_inspect(&self.data_dir)?;
        let retired = self.retired_backlog().await?;
        let store_id = self.engine.store_id();
        let proof_verifying_key = match self.engine.proof_verifying_key().await {
            Ok(vk) => Some(vk),
            Err(ContextraError::CapabilityUnsupported(_)) => None,
            Err(e) => return Err(e),
        };
        Ok(DoctorReport {
            retired_records: retired.records,
            oldest_retired_at_ms: retired.oldest_unix_ms,
            retired_age_unknown: retired.unknown_age,
            store_id,
            proof_verifying_key,
            collections,
            provider_ready: self.provider.ready().is_some(),
            provider_unreachable: matches!(self.provider, ProviderStatus::Unreachable(_)),
            wal,
            open_report: self.engine.open_report().clone(),
            lost_vector_segments,
            documents_without_vector,
            text_rebuild_failures: health.text_rebuild_failures,
            erasures: self.engine.erasure_backlog().await?,
        })
    }

    /// Schließt die Instanz; erst nach `Ok` sind alle Daten dauerhaft und die Sperre frei.
    ///
    /// # Errors
    /// [`ContextraError::Conflict`], wenn alles Geschriebene dauerhaft ist, aber gelöschte Daten
    /// noch auf der Platte liegen (`L-4`); die Sperre ist dann trotzdem frei.
    pub async fn close(self) -> Result<(), ContextraError> {
        self.engine.close().await
    }
}

/// Builder für das Datenverzeichnis `path`.
pub fn builder(path: impl Into<PathBuf>) -> ContextraBuilder {
    ContextraBuilder::new(path)
}

/// Öffnet oder erstellt eine unverschlüsselte Instanz mit Standardkonfiguration.
pub async fn open(path: impl Into<PathBuf>) -> Result<Contextra, ContextraError> {
    builder(path).build().await
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};

    fn name(s: &str) -> CollectionName {
        CollectionName::try_new(s.to_string()).unwrap()
    }

    fn write(col: &CollectionName, key: &str, text: &str) -> DocumentWrite {
        DocumentWrite {
            collection: col.clone(),
            doc_key: DocKey::try_new(key.as_bytes().to_vec()).unwrap(),
            chunks: vec![IngestChunk {
                chunk_index: 0,
                section_id: "s0".to_string(),
                text: text.to_string(),
                vector: Some(vec![1.0, 0.0, 0.0, 0.0]),
                metadata: BTreeMap::new(),
                flags: RecordFlags::new(false, 0),
            }],
            source: ManifestSource {
                uri: format!("mem://{key}"),
                mime: "text/plain".to_string(),
                pages: 1,
            },
            acl_labels: BTreeSet::new(),
            expected_version: ExpectedVersion::Any,
            embedding_fingerprint: b"fp".to_vec(),
            ingested_at_ms: 0,
        }
    }

    #[tokio::test]
    async fn open_create_write_reopen() {
        let dir = tempfile::tempdir().unwrap();
        let col = name("notizen");
        {
            let db = open(dir.path()).await.unwrap();
            assert!(db.collections().await.unwrap().is_empty());
            let handle = db.create_collection(col.clone(), 4, b"fp").await.unwrap();
            let out = handle.upsert(write(&col, "a", "hallo welt")).await.unwrap();
            assert!(matches!(out, WriteOutcome::Committed { .. }), "{out:?}");
            drop(db);
        }
        let db = open(dir.path()).await.unwrap();
        assert_eq!(db.collections().await.unwrap(), vec![col.clone()]);
        let handle = db.collection(&col).await.unwrap();
        let doc = handle
            .get(
                &DocKey::try_new(b"a".to_vec()).unwrap(),
                &Principal::for_tenant(db.tenant()),
                ScopeOpts::default(),
            )
            .await
            .unwrap();
        assert_eq!(doc.chunks.len(), 1);
        db.close().await.unwrap();
    }

    #[tokio::test]
    async fn recall_und_compact_ohne_provider() {
        let dir = tempfile::tempdir().unwrap();
        let col = name("notizen");
        let db = open(dir.path()).await.unwrap();
        let handle = db.create_collection(col.clone(), 0, b"").await.unwrap();
        let mut w = write(&col, "a", "hallo welt");
        w.chunks[0].vector = None;
        w.embedding_fingerprint = Vec::new();
        handle.upsert(w).await.unwrap();
        let ctx = db
            .recall(&col, "hallo", RecallOptions::default())
            .await
            .unwrap();
        assert!(ctx.context.contains("hallo welt"), "{}", ctx.context);
        assert_eq!(ctx.evidence.len(), 1);
        assert!(!db.compact(&col).await.unwrap());
        let err = db
            .recall(&name("fehlt"), "x", RecallOptions::default())
            .await
            .err()
            .unwrap();
        assert!(matches!(err, ContextraError::NotFound(_)), "{err:?}");
        db.close().await.unwrap();
    }

    #[tokio::test]
    async fn doctor_meldet_gesunde_instanz() {
        let dir = tempfile::tempdir().unwrap();
        let col = name("notizen");
        let db = open(dir.path()).await.unwrap();
        db.create_collection(col, 0, b"").await.unwrap();
        let report = db.doctor().await.unwrap();
        assert_eq!(report.collections, 1);
        assert!(report.healthy(), "{report:?}");
        assert!(wal_inspect(&dir.path().join("fehlt")).is_err());
        db.close().await.unwrap();
    }

    /// `B-780`: Ein gescheiterter Textindex-Nachzug ist kein gesunder Zustand.
    #[test]
    fn gescheiterter_textnachzug_ist_nicht_gesund() {
        let mut report = DoctorReport::default();
        assert!(report.healthy());
        report.text_rebuild_failures = 1;
        assert!(!report.healthy());
    }

    #[tokio::test]
    async fn frischer_store_hat_vollstaendigen_textindex() {
        let dir = tempfile::tempdir().unwrap();
        let db = open(dir.path()).await.unwrap();
        assert!(!text_index_incomplete(&db));
        db.close().await.unwrap();
    }

    #[tokio::test]
    async fn missing_collection_is_not_found() {
        let dir = tempfile::tempdir().unwrap();
        let db = open(dir.path()).await.unwrap();
        let err = db.collection(&name("fehlt")).await.err().unwrap();
        assert!(matches!(err, ContextraError::NotFound(_)), "{err:?}");
        db.close().await.unwrap();
    }

    #[tokio::test]
    async fn doctor_meldet_wal_verlust_und_cleanup_failed() {
        let dir = tempfile::tempdir().unwrap();
        let col = name("notizen");
        {
            let db = open(dir.path()).await.unwrap();
            db.create_collection(col.clone(), 4, b"fp").await.unwrap();
            db.collection(&col)
                .await
                .unwrap()
                .insert(write(&col, "d1", "inhalt"))
                .await
                .unwrap();
            drop(db);
        }
        // Letztes WAL-Segment mit einem abgeschnittenen Tail-Byte versehen.
        let mut wal_files: Vec<_> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with("wal_") && n.ends_with(".wal"))
            })
            .collect();
        wal_files.sort();
        let last_wal = wal_files.pop().unwrap();
        let mut bytes = std::fs::read(&last_wal).unwrap();
        bytes.extend_from_slice(&[0xAA, 0xBB, 0xCC]);
        std::fs::write(&last_wal, &bytes).unwrap();

        let db = open(dir.path()).await.unwrap();
        assert!(db.open_report().wal_torn_tail_total >= 1);
        let report = db.doctor().await.unwrap();
        assert!(report.open_report.wal_torn_tail_total >= 1);
        assert_eq!(report.open_report.cleanup_failed_total, 0);
        assert!(
            !report.healthy(),
            "bei gekürztem WAL-Ende darf healthy() nicht wahr sein"
        );
        db.close().await.unwrap();
    }
}
