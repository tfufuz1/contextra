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
// ZWECK: reStructuredText Extractor (WP M4).
// INVARIANTEN: Zero-Panic, Adornment-Hierarchie, Blöcke für Code, Listen, Tabellen.
// STAND: TS:2026-10-31T00:00:00Z

use crate::format::FormatId;
use crate::ir::{BlockKind, DocumentIr, ExtractWarning, Locator, Table, WarningCode};

/// Extrahiert reStructuredText (Rst) Dokumente.
#[allow(clippy::cast_possible_truncation)]
pub fn parse_rst(text: &str) -> DocumentIr {
    let mut ir = DocumentIr::new(FormatId::Rst);

    let lines: Vec<&str> = text.lines().collect();
    let mut adornment_levels: Vec<char> = Vec::new();
    let mut idx = 0usize;
    // Bis hier ist schon nach einer Tabelle ohne Datenzeile gesucht; ohne diese Marke läse
    // jede weitere Rahmenzeile denselben Block erneut (quadratisch).
    let mut tableless_until = 0usize;

    while idx < lines.len() {
        let line = lines.get(idx).copied().unwrap_or("").trim_end();

        if line.trim().is_empty() {
            idx = idx.saturating_add(1);
            continue;
        }

        let trimmed = line.trim();

        // 1. Grid Table (`+---+---+`) or Simple Table (`=== ===`)
        if idx >= tableless_until && (trimmed.starts_with("+---") || trimmed.starts_with("===")) {
            let (table_block, next_idx) = parse_rst_table(&lines, idx);
            if let Some(t) = table_block {
                ir.push(BlockKind::Table(t), Locator::default());
                idx = next_idx;
                continue;
            }
            tableless_until = next_idx;
        }

        // 2. Direktiven, Fußnoten und Kommentare
        if let Some(rest) = trimmed.strip_prefix(".. ") {
            idx = parse_rst_explicit(&mut ir, &lines, idx, rest);
            continue;
        }

        // 3. Underline Adornment Headings
        if idx.saturating_add(1) < lines.len() {
            let next_line = lines
                .get(idx.saturating_add(1))
                .copied()
                .unwrap_or("")
                .trim();
            if is_adornment_line(next_line) && next_line.chars().count() >= trimmed.chars().count()
            {
                let adorn_char = next_line.chars().next().unwrap_or('=');
                let level = match adornment_levels.iter().position(|&c| c == adorn_char) {
                    Some(pos) => (pos as u8).saturating_add(1),
                    None => {
                        adornment_levels.push(adorn_char);
                        (adornment_levels.len() as u8).min(6)
                    }
                };

                if ir.meta.title.is_none() && level == 1 {
                    ir.meta.title = Some(trimmed.to_string());
                }

                ir.push(
                    BlockKind::Heading {
                        level,
                        text: trimmed.to_string(),
                    },
                    Locator::default(),
                );
                idx = idx.saturating_add(2);
                continue;
            }
        }

        // 4. Literal Block marker `::` at end of line
        if trimmed == "::" || trimmed.ends_with(" ::") {
            let lead = trimmed.trim_end_matches(':').trim_end();
            if !lead.is_empty() {
                ir.push(
                    BlockKind::Paragraph {
                        text: lead.to_string(),
                    },
                    Locator::default(),
                );
            }
            let (code_text, next_idx) = parse_rst_indented_block(&lines, idx.saturating_add(1));
            ir.push(
                BlockKind::Code {
                    lang: None,
                    text: code_text,
                },
                Locator::default(),
            );
            idx = next_idx;
            continue;
        }

        // 5. Lists
        if let Some(item) = ["- ", "* ", "+ "]
            .iter()
            .find_map(|marker| trimmed.strip_prefix(marker))
        {
            let list_text = item.trim().to_string();
            ir.push(
                BlockKind::ListItem {
                    depth: 0,
                    ordered: false,
                    text: list_text,
                },
                Locator::default(),
            );
            idx = idx.saturating_add(1);
            continue;
        }
        if let Some(ordered_text) = strip_ordered_prefix(trimmed) {
            ir.push(
                BlockKind::ListItem {
                    depth: 0,
                    ordered: true,
                    text: ordered_text.to_string(),
                },
                Locator::default(),
            );
            idx = idx.saturating_add(1);
            continue;
        }

        // 6. Standard Paragraph
        ir.push(
            BlockKind::Paragraph {
                text: trimmed.to_string(),
            },
            Locator::default(),
        );
        idx = idx.saturating_add(1);
    }

    ir
}

/// Direktiven, deren Inhalt kein Dokumenttext ist. Alle anderen behalten ihren Text.
const TEXTLESS_DIRECTIVES: &[&str] = &[
    "class",
    "contents",
    "default-role",
    "highlight",
    "image",
    "include",
    "index",
    "meta",
    "raw",
    "role",
    "sectnum",
    "tabularcolumns",
    "title",
    "toctree",
];

