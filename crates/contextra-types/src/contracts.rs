//! Verträge V1–V3 für den Speicherkern (`B-103`, `D-207`, `D-209`, `D-211`).

use core::num::{NonZeroU32, NonZeroU64};
use serde::{Deserialize, Serialize};

use crate::error::{ContextraError, ErrorClass};
use crate::ids::CommitSeq;

/// Prioritätsspur für Commits (`P0` höchste Priorität bis `P3` niedrigste; `B-103`, `D-207`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
#[non_exhaustive]
pub enum CommitLane {
    /// Höchste Priorität (Steuerebene / Sicherheitsereignisse).
    P0 = 0,
    /// Hohe Priorität.
    P1 = 1,
    /// Normale Priorität.
    P2 = 2,
    /// Niedrige Priorität (Hintergrund / Bulk).
    P3 = 3,
}

impl From<CommitLane> for u8 {
    fn from(lane: CommitLane) -> Self {
        match lane {
            CommitLane::P0 => 0,
            CommitLane::P1 => 1,
            CommitLane::P2 => 2,
            CommitLane::P3 => 3,
        }
    }
}

impl TryFrom<u8> for CommitLane {
    type Error = ContextraError;

    fn try_from(raw: u8) -> Result<Self, Self::Error> {
        match raw {
            0 => Ok(Self::P0),
            1 => Ok(Self::P1),
            2 => Ok(Self::P2),
            3 => Ok(Self::P3),
            _ => Err(ContextraError::InvalidInput("invalid commit lane".into())),
        }
    }
}

/// Idempotenzschlüssel eines Schreibvorgangs (`B-103`, `D-207`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct IdempotencyKey {
    /// Eindeutige 16-Byte-Kennung des Schreibvorgangs.
    pub id: [u8; 16],
    /// Commit-Sequenz zum Zeitpunkt der Ausstellung.
    pub issued_at: CommitSeq,
}

/// Vertrauensgrad der Wanduhr (`SPEC §8.2`, `D-202`, `D-207`, `B-103`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
#[non_exhaustive]
pub enum WallTrust {
    /// Unbestätigte Wanduhr (ordnungs- und löschunwirksam).
    Untrusted = 0,
    /// Batteriegepufferte lokale Echtzeituhr (RTC).
    Rtc = 1,
    /// Synchronisierte Systemzeit (z. B. NTS/PTP).
    Synced = 2,
}

impl From<WallTrust> for u8 {
    fn from(trust: WallTrust) -> Self {
        match trust {
            WallTrust::Untrusted => 0,
            WallTrust::Rtc => 1,
            WallTrust::Synced => 2,
        }
    }
}

impl TryFrom<u8> for WallTrust {
    type Error = ContextraError;

    fn try_from(raw: u8) -> Result<Self, Self::Error> {
        match raw {
            0 => Ok(Self::Untrusted),
            1 => Ok(Self::Rtc),
            2 => Ok(Self::Synced),
            _ => Err(ContextraError::InvalidInput("invalid wall trust".into())),
        }
    }
}

/// Fusionsmodus der hybriden Suche (`WS-8`, `D-208`, `D-211`).
///
/// In Release 1.0 liefert `ConvexCombination` in der Engine den Fehler „nicht unterstützt“.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum FusionMode {
    /// Gewichtete Reciprocal Rank Fusion (`RRF_K = 60`).
    #[default]
    WeightedRrf,
    /// Konvexe Kombination normalisierter Rohscores (1.1-Anker).
    ConvexCombination,
}

