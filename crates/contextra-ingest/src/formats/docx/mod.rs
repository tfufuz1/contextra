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
// ZWECK: Word DOCX Extractor (Docx) (WP-ING-04).
// INVARIANTEN: FILE-CONTEXT Kopf, DocumentExtractor-Impl, Zero-Panic, Fail-Closed bei Beschädigungen.
// STAND: TS:2026-10-31T00:00:00Z

pub mod document;
pub mod notes;
pub mod numbering;
mod runs;
pub mod styles;

use crate::error::IngestError;
use crate::extractor::{DocumentExtractor, ExtractContext};
use crate::format::FormatId;
use crate::ir::{BlockKind, DocMeta, DocumentIr, ExtractWarning, Locator, NoteKind, WarningCode};
use crate::safe::opc::OpcPackage;
use crate::safe::xml::SafeXmlReader;
use quick_xml::events::Event;

#[derive(Debug, Default)]
pub struct DocxExtractor;

impl DocxExtractor {
    pub fn new() -> Self {
        Self
    }
}

const FORMATS: &[FormatId] = &[FormatId::Docx];

impl DocumentExtractor for DocxExtractor {
    fn formats(&self) -> &'static [FormatId] {
        FORMATS
    }

    fn extract(
        &self,
        format: FormatId,
        input: &[u8],
        ctx: &ExtractContext<'_>,
    ) -> Result<DocumentIr, IngestError> {
        let mut package = OpcPackage::open(input, ctx.budget)?;

        let mut ir = DocumentIr::new(format);

        // 1. Core Metadata
        // Unlesbare Metadaten sind kein Abbruchgrund, eine Grenzüberschreitung schon.
        if package.has_part("docProps/core.xml") {
            let meta = package
                .read_part("docProps/core.xml", ctx.budget)
                .and_then(|bytes| parse_core_properties(&bytes, ctx));
            match meta {
                Ok(meta) => ir.meta = meta,
                Err(e @ IngestError::LimitExceeded { .. }) => return Err(e),
                Err(e) => ir.warnings.push(ExtractWarning {
                    code: WarningCode::FeatureLimited,
                    detail: format!("Dokumentmetadaten nicht lesbar: {e}"),
                }),
            }
        }

        // 2. Parse Relationships
        let rels =
            package.parse_relationships("_rels/.rels", ctx.limits.max_xml_depth, ctx.budget)?;
        let mut main_part = "word/document.xml".to_string();
        for rel in rels {
            if rel.rel_type.ends_with("/officeDocument") {
                main_part = rel.target.trim_start_matches('/').to_string();
            }
        }

        let doc_rels_path = format!(
            "{}/_rels/{}.rels",
            get_parent_dir(&main_part),
            get_filename(&main_part)
        );
        let doc_rels =
            package.parse_relationships(&doc_rels_path, ctx.limits.max_xml_depth, ctx.budget)?;

        let mut styles_part = None;
        let mut numbering_part = None;
        let mut footnotes_part = None;
        let mut endnotes_part = None;
        let mut comments_part = None;
        let mut header_parts = Vec::new();
        let mut footer_parts = Vec::new();

        for rel in doc_rels {
            // Externe Ziele sind Adressen, keine Teile des Pakets.
            if rel.target_mode.as_deref() == Some("External") {
                continue;
            }
            let target = OpcPackage::resolve_target(&main_part, &rel.target);
            if rel.rel_type.ends_with("/styles") {
                styles_part = Some(target);
            } else if rel.rel_type.ends_with("/numbering") {
                numbering_part = Some(target);
            } else if rel.rel_type.ends_with("/footnotes") {
                footnotes_part = Some(target);
            } else if rel.rel_type.ends_with("/endnotes") {
                endnotes_part = Some(target);
            } else if rel.rel_type.ends_with("/comments") {
                comments_part = Some(target);
            } else if rel.rel_type.ends_with("/header") {
                header_parts.push(target);
            } else if rel.rel_type.ends_with("/footer") {
                footer_parts.push(target);
            }
        }

        // 3. Parse Styles
        let styles = match read_referenced(&mut package, styles_part.as_deref(), &mut ir, ctx)? {
            Some(bytes) => styles::StyleMap::parse(&bytes, ctx.limits.max_xml_depth, ctx.budget)?,
            None => styles::StyleMap::default(),
        };

        // 4. Parse Numbering
        let numbering =
            match read_referenced(&mut package, numbering_part.as_deref(), &mut ir, ctx)? {
                Some(bytes) => {
                    numbering::NumMap::parse(&bytes, ctx.limits.max_xml_depth, ctx.budget)?
                }
                None => numbering::NumMap::default(),
            };

        // 5. Parse Main Document
        if !package.has_part(&main_part) {
            return Err(IngestError::Corrupt {
                format: Some(format),
                detail: format!("Hauptdokument-Part {main_part} nicht im Archiv"),
            });
        }

        let main_bytes = package.read_part(&main_part, ctx.budget)?;
        let mut parse_res =
            document::parse_document_xml(&main_bytes, &styles, &numbering, &mut ir, ctx)?;

        // 6. Fußnoten und Endnoten, 7. Kommentare
        for (path, is_endnote) in [(footnotes_part, false), (endnotes_part, true)] {
            if let Some(bytes) = read_referenced(&mut package, path.as_deref(), &mut ir, ctx)? {
                let (tag, kind) = notes::note_tag(is_endnote);
                let found = notes::collect(
                    &bytes,
                    Some(tag),
                    kind,
                    ctx.limits.max_xml_depth,
                    ctx.budget,
                    ctx.policy,
                    &mut parse_res.hidden_content_skipped,
                )?;
                push_notes(&mut ir, found);
            }
        }

        if ctx.policy.include_comments {
            let path = comments_part.as_deref();
            if let Some(bytes) = read_referenced(&mut package, path, &mut ir, ctx)? {
                let found = notes::collect(
                    &bytes,
                    Some(b"comment"),
                    NoteKind::Comment,
                    ctx.limits.max_xml_depth,
                    ctx.budget,
                    ctx.policy,
                    &mut parse_res.hidden_content_skipped,
                )?;
                push_notes(&mut ir, found);
            }
        }

        // 8. Parse Headers & Footers
        // Mehrfach verwiesene Teile nur einmal lesen.
        header_parts.sort_unstable();
        header_parts.dedup();
        footer_parts.sort_unstable();
        footer_parts.dedup();
        let has_parts = !header_parts.is_empty() || !footer_parts.is_empty();
        if ctx.policy.include_headers_footers {
            for (paths, is_footer) in [(header_parts, false), (footer_parts, true)] {
                for path in paths {
                    if let Some(bytes) = read_referenced(&mut package, Some(&path), &mut ir, ctx)? {
                        let found = notes::parse_header_footer(&bytes, is_footer, ctx)?;
                        push_notes(&mut ir, found);
                    }
                }
            }
        } else if has_parts {
            ir.warnings.push(ExtractWarning {
                code: WarningCode::FeatureLimited,
                detail: "Kopf- und Fußzeilen wurden nicht extrahiert".into(),
            });
        }

        // 9. Warnings
        if parse_res.hidden_content_skipped {
            ir.warnings.push(ExtractWarning {
                code: WarningCode::HiddenContentSkipped,
                detail: "Ausgeblendeter Text (w:vanish) wurde übersprungen".into(),
            });
        }

        if parse_res.embedded_object_count > 0 {
            ir.warnings.push(ExtractWarning {
                code: WarningCode::EmbeddedObjectSkipped,
                detail: format!(
                    "{} eingebettete Objekte/Bilder übersprungen",
                    parse_res.embedded_object_count
                ),
            });
        }

        if ir.blocks.is_empty() {
            return Err(IngestError::NoExtractableText { format });
        }

        Ok(ir)
    }
}

