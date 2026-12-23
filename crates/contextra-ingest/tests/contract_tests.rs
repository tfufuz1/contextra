//! Integrationstest-Suite: `contract_tests.rs`
//!
//! # Zweck & Testabdeckung
//! Verifiziert das Verhalten, Zero-Panic-Invariante und deterministische Ausgabe
//! von `contextra-ingest` fuer dieses Modul/Format gemaess Spezifikation.
//!
// FILE-CONTEXT
// ZWECK: Integrationstests für Verträge, Formate, Kanonisierung & Abschnitte (WP M5).
// INVARIANTEN: All-targets / All-features Lints strikt einhalten.
// STAND: TS:2026-10-31T00:00:00Z

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic
)]

use contextra_ingest::canonical::sanitize_text;
use contextra_ingest::error::IngestError;
use contextra_ingest::extractor::{DocumentExtractor, ExtractContext};
use contextra_ingest::format::FormatId;
use contextra_ingest::ir::{
    BlockKind, Boundary, DocumentIr, Locator, MessageHeader, NoteKind, Table,
};
use contextra_ingest::limits::IngestLimits;
use contextra_ingest::registry::ExtractorRegistry;
use contextra_ingest::sections::sections;

struct MockTextExtractor;
impl DocumentExtractor for MockTextExtractor {
    fn formats(&self) -> &'static [FormatId] {
        &[FormatId::Txt, FormatId::Markdown]
    }
    fn extract(
        &self,
        format: FormatId,
        input: &[u8],
        _ctx: &ExtractContext<'_>,
    ) -> Result<DocumentIr, IngestError> {
        let text = std::str::from_utf8(input).map_err(|e| IngestError::Corrupt {
            format: Some(format),
            detail: e.to_string(),
        })?;

        let mut ir = DocumentIr::new(format);
        ir.meta.title = Some("Mock Document".into());
        ir.push(
            BlockKind::Heading {
                level: 1,
                text: "Heading Title".into(),
            },
            Locator::default(),
        );
        ir.push(
            BlockKind::Paragraph {
                text: text.to_string(),
            },
            Locator::default(),
        );
        Ok(ir)
    }
}

struct PanickingExtractor;
impl DocumentExtractor for PanickingExtractor {
    fn formats(&self) -> &'static [FormatId] {
        &[FormatId::Pdf]
    }
    fn extract(
        &self,
        _format: FormatId,
        _input: &[u8],
        _ctx: &ExtractContext<'_>,
    ) -> Result<DocumentIr, IngestError> {
        panic!("Simulated extractor panic");
    }
}

fn extract_with_registry(
    reg: &ExtractorRegistry,
    format: FormatId,
    bytes: &[u8],
) -> Result<DocumentIr, IngestError> {
    let limits = IngestLimits::default();
    let policy = contextra_ingest::limits::ExtractPolicy::default();
    let budget = contextra_ingest::extractor::ResourceBudget::new(limits.clone());
    let ctx = ExtractContext {
        limits: &limits,
        policy: &policy,
        budget: &budget,
        registry: reg,
        filename: None,
    };
    reg.extract(format, bytes, &ctx)
}

// ANCHOR[contextra-ingest:TST-0344]
// Testet die Funktionsfaehigkeit von `test_contract_1_format_id_consistency`.
#[test]
fn test_contract_1_format_id_consistency() {
    let formats = [
        FormatId::Txt,
        FormatId::Markdown,
        FormatId::Pdf,
        FormatId::Docx,
        FormatId::Xlsx,
        FormatId::Eml,
        FormatId::Json,
    ];

    for fmt in formats {
        let name = fmt.name();
        assert!(!name.is_empty());
        // Bei diesen Formaten ist der Name zugleich eine Dateiendung.
        assert_eq!(FormatId::from_extension(name), Some(fmt));
    }
}

