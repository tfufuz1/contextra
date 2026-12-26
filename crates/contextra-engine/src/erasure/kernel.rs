//! Treiber für den Löschkern des Stores (`ErasureKernel`, SPEC §5.3, §5.5; engine Schritt 1).
//!
//! Ablauf je Auftrag: `accept` (Plan dauerhaft im Journal) → `publish_gate` (Store-Lesesperre
//! dauerhaft) → `begin_purge` → `purge_store` bis der Cursor leer ist → Scanner-Nachweise →
//! `seal` → `complete`. Zustandswechsel sind bei der Rückkehr im Journal dauerhaft; ein Absturz
//! dazwischen hinterlässt einen offenen Auftrag, den [`drive_job`] beim erreichten Zustand
//! fortsetzt. Überblick über die ganze Kette: [`super`].

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use bytes::Bytes;
use contextra_crypto::InstallKey;
use contextra_ports::erasure::{
    Cancel, EraseRequest, ErasureError, IoBudget, IoClass, KeyPattern, KeyRevocationTarget,
    KeyScope, LayerProgress, PressureHint, ProgressSink, PurgeCx, ResolvedScope, Verdict,
};
use contextra_ports::scanner::{ScanTechnique, WitnessLayer};
use contextra_ports::{BoxFuture, ErasureKernel};
use contextra_store::LsmStorage;
use contextra_types::{
    ContextraError, EraseTarget as PortTarget, ErasureException, ErasureId, ErasureState,
    RequestContext, Result, TargetKind, TenantId, TxId,
};

use super::driver::{keyed_id, ErasureDriver};
use super::EraseOptions;

/// Einheiten je `purge_store`-Aufruf; klein genug, damit der Fortschritt oft dauerhaft wird.
const PURGE_UNITS_PER_TICK: usize = 64;
/// Maximale Wiederholungsdurchläufe für `Purged`, bevor `OutcomeUnknown` gemeldet wird (WP2).
const MAX_PURGE_PASSES: usize = 8;

/// Bricht an der nächsten Tick-Grenze ab, sobald die Engine schließt. Der Auftrag bleibt offen
/// und läuft nach dem Öffnen weiter.
struct StopCancel<'a>(&'a ErasureDriver);

impl Cancel for StopCancel<'_> {
    fn is_cancelled(&self) -> bool {
        self.0.is_stopped()
    }
    fn cancelled(&self) -> BoxFuture<'_, ()> {
        Box::pin(self.0.stopped())
    }
}

/// Ungedrosseltes Budget: Der Aufrufer hat `Purged` ausdrücklich angefordert und wartet.
/// Die Drossel für Hintergrund-Purge (§9.1) gehört zum Auftrags-Worker, nicht hierher.
struct Unthrottled;

impl IoBudget for Unthrottled {
    fn acquire(&self, _: IoClass, _: u64) -> BoxFuture<'_, std::result::Result<(), ErasureError>> {
        Box::pin(async { Ok(()) })
    }
    fn pressure(&self) -> PressureHint {
        PressureHint::Normal
    }
}

/// Leitet Fortschritt dauerhaft an das Journal des Kerns weiter.
struct JournalProgress<'a> {
    kernel: &'a dyn ErasureKernel,
    id: ErasureId,
}

impl ProgressSink for JournalProgress<'_> {
    fn record<'a>(
        &'a self,
        layer: &'a WitnessLayer,
        p: &'a LayerProgress,
    ) -> BoxFuture<'a, std::result::Result<(), ErasureError>> {
        self.kernel.record_layer(self.id, layer, p)
    }
}

