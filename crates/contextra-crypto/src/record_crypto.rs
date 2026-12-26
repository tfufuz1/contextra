//! Record-Verschlüsselung für `Single-Truth-8R` (`B-303`, `SPEC §9.1`, `D-203`).
//!
//! AES-256-GCM-SIV allein ist nicht schlüsselbindend: Ein Angreifer mit zwei Schlüsseln kann ein
//! Chiffrat bauen, das unter beiden gültig ist. Deshalb trägt jeder Umschlag zusätzlich ein
//! 32-Byte-Commitment (keyed BLAKE3 über Nonce, AAD und Tag).
//!
//! ## Umschlag (alle Zahlen little-endian)
//! `ver u8 = 1 | dek_id u32 | key_epoch u64 | boot_epoch u64 | nonce[12] | commitment[32]
//! | tag[16] | ciphertext`
//!
//! ## AAD
//! `"CTX-REC-AAD-V1" | Kopf[21] | store_id[16] | subject_id_hash[16] | record_kind u8
//! | len(logical_key) u32 | logical_key`
//!
//! Nur das letzte Feld ist variabel und trägt seine Länge, zwei verschiedene Eingaben ergeben also
//! nie dieselben Bytes. Die AAD enthält nichts, was sich beim Umlagern ändert (keine Datei, keinen
//! Offset): Compaction kopiert Chiffrate unverändert (`SPEC §5.6`).
//!
//! ## Schlüssel
//! - Teilschlüssel: `HKDF-Expand(DEK, "CTX-REC-SUBKEY-V1" | store_id | dek_id u32 | boot_epoch u64)`
//! - Commitment: `BLAKE3_keyed(Teilschlüssel, "CTX-COMMIT-V1" | nonce | AAD | tag)`

use std::num::NonZeroU32;

use aes_gcm_siv::aead::{AeadInPlace, KeyInit};
use aes_gcm_siv::{Aes256GcmSiv, Nonce, Tag};
use zeroize::{Zeroize, Zeroizing};

use crate::crypto::{hkdf_expand, KeyManager};
use crate::error::{CryptoError, Result};

/// Version des Record-Umschlags.
pub const RECORD_VERSION: u8 = 1;
/// Länge des Umschlagkopfs `ver | dek_id | key_epoch | boot_epoch`.
pub const RECORD_HEADER_LEN: usize = 21;
/// Bytes, die ein Umschlag länger ist als sein Klartext.
pub const RECORD_OVERHEAD: usize = RECORD_HEADER_LEN + 12 + 32 + 16;

const AAD_MAGIC: &[u8; 14] = b"CTX-REC-AAD-V1";
pub(crate) const SUBKEY_INFO: &[u8] = b"CTX-REC-SUBKEY-V1";
pub(crate) const CONTENT_HASH_INFO: &[u8] = b"CTX-CONTENT-HASH-V1";
const COMMIT_INFO: &[u8] = b"CTX-COMMIT-V1";

/// Im Klartext vorangestellter Kopf; der Leser wählt damit den DEK.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordHeader {
    /// Kennung des DEK.
    pub dek_id: NonZeroU32,
    /// `created_epoch` des DEK.
    pub key_epoch: u64,
    /// Boot-Epoche, in der verschlüsselt wurde; Teil der Teilschlüssel-Ableitung.
    pub boot_epoch: u64,
}

impl RecordHeader {
    /// Liest den Kopf eines Umschlags. Er ist erst nach [`RecordCipher::open`] authentifiziert.
    ///
    /// # Errors
    /// `IntegrityViolation` bei zu kurzem Umschlag, unbekannter Version oder `dek_id = 0`.
    pub fn parse(envelope: &[u8]) -> Result<Self> {
        let bad = CryptoError::IntegrityViolation;
        let Some((&[ver, d0, d1, d2, d3], rest)) = envelope.split_first_chunk::<5>() else {
            return Err(bad);
        };
        let Some((key_epoch, rest)) = rest.split_first_chunk::<8>() else {
            return Err(bad);
        };
        let Some((boot_epoch, _)) = rest.split_first_chunk::<8>() else {
            return Err(bad);
        };
        let dek_id = NonZeroU32::new(u32::from_le_bytes([d0, d1, d2, d3]));
        match (ver, dek_id) {
            (RECORD_VERSION, Some(dek_id)) => Ok(Self {
                dek_id,
                key_epoch: u64::from_le_bytes(*key_epoch),
                boot_epoch: u64::from_le_bytes(*boot_epoch),
            }),
            _ => Err(bad),
        }
    }

    fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(RECORD_HEADER_LEN);
        out.push(RECORD_VERSION);
        out.extend_from_slice(&self.dek_id.get().to_le_bytes());
        out.extend_from_slice(&self.key_epoch.to_le_bytes());
        out.extend_from_slice(&self.boot_epoch.to_le_bytes());
        out
    }
}

/// Platz eines Records; ein an anderer Stelle eingesetztes Chiffrat entschlüsselt nicht.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordContext<'a> {
    /// Hash des Subjekts, nie die Klartextkennung.
    pub subject_id_hash: [u8; 16],
    /// Art des Records (Katalog-Unterart).
    pub record_kind: u8,
    /// Logischer Schlüssel, unter dem der Record liegt (ortsunabhängig).
    pub logical_key: &'a [u8],
}

/// Ver- und Entschlüsselung der Records eines DEK.
///
/// Der Zähler zum Teilschlüssel liegt in dieser Instanz. Je DEK und Prozess darf es deshalb genau
/// eine geben (Eigentümer ist die Schlüsselregistratur, `B-300`); absichtlich ohne `Clone`.
/// Ein Neustart innerhalb derselben Boot-Epoche beginnt den Zähler neu; die Nonces bleiben durch
/// die zufällige 96-Bit-Basis je Instanz verschieden.
pub struct RecordCipher {
    dek: Zeroizing<[u8; 32]>,
    store_id: [u8; 16],
    header: RecordHeader,
    sealer: KeyManager,
}

impl std::fmt::Debug for RecordCipher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RecordCipher")
            .field("header", &self.header)
            .field("key", &"***REDACTED***")
            .finish()
    }
}

fn subkey(
    dek: &[u8; 32],
    store_id: &[u8; 16],
    dek_id: NonZeroU32,
    boot_epoch: u64,
) -> Result<Zeroizing<[u8; 32]>> {
    let mut info = Vec::with_capacity(SUBKEY_INFO.len() + 16 + 4 + 8);
    info.extend_from_slice(SUBKEY_INFO);
    info.extend_from_slice(store_id);
    info.extend_from_slice(&dek_id.get().to_le_bytes());
    info.extend_from_slice(&boot_epoch.to_le_bytes());
    let mut out = Zeroizing::new([0u8; 32]);
    hkdf_expand(dek, &info, &mut *out)?;
    Ok(out)
}

fn commitment(key: &[u8; 32], nonce: &[u8], aad: &[u8], tag: &[u8]) -> blake3::Hash {
    let mut hasher = blake3::Hasher::new_keyed(key);
    hasher.update(COMMIT_INFO);
    hasher.update(nonce);
    hasher.update(aad);
    hasher.update(tag);
    let out = hasher.finalize();
    // Der Hasher hält den Schlüssel.
    hasher.zeroize();
    out
}

impl RecordCipher {
    /// `boot_epoch` ist die laufende Boot-Epoche; mit ihr wird verschlüsselt.
    ///
    /// # Errors
    /// `Crypto` bei Fehlern der Ableitung oder des Zufalls.
    pub fn new(
        dek: &[u8; 32],
        store_id: [u8; 16],
        dek_id: NonZeroU32,
        key_epoch: u64,
        boot_epoch: u64,
    ) -> Result<Self> {
        let mut copy = Zeroizing::new([0u8; 32]);
        copy.copy_from_slice(dek);
        Ok(Self {
            sealer: KeyManager::from_key(subkey(dek, &store_id, dek_id, boot_epoch)?)?,
            dek: copy,
            store_id,
            header: RecordHeader {
                dek_id,
                key_epoch,
                boot_epoch,
            },
        })
    }

    fn aad(&self, header: &[u8], ctx: &RecordContext<'_>) -> Result<Vec<u8>> {
        let key_len = u32::try_from(ctx.logical_key.len())
            .map_err(|_| CryptoError::InvalidLength("logischer Schlüssel zu lang".to_string()))?;
        let mut aad = Vec::with_capacity(72 + ctx.logical_key.len());
        aad.extend_from_slice(AAD_MAGIC);
        aad.extend_from_slice(header);
        aad.extend_from_slice(&self.store_id);
        aad.extend_from_slice(&ctx.subject_id_hash);
        aad.push(ctx.record_kind);
        aad.extend_from_slice(&key_len.to_le_bytes());
        aad.extend_from_slice(ctx.logical_key);
        Ok(aad)
    }

