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
// ZWECK: Robustes PDF-Extraktionsmodul mit lopdf (WP ING-08).
// INVARIANTEN: FILE-CONTEXT Kopf, Zero-Panic, catch_unwind Schutz, keine unsafe operations, Fail-Closed.
// LIMITATION: Unsichtbarer Text (Render-Mode 3, weiß-auf-weiß) wird mit lopdf-Textextraktion nicht unterschieden;
//             kein Anspruch auf Erkennung.
// STAND: TS:2026-10-31T00:00:00Z

pub mod text_processing;

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::panic::{catch_unwind, AssertUnwindSafe};

use lopdf::decode_text_string;

use crate::error::{IngestError, LimitKind};
use crate::extractor::{DocumentExtractor, ExtractContext};
use crate::format::FormatId;
use crate::ir::{
    BlockKind, Boundary, DocMeta, DocumentIr, ExtractWarning, Locator, NoteKind, WarningCode,
};
use text_processing::{
    analyze_headers_footers, clean_page_text, join_end_of_line_hyphens, normalize_line_digits,
    reconstruct_paragraphs,
};

/// PDF Extractor basierend auf `lopdf`.
#[derive(Debug, Default)]
pub struct PdfExtractor;

impl PdfExtractor {
    /// Erzeugt eine neue `PdfExtractor`-Instanz.
    pub fn new() -> Self {
        Self
    }
}

const FORMATS: &[FormatId] = &[FormatId::Pdf];

