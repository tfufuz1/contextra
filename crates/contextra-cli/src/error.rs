//! Fehler der CLI mit Exit-Code, Ursache und nächstem Schritt (PS §7.1).
//!
//! Die Exit-Codes folgen `ErrorClass` (CL-11): 0 ok, 1 intern (und `Expired`),
//! 2 Eingabe, 3 nicht gefunden, 4 Konflikt, 5 überlastet, 6 degradiert,
//! 7 Integrität bzw. unbekannter Ausgang.

use contextra::{ContextraError, ErrorClass};

/// Ein Fehler mit Exit-Code, Meldung und nächstem Schritt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliError {
    exit: u8,
    message: String,
    hint: String,
}

/// Exit-Code je Fehlerklasse. Bewusst ohne Platzhalter, damit neue Klassen auffallen.
pub const fn exit_code(class: ErrorClass) -> u8 {
    match class {
        ErrorClass::Input => 2,
        ErrorClass::NotFound => 3,
        ErrorClass::Conflict => 4,
        ErrorClass::Overloaded => 5,
        ErrorClass::Degraded => 6,
        ErrorClass::Integrity | ErrorClass::OutcomeUnknown => 7,
        ErrorClass::Expired | ErrorClass::Internal => 1,
        // `ErrorClass` ist `non_exhaustive`: unbekannte künftige Klassen gelten als intern.
        _ => 1,
    }
}

/// Nächster Schritt je Fehlerklasse.
const fn hint(class: ErrorClass) -> &'static str {
    match class {
        ErrorClass::Input => "Argumente und Umgebung prüfen (contextra --help)",
        ErrorClass::NotFound => "Ziel prüfen oder zuerst anlegen",
        ErrorClass::Conflict => {
            "Anderer Prozess nutzt das Datenverzeichnis; später erneut versuchen"
        }
        ErrorClass::Overloaded => "Vorübergehend ausgelastet; später erneut versuchen",
        ErrorClass::Degraded => "Eingeschränkter Betrieb: Embedder prüfen oder --embedder none",
        ErrorClass::Expired => "Snapshot oder Pin ist abgelaufen; neu öffnen",
        ErrorClass::Integrity => {
            "Datenverzeichnis ist beschädigt oder nicht vertrauenswürdig; Sicherung verwenden"
        }
        ErrorClass::OutcomeUnknown => {
            "Ausgang unklar; Zustand prüfen, bevor erneut geschrieben wird"
        }
        ErrorClass::Internal => "Fehler mit obiger Meldung melden",
        _ => "Fehler mit obiger Meldung melden",
    }
}

impl CliError {
    /// Eingabefehler (Exit 2), etwa Usage oder ungültige Konfiguration.
    pub fn input(message: String, hint: String) -> Self {
        Self {
            exit: exit_code(ErrorClass::Input),
            message,
            hint,
        }
    }

    /// Interner Fehler (Exit 1).
    pub fn internal(message: String, hint: String) -> Self {
        Self {
            exit: exit_code(ErrorClass::Internal),
            message,
            hint,
        }
    }

    /// Befund mit festem Exit-Code (z. B. `doctor`, `wal inspect`).
    pub fn finding(exit: u8, message: String, hint: String) -> Self {
        Self {
            exit,
            message,
            hint,
        }
    }

    /// Übernimmt Klasse und Meldung der Fassade; der Exit-Code folgt `ErrorClass`.
    pub fn from_contextra(error: &ContextraError) -> Self {
        let class = error.class();
        Self {
            exit: exit_code(class),
            message: error.to_string(),
            hint: hint(class).to_string(),
        }
    }

    /// Exit-Code des Prozesses.
    pub fn exit_code(&self) -> u8 {
        self.exit
    }

    /// Ursache in einfachen Worten.
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Nächster Schritt für die Anwenderin oder den Anwender.
    pub fn hint(&self) -> &str {
        &self.hint
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn exit_code_per_class() {
        let cases = [
            (ErrorClass::Input, 2),
            (ErrorClass::NotFound, 3),
            (ErrorClass::Conflict, 4),
            (ErrorClass::Overloaded, 5),
            (ErrorClass::Degraded, 6),
            (ErrorClass::Integrity, 7),
            (ErrorClass::OutcomeUnknown, 7),
            (ErrorClass::Expired, 1),
            (ErrorClass::Internal, 1),
        ];
        for (class, code) in cases {
            assert_eq!(exit_code(class), code, "{class:?}");
        }
    }

    #[test]
    fn every_class_has_a_hint() {
        for class in [
            ErrorClass::Input,
            ErrorClass::NotFound,
            ErrorClass::Conflict,
            ErrorClass::Overloaded,
            ErrorClass::Degraded,
            ErrorClass::Expired,
            ErrorClass::Integrity,
            ErrorClass::OutcomeUnknown,
            ErrorClass::Internal,
        ] {
            assert!(!hint(class).is_empty(), "{class:?}");
        }
    }
}
