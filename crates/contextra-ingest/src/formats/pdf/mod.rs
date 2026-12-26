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

mod fonts;
mod stream_end;
pub mod text_processing;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::panic::{catch_unwind, AssertUnwindSafe};

use fonts::FontAudit;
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

        // `lopdf` übergeht Seitenbaum-Zweige, die es nicht lesen kann.
        let declared = declared_page_count(&doc);
        if declared > total_pages {
            return Err(IngestError::Corrupt {
                format: Some(format),
                detail: format!("Seitenbaum nennt {declared} Seiten, lesbar sind {total_pages}"),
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
        let mut font_audit = FontAudit::default();

        for (&page_num, &page_id) in &pages {
            let raw_text = catch_unwind(AssertUnwindSafe(|| {
                // Erst den Seiteninhalt begrenzt entpacken und verbuchen: `extract_text`
                // baut daraus Operationen, die ein Vielfaches an Speicher brauchen.
                let content = page_content(&doc, page_id, page_cap)?;
                ctx.budget
                    .charge_decompressed(u64::try_from(content.len()).unwrap_or(u64::MAX))
                    .map_err(PageError::Budget)?;
                complete_text(&doc, page_id, &content, page_cap, &mut font_audit)?;
                doc.extract_text_with_limit(&[page_num], page_cap)
                    .map_err(PageError::Pdf)
            }));
            // Eine nicht oder nur teilweise lesbare Seite ist ein Fehler: Eine Warnung
            // ließe den Aufrufer ein unvollständiges Dokument als aufgenommen führen.
            let lost = |cause: String| IngestError::Corrupt {
                format: Some(format),
                detail: format!("Seite {page_num}: {cause}"),
            };
            let raw_text = match raw_text {
                Ok(Ok(raw_text)) => raw_text,
                Ok(Err(PageError::Budget(e))) => return Err(e),
                Ok(Err(PageError::Pdf(lopdf::Error::Decompress(
                    lopdf::DecompressError::MemoryLimitExceeded { limit },
                )))) => return Err(limit_exceeded(limit)),
                Ok(Err(PageError::Pdf(e))) => return Err(lost(e.to_string())),
                Ok(Err(PageError::Lost(cause))) => return Err(lost(cause.into())),
                Err(_) => return Err(lost("lopdf Panik abgefangen".into())),
            };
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

        // 7. Wiederkehrende Kopf-/Fußzeilen analysieren
        let all_page_lines: Vec<Vec<String>> = raw_page_lines.values().cloned().collect();
        let hf_analysis = analyze_headers_footers(&all_page_lines);

        let header_norms: BTreeSet<String> = hf_analysis.detected_headers.into_iter().collect();
        let footer_norms: BTreeSet<String> = hf_analysis.detected_footers.into_iter().collect();

        // 8. Lesezeichen / Outlines extrahieren
        let headings_by_page = match outline_fault(&doc) {
            None => extract_outlines(&doc),
            Some(fault) => {
                ir.warnings.push(ExtractWarning {
                    code: WarningCode::FeatureLimited,
                    detail: format!("Inhaltsverzeichnis nicht gelesen: {fault}"),
                });
                BTreeMap::new()
            }
        };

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
/// Grenze für die Einträge aller Objektströme: Jeder wird ein eigenes Objekt im Speicher,
/// auch wenn er im Strom nur wenige Bytes belegt.
const MAX_OBJECT_STREAM_ENTRIES: usize = 500_000;

enum PageError {
    Pdf(lopdf::Error),
    Budget(IngestError),
    /// `lopdf` ließe hier Text weg, ohne einen Fehler zu melden.
    Lost(&'static str),
}

/// Entpackter Inhalt der Seite. `lopdf` überspringt nicht auflösbare `/Contents` und
/// reicht nicht dekodierbare Ströme roh weiter; beides ist hier ein Fehler.
fn page_content(
    doc: &lopdf::Document,
    page_id: lopdf::ObjectId,
    cap: usize,
) -> Result<Vec<u8>, PageError> {
    let page = doc.get_dictionary(page_id).map_err(PageError::Pdf)?;
    let Ok(contents) = page.get(b"Contents") else {
        return Ok(Vec::new());
    };
    let resolve = |object| {
        doc.dereference(object)
            .map(|(_, resolved)| resolved)
            .map_err(|_| PageError::Lost("/Contents verweist ins Leere"))
    };
    let parts = match resolve(contents)? {
        lopdf::Object::Null => return Ok(Vec::new()),
        lopdf::Object::Array(parts) => parts.iter().map(resolve).collect::<Result<_, _>>()?,
        single => vec![single],
    };
    let mut content = Vec::new();
    for part in parts {
        let stream = part
            .as_stream()
            .map_err(|_| PageError::Lost("/Contents ist kein Strom"))?;
        // Ein leeres oder unlesbares `/Filter` lässt `lopdf` leer oder roh ausgeben.
        let filtered = match stream.dict.get(b"Filter") {
            Err(_) | Ok(lopdf::Object::Null) => false,
            Ok(_) if stream.filters().is_ok_and(|filters| !filters.is_empty()) => true,
            Ok(_) => return Err(PageError::Lost("/Filter des Inhalts ist unbrauchbar")),
        };
        let remaining = cap.saturating_sub(content.len());
        if filtered {
            let plain = stream
                .decompressed_content_with_limit(remaining)
                .map_err(PageError::Pdf)?;
            if !stream_end::is_complete(stream, remaining).map_err(PageError::Pdf)? {
                return Err(PageError::Lost("komprimierter Inhalt ist abgeschnitten"));
            }
            content.extend_from_slice(&plain);
        } else if stream.content.len() <= remaining {
            content.extend_from_slice(&stream.content);
        } else {
            return Err(PageError::Budget(limit_exceeded(cap)));
        }
        content.push(b'\n');
    }
    Ok(content)
}

/// Ob `lopdf` den ganzen Text der Seite liest: Es bricht am ersten Syntaxfehler ab und
/// verwirft Textoperatoren ohne auflösbaren Font nur mit einer Protokollzeile.
fn complete_text(
    doc: &lopdf::Document,
    page_id: lopdf::ObjectId,
    content: &[u8],
    cap: usize,
    audit: &mut FontAudit,
) -> Result<(), PageError> {
    let operations = lopdf::content::Content::decode_strict(content)
        .map_err(PageError::Pdf)?
        .operations;
    let fonts = doc.get_page_fonts(page_id).map_err(PageError::Pdf)?;
    let shows_text = |operand: &lopdf::Object| match operand {
        lopdf::Object::String(bytes, _) => !bytes.is_empty(),
        lopdf::Object::Array(parts) => parts
            .iter()
            .any(|part| part.as_str().is_ok_and(|bytes| !bytes.is_empty())),
        _ => false,
    };
    let mut current: Option<&[u8]> = None;
    let mut shown = BTreeSet::new();
    for operation in &operations {
        match operation.operator.as_str() {
            "Tf" => {
                current = operation
                    .operands
                    .first()
                    .and_then(|operand| {
                        let Ok(name) = operand.as_name() else {
                            return None;
                        };
                        Some(name)
                    })
                    .filter(|&name| fonts.contains_key(name));
            }
            "Tj" | "TJ" | "'" | "\"" if operation.operands.iter().any(shows_text) => {
                let Some(name) = current else {
                    return Err(PageError::Lost("Text ohne auflösbaren Font"));
                };
                if !shown.contains(name) {
                    shown.insert(name.to_vec());
                }
            }
            _ => {}
        }
    }
    audit.check_page(doc, &fonts, &shown, cap)
}

/// `/Count` der Wurzel des Seitenbaums; 0, wenn es fehlt oder unlesbar ist.
fn declared_page_count(doc: &lopdf::Document) -> usize {
    doc.catalog()
        .and_then(|catalog| doc.get_dict_in_dict(catalog, b"Pages"))
        .and_then(|pages| pages.get_deref(b"Count", doc))
        .and_then(lopdf::Object::as_i64)
        .map_or(0, |count| usize::try_from(count).unwrap_or(0))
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

/// Grund, aus dem ein Objektstrom verworfen wurde.
enum Rejected {
    Bytes,
    Entries,
    SharedObject,
    /// `lopdf` übergeht einen solchen Strom stillschweigend: Alle seine Objekte fehlten,
    /// ohne dass der Aufrufer davon erführe.
    Unreadable(String),
}

/// Restbudget für Objektströme während eines Ladevorgangs.
struct ObjectStreamBudget {
    bytes: usize,
    entries: usize,
    rejected: Option<Rejected>,
}

thread_local! {
    // `lopdf` nimmt nur einen Funktionszeiger als Filter. Ohne sein Feature `rayon`
    // läuft der Filter auf dem ladenden Thread.
    static OBJECT_STREAMS: RefCell<ObjectStreamBudget> = const {
        RefCell::new(ObjectStreamBudget { bytes: 0, entries: 0, rejected: None })
    };
}

/// Verwirft einen Objektstrom, der eine Grenze sprengt, **bevor** `lopdf` seine Objekte
/// anlegt. Grenzen je Strom allein ließen beliebig viele Ströme zu.
///
/// Der Filter erreicht nicht jeden Weg durch `lopdf` (`D-220`).
fn bound_object_streams(
    id: (u32, u16),
    object: &mut lopdf::Object,
) -> Option<((u32, u16), lopdf::Object)> {
    if let Ok(stream) = object.as_stream() {
        if stream.dict.has_type(b"ObjStm") {
            let rejected = OBJECT_STREAMS.with_borrow_mut(|budget| {
                if budget.rejected.is_none() {
                    budget.rejected = charge_object_stream(stream, budget).err();
                }
                budget.rejected.is_some()
            });
            if rejected {
                return None;
            }
        }
    }
    Some((id, object.clone()))
}

fn charge_object_stream(
    stream: &lopdf::Stream,
    budget: &mut ObjectStreamBudget,
) -> Result<(), Rejected> {
    let unreadable = |what: &str, cause: &dyn std::fmt::Display| {
        Rejected::Unreadable(format!("{what}: {cause}"))
    };
    // Wie `lopdf`: auch ein ungefilterter Strom zählt.
    let content = stream
        .get_plain_content_with_limit(budget.bytes)
        .map_err(|e| match e {
            lopdf::Error::Decompress(lopdf::DecompressError::MemoryLimitExceeded { .. }) => {
                Rejected::Bytes
            }
            e => unreadable("Inhalt nicht dekodierbar", &e),
        })?;
    let complete = stream_end::is_complete(stream, budget.bytes)
        .map_err(|e| unreadable("Filter unlesbar", &e))?;
    if !complete {
        return Err(Rejected::Unreadable(
            "komprimierter Objektstrom ist abgeschnitten".into(),
        ));
    }
    budget.bytes = budget.bytes.saturating_sub(content.len());
    // Wie `lopdf`: ein leerer Strom hat keine Einträge.
    if content.is_empty() {
        return Ok(());
    }

    let integer = |key: &str| {
        stream
            .dict
            .get(key.as_bytes())
            .and_then(lopdf::Object::as_i64)
            .map_err(|e| unreadable(&format!("/{key} unlesbar"), &e))
    };
    let declared = integer("N")?;
    let first = usize::try_from(integer("First")?)
        .map_err(|e| unreadable("/First außerhalb des Bereichs", &e))?;
    let index = content
        .get(..first)
        .ok_or_else(|| unreadable("/First zeigt hinter das Ende", &first))?;
    let index =
        std::str::from_utf8(index).map_err(|e| unreadable("Verzeichnis ist kein Text", &e))?;
    let mut numbers = index
        .split(['\r', '\n'])
        .flat_map(|line| {
            line.split('%')
                .next()
                .unwrap_or_default()
                .split_whitespace()
        })
        .map(str::parse::<u32>);

    let mut offsets = Vec::new();
    let mut ids = BTreeSet::new();
    let mut pairs = 0_i64;
    while let (Some(id), Some(offset)) = (numbers.next(), numbers.next()) {
        budget.entries = budget.entries.checked_sub(1).ok_or(Rejected::Entries)?;
        // `lopdf` übergeht ein Paar mit unlesbarer Zahl: Das Objekt fehlte.
        let entry = |e| unreadable("Verzeichniseintrag ist keine Zahl", &e);
        ids.insert(id.map_err(entry)?);
        pairs = pairs.saturating_add(1);
        let at = usize::try_from(offset.map_err(entry)?)
            .unwrap_or(usize::MAX)
            .saturating_add(first);
        if at < content.len() {
            offsets.push(at);
        }
    }
    if declared > pairs {
        return Err(unreadable(
            "/N nennt mehr Objekte als das Verzeichnis",
            &declared,
        ));
    }

    if shares_an_object(&content, offsets) {
        return Err(Rejected::SharedObject);
    }
    // `lopdf` verwirft Einträge hinter dem Ende oder mit unlesbarem Objekt. Erst nach den
    // Grenzen und der Überlappungsprüfung ist es sicher, die Objekte anzulegen.
    let parsed = lopdf::ObjectStream::new_with_limit(stream, Some(content.len()))
        .map_err(|e| unreadable("nicht lesbar", &e))?;
    if parsed.objects.len() < ids.len() {
        return Err(unreadable(
            "Einträge ohne lesbares Objekt",
            &ids.len().saturating_sub(parsed.objects.len()),
        ));
    }
    Ok(())
}

/// Ob ein Eintrag in das Objekt eines anderen zeigt, auch in seine Mitte: `lopdf` würde
/// die Bytes je Eintrag neu anlegen (bis quadratischer Speicher).
fn shares_an_object(content: &[u8], mut offsets: Vec<usize>) -> bool {
    offsets.sort_unstable();
    let mut end = 0;
    for offset in offsets {
        // Aufsteigend und überlappungsfrei: Jedes Byte wird höchstens einmal gelesen.
        if offset < end {
            return true;
        }
        end = object_end(content, object_start(content, offset));
    }
    false
}

/// Erste Stelle ab `at`, die weder Leerraum noch Kommentar ist.
fn object_start(content: &[u8], mut at: usize) -> usize {
    let mut in_comment = false;
    while let Some(&byte) = content.get(at) {
        if in_comment {
            in_comment = !matches!(byte, b'\r' | b'\n');
        } else if byte == b'%' {
            in_comment = true;
        } else if !is_space(byte) {
            break;
        }
        at = at.saturating_add(1);
    }
    at
}

fn is_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\r' | b'\n' | 0 | 0x0C)
}

/// Stelle hinter dem Objekt, das bei `start` beginnt. Nur so genau wie für die
/// Überlappung nötig: Klammern, Zeichenketten und Kommentare zählen, Werte nicht.
fn object_end(content: &[u8], start: usize) -> usize {
    let mut at = start;
    let (mut nesting, mut parens) = (0_usize, 0_usize);
    let mut in_comment = false;
    while let Some(&byte) = content.get(at) {
        let next = content.get(at.saturating_add(1)).copied();
        let mut step = 1;
        if parens > 0 {
            match byte {
                b'\\' => step = 2,
                b'(' => parens += 1,
                b')' => parens -= 1,
                _ => {}
            }
        } else if in_comment {
            in_comment = !matches!(byte, b'\r' | b'\n');
            at = at.saturating_add(1);
            continue;
        } else {
            match byte {
                b'%' => in_comment = true,
                b'(' => parens = 1,
                b'[' => nesting += 1,
                b'<' if next == Some(b'<') => {
                    nesting += 1;
                    step = 2;
                }
                b']' => nesting = nesting.saturating_sub(1),
                b'>' if next == Some(b'>') => {
                    nesting = nesting.saturating_sub(1);
                    step = 2;
                }
                b'<' => {
                    while content.get(at).is_some_and(|&b| b != b'>') {
                        at = at.saturating_add(1);
                    }
                }
                _ if nesting == 0 => {
                    // Zahl, Name oder Schlüsselwort: bis zum nächsten Trennzeichen.
                    at = at.saturating_add(1);
                    while content
                        .get(at)
                        .is_some_and(|&b| !is_space(b) && !b"()<>[]/%".contains(&b))
                    {
                        at = at.saturating_add(1);
                    }
                    return at;
                }
                _ => {}
            }
        }
        at = at.saturating_add(step);
        if nesting == 0 && parens == 0 && !in_comment {
            return at;
        }
    }
    at
}

fn load_bounded(input: &[u8], max_decompressed: u64) -> Result<lopdf::Document, IngestError> {
    let cap = capped(max_decompressed, MAX_OBJECT_STREAM_BYTES);
    OBJECT_STREAMS.replace(ObjectStreamBudget {
        bytes: cap,
        entries: MAX_OBJECT_STREAM_ENTRIES,
        rejected: None,
    });
    let mut options = lopdf::LoadOptions::with_max_decompressed_size(cap);
    options.filter = Some(bound_object_streams);

    let loaded = catch_unwind(AssertUnwindSafe(|| {
        lopdf::Document::load_mem_with_options(input, options)
    }));
    let corrupt = |detail: String| IngestError::Corrupt {
        format: Some(FormatId::Pdf),
        detail,
    };
    let rejected = OBJECT_STREAMS.with_borrow_mut(|budget| budget.rejected.take());
    match rejected {
        Some(Rejected::Bytes) => return Err(limit_exceeded(cap)),
        Some(Rejected::Entries) => {
            let limit = MAX_OBJECT_STREAM_ENTRIES as u64;
            return Err(IngestError::LimitExceeded {
                kind: LimitKind::ObjectStreamEntries,
                limit,
                observed: limit.saturating_add(1),
            });
        }
        Some(Rejected::SharedObject) => {
            return Err(corrupt(
                "Objektstrom mit mehreren Einträgen auf dasselbe Objekt".into(),
            ));
        }
        Some(Rejected::Unreadable(cause)) => {
            return Err(corrupt(format!("Objektstrom unlesbar, {cause}")));
        }
        None => {}
    }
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

/// Höchstzahl der Knoten im Inhaltsverzeichnis und im Namensbaum der Sprungziele.
const MAX_OUTLINE_NODES: usize = 10_000;
/// Höchstzahl der Namenseinträge über alle Knoten des Namensbaums.
const MAX_DESTINATION_NAMES: usize = 100_000;
/// Höchstsumme der Titellängen: `lopdf` kopiert jeden Titel, auch mehrfach verwiesene.
const MAX_OUTLINE_TITLE_BYTES: usize = 1 << 20;

/// Warum `get_toc` auf diesem Dokument nicht laufen darf. `lopdf` erkennt dort keine
/// Zyklen: Ein `/Next` auf sich selbst läuft ohne Ende, doppelte `/Kids` wachsen
/// exponentiell. `catch_unwind` hilft gegen beides nicht.
fn outline_fault(doc: &lopdf::Document) -> Option<&'static str> {
    // Fehlt hier etwas oder ist es kein Dictionary, scheitert `get_toc` selbst an derselben
    // Stelle, bevor es irgendeinem Verweis folgt: Dann gibt es nichts abzuwenden.
    let Ok(catalog) = doc.catalog() else {
        return None;
    };
    let Ok(outlines) = doc.get_dict_in_dict(catalog, b"Outlines") else {
        return None;
    };

    let mut title_bytes = 0usize;
    let fault = walk_tree(doc, outlines, |node, children| {
        if let Ok(title) = node
            .get_deref(b"Title", doc)
            .and_then(lopdf::Object::as_str)
        {
            title_bytes = title_bytes.saturating_add(title.len());
        }
        for key in [b"First".as_slice(), b"Next"] {
            if let Ok(child) = node.get(key) {
                children.push(child);
            }
        }
        (title_bytes > MAX_OUTLINE_TITLE_BYTES).then_some("Titel zusammen zu lang")
    });
    if fault.is_some() {
        return fault;
    }

    let Ok(tree) = doc
        .get_dict_in_dict(catalog, b"Names")
        .and_then(|names| doc.get_dict_in_dict(names, b"Dests"))
    else {
        return None;
    };
    let mut names = 0usize;
    walk_tree(doc, tree, |node, children| {
        if let Ok(kids) = node
            .get_deref(b"Kids", doc)
            .and_then(lopdf::Object::as_array)
        {
            children.extend(kids);
        }
        if let Ok(pairs) = node
            .get_deref(b"Names", doc)
            .and_then(lopdf::Object::as_array)
        {
            names = names.saturating_add(pairs.len() / 2);
        }
        (names > MAX_DESTINATION_NAMES).then_some("zu viele benannte Sprungziele")
    })
}

/// Läuft die Knoten ab `root` ab. `visit` nennt je Knoten die Nachfolger oder einen Fehler.
/// Jedes Objekt darf nur einmal erreicht werden; nicht auflösbare Verweise enden auch bei
/// `lopdf` den Zweig.
fn walk_tree<'a>(
    doc: &'a lopdf::Document,
    root: &'a lopdf::Dictionary,
    mut visit: impl FnMut(&'a lopdf::Dictionary, &mut Vec<&'a lopdf::Object>) -> Option<&'static str>,
) -> Option<&'static str> {
    let mut seen = BTreeSet::new();
    let mut stack = vec![root];
    let mut children = Vec::new();
    let mut nodes = 0usize;
    while let Some(node) = stack.pop() {
        nodes += 1;
        if nodes > MAX_OUTLINE_NODES {
            return Some("zu viele Einträge");
        }
        if let Some(fault) = visit(node, &mut children) {
            return Some(fault);
        }
        for child in children.drain(..) {
            let Ok((id, lopdf::Object::Dictionary(next))) = doc.dereference(child) else {
                continue;
            };
            if id.is_some_and(|id| !seen.insert(id)) {
                return Some("Zyklus oder mehrfach verwiesener Eintrag");
            }
            stack.push(next);
        }
        if stack.len() > MAX_OUTLINE_NODES {
            return Some("zu viele Einträge");
        }
    }
    None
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
