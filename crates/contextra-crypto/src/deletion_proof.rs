//! Löschnachweis v4 als kanonisches TLV (`B-301`, `D-216`, `SPEC-IMPL-DR1 §6.4`).
//!
//! `tag u8 | len u16 LE | value`, genau die Tags `0x01..=0x0D` in dieser Reihenfolge.
//! Unterschrieben wird `b"CTX-DEL-PROOF-V4" ‖ TLVs 0x01..=0x0C`.
//!
//! Tag `0x01` trägt `version u8 | Signaturalgorithmus u8` (`B-313`). Die Kennung steht vorn und
//! mit unter der Unterschrift; sie bestimmt, wie Schlüssel und Signatur zu lesen sind. Bekannt ist
//! nur `1` (Ed25519), jede andere wird abgelehnt, bevor ein weiteres Feld gedeutet wird.
//!
//! **Aussage des Belegs:** Der Inhaber des Store-Schlüssels hat erklärt, die Löschung ausgeführt
//! zu haben. Er belegt nicht, dass das Medium Bytes vernichtet hat (`SPEC §9.2`).

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};

use crate::error::{CryptoError, Result};

/// Formatversion (Tag `0x01`).
pub const DELETION_PROOF_VERSION: u8 = 4;
/// Signaturalgorithmus Ed25519 (RFC 8032), Prüfung mit `verify_strict`.
const SIGNATURE_ED25519: u8 = 1;
const DOMAIN: &[u8; 16] = b"CTX-DEL-PROOF-V4";
const WITNESS_ROOT_DOMAIN: &[u8; 19] = b"CTX-WITNESS-ROOT-V4";
/// Live-Sperre gesetzt.
pub const GUARANTEE_GATED: u32 = 1 << 0;
/// Physisch gelöscht.
pub const GUARANTEE_PURGED: u32 = 1 << 1;
/// Schlüssel des Löschziels entfernt.
pub const GUARANTEE_CRYPTO_ERASED: u32 = 1 << 2;
/// Wurzelschlüssel in Hardware.
pub const GUARANTEE_HW_ROOT_BACKED: u32 = 1 << 3;
/// Ein Teil steht unter gesetzlicher Aufbewahrung.
pub const GUARANTEE_RESTRICTED_LEGAL_HOLD: u32 = 1 << 4;
const KNOWN_FLAGS: u32 = 0b1_1111;
const CODE_LEGAL_HOLD: u8 = 2;
const ENTRY_LEN: usize = 35;
/// Mehr passt nicht in ein `u16`-Längenfeld.
const MAX_EXCEPTIONS: usize = 1_872;

/// Ausnahme von der Löschung, ohne Personenbezug.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ProofException {
    /// `1` externe Kopien, `2` `LegalHold`, `3` ohne Herkunft, `4` nicht gemessen.
    pub code: u8,
    /// Hash des Details, nie Klartext.
    pub detail_hash: [u8; 32],
}

/// Einzelner Schicht-Zeuge zur Berechnung der `witness_merkle_root` (`D-216`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct WitnessLeaf {
    /// Kennung der geprüften Speicherschicht.
    pub layer_tag: u8,
    /// Eingesetztes Prüf- oder Löschverfahren.
    pub technique: u8,
    /// Verbliebene Einträge nach dem Schritt.
    pub remaining: u64,
    /// Hash-Digest der Schicht (ohne Klartext-PII).
    pub digest: [u8; 32],
}

/// Berechnet die kanonische `witness_merkle_root` über alle Schicht-Zeugen (`D-216`).
///
/// Sortiert eine Kopie von `leaves` deterministisch nach `(layer_tag, technique, remaining, digest)`
/// und hasht `b"CTX-WITNESS-ROOT-V4" ‖ count(u32le)` gefolgt von allen Feldern jedes Eintrags
/// in Little-Endian mittels BLAKE3.
pub fn compute_witness_merkle_root(leaves: &[WitnessLeaf]) -> [u8; 32] {
    let mut sorted = leaves.to_vec();
    sorted.sort_unstable();
    let count = u32::try_from(sorted.len()).unwrap_or(u32::MAX);
    let mut hasher = blake3::Hasher::new();
    hasher.update(WITNESS_ROOT_DOMAIN);
    hasher.update(&count.to_le_bytes());
    for leaf in &sorted {
        hasher.update(&[leaf.layer_tag, leaf.technique]);
        hasher.update(&leaf.remaining.to_le_bytes());
        hasher.update(&leaf.digest);
    }
    *hasher.finalize().as_bytes()
}