/// Liest einen referenzierten Teil. Fehlt er, wird das gemeldet statt übergangen.
fn read_referenced(
    package: &mut OpcPackage<'_>,
    path: Option<&str>,
    ir: &mut DocumentIr,
    ctx: &ExtractContext<'_>,
) -> Result<Option<Vec<u8>>, IngestError> {
    let Some(path) = path else {
        return Ok(None);
    };
    if !package.has_part(path) {
        ir.warnings.push(ExtractWarning {
            code: WarningCode::FeatureLimited,
            detail: format!("Referenzierter Teil fehlt: {path}"),
        });
        return Ok(None);
    }
    package.read_part(path, ctx.budget).map(Some)
}

fn push_notes(ir: &mut DocumentIr, notes: impl IntoIterator<Item = notes::ExtractedNote>) {
    for note in notes {
        ir.push(
            BlockKind::Note {
                kind: note.kind,
                text: note.text,
            },
            Locator::default(),
        );
    }
}

fn parse_core_properties(bytes: &[u8], ctx: &ExtractContext<'_>) -> Result<DocMeta, IngestError> {
    let mut reader = SafeXmlReader::new(bytes, ctx.limits.max_xml_depth);
    let mut meta = DocMeta::default();

    let mut current_tag = String::new();

    loop {
        match reader.next_event(ctx.budget)? {
            Event::Start(ref e) => {
                let local = e.local_name();
                current_tag = String::from_utf8_lossy(local.as_ref()).to_string();
            }
            Event::Text(ref e) => {
                if let Ok(txt) = e.decode() {
                    let trimmed = txt.trim().to_string();
                    if !trimmed.is_empty() {
                        match current_tag.as_str() {
                            "title" => meta.title = Some(trimmed),
                            "language" => meta.language = Some(trimmed),
                            "creator" => {
                                if ctx.policy.keep_personal_metadata {
                                    meta.authors.push(trimmed);
                                }
                            }
                            "created" => meta.created = Some(trimmed),
                            "modified" => meta.modified = Some(trimmed),
                            _ => {}
                        }
                    }
                }
            }
            Event::End(_) => {
                current_tag.clear();
            }
            Event::Eof => break,
            _ => {}
        }
    }

    Ok(meta)
}

fn get_parent_dir(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(dir, _)| dir)
}

fn get_filename(path: &str) -> &str {
    path.rsplit_once('/').map_or(path, |(_, name)| name)
}
