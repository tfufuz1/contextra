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
// ZWECK: Leichtgewichtiger TeX/LaTeX Extractor (WP M4).
// INVARIANTEN: Zero-Panic, Doku-Limitationen im Modulkopf, Kommentare entfernen, Formeln wörtlich.
// STAND: TS:2026-10-31T00:00:00Z

//! # TeX / LaTeX Extractor
//!
//! **Dokumentierte Limitationen:**
//! - Leichtgewichtiger Parser ohne TeX-Engine oder Vollparser-Makroexpansion.
//! - Pakete (`\usepackage{...}`) und Präambel-Deklarationen werden ignoriert.
//! - Kommentare (`%...`) werden entfernt, sofern nicht per `\%` maskiert.
//! - Mathematische Formeln (`$...$`, `$$...$$`, `\[...\]`) werden wörtlich als Text beibehalten.
//! - Unbekannte Befehle mit Argumenten (`\command{text}`) behalten den Argumenttext `text`.

use crate::format::FormatId;
use crate::ir::{BlockKind, DocumentIr, Locator, Table};

/// Extrahiert TeX/LaTeX-Dokumente.
pub fn parse_tex(text: &str) -> DocumentIr {
    let mut ir = DocumentIr::new(FormatId::Tex);

    // 1. Kommentare entfernen
    let stripped_text = strip_tex_comments(text);

    let lines: Vec<&str> = stripped_text.lines().collect();
    let mut idx = 0usize;
    let mut in_itemize = false;
    let mut in_enumerate = false;

    while idx < lines.len() {
        let line = lines.get(idx).copied().unwrap_or("").trim();

        if line.is_empty() {
            idx = idx.saturating_add(1);
            continue;
        }

        // 2. Umgebungen: itemize / enumerate / tabular. Text dahinter bleibt erhalten.
        let mut line = line;
        loop {
            if let Some(after) = line.strip_prefix("\\begin{itemize}") {
                in_itemize = true;
                line = after.trim_start();
            } else if let Some(after) = line.strip_prefix("\\end{itemize}") {
                in_itemize = false;
                line = after.trim_start();
            } else if let Some(after) = line.strip_prefix("\\begin{enumerate}") {
                in_enumerate = true;
                line = after.trim_start();
            } else if let Some(after) = line.strip_prefix("\\end{enumerate}") {
                in_enumerate = false;
                line = after.trim_start();
            } else {
                break;
            }
        }
        if line.is_empty() {
            idx = idx.saturating_add(1);
            continue;
        }

        if let Some(after) = line.strip_prefix("\\begin{tabular}") {
            let (table_opt, next_idx, trailing) = parse_tex_tabular(&lines, idx, after);
            if let Some(t) = table_opt {
                ir.push(BlockKind::Table(t), Locator::default());
            }
            let trailing = clean_tex_line(trailing);
            if !trailing.is_empty() {
                ir.push(BlockKind::Paragraph { text: trailing }, Locator::default());
            }
            idx = next_idx;
            continue;
        }

        // 3. List Item
        if let Some(rest) = line.strip_prefix("\\item") {
            let item_text = clean_tex_line(rest);
            if !item_text.is_empty() {
                ir.push(
                    BlockKind::ListItem {
                        depth: 0,
                        ordered: in_enumerate && !in_itemize,
                        text: item_text,
                    },
                    Locator::default(),
                );
            }
            idx = idx.saturating_add(1);
            continue;
        }

        // 4. Structure Headings (\chapter, \section, \subsection, \subsubsection)
        let mut rest = line;
        if let Some((level, title, after)) = parse_tex_heading(line) {
            if ir.meta.title.is_none() && level <= 2 {
                ir.meta.title = Some(title.clone());
            }
            ir.push(
                BlockKind::Heading { level, text: title },
                Locator::default(),
            );
            // Text hinter der Überschrift in derselben Zeile bleibt erhalten.
            rest = after;
        }

        // 5. Clean line and produce paragraph
        let cleaned = clean_tex_line(rest);
        if !cleaned.is_empty() {
            ir.push(BlockKind::Paragraph { text: cleaned }, Locator::default());
        }

        idx = idx.saturating_add(1);
    }

    ir
}

