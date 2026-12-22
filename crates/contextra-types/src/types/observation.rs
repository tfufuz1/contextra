//! Herkunft, Zeit und Vertrauen von Beobachtungen (`D-188`, `INV-ROB-3`, `B-47a`).
//!
//! [`Origin`] und [`Observation`] entstehen nur geprüft: Die Felder stehen in
//! [`OriginParts`] und [`ObservationParts`], `try_from` prüft sie und lehnt ab,
//! statt zu klemmen. Lesen geht über `Deref`, ändern nach der Prüfung nicht.
//!
//! Die Namen der `_ctx.`-Felder stehen in [`crate::metadata`].

use core::fmt;
use core::ops::Deref;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::{ContextraError, Result};
use crate::metadata::is_reserved_metadata_key;
use crate::types::domain::MemoryType;

/// Höchste Länge von `source_id`, `place`, `mission` und `observation_id` in Byte.
pub const MAX_OBSERVATION_ID_BYTES: usize = 128;

/// Art der Quelle einer Beobachtung.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum SourceKind {
    /// Messwert eines Sensors.
    Sensor,
    /// Ergebnis einer Wahrnehmungsstufe.
    Perception,
    /// Eingabe eines Nutzers.
    User,
    /// Eingabe eines Betreibers.
    Operator,
    /// Ausgabe eines Planers.
    Planner,
    /// Von Contextra selbst erzeugt.
    System,
}

impl SourceKind {
    /// Wert von `_ctx.source_kind`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sensor => "sensor",
            Self::Perception => "perception",
            Self::User => "user",
            Self::Operator => "operator",
            Self::Planner => "planner",
            Self::System => "system",
        }
    }
}

/// Vertrauensstufe. Keine API stuft sie automatisch hoch (`D-188` Nr. 7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Trust {
    /// Wahrgenommen, nicht bestätigt.
    Perceived,
    /// Von einem Menschen angegeben.
    HumanProvided,
    /// Durch eine eigene Bestätigung belegt.
    Verified,
    /// Von Contextra oder dem einbettenden System gesetzt.
    System,
}

impl Trust {
    /// Wert von `_ctx.trust`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Perceived => "perceived",
            Self::HumanProvided => "human_provided",
            Self::Verified => "verified",
            Self::System => "system",
        }
    }
}

/// Uhr, auf die sich `mono_ns` bezieht.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClockKind {
    /// Uhr seit Systemstart, läuft im Standby weiter (`CLOCK_BOOTTIME`).
    Boot,
    /// Uhr seit Prozessstart, Ersatz ohne Boot-Uhr.
    Process,
}

impl ClockKind {
    /// Wert von `_ctx.clock_kind`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Boot => "boot",
            Self::Process => "process",
        }
    }
}

/// Stufe einer Beobachtung in der Warteschlange (`D-187`). Kleinere Werte gehen vor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ObservePriority {
    /// Sicherheitsereignis.
    P0Safety = 0,
    /// Ergebnis einer Aufgabe.
    P1TaskOutcome = 1,
    /// Normale Beobachtung.
    P2Observation = 2,
    /// Telemetrie.
    P3Telemetry = 3,
}

/// Ungeprüfte Angaben zu [`Origin`]. Bewusst ohne `Default`: Jede Angabe ist ausdrücklich.
///
/// ```compile_fail,E0599
/// let _ = contextra_types::OriginParts::default();
/// ```
/// ```compile_fail,E0599
/// let _ = contextra_types::Origin::default();
/// ```
#[derive(Clone, PartialEq)]
pub struct OriginParts {
    /// Art der Quelle.
    pub source_kind: SourceKind,
    /// Kennung der Quelle: nicht leer, höchstens 128 Byte, keine Steuerzeichen.
    pub source_id: String,
    /// Kennung der Uhr, auf die sich `mono_ns` bezieht.
    pub clock_id: [u8; 16],
    /// Art der Uhr.
    pub clock_kind: ClockKind,
    /// Zähler der Neustarts, höchstens `i64::MAX`.
    pub boot_epoch: u64,
    /// Monotone Zeit in Nanosekunden, höchstens `i64::MAX`.
    pub mono_ns: u64,
    /// Weltzeit in Unix-Nanosekunden, falls bekannt. Sie ordnet nie und wird nie geklemmt.
    pub wall_ns: Option<i64>,
    /// Vertrauensstufe.
    pub trust: Trust,
    /// Sicherheit der Wahrnehmung: endlich, in `[0.0, 1.0]`.
    pub confidence: Option<f32>,
}

impl fmt::Debug for OriginParts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Origin")
            .field("source_kind", &self.source_kind)
            .field("source_id_len", &self.source_id.len())
            .field("clock_kind", &self.clock_kind)
            .field("boot_epoch", &self.boot_epoch)
            .field("mono_ns", &self.mono_ns)
            .field("trust", &self.trust)
            .finish_non_exhaustive()
    }
}

/// Geprüfte Herkunft einer Beobachtung.
#[derive(Debug, Clone, PartialEq)]
pub struct Origin(OriginParts);

impl TryFrom<OriginParts> for Origin {
    type Error = ContextraError;

    fn try_from(p: OriginParts) -> Result<Self> {
        check_identifier("source_id", &p.source_id)?;
        if i64::try_from(p.mono_ns).is_err() {
            return Err(ContextraError::invalid_input("mono_ns über i64::MAX"));
        }
        if i64::try_from(p.boot_epoch).is_err() {
            return Err(ContextraError::invalid_input("boot_epoch über i64::MAX"));
        }
        // `contains` ist für NaN und unendliche Werte falsch.
        if p.confidence.is_some_and(|c| !(0.0..=1.0).contains(&c)) {
            return Err(ContextraError::invalid_input(
                "confidence muss in [0.0, 1.0] liegen",
            ));
        }
        Ok(Self(p))
    }
}

