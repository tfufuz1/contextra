//! Relationen zwischen Entitäten als Teil der Chunk-Datensätze.
//!
//! Relationen und Ableitungskanten liegen unter dem reservierten Metadatenschlüssel
//! [`RELATIONS_KEY`] im `ChunkRecord` ihres Belegs. Sie werden damit im selben
//! `submit_commit` geschrieben wie Text und Vektor und erben Sichtbarkeit, ACL, Retire,
//! Recovery, Kompaktierung und Löschung des Chunks. Es gibt keinen zweiten Speicherpfad.

pub mod erasure;
pub mod index;
pub(crate) mod path;

use std::collections::BTreeSet;

use contextra_store::record::MetadataScalar;
use contextra_types::DocKey;
use contextra_types::{ContextraError, Result};
use serde::{Deserialize, Serialize};

use crate::commit::IngestChunk;

pub use erasure::{doc_id_for_key, RelationErasureLayer, RelationScanner, RELATION_LAYER_NAME};
pub use index::RelationIndex;
pub use path::{find_paths, find_paths_stoppable, PathQuery, RelationPath};

/// Reservierter Metadatenschlüssel für [`ChunkRelations`].
pub const RELATIONS_KEY: &str = contextra_types::metadata::CTX_RELATIONS;

/// Höchstzahl der Relationen je Chunk.
pub const MAX_RELATIONS_PER_CHUNK: usize = 256;
/// Höchstzahl der Mitglieder einer Hyperkante.
pub const MAX_RELATION_MEMBERS: usize = 64;
/// Höchstzahl der Ableitungskanten je Chunk.
pub const MAX_DERIVED_FROM: usize = 256;
/// Höchstlänge von Entitätsnamen und Labels in Byte.
pub const MAX_RELATION_NAME_BYTES: usize = 512;

/// Eine Relation zwischen mindestens zwei Entitäten; ab drei Mitgliedern eine Hyperkante.
///
/// Gültigkeitszeit (`valid_*`, wann der Sachverhalt in der Welt gilt) und Kenntniszeit
/// (`recorded_at_ms`/`invalidated_at_ms`, wann das System ihn für wahr hält) sind getrennt.
/// Alle Intervalle sind halboffen `[von, bis)`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Relation {
    pub label: String,
    /// Entitäten; bei `directed` ist das erste Mitglied die Quelle.
    pub members: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub directed: bool,
    /// Gewicht in Promille, `1..=1000`.
    #[serde(default = "default_weight")]
    pub weight_permille: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valid_from_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valid_to_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recorded_at_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invalidated_at_ms: Option<u64>,
}

fn default_weight() -> u16 {
    1000
}

impl Relation {
    /// Ungerichtete, zeitlich unbegrenzte Relation mit vollem Gewicht.
    pub fn new<S: Into<String>>(
        label: impl Into<String>,
        members: impl IntoIterator<Item = S>,
    ) -> Self {
        Self {
            label: label.into(),
            members: members.into_iter().map(Into::into).collect(),
            directed: false,
            weight_permille: default_weight(),
            valid_from_ms: None,
            valid_to_ms: None,
            recorded_at_ms: None,
            invalidated_at_ms: None,
        }
    }

    fn validate(&self) -> Result<()> {
        check_name("label", &self.label)?;
        if self.members.len() < 2 || self.members.len() > MAX_RELATION_MEMBERS {
            return Err(invalid(format!(
                "Relation braucht 2 bis {MAX_RELATION_MEMBERS} Mitglieder"
            )));
        }
        let mut seen = BTreeSet::new();
        for member in &self.members {
            check_name("Mitglied", member)?;
            if !seen.insert(member.as_str()) {
                return Err(invalid("Relation enthält ein Mitglied doppelt".into()));
            }
        }
        if self.weight_permille == 0 || self.weight_permille > 1000 {
            return Err(invalid("weight_permille muss in 1..=1000 liegen".into()));
        }
        check_interval("valid", self.valid_from_ms, self.valid_to_ms)?;
        check_interval("recorded", self.recorded_at_ms, self.invalidated_at_ms)
    }
}

fn invalid(msg: String) -> ContextraError {
    ContextraError::InvalidInput(msg.into())
}

fn check_name(what: &str, value: &str) -> Result<()> {
    if value.is_empty() || value.len() > MAX_RELATION_NAME_BYTES || value.contains('\0') {
        return Err(invalid(format!(
            "{what} muss 1 bis {MAX_RELATION_NAME_BYTES} Byte ohne NUL lang sein"
        )));
    }
    Ok(())
}