/// Ein `..`-Block ab Zeile `idx`; `rest` folgt auf die Punkte. Liefert die nächste Zeile.
fn parse_rst_explicit(ir: &mut DocumentIr, lines: &[&str], idx: usize, rest: &str) -> usize {
    let first_body = idx.saturating_add(1);
    // Fußnoten und Quellenangaben sind Text, keine Kommentare.
    if rest.starts_with('[') {
        let (body, next_idx) = parse_rst_indented_block(lines, first_body);
        let text = format!("{rest}\n{body}").trim().to_string();
        ir.push(BlockKind::Paragraph { text }, Locator::default());
        return next_idx;
    }
    let Some((head, argument)) = rest.split_once("::") else {
        // Kommentar oder Sprungziel.
        return parse_rst_indented_block(lines, first_body).1;
    };
    let name = head.split_whitespace().last().unwrap_or_default();
    let argument = argument.trim();

    // Optionen (`:name: wert`) stehen ohne Leerzeile direkt unter der Direktive.
    let mut body_start = first_body;
    while lines
        .get(body_start)
        .is_some_and(|line| line.starts_with([' ', '\t']) && line.trim_start().starts_with(':'))
    {
        body_start = body_start.saturating_add(1);
    }
    let (body, next_idx) = parse_rst_indented_block(lines, body_start);
    let body = body.trim_end();

    if TEXTLESS_DIRECTIVES.contains(&name) {
        if matches!(name, "include" | "raw") {
            ir.warnings.push(ExtractWarning {
                code: WarningCode::FeatureLimited,
                detail: format!("RST-Direktive {name} nicht übernommen"),
            });
        }
    } else if matches!(name, "code" | "code-block" | "sourcecode") {
        ir.push(
            BlockKind::Code {
                lang: (!argument.is_empty()).then(|| argument.to_string()),
                text: body.to_string(),
            },
            Locator::default(),
        );
    } else {
        // Das Argument von `figure` ist ein Dateipfad, sonst Titel oder erster Satz.
        let argument = if name == "figure" { "" } else { argument };
        let text = format!("{argument}\n{body}").trim().to_string();
        if !text.is_empty() {
            ir.push(BlockKind::Quote { text }, Locator::default());
        }
    }
    next_idx
}

fn is_adornment_line(line: &str) -> bool {
    if line.len() < 3 {
        return false;
    }
    let first = match line.chars().next() {
        Some(c) => c,
        None => return false,
    };
    matches!(
        first,
        '=' | '-' | '~' | '"' | '\'' | '^' | '#' | '*' | '+' | ':'
    ) && line.chars().all(|c| c == first)
}

fn strip_ordered_prefix(s: &str) -> Option<&str> {
    if let Some(rest) = s.strip_prefix("#. ") {
        return Some(rest.trim());
    }
    let mut parts = s.splitn(2, ". ");
    if let (Some(num), Some(rest)) = (parts.next(), parts.next()) {
        if num
            .chars()
            .all(|c| c.is_ascii_digit() || c.is_ascii_alphabetic())
        {
            return Some(rest.trim());
        }
    }
    None
}

fn parse_rst_indented_block(lines: &[&str], start_idx: usize) -> (String, usize) {
    let mut block_lines = Vec::new();
    let mut curr = start_idx;

    // Leerzeilen am Anfang überspringen
    while curr < lines.len() && lines.get(curr).copied().unwrap_or("").trim().is_empty() {
        curr = curr.saturating_add(1);
    }

    while curr < lines.len() {
        let line = lines.get(curr).copied().unwrap_or("");
        if line.trim().is_empty() {
            block_lines.push("");
            curr = curr.saturating_add(1);
            continue;
        }
        if line.starts_with("  ") || line.starts_with('\t') {
            block_lines.push(line.trim());
            curr = curr.saturating_add(1);
        } else {
            break;
        }
    }

    (block_lines.join("\n"), curr)
}

fn parse_rst_table(lines: &[&str], start_idx: usize) -> (Option<Table>, usize) {
    let mut rows = Vec::new();
    let mut curr = start_idx;

    while curr < lines.len() {
        let line = lines.get(curr).copied().unwrap_or("").trim();
        if line.is_empty() {
            break;
        }
        if line.chars().all(|c| matches!(c, '+' | '-' | '=' | ' ')) {
            curr = curr.saturating_add(1);
            continue;
        }
        if line.starts_with('|') {
            let cells: Vec<String> = line
                .split('|')
                .skip(1)
                .map(|c| c.trim().to_string())
                .collect();
            if !cells.is_empty() {
                rows.push(cells);
            }
        } else {
            let cells: Vec<String> = line.split_whitespace().map(|c| c.to_string()).collect();
            if !cells.is_empty() {
                rows.push(cells);
            }
        }
        curr = curr.saturating_add(1);
    }

    if rows.is_empty() {
        (None, curr)
    } else {
        (
            Some(Table {
                caption: None,
                header_rows: 1,
                rows,
                origin: (0, 0),
            }),
            curr,
        )
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_rst_headings_and_code() {
        let rst = "Titel\n=====\n\nAbsatz.\n\nUnterüberschrift\n----------------\n\n.. code-block:: python\n\n  print('Hello')\n";
        let ir = parse_rst(rst);

        assert_eq!(ir.meta.title.as_deref(), Some("Titel"));
        assert!(ir
            .blocks
            .iter()
            .any(|b| matches!(b.kind, BlockKind::Heading { level: 1, .. })));
        assert!(ir
            .blocks
            .iter()
            .any(|b| matches!(b.kind, BlockKind::Heading { level: 2, .. })));
        assert!(ir.blocks.iter().any(|b| matches!(b.kind, BlockKind::Code { ref lang, .. } if lang.as_deref() == Some("python"))));
    }
}
