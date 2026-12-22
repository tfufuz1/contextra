//! Modul
//!
//! # Zweck & Architektur
//! Komponente von `contextra-ingest` (Ring 2).
//! Stellt Parser-, Extraktions- oder Hilfsfunktionen fuer die strukturierte Dokumentverarbeitung bereit.
//!
//! # Invarianten
//! - Zero-Panic: Alle Operationen sind defensiv aufgebaut.
//! - Fail-Closed: Fehlerhafte oder unvollstaendige Daten fuehren zu typisierten Fehlern.
//! - Kein externer I/O ueber Netzwerk oder unkontrollierte Dateisystempfade.

// FILE-CONTEXT
// ZWECK: Open Packaging Convention (OPC) Beziehungsdaten (.rels), Pfad-Auflösung & OpcPackage (P00B/P04).
// INVARIANTEN: Zero-Panic, Determinismus durch BTreeMap, sichere Pfad-Normierung.
// STAND: TS:2026-11-08T00:00:00Z

use crate::error::IngestError;
use crate::extractor::ResourceBudget;
use crate::safe::archive::SafeArchive;
use crate::safe::xml::SafeXmlReader;
use quick_xml::events::Event;

/// Eine einzelne OPC-Beziehung (<Relationship Id="..." Type="..." Target="..." />).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OpcRelationship {
    pub id: String,
    pub rel_type: String,
    pub target: String,
    pub target_mode: Option<String>,
}

/// Geöffnetes OPC-Paket: liest Parts und ihre Beziehungen.
#[derive(Debug)]
pub struct OpcPackage<'a> {
    archive: SafeArchive<'a>,
}

impl<'a> OpcPackage<'a> {
    /// Opens an OPC package from bytes.
    pub fn open(bytes: &'a [u8], budget: &ResourceBudget) -> Result<Self, IngestError> {
        let archive = SafeArchive::new(bytes, budget)?;
        Ok(Self { archive })
    }

    /// Checks if a part exists in the package.
    pub fn has_part(&mut self, path: &str) -> bool {
        self.archive.has_entry(path)
    }

    /// Reads raw bytes for a part path.
    pub fn read_part(
        &mut self,
        path: &str,
        budget: &ResourceBudget,
    ) -> Result<Vec<u8>, IngestError> {
        self.archive.read_entry(path, budget)
    }

    /// Parses relationships XML at `rels_path` (e.g., `_rels/.rels` or `word/_rels/document.xml.rels`).
    pub fn parse_relationships(
        &mut self,
        rels_path: &str,
        max_xml_depth: u32,
        budget: &ResourceBudget,
    ) -> Result<Vec<OpcRelationship>, IngestError> {
        if !self.has_part(rels_path) {
            return Ok(Vec::new());
        }

        let bytes = self.read_part(rels_path, budget)?;
        let mut reader = SafeXmlReader::new(&bytes, max_xml_depth);
        let mut rels = Vec::new();

        loop {
            match reader.next_event(budget)? {
                Event::Start(ref e) | Event::Empty(ref e) => {
                    if e.local_name().as_ref() == b"Relationship" {
                        let mut id = String::new();
                        let mut rel_type = String::new();
                        let mut target = String::new();
                        let mut target_mode = None;

                        for attr in e.attributes().flatten() {
                            let val = match String::from_utf8(attr.value.to_vec()) {
                                Ok(v) => v,
                                Err(_) => continue,
                            };
                            match attr.key.local_name().as_ref() {
                                b"Id" => id = val,
                                b"Type" => rel_type = val,
                                b"Target" => target = val,
                                b"TargetMode" => target_mode = Some(val),
                                _ => {}
                            }
                        }

                        if !rel_type.is_empty() && !target.is_empty() {
                            rels.push(OpcRelationship {
                                id,
                                rel_type,
                                target,
                                target_mode,
                            });
                        }
                    }
                }
                Event::Eof => break,
                _ => {}
            }
        }

        Ok(rels)
    }

    /// Resolves target path for a relationship relative to a base part directory.
    pub fn resolve_target(base_part_path: &str, target: &str) -> String {
        resolve_opc_target(base_part_path, target)
    }
}

/// Löst ein relatives OPC-Target bezüglich eines Basispfads deterministisch auf.
pub fn resolve_opc_target(base_part_path: &str, target: &str) -> String {
    if target.starts_with('/') {
        return target.trim_start_matches('/').to_string();
    }

    let mut parts: Vec<&str> = base_part_path
        .split('/')
        .filter(|s| !s.is_empty())
        .collect();

    // Dateiname des Basispfads entfernen
    if !parts.is_empty() {
        parts.pop();
    }

    for segment in target.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                let _ = parts.pop();
            }
            seg => {
                parts.push(seg);
            }
        }
    }

    parts.join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_opc_target_cases() {
        assert_eq!(
            resolve_opc_target("ppt/presentation.xml", "slides/slide1.xml"),
            "ppt/slides/slide1.xml"
        );
        assert_eq!(
            resolve_opc_target("ppt/slides/slide1.xml", "../notesSlides/notesSlide1.xml"),
            "ppt/notesSlides/notesSlide1.xml"
        );
        assert_eq!(
            resolve_opc_target("ppt/presentation.xml", "/ppt/slides/slide2.xml"),
            "ppt/slides/slide2.xml"
        );
    }
}
