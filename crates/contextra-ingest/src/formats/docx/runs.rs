//! Welcher Text eines WordprocessingML-Teils zum Dokument gehört.
//!
//! Hauptteil, Fußnoten, Kommentare und Kopfzeilen nutzen dieselbe Regel: Text steht nur in
//! `t` und `delText`; Gelöschtes und Ausgeblendetes folgt der [`ExtractPolicy`].

use crate::limits::ExtractPolicy;
use crate::safe::xml::attribute;
use quick_xml::events::BytesStart;

/// Verbleib eines Textstücks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Fate {
    Keep,
    /// Wegen `w:vanish` ausgelassen; der Aufrufer meldet das.
    Hidden,
    /// Gelöscht oder kein Dokumenttext.
    Drop,
}

/// Zustand beim Durchlaufen eines Teils. Jedes `Start` und `End` muss durchgereicht werden.
#[derive(Debug, Default)]
pub(super) struct RunFilter {
    /// Offene Elemente eines ausgelassenen Zweigs.
    skipped: u32,
    /// Je offenem `AlternateContent`: ob schon ein `Choice` gelesen wurde.
    alternates: Vec<bool>,
    /// Offene `del`/`moveFrom`; sie können verschachtelt sein.
    deleted: u32,
    /// Je offenem Lauf: ausgeblendet. Ein Textfeld im Lauf erbt das.
    runs: Vec<bool>,
    in_text: bool,
    in_deleted_text: bool,
}

impl RunFilter {
    /// `false`: Das Element liegt in einem ausgelassenen Zweig und ist zu übergehen.
    pub(super) fn start(&mut self, element: &BytesStart<'_>) -> bool {
        if self.skipped > 0 {
            self.skipped = self.skipped.saturating_add(1);
            return false;
        }
        match element.local_name().as_ref() {
            b"AlternateContent" => self.alternates.push(false),
            // Von den Zweigen zählt nur der erste `Choice`, sonst stünde der Text doppelt da.
            b"Choice" => {
                if let Some(chosen) = self.alternates.last_mut() {
                    if std::mem::replace(chosen, true) {
                        self.skipped = 1;
                        return false;
                    }
                }
            }
            b"Fallback" if self.alternates.last() == Some(&true) => {
                self.skipped = 1;
                return false;
            }
            // `pPrChange`, `rPrChange` usw. halten die früheren, nicht mehr gültigen Angaben.
            name if name.ends_with(b"Change") => {
                self.skipped = 1;
                return false;
            }
            b"del" | b"moveFrom" => self.deleted = self.deleted.saturating_add(1),
            b"r" => {
                let inherited = self.hidden();
                self.runs.push(inherited);
            }
            // Außerhalb eines Laufs betrifft `vanish` nur die Absatzmarke, nicht den Text.
            b"vanish" => {
                let off = attribute(element, b"val")
                    .is_some_and(|v| matches!(v.as_str(), "0" | "false" | "off" | "none"));
                if let Some(hidden) = self.runs.last_mut() {
                    *hidden = !off;
                }
            }
            b"t" => self.in_text = true,
            b"delText" => self.in_deleted_text = true,
            _ => {}
        }
        true
    }

    /// `false` wie bei [`RunFilter::start`].
    pub(super) fn end(&mut self, name: &[u8]) -> bool {
        if self.skipped > 0 {
            self.skipped = self.skipped.saturating_sub(1);
            return false;
        }
        match name {
            b"AlternateContent" => {
                self.alternates.pop();
            }
            b"del" | b"moveFrom" => self.deleted = self.deleted.saturating_sub(1),
            b"r" => {
                self.runs.pop();
            }
            b"t" => self.in_text = false,
            b"delText" => self.in_deleted_text = false,
            _ => {}
        }
        true
    }

    /// Ob gerade ein Lauf offen ist; `tab` und `br` sind nur dort Zeichen.
    pub(super) fn in_run(&self) -> bool {
        !self.runs.is_empty()
    }

    fn hidden(&self) -> bool {
        self.runs.last().copied().unwrap_or(false)
    }

    /// Verbleib eines Textereignisses.
    pub(super) fn text(&self, policy: &ExtractPolicy) -> Fate {
        if self.skipped > 0 || !(self.in_text || self.in_deleted_text) {
            return Fate::Drop;
        }
        self.mark(policy)
    }

    /// Verbleib eines Zeichens, das ein Element darstellt (Tabulator, Umbruch, Bildunterschrift).
    pub(super) fn mark(&self, policy: &ExtractPolicy) -> Fate {
        let deleted = self.deleted > 0 || self.in_deleted_text;
        if deleted && !policy.include_tracked_deletions {
            Fate::Drop
        } else if self.hidden() && !policy.include_hidden {
            Fate::Hidden
        } else {
            Fate::Keep
        }
    }
}