impl DocumentExtractor for PdfExtractor {
    fn formats(&self) -> &'static [FormatId] {
        FORMATS
    }

    fn extract(
        &self,
        format: FormatId,
        input: &[u8],
        ctx: &ExtractContext<'_>,
    ) -> Result<DocumentIr, IngestError> {
        // Die Eingabegröße prüft die Registry für alle Formate.
        // 2. Dokument laden, mit Panik-Isolierung und Dekompressionsgrenzen.
        let mut doc = load_bounded(input, ctx.limits.max_decompressed_bytes)?;

        // 3. Verschlüsselung handhaben
        if doc.is_encrypted() {
            // Versuch mit leerem Benutzerpasswort
            let decrypt_res = catch_unwind(AssertUnwindSafe(|| doc.decrypt("")));
            match decrypt_res {
                Ok(Ok(())) => {}
                _ => {
                    return Err(IngestError::Encrypted {
                        format: Some(format),
                    });
                }
            }
        }

        let mut ir = DocumentIr::new(format);

        // 4. Metadaten extrahieren
        extract_metadata(&doc, ctx, &mut ir.meta);

        // 5. Seiten-Baum abfragen & Seitenanzahl prüfen
        let pages = doc.get_pages();
        let total_pages = pages.len();
        ir.meta.page_count = Some(u32::try_from(total_pages).unwrap_or(u32::MAX));

        if u64::try_from(total_pages).unwrap_or(u64::MAX) > u64::from(ctx.limits.max_pages) {
            return Err(IngestError::LimitExceeded {
                kind: LimitKind::Pages,
                limit: u64::from(ctx.limits.max_pages),
                observed: u64::try_from(total_pages).unwrap_or(u64::MAX),
            });
        }

        if total_pages == 0 {
            return Err(IngestError::NoExtractableText { format });
        }

        // Budget für Seiten verbuchen
        ctx.budget
            .charge_pages(u64::try_from(total_pages).unwrap_or(u64::MAX))?;

        // 6. Text pro Seite extrahieren und vorverarbeiten
        let mut raw_page_lines: BTreeMap<u32, Vec<String>> = BTreeMap::new();
        let mut page_text_extracted = false;
        let page_cap = capped(ctx.limits.max_decompressed_bytes, MAX_PAGE_CONTENT_BYTES);

        for &page_num in pages.keys() {
            let page_text_res = catch_unwind(AssertUnwindSafe(|| {
                // Erst den Seiteninhalt begrenzt entpacken und verbuchen: `extract_text`
                // baut daraus Operationen, die ein Vielfaches an Speicher brauchen.
                if let Some(&page_id) = pages.get(&page_num) {
                    let content = doc
                        .get_page_content_with_limit(page_id, page_cap)
                        .map_err(PageError::Pdf)?;
                    ctx.budget
                        .charge_decompressed(u64::try_from(content.len()).unwrap_or(u64::MAX))
                        .map_err(PageError::Budget)?;
                }
                doc.extract_text_with_limit(&[page_num], page_cap)
                    .map_err(PageError::Pdf)
            }));

            match page_text_res {
                Ok(Err(PageError::Budget(e))) => return Err(e),
                Ok(Err(PageError::Pdf(lopdf::Error::Decompress(
                    lopdf::DecompressError::MemoryLimitExceeded { limit },
                )))) => return Err(limit_exceeded(limit)),
                Ok(Ok(raw_text)) => {
                    ctx.budget
                        .charge_text(u64::try_from(raw_text.len()).unwrap_or(u64::MAX))?;
                    let cleaned = clean_page_text(&raw_text);
                    let hyphen_joined = join_end_of_line_hyphens(&cleaned);

                    let lines: Vec<String> = hyphen_joined
                        .lines()
                        .map(|l| l.trim().to_string())
                        .filter(|l| !l.is_empty())
                        .collect();

                    if !lines.is_empty() {
                        page_text_extracted = true;
                    }

                    raw_page_lines.insert(page_num, lines);
                }
                _ => {
                    ir.warnings.push(ExtractWarning {
                        code: WarningCode::FeatureLimited,
                        detail: format!("Textextraktion auf Seite {page_num} fehlgeschlagen"),
                    });
                    raw_page_lines.insert(page_num, Vec::new());
                }
            }
        }

        // 7. Wiederkehrende Kopf-/Fußzeilen analysieren
        let all_page_lines: Vec<Vec<String>> = raw_page_lines.values().cloned().collect();
        let hf_analysis = analyze_headers_footers(&all_page_lines);

        let header_norms: BTreeSet<String> = hf_analysis.detected_headers.into_iter().collect();
        let footer_norms: BTreeSet<String> = hf_analysis.detected_footers.into_iter().collect();

        // 8. Lesezeichen / Outlines extrahieren
        let headings_by_page = extract_outlines(&doc);

        // Header / Footer bereits einmalig ausgegeben Tracken
        let mut emitted_headers = BTreeSet::new();
        let mut emitted_footers = BTreeSet::new();

        let has_removed = !header_norms.is_empty() || !footer_norms.is_empty();
        if has_removed && !ctx.policy.include_headers_footers {
            let removed: Vec<&str> = header_norms
                .union(&footer_norms)
                .map(String::as_str)
                .collect();
            ir.warnings.push(ExtractWarning {
                code: WarningCode::FeatureLimited,
                detail: format!(
                    "Wiederkehrende Kopf-/Fußzeilen entfernt (# = Ziffer): {}",
                    removed.join("; ")
                ),
            });
        }

        let form_pages = pages
            .values()
            .filter(|&&page_id| has_form_xobject(&doc, page_id))
            .count();
        if form_pages > 0 {
            ir.warnings.push(ExtractWarning {
                code: WarningCode::EmbeddedObjectSkipped,
                detail: format!("Form-XObjects auf {form_pages} Seiten nicht extrahiert"),
            });
        }

        // 9. Blöcke pro Seite aufbauen
        for (&page_num, lines) in &raw_page_lines {
            // Seiten-Grenzmarkierung einfügen
            ir.push(
                BlockKind::Boundary(Boundary::Page { number: page_num }),
                Locator {
                    page: Some(page_num),
                    ..Default::default()
                },
            );

            // Lesezeichen/Heading-Blöcke am Anfang der Seite platzieren
            if let Some(headings) = headings_by_page.get(&page_num) {
                for (level, title) in headings {
                    ir.push(
                        BlockKind::Heading {
                            level: *level,
                            text: title.clone(),
                        },
                        Locator {
                            page: Some(page_num),
                            ..Default::default()
                        },
                    );
                }
            }

            let mut page_filtered_lines = Vec::new();

            for (idx, line) in lines.iter().enumerate() {
                let norm = normalize_line_digits(line);
                let is_top = idx == 0;
                let is_bottom = idx + 1 == lines.len();

                let is_header = is_top && header_norms.contains(&norm);
                let is_footer = is_bottom && footer_norms.contains(&norm);

                if is_header {
                    if ctx.policy.include_headers_footers && !emitted_headers.contains(line) {
                        emitted_headers.insert(line.clone());
                        ir.push(
                            BlockKind::Note {
                                kind: NoteKind::Header,
                                text: line.clone(),
                            },
                            Locator {
                                page: Some(page_num),
                                ..Default::default()
                            },
                        );
                    }
                    continue;
                }

                if is_footer {
                    if ctx.policy.include_headers_footers && !emitted_footers.contains(line) {
                        emitted_footers.insert(line.clone());
                        ir.push(
                            BlockKind::Note {
                                kind: NoteKind::Footer,
                                text: line.clone(),
                            },
                            Locator {
                                page: Some(page_num),
                                ..Default::default()
                            },
                        );
                    }
                    continue;
                }

                page_filtered_lines.push(line.as_str());
            }

            if page_filtered_lines.is_empty() {
                ir.warnings.push(ExtractWarning {
                    code: WarningCode::FeatureLimited,
                    detail: format!("Seite {page_num} enthält keinen extrahierbaren Text"),
                });
            } else {
                let page_joined = page_filtered_lines.join("\n");
                let paragraphs = reconstruct_paragraphs(&page_joined);

                for para in paragraphs {
                    ir.push(
                        BlockKind::Paragraph { text: para },
                        Locator {
                            page: Some(page_num),
                            ..Default::default()
                        },
                    );
                }
            }
        }

        // 10. Kein extrahierbarer Text im gesamten Dokument
        let non_boundary_blocks = ir
            .blocks
            .iter()
            .any(|b| !matches!(b.kind, BlockKind::Boundary(_)));
        if !page_text_extracted || !non_boundary_blocks {
            return Err(IngestError::NoExtractableText { format });
        }

        Ok(ir)
    }
}

