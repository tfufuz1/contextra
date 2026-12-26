use super::pseudonym::{count_plaintext_ids, IdKey, WITHHELD};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Struktur für Sicherheits-Audit-Logeinträge bei Auslösung des `Escalate`-Modus.
/// Obergrenze des Puffers im Speicher; die vollständige Spur steht in der Audit-Datei
/// und im Log.
pub(crate) const MAX_RECORDS_IN_MEMORY: usize = 1024;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SecurityAuditRecord {
    pub timestamp: String,
    pub event_type: String,
    /// Beim Protokollieren ersetzt der Logger die ID durch ihr Pseudonym (`B-822`).
    pub doc_id: String,
    pub collection: String,
    pub pattern_matched: String,
    pub action_taken: String,
}

/// Separater Audit-Logger für Sicherheitsvorfälle (vollständig isoliert vom Vektor-Index).
#[derive(Clone, Debug, Default)]
pub struct SecurityAuditLogger {
    file_path: Option<PathBuf>,
    id_key: Option<Arc<IdKey>>,
    in_memory_records: Arc<Mutex<VecDeque<SecurityAuditRecord>>>,
}

impl SecurityAuditLogger {
    pub fn new(file_path: Option<PathBuf>) -> Self {
        Self {
            file_path,
            id_key: None,
            in_memory_records: Arc::new(Mutex::new(VecDeque::new())),
        }
    }

    /// Richtet den Schlüssel ein, mit dem Dokument-IDs pseudonymisiert werden; die Datei
    /// wird bei Bedarf mit Rechten 0600 angelegt. Ohne Schlüssel steht `withheld` im
    /// Protokoll.
    ///
    /// # Errors
    /// Schlüsseldatei nicht lesbar, beschädigt, für andere zugänglich, gleich der
    /// Protokolldatei oder nicht anlegbar.
    pub fn with_id_key_file(mut self, path: &Path) -> std::io::Result<Self> {
        if self.file_path.as_deref() == Some(path) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Audit-Schlüssel und Audit-Log dürfen nicht dieselbe Datei sein",
            ));
        }
        self.id_key = Some(Arc::new(IdKey::load_or_create(path)?));
        self.warn_about_plaintext_entries();
        Ok(self)
    }

    /// Pseudonym, unter dem `id` im Protokoll steht: zum Zuordnen eines Eintrags.
    pub fn pseudonym(&self, collection: &str, id: &str) -> Option<String> {
        self.id_key
            .as_ref()
            .map(|key| key.pseudonym(collection, id))
    }

    /// Ältere Einträge werden nicht umgeschrieben; der Betreiber muss davon wissen.
    fn warn_about_plaintext_entries(&self) {
        let Some(path) = &self.file_path else {
            return;
        };
        match count_plaintext_ids(path) {
            Ok(0) => {}
            Ok(entries) => tracing::warn!(
                entries,
                log = %path.display(),
                "Audit-Log enthält ältere Einträge mit Dokument-IDs im Klartext; prüfen und löschen"
            ),
            Err(err) => tracing::warn!(
                %err,
                log = %path.display(),
                "Audit-Log nicht auf Klartext-Einträge prüfbar"
            ),
        }
    }

    pub fn log_event(&self, mut record: SecurityAuditRecord) {
        // Vor jedem Ausgang: Die ID verlässt diese Funktion nur als Pseudonym.
        record.doc_id = self
            .pseudonym(&record.collection, &record.doc_id)
            .unwrap_or_else(|| WITHHELD.to_string());

        // 1. In-Memory Puffer für Tests und Auditing
        if let Ok(mut records) = self.in_memory_records.lock() {
            if records.len() >= MAX_RECORDS_IN_MEMORY {
                records.pop_front();
            }
            records.push_back(record.clone());
        }

        // 2. Tracing Log
        tracing::warn!(
            target: "security_audit",
            doc_id = %record.doc_id,
            collection = %record.collection,
            pattern = %record.pattern_matched,
            action = %record.action_taken,
            "Security Audit: Prompt injection attempt detected and escalated"
        );

        // 3. Datei-Sicherheits-Log schreiben, falls konfiguriert
        if let Some(path) = &self.file_path {
            if let Err(err) = append_line(path, &record) {
                tracing::warn!(?err, "Failed to write security audit record to file");
            }
        }
    }

    pub fn get_recorded_events(&self) -> Vec<SecurityAuditRecord> {
        self.in_memory_records
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .cloned()
            .collect()
    }
}

fn append_line(path: &std::path::Path, record: &SecurityAuditRecord) -> std::io::Result<()> {
    let json_line = serde_json::to_string(record).map_err(std::io::Error::other)?;
    let mut options = OpenOptions::new();
    options.create(true).append(true);
    // Die Einträge nennen Dokument-IDs; neu angelegt liest nur der Eigentümer.
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    writeln!(file, "{json_line}")
}

#[cfg(all(test, unix))]
#[allow(clippy::unwrap_used)]
mod rechte_tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn b822_audit_datei_ist_nur_fuer_den_eigentuemer_lesbar() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("audit.jsonl");
        let logger = SecurityAuditLogger::new(Some(path.clone()));
        logger.log_event(SecurityAuditRecord {
            timestamp: "t".into(),
            event_type: "e".into(),
            doc_id: "d".into(),
            collection: "c".into(),
            pattern_matched: "p".into(),
            action_taken: "a".into(),
        });
        let mode = std::fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o077, 0, "{mode:o}");
    }
}
