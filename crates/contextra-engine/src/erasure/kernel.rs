//! Treiber für den Löschkern des Stores (`ErasureKernel`, SPEC §5.3, §5.5; engine Schritt 1).
//!
//! Ablauf je Auftrag: `accept` (Plan dauerhaft im Journal) → `publish_gate` (Store-Lesesperre
//! dauerhaft) → `purge_store` bis der Cursor leer ist → Scanner-Nachweise → `seal` →
//! `complete`. Jeder Schritt kehrt erst nach dem Journal-`fsync` zurück; ein Absturz
//! dazwischen hinterlässt einen offenen Auftrag, den der Kern beim Öffnen wieder lädt.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use bytes::Bytes;
use contextra_ports::erasure::{
    Cancel, EraseRequest, ErasureError, IoBudget, IoClass, KeyPattern, KeyScope, LayerProgress,
    PressureHint, ProgressSink, PurgeCx, ResolvedScope, Verdict,
};
use contextra_ports::scanner::{ScanTechnique, WitnessLayer};
use contextra_ports::{BoxFuture, ErasureKernel};
use contextra_store::LsmStorage;
use contextra_types::{
    ContextraError, EraseTarget as PortTarget, ErasureId, ErasurePolicy, ErasureReason,
    RequestContext, Result, TargetKind, TenantId, TxId,
};

/// Einheiten je `purge_store`-Aufruf; klein genug, damit der Fortschritt oft dauerhaft wird.
const PURGE_UNITS_PER_TICK: usize = 64;
/// Maximale Wiederholungsdurchläufe für `Purged`, bevor `OutcomeUnknown` gemeldet wird (WP2).
const MAX_PURGE_PASSES: usize = 8;

/// Abbruch ist für einen synchron erwarteten `erase(…, Purged)` nicht vorgesehen: Der
/// Aufrufer wartet auf das Ergebnis. Ein Absturz setzt über den Journal-Cursor fort.
struct NeverCancel;

impl Cancel for NeverCancel {
    fn is_cancelled(&self) -> bool {
        false
    }
    fn cancelled(&self) -> BoxFuture<'_, ()> {
        Box::pin(std::future::pending())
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
pub(crate) fn erasure_id(tenant: TenantId, seq: u64, patterns: &[KeyPattern]) -> ErasureId {
    let mut hasher = blake3::Hasher::new();
    hasher.update(&tenant.as_u64().to_be_bytes());
    hasher.update(&seq.to_be_bytes());
    for pattern in patterns {
        hasher.update(&(pattern.bytes().len() as u64).to_be_bytes());
        hasher.update(pattern.bytes());
    }
    let mut id = [0u8; 16];
    for (out, byte) in id.iter_mut().zip(hasher.finalize().as_bytes()) {
        *out = *byte;
    }
    ErasureId(id)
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

/// Führt einen Löschauftrag über den Kern bis `Completed` (oder Fehler).
///
/// `patterns` treffen die rohen Store-Schlüssel (Datensätze aller Slots und Manifeste).
///
/// # Fehler
/// Journal-, I/O-, Zustandsfehler oder `DurabilityOutcomeUnknown` (wenn `Purged` nach
/// maximalen Durchläufen nicht erreicht wird) als [`ContextraError`].
pub(crate) async fn purge_job(
    storage: &LsmStorage,
    id: ErasureId,
    tenant: TenantId,
    target: PortTarget,
    patterns: Vec<KeyPattern>,
) -> Result<()> {
    let patterns = patterns.into_iter().map(|p| (p, Verdict::In)).collect();
    let scope = ResolvedScope::new(
        id,
        TargetKind::Document,
        &target,
        KeyScope::new(patterns)?,
        vec![],
        0,
    );
    let req = EraseRequest {
        id,
        target,
        reason: ErasureReason::UserRequest,
        policy: ErasurePolicy::default(),
    };

    let kernel: Arc<dyn ErasureKernel> = storage.erasure_kernel();
    kernel.accept(&req, &scope).await?;
    kernel.publish_gate(id).await?;

    let clock = storage.clock();
    let reader = kernel.privileged_reader(id)?;
    let progress = JournalProgress {
        kernel: kernel.as_ref(),
        id,
    };
    let ctx = RequestContext::new(tenant, TxId(0));
    let mut witnesses = Vec::new();
    let mut clean = false;

    for pass in 0..MAX_PURGE_PASSES {
        let mut cursor = None;
        loop {
            let cx = PurgeCx {
                erasure_id: id,
                clock: clock.as_ref(),
                cancel: &NeverCancel,
                budget: &Unthrottled,
                cursor: cursor.take(),
                reader: reader.as_ref(),
                progress: &progress,
                max_units: PURGE_UNITS_PER_TICK,
            };
            let out = kernel.purge_store(id, &cx).await?;
            match out.progress.cursor {
                Some(next) => cursor = Some(next),
                None => break,
            }
        }

        witnesses.clear();
        for scanner in kernel.store_scanners() {
            let w = scanner
                .scan(&ctx, &scope, ScanTechnique::Structural, clock.as_ref())
                .map_err(|e| ContextraError::Internal(format!("Scanner: {e}").into()))?;
            witnesses.push(w);
        }
        clean = witnesses.iter().all(|w| w.remaining() == 0);
        if clean {
            break;
        }
        if pass + 1 < MAX_PURGE_PASSES {
            tokio::task::yield_now().await;
        }
    }
    drop(reader);

    let seal = kernel.seal(id, &witnesses).await.map_err(|e| {
        if matches!(e, ErasureError::Busy { .. }) {
            ContextraError::DurabilityOutcomeUnknown {
                reason: "Physische Löschung (Purged) blockiert (Quarantäne/Leases aktiv)".into(),
            }
        } else {
            ContextraError::from(e)
        }
    })?;
    if !(clean && seal.guarantee.purged) {
        return Err(ContextraError::DurabilityOutcomeUnknown {
            reason: format!(
                "Physische Löschung (Purged) nach {MAX_PURGE_PASSES} Durchläufen nicht abgeschlossen (clean={clean}, sealed_purged={})",
                seal.guarantee.purged
            )
            .into(),
        });
    }
    kernel.complete(id).await?;
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn never_cancel_unthrottled_and_erasure_id_are_deterministic() {
        assert!(!NeverCancel.is_cancelled());
        assert_eq!(Unthrottled.pressure(), PressureHint::Normal);
        Unthrottled.acquire(IoClass::Compaction, 64).await.unwrap();

        let keys = vec![
            KeyPattern::Exact(b"k1".to_vec()),
            KeyPattern::Exact(b"k2".to_vec()),
        ];
        let id1 = erasure_id(TenantId::SYSTEM, 42, &keys);
        let id2 = erasure_id(TenantId::SYSTEM, 42, &keys);
        let id3 = erasure_id(TenantId::SYSTEM, 43, &keys);
        assert_eq!(id1, id2);
        assert_ne!(id1, id3);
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
}