/// Deterministische Auftrags-ID aus Mandant, Stand und Regeln (kein Zufall, kein
/// `Clock`). Ein `purge` ohne neuen Commit braucht je Schlüsselmenge eine eigene ID.
///
/// Geschlüsselt (`D-222` Nr. 8): Die Regeln enthalten Dokumentschlüssel, ein bloßer Hash ließe
/// sich durch Raten prüfen.
pub(crate) fn erasure_id(
    install_key: &InstallKey,
    tenant: TenantId,
    seq: u64,
    patterns: &[KeyPattern],
) -> Result<ErasureId> {
    let mut hasher = blake3::Hasher::new();
    hasher.update(&tenant.as_u64().to_be_bytes());
    hasher.update(&seq.to_be_bytes());
    for pattern in patterns {
        hasher.update(&(pattern.bytes().len() as u64).to_be_bytes());
        hasher.update(pattern.bytes());
    }
    let text = format!("erasure-id/{}", hasher.finalize().to_hex());
    Ok(ErasureId(keyed_id(install_key, &text)?))
}

/// Fasst die Schlüssel eines Löschauftrags zu möglichst wenigen Regeln zusammen.
///
/// `record_keys` sind Datensatzschlüssel fester Länge (letztes Byte = niedrigstes Byte des
/// Slots): Liegen alle 256 Schlüssel mit demselben Anfang im Auftrag, genügt eine
/// Präfix-Regel. Sie trifft nie einen fremden Schlüssel. `exact_keys` (Manifeste) haben
/// variable Länge und bleiben immer exakt.
pub(crate) fn scope_patterns(
    record_keys: &BTreeSet<Bytes>,
    exact_keys: impl IntoIterator<Item = Bytes>,
) -> Vec<KeyPattern> {
    let mut blocks: BTreeMap<&[u8], Vec<&Bytes>> = BTreeMap::new();
    for key in record_keys {
        let head = key.split_last().map_or(&[][..], |(_, head)| head);
        blocks.entry(head).or_default().push(key);
    }
    let mut patterns = Vec::new();
    for (head, keys) in blocks {
        if keys.len() == 256 && !head.is_empty() {
            patterns.push(KeyPattern::Prefix(head.to_vec()));
        } else {
            patterns.extend(keys.into_iter().map(|k| KeyPattern::Exact(k.to_vec())));
        }
    }
    patterns.extend(
        exact_keys
            .into_iter()
            .map(|k| KeyPattern::Exact(k.to_vec())),
    );
    patterns
}

/// Teilt `patterns` in Aufträge, die die Grenzen eines [`KeyScope`] einhalten.
pub(crate) fn split_patterns(patterns: Vec<KeyPattern>) -> Vec<Vec<KeyPattern>> {
    let mut jobs: Vec<Vec<KeyPattern>> = Vec::new();
    let mut current = Vec::new();
    let mut bytes = 0usize;
    for pattern in patterns {
        let len = pattern.bytes().len();
        if !current.is_empty()
            && (current.len() >= KeyScope::MAX_RULES
                || bytes.saturating_add(len) > KeyScope::MAX_BYTES)
        {
            jobs.push(std::mem::take(&mut current));
            bytes = 0;
        }
        bytes = bytes.saturating_add(len);
        current.push(pattern);
    }
    if !current.is_empty() {
        jobs.push(current);
    }
    jobs
}

/// Bereinigung angehalten, der Auftrag bleibt dauerhaft offen und läuft von selbst weiter.
fn unfinished(reason: String) -> ContextraError {
    ContextraError::DurabilityOutcomeUnknown {
        reason: format!(
            "Physische Löschung (Purged) noch nicht abgeschlossen: {reason}; der Auftrag bleibt offen und wird automatisch fortgesetzt"
        )
        .into(),
    }
}