fn check_interval(what: &str, from: Option<u64>, to: Option<u64>) -> Result<()> {
    match (from, to) {
        (Some(a), Some(b)) if a >= b => Err(invalid(format!("{what}-Intervall ist leer"))),
        _ => Ok(()),
    }
}

/// Zeitfilter einer Relationsabfrage. `None` schränkt die jeweilige Achse nicht ein.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TimeScope {
    /// Nur Relationen, die zu diesem Weltzeitpunkt gelten.
    pub valid_at_ms: Option<u64>,
    /// Nur Relationen, die zu diesem Kenntniszeitpunkt bekannt und nicht widerrufen waren.
    pub known_at_ms: Option<u64>,
}

impl TimeScope {
    pub fn admits(&self, relation: &Relation) -> bool {
        within(
            self.valid_at_ms,
            relation.valid_from_ms,
            relation.valid_to_ms,
        ) && within(
            self.known_at_ms,
            relation.recorded_at_ms,
            relation.invalidated_at_ms,
        )
    }
}

fn within(at: Option<u64>, from: Option<u64>, to: Option<u64>) -> bool {
    at.is_none_or(|t| from.is_none_or(|f| f <= t) && to.is_none_or(|u| t < u))
}

/// Schränkt eine Suche auf Chunks ein, die eine Relation von `entity` belegen, die in `time`
/// gilt. Der Schnitt liegt vor den Suchsignalen (`INV-SEARCH-3`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelationScope {
    /// Beteiligte Entität.
    pub entity: String,
    /// Gültigkeits- und Kenntniszeit der Relation.
    pub time: TimeScope,
}

/// Relationen und Ableitungskanten eines Chunks.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChunkRelations {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub relations: Vec<Relation>,
    /// Schlüssel der Dokumente, aus denen dieser Chunk abgeleitet ist.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub derived_from: Vec<DocKey>,
}

impl ChunkRelations {
    pub fn with_relation(mut self, relation: Relation) -> Self {
        self.relations.push(relation);
        self
    }

    pub fn with_source(mut self, doc: &DocKey) -> Self {
        self.derived_from.push(doc.clone());
        self
    }

    fn validate(&self) -> Result<()> {
        if self.relations.len() > MAX_RELATIONS_PER_CHUNK {
            return Err(invalid(format!(
                "mehr als {MAX_RELATIONS_PER_CHUNK} Relationen je Chunk"
            )));
        }
        if self.derived_from.len() > MAX_DERIVED_FROM {
            return Err(invalid(format!(
                "mehr als {MAX_DERIVED_FROM} Ableitungskanten je Chunk"
            )));
        }
        // Deserialisierung umgeht `DocKey::try_new`.
        for source in &self.derived_from {
            DocKey::try_new(source.as_bytes().to_vec())?;
        }
        self.relations.iter().try_for_each(Relation::validate)
    }

    /// Validiert und hängt die Relationen an `chunk` an (ersetzt vorhandene).
    pub fn attach(&self, chunk: &mut IngestChunk) -> Result<()> {
        self.validate()?;
        let json = serde_json::to_string(self)
            .map_err(|e| ContextraError::Serialization(e.to_string().into()))?;
        chunk
            .metadata
            .insert(RELATIONS_KEY.to_string(), MetadataScalar::Str(json));
        Ok(())
    }

    /// Dekodiert und validiert den Wert unter [`RELATIONS_KEY`].
    pub fn decode(value: &MetadataScalar) -> Result<Self> {
        let MetadataScalar::Str(json) = value else {
            return Err(invalid(format!("'{RELATIONS_KEY}' muss ein String sein")));
        };
        let parsed: Self = serde_json::from_str(json)
            .map_err(|e| invalid(format!("'{RELATIONS_KEY}' ist ungültig: {e}")))?;
        parsed.validate()?;
        Ok(parsed)
    }
}

/// Fundstelle einer Relation: die Relation und der Chunk, der sie belegt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelationHit {
    pub relation: Relation,
    pub doc_key: DocKey,
    pub chunk_index: u32,
}

/// Ergebnis einer Kaskade: betroffene Dokumente in Ausführungsreihenfolge, Wurzel zuletzt.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CascadeOutcome {
    pub documents: Vec<DocKey>,
}