/// Grenze für Inhalt und Font-Ströme einer Seite. `lopdf` hält je Operation ein
/// Vielfaches der Quellbytes im Speicher.
const MAX_PAGE_CONTENT_BYTES: usize = 8 << 20;
/// Grenze für die Summe aller Objektströme: Sie werden beim Laden zu Objektbäumen.
const MAX_OBJECT_STREAM_BYTES: usize = 16 << 20;

enum PageError {
    Pdf(lopdf::Error),
    Budget(IngestError),
}

fn capped(limit: u64, cap: usize) -> usize {
    usize::try_from(limit).unwrap_or(usize::MAX).min(cap)
}

fn limit_exceeded(limit: usize) -> IngestError {
    let limit = u64::try_from(limit).unwrap_or(u64::MAX);
    IngestError::LimitExceeded {
        kind: LimitKind::DecompressedBytes,
        limit,
        observed: limit.saturating_add(1),
    }
}

/// Restbudget für Objektströme während eines Ladevorgangs.
#[derive(Clone, Copy)]
struct ObjectStreamBudget {
    remaining: usize,
    exceeded: bool,
}

thread_local! {
    // `lopdf` nimmt nur einen Funktionszeiger als Filter. Ohne sein Feature `rayon`
    // läuft der Filter auf dem ladenden Thread.
    static OBJECT_STREAMS: Cell<ObjectStreamBudget> = const {
        Cell::new(ObjectStreamBudget { remaining: 0, exceeded: false })
    };
}

/// Verwirft einen Objektstrom, der die Summengrenze sprengt, **bevor** `lopdf` seine
/// Objekte anlegt. Die Grenze je Strom allein ließe beliebig viele Ströme zu.
fn bound_object_streams(
    id: (u32, u16),
    object: &mut lopdf::Object,
) -> Option<((u32, u16), lopdf::Object)> {
    if let Ok(stream) = object.as_stream() {
        if stream.dict.has_type(b"ObjStm") {
            let mut budget = OBJECT_STREAMS.get();
            match stream.decompressed_content_with_limit(budget.remaining) {
                Ok(content) => budget.remaining = budget.remaining.saturating_sub(content.len()),
                Err(lopdf::Error::Decompress(lopdf::DecompressError::MemoryLimitExceeded {
                    ..
                })) => budget.exceeded = true,
                // Andere Dekodierfehler behandelt `lopdf` selbst.
                Err(_) => {}
            }
            OBJECT_STREAMS.set(budget);
            if budget.exceeded {
                return None;
            }
        }
    }
    Some((id, object.clone()))
}