/// Fehler nach dauerhafter Annahme: Warten auf fremde Halter ist kein Fehlschlag der Löschung.
fn open_job_error(e: ErasureError) -> ContextraError {
    match e {
        ErasureError::Busy { .. } => unfinished("Quarantäne aktiv".into()),
        ErasureError::PendingUnlink { outstanding_files } => {
            unfinished(format!("{outstanding_files} Datei(en) noch in Benutzung"))
        }
        ErasureError::Cancelled => unfinished("Engine wird geschlossen".into()),
        // Der Auftrag ist angenommen: Ein I/O-Fehler hält ihn an, er verwirft ihn nicht.
        e @ (ErasureError::Io(_) | ErasureError::IoStage { .. }) => unfinished(e.to_string()),
        other => ContextraError::from(other),
    }
}

/// Neuer Löschauftrag für den Kern.
pub(crate) struct NewJob<'a> {
    pub(crate) id: ErasureId,
    pub(crate) target: PortTarget,
    pub(crate) patterns: Vec<KeyPattern>,
    pub(crate) options: &'a EraseOptions,
}

/// Nimmt einen Auftrag dauerhaft an, optional mit einem kryptografischen Widerrufsplan
/// (`KeyPlan`, 0 Klartext; `B-573`, `L-7`). Ab der Rückkehr überlebt er jeden Absturz.
///
/// # Fehler
/// `Busy` bei zu vielen offenen Aufträgen, sonst Plan- und Journalfehler.
pub(crate) async fn accept_job_with_keys(
    storage: &LsmStorage,
    job: NewJob<'_>,
    key_targets: &[KeyRevocationTarget],
) -> std::result::Result<(), ErasureError> {
    let patterns = job.patterns.into_iter().map(|p| (p, Verdict::In)).collect();
    let scope = ResolvedScope::new(
        job.id,
        TargetKind::Document,
        &job.target,
        KeyScope::new(patterns)?,
        vec![],
        0,
    );
    let req = EraseRequest {
        id: job.id,
        target: job.target,
        reason: job.options.reason,
        policy: job.options.policy.clone(),
    };
    storage
        .erasure_kernel()
        .accept_with_keys(&req, &scope, key_targets)
        .await?;
    Ok(())
}

/// Nimmt einen Auftrag dauerhaft an. Ab der Rückkehr überlebt er jeden Absturz.
///
/// # Fehler
/// `Busy` bei zu vielen offenen Aufträgen, sonst Plan- und Journalfehler.
pub(crate) async fn accept_job(
    storage: &LsmStorage,
    job: NewJob<'_>,
) -> std::result::Result<(), ErasureError> {
    accept_job_with_keys(storage, job, &[]).await
}

/// Führt einen angenommenen Auftrag vom erreichten Journalzustand bis `Completed` und liefert
/// die festgehaltenen Ausnahmen. Der einzige Weg durch den Zustandsautomaten: Erstlauf,
/// Wiederholung und Neustart unterscheiden sich nur im Einstieg.
///
/// Vor `purge_and_seal` führt `Gated | KeysDestroying` immer `destroy_keys` aus (`D-222`
/// Nr. 11): Bei leerem Widerrufsplan ein sicherer No-Op; bei vorhandenem `KeyPlan` widerruft
/// es die DEKs, verankert das `MANIFEST`, nullt alte Schlüsselplätze und schreibt
/// `KeysDestroyed`. Scheitert `destroy_keys`, bleibt der Auftrag in `KeysDestroying` und
/// `purge_and_seal` läuft nicht an.
///
/// # Fehler
/// `DurabilityOutcomeUnknown`, solange fremde Halter den Abschluss verhindern, sonst Journal-,
/// I/O- und Zustandsfehler. In allen Fällen bleibt der Auftrag offen und wiederholbar.
pub(crate) async fn drive_job(
    storage: &LsmStorage,
    id: ErasureId,
    driver: &ErasureDriver,
) -> Result<Vec<ErasureException>> {
    let kernel: Arc<dyn ErasureKernel> = storage.erasure_kernel();
    loop {
        let status = kernel
            .status(id)
            .ok_or_else(|| ContextraError::from(ErasureError::NotFound))?;
        match status.state {
            ErasureState::Completed => return Ok(status.exceptions),
            ErasureState::Sealed => kernel.complete(id).await.map_err(open_job_error)?,
            ErasureState::Planned
            | ErasureState::Gating
            | ErasureState::Failed { gated: false, .. } => {
                kernel.publish_gate(id).await.map_err(open_job_error)?;
            }
            ErasureState::Gated | ErasureState::KeysDestroying => {
                kernel.destroy_keys(id).await.map_err(open_job_error)?;
                purge_and_seal(storage, &kernel, id, driver).await?;
            }
            ErasureState::Purging
            | ErasureState::Verifying
            | ErasureState::Failed { gated: true, .. }
            | ErasureState::Quarantined { .. } => {
                purge_and_seal(storage, &kernel, id, driver).await?;
            }
            // `Requested` wird mit `Planned` in einem Satz dauerhaft, allein ist es ein
            // Widerspruch im Journal. Den Arm erzwingt `#[non_exhaustive]`: Ein neuer Zustand
            // scheitert hier sichtbar, statt zu warten.
            _ => return Err(ErasureError::InvalidTransition.into()),
        }
    }
}

