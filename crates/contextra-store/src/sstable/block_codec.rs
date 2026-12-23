//! # Blockformat auf der Platte (Ring 1)
//!
//! Klartext eines Datenblocks: `crc32:u32le | Nutzdaten`. Mit Schlüssel steht auf der Platte
//! `nonce[12] | Chiffrat | tag[16]` (AES-256-GCM-SIV, Schlüssel je Datei).
//!
//! Ab Version 6 bindet die AAD jeden Block an Format, Klasse, Datei und Lage (`DR1-10`).
//! Bis Version 5 fehlte sie: Zwei gleich lange Blöcke einer Datei ließen sich vertauschen, und
//! die Suche fand vorhandene Schlüssel nicht mehr, ohne einen Fehler zu melden.

use super::block_cache::SSTABLE_MAGIC_MFSX;
use crate::wal::KeyManager;
use bytes::Bytes;
use contextra_types::{ContextraError, Result};
use std::path::Path;

/// Erste Formatversion, deren verschlüsselte Blöcke eine AAD tragen.
const FIRST_VERSION_WITH_AAD: u16 = 6;
/// Klasse „Datenblock“ in der AAD; setzt die Kennungen von `BlobClass` fort.
const CLASS_DATA_BLOCK: u8 = 5;
const NONCE_LEN: usize = 12;
const TAG_LEN: usize = 16;

/// Alles, was zum Ver- und Entschlüsseln eines Blocks außer seiner Lage nötig ist.
#[derive(Clone, Copy)]
pub(super) struct BlockCodec<'a> {
    /// Dateischlüssel; `None` in unverschlüsselten Stores.
    pub(super) key: Option<&'a KeyManager>,
    pub(super) format_version: u16,
    /// Formate vor `MFSX` tragen keine Prüfsumme.
    pub(super) has_crc: bool,
    /// Endgültiger Pfad der Datei (nicht der einer Temp-Datei).
    pub(super) path: &'a Path,
}

impl BlockCodec<'_> {
    /// `Magic | Version | Klasse | Offset | Dateiname`. Nur der Name ist variabel lang und
    /// steht deshalb am Ende.
    fn aad(&self, offset: u64) -> Vec<u8> {
        let name = self
            .path
            .file_name()
            .map(|n| n.to_string_lossy())
            .unwrap_or_default();
        let mut aad = Vec::with_capacity(15 + name.len());
        aad.extend_from_slice(&SSTABLE_MAGIC_MFSX.to_le_bytes());
        aad.extend_from_slice(&self.format_version.to_le_bytes());
        aad.push(CLASS_DATA_BLOCK);
        aad.extend_from_slice(&offset.to_le_bytes());
        aad.extend_from_slice(name.as_bytes());
        aad
    }

    /// Bytes, die für den Klartextblock `data` ab `offset` in der Datei stehen.
    pub(super) fn seal(&self, data: &[u8], offset: u64) -> Result<Bytes> {
        let mut plain = Vec::with_capacity(4 + data.len());
        plain.extend_from_slice(&crc32fast::hash(data).to_le_bytes());
        plain.extend_from_slice(data);
        let Some(km) = self.key else {
            return Ok(Bytes::from(plain));
        };
        let mut out = Vec::with_capacity(NONCE_LEN + plain.len() + TAG_LEN);
        if self.format_version >= FIRST_VERSION_WITH_AAD {
            // Die Nonce kommt wie in `sealed_blob` aus dem Zähler des Dateischlüssels.
            let (cipher, nonce, tag) = km.encrypt_auto_nonce_with_aad(&self.aad(offset), &plain)?;
            out.extend_from_slice(&nonce);
            out.extend_from_slice(&cipher);
            out.extend_from_slice(&tag);
        } else {
            let (cipher_and_tag, nonce) = km.encrypt_auto_nonce(&plain)?;
            out.extend_from_slice(&nonce);
            out.extend_from_slice(&cipher_and_tag);
        }
        Ok(Bytes::from(out))
    }

    /// Gegenstück zu [`Self::seal`]: prüft und liefert die Nutzdaten.
    ///
    /// # Fehler
    /// `Crypto`, wenn der Block verändert wurde oder an anderer Stelle liegt als beim
    /// Schreiben (ab Version 6); `ChecksumMismatch` bei falscher Prüfsumme.
    pub(super) fn open(&self, stored: Bytes, offset: u64) -> Result<Bytes> {
        let plain = match self.key {
            Some(km) => {
                let (nonce, sealed) = stored
                    .split_first_chunk::<NONCE_LEN>()
                    .ok_or_else(|| ContextraError::Storage("Block too small for nonce".into()))?;
                Bytes::from(if self.format_version >= FIRST_VERSION_WITH_AAD {
                    let (cipher, tag) = sealed
                        .split_last_chunk::<TAG_LEN>()
                        .ok_or_else(|| ContextraError::Storage("Block too small for tag".into()))?;
                    km.decrypt_with_nonce_and_aad(nonce, &self.aad(offset), cipher, tag)?
                } else {
                    km.decrypt_auto_nonce(sealed, nonce)?
                })
            }
            None => stored,
        };
        if !self.has_crc {
            return Ok(plain);
        }
        let (crc, payload) = plain
            .split_first_chunk::<4>()
            .ok_or_else(|| ContextraError::Storage("Block too small for CRC".into()))?;
        if u32::from_le_bytes(*crc) != crc32fast::hash(payload) {
            return Err(ContextraError::checksum_mismatch(
                self.path.to_string_lossy(),
                offset,
            ));
        }
        Ok(plain.slice(4..))
    }
}