/// Kanonische C-ABI-Statuscodes (`WS-8`, `D-190`, `D-204`, `B-48`).
///
/// Zahlenwerte stammen aus der v9.0-Audit-Spezifikation (§371–375) und `D-190`/`D-204`;
/// bestehende Nummern dürfen nie umnummeriert werden.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
#[non_exhaustive]
pub enum FfiStatusCode {
    /// Aufruf erfolgreich abgeschlossen.
    CTX_OK = 0,
    /// Aufruf im degradierten Betrieb abgeschlossen.
    CTX_DEGRADED = 1,
    /// Frist abgelaufen oder Snapshot/Pin verfallen.
    CTX_DEADLINE = 2,
    /// Aufruf regulär abgewiesen.
    CTX_REJECTED = 3,
    /// Ungültige Eingabe oder Argumentfehler.
    CTX_ERR_INPUT = 10,
    /// Ungültige Konfiguration.
    CTX_ERR_CONFIG = 11,
    /// I/O-Fehler oder unbekannter Ausgang eines Schreibvorgangs.
    CTX_ERR_IO = 12,
    /// Integritäts- oder Korruptionsfehler.
    CTX_ERR_CORRUPT = 13,
    /// Kapazitäts- oder Budgetgrenze erreicht.
    CTX_ERR_CAPACITY = 14,
    /// Reserve für distinkte P0-Ereignisse erschöpft (`INV-ROB-2`/`INV-ROB-9`).
    CTX_ERR_P0_OVERFLOW = 15,
    /// Richtlinienverstoß.
    CTX_ERR_POLICY = 16,
    /// Handle ist nach einem Fehler vergiftet.
    CTX_ERR_POISONED = 17,
    /// Abgefangener Panic an der `extern "C"`-Grenze (`D-204`).
    CTX_ERR_PANIC = 18,
    /// Interner Fehler ohne spezifischere Klasse.
    CTX_ERR_INTERNAL = 19,
    /// Ziel existiert nicht (oder wurde gelöscht).
    CTX_ERR_NOT_FOUND = 20,
    /// Gleichzeitiger Zugriff oder Versionskonflikt.
    CTX_ERR_CONFLICT = 21,
    /// Vorübergehend ausgelastet oder aktive Aufrufe bei `ctx_close` (`D-190`).
    CTX_ERR_BUSY = 22,
}

impl From<FfiStatusCode> for i32 {
    fn from(code: FfiStatusCode) -> Self {
        code as i32
    }
}

impl TryFrom<i32> for FfiStatusCode {
    type Error = ContextraError;

    fn try_from(raw: i32) -> Result<Self, Self::Error> {
        match raw {
            0 => Ok(Self::CTX_OK),
            1 => Ok(Self::CTX_DEGRADED),
            2 => Ok(Self::CTX_DEADLINE),
            3 => Ok(Self::CTX_REJECTED),
            10 => Ok(Self::CTX_ERR_INPUT),
            11 => Ok(Self::CTX_ERR_CONFIG),
            12 => Ok(Self::CTX_ERR_IO),
            13 => Ok(Self::CTX_ERR_CORRUPT),
            14 => Ok(Self::CTX_ERR_CAPACITY),
            15 => Ok(Self::CTX_ERR_P0_OVERFLOW),
            16 => Ok(Self::CTX_ERR_POLICY),
            17 => Ok(Self::CTX_ERR_POISONED),
            18 => Ok(Self::CTX_ERR_PANIC),
            19 => Ok(Self::CTX_ERR_INTERNAL),
            20 => Ok(Self::CTX_ERR_NOT_FOUND),
            21 => Ok(Self::CTX_ERR_CONFLICT),
            22 => Ok(Self::CTX_ERR_BUSY),
            _ => Err(ContextraError::InvalidInput(
                "invalid ffi status code".into(),
            )),
        }
    }
}

impl From<ErrorClass> for FfiStatusCode {
    fn from(class: ErrorClass) -> Self {
        match class {
            ErrorClass::Input => Self::CTX_ERR_INPUT,
            ErrorClass::NotFound => Self::CTX_ERR_NOT_FOUND,
            ErrorClass::Conflict => Self::CTX_ERR_CONFLICT,
            ErrorClass::Overloaded => Self::CTX_ERR_BUSY,
            ErrorClass::Degraded => Self::CTX_DEGRADED,
            ErrorClass::Expired => Self::CTX_DEADLINE,
            ErrorClass::Integrity => Self::CTX_ERR_CORRUPT,
            ErrorClass::OutcomeUnknown => Self::CTX_ERR_IO,
            ErrorClass::Internal => Self::CTX_ERR_INTERNAL,
            ErrorClass::Deadline => Self::CTX_DEADLINE,
        }
    }
}

