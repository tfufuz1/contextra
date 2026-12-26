//! # Modul: erasure
//!
//! **Zweck:** Engine-seitige Löschkette (`D-101`, `D-222`, `D-226`): Ziele, Optionen und
//! Ergebnisse, die G1-Sperre im Speicher ([`ErasureGate`]) und der Zustand, den alle Löschwege
//! teilen ([`driver::ErasureDriver`]). Dieser Kommentar ist der Überblick über die ganze Kette.
//!
//! # Phasen einer physischen Löschung (`Purged`)
//!
//! 1. Sperren: je Dokument exklusiv, dann
//!    [`ErasureDriver::run`](driver::ErasureDriver::run). Offene Aufträge zu denselben
//!    Schlüsseln werden zuerst beendet
//!    ([`drive_open_jobs`](crate::CollectionHandle::drive_open_jobs)).
//! 2. [`retire_documents`](crate::CollectionHandle::retire_documents): Ein Commit blendet aus
//!    und schreibt dabei die Absicht und die Slotmarke. Ab hier ist die Löschung angenommen.
//! 3. Datensätze aller Generationen und ihre [`ErasureMarks`](crate::ErasureMarks) sammeln
//!    ([`current_records`](crate::CollectionHandle::current_records),
//!    [`older_generations`](crate::CollectionHandle::older_generations)); mit Marken folgt vor
//!    der Bereinigung die Positivkontrolle
//!    ([`confirm_marks`](crate::CollectionHandle::confirm_marks)).
//! 4. [`purge_documents`](crate::CollectionHandle::purge_documents): Schlüssel zu Regeln
//!    ([`scope_patterns`](kernel::scope_patterns), [`split_patterns`](kernel::split_patterns)),
//!    je Teil [`accept_job`](kernel::accept_job) (Plan im Journal).
//! 5. [`drive_job`](kernel::drive_job): `publish_gate` (Lesesperre des Stores), `begin_purge`,
//!    `purge_store` (MemTable, SSTables, WAL-Schnitt, Vektor- und Text-Segmente), Scanner,
//!    `seal`, `complete`.
//! 6. [`finish_completed`](crate::CollectionHandle::finish_completed): Löschbeleg mit
//!    [`DiskFinding::Open`], erst danach verwirft das Journal den Plan.
//! 7. Fassade `contextra` (`erase.rs`): Plattenscan,
//!    [`record_scan`](crate::CollectionHandle::record_scan): `Clean` nur für Dokumente, nach
//!    denen mit eigener Textmarke gesucht wurde (`B-767`). Die Engine allein durchsucht die
//!    Platte nur bei einer Wiederaufnahme.
//!
//! `Retired` und `Gated` enden nach Schritt 2 (ohne Absicht).
//!
//! # Nach einem Absturz
//!
//! Der Worker ([`run_resume_worker`](crate::CollectionHandle::run_resume_worker)) und
//! [`Engine::resume_erasures`](crate::Engine::resume_erasures) setzen fort.
//!
//! | Abbruch | Dauerhaft | Fortsetzung |
//! | --- | --- | --- |
//! | vor dem Commit aus 2 | nichts | keine, der Aufruf ist gescheitert |
//! | nach 2, vor `accept` | Absicht | [`purge_intents`](crate::CollectionHandle::purge_intents) |
//! | nach `accept`, vor `Completed` | Auftrag im Journal | [`drive_job`](kernel::drive_job) ab dem erreichten Zustand |
//! | nach `Completed`, vor dem Beleg | Plan im Journal | [`finish_completed`](crate::CollectionHandle::finish_completed) |
//! | nach dem Beleg, vor dem Scan | Beleg mit Befund „offen“ | keine: Der Beleg gilt allein aus dem Siegel (`D-226`) |
//!
//! # Was die Nachweise belegen
//!
//! - **Siegel** (`purged`): Für jede erwartete Schicht (MemTable, SSTables, WAL, Vektor- und
//!   Text-Segmente) fand ein struktureller Scan keinen Schlüssel des Auftrags, keine
//!   Dateilöschung stand aus, das Dateiinventar ging auf. Ausnahmen stehen daneben. Es belegt
//!   nichts über Inhaltsbytes unter fremden Schlüsseln, Kopien außerhalb des `data_dir` oder
//!   sonst etwas jenseits der Garantiegrenze (`SPEC §9.2` Nr. 7).
//! - **`Purged`** ([`ErasureEvidence`]): kein lebendes Manifest, kein offener oder
//!   unbelegter Auftrag, keine Absicht, keine lesbaren Datensätze und ein Beleg, den kein
//!   Befund widerlegt.
//! - **`content_scan`** ([`PurgeBasis::ContentScan`]): Stichprobe im Klartext mit Fenstern zu
//!   höchstens 64 Byte, keine Vollabdeckung (`B-760`), je Stapel und nicht je Dokument
//!   bewertet.
//!
//! # Sperrordnung
//!
//! `resume_check` (nur Wiederaufnahme) vor Dokumentsperren vor
//! [`ErasureDriver::run`](driver::ErasureDriver::run) vor den Sperren des Stores. Die
//! Wiederaufnahme offener Journal-Aufträge hält nur `run`.
//!
//! # Offene Lücken
//!
//! - **Kein Legal Hold** (`D-222` Nr. 12): Er lässt sich weder setzen noch aufheben.
//! - **Kein Löschweg für Collection oder Mandant**, auch kein `drop_collection`;
//!   [`EraseTarget::Slots`] reicht höchstens bis `Gated`.