impl Deref for Origin {
    type Target = OriginParts;

    fn deref(&self) -> &OriginParts {
        &self.0
    }
}

/// Ungeprüfte Angaben zu [`Observation`]. Die Herkunft ist Pflicht im Konstruktor.
///
/// ```
/// use contextra_types::{
///     ClockKind, MemoryType, ObservationParts, ObservePriority, Origin, OriginParts, SourceKind,
///     Trust,
/// };
/// let origin = Origin::try_from(OriginParts {
///     source_kind: SourceKind::Sensor,
///     source_id: "lidar".into(),
///     clock_id: [0; 16],
///     clock_kind: ClockKind::Boot,
///     boot_epoch: 1,
///     mono_ns: 1,
///     wall_ns: None,
///     trust: Trust::Perceived,
///     confidence: None,
/// })?;
/// let _ = ObservationParts::new(origin, ObservePriority::P2Observation, MemoryType::Episodic, "x");
/// # Ok::<(), contextra_types::ContextraError>(())
/// ```
///
/// Ohne Herkunft übersetzt der Aufruf nicht:
///
/// ```compile_fail,E0061
/// use contextra_types::{MemoryType, ObservationParts, ObservePriority};
/// let _ = ObservationParts::new(ObservePriority::P2Observation, MemoryType::Episodic, "x");
/// ```
#[derive(Clone, PartialEq)]
pub struct ObservationParts {
    /// Herkunft, Pflicht.
    pub origin: Origin,
    /// Stufe in der Warteschlange.
    pub priority: ObservePriority,
    /// Kognitive Einordnung.
    pub memory_type: MemoryType,
    /// Inhalt.
    pub text: String,
    /// Fertiger Vektor, nicht leer und endlich.
    pub vector: Option<Vec<f32>>,
    /// Bezeichner des Ortes, keine Koordinaten.
    pub place: Option<String>,
    /// Bezeichner des Auftrags.
    pub mission: Option<String>,
    /// `RetentionPin` (`D-189`): nur mit [`Trust::HumanProvided`] oder [`Trust::System`].
    pub pinned: bool,
    /// Schlüssel für idempotente Wiederholung.
    pub observation_id: Option<String>,
    /// Freie Metadaten: nur Skalare, kein Schlüssel mit Präfix `_ctx.`.
    pub extra_metadata: BTreeMap<String, serde_json::Value>,
}

impl ObservationParts {
    /// Beobachtung mit den Pflichtangaben, alle übrigen Felder leer.
    pub fn new(
        origin: Origin,
        priority: ObservePriority,
        memory_type: MemoryType,
        text: impl Into<String>,
    ) -> Self {
        Self {
            origin,
            priority,
            memory_type,
            text: text.into(),
            vector: None,
            place: None,
            mission: None,
            pinned: false,
            observation_id: None,
            extra_metadata: BTreeMap::new(),
        }
    }
}

impl fmt::Debug for ObservationParts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Observation")
            .field("origin", &self.origin)
            .field("priority", &self.priority)
            .field("memory_type", &self.memory_type)
            .field("text_len", &self.text.len())
            .field("vector_dim", &self.vector.as_ref().map(Vec::len))
            .field("pinned", &self.pinned)
            .field("extra_metadata_len", &self.extra_metadata.len())
            .finish_non_exhaustive()
    }
}

/// Geprüfte Beobachtung.
#[derive(Debug, Clone, PartialEq)]
pub struct Observation(ObservationParts);

impl TryFrom<ObservationParts> for Observation {
    type Error = ContextraError;

    fn try_from(p: ObservationParts) -> Result<Self> {
        for (field, value) in [
            ("place", &p.place),
            ("mission", &p.mission),
            ("observation_id", &p.observation_id),
        ] {
            if let Some(v) = value {
                check_identifier(field, v)?;
            }
        }
        if p.pinned && !matches!(p.origin.trust, Trust::HumanProvided | Trust::System) {
            return Err(ContextraError::invalid_input(
                "pinned verlangt Trust::HumanProvided oder Trust::System",
            ));
        }
        if let Some(v) = &p.vector {
            if v.is_empty() || !v.iter().all(|x| x.is_finite()) {
                return Err(ContextraError::invalid_input(
                    "vector muss nicht leer und endlich sein",
                ));
            }
        }
        for (key, value) in &p.extra_metadata {
            if is_reserved_metadata_key(key) {
                return Err(ContextraError::invalid_input(
                    "extra_metadata darf kein Präfix `_ctx.` nutzen",
                ));
            }
            let skalar = match value {
                serde_json::Value::Number(n) => n.is_i64() || n.is_f64(),
                serde_json::Value::Array(_) | serde_json::Value::Object(_) => false,
                _ => true,
            };
            if !skalar {
                return Err(ContextraError::invalid_input(
                    "extra_metadata nimmt nur Skalare mit Ganzzahlen im i64-Bereich",
                ));
            }
        }
        Ok(Self(p))
    }
}

impl Deref for Observation {
    type Target = ObservationParts;

    fn deref(&self) -> &ObservationParts {
        &self.0
    }
}

/// Fehlermeldungen nennen nur den Feldnamen, nie den Wert.
fn check_identifier(field: &str, value: &str) -> Result<()> {
    if value.is_empty()
        || value.len() > MAX_OBSERVATION_ID_BYTES
        || value.chars().any(char::is_control)
    {
        return Err(ContextraError::invalid_input(format!(
            "{field}: 1 bis {MAX_OBSERVATION_ID_BYTES} Byte ohne Steuerzeichen"
        )));
    }
    Ok(())
}