/// Unterschriebener Sachverhalt. Enthält nur Kennungen und Hashes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeletionProofInput {
    /// Kennung des Löschauftrags.
    pub erasure_id: [u8; 16],
    /// Kennung des Stores.
    pub store_id: [u8; 16],
    /// Gesalzener Hash des Löschziels.
    pub subject_hash: [u8; 32],
    /// Commit der Live-Sperre.
    pub gated_seq: u64,
    /// Commit des Abschlusses.
    pub purged_seq: u64,
    /// Schlüssel-Epoche nach der Rotation.
    pub key_epoch: u64,
    /// `GUARANTEE_*`.
    pub guarantee_flags: u32,
    /// Zeitpunkt der Unterschrift (UTC, ms).
    pub timestamp_utc_ms: u64,
    /// Wurzel der Schicht-Zeugen.
    pub witness_merkle_root: [u8; 32],
    /// Ausnahmen, in der Kodierung streng aufsteigend.
    pub exceptions: Vec<ProofException>,
}

/// Geprüfter oder frisch unterschriebener Nachweis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeletionProofV4 {
    input: DeletionProofInput,
    bytes: Vec<u8>,
}

/// Regeln 3 bis 5 aus `D-216`; gelten für Unterschrift und Prüfung.
fn validate(input: &DeletionProofInput) -> Result<()> {
    let bad = |what: &str| Err(CryptoError::InvalidInput(format!("Löschnachweis: {what}")));
    let flags = input.guarantee_flags;
    if input.exceptions.len() > MAX_EXCEPTIONS {
        return bad("zu viele Ausnahmen");
    }
    if input.exceptions.iter().any(|e| !(1..=4).contains(&e.code)) {
        return bad("unbekannter Ausnahmecode");
    }
    if !input
        .exceptions
        .windows(2)
        .all(|w| matches!(w, [a, b] if a < b))
    {
        return bad("Ausnahmen nicht streng aufsteigend");
    }
    if flags & !KNOWN_FLAGS != 0 {
        return bad("unbekannte Flags");
    }
    if flags & GUARANTEE_GATED == 0 {
        return bad("GATED fehlt");
    }
    let purged = flags & GUARANTEE_PURGED != 0;
    let restricted = flags & GUARANTEE_RESTRICTED_LEGAL_HOLD != 0;
    if !purged && !restricted {
        return bad("weder PURGED noch RESTRICTED_LEGAL_HOLD gesetzt");
    }
    if !purged && (flags & (GUARANTEE_CRYPTO_ERASED | GUARANTEE_HW_ROOT_BACKED) != 0) {
        return bad("CRYPTO_ERASED oder HW_ROOT_BACKED ohne PURGED");
    }
    if flags & GUARANTEE_HW_ROOT_BACKED != 0 && flags & GUARANTEE_CRYPTO_ERASED == 0 {
        return bad("HW_ROOT_BACKED ohne CRYPTO_ERASED");
    }
    let has_hold = input.exceptions.iter().any(|e| e.code == CODE_LEGAL_HOLD);
    if has_hold != restricted {
        return bad("LegalHold-Flag widerspricht den Ausnahmen");
    }
    if input.gated_seq > input.purged_seq {
        return bad("gated_seq nach purged_seq");
    }
    Ok(())
}

fn push_tlv(out: &mut Vec<u8>, tag: u8, value: &[u8]) -> Result<()> {
    let len = u16::try_from(value.len())
        .map_err(|_| CryptoError::InvalidLength("TLV-Wert zu lang".to_string()))?;
    out.push(tag);
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(value);
    Ok(())
}