pub(crate) mod driver;
pub(crate) mod kernel;

use std::collections::BTreeMap;
use std::time::Duration;

use contextra_types::{
    CatalogColId, ChunkSlot, DocKey, ErasureException, ErasurePolicy, ErasureReason, GenerationId,
    TenantId,
};
use parking_lot::RwLock;
use roaring::RoaringBitmap;
use serde::{Deserialize, Serialize};

/// Standard-Aufbewahrungsfrist für Löschbelege: 3 Jahre (`B-764`).
const DEFAULT_RECEIPT_RETENTION_SECS: u64 = 3 * 365 * 24 * 3_600;

fn default_receipt_retention() -> Option<Duration> {
    Some(Duration::from_secs(DEFAULT_RECEIPT_RETENTION_SECS))
}

/// Konfiguration der Löschkette auf Engine-Seite.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErasureConfig {
    /// Schwellwert für den Anteil retired Slots, ab dem `compact()` ausgelöst wird (`D-95`).
    pub compact_retired_ratio: f64,
    /// Aufbewahrungsfrist für Löschbelege (`B-764`). `None` deaktiviert die automatische
    /// Beleg-Ablauffrist; Standard ist 3 Jahre (`3 * 365 * 24 * 3600` Sekunden).
    #[serde(default = "default_receipt_retention")]
    pub receipt_retention: Option<Duration>,
}

impl Default for ErasureConfig {
    fn default() -> Self {
        Self {
            compact_retired_ratio: 0.25,
            receipt_retention: default_receipt_retention(),
        }
    }
}

/// Ziel einer Löschoperation auf Engine-Seite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EraseTarget {
    /// Löscht alle Chunks eines Dokuments (aufgelöst über das Manifest).
    Document { doc_key: DocKey },
    /// Löscht explizit benannte Chunk-Slots. Höchstens bis `Gated`; für `Purged` fehlt im
    /// Löschkern ein Slot-Ziel (`EraseTarget` der Ports kennt nur Dokument, Collection,
    /// Mandant).
    ///
    /// Slots gelten nur in der Generation, aus der sie gelesen wurden (z. B.
    /// [`ExplainResponse::gen`](crate::ExplainResponse)): Eine Verdichtung nummeriert neu. Ist
    /// `gen` abgelöst, antwortet `erase` mit `Conflict`, statt ein fremdes Dokument zu treffen.
    Slots {
        /// Generation, aus der die Slots stammen.
        gen: GenerationId,
        /// Slots dieser Generation.
        slots: Vec<ChunkSlot>,
    },
}

/// Umgang mit Dokumenten, die aus dem gelöschten abgeleitet sind (`ChunkRelations::derived_from`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DerivedPolicy {
    /// Löschung abweisen, solange Ableitungen bestehen, auch schon ausgeblendete.
    #[default]
    Reject,
    /// Ableitungen transitiv mitlöschen, auch schon ausgeblendete.
    Cascade,
    /// Ableitungen ausdrücklich behalten; das Ergebnis nennt ihre Zahl. Bei `Purged` tritt
    /// in ihnen an die Stelle der Quelle deren eigene Quelle, wodurch sie eine neue Version erhalten; nur noch
    /// ausgeblendete werden mitgelöscht (`D-219`).
    Keep,
}

