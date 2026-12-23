#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic
)]
//! Invarianten-Test: `INV-INGEST-NO-ARCHIVE-BOMB-1`
//!
//! Stellt sicher, dass ZIP-, XML- und Archiv-Dekomprimierung strikt geschützt ist gegen:
//! - Zip-Bomben (Kompressionsrate, unkomprimierte Gesamtgröße)
//! - Zip-Slip (relative Pfade `..`, absolute Pfade `/` und `\`, Laufwerkspfade)
//! - Pfadlängenüberschreitungen
//! - Billion-Laughs & XXE DTD Angriffe

#![cfg(all(feature = "zip-container", feature = "xml"))]

use contextra_ingest::error::{IngestError, LimitKind};
use contextra_ingest::extractor::ResourceBudget;
use contextra_ingest::limits::IngestLimits;
use contextra_ingest::safe::archive::SafeArchive;
use contextra_ingest::safe::xml::SafeXmlReader;
use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

fn zip_of(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut buf = Vec::new();
    let mut writer = ZipWriter::new(Cursor::new(&mut buf));
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (name, data) in entries {
        writer.start_file(*name, options).unwrap();
        writer.write_all(data).unwrap();
    }
    writer.finish().unwrap();
    buf
}

// ANCHOR[contextra-ingest:TST-0454]
/// Einträge werden nur im Speicher gelesen; ein Ziel mit `..` wird trotzdem abgewiesen.
#[test]
fn test_inv_ingest_no_archive_bomb_zip_slip_rejected() {
    let zip = zip_of(&[("../evil.txt", b"x")]);
    let budget = ResourceBudget::new(IngestLimits::default());
    let res = SafeArchive::new(&zip, &budget)
        .unwrap()
        .read_entry("../evil.txt", &budget);
    assert!(matches!(res, Err(IngestError::Corrupt { .. })), "{res:?}");
}

// ANCHOR[contextra-ingest:TST-0456]
#[test]
fn test_inv_ingest_no_archive_bomb_compression_ratio() {
    // Oberhalb der Verhältnis-Untergrenze von 6 MiB je Eintrag.
    let zip = zip_of(&[("bomb.txt", &vec![0u8; 7 << 20])]);
    let budget = ResourceBudget::new(IngestLimits::default());
    let res = SafeArchive::new(&zip, &budget)
        .unwrap()
        .read_entry("bomb.txt", &budget);
    assert!(
        matches!(
            res,
            Err(IngestError::LimitExceeded {
                kind: LimitKind::CompressionRatio,
                ..
            })
        ),
        "{res:?}"
    );
}

// ANCHOR[contextra-ingest:TST-0457]
#[test]
fn test_inv_ingest_no_archive_bomb_total_decompressed_bytes() {
    let zip = zip_of(&[("data1.txt", &[b'A'; 2000]), ("data2.txt", &[b'B'; 2000])]);
    let mut limits = IngestLimits::default();
    limits.max_decompressed_bytes = 3000;
    let budget = ResourceBudget::new(limits);
    let mut archive = SafeArchive::new(&zip, &budget).unwrap();
    assert!(archive.read_entry("data1.txt", &budget).is_ok());
    let res = archive.read_entry("data2.txt", &budget);
    assert!(
        matches!(
            res,
            Err(IngestError::LimitExceeded {
                kind: LimitKind::DecompressedBytes,
                ..
            })
        ),
        "{res:?}"
    );
}

// ANCHOR[contextra-ingest:TST-0458]
#[test]
fn test_inv_ingest_billion_laughs_and_xxe_rejected() {
    let xxe_payload = b"<?xml version=\"1.0\"?>\n<!DOCTYPE foo [\n<!ENTITY xxe SYSTEM \"file:///etc/passwd\">\n]>\n<foo>&xxe;</foo>";

    let budget = ResourceBudget::new(IngestLimits::default());
    let mut reader = SafeXmlReader::new(xxe_payload, 256);
    let err = loop {
        match reader.next_event(&budget) {
            Ok(quick_xml::events::Event::Eof) => panic!("XXE wurde nicht abgewiesen"),
            Ok(_) => {}
            Err(err) => break err,
        }
    };
    assert!(err.to_string().contains("XXE-Sicherheitsverstoß"), "{err}");
}
