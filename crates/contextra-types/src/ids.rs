#![allow(deprecated)]
//! Kanonische IDs, Referenzen und Monotonie-Typen (SPEC 7.2, 7.3, 7.4, 8.1, 8.7, D-08, D-70, I-11, I-12, F.1, F.9, TY-08).

use core::fmt;
use serde::{Deserialize, Serialize};

use crate::error::{ContextraError, Result};

/// Maximale Bytelänge für Referenz-Strings / Byte-Identifier.
pub const MAX_REF_LEN: usize = 256;

macro_rules! define_ref_newtype {
    ($name:ident, $doc:expr) => {
        #[doc = $doc]
        #[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(try_from = "Vec<u8>")]
        pub struct $name(Vec<u8>);

        impl TryFrom<Vec<u8>> for $name {
            type Error = ContextraError;

            fn try_from(bytes: Vec<u8>) -> Result<Self> {
                Self::try_new(bytes)
            }
        }

        impl $name {
            /// Erzeugt eine geprüfte Instanz. Verstoß führt zu `ContextraError::InvalidInput`.
            pub fn try_new(bytes: Vec<u8>) -> Result<Self> {
                if bytes.is_empty() {
                    return Err(ContextraError::InvalidInput("empty identifier".into()));
                }
                if bytes.len() > MAX_REF_LEN {
                    return Err(ContextraError::InvalidInput("identifier too long".into()));
                }
                Ok(Self(bytes))
            }

            /// Liefert die Bytes als Slice.
            #[inline]
            pub fn as_bytes(&self) -> &[u8] {
                &self.0
            }

            /// Verbraucht den Wrapper und liefert den Vektor.
            #[inline]
            pub fn into_inner(self) -> Vec<u8> {
                self.0
            }
        }

        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(
                    f,
                    "{}([REDACTED {} bytes])",
                    stringify!($name),
                    self.0.len()
                )
            }
        }
    };
}

define_ref_newtype!(TenantRef, "Mandanten-Referenz (SPEC 7.3).");
define_ref_newtype!(CollectionRef, "Collection-Referenz (SPEC 7.3).");
define_ref_newtype!(SubjectRef, "Betroffenen-Referenz (SPEC 7.2, 7.3).");
define_ref_newtype!(OperatorRef, "Opake Betreiberkennung (SPEC 7.3).");
define_ref_newtype!(DocKey, "Dokumentenschlüssel (SPEC 7.2).");

/// Eindeutige Dokumentenadresse: Betroffener ist unveränderlicher Teil der Identität (SPEC 7.2, D-70).
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub struct DocRef {
    /// Optionaler Betroffener (Subject).
    pub subject: Option<SubjectRef>,
    /// Eindeutiger Dokumentenschlüssel innerhalb des Clusters.
    pub key: DocKey,
}

/// 16-Byte Lösch-Identifikator (SPEC 7.4, TY-09).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ErasureId(pub [u8; 16]);

impl ErasureId {
    /// Erzeugt eine `ErasureId` aus rohen 16 Bytes.
    pub const fn new(bytes: [u8; 16]) -> Self {
        Self(bytes)
    }

    /// Erzeugt eine `ErasureId` aus einem `u128` (Big-Endian).
    pub const fn from_u128(v: u128) -> Self {
        Self(v.to_be_bytes())
    }

    /// Wandelt die `ErasureId` in ein `u128` (Big-Endian) um.
    pub const fn as_u128(&self) -> u128 {
        u128::from_be_bytes(self.0)
    }

    /// Liefert die 16 Bytes als Slice.
    pub const fn as_bytes(&self) -> &[u8; 16] {
        &self.0
    }
}

impl fmt::Display for ErasureId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for b in &self.0 {
            write!(f, "{:02x}", b)?;
        }
        Ok(())
    }
}

impl fmt::Debug for ErasureId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "ErasureId({:02x}{:02x}{:02x}{:02x}..)",
            self.0[0], self.0[1], self.0[2], self.0[3]
        )
    }
}

/// 16-Byte Dateikennung (SPEC F.1).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct FileId(pub [u8; 16]);

impl FileId {
    /// Erzeugt eine `FileId` aus rohen 16 Bytes.
    pub const fn new(bytes: [u8; 16]) -> Self {
        Self(bytes)
    }

    /// Liefert die 16 Bytes als Slice.
    pub const fn as_bytes(&self) -> &[u8; 16] {
        &self.0
    }
}