/// Treibt einen angenommenen Auftrag bis `Gated` und anschließend über `destroy_keys` bis
/// `KeysDestroyed` und stoppt dort (`L-7`, `AP5`).
///
/// Ruft weder `purge_and_seal` noch `complete` auf: Es entsteht weder `Purged` noch ein
/// [`contextra_crypto::DeletionProofV4`]. Der Auftrag bleibt im Journal offen, bis ein
/// späterer Lauf ihn über [`drive_job`] physisch bereinigt.
///
/// # Fehler
/// `DurabilityOutcomeUnknown`, solange ein vorübergehender Fehler oder Abbruch den Fortschritt
/// aufhält, sonst Journal-, I/O- und Zustandsfehler.
pub(crate) async fn drive_job_until_crypto_erased(
    storage: &LsmStorage,
    id: ErasureId,
) -> Result<u64> {
    let kernel: Arc<dyn ErasureKernel> = storage.erasure_kernel();
    loop {
        let status = kernel
            .status(id)
            .ok_or_else(|| ContextraError::from(ErasureError::NotFound))?;
        match status.state {
            ErasureState::Planned
            | ErasureState::Gating
            | ErasureState::Failed { gated: false, .. } => {
                kernel.publish_gate(id).await.map_err(open_job_error)?;
            }
            ErasureState::Gated | ErasureState::KeysDestroying => {
                return kernel.destroy_keys(id).await.map_err(open_job_error);
            }
            ErasureState::Purging
            | ErasureState::Verifying
            | ErasureState::Sealed
            | ErasureState::Completed
            | ErasureState::Failed { gated: true, .. }
            | ErasureState::Quarantined { .. } => {
                // `destroy_keys` wurde bereits vor dem Eintritt in die Bereinigung abgeschlossen.
                return Ok(0);
            }
            _ => return Err(ErasureError::InvalidTransition.into()),
        }
    }
}