    /// Verschlüsselt einen Record zum Umschlag.
    ///
    /// # Errors
    /// `Encryption`, sobald der Teilschlüssel 2^30 Nonces vergeben hat (dann rotieren).
    pub fn seal(&self, ctx: &RecordContext<'_>, plain: &[u8]) -> Result<Vec<u8>> {
        let mut out = self.header.encode();
        let aad = self.aad(&out, ctx)?;
        let nonce = self.sealer.next_nonce()?;
        let mut body = plain.to_vec();
        let tag = self
            .sealer
            .cipher
            .encrypt_in_place_detached(Nonce::from_slice(&nonce), &aad, &mut body)
            .map_err(|_| CryptoError::Encryption("AEAD-Verschlüsselung".to_string()))?;
        let commit = commitment(&self.sealer.key, &nonce, &aad, &tag);
        out.reserve_exact(RECORD_OVERHEAD - RECORD_HEADER_LEN + body.len());
        out.extend_from_slice(&nonce);
        out.extend_from_slice(commit.as_bytes());
        out.extend_from_slice(&tag);
        out.extend_from_slice(&body);
        Ok(out)
    }

    /// Prüft erst das Commitment, entschlüsselt dann.
    ///
    /// # Errors
    /// `IntegrityViolation` bei jeder Abweichung (Kopf, Kontext, Schlüssel, Daten, Länge).
    pub fn open(&self, ctx: &RecordContext<'_>, envelope: &[u8]) -> Result<Vec<u8>> {
        let header = RecordHeader::parse(envelope)?;
        if header.dek_id != self.header.dek_id || header.key_epoch != self.header.key_epoch {
            return Err(CryptoError::IntegrityViolation);
        }
        // Für eine frühere Boot-Epoche genügt der Teilschlüssel: Ein `KeyManager` zöge je Lesen
        // OS-Zufall für eine Nonce-Basis, die nie benutzt wird (`B-318`).
        let older;
        let older_cipher;
        let (key, cipher) = if header.boot_epoch == self.header.boot_epoch {
            (&self.sealer.key, &self.sealer.cipher)
        } else {
            older = subkey(&self.dek, &self.store_id, header.dek_id, header.boot_epoch)?;
            older_cipher = Aes256GcmSiv::new_from_slice(older.as_slice())
                .map_err(|_| CryptoError::Crypto("Teilschlüssel-Initialisierung".to_string()))?;
            (&older, &older_cipher)
        };
        let short = || CryptoError::IntegrityViolation;
        let (head, rest) = envelope
            .split_at_checked(RECORD_HEADER_LEN)
            .ok_or_else(short)?;
        let (nonce, rest) = rest.split_first_chunk::<12>().ok_or_else(short)?;
        let (commit, rest) = rest.split_first_chunk::<32>().ok_or_else(short)?;
        let (tag, body) = rest.split_first_chunk::<16>().ok_or_else(short)?;
        let aad = self.aad(head, ctx)?;
        // `blake3::Hash` vergleicht in konstanter Zeit.
        if commitment(key, nonce, &aad, tag) != blake3::Hash::from_bytes(*commit) {
            return Err(CryptoError::IntegrityViolation);
        }
        let mut buf = body.to_vec();
        cipher
            .decrypt_in_place_detached(
                Nonce::from_slice(nonce),
                &aad,
                &mut buf,
                Tag::from_slice(tag),
            )
            .map_err(|_| CryptoError::IntegrityViolation)?;
        Ok(buf)
    }

    /// Berechnet einen schlüsselgebundenen Inhalts-Hash über `chunks` (für `UpsertPlan::NoOp`).
    ///
    /// Der 32-Byte-Teilschlüssel wird via HKDF-SHA256 aus dem DEK mit `store_id` und `dek_id`
    /// abgeleitet — bewusst ohne `boot_epoch`, damit der Hash über Neustarts stabil bleibt.
    /// Chunk-Anzahl und einzelne Chunk-Längen werden Little-Endian vorangestellt.
    ///
    /// # Errors
    /// `Crypto` bei HKDF-Fehlern, `InvalidLength` bei nicht in `u64` darstellbaren Längen.
    pub fn keyed_content_hash(&self, chunks: &[&[u8]]) -> Result<[u8; 32]> {
        let mut info = Vec::with_capacity(CONTENT_HASH_INFO.len() + 16 + 4);
        info.extend_from_slice(CONTENT_HASH_INFO);
        info.extend_from_slice(&self.store_id);
        info.extend_from_slice(&self.header.dek_id.get().to_le_bytes());
        let mut subkey = Zeroizing::new([0u8; 32]);
        hkdf_expand(&*self.dek, &info, &mut *subkey)?;

        let chunk_count = u64::try_from(chunks.len())
            .map_err(|_| CryptoError::InvalidLength("Chunk-Anzahl zu groß".to_string()))?;
        let mut hasher = Zeroizing::new(blake3::Hasher::new_keyed(&subkey));
        hasher.update(&chunk_count.to_le_bytes());
        for chunk in chunks {
            let chunk_len = u64::try_from(chunk.len())
                .map_err(|_| CryptoError::InvalidLength("Chunk-Länge zu groß".to_string()))?;
            hasher.update(&chunk_len.to_le_bytes());
            hasher.update(chunk);
        }
        let out = *hasher.finalize().as_bytes();
        // Sowohl `hasher` als auch `subkey` stecken in `Zeroizing` und werden beim Drop genullt.
        Ok(out)
    }
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)]
mod tests {
    use super::*;
    use std::sync::atomic::Ordering;