impl fmt::Debug for FileId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "FileId({:02x}{:02x}{:02x}{:02x}..)",
            self.0[0], self.0[1], self.0[2], self.0[3]
        )
    }
}

/// 16-Byte Speicherinstanz-Kennung (SPEC F.1).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct StoreId(pub [u8; 16]);

impl StoreId {
    /// Erzeugt eine `StoreId` aus rohen 16 Bytes.
    pub const fn new(bytes: [u8; 16]) -> Self {
        Self(bytes)
    }

    /// Liefert die 16 Bytes als Slice.
    pub const fn as_bytes(&self) -> &[u8; 16] {
        &self.0
    }
}

impl fmt::Debug for StoreId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "StoreId({:02x}{:02x}{:02x}{:02x}..)",
            self.0[0], self.0[1], self.0[2], self.0[3]
        )
    }
}

/// 16-Byte Gate-Kennung für ReadGate-Einträge (SPEC F.9).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct GateId(pub [u8; 16]);

impl GateId {
    /// Erzeugt eine `GateId` aus rohen 16 Bytes.
    pub const fn new(bytes: [u8; 16]) -> Self {
        Self(bytes)
    }

    /// Liefert die 16 Bytes als Slice.
    pub const fn as_bytes(&self) -> &[u8; 16] {
        &self.0
    }
}

impl fmt::Debug for GateId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "GateId({:02x}{:02x}{:02x}{:02x}..)",
            self.0[0], self.0[1], self.0[2], self.0[3]
        )
    }
}

/// Streng monoton steigende Sequenznummer (SPEC 8.7, I-12, TY-08).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub struct Seq(pub u64);

impl Seq {
    /// Erzeugt eine neue Sequenznummer.
    pub const fn new(val: u64) -> Self {
        Self(val)
    }

    /// Liefert den numerischen Wert als u64.
    pub const fn as_u64(&self) -> u64 {
        self.0
    }
}

/// Mikrosekunden-Zeitstempel in UTC (SPEC 7.4).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub struct Timestamp(pub u64);

impl Timestamp {
    /// Erzeugt einen neuen Zeitstempel aus einem Rohwert.
    pub const fn new(val: u64) -> Self {
        Self(val)
    }

    /// Erzeugt einen neuen Zeitstempel aus Mikrosekunden seit Unix-Epoche.
    pub const fn from_micros(micros: u64) -> Self {
        Self(micros)
    }

    /// Liefert den Mikrosekunden-Wert.
    pub const fn as_micros(&self) -> u64 {
        self.0
    }

    /// Liefert den Rohwert als `u64`.
    pub const fn as_u64(&self) -> u64 {
        self.0
    }
}

/// Streng monotone Commit-Sequenznummer aus dem WAL-Writer-Aktor (`D-66`, `D-79`, `I-3`).
///
/// Bewusst **ohne** `From<u64>`, **ohne** `From<TxId>` und **ohne** `MAX`-Sentinel;
/// Deserialisierung erfolgt ausschließlich über [`CommitSeq::from_wire`].
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
#[repr(transparent)]
pub struct CommitSeq(u64);

impl CommitSeq {
    /// Anfangszustand eines leeren Stores vor dem ersten Commit (`0`).
    pub const ZERO: Self = Self(0);

    /// Konstruiert eine `CommitSeq` ausschließlich aus Persistenz-/Wire-Dekodierern (`D-94`).
    #[inline]
    pub const fn from_wire(raw: u64) -> Self {
        Self(raw)
    }

    /// Liefert den inneren `u64`-Wert für Persistenz, Schlüsselbildung oder Telemetrie.
    #[inline]
    pub const fn as_u64(self) -> u64 {
        self.0
    }

    /// Liefert `self + 1` oder `None` bei `u64`-Überlauf.
    #[inline]
    pub const fn next(self) -> Option<Self> {
        match self.0.checked_add(1) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }

    /// Addiert ein Delta mit Überlaufprüfung.
    #[inline]
    pub const fn checked_add(self, delta: u64) -> Option<Self> {
        match self.0.checked_add(delta) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }

    /// Subtrahiert sättigend bis minimal [`CommitSeq::ZERO`].
    #[inline]
    pub const fn saturating_sub(self, delta: u64) -> Self {
        Self(self.0.saturating_sub(delta))
    }
}

impl fmt::Display for CommitSeq {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Dichte Chunk-Slot-Nummer innerhalb `(TenantId, CatalogColId, GenerationId)` (`D-68`, `D-86`, `V2`).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
#[repr(transparent)]
pub struct ChunkSlot(pub u32);

impl ChunkSlot {
    /// Erster Slot (`0`).
    pub const ZERO: Self = Self(0);