/// Grund und Richtlinie einer Löschung; Grund und `policy` stehen so im Löschjournal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EraseOptions {
    /// Löschgrund.
    pub reason: ErasureReason,
    /// Umgang mit erneutem Schreiben und Fristen.
    pub policy: ErasurePolicy,
    /// Umgang mit Ableitungen.
    pub derived: DerivedPolicy,
}

impl Default for EraseOptions {
    fn default() -> Self {
        Self {
            reason: ErasureReason::UserRequest,
            policy: ErasurePolicy::default(),
            derived: DerivedPolicy::Reject,
        }
    }
}

/// Belegter Löschzustand eines Dokuments
/// ([`CollectionHandle::erasure_evidence`](crate::CollectionHandle::erasure_evidence)).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErasureEvidence {
    /// Kein Datensatz und kein Löschbeleg: Ob es das Dokument je gab, ist nicht belegt.
    Unknown,
    /// Das Dokument lebt.
    Active,
    /// Ausgeblendet, `records` lesbare Datensätze liegen noch im Store.
    Retired {
        /// Verbliebene Datensätze.
        records: usize,
    },
    /// Physische Löschung angenommen, aber noch nicht abgeschlossen oder durch den
    /// Plattenscan widerlegt.
    Pending,
    /// Der Löschlauf ist abgeschlossen, aber der Plattenscan steht noch aus oder konnte trotz
    /// Klartextspeicher nichts prüfen ([`DiskFinding`]).
    Unscanned,
    /// Löschbeleg, abgeschlossener Journal-Auftrag und keine verbliebenen Datensätze; worauf
    /// sich der Beleg außerdem stützt, sagt `basis` (`D-226`).
    Purged {
        /// Auftrags-ID (hexadezimal).
        erasure_id: String,
        /// Abschluss in Unix-Millisekunden.
        completed_at_ms: u64,
        /// Was über das Siegel hinaus geprüft wurde.
        basis: PurgeBasis,
    },
}

/// Grundlage eines [`ErasureEvidence::Purged`] (`D-226`). Beide setzen das Siegel des
/// Löschkerns voraus: Er hat alle Schichten entschlüsselt gelesen, das Dateiinventar geprüft
/// und keinen Schlüssel des Auftrags gefunden.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PurgeBasis {
    /// Zusätzlich fand eine Stichprobe im Klartext der Dateien keine Inhaltsmarke.
    ContentScan,
    /// Nur das Siegel. Keine Bytesuche nach Inhalten: Der Store ist verschlüsselt, oder der
    /// löschende Prozess endete vor seinem Scan.
    Seal,
}

/// Inhalt eines Löschbelegs
/// ([`CollectionHandle::erasure_receipt`](crate::CollectionHandle::erasure_receipt)).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ErasureReceipt {
    /// Auftrags-ID (hexadezimal).
    pub erasure_id: String,
    /// Abschluss in Unix-Millisekunden.
    pub completed_at_ms: u64,
    /// Ausnahmen aus dem Siegel; `None` heißt unbekannt (Beleg älterer Fassung), nicht „keine“.
    pub exceptions: Option<Vec<ErasureException>>,
    /// Behaltene Ableitungen; `None` wie bei `exceptions`.
    pub derived_kept: Option<usize>,
    /// Befund des Plattenscans nach dem Löschlauf.
    pub disk_finding: DiskFinding,
}

/// Dauerhafter Befund des Plattenscans zu einem Löschbeleg (`B-747`, `D-222` Nr. 9).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum DiskFinding {
    /// Scan offen: Anfangswert jedes Belegs.
    #[default]
    Open,
    /// Der Scan fand keine Marken.
    Clean,
    /// Der Scan fand noch Marken.
    Residue,
    /// Der Stand auf der Platte ist nicht prüfbar.
    NotCheckable,
    /// Eine Bytesuche nach Inhalten ist bauartbedingt ohne Aussage (verschlüsselter Store);
    /// der Beleg ruht auf dem Siegel (`D-226`).
    SealOnly,
}

