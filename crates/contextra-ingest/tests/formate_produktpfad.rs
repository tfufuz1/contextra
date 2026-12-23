//! `B-603`: Die an der Endung erkannten Formate laufen über Erkennung, Registry und
//! `sections()`, also über denselben Weg wie das Einlesen im Produkt.
#![cfg(feature = "ingest-office")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use contextra_ingest::detect::{detect, DetectHints};
use contextra_ingest::extractor::{ExtractContext, ResourceBudget};
use contextra_ingest::format::FormatId;
use contextra_ingest::limits::IngestLimits;
use contextra_ingest::registry::ExtractorRegistry;
use contextra_ingest::sections::{sections, Section};

fn einlesen(name: &str, bytes: &[u8]) -> (FormatId, Vec<Section>) {
    let hints = DetectHints {
        filename: Some(name),
        mime: None,
    };
    let format = detect(bytes, &hints).unwrap().format;
    let registry = ExtractorRegistry::with_defaults();
    let limits = IngestLimits::default();
    let policy = Default::default();
    let budget = ResourceBudget::new(limits.clone());
    let ctx = ExtractContext {
        limits: &limits,
        policy: &policy,
        budget: &budget,
        registry: &registry,
        filename: Some(name),
    };
    let ir = registry.extract(format, bytes, &ctx).unwrap();
    (format, sections(&ir))
}

#[test]
fn auszeichnungsformate_liefern_text_und_ueberschrift() {
    let faelle: [(&str, &str, FormatId); 4] = [
        (
            "a.rtf",
            r"{\rtf1\ansi Die Frist endet am Freitag.\par}",
            FormatId::Rtf,
        ),
        (
            "a.tex",
            "\\section{Fristen}\nDie Frist endet am Freitag.\n",
            FormatId::Tex,
        ),
        (
            "a.rst",
            "Fristen\n=======\n\nDie Frist endet am Freitag.\n",
            FormatId::Rst,
        ),
        (
            "a.adoc",
            "= Fristen\n\nDie Frist endet am Freitag.\n",
            FormatId::AsciiDoc,
        ),
    ];
    for (name, quelle, erwartet) in faelle {
        let (format, abschnitte) = einlesen(name, quelle.as_bytes());
        assert_eq!(format, erwartet, "{name}");
        assert_eq!(abschnitte.len(), 1, "{name}: {abschnitte:#?}");
        let text = &abschnitte[0].text;
        assert!(text.contains("Die Frist endet am Freitag."), "{name}");
        if format != FormatId::Rtf {
            assert_eq!(abschnitte[0].heading_path, ["Fristen"], "{name}");
        }
    }
}

#[test]
fn eml_traegt_dekodierte_kopfzeilen_im_text() {
    let eml = b"From: =?UTF-8?Q?J=C3=BCrgen?= <j@example.com>\r\n\
To: Berta <b@example.com>\r\n\
Cc: c@example.com\r\n\
Date: Mon, 5 Jan 2026 09:30:00 +0100\r\n\
Subject: =?ISO-8859-1?Q?Gr=FC=DFe?=\r\n\
\r\n\
Die Frist endet am Freitag.\r\n";
    let (format, abschnitte) = einlesen("a.eml", eml);
    assert_eq!(format, FormatId::Eml);
    assert_eq!(abschnitte.len(), 1, "{abschnitte:#?}");
    for zeile in [
        "From: Jürgen <j@example.com>",
        "To: Berta <b@example.com>",
        "Cc: c@example.com",
        "Date: 2026-01-05T09:30:00+01:00",
        "Subject: Grüße",
        "Die Frist endet am Freitag.",
    ] {
        assert!(
            abschnitte[0].text.contains(zeile),
            "{zeile}: {abschnitte:#?}"
        );
    }
}

#[test]
fn mbox_trennt_die_nachrichten() {
    let mbox = b"From a@example.com Mon Jan 5 09:30:00 2026\n\
From: a@example.com\n\
To: b@example.com\n\
Subject: Erste\n\
\n\
Kurz eins.\n\
\n\
From b@example.com Mon Jan 5 10:30:00 2026\n\
From: b@example.com\n\
To: a@example.com\n\
Subject: Zweite\n\
\n\
Kurz zwei.\n";
    let (format, abschnitte) = einlesen("a.mbox", mbox);
    assert_eq!(format, FormatId::Mbox);
    assert_eq!(abschnitte.len(), 2, "{abschnitte:#?}");
    assert!(abschnitte[0].text.contains("From: a@example.com"));
    assert!(abschnitte[0].text.contains("Kurz eins."));
    assert!(!abschnitte[0].text.contains("Zweite"));
    assert!(abschnitte[1].text.contains("From: b@example.com"));
    assert!(abschnitte[1].text.contains("Kurz zwei."));
}