    const STORE: [u8; 16] = [0x5A; 16];
    const DEK: [u8; 32] = [0x11; 32];

    fn id(v: u32) -> NonZeroU32 {
        NonZeroU32::new(v).unwrap()
    }

    fn cipher(dek: &[u8; 32], boot_epoch: u64) -> RecordCipher {
        RecordCipher::new(dek, STORE, id(7), 3, boot_epoch).unwrap()
    }

    fn ctx(logical_key: &[u8]) -> RecordContext<'_> {
        RecordContext {
            subject_id_hash: [0xAB; 16],
            record_kind: 1,
            logical_key,
        }
    }

    fn abgelehnt(r: Result<Vec<u8>>) -> bool {
        matches!(r, Err(CryptoError::IntegrityViolation))
    }

    #[test]
    fn umschlag_laesst_sich_wieder_oeffnen() {
        let c = cipher(&DEK, 1);
        for plain in [&b""[..], b"inhalt"] {
            let env = c.seal(&ctx(b"k"), plain).unwrap();
            assert_eq!(env.len(), plain.len() + RECORD_OVERHEAD);
            assert_eq!(c.open(&ctx(b"k"), &env).unwrap(), plain);
        }
        assert_eq!(RECORD_OVERHEAD, 81);
    }

    #[test]
    fn dasselbe_chiffrat_oeffnet_nicht_mit_zweitem_schluessel() {
        let env = cipher(&DEK, 1).seal(&ctx(b"k"), b"geheim").unwrap();
        assert!(abgelehnt(cipher(&[0x22; 32], 1).open(&ctx(b"k"), &env)));
    }

    #[test]
    fn records_desselben_subjekts_sind_nicht_tauschbar() {
        let c = cipher(&DEK, 1);
        let a = c.seal(&ctx(b"doc-a"), b"A").unwrap();
        let b = c.seal(&ctx(b"doc-b"), b"B").unwrap();
        assert!(abgelehnt(c.open(&ctx(b"doc-a"), &b)));
        assert!(abgelehnt(c.open(&ctx(b"doc-b"), &a)));
    }

    #[test]
    fn jedes_kontextfeld_und_jedes_byte_ist_gebunden() {
        let c = cipher(&DEK, 1);
        let env = c.seal(&ctx(b"k"), b"inhalt").unwrap();
        let mut anderes_subjekt = ctx(b"k");
        anderes_subjekt.subject_id_hash = [0; 16];
        let mut andere_art = ctx(b"k");
        andere_art.record_kind = 2;
        assert!(abgelehnt(c.open(&anderes_subjekt, &env)));
        assert!(abgelehnt(c.open(&andere_art, &env)));
        let fremder_store = RecordCipher::new(&DEK, [0; 16], id(7), 3, 1).unwrap();
        assert!(abgelehnt(fremder_store.open(&ctx(b"k"), &env)));
        for i in 0..env.len() {
            let mut bad = env.clone();
            bad[i] ^= 1;
            assert!(abgelehnt(c.open(&ctx(b"k"), &bad)), "Byte {i}");
        }
        for len in 0..env.len() {
            assert!(abgelehnt(c.open(&ctx(b"k"), &env[..len])), "Länge {len}");
        }
    }

    #[test]
    fn nach_neustart_lesbar() {
        let env = cipher(&DEK, 1).seal(&ctx(b"k"), b"alt").unwrap();
        // Neue Instanz in einer späteren Boot-Epoche: die Epoche kommt aus dem Umschlag.
        let neu = cipher(&DEK, 2);
        assert_eq!(neu.open(&ctx(b"k"), &env).unwrap(), b"alt");
        assert_eq!(RecordHeader::parse(&env).unwrap().boot_epoch, 1);
    }

    #[test]
    fn harte_grenze_je_teilschluessel() {
        let c = cipher(&DEK, 1);
        c.sealer
            .nonce_counter
            .store(crate::aead::MAX_SEALS_PER_KEY, Ordering::SeqCst);
        let env = c.seal(&ctx(b"k"), b"letzte").unwrap();
        assert!(matches!(
            c.seal(&ctx(b"k"), b"zu viel"),
            Err(CryptoError::Encryption(_))
        ));
        // Die Grenze sperrt nur das Verschlüsseln.
        assert_eq!(c.open(&ctx(b"k"), &env).unwrap(), b"letzte");
    }

    /// Baut den Umschlag aus den Primitiven nach: hält Byte-Layout und Ableitung fest.
    #[test]
    fn format_entspricht_der_beschreibung() {
        use aes_gcm_siv::aead::{Aead, Payload};
        let c = cipher(&DEK, 9);
        let env = c.seal(&ctx(b"key"), b"klar").unwrap();

        let mut info = b"CTX-REC-SUBKEY-V1".to_vec();
        info.extend_from_slice(&STORE);
        info.extend_from_slice(&7u32.to_le_bytes());
        info.extend_from_slice(&9u64.to_le_bytes());
        let mut sub = [0u8; 32];
        hkdf::Hkdf::<sha2::Sha256>::from_prk(&DEK)
            .unwrap()
            .expand(&info, &mut sub)
            .unwrap();

        let mut head = vec![1u8];
        head.extend_from_slice(&7u32.to_le_bytes());
        head.extend_from_slice(&3u64.to_le_bytes());
        head.extend_from_slice(&9u64.to_le_bytes());
        let mut aad = b"CTX-REC-AAD-V1".to_vec();
        aad.extend_from_slice(&head);
        aad.extend_from_slice(&STORE);
        aad.extend_from_slice(&[0xAB; 16]);
        aad.push(1);
        aad.extend_from_slice(&3u32.to_le_bytes());
        aad.extend_from_slice(b"key");

        let nonce = &env[21..33];
        let ct = aes_gcm_siv::Aes256GcmSiv::new_from_slice(&sub)
            .unwrap()
            .encrypt(
                Nonce::from_slice(nonce),
                Payload {
                    msg: b"klar",
                    aad: &aad,
                },
            )
            .unwrap();
        let (body, tag) = ct.split_at(4);
        let commit = blake3::keyed_hash(
            &sub,
            &[b"CTX-COMMIT-V1".as_slice(), nonce, &aad, tag].concat(),
        );
        let soll = [&head[..], nonce, commit.as_bytes(), tag, body].concat();
        assert_eq!(env, soll);
    }

    #[test]
    fn keyed_content_hash_stabil_ueber_boot_epoch_und_trennt_dek_und_grenzen() {
        let c1 = cipher(&DEK, 1);
        let c2 = cipher(&DEK, 99);
        let h1 = c1.keyed_content_hash(&[b"ab", b"c"]).unwrap();
        let h2 = c2.keyed_content_hash(&[b"ab", b"c"]).unwrap();
        assert_eq!(h1, h2, "boot_epoch darf den Inhalts-Hash nicht ändern");

        // Andere Chunk-Grenze bei identischer Konkatenation muss anderen Hash ergeben.
        let h_split = c1.keyed_content_hash(&[b"a", b"bc"]).unwrap();
        assert_ne!(h1, h_split);
        assert_ne!(h1, c1.keyed_content_hash(&[b"abc"]).unwrap());

        // Anderer DEK, andere dek_id und anderer Store trennen den Hash.
        let anderer_dek = cipher(&[0x22; 32], 1);
        assert_ne!(h1, anderer_dek.keyed_content_hash(&[b"ab", b"c"]).unwrap());

        let andere_dek_id = RecordCipher::new(&DEK, STORE, id(8), 3, 1).unwrap();
        assert_ne!(
            h1,
            andere_dek_id.keyed_content_hash(&[b"ab", b"c"]).unwrap()
        );

        let anderer_store = RecordCipher::new(&DEK, [0x99; 16], id(7), 3, 1).unwrap();
        assert_ne!(
            h1,
            anderer_store.keyed_content_hash(&[b"ab", b"c"]).unwrap()
        );
    }
}
