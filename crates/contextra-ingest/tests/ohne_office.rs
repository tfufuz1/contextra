//! `B-601`: Ohne `ingest-office` bleiben Text und Markdown, alle anderen Formate sind ein
//! typisierter Fehler.
#![cfg(not(any(
    feature = "ingest-office",
    feature = "fmt-docx",
    feature = "fmt-pdf",
    feature = "fmt-email"
)))]
#![allow(clippy::unwrap_used)]

use contextra_ingest::error::IngestError;
use contextra_ingest::extractor::{ExtractContext, ResourceBudget};
use contextra_ingest::format::FormatId;
use contextra_ingest::limits::IngestLimits;
use contextra_ingest::registry::ExtractorRegistry;

#[test]
fn abgewaehlte_formate_sind_ein_typisierter_fehler() {
    let registry = ExtractorRegistry::with_defaults();
    let limits = IngestLimits::default();
    let policy = Default::default();
    let budget = ResourceBudget::new(limits.clone());
    let ctx = ExtractContext {
        limits: &limits,
        policy: &policy,
        budget: &budget,
        registry: &registry,
        filename: None,
    };

    for format in [FormatId::Txt, FormatId::Markdown] {
        assert!(registry.extract(format, b"Hallo", &ctx).is_ok());
    }
    for format in [
        FormatId::Pdf,
        FormatId::Docx,
        FormatId::Rtf,
        FormatId::Tex,
        FormatId::Eml,
        FormatId::Mbox,
    ] {
        let err = registry.extract(format, b"Hallo", &ctx).unwrap_err();
        assert!(
            matches!(&err, IngestError::UnsupportedFormat { reason, .. }
                if reason.contains("ingest-office")),
            "{err:?}"
        );
    }
}