/// Erzeugt einen Kennungstyp, der `0` nicht darstellen kann (`D-207` Abschnitt 3.1).
///
/// `Option<Kennung>` ist dadurch so groß wie die Zahl selbst, und Deserialisierung lehnt `0` ab.
macro_rules! kennung_ungleich_null {
    ($(#[$doku:meta])* $name:ident($nonzero:ty), $roh:ty, $fehler:literal) => {
        $(#[$doku])*
        #[derive(
            Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
        )]
        #[repr(transparent)]
        pub struct $name($nonzero);

        const _: () =
            assert!(core::mem::size_of::<Option<$name>>() == core::mem::size_of::<$roh>());

        impl $name {
            /// Sicherer Konstruktor: lehnt `0` ab.
            #[inline]
            pub const fn try_new(id: $roh) -> Option<Self> {
                match <$nonzero>::new(id) {
                    Some(nz) => Some(Self(nz)),
                    None => None,
                }
            }

            /// Liefert den inneren Zahlwert.
            #[inline]
            pub const fn get(self) -> $roh {
                self.0.get()
            }
        }

        impl From<$name> for $roh {
            fn from(id: $name) -> Self {
                id.0.get()
            }
        }

        impl TryFrom<$roh> for $name {
            type Error = ContextraError;

            fn try_from(raw: $roh) -> Result<Self, Self::Error> {
                Self::try_new(raw).ok_or_else(|| ContextraError::InvalidInput($fehler.into()))
            }
        }
    };
}

kennung_ungleich_null!(
    /// Streng monotone Betroffenen-ID (nie `0`, *Illegal State Unrepresentable*, `D-207`, `B-103`).
    SubjectId(NonZeroU64),
    u64,
    "subject id must not be 0"
);

kennung_ungleich_null!(
    /// Kennung eines Latest-Value-Registers (nie `0`, *Illegal State Unrepresentable*, `D-207`, `B-103`).
    RegisterId(NonZeroU64),
    u64,
    "register id must not be 0"
);

kennung_ungleich_null!(
    /// Schlüssel-ID in `keys/subjects.kdb` (nie `0`, nie wiederverwendet, `INV-ID-1`, `B-103`).
    ///
    /// `Option<DekId>`: `None` ist der Store-DEK, `Some` ein Betroffenen-, Dokument- oder
    /// Hold-Schlüssel. Verwendet ab `DR1-07` (Umschlagkopf) und `DR1-08` (Schlüsselmedium).
    DekId(NonZeroU32),
    u32,
    "dek id must not be 0"
);

kennung_ungleich_null!(
    /// Version eines Dokuments: die [`CommitSeq`], die es zuletzt geändert hat (`SPEC §5.2`, `B-4`).
    ///
    /// Weil Sequenzen nie wiederkehren, bekommt ein gelöschter und neu angelegter Schlüssel nie
    /// eine alte Version zurück (ABA-frei). Verwendet ab `DR1-12` (Katalog-Schlüsselraum).
    KeyVersion(NonZeroU64),
    u64,
    "key version must not be 0"
);

/// `CommitSeq::ZERO` steht für den leeren Store; kein Commit trägt sie, also auch kein Dokument.
impl TryFrom<CommitSeq> for KeyVersion {
    type Error = ContextraError;

    fn try_from(seq: CommitSeq) -> Result<Self, Self::Error> {
        Self::try_from(seq.as_u64())
    }
}

/// Erwartete Dokumentversion für optimistische Nebenläufigkeit (`SPEC §5.2`, `D-201`, `B-103`).
///
/// Bewusst ohne `#[non_exhaustive]`: Wer eine Bedingung prüft, muss eine neue ausdrücklich
/// behandeln; ein Platzhalterarm würde sie still als erfüllt oder verletzt werten.
///
/// Löst den gleichnamigen Typ in `contextra-engine` ab, dessen `Exactly` noch ein `u64` trägt
/// (`B-105`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpectedVersion {
    /// Keine Vorbedingung des Aufrufers; gegen gleichzeitige Schreiber prüft der Kern trotzdem.
    Any,
    /// Das Dokument darf noch nicht existieren.
    Absent,
    /// Das Dokument muss genau diese Version tragen.
    Exactly(KeyVersion),
}