// ANCHOR[contextra-ingest:TST-0345]
// Testet die Funktionsfaehigkeit von `test_contract_2_canonical_golden_and_slicing`.
#[test]
fn test_contract_2_canonical_golden_and_slicing() {
    let mut ir = DocumentIr::new(FormatId::Markdown);
    ir.push(
        BlockKind::Heading {
            level: 1,
            text: "Main Title".into(),
        },
        Locator::default(),
    );
    ir.push(
        BlockKind::Paragraph {
            text: "A simple paragraph.".into(),
        },
        Locator::default(),
    );
    ir.push(
        BlockKind::ListItem {
            depth: 0,
            ordered: false,
            text: "Item 1".into(),
        },
        Locator::default(),
    );
    let mut table = Table::default();
    table.caption = Some("Sample Table".into());
    table.header_rows = 1;
    table.rows = vec![
        vec!["H1".into(), "H2".into()],
        vec!["V1".into(), "V2".into()],
    ];
    table.origin = (0, 0);

    ir.push(BlockKind::Table(table), Locator::default());
    ir.push(
        BlockKind::Code {
            lang: Some("rust".into()),
            text: "fn main() {}".into(),
        },
        Locator::default(),
    );
    ir.push(
        BlockKind::Quote {
            text: "Quoted line".into(),
        },
        Locator::default(),
    );
    ir.push(
        BlockKind::Note {
            kind: NoteKind::Footnote,
            text: "Footnote text".into(),
        },
        Locator::default(),
    );
    ir.push(
        BlockKind::Boundary(Boundary::Page { number: 1 }),
        Locator::default(),
    );
    ir.push(
        BlockKind::Record {
            path: "user.name".into(),
            value: "Alice".into(),
        },
        Locator::default(),
    );
    let mut msg = MessageHeader::default();
    msg.subject = Some("Hello".into());
    msg.from = vec!["alice@example.com".into()];
    msg.to = vec!["bob@example.com".into()];
    msg.date = Some("2026-10-31".into());

    ir.push(BlockKind::Message(msg), Locator::default());
    ir.push(
        BlockKind::Raw {
            text: "Verbatim raw text".into(),
        },
        Locator::default(),
    );

    let canon = ir.canonical();
    assert_eq!(canon.block_spans.len(), 11);

    for (idx, span) in canon.block_spans.iter().enumerate() {
        let block_slice = &canon.text[span.clone()];
        assert!(!block_slice.is_empty(), "Block {} span is empty", idx);
    }

    assert_eq!(
        &canon.text[canon.block_spans[10].clone()],
        "Verbatim raw text"
    );
}

// ANCHOR[contextra-ingest:TST-0346]
// Testet die Funktionsfaehigkeit von `test_contract_3_sanitize_text_cases`.
#[test]
fn test_contract_3_sanitize_text_cases() {
    let raw = "Hello\r\nWorld\rBOM\u{FEFF} Tag\u{E0001} Bidi\u{202A} C0\u{0007}End";
    let (clean, count) = sanitize_text(raw);
    assert_eq!(clean, "Hello\nWorld\nBOM Tag Bidi C0End");
    assert!(count >= 5);
}

// ANCHOR[contextra-ingest:TST-0347]
// Testet die Funktionsfaehigkeit von `test_contract_4_extraktion_und_abschnitte_deterministisch`.
#[test]
fn test_contract_4_extraktion_und_abschnitte_deterministisch() {
    let mut reg = ExtractorRegistry::new_empty();
    reg.register(Box::new(MockTextExtractor));

    let first = extract_with_registry(&reg, FormatId::Txt, b"Line 1\nLine 2\nLine 3")
        .expect("extract should succeed");
    let second = extract_with_registry(&reg, FormatId::Txt, b"Line 1\nLine 2\nLine 3")
        .expect("extract should succeed");

    assert_eq!(first.canonical_hash(), second.canonical_hash());
    assert!(!sections(&first).is_empty());
    assert_eq!(sections(&first), sections(&second));
}

// ANCHOR[contextra-ingest:TST-0348]
// Testet die Funktionsfaehigkeit von `test_contract_5_panic_catching`.
#[test]
fn test_contract_5_panic_catching() {
    let mut reg = ExtractorRegistry::new_empty();
    reg.register(Box::new(PanickingExtractor));

    let err = extract_with_registry(&reg, FormatId::Pdf, b"dummy").unwrap_err();
    assert_eq!(
        err,
        IngestError::ParserPanic {
            format: FormatId::Pdf
        }
    );
}

// ANCHOR[contextra-ingest:TST-0349]
// Testet die Funktionsfaehigkeit von `test_contract_6_error_mapping`.
#[test]
fn test_contract_6_error_mapping() {
    let limit_err = IngestError::LimitExceeded {
        kind: contextra_ingest::error::LimitKind::DocumentBytes,
        limit: 100,
        observed: 200,
    };
    assert!(limit_err
        .to_string()
        .contains("Ressourcenlimit überschritten"));
}

// ANCHOR[contextra-ingest:TST-0351]
// Testet die Funktionsfaehigkeit von `test_contract_8_stubs_return_unsupported_and_fuzz_support_panics_free`.
#[test]
fn test_contract_8_stubs_return_unsupported_and_fuzz_support_panics_free() {
    let reg = ExtractorRegistry::with_defaults();
    let limits = IngestLimits::default();
    let policy = contextra_ingest::limits::ExtractPolicy::default();
    let budget = contextra_ingest::extractor::ResourceBudget::new(limits.clone());
    let ctx = ExtractContext {
        limits: &limits,
        policy: &policy,
        budget: &budget,
        registry: &reg,
        filename: None,
    };

    // PPTX ist vor 1.0 entfernt (PLAN §2): immer typisiert abgelehnt.
    let err = reg.extract(FormatId::Pptx, b"dummy", &ctx).unwrap_err();
    assert!(matches!(err, IngestError::UnsupportedFormat { .. }));

    // Fuzz support muss für beliebige Bytes panikfrei sein
    contextra_ingest::fuzz_support::run(FormatId::Txt, b"random noise 12345");
}