    /// Liefert den inneren `u32`-Wert.
    #[inline]
    pub const fn as_u32(self) -> u32 {
        self.0
    }

    /// Big-Endian-Kodierung für schlüsselgeordnete Store-Präfixe (`r:{slot_be32}`, `I-15`).
    #[inline]
    pub const fn to_be_bytes(self) -> [u8; 4] {
        self.0.to_be_bytes()
    }

    /// Dekodiert Big-Endian-Bytes zu einem `ChunkSlot`.
    #[inline]
    pub const fn from_be_bytes(bytes: [u8; 4]) -> Self {
        Self(u32::from_be_bytes(bytes))
    }

    /// Nächster dichter Slot mit Überlaufprüfung (`None` bei `u32::MAX`).
    #[inline]
    pub const fn next(self) -> Option<Self> {
        match self.0.checked_add(1) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }
}

impl fmt::Display for ChunkSlot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Generations-ID einer Collection für zweiphasiges `compact()` (`D-86`, `V2`).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
#[repr(transparent)]
pub struct GenerationId(pub u64);

impl GenerationId {
    /// Startgeneration (`0`).
    pub const INITIAL: Self = Self(0);

    /// Liefert den inneren `u64`-Wert.
    #[inline]
    pub const fn as_u64(self) -> u64 {
        self.0
    }

    /// Nächste Generation (`self + 1`).
    #[inline]
    pub const fn next(self) -> Option<Self> {
        match self.0.checked_add(1) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }
}

impl fmt::Display for GenerationId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Dichte `u32`-Collection-ID pro `TenantId` im Store-Katalog (`SPEC §5.1`, `D-86`, `D-97`).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
#[repr(transparent)]
pub struct CatalogColId(pub u32);

impl CatalogColId {
    /// Liefert den inneren `u32`-Wert.
    #[inline]
    pub const fn as_u32(self) -> u32 {
        self.0
    }

    /// Nächste Katalog-ID mit Überlaufprüfung.
    #[inline]
    pub const fn next(self) -> Option<Self> {
        match self.0.checked_add(1) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }
}

impl fmt::Display for CatalogColId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Validierter Collection-Name (`1..=64` Zeichen ASCII `[a-zA-Z0-9_-]`, `SPEC §5.1`).
///
/// Ein führendes `_` ist für Systemnamen reserviert (`D-87`). Auch die Deserialisierung läuft
/// über [`CollectionName::try_new`].
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub struct CollectionName(String);

impl TryFrom<String> for CollectionName {
    type Error = ContextraError;

    fn try_from(name: String) -> Result<Self> {
        Self::try_new(name)
    }
}

impl CollectionName {
    /// Maximale Länge in Bytes/ASCII-Zeichen.
    pub const MAX_LEN: usize = 64;

    /// Validiert und konstruiert einen [`CollectionName`].
    pub fn try_new(name: impl Into<String>) -> Result<Self> {
        let s = name.into();
        if s.is_empty() || s.len() > Self::MAX_LEN {
            return Err(ContextraError::InvalidInput(
                format!(
                    "CollectionName length must be 1..={}: got {}",
                    Self::MAX_LEN,
                    s.len()
                )
                .into_boxed_str(),
            ));
        }
        if !s
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        {
            return Err(ContextraError::InvalidInput(
                "CollectionName must contain only ASCII [a-zA-Z0-9_-]".into(),
            ));
        }
        if s.starts_with('_') {
            return Err(ContextraError::InvalidInput(
                "CollectionName must not start with '_' (reserved)".into(),
            ));
        }
        Ok(Self(s))
    }

    /// Liefert den validierten Namen als `&str`.
    #[inline]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for CollectionName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod commit_seq_tests {
    use super::CommitSeq;

    #[test]
    fn commit_seq_wire_next_and_ordering() {
        assert_eq!(CommitSeq::ZERO.as_u64(), 0);
        let one = CommitSeq::ZERO.next().unwrap();
        let two = one.next().unwrap();
        assert!(CommitSeq::ZERO < one && one < two);
        assert_eq!(CommitSeq::from_wire(42).as_u64(), 42);
        assert_eq!(CommitSeq::from_wire(5).saturating_sub(10), CommitSeq::ZERO);
        assert_eq!(CommitSeq::from_wire(u64::MAX).next(), None);
        assert_eq!(format!("{two}"), "2");
    }
}