fn encode_body(input: &DeletionProofInput, verifying_key: &[u8; 32]) -> Result<Vec<u8>> {
    let count = u16::try_from(input.exceptions.len())
        .map_err(|_| CryptoError::InvalidLength("zu viele Ausnahmen".to_string()))?;
    let mut blob = count.to_le_bytes().to_vec();
    for e in &input.exceptions {
        blob.push(e.code);
        blob.extend_from_slice(&32u16.to_le_bytes());
        blob.extend_from_slice(&e.detail_hash);
    }
    let mut out = Vec::new();
    push_tlv(&mut out, 0x01, &[DELETION_PROOF_VERSION, SIGNATURE_ED25519])?;
    push_tlv(&mut out, 0x02, &input.erasure_id)?;
    push_tlv(&mut out, 0x03, &input.store_id)?;
    push_tlv(&mut out, 0x04, &input.subject_hash)?;
    push_tlv(&mut out, 0x05, &input.gated_seq.to_le_bytes())?;
    push_tlv(&mut out, 0x06, &input.purged_seq.to_le_bytes())?;
    push_tlv(&mut out, 0x07, &input.key_epoch.to_le_bytes())?;
    push_tlv(&mut out, 0x08, &input.guarantee_flags.to_le_bytes())?;
    push_tlv(&mut out, 0x09, &input.timestamp_utc_ms.to_le_bytes())?;
    push_tlv(&mut out, 0x0A, &input.witness_merkle_root)?;
    push_tlv(&mut out, 0x0B, &blob)?;
    push_tlv(&mut out, 0x0C, verifying_key)?;
    Ok(out)
}

fn signed_message(body: &[u8]) -> Vec<u8> {
    [DOMAIN.as_slice(), body].concat()
}

fn malformed() -> CryptoError {
    CryptoError::InvalidInput("Löschnachweis: Format".to_string())
}

/// Liest das nächste TLV und verlangt `tag`.
fn next<'a>(rest: &mut &'a [u8], tag: u8) -> Result<&'a [u8]> {
    let data = *rest;
    let (&[found, l0, l1], tail) = data.split_first_chunk::<3>().ok_or_else(malformed)?;
    let len = usize::from(u16::from_le_bytes([l0, l1]));
    let (value, tail) = tail.split_at_checked(len).ok_or_else(malformed)?;
    if found != tag {
        return Err(malformed());
    }
    *rest = tail;
    Ok(value)
}

fn fixed<const N: usize>(rest: &mut &[u8], tag: u8) -> Result<[u8; N]> {
    next(rest, tag)?.try_into().map_err(|_| malformed())
}

fn decode_exceptions(blob: &[u8]) -> Result<Vec<ProofException>> {
    let (count, entries) = blob.split_first_chunk::<2>().ok_or_else(malformed)?;
    let count = usize::from(u16::from_le_bytes(*count));
    if count.checked_mul(ENTRY_LEN) != Some(entries.len()) {
        return Err(malformed());
    }
    entries
        .chunks_exact(ENTRY_LEN)
        .map(|raw| match raw.split_first_chunk::<3>() {
            Some((&[code, 32, 0], hash)) => Ok(ProofException {
                code,
                detail_hash: hash.try_into().map_err(|_| malformed())?,
            }),
            _ => Err(malformed()),
        })
        .collect()
}

/// Öffentlicher Schlüssel zum Seed.
pub(crate) fn verifying_key(seed: &[u8; 32]) -> [u8; 32] {
    SigningKey::from_bytes(seed).verifying_key().to_bytes()
}

impl DeletionProofV4 {
    /// Ordnet die Ausnahmen kanonisch und unterschreibt. Doppelte Ausnahmen werden abgelehnt.
    ///
    /// # Errors
    /// `InvalidInput` für alles, was der Prüfer ablehnen würde.
    pub fn sign(seed: &[u8; 32], mut input: DeletionProofInput) -> Result<Self> {
        input.exceptions.sort_unstable();
        validate(&input)?;
        let key = SigningKey::from_bytes(seed);
        let mut bytes = encode_body(&input, &key.verifying_key().to_bytes())?;
        let signature = key
            .try_sign(&signed_message(&bytes))
            .map_err(|_| CryptoError::Crypto("Ed25519-Signatur fehlgeschlagen".to_string()))?;
        push_tlv(&mut bytes, 0x0D, &signature.to_bytes())?;
        Ok(Self { input, bytes })
    }