/// Bereinigungsdurchläufe bis alle Schichten ohne Rest sind, dann das Siegel.
async fn purge_and_seal(
    storage: &LsmStorage,
    kernel: &Arc<dyn ErasureKernel>,
    id: ErasureId,
    driver: &ErasureDriver,
) -> Result<()> {
    kernel.begin_purge(id).await.map_err(open_job_error)?;
    let scope = kernel
        .open_jobs()
        .into_iter()
        .find(|job| job.id == id)
        .map(|job| job.scope)
        .ok_or_else(|| ContextraError::from(ErasureError::NotFound))?;
    let tenant = scope_tenant(&scope);
    let clock = storage.clock();
    let reader = kernel.privileged_reader(id)?;
    let progress = JournalProgress {
        kernel: kernel.as_ref(),
        id,
    };
    let cancel = StopCancel(driver);
    let ctx = RequestContext::new(tenant, TxId(0));
    let mut witnesses = Vec::new();
    let mut last_error = None;

    for _pass in 0..MAX_PURGE_PASSES {
        let mut cursor = None;
        loop {
            let cx = PurgeCx {
                erasure_id: id,
                clock: clock.as_ref(),
                cancel: &cancel,
                budget: &Unthrottled,
                cursor: cursor.take(),
                reader: reader.as_ref(),
                progress: &progress,
                max_units: PURGE_UNITS_PER_TICK,
            };
            let out = kernel.purge_store(id, &cx).await.map_err(open_job_error)?;
            match out.progress.cursor {
                Some(next) => cursor = Some(next),
                None => break,
            }
        }

        witnesses.clear();
        last_error = None;
        for scanner in kernel.store_scanners() {
            match scanner.scan(&ctx, &scope, ScanTechnique::Structural, clock.as_ref()) {
                Ok(w) => witnesses.push(w),
                // Ein paralleler Flush oder WAL-Wechsel lässt einen Scan scheitern. Das ist kein
                // Beleg für „sauber“: nächster Durchlauf, zuletzt der Fehler selbst.
                Err(e) => last_error = Some(e.to_string()),
            }
        }
        if last_error.is_none() && witnesses.iter().all(|w| w.remaining() == 0) {
            break;
        }
        tokio::task::yield_now().await;
    }
    drop(reader);
    if let Some(e) = last_error {
        return Err(unfinished(format!("Nachweis nicht lesbar ({e})")));
    }

    let seal = kernel.seal(id, &witnesses).await.map_err(open_job_error)?;
    if !seal.guarantee.purged {
        let rest: u64 = witnesses.iter().map(|w| w.remaining()).sum();
        return Err(unfinished(format!(
            "{rest} Reste nach {MAX_PURGE_PASSES} Durchläufen"
        )));
    }
    Ok(())
}

