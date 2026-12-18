//! # Crate `contextra-testkit`
//!
//! Deterministische Test-Utilities, Mocks, In-Memory-Referenzimplementierungen
//! und Konformitätsprüfsuiten für das Contextra-System.
//!
//! ## Ring & Architektur-Einordnung
//! - **Ring:** Werkzeug / Tooling (außerhalb der numerischen Ringe 0 bis 4).
//! - **Klasse:** Werkzeug (`—`).
//! - **Sicherheits-Invariante (INV-EMBED-1):** `contextra-testkit` darf ausschließlich
//!   als `[dev-dependencies]` in Produktions-Crates eingebunden werden und niemals
//!   in Release-Binaries oder produktiven Abhängigkeiten landen.
//! - **Unsafe-Code:** Ausdrücklich verboten über `#![forbid(unsafe_code)]`.
//!
//! ## Bereitgestellte Hauptkomponenten
//! - [`ManualClock`]: Deterministische, manuell steuerbare Uhr (implementiert `Clock`-Port).
//! - [`FaultVfs`]: Virtuelles Dateisystem mit kontrollierter Fehlerinjektion für I/O- und fsync-Fehler.
//! - [`InMemoryStorageEngine`]: Transaktionale In-Memory-Speicher-Engine mit Rollback-Unterstützung.
//! - [`InMemoryVectorIndex`]: In-Memory-Vektorindex mit Cosine-Distanzberechnung.
//! - [`InMemoryTextIndex`]: In-Memory-Volltextindex (BM25-ähnlich).
//! - [`InMemoryGraphIndex`]: In-Memory-Graphindex für Kanten- und Knotentraversierung.
//! - [`ReferenceModel`]: Referenzmodell zur Validierung von MVCC-Isolationsstufen (Multi-Version Concurrency Control).
//! - [`mocks`]: Mocks für Embedder und Metriken (`MockEmbedder`, `TestMetricsSink`).
//! - [`conformance`]: Standardisierte Konformitätstests für Ports (Clock, RNG, Storage, Vector, etc.).
//! - [`sim_clock`]: `SimClock` mit seed-deterministischen Zeitsprüngen (B-901); [`ack_log`]: Bestätigungsprotokoll außerhalb des Prüflings.
//!
//! ## Löschkette (Feature `erasure-conformance`)
//! `crash_vfs` (B-901: `CrashPolicy::ReorderSectors`, `short_write`, `fail_op`), `gates`, `erasure_mocks`, `conformance::erasure_layer`, `erasure_model`, `canary`.
//!
//! ## Abhängigkeiten
//! - **Normal:** `contextra-ports`, `contextra-types`, `bytes`, `parking_lot`, `tracing`.
//! - **Wird eingebunden von:** `contextra`, `contextra-checkpoint`, `contextra-crypto`,
//!   `contextra-engine`, `contextra-graph`, `contextra-store`.

// FILE-CONTEXT
// STAND: 2026-10-29
// ZWECK: Deterministic test utilities, ManualClock, InMemoryStorageEngine, InMemoryVectorIndex, InMemoryTextIndex, InMemoryGraphIndex, FaultVfs, ReferenceModel, Mocks, and Conformance suites.
// INVARIANTEN: No unsafe code allowed in testkit (#![forbid(unsafe_code)]).

#![forbid(unsafe_code)]

// ANCHOR[contextra-testkit:MOD-CONFORMANCE-001]
/// Modul mit standardisierten Konformitätsprüfsuiten für Contextra-Port-Traits.
pub mod conformance;
/// Vertragsprüfungen für Port-Implementierungen (aus `contextra-ports`, F1.3).
pub mod contract;

/// Bestätigungsprotokoll außerhalb des Prüflings (B-901).
pub mod ack_log;

/// Simulationsuhr mit Sprüngen (B-901).
pub mod sim_clock;

/// Absturzfähiges Dateisystem und systematische Crash-Schleife.
#[cfg(feature = "erasure-conformance")]
pub mod crash_vfs;

/// Test-Implementierungen des `ReadGate`-Ports.
#[cfg(feature = "erasure-conformance")]
pub mod gates;

/// Mocks der Löschkette (Kernel, Referenzschicht, Reader, Budget).
#[cfg(feature = "erasure-conformance")]
pub mod erasure_mocks;

/// Nadeln und fail-closed Verzeichnisscan für Löschnachweise.
#[cfg(feature = "erasure-conformance")]
pub mod canary;

/// Referenzmodell über alle Schichten.
#[cfg(feature = "erasure-conformance")]
pub mod erasure_model;

// ANCHOR[contextra-testkit:MOD-FAULT-VFS-001]
/// Virtuelles Dateisystem mit deterministischer Fehlerinjektion (I/O- und fsync-Failures).
pub mod fault_vfs;

// ANCHOR[contextra-testkit:MOD-IN-MEM-GRAPH-001]
/// Deterministische In-Memory-Referenzimplementierung des `GraphIndex`-Ports.
pub mod in_memory_graph;

// ANCHOR[contextra-testkit:MOD-IN-MEM-STORE-001]
/// Transaktionale In-Memory-Referenzimplementierung des `StorageEngine`-Ports.
pub mod in_memory_store;

// ANCHOR[contextra-testkit:MOD-IN-MEM-TEXT-001]
/// Deterministische In-Memory-Referenzimplementierung eines Volltextindex (`TextIndexUnderTest`).
pub mod in_memory_text;