fn strip_tex_comments(input: &str) -> String {
    /// Umgebungen, in denen `%` ein gewöhnliches Zeichen ist.
    const LITERAL: &[&str] = &["verbatim", "lstlisting", "minted"];

    let mut clean = String::with_capacity(input.len());
    let mut literal = false;
    for line in input.lines() {
        if LITERAL.iter().any(|env| {
            line.trim_start()
                .strip_prefix("\\begin{")
                .and_then(|rest| rest.strip_prefix(env))
                .is_some_and(|rest| rest.starts_with('}'))
        }) {
            literal = true;
        }
        if literal {
            literal = !LITERAL
                .iter()
                .any(|env| line.contains(&format!("\\end{{{env}}}")));
            clean.push_str(line);
            clean.push('\n');
            continue;
        }
        let mut escaped = false;
        for c in line.chars() {
            if c == '\\' {
                escaped = !escaped;
            } else {
                if c == '%' && !escaped {
                    break;
                }
                escaped = false;
            }
            clean.push(c);
        }
        clean.push('\n');
    }
    clean
}

fn parse_tex_heading(line: &str) -> Option<(u8, String, &str)> {
    let commands = [
        ("\\chapter*{", 1u8),
        ("\\chapter{", 1u8),
        ("\\section*{", 2u8),
        ("\\section{", 2u8),
        ("\\subsection*{", 3u8),
        ("\\subsection{", 3u8),
        ("\\subsubsection*{", 4u8),
        ("\\subsubsection{", 4u8),
    ];

    for (cmd, level) in commands {
        if let Some(rest) = line.strip_prefix(cmd) {
            let mut depth = 0usize;
            let end = rest.char_indices().find_map(|(i, c)| match c {
                '{' => {
                    depth = depth.saturating_add(1);
                    None
                }
                '}' if depth == 0 => Some(i),
                '}' => {
                    depth = depth.saturating_sub(1);
                    None
                }
                _ => None,
            })?;
            let (title, after) = rest.split_at(end);
            let after = after.strip_prefix('}').unwrap_or(after);
            return Some((level, clean_tex_line(title), after));
        }
    }
    None
}

/// Akzentbefehle (`\"u`, `\'{e}`) als Zeichen.
fn accented(accent: char, base: char) -> Option<char> {
    let (bases, composed) = match accent {
        '"' => ("aouAOUei", "äöüÄÖÜëï"),
        '\'' => ("aeiouAEIOU", "áéíóúÁÉÍÓÚ"),
        '`' => ("aeiouAEIOU", "àèìòùÀÈÌÒÙ"),
        '^' => ("aeiouAEIOU", "âêîôûÂÊÎÔÛ"),
        _ => return None,
    };
    bases
        .chars()
        .zip(composed.chars())
        .find_map(|(b, c)| (b == base).then_some(c))
}