/// Mandant der Schlüssel eines Auftrags (jeder Auftrag betrifft genau einen).
fn scope_tenant(scope: &ResolvedScope) -> TenantId {
    scope
        .keys
        .rules()
        .iter()
        .find_map(|(p, _)| {
            let rest = p.bytes().strip_prefix(b"t:")?;
            let end = rest.iter().position(|b| *b == b':')?;
            match std::str::from_utf8(rest.get(..end)?).map(str::parse) {
                Ok(Ok(tenant)) => Some(tenant),
                _ => None,
            }
        })
        .map_or(TenantId::SYSTEM, TenantId)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn stop_unthrottled_and_erasure_id_are_deterministic() {
        let driver = ErasureDriver::default();
        assert!(!StopCancel(&driver).is_cancelled());
        driver.request_stop();
        assert!(StopCancel(&driver).is_cancelled());
        assert_eq!(Unthrottled.pressure(), PressureHint::Normal);
        Unthrottled.acquire(IoClass::Compaction, 64).await.unwrap();

        let keys = vec![
            KeyPattern::Exact(b"k1".to_vec()),
            KeyPattern::Exact(b"k2".to_vec()),
        ];
        let dir = tempfile::tempdir().unwrap();
        let other = tempfile::tempdir().unwrap();
        let fs = contextra_store::io_seam::RealFs;
        let install = InstallKey::load_or_create(&fs, dir.path()).unwrap();
        let foreign = InstallKey::load_or_create(&fs, other.path()).unwrap();
        let id = |key, seq| erasure_id(key, TenantId::SYSTEM, seq, &keys).unwrap();
        assert_eq!(id(&install, 42), id(&install, 42));
        assert_ne!(id(&install, 42), id(&install, 43));
        assert_ne!(
            id(&install, 42),
            id(&foreign, 42),
            "die Kennung hängt am Installationsschlüssel"
        );
    }

    /// Volle 256er-Blöcke werden Präfix-Regeln, Ränder bleiben exakt, und keine Regel trifft
    /// einen Schlüssel außerhalb des Auftrags.
    #[test]
    fn scope_patterns_verdichtet_ohne_fremde_schluessel() {
        let key = |slot: u32| {
            let mut k = b"t:1:c:1:g:0:r:".to_vec();
            k.extend_from_slice(&slot.to_be_bytes());
            Bytes::from(k)
        };
        let records: BTreeSet<Bytes> = (100..30_100).map(key).collect();
        let patterns = scope_patterns(&records, [Bytes::from_static(b"t:1:c:1:dm:a")]);
        assert!(patterns.len() < 600, "{} Regeln", patterns.len());
        assert_eq!(split_patterns(patterns.clone()).len(), 1);
        let scope =
            KeyScope::new(patterns.into_iter().map(|p| (p, Verdict::In)).collect()).unwrap();
        for slot in 0..30_300 {
            assert_eq!(
                scope.contains(&key(slot)),
                (100..30_100).contains(&slot),
                "{slot}"
            );
        }
        assert!(!scope.contains(b"t:1:c:1:dm:ab"));
    }

    /// `AP5`/`L-7`: `drive_job_until_crypto_erased` treibt `Gated` -> `destroy_keys` und stoppt
    /// nach `KeysDestroyed` ohne `purge_and_seal` oder `Completed`; erst ein anschließendes
    /// `drive_job` führt denselben Auftrag bis `Completed` mit `crypto_erased == true`.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn drive_job_until_crypto_erased_stoppt_nach_keys_destroyed_ohne_purged() {
        let dir = tempfile::tempdir().unwrap();
        let storage = LsmStorage::open(contextra_store::LsmConfig {
            path: dir.path().to_path_buf(),
            encryption_passphrase: Some(Arc::new(contextra_crypto::SecretString::new(
                "kernel-crypto-erased-test".to_string(),
            ))),
            ..contextra_store::LsmConfig::default()
        })
        .await
        .unwrap();
        assert!(storage.supports_crypto_erased());

        let id = ErasureId([0x7a; 16]);
        let options = EraseOptions::default();
        let job = NewJob {
            id,
            target: PortTarget::Document {
                tenant: TenantId::SYSTEM,
                collection: "default".to_string(),
                key: "crypto-only-doc".to_string(),
            },
            patterns: vec![KeyPattern::Exact(
                b"t:1:c:1:g:0:r:\x00\x00\x00\x01".to_vec(),
            )],
            options: &options,
        };
        let key_targets = [KeyRevocationTarget {
            kind: KeyRevocationTarget::KIND_DOCUMENT,
            id_hash: [0x42; 16],
        }];
        accept_job_with_keys(&storage, job, &key_targets)
            .await
            .unwrap();

        let key_epoch = drive_job_until_crypto_erased(&storage, id).await.unwrap();
        assert!(
            key_epoch >= 1,
            "Schlüssel-Epoche muss nach Widerruf steigen"
        );

        let status = storage.erasure_kernel().status(id).unwrap();
        assert_eq!(status.state, ErasureState::KeysDestroying);
        assert!(
            storage.completed_erasures().await.is_empty(),
            "drive_job_until_crypto_erased darf kein Purged/Completed erzeugen"
        );

        let driver = ErasureDriver::default();
        let exceptions = drive_job(&storage, id, &driver).await.unwrap();
        assert_eq!(exceptions, vec![ErasureException::OutOfScopeExternalCopies]);

        let completed = storage.completed_erasures().await;
        assert_eq!(completed.len(), 1);
        let done = completed.first().unwrap();
        assert_eq!(done.id, id);
        assert_eq!(done.key_epoch, key_epoch);
        assert!(done.guarantee.gated);
        assert!(done.guarantee.purged);
        assert!(done.guarantee.crypto_erased);

        storage.close().await.unwrap();
    }
}
