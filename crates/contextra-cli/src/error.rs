//! Fehler der CLI mit Exit-Code, Ursache und nächstem Schritt (PS §7.1).
//!
//! Die Exit-Codes folgen `ErrorClass` (`SPEC §9.3`, `D-230`): 0 ok, 1 intern (und `Expired`),
//! 2 Eingabe oder Konfiguration, 3 nicht gefunden, 4 Konflikt, 5 überlastet, 6 degradiert,
//! 7 Integrität, unbekannter Ausgang oder nicht belegte Löschung, 8 reserviert (ungültiger
//! Löschnachweis), 9 Frist überschritten, 10 Policy-Verletzung.

use contextra::{ContextraError, ErrorClass};

/// Exit-Code bei ungültigem Löschnachweis (`SPEC §9.3`, `D-230`, `B-851`).
pub const EXIT_PROOF_INVALID: u8 = 8;
/// Exit-Code bei Policy-Verletzung (`LegalHold`, `Regulated`).
pub const EXIT_POLICY: u8 = 10;

/// Ein Fehler mit Exit-Code, Meldung, nächstem Schritt und optionaler `stdout`-Ausgabe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliError {
    exit: u8,
    message: String,
    hint: String,
    stdout: Option<String>,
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
        ErrorClass::Deadline => 9,
        // `ErrorClass` ist `non_exhaustive`: unbekannte künftige Klassen gelten als intern.
        _ => 1,
    }
}

/// Exit-Code eines Fehlers der Fassade: Policy ist fachlich eine Eingabe-Klasse, hat in der
/// CLI aber den eigenen Code 10.
pub fn exit_code_for(error: &ContextraError) -> u8 {
    if matches!(error, ContextraError::PolicyViolation(_)) {
        EXIT_POLICY
    } else {
        exit_code(error.class())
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
        ErrorClass::Deadline => {
            "Frist überschritten; Zustand prüfen und mit weniger Arbeit oder mehr Zeit wiederholen"
        }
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
            stdout: None,
        }
    }

    /// Interner Fehler (Exit 1).
    pub fn internal(message: String, hint: String) -> Self {
        Self {
            exit: exit_code(ErrorClass::Internal),
            message,
            hint,
            stdout: None,
        }
    }

    /// Befund mit festem Exit-Code (z. B. `doctor`, `wal inspect`).
    pub fn finding(exit: u8, message: String, hint: String) -> Self {
        Self {
            exit,
            message,
            hint,
            stdout: None,
        }
    }

    /// Übernimmt Klasse und Meldung der Fassade; der Exit-Code folgt `ErrorClass`.
    pub fn from_contextra(error: &ContextraError) -> Self {
        Self {
            exit: exit_code_for(error),
            message: error.to_string(),
            hint: hint(error.class()).to_string(),
            stdout: None,
        }
    }

    /// Hängt eine bereits erzeugte Ausgabe für `stdout` an den Fehler an, sodass sie vor der
    /// Fehlermeldung auf `stderr` ausgegeben wird (`B-859`).
    #[must_use]
    pub fn with_stdout(mut self, out: String) -> Self {
        self.stdout = Some(out);
        self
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

    /// Bereits erzeugte Ausgabe für `stdout`, falls vorhanden.
    pub fn stdout(&self) -> Option<&str> {
        self.stdout.as_deref()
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
            (ErrorClass::Deadline, 9),
        ];
        for (class, code) in cases {
            assert_eq!(exit_code(class), code, "{class:?}");
            // Kein Fehler sieht wie Erfolg (0) oder wie ein Nachweis-Befund (`EXIT_PROOF_INVALID`) aus.
            assert!(
                exit_code(class) != 0 && exit_code(class) != EXIT_PROOF_INVALID,
                "{class:?}"
            );
        }
        assert_eq!(EXIT_PROOF_INVALID, 8);
    }

    #[test]
    fn frist_und_policy_haben_eigene_codes() {
        let timeout = ContextraError::SandboxTimeout("x".into());
        assert_eq!(CliError::from_contextra(&timeout).exit, 9);
        let policy = ContextraError::PolicyViolation("x".into());
        assert_eq!(CliError::from_contextra(&policy).exit, EXIT_POLICY);
        assert_eq!(exit_code_for(&policy), EXIT_POLICY);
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
            ErrorClass::Deadline,
        ] {
            assert!(!hint(class).is_empty(), "{class:?}");
        }
    }

    #[test]
    fn with_stdout_bewahrt_ausgabe() {
        let base = CliError::finding(7, "rest".into(), "pruefen".into());
        assert_eq!(base.stdout(), None);
        let with_out = base.with_stdout("{\"ok\":true}".into());
        assert_eq!(with_out.stdout(), Some("{\"ok\":true}"));
        assert_eq!(with_out.exit_code(), 7);
    }
}
