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
// ZWECK: Parsing von word/document.xml für Absätze, Überschriften, Listen, Tabellen & Textboxen (WP-ING-04).
// INVARIANTEN: Zero-Panic, LimitExceeded bei Budget-Überschreitung, AlternateContent ohne Dopplung.
// STAND: TS:2026-10-31T00:00:00Z

use crate::error::IngestError;
use crate::extractor::ExtractContext;
use crate::formats::docx::numbering::NumMap;
use crate::formats::docx::styles::StyleMap;
use crate::ir::{BlockKind, DocumentIr, Locator, Table};
use crate::safe::xml::SafeXmlReader;
use quick_xml::events::Event;

/// Resultat des Parsevorgangs von document.xml.
#[derive(Debug, Clone, Default)]
pub struct DocumentParseResult {
    pub hidden_content_skipped: bool,
    pub embedded_object_count: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VMerge {
    Restart,
    Continue,
}

#[derive(Debug, Clone, Default)]
struct RawCell {
    text: String,
    grid_span: usize,
    v_merge: Option<VMerge>,
}

/// Zustand eines Absatzes; verschachtelte Absätze (Textfelder) sichern den äußeren.
#[derive(Debug, Default)]
struct ParaState {
    style_id: Option<String>,
    outline_lvl: Option<u8>,
    num_id: Option<String>,
    ilvl: Option<u8>,
    vanish: bool,
    text: String,
}

#[derive(Debug, Clone, Default)]
struct RawRow {
    is_header: bool,
    cells: Vec<RawCell>,
}

/// Parst die Hauptdokument-XML (word/document.xml).
pub fn parse_document_xml(
    bytes: &[u8],
    styles: &StyleMap,
    numbering: &NumMap,
    ir: &mut DocumentIr,
    ctx: &ExtractContext<'_>,
) -> Result<DocumentParseResult, IngestError> {
    let mut reader = SafeXmlReader::new(bytes, ctx.limits.max_xml_depth);
    let mut result = DocumentParseResult::default();

    // Stack or state tracking
    let mut ignore_instr = false;
    let mut in_del = false;
    let mut in_alternate_content = false;
    let mut choice_processed = false;
    let mut skip_branch = false;

    // Current paragraph state
    let mut in_p = false;
    let mut para = ParaState::default();
    let mut outer_paras: Vec<ParaState> = Vec::new();

    // Current run state
    let mut in_r = false;
    let mut r_vanish = false;

    // Current table state (support nesting via stack or simple state)
    let mut table_stack: Vec<Vec<RawRow>> = Vec::new();
    let mut cell_stack: Vec<RawCell> = Vec::new();

    loop {
        match reader.next_event(ctx.budget)? {
            Event::Start(ref e) | Event::Empty(ref e) => {
                let local_name = e.local_name();
                let name = local_name.as_ref();

                // 1. Alternate Content Handling: choose ONLY Choice, skip Fallback
                if name == b"AlternateContent" {
                    in_alternate_content = true;
                    choice_processed = false;
                    skip_branch = false;
                } else if name == b"Choice" && in_alternate_content {
                    skip_branch = false;
                } else if name == b"Fallback" && in_alternate_content {
                    skip_branch = choice_processed;
                }

                if skip_branch {
                    continue;
                }

                match name {
                    b"tbl" => {
                        table_stack.push(Vec::new());
                    }
                    b"tr" => {
                        if let Some(tbl) = table_stack.last_mut() {
                            tbl.push(RawRow::default());
                        }
                    }
                    b"tblHeader" => {
                        if let Some(tbl) = table_stack.last_mut() {
                            if let Some(row) = tbl.last_mut() {
                                row.is_header = true;
                            }
                        }
                    }
                    b"tc" => {
                        cell_stack.push(RawCell {
                            grid_span: 1,
                            ..Default::default()
                        });
                    }
                    b"gridSpan" => {
                        if let Some(cell) = cell_stack.last_mut() {
                            for attr in e.attributes().flatten() {
                                if attr.key.local_name().as_ref() == b"val" {
                                    if let Ok(v) = String::from_utf8(attr.value.to_vec()) {
                                        if let Ok(span) = v.parse::<usize>() {
                                            cell.grid_span = span.max(1);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    b"vMerge" => {
                        if let Some(cell) = cell_stack.last_mut() {
                            let mut vm = VMerge::Continue;
                            for attr in e.attributes().flatten() {
                                if attr.key.local_name().as_ref() == b"val" {
                                    if let Ok(v) = String::from_utf8(attr.value.to_vec()) {
                                        if v == "restart" {
                                            vm = VMerge::Restart;
                                        }
                                    }
                                }
                            }
                            cell.v_merge = Some(vm);
                        }
                    }
                    b"p" => {
                        if table_stack.is_empty() {
                            if in_p {
                                outer_paras.push(std::mem::take(&mut para));
                            }
                            in_p = true;
                            para = ParaState::default();
                        } else if let Some(cell) = cell_stack.last_mut() {
                            end_line(&mut cell.text);
                        }
                    }
                    b"pStyle" => {
                        if in_p {
                            for attr in e.attributes().flatten() {
                                if attr.key.local_name().as_ref() == b"val" {
                                    if let Ok(v) = String::from_utf8(attr.value.to_vec()) {
                                        para.style_id = Some(v);
                                    }
                                }
                            }
                        }
                    }
                    b"outlineLvl" => {
                        if in_p {
                            for attr in e.attributes().flatten() {
                                if attr.key.local_name().as_ref() == b"val" {
                                    if let Ok(v) = String::from_utf8(attr.value.to_vec()) {
                                        if let Ok(lvl) = v.parse::<u8>() {
                                            para.outline_lvl = Some(lvl);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    b"numPr" => {}
                    b"numId" => {
                        if in_p {
                            for attr in e.attributes().flatten() {
                                if attr.key.local_name().as_ref() == b"val" {
                                    if let Ok(v) = String::from_utf8(attr.value.to_vec()) {
                                        para.num_id = Some(v);
                                    }
                                }
                            }
                        }
                    }
                    b"ilvl" => {
                        if in_p {
                            for attr in e.attributes().flatten() {
                                if attr.key.local_name().as_ref() == b"val" {
                                    if let Ok(v) = String::from_utf8(attr.value.to_vec()) {
                                        if let Ok(lvl) = v.parse::<u8>() {
                                            para.ilvl = Some(lvl);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    b"r" => {
                        in_r = true;
                        r_vanish = false;
                    }
                    b"vanish" => {
                        if in_r {
                            r_vanish = true;
                        } else if in_p {
                            para.vanish = true;
                        }
                    }
                    b"instrText" => {
                        ignore_instr = true;
                    }
                    b"del" => {
                        in_del = true;
                    }
                    b"br" => {
                        let mut is_page = false;
                        for attr in e.attributes().flatten() {
                            if attr.key.local_name().as_ref() == b"type" {
                                if let Ok(v) = String::from_utf8(attr.value.to_vec()) {
                                    if v == "page" {
                                        is_page = true;
                                    }
                                }
                            }
                        }
                        if !is_page {
                            append_run_text(
                                "\n",
                                in_r && r_vanish || para.vanish,
                                in_del,
                                &mut para.text,
                                &mut cell_stack,
                                &mut result,
                                ctx,
                            )?;
                        }
                    }
                    b"tab" => {
                        append_run_text(
                            "\t",
                            in_r && r_vanish || para.vanish,
                            in_del,
                            &mut para.text,
                            &mut cell_stack,
                            &mut result,
                            ctx,
                        )?;
                    }
                    b"noBreakHyphen" => {
                        append_run_text(
                            "-",
                            in_r && r_vanish || para.vanish,
                            in_del,
                            &mut para.text,
                            &mut cell_stack,
                            &mut result,
                            ctx,
                        )?;
                    }
                    b"drawing" | b"object" => {
                        result.embedded_object_count =
                            result.embedded_object_count.saturating_add(1);
                    }
                    b"docPr" => {
                        // Image alt text caption
                        let mut descr = String::new();
                        let mut title = String::new();
                        for attr in e.attributes().flatten() {
                            let k = attr.key.local_name();
                            if k.as_ref() == b"descr" {
                                if let Ok(v) = String::from_utf8(attr.value.to_vec()) {
                                    descr = v;
                                }
                            } else if k.as_ref() == b"title" {
                                if let Ok(v) = String::from_utf8(attr.value.to_vec()) {
                                    title = v;
                                }
                            }
                        }
                        let caption_text = if !descr.trim().is_empty() {
                            descr.trim().to_string()
                        } else {
                            title.trim().to_string()
                        };
                        if !caption_text.is_empty() {
                            ir.push(
                                BlockKind::Caption { text: caption_text },
                                Locator::default(),
                            );
                        }
                    }
                    _ => {}
                }
            }
            Event::Text(ref e) => {
                if skip_branch || ignore_instr {
                    continue;
                }
                if let Ok(txt) = e.decode() {
                    append_run_text(
                        &txt,
                        in_r && r_vanish || para.vanish,
                        in_del,
                        &mut para.text,
                        &mut cell_stack,
                        &mut result,
                        ctx,
                    )?;
                }
            }
            Event::End(ref e) => {
                let local_name = e.local_name();
                let name = local_name.as_ref();

                if name == b"Choice" && in_alternate_content {
                    choice_processed = true;
                    skip_branch = true;
                } else if name == b"AlternateContent" {
                    in_alternate_content = false;
                    choice_processed = false;
                    skip_branch = false;
                }

                if skip_branch {
                    continue;
                }

                match name {
                    b"r" => {
                        in_r = false;
                        r_vanish = false;
                    }
                    b"instrText" => {
                        ignore_instr = false;
                    }
                    b"del" => {
                        in_del = false;
                    }
                    b"p" => {
                        if table_stack.is_empty() {
                            emit_paragraph(&para, styles, numbering, ir);
                            match outer_paras.pop() {
                                Some(outer) => para = outer,
                                None => {
                                    in_p = false;
                                    para = ParaState::default();
                                }
                            }
                        } else if let Some(cell) = cell_stack.last_mut() {
                            end_line(&mut cell.text);
                        }
                    }
                    b"tc" => {
                        if let Some(cell) = cell_stack.pop() {
                            if let Some(tbl) = table_stack.last_mut() {
                                if let Some(row) = tbl.last_mut() {
                                    ctx.budget.charge_cells(1)?;
                                    row.cells.push(cell);
                                }
                            }
                        }
                    }
                    b"tbl" => {
                        if let Some(raw_rows) = table_stack.pop() {
                            if table_stack.is_empty() {
                                emit_table(raw_rows, ir, ctx)?;
                            } else if let Some(parent_cell) = cell_stack.last_mut() {
                                // Nested table rendered as text into parent cell
                                for row in raw_rows {
                                    let row_txt = row
                                        .cells
                                        .iter()
                                        .map(|c| c.text.trim())
                                        .collect::<Vec<_>>()
                                        .join(" | ");
                                    if !row_txt.is_empty() {
                                        parent_cell.text.push_str(&row_txt);
                                        parent_cell.text.push('\n');
                                    }
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }

    Ok(result)
}

fn append_run_text(
    txt: &str,
    is_hidden: bool,
    is_deleted: bool,
    p_text: &mut String,
    cell_stack: &mut [RawCell],
    result: &mut DocumentParseResult,
    ctx: &ExtractContext<'_>,
) -> Result<(), IngestError> {
    if is_hidden && !ctx.policy.include_hidden {
        result.hidden_content_skipped = true;
        return Ok(());
    }

    if is_deleted && !ctx.policy.include_tracked_deletions {
        return Ok(());
    }

    ctx.budget
        .charge_text(u64::try_from(txt.len()).unwrap_or(u64::MAX))?;

    if let Some(cell) = cell_stack.last_mut() {
        cell.text.push_str(txt);
    } else {
        p_text.push_str(txt);
    }

    Ok(())
}

/// Schließt die laufende Zeile ab, damit Absätze einer Zelle nicht verschmelzen.
fn end_line(text: &mut String) {
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
}

fn emit_paragraph(para: &ParaState, styles: &StyleMap, numbering: &NumMap, ir: &mut DocumentIr) {
    let trimmed = para.text.trim();
    if trimmed.is_empty() {
        return;
    }

    // 1. Heading check
    let heading_level = para.outline_lvl.map(|l| l.saturating_add(1)).or_else(|| {
        para.style_id
            .as_deref()
            .and_then(|sid| styles.heading_level(sid))
    });

    if let Some(level) = heading_level {
        ir.push(
            BlockKind::Heading {
                level: level.clamp(1, 6),
                text: trimmed.to_string(),
            },
            Locator::default(),
        );
        return;
    }

    // 2. List check
    if let Some(nid) = para.num_id.as_deref() {
        if nid != "0" {
            let depth = para.ilvl.unwrap_or(0);
            let ordered = numbering.is_ordered(nid, depth);
            ir.push(
                BlockKind::ListItem {
                    depth,
                    ordered,
                    text: trimmed.to_string(),
                },
                Locator::default(),
            );
            return;
        }
    }

    // 3. Regular Paragraph
    ir.push(
        BlockKind::Paragraph {
            text: trimmed.to_string(),
        },
        Locator::default(),
    );
}

/// Baut die Zellmatrix. `gridSpan` und `vMerge` kommen aus der Datei: Matrixgröße und
/// kopierter Text werden verbucht, **bevor** dafür Speicher angefordert wird.
fn emit_table(
    raw_rows: Vec<RawRow>,
    ir: &mut DocumentIr,
    ctx: &ExtractContext<'_>,
) -> Result<(), IngestError> {
    if raw_rows.is_empty() {
        return Ok(());
    }

    let mut header_rows = 0u8;
    for row in &raw_rows {
        if row.is_header {
            header_rows = header_rows.saturating_add(1);
        } else {
            break;
        }
    }

    // Compute max columns
    let mut max_cols = 0usize;
    let mut raw_cells = 0u64;
    for row in &raw_rows {
        let row_span = row
            .cells
            .iter()
            .fold(0usize, |sum, c| sum.saturating_add(c.grid_span.max(1)));
        max_cols = max_cols.max(row_span);
        raw_cells = raw_cells.saturating_add(as_u64(row.cells.len()));
    }

    if max_cols == 0 {
        return Ok(());
    }

    let row_count = raw_rows.len();
    // Die belegten Zellen sind schon verbucht; hier folgt der Rest der Matrix.
    let matrix_cells = as_u64(row_count).saturating_mul(as_u64(max_cols));
    ctx.budget
        .charge_cells(matrix_cells.saturating_sub(raw_cells))?;
    let mut matrix = vec![vec![String::new(); max_cols]; row_count];
    let mut active_vmerge = vec![String::new(); max_cols];

    for (r_idx, raw_row) in raw_rows.into_iter().enumerate() {
        let mut c_idx = 0;
        for cell in raw_row.cells {
            // Find next unpopulated column or apply vMerge
            while c_idx < max_cols
                && cell.v_merge == Some(VMerge::Continue)
                && matrix
                    .get(r_idx)
                    .and_then(|r| r.get(c_idx))
                    .is_some_and(|s| !s.is_empty())
            {
                c_idx += 1;
            }

            if c_idx >= max_cols {
                break;
            }

            let span = cell.grid_span.max(1);
            let cell_text = cell.text.trim().to_string();
            // Kopien über Spalten; das Original ist beim Lesen verbucht.
            ctx.budget.charge_text(
                as_u64(span.min(max_cols).saturating_sub(1))
                    .saturating_mul(as_u64(cell_text.len())),
            )?;

            match cell.v_merge {
                Some(VMerge::Restart) => {
                    if let Some(v) = active_vmerge.get_mut(c_idx) {
                        *v = cell_text.clone();
                    }
                    for offset in 0..span {
                        if let Some(row) = matrix.get_mut(r_idx) {
                            if let Some(col) = row.get_mut(c_idx + offset) {
                                *col = cell_text.clone();
                            }
                        }
                    }
                }
                Some(VMerge::Continue) => {
                    let inherited = active_vmerge.get(c_idx).cloned().unwrap_or_default();
                    let text_to_use = if !cell_text.is_empty() {
                        cell_text
                    } else {
                        ctx.budget.charge_text(
                            as_u64(span.min(max_cols)).saturating_mul(as_u64(inherited.len())),
                        )?;
                        inherited
                    };
                    for offset in 0..span {
                        if let Some(row) = matrix.get_mut(r_idx) {
                            if let Some(col) = row.get_mut(c_idx + offset) {
                                *col = text_to_use.clone();
                            }
                        }
                    }
                }
                None => {
                    if let Some(v) = active_vmerge.get_mut(c_idx) {
                        v.clear();
                    }
                    for offset in 0..span {
                        if let Some(row) = matrix.get_mut(r_idx) {
                            if let Some(col) = row.get_mut(c_idx + offset) {
                                *col = cell_text.clone();
                            }
                        }
                    }
                }
            }

            c_idx += span;
        }
    }

    ir.push(
        BlockKind::Table(Table {
            caption: None,
            header_rows,
            rows: matrix,
            origin: (0, 0),
        }),
        Locator::default(),
    );
    Ok(())
}

fn as_u64(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}