/// Ergebnis der Vorschau
/// ([`CollectionHandle::erase_preview`](crate::CollectionHandle::erase_preview)).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ErasePreview {
    /// Dokumentschlüssel.
    pub doc_key: DocKey,
    /// Es gibt ein lebendes Manifest oder gespeicherte Datensätze.
    pub found: bool,
    /// Gespeicherte Datensätze aller Generationen, die `Purged` entfernen würde.
    pub records: usize,
    /// Ableitungen außerhalb der Anfrage, auch ausgeblendete, tiefste zuerst.
    pub derived: Vec<DocKey>,
    /// Die Löschung würde nach [`DerivedPolicy::Reject`] abgewiesen.
    pub rejected: bool,
}

/// Rückstand der Löschkette ([`Engine::erasure_backlog`](crate::Engine::erasure_backlog)).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct ErasureBacklog {
    /// Angenommene, nicht abgeschlossene Löschaufträge.
    pub open_jobs: usize,
    /// Dauerhaft ausgeblendete Dokumente, die noch auf einen Auftrag warten.
    pub pending_documents: usize,
    /// Alter des ältesten offenen Auftrags in Millisekunden.
    pub oldest_age_ms: Option<u64>,
    /// Dateien mit gelöschten Daten, die noch in Benutzung oder nicht löschbar sind.
    pub outstanding_files: usize,
    /// Dokumente aus `pending_documents`, deren Datensatz oder Absicht der letzte Durchlauf
    /// nicht lesen konnte. Sie brauchen Eingriff von außen.
    pub stuck_documents: usize,
}

impl ErasureBacklog {
    /// `true`, wenn jede angenommene Löschung abgeschlossen ist.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.open_jobs == 0 && self.pending_documents == 0 && self.outstanding_files == 0
    }
}

pub use contextra_types::EraseStage;

/// Ergebnis einer Löschoperation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EraseOutcome {
    /// Erreichte Löschstufe (`D-101`).
    pub stage: EraseStage,
    /// Anzahl der gesperrten bzw. entfernten Chunk-Slots.
    pub affected_slots: usize,
    /// Ausnahmen aus dem Siegel des Löschauftrags, z. B. ein älterer noch gelesener Snapshot.
    /// Leer unterhalb von `Purged`.
    #[serde(default)]
    pub exceptions: Vec<ErasureException>,
    /// `true`: Mindestens ein Beleg kennt seine Ausnahmen nicht (ältere Fassung);
    /// `exceptions` ist dann unvollständig, nicht „keine“ (`B-742`).
    #[serde(default)]
    pub exceptions_unknown: bool,
    /// Ableitungen, die wegen [`DerivedPolicy::Keep`] bestehen bleiben.
    #[serde(default)]
    pub derived_kept: usize,
    /// `true`, wenn der Store `G2` (`INCOMPAT_SEALED_SINCE_GENESIS` + `keys.hdr` v2) trägt
    /// und der Auftrag den Dokument-DEK über `destroy_keys` widerrufen hat (`B-573`, `AP5`).
    #[serde(default)]
    pub crypto_erased: bool,
}

/// Ergebnis eines Dokuments in einem Stapel-Löschauftrag
/// ([`CollectionHandle::erase_batch`](crate::CollectionHandle::erase_batch)).
#[derive(Debug)]
#[non_exhaustive]
pub struct BatchEraseItem {
    /// Dokumentschlüssel.
    pub doc_key: DocKey,
    /// Ergebnis dieses Dokuments; `NotFound` für ein unbekanntes Dokument.
    pub outcome: contextra_types::Result<EraseOutcome>,
}

/// G1-Sperr-Gate: hält je `(TenantId, CatalogColId, GenerationId)` die sofort unsichtbaren
/// Slots.
///
/// Ein über `block_slots` gesperrter Slot wird bei jedem `QueryScope::build` aus
/// `allowed` ausgeschlossen — auch für Snapshots mit älterem `CommitSeq`. Die Compaction
/// nummeriert Slots je Generation neu und übernimmt retirte Slots nicht; eine Sperre gilt
/// deshalb nur für die Generation, in der sie gesetzt wurde (`EX-03`).
#[derive(Debug, Default)]
pub struct ErasureGate {
    blocked: RwLock<BTreeMap<GateKey, BlockedSlots>>,
}

/// Gesperrte Slots mit Halterzählung: Löst eine abgewiesene Löschung ihre Sperre, bleibt die
/// einer anderen Löschung bestehen.
#[derive(Debug, Default)]
struct BlockedSlots {
    slots: RoaringBitmap,
    /// Halter über den ersten hinaus.
    extra: BTreeMap<u32, u32>,
}