// ANCHOR[contextra-testkit:MOD-IN-MEM-VECTOR-001]
/// Deterministische In-Memory-Referenzimplementierung eines Vektorindex (`VectorIndexUnderTest`).
pub mod in_memory_vector;

// ANCHOR[contextra-testkit:MOD-INDEX-API-001]
/// Synchrone Prüf-Traits für Text- und Vektorindex-Doubles (Ersatz für die async-Ports, `B-11`).
pub mod index_api;

// ANCHOR[contextra-testkit:MOD-MANUAL-CLOCK-001]
/// Manuell steuerbare Uhr zur reproduzierbaren Zeitmessung im `Clock`-Port.
pub mod manual_clock;

// ANCHOR[contextra-testkit:MOD-MOCKS-001]
/// Mocks für externe Provider wie Embedding-Generatoren und Metrik-Sinks.
pub mod mocks;

// ANCHOR[contextra-testkit:MOD-REF-MODEL-001]
/// Formales Referenzmodell zur Prüfung von MVCC- und Transaktionsisolationsgarantien.
pub mod reference_model;

/// Helpers for validating benchmark storage before measuring durability.
pub mod bench_support;

/// Baukasten-Zielmodul `doubles`: Test-Doubles, In-Memory-Referenzen und steuerbare Uhren.
pub mod doubles {
    pub use crate::in_memory_graph::InMemoryGraphIndex;
    pub use crate::in_memory_store::InMemoryStorageEngine;
    pub use crate::in_memory_text::InMemoryTextIndex;
    pub use crate::in_memory_vector::InMemoryVectorIndex;
    pub use crate::manual_clock::ManualClock;
    pub use crate::mocks::*;
}

/// Baukasten-Zielmodul `fault`: Fehlerinjektion und Fehlersimulation (VFS, I/O, Crashes).
pub mod fault {
    pub use crate::fault_vfs::{FaultConfig, FaultVfs};
}

/// Baukasten-Zielmodul `model`: Formale Orakel und Referenzmodelle für MVCC und KV-Semantik.
pub mod model {
    pub use crate::reference_model::{RefOp, ReferenceModel};
}

// Re-Exports der zentralen Typen für bequemen Zugriff in Testsuiten
pub use fault_vfs::{FaultConfig, FaultVfs};
pub use in_memory_graph::InMemoryGraphIndex;
pub use in_memory_store::InMemoryStorageEngine;
pub use in_memory_text::InMemoryTextIndex;
pub use in_memory_vector::InMemoryVectorIndex;
pub use index_api::{TextIndexUnderTest, VectorIndexUnderTest};
pub use manual_clock::ManualClock;
pub use mocks::*;
pub use reference_model::{RefOp, ReferenceModel};

// ANCHOR[contextra-testkit:MINT-WITNESS-001]
/// Erzeugt einen synthetischen [`contextra_ports::scanner::LayerWitness`] für Tests.
///
/// Läuft über den öffentlichen Prägepfad (`LayerScanner::scan` → `ScanSession::finish`),
/// nicht über einen Test-Feature-Schalter in `contextra-ports` (I-PORT-3, INV-WITNESS-MINT-1).
/// Der Scanner meldet `scanned` Einheiten, davon `remaining` als Restbestand, und eine
/// bestandene Positivkontrolle. Die Messzeit kommt aus einer `ManualClock` bei 0.
///
/// # Fehler
/// Wie `ScanSession::finish`, etwa `scanned == 0` bei aktiver Messart.
#[cfg(feature = "erasure-conformance")]
pub fn mint_witness_for_tests(
    layer: impl Into<contextra_ports::scanner::WitnessLayer>,
    scanned: u64,
    remaining: u64,
    technique: contextra_ports::scanner::ScanTechnique,
) -> contextra_types::Result<contextra_ports::scanner::LayerWitness> {
    use contextra_ports::scanner::{LayerScanner, ScanSession, WitnessLayer};

    struct SyntheticScanner {
        layer: WitnessLayer,
        scanned: u64,
        remaining: u64,
    }

    impl LayerScanner for SyntheticScanner {
        fn layer(&self) -> WitnessLayer {
            self.layer.clone()
        }

        fn scan_units(
            &self,
            session: &mut ScanSession,
            _ctx: &contextra_types::RequestContext,
            _scope: &contextra_ports::erasure::ResolvedScope,
        ) -> contextra_types::Result<()> {
            session.record_control_match();
            for i in 0..self.scanned {
                let mut unit = [0xFE; 32];
                unit[..8].copy_from_slice(&i.to_le_bytes());
                session.record_unit(unit, i < self.remaining);
            }
            Ok(())
        }
    }

    let tenant = contextra_types::TenantId::try_new(1)?;
    let target = contextra_types::EraseTarget::Tenant { tenant };
    let keys = contextra_ports::KeyScope::new(vec![(
        contextra_ports::KeyPattern::Prefix(b"t:1:".to_vec()),
        contextra_ports::Verdict::In,
    )])?;
    let scope = contextra_ports::ResolvedScope::new(
        contextra_types::ErasureId::new([0xFE; 16]),
        target.kind(),
        &target,
        keys,
        Vec::new(),
        0,
    );
    let ctx = contextra_types::RequestContext::new(tenant, contextra_types::TxId(0));
    let scanner = SyntheticScanner {
        layer: layer.into(),
        scanned,
        remaining,
    };
    scanner.scan(&ctx, &scope, technique, &ManualClock::new(0))
}
