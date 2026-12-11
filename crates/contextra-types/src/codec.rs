//! Gemeinsamer Binär-Codec für handgebaute Plattenformate (PLAN Schritt 7, Wurzel `RP-7`).
//!
//! [`ByteReader`] liest Little-Endian-Felder aus einem Slice, [`ByteWriter`] schreibt sie.
//! [`seal_crc`]/[`open_crc`] rahmen einen Block als `body ‖ crc32(body)` (u32 LE), wie es
//! `store` heute schon tut (`catalog_state.rs`).
//!
//! # Invarianten
//! - Keine `[]`-Indexierung, keine ungeprüfte Arithmetik, kein Panic (I-TYP-6, R-1, R-9).
//! - Jeder Lesevorgang ist atomar: Bei Fehler bleibt die Position unverändert.
//! - Der Codec ist Werkzeug und legt selbst keine Formate fest (I-TYP-7, I-21). Wer ein
//!   bestehendes Format umstellt, sichert es vorher mit Golden-Fixtures aus dem alten Code.
//!
//! [`CodecFault`] ist bewusst kein Teil von `ContextraError` (R-6); jedes Crate bildet es per
//! `map_err` auf seinen eigenen Fehler ab.

/// Fehlersignal des Codecs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CodecFault {
    /// Es fehlen Bytes: `need` angefordert, nur `have` vorhanden.
    #[error("abgeschnitten: {need} Byte benötigt, {have} vorhanden")]
    Truncated {
        /// Angeforderte Byte-Zahl.
        need: usize,
        /// Noch vorhandene Byte-Zahl.
        have: usize,
    },
    /// Die Prüfsumme passt nicht zum Inhalt.
    #[error("CRC-Prüfsumme passt nicht")]
    CrcMismatch,
    /// Eine Länge passt nicht in ihr Präfix oder in `usize`.
    #[error("Länge passt nicht in das Längenpräfix")]
    Overflow,
    /// Ein Text-Feld ist kein gültiges UTF-8.
    #[error("Text ist kein gültiges UTF-8")]
    InvalidUtf8,
}

/// Leser über einem Byte-Slice. Hält nur den noch ungelesenen Rest; allokiert nie.
#[derive(Debug, Clone, Copy)]
pub struct ByteReader<'a> {
    rest: &'a [u8],
}

impl<'a> ByteReader<'a> {
    /// Beginnt am Anfang von `buf`.
    pub fn new(buf: &'a [u8]) -> Self {
        Self { rest: buf }
    }

    /// Anzahl noch ungelesener Bytes.
    pub fn remaining(&self) -> usize {
        self.rest.len()
    }

    /// Liest genau `n` Bytes.
    ///
    /// # Errors
    /// [`CodecFault::Truncated`], wenn weniger als `n` Bytes übrig sind.
    pub fn bytes(&mut self, n: usize) -> Result<&'a [u8], CodecFault> {
        let (head, tail) = self.rest.split_at_checked(n).ok_or(CodecFault::Truncated {
            need: n,
            have: self.rest.len(),
        })?;
        self.rest = tail;
        Ok(head)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], CodecFault> {
        let (head, tail) = self
            .rest
            .split_first_chunk::<N>()
            .ok_or(CodecFault::Truncated {
                need: N,
                have: self.rest.len(),
            })?;
        self.rest = tail;
        Ok(*head)
    }

    /// Liest ein Byte.
    ///
    /// # Errors
    /// [`CodecFault::Truncated`] am Ende der Eingabe.
    pub fn u8(&mut self) -> Result<u8, CodecFault> {
        self.array::<1>().map(u8::from_le_bytes)
    }

    /// Liest ein `u16` (Little Endian).
    ///
    /// # Errors
    /// [`CodecFault::Truncated`], wenn weniger als 2 Bytes übrig sind.
    pub fn u16_le(&mut self) -> Result<u16, CodecFault> {
        self.array().map(u16::from_le_bytes)
    }

    /// Liest ein `u32` (Little Endian).
    ///
    /// # Errors
    /// [`CodecFault::Truncated`], wenn weniger als 4 Bytes übrig sind.
    pub fn u32_le(&mut self) -> Result<u32, CodecFault> {
        self.array().map(u32::from_le_bytes)
    }

    /// Liest ein `u64` (Little Endian).
    ///
    /// # Errors
    /// [`CodecFault::Truncated`], wenn weniger als 8 Bytes übrig sind.
    pub fn u64_le(&mut self) -> Result<u64, CodecFault> {
        self.array().map(u64::from_le_bytes)
    }

    /// Liest UTF-8-Text mit `u16`-Längenpräfix (LE). Atomar: bei Fehler wird nichts verbraucht.
    ///
    /// # Errors
    /// [`CodecFault::Truncated`] bei zu kurzer Eingabe, [`CodecFault::InvalidUtf8`] bei
    /// ungültigem Text.
    pub fn str_u16(&mut self) -> Result<&'a str, CodecFault> {
        let mut probe = *self;
        let len = probe.u16_le()?;
        let raw = probe.bytes(usize::from(len))?;
        let text = std::str::from_utf8(raw).map_err(|_| CodecFault::InvalidUtf8)?;
        *self = probe;
        Ok(text)
    }

    /// Liest Bytes mit `u32`-Längenpräfix (LE). Atomar: bei Fehler wird nichts verbraucht.
    ///
    /// # Errors
    /// [`CodecFault::Truncated`] bei zu kurzer Eingabe, [`CodecFault::Overflow`], wenn die
    /// Länge nicht in `usize` passt.
    pub fn bytes_u32(&mut self) -> Result<&'a [u8], CodecFault> {
        let mut probe = *self;
        let len = usize::try_from(probe.u32_le()?).map_err(|_| CodecFault::Overflow)?;
        let raw = probe.bytes(len)?;
        *self = probe;
        Ok(raw)
    }
}