/// Entfernt Befehle in **einem** Durchlauf; Argumente unbekannter Befehle bleiben Text.
fn clean_tex_line(input: &str) -> String {
    // Befehle, deren Argument kein Text ist.
    const DROPPED: &[&str] = &["documentclass", "usepackage", "label", "cite", "ref"];

    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        let mut cmd = String::new();
        while let Some(&nc) = chars.peek() {
            if !nc.is_ascii_alphabetic() {
                break;
            }
            cmd.push(nc);
            chars.next();
        }

        if cmd.is_empty() {
            let Some(&symbol) = chars.peek() else {
                continue;
            };
            let mut ahead = chars.clone();
            ahead.next();
            let braced = ahead.peek() == Some(&'{');
            if braced {
                ahead.next();
            }
            let composed = ahead.next().and_then(|base| accented(symbol, base));
            if let Some(composed) = composed {
                if !braced || ahead.next() == Some('}') {
                    out.push(composed);
                    chars = ahead;
                }
            }
            // Sonst bleibt das Symbol selbst stehen (`\%`, `\[`, `\&`).
            continue;
        }

        if cmd == "ss" {
            out.push('ß');
            // TeX verbraucht ein Leerzeichen oder `{}` nach dem Befehl.
            if chars.next_if_eq(&' ').is_none() && chars.next_if_eq(&'{').is_some() {
                chars.next_if_eq(&'}');
            }
            continue;
        }
        if matches!(cmd.as_str(), "begin" | "end") {
            let mut ahead = chars.clone();
            if ahead.next_if_eq(&'{').is_some()
                && ahead
                    .by_ref()
                    .take_while(|&c| c != '}')
                    .eq("document".chars())
            {
                chars = ahead;
                continue;
            }
        }
        if chars.next_if_eq(&'{').is_some() {
            let inner = chars.by_ref().take_while(|&c| c != '}');
            if DROPPED.contains(&cmd.as_str()) {
                inner.for_each(drop);
            } else {
                out.extend(inner);
            }
        }
    }

    out.trim().to_string()
}

/// Tabelle ab Zeile `start_idx`; `head` folgt dort auf `\begin{tabular}`. Liefert auch den
/// Text hinter `\end{tabular}`.
fn parse_tex_tabular<'a>(
    lines: &[&'a str],
    start_idx: usize,
    head: &'a str,
) -> (Option<Table>, usize, &'a str) {
    let mut rows = Vec::new();
    let mut curr = start_idx;
    let mut line = skip_column_spec(head);
    let trailing = loop {
        let (content, end) = match line.split_once("\\end{tabular}") {
            Some((content, after)) => (content, Some(after)),
            None => (line, None),
        };
        for row in content.split("\\\\") {
            let cells: Vec<String> = row.split('&').map(clean_tex_line).collect();
            if !cells.iter().all(|c| c.is_empty()) {
                rows.push(cells);
            }
        }
        curr = curr.saturating_add(1);
        if let Some(after) = end {
            break after;
        }
        match lines.get(curr) {
            Some(next) => line = next.trim(),
            None => break "",
        }
    };

    let table = (!rows.is_empty()).then_some(Table {
        caption: None,
        header_rows: 1,
        rows,
        origin: (0, 0),
    });
    (table, curr, trailing)
}

/// Überspringt `[Position]{Spalten}` hinter `\begin{tabular}`.
fn skip_column_spec(head: &str) -> &str {
    let mut rest = head.trim_start();
    if rest.starts_with('[') {
        rest = rest.split_once(']').map_or("", |(_, after)| after);
    }
    let Some(spec) = rest.strip_prefix('{') else {
        return rest;
    };
    let mut depth = 0usize;
    for (at, c) in spec.char_indices() {
        match c {
            '{' => depth = depth.saturating_add(1),
            '}' if depth == 0 => return spec.get(at.saturating_add(1)..).unwrap_or(""),
            '}' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    ""
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_tex() {
        let tex = "% Kommentar\n\\section{Einleitung}\nHallo \\textbf{Welt}!\n\n\\[ E = mc^2 \\]\n";
        let ir = parse_tex(tex);

        assert_eq!(ir.meta.title.as_deref(), Some("Einleitung"));
        assert!(ir
            .blocks
            .iter()
            .any(|b| matches!(b.kind, BlockKind::Heading { level: 2, .. })));
        assert!(ir
            .blocks
            .iter()
            .any(|b| matches!(b.kind, BlockKind::Paragraph { ref text } if text.contains("Welt"))));
        assert!(ir.blocks.iter().any(
            |b| matches!(b.kind, BlockKind::Paragraph { ref text } if text.contains("E = mc^2"))
        ));
    }
}