fn load_bounded(input: &[u8], max_decompressed: u64) -> Result<lopdf::Document, IngestError> {
    let cap = capped(max_decompressed, MAX_OBJECT_STREAM_BYTES);
    OBJECT_STREAMS.set(ObjectStreamBudget {
        remaining: cap,
        exceeded: false,
    });
    let mut options = lopdf::LoadOptions::with_max_decompressed_size(cap);
    options.filter = Some(bound_object_streams);

    let loaded = catch_unwind(AssertUnwindSafe(|| {
        lopdf::Document::load_mem_with_options(input, options)
    }));
    if OBJECT_STREAMS.get().exceeded {
        return Err(limit_exceeded(cap));
    }
    let corrupt = |detail: String| IngestError::Corrupt {
        format: Some(FormatId::Pdf),
        detail,
    };
    match loaded {
        Ok(Ok(doc)) => Ok(doc),
        Ok(Err(lopdf::Error::Decompress(lopdf::DecompressError::MemoryLimitExceeded {
            limit,
        }))) => Err(limit_exceeded(limit)),
        Ok(Err(e)) => Err(corrupt(format!("lopdf Parsing-Fehler: {e}"))),
        Err(_) => Err(corrupt(
            "lopdf Panik beim Laden des Dokuments abgefangen".into(),
        )),
    }
}

/// Ob die Seite Form-XObjects führt, deren Text `extract_text` nicht liest.
/// Nicht auflösbare Verweise sind kein XObject: Die Funktion entscheidet nur über eine Warnung.
fn has_form_xobject(doc: &lopdf::Document, page_id: lopdf::ObjectId) -> bool {
    let Ok((inline, referenced)) = doc.get_page_resources(page_id) else {
        return false;
    };
    let is_form = |object: &lopdf::Object| {
        let Ok((_, resolved)) = doc.dereference(object) else {
            return false;
        };
        resolved.as_stream().is_ok_and(|stream| {
            stream
                .dict
                .get(b"Subtype")
                .and_then(lopdf::Object::as_name)
                .is_ok_and(|name| name == b"Form")
        })
    };
    let has_form = |resources: &lopdf::Dictionary| {
        let Ok(xobjects) = resources.get(b"XObject") else {
            return false;
        };
        let Ok((_, resolved)) = doc.dereference(xobjects) else {
            return false;
        };
        resolved
            .as_dict()
            .is_ok_and(|dict| dict.iter().any(|(_, object)| is_form(object)))
    };
    inline.is_some_and(has_form)
        || referenced
            .iter()
            .any(|&id| doc.get_dictionary(id).is_ok_and(has_form))
}

/// Extrahiert Metadaten aus dem `/Info`-Dictionary des PDF-Dokuments.
fn extract_metadata(doc: &lopdf::Document, ctx: &ExtractContext<'_>, meta: &mut DocMeta) {
    if let Ok(info_obj) = doc.trailer.get(b"Info") {
        if let Ok((_, lopdf::Object::Dictionary(dict))) = doc.dereference(info_obj) {
            if let Ok(title_obj) = dict.get(b"Title") {
                if let Ok(title) = decode_text_string(title_obj) {
                    meta.title = Some(title);
                }
            }

            if ctx.policy.keep_personal_metadata {
                if let Ok(author_obj) = dict.get(b"Author") {
                    if let Ok(author) = decode_text_string(author_obj) {
                        meta.authors.push(author);
                    }
                }
                if let Ok(creator_obj) = dict.get(b"Creator") {
                    if let Ok(creator) = decode_text_string(creator_obj) {
                        meta.extra.insert("Creator".into(), creator);
                    }
                }
            }
        }
    }
}

/// Extrahiert Outlines/Lesezeichen aus dem Inhaltsverzeichnis des PDF-Dokuments.
fn extract_outlines(doc: &lopdf::Document) -> BTreeMap<u32, Vec<(u8, String)>> {
    let mut map: BTreeMap<u32, Vec<(u8, String)>> = BTreeMap::new();

    let toc_res = catch_unwind(AssertUnwindSafe(|| doc.get_toc()));
    if let Ok(Ok(toc)) = toc_res {
        for entry in toc.toc {
            let page = u32::try_from(entry.page).unwrap_or(1);
            let level = u8::try_from(entry.level).unwrap_or(1).clamp(1, 6);
            map.entry(page).or_default().push((level, entry.title));
        }
    }

    map
}