    /// Prüft einen Beleg gegen den außerhalb des Stores festgehaltenen Schlüssel und die
    /// `store_id`. Der Schlüssel im Beleg (Tag `0x0C`) dient nur dem Vergleich.
    ///
    /// # Errors
    /// `InvalidInput` bei Formatfehlern und unbekanntem Signaturalgorithmus, `IntegrityViolation` bei abweichendem Store,
    /// abweichendem Schlüssel oder ungültiger Signatur.
    pub fn decode_and_verify(
        bytes: &[u8],
        expected_key: &[u8; 32],
        expected_store_id: &[u8; 16],
    ) -> Result<Self> {
        let mut rest = bytes;
        let [version, algorithm] = fixed::<2>(&mut rest, 0x01)?;
        if version != DELETION_PROOF_VERSION {
            return Err(malformed());
        }
        if algorithm != SIGNATURE_ED25519 {
            return Err(CryptoError::InvalidInput(
                "Löschnachweis: unbekannter Signaturalgorithmus".to_string(),
            ));
        }
        let erasure_id = fixed(&mut rest, 0x02)?;
        let store_id: [u8; 16] = fixed(&mut rest, 0x03)?;
        let subject_hash = fixed(&mut rest, 0x04)?;
        let gated_seq = u64::from_le_bytes(fixed(&mut rest, 0x05)?);
        let purged_seq = u64::from_le_bytes(fixed(&mut rest, 0x06)?);
        let key_epoch = u64::from_le_bytes(fixed(&mut rest, 0x07)?);
        let guarantee_flags = u32::from_le_bytes(fixed(&mut rest, 0x08)?);
        let timestamp_utc_ms = u64::from_le_bytes(fixed(&mut rest, 0x09)?);
        let witness_merkle_root = fixed(&mut rest, 0x0A)?;
        let blob = next(&mut rest, 0x0B)?;
        let claimed_key: [u8; 32] = fixed(&mut rest, 0x0C)?;
        let signed_len = bytes.len() - rest.len();
        let signature: [u8; 64] = fixed(&mut rest, 0x0D)?;
        if !rest.is_empty() {
            return Err(malformed());
        }
        let input = DeletionProofInput {
            erasure_id,
            store_id,
            subject_hash,
            gated_seq,
            purged_seq,
            key_epoch,
            guarantee_flags,
            timestamp_utc_ms,
            witness_merkle_root,
            exceptions: decode_exceptions(blob)?,
        };
        validate(&input)?;

        if &input.store_id != expected_store_id || &claimed_key != expected_key {
            return Err(CryptoError::IntegrityViolation);
        }
        let key =
            VerifyingKey::from_bytes(expected_key).map_err(|_| CryptoError::IntegrityViolation)?;
        if key.is_weak() {
            return Err(CryptoError::IntegrityViolation);
        }
        let body = bytes.get(..signed_len).ok_or_else(malformed)?;
        key.verify_strict(&signed_message(body), &Signature::from_bytes(&signature))
            .map_err(|_| CryptoError::IntegrityViolation)?;
        Ok(Self {
            input,
            bytes: bytes.to_vec(),
        })
    }

    /// Der unterschriebene Sachverhalt.
    pub fn claim(&self) -> &DeletionProofInput {
        &self.input
    }

    /// Kanonische Bytes (271 ohne Ausnahmen).
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leaf(layer_tag: u8, technique: u8, remaining: u64, fill: u8) -> WitnessLeaf {
        WitnessLeaf {
            layer_tag,
            technique,
            remaining,
            digest: [fill; 32],
        }
    }

    #[test]
    fn witness_merkle_root_ist_reihenfolgeunabhaengig() {
        let a = leaf(1, 2, 0, 0x11);
        let b = leaf(2, 1, 0, 0x22);
        let c = leaf(2, 1, 3, 0x33);
        let r1 = compute_witness_merkle_root(&[a, b, c]);
        let r2 = compute_witness_merkle_root(&[c, a, b]);
        let r3 = compute_witness_merkle_root(&[b, c, a]);
        assert_eq!(r1, r2);
        assert_eq!(r2, r3);
        assert_ne!(r1, compute_witness_merkle_root(&[]));
    }

    #[test]
    fn witness_merkle_root_reagiert_auf_ein_bit_aenderung() {
        let base = leaf(3, 1, 0, 0xAA);
        let root = compute_witness_merkle_root(&[base]);

        let mut mod_layer = base;
        mod_layer.layer_tag ^= 1;
        assert_ne!(root, compute_witness_merkle_root(&[mod_layer]));

        let mut mod_tech = base;
        mod_tech.technique ^= 1;
        assert_ne!(root, compute_witness_merkle_root(&[mod_tech]));

        let mut mod_rem = base;
        mod_rem.remaining ^= 1;
        assert_ne!(root, compute_witness_merkle_root(&[mod_rem]));

        let mut mod_digest = base;
        mod_digest.digest[31] ^= 1;
        assert_ne!(root, compute_witness_merkle_root(&[mod_digest]));
    }
}
