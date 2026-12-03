//! UI-freie Schicht: Commands, Events und Ansichtsdaten. Kein egui-Import (`D-65`, E5).

use std::collections::BTreeSet;
use std::num::NonZeroUsize;

use contextra_types::ErasureId;

use crate::error::GuiError;

/// Monoton steigende Kennung eines Commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct CmdId(pub u64);

/// Trefferzahl einer Suche, per Konstruktion im Bereich 1 bis [`SearchLimit::MAX`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchLimit(NonZeroUsize);

impl SearchLimit {
    /// Obergrenze der Oberfläche.
    pub const MAX: usize = 50;

    /// `None`, wenn `k` außerhalb 1 bis 50 liegt.
    pub fn new(k: usize) -> Option<Self> {
        NonZeroUsize::new(k)
            .filter(|k| k.get() <= Self::MAX)
            .map(Self)
    }

    /// Der Zahlenwert.
    pub fn get(self) -> usize {
        self.0.get()
    }
}

/// Löschziel der Oberfläche. Der Mandant kommt aus dem Backend, nie aus der Eingabe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GuiEraseTarget {
    /// Einzelnes Dokument (gesperrt bis `D-49`, siehe `actions`).
    Document {
        /// Collection.
        collection: String,
        /// Dokumentschlüssel.
        id: String,
    },
    /// Ganze Collection.
    Collection {
        /// Collection.
        collection: String,
    },
}

/// Stand eines Löschplans, den der Nutzer gesehen hat (Plan-Bindung, `PLAN.md` §6.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanSnapshot {
    /// Ziel, für das der Plan gilt.
    pub target: GuiEraseTarget,
    /// Anzahl Schlüsselregeln.
    pub rules: u32,
    /// Betroffene Dokumente; `None`, wenn nicht ermittelbar.
    /// `ErasePlanSummary::docs` ist bei Collection-Zielen immer 0 und darf hier
    /// nicht ungeprüft übernommen werden (`PLAN.md`, V11).
    pub documents: Option<u64>,
    /// Graph-Objekte ohne Herkunft.
    pub unprovenanced: u64,
    /// Beteiligte Schichten.
    pub layers: BTreeSet<String>,
}

/// Löschstatus mit getrennten Garantien.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EraseStatusView {
    /// Auftrags-ID.
    pub id: ErasureId,
    /// G1: Lesezugriff gesperrt.
    pub gated: bool,
    /// G3: aktive Contextra-Dateien bereinigt.
    pub purged: bool,
}

/// Suchmodus der Oberfläche.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchMode {
    /// Vektor- und Stichwortsuche.
    Hybrid,
    /// Nur Stichwortsuche (kein Embedding-Provider).
    Bm25Only,
}

/// Eintrag der Seitenleiste.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollectionInfo {
    /// Name.
    pub name: String,
    /// Dokumentzahl, falls bekannt. `ContextraStats` zählt nur die Collection `default`.
    pub documents: Option<u64>,
}

/// Zustand der geöffneten Datenbank.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Health {
    /// Suchmodus; `None` solange nicht ermittelt.
    pub search_mode: Option<SearchMode>,
    /// Driftstatus laut Engine.
    pub drift_status: String,
    /// Vektoren in der Collection `default`.
    pub default_vectors: usize,
    /// Größe der SSTables in Bytes.
    pub storage_bytes: u64,
    /// Größe der MemTables in Bytes.
    pub memtable_bytes: u64,
}

/// Ein Suchtreffer.
#[derive(Debug, Clone, PartialEq)]
pub struct SearchHit {
    /// Collection.
    pub collection: String,
    /// Dokument-ID.
    pub id: String,
    /// Fusionswert.
    pub score: f32,
    /// Beteiligte Signale.
    pub signals: Vec<String>,
    /// Quelle aus den Metadaten; `None` wird als „keine Quelle gespeichert“ angezeigt.
    pub source: Option<String>,
}

/// Angezeigtes Dokument. Alle Texte sind nicht vertrauenswürdig und reiner Klartext.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentView {
    /// Collection.
    pub collection: String,
    /// Dokument-ID.
    pub id: String,
    /// Metadaten als formatierter Text.
    pub metadata: Option<String>,
}

/// Auftrag an den Worker. Entsteht ausschließlich in `actions` aus einem Nutzerklick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Collections auflisten.
    ListCollections {
        /// Kennung.
        id: CmdId,
    },
    /// Zustand abfragen.
    Health {
        /// Kennung.
        id: CmdId,
    },
    /// Suchen.
    Search {
        /// Kennung.
        id: CmdId,
        /// Collection.
        collection: String,
        /// Suchtext.
        query: String,
        /// Trefferzahl.
        limit: SearchLimit,
    },
    /// Dokument öffnen.
    GetDocument {
        /// Kennung.
        id: CmdId,
        /// Collection.
        collection: String,
        /// Dokument-ID.
        doc_id: String,
    },
    /// Dokument löschen.
    DeleteDocument {
        /// Kennung.
        id: CmdId,
        /// Collection.
        collection: String,
        /// Dokument-ID.
        doc_id: String,
    },
    /// Löschplan ermitteln (Dry-Run).
    ErasePlan {
        /// Kennung.
        id: CmdId,
        /// Ziel.
        target: GuiEraseTarget,
    },
    /// Löschen ausführen; der Worker prüft vorher `expected` gegen einen frischen Plan.
    EraseExecute {
        /// Kennung.
        id: CmdId,
        /// Vom Nutzer bestätigter Plan (enthält das Ziel).
        expected: PlanSnapshot,
        /// Begründung.
        reason: String,
    },
    /// Löschstatus abfragen.
    EraseStatus {
        /// Kennung.
        id: CmdId,
        /// Auftrag.
        erasure_id: ErasureId,
    },
    /// Datenbank schließen und Worker beenden.
    Shutdown,
}

/// Ergebnis eines Commands.
#[derive(Debug)]
pub enum Reply {
    /// Collections.
    Collections(Vec<CollectionInfo>),
    /// Zustand.
    Health(Health),
    /// Treffer.
    Hits(Vec<SearchHit>),
    /// Dokument; `None`, wenn nicht vorhanden.
    Document(Option<DocumentView>),
    /// Dokument gelöscht.
    Deleted,
    /// Löschplan.
    Plan(PlanSnapshot),
    /// Datenlage hat sich seit dem bestätigten Plan geändert; nichts wurde gelöscht.
    PlanChanged,
    /// Löschauftrag angenommen oder Status.
    Erase(EraseStatusView),
}

/// Nachricht vom Worker an die Oberfläche.
#[derive(Debug)]
pub enum Event {
    /// Datenbank ist offen.
    Opened(Health),
    /// Öffnen fehlgeschlagen; der Worker endet.
    OpenFailed(GuiError),
    /// Antwort auf einen Command.
    Done {
        /// Kennung des Commands.
        id: CmdId,
        /// Ergebnis.
        result: Result<Reply, GuiError>,
    },
    /// Datenbank geschlossen.
    Closed(Result<(), GuiError>),
}