type GateKey = (TenantId, CatalogColId, GenerationId);

impl ErasureGate {
    /// Erzeugt ein leeres `ErasureGate`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sperrt die angegebenen Slots sofort für alle Abfragen in dieser Generation.
    pub fn block_slots(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        gen: GenerationId,
        slots: &[ChunkSlot],
    ) {
        let mut guard = self.blocked.write();
        let entry = guard.entry((tenant, col, gen)).or_default();
        for &slot in slots {
            if !entry.slots.insert(slot.0) {
                let extra = entry.extra.entry(slot.0).or_default();
                *extra = extra.saturating_add(1);
            }
        }
    }

    /// Gibt eine Sperre der angegebenen Slots zurück (z. B. nach abgewiesenem Commit).
    #[cfg(feature = "test-utils")]
    pub fn unblock_slots(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        gen: GenerationId,
        slots: &[ChunkSlot],
    ) {
        self.unblock_slots_inner(tenant, col, gen, slots);
    }

    #[cfg(not(feature = "test-utils"))]
    pub(crate) fn unblock_slots(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        gen: GenerationId,
        slots: &[ChunkSlot],
    ) {
        self.unblock_slots_inner(tenant, col, gen, slots);
    }

    fn unblock_slots_inner(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        gen: GenerationId,
        slots: &[ChunkSlot],
    ) {
        let mut guard = self.blocked.write();
        if let Some(entry) = guard.get_mut(&(tenant, col, gen)) {
            for &slot in slots {
                match entry.extra.get_mut(&slot.0) {
                    Some(extra) if *extra > 1 => *extra = extra.saturating_sub(1),
                    Some(_) => {
                        entry.extra.remove(&slot.0);
                    }
                    None => {
                        entry.slots.remove(slot.0);
                    }
                }
            }
        }
    }

    /// Liefert eine Kopie der aktuell gesperrten Slots einer Generation.
    pub fn blocked_bitmap(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        gen: GenerationId,
    ) -> RoaringBitmap {
        let guard = self.blocked.read();
        // Kein Eintrag heißt: nichts gesperrt. Das ist kein Fehlerfall.
        guard
            .get(&(tenant, col, gen))
            .map_or_else(RoaringBitmap::new, |b| b.slots.clone())
    }

    /// Prüft, ob ein einzelner Slot gesperrt ist.
    pub fn is_blocked(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        gen: GenerationId,
        slot: ChunkSlot,
    ) -> bool {
        let guard = self.blocked.read();
        guard
            .get(&(tenant, col, gen))
            .is_some_and(|b| b.slots.contains(slot.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Zwei Löschungen sperren denselben Slot; die abgewiesene löst nur ihre eigene Sperre.
    #[test]
    fn sperre_bleibt_bis_zum_letzten_halter() {
        let gate = ErasureGate::new();
        let (t, c, g) = (TenantId::SYSTEM, CatalogColId(1), GenerationId(0));
        let slots = [ChunkSlot(4)];
        gate.block_slots(t, c, g, &slots);
        gate.block_slots(t, c, g, &slots);
        gate.unblock_slots(t, c, g, &slots);
        assert!(gate.is_blocked(t, c, g, ChunkSlot(4)));
        gate.unblock_slots(t, c, g, &slots);
        assert!(!gate.is_blocked(t, c, g, ChunkSlot(4)));
    }

    /// `B-764`: Standard-Aufbewahrungsfrist ist 3 Jahre; bestehende JSON-Konfiguration ohne
    /// das Feld fällt rückwärtskompatibel auf diesen Standard zurück, `null` bedeutet `None`.
    #[test]
    fn erasure_config_default_setzt_drei_jahre_beleg_ttl() {
        let cfg = ErasureConfig::default();
        assert_eq!(
            cfg.receipt_retention,
            Some(Duration::from_secs(3 * 365 * 24 * 3_600))
        );

        let legacy: ErasureConfig =
            serde_json::from_str(r#"{"compact_retired_ratio": 0.5}"#).unwrap();
        assert_eq!(
            legacy.receipt_retention,
            Some(Duration::from_secs(3 * 365 * 24 * 3_600))
        );

        let disabled: ErasureConfig =
            serde_json::from_str(r#"{"compact_retired_ratio": 0.25, "receipt_retention": null}"#)
                .unwrap();
        assert_eq!(disabled.receipt_retention, None);
    }
}