/// Schreiber in einen wachsenden Puffer. Längenpräfixe werden geprüft; ein abgelehnter Wert
/// schreibt nichts.
#[derive(Debug, Clone, Default)]
pub struct ByteWriter {
    buf: Vec<u8>,
}

impl ByteWriter {
    /// Leerer Schreiber.
    pub fn new() -> Self {
        Self::default()
    }

    /// Leerer Schreiber mit vorab reservierter Kapazität.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            buf: Vec::with_capacity(capacity),
        }
    }

    /// Anzahl geschriebener Bytes.
    pub fn len(&self) -> usize {
        self.buf.len()
    }

    /// `true`, solange nichts geschrieben ist.
    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }

    /// Hängt rohe Bytes ohne Präfix an.
    pub fn bytes(&mut self, raw: &[u8]) {
        self.buf.extend_from_slice(raw);
    }

    /// Schreibt ein Byte.
    pub fn u8(&mut self, v: u8) {
        self.buf.push(v);
    }

    /// Schreibt ein `u16` (Little Endian).
    pub fn u16_le(&mut self, v: u16) {
        self.bytes(&v.to_le_bytes());
    }

    /// Schreibt ein `u32` (Little Endian).
    pub fn u32_le(&mut self, v: u32) {
        self.bytes(&v.to_le_bytes());
    }

    /// Schreibt ein `u64` (Little Endian).
    pub fn u64_le(&mut self, v: u64) {
        self.bytes(&v.to_le_bytes());
    }

    /// Schreibt UTF-8-Text mit `u16`-Längenpräfix (LE).
    ///
    /// # Errors
    /// [`CodecFault::Overflow`], wenn der Text länger als `u16::MAX` Bytes ist.
    pub fn str_u16(&mut self, text: &str) -> Result<(), CodecFault> {
        let len = u16::try_from(text.len()).map_err(|_| CodecFault::Overflow)?;
        self.u16_le(len);
        self.bytes(text.as_bytes());
        Ok(())
    }

    /// Schreibt Bytes mit `u32`-Längenpräfix (LE).
    ///
    /// # Errors
    /// [`CodecFault::Overflow`], wenn `raw` länger als `u32::MAX` Bytes ist.
    pub fn bytes_u32(&mut self, raw: &[u8]) -> Result<(), CodecFault> {
        let len = u32::try_from(raw.len()).map_err(|_| CodecFault::Overflow)?;
        self.u32_le(len);
        self.bytes(raw);
        Ok(())
    }

    /// Gibt den Puffer heraus.
    pub fn into_vec(self) -> Vec<u8> {
        self.buf
    }
}

/// Länge der angehängten Prüfsumme.
const CRC_LEN: usize = 4;

/// Rahmt `body` als `body ‖ crc32(body)` (CRC-32/ISO-HDLC, u32 LE).
pub fn seal_crc(body: &[u8]) -> Vec<u8> {
    let mut framed = Vec::with_capacity(body.len().saturating_add(CRC_LEN));
    framed.extend_from_slice(body);
    framed.extend_from_slice(&crc32fast::hash(body).to_le_bytes());
    framed
}

/// Prüft einen mit [`seal_crc`] gerahmten Block und liefert den Inhalt ohne Prüfsumme.
///
/// # Errors
/// [`CodecFault::Truncated`], wenn kürzer als die Prüfsumme; [`CodecFault::CrcMismatch`],
/// wenn die Prüfsumme nicht passt.
pub fn open_crc(framed: &[u8]) -> Result<&[u8], CodecFault> {
    let (body, crc) = framed
        .split_last_chunk::<CRC_LEN>()
        .ok_or(CodecFault::Truncated {
            need: CRC_LEN,
            have: framed.len(),
        })?;
    if u32::from_le_bytes(*crc) == crc32fast::hash(body) {
        Ok(body)
    } else {
        Err(CodecFault::CrcMismatch)
    }
}
