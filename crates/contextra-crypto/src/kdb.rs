//! Slot-Format und Schlüsseltabelle von Wurzel und Blättern des Schlüsselmediums
//! (`SPEC-IMPL-DR1 §6.2`, `D-221`).
//!
//! Zwei Plätze à 65 536 Byte. Je Platz:
//! `header[64] ‖ nonce[12] ‖ cmt4[32] ‖ reserved[4] ‖ Chiffrat ‖ Nullen ‖ tag[16] (bei 65 488) ‖
//! blake3[32] (bei 65 504)`. Gelesen wird der Klartext direkt in eine `LockedRegion`. Nur beim
//! Schreiben steht er für die Dauer der Verschlüsselung zusätzlich in einem genullten Heap-Puffer.

use std::collections::BTreeSet;
use std::num::NonZeroU32;

use aes_gcm_siv::aead::{AeadInPlace, KeyInit};
use aes_gcm_siv::{Aes256GcmSiv, Nonce, Tag};
use contextra_sys::vault::{LockedRegion, SysVaultError, VaultLockStatus, VaultPinPolicy};
use contextra_types::ContextraError;
use zeroize::{Zeroize, Zeroizing};

use crate::error::{CryptoError, Result};
use crate::keys_v2::{put, take};

pub(crate) const SLOT_LEN: usize = 65_536;
pub(crate) const FILE_LEN: usize = 2 * SLOT_LEN;
/// Höchstzahl der Einträge eines Platzes.
pub(crate) const MAX_SLOT_ENTRIES: usize = 1_021;
/// Einträge der Wurzel, die keine Blatt-KEKs sind; der Rest des Platzes bleibt den Blättern.
pub(crate) const MAX_ROOT_ENTRIES: usize = 512;
/// Höchstzahl der Blattdateien.
pub(crate) const MAX_LEAVES: usize = MAX_SLOT_ENTRIES - MAX_ROOT_ENTRIES;
const ENTRY_LEN: usize = 64;
const HEADER_LEN: usize = 64;
const CT_OFFSET: usize = 112;
const TAG_OFFSET: usize = 65_488;
const HASH_OFFSET: usize = 65_504;
const MAGIC: [u8; 8] = *b"CTXKDB01";
const VERSION: u32 = 1;
const FLAG_HAS_RECOVERY: u8 = 0x02;
/// Gesetzt, sobald die Wurzel Blatt-KEKs enthält.
const FLAG_HAS_OVERFLOW_SHARDS: u8 = 0x04;
const CMT_INFO: &[u8] = b"CTX-KDB-CMT4-V1";

pub(crate) const KIND_STORE: u8 = 1;
pub(crate) const KIND_SUBJECT: u8 = 2;
pub(crate) const KIND_DOCUMENT: u8 = 3;
pub(crate) const KIND_HOLD: u8 = 4;
pub(crate) const KIND_SIGNING_SEED: u8 = 5;
pub(crate) const KIND_LEAF_KEK: u8 = 6;
const ENTRY_ACTIVE: u8 = 0x01;
/// Für den Signatur-Seed reserviert, nie ein DEK (`D-216`).
pub(crate) const SEED_DEK_ID: u32 = u32::MAX;

pub(crate) fn vault_error(e: SysVaultError) -> CryptoError {
    CryptoError::Crypto(format!("Schlüsseltresor: {e}"))
}

/// Rolle einer Datei; sie bestimmt die zulässigen Eintragsarten.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Role {
    Root,
    Leaf,
}

/// `id_hash` eines Blatt-KEK: Blattnummer als `u16` LE, Rest null.
pub(crate) fn leaf_id(nr: u16) -> [u8; 16] {
    u128::from(nr).to_le_bytes()
}

/// Geliehene Sicht auf einen Eintrag.
pub(crate) struct Entry<'a> {
    pub(crate) kind: u8,
    pub(crate) dek_id: u32,
    pub(crate) id_hash: [u8; 16],
    pub(crate) key: &'a [u8; 32],
    pub(crate) created_epoch: u64,
}

fn parse_entry(raw: &[u8]) -> Result<Entry<'_>> {
    let key = raw
        .get(24..)
        .and_then(|r| r.first_chunk::<32>())
        .ok_or(CryptoError::IntegrityViolation)?;
    let [kind, flags, r0, r1] = take::<4>(raw, 0)?;
    // Alle übrigen Bits sind reserviert.
    if flags != ENTRY_ACTIVE {
        return Err(CryptoError::IntegrityViolation);
    }
    if r0 != 0 || r1 != 0 {
        return Err(CryptoError::IntegrityViolation);
    }
    Ok(Entry {
        kind,
        dek_id: u32::from_le_bytes(take(raw, 4)?),
        id_hash: take(raw, 8)?,
        key,
        created_epoch: u64::from_le_bytes(take(raw, 56)?),
    })
}

fn write_entry(raw: &mut [u8], entry: &Entry<'_>) -> Result<()> {
    put(raw, 0, &[entry.kind, ENTRY_ACTIVE, 0, 0])?;
    put(raw, 4, &entry.dek_id.to_le_bytes())?;
    put(raw, 8, &entry.id_hash)?;
    put(raw, 24, entry.key)?;
    put(raw, 56, &entry.created_epoch.to_le_bytes())
}

/// Klartexttabelle im Tresor.
pub(crate) struct KeyTable {
    /// `None` bei null Einträgen: Regionen ohne Bytes gibt es nicht, ein leeres Blatt schon.
    region: Option<LockedRegion>,
}

impl KeyTable {
    pub(crate) fn empty() -> Self {
        Self { region: None }
    }

    fn zeroed(count: usize, policy: VaultPinPolicy) -> Result<Self> {
        if count == 0 {
            return Ok(Self::empty());
        }
        let len = count
            .checked_mul(ENTRY_LEN)
            .ok_or_else(|| CryptoError::InvalidLength("Schlüsseltabelle".to_string()))?;
        Ok(Self {
            region: Some(LockedRegion::new(len, policy).map_err(vault_error)?),
        })
    }

    pub(crate) fn status(&self) -> VaultLockStatus {
        self.region
            .as_ref()
            .map_or(VaultLockStatus::Locked, LockedRegion::status)
    }

    pub(crate) fn len(&self) -> usize {
        self.bytes().len() / ENTRY_LEN
    }

    pub(crate) fn bytes(&self) -> &[u8] {
        match &self.region {
            Some(region) => region.as_slice(),
            None => &[],
        }
    }

    fn bytes_mut(&mut self) -> &mut [u8] {
        match &mut self.region {
            Some(region) => region.as_mut_slice(),
            None => &mut [],
        }
    }

    pub(crate) fn entries(&self) -> impl Iterator<Item = Result<Entry<'_>>> {
        self.bytes().chunks_exact(ENTRY_LEN).map(parse_entry)
    }

    pub(crate) fn find(
        &self,
        mut wanted: impl FnMut(&Entry<'_>) -> bool,
    ) -> Result<Option<Entry<'_>>> {
        for entry in self.entries() {
            let entry = entry?;
            if wanted(&entry) {
                return Ok(Some(entry));
            }
        }
        Ok(None)
    }

    /// Zahl der Blatt-KEKs.
    pub(crate) fn leaf_count(&self) -> Result<u16> {
        let mut count = 0u16;
        for entry in self.entries() {
            if entry?.kind == KIND_LEAF_KEK {
                count = count
                    .checked_add(1)
                    .ok_or(CryptoError::IntegrityViolation)?;
            }
        }
        Ok(count)
    }

    /// Eintrag mit dem KEK des Blatts `nr`.
    pub(crate) fn leaf_kek(&self, nr: u16) -> Result<Entry<'_>> {
        let id = leaf_id(nr);
        self.find(|e| e.kind == KIND_LEAF_KEK && e.id_hash == id)?
            .ok_or(CryptoError::IntegrityViolation)
    }

    /// Wurzel: genau ein Store-DEK, genau ein Signatur-Seed (`D-216`), Blätter lückenlos ab 0.
    /// Blatt: nur Subjekt-, Dokument- und Hold-DEKs. Kennungen und Namen sind eindeutig.
    fn validate(&self, role: Role) -> Result<()> {
        let (mut stores, mut seeds) = (0usize, 0usize);
        let mut ids = std::collections::BTreeSet::new();
        let mut names = std::collections::BTreeSet::new();
        let leaves = self.leaf_count()?;
        for entry in self.entries() {
            let e = entry?;
            match (role, e.kind) {
                (_, KIND_SUBJECT | KIND_DOCUMENT | KIND_HOLD) => {}
                (Role::Root, KIND_STORE) => stores += 1,
                (Role::Root, KIND_SIGNING_SEED) => seeds += 1,
                // Eindeutige Nummern unter `leaves` sind lückenlos.
                (Role::Root, KIND_LEAF_KEK)
                    if u128::from_le_bytes(e.id_hash) < u128::from(leaves) => {}
                _ => return Err(CryptoError::IntegrityViolation),
            }
            let is_seed = e.kind == KIND_SIGNING_SEED;
            if e.dek_id == 0
                || is_seed != (e.dek_id == SEED_DEK_ID)
                || !ids.insert(e.dek_id)
                || !names.insert((e.kind, e.id_hash))
            {
                return Err(CryptoError::IntegrityViolation);
            }
        }
        let leaves = usize::from(leaves);
        let complete = match role {
            Role::Root => {
                stores == 1
                    && seeds == 1
                    && leaves <= MAX_LEAVES
                    && self.len().saturating_sub(leaves) <= MAX_ROOT_ENTRIES
            }
            Role::Leaf => true,
        };
        if complete {
            Ok(())
        } else {
            Err(CryptoError::IntegrityViolation)
        }
    }

    /// Tabelle eines neuen Stores: Store-DEK und frischer Signatur-Seed.
    pub(crate) fn initial(
        store_dek: &[u8; 32],
        epoch: u64,
        policy: VaultPinPolicy,
    ) -> Result<Self> {
        let mut seed = Zeroizing::new([0u8; 32]);
        crate::zufall::fuellen(seed.as_mut_slice())?;
        let seed: &[u8; 32] = &seed;
        let entry = |kind, dek_id, key| Entry {
            kind,
            dek_id,
            id_hash: [0; 16],
            key,
            created_epoch: epoch,
        };
        Self::empty()
            .with_entry(&entry(KIND_STORE, 1, store_dek), policy)?
            .with_entry(&entry(KIND_SIGNING_SEED, SEED_DEK_ID, seed), policy)
    }

    /// Neue Tabelle mit einem zusätzlichen Eintrag am Ende.
    pub(crate) fn with_entry(&self, entry: &Entry<'_>, policy: VaultPinPolicy) -> Result<Self> {
        let count = self.len();
        if count >= MAX_SLOT_ENTRIES {
            return Err(CryptoError::InvalidLength("Schlüsseltabelle voll".into()));
        }
        let mut table = Self::zeroed(count + 1, policy)?;
        put(table.bytes_mut(), 0, self.bytes())?;
        let raw = table
            .bytes_mut()
            .get_mut(self.bytes().len()..)
            .ok_or_else(|| CryptoError::InvalidLength("Schlüsseltabelle".to_string()))?;
        write_entry(raw, entry)?;
        Ok(table)
    }

    /// Neue Tabelle mit je einem frischen DEK für `names` am Ende. Die Schlüssel entstehen
    /// einzeln und liegen nie gesammelt außerhalb des Tresors.
    pub(crate) fn with_new_deks(
        &self,
        kind: u8,
        names: &[([u8; 16], NonZeroU32)],
        epoch: u64,
        policy: VaultPinPolicy,
    ) -> Result<Self> {
        let count = self.len().saturating_add(names.len());
        if count > MAX_SLOT_ENTRIES {
            return Err(CryptoError::InvalidLength("Schlüsseltabelle voll".into()));
        }
        let mut table = Self::zeroed(count, policy)?;
        put(table.bytes_mut(), 0, self.bytes())?;
        let tail = table
            .bytes_mut()
            .get_mut(self.bytes().len()..)
            .ok_or_else(|| CryptoError::InvalidLength("Schlüsseltabelle".to_string()))?;
        for (raw, &(id_hash, dek_id)) in tail.chunks_exact_mut(ENTRY_LEN).zip(names) {
            let mut key = Zeroizing::new([0u8; 32]);
            crate::zufall::fuellen(key.as_mut_slice())?;
            let entry = Entry {
                kind,
                dek_id: dek_id.get(),
                id_hash,
                key: &key,
                created_epoch: epoch,
            };
            write_entry(raw, &entry)?;
        }
        Ok(table)
    }

    /// Neue Tabelle ohne alle Einträge aus `targets` (eine `LockedRegion`-Allokation).
    pub(crate) fn without_many(
        &self,
        targets: &BTreeSet<(u8, [u8; 16])>,
        policy: VaultPinPolicy,
    ) -> Result<Self> {
        let is_removed = |e: &Entry<'_>| targets.contains(&(e.kind, e.id_hash));
        let mut removed = 0usize;
        for entry in self.entries() {
            if is_removed(&entry?) {
                removed = removed.saturating_add(1);
            }
        }
        let mut table = Self::zeroed(self.len().saturating_sub(removed), policy)?;
        let mut kept = table.bytes_mut().chunks_exact_mut(ENTRY_LEN);
        for raw in self.bytes().chunks_exact(ENTRY_LEN) {
            if !is_removed(&parse_entry(raw)?) {
                kept.next()
                    .ok_or(CryptoError::IntegrityViolation)?
                    .copy_from_slice(raw);
            }
        }
        Ok(table)
    }

    /// Neue Tabelle ohne den Eintrag `(kind, id_hash)` (delegiert an [`Self::without_many`]).
    #[cfg(test)]
    pub(crate) fn without(
        &self,
        kind: u8,
        id_hash: &[u8; 16],
        policy: VaultPinPolicy,
    ) -> Result<Self> {
        let targets = BTreeSet::from([(kind, *id_hash)]);
        self.without_many(&targets, policy)
    }

    /// Neue Wurzel, in der das vorhandene Blatt `nr` den KEK `kek` hat. Der alte KEK fehlt darin.
    pub(crate) fn with_leaf_kek(
        &self,
        nr: u16,
        kek: &[u8; 32],
        epoch: u64,
        policy: VaultPinPolicy,
    ) -> Result<Self> {
        let old = self.leaf_kek(nr)?;
        let entry = Entry {
            kind: KIND_LEAF_KEK,
            dek_id: old.dek_id,
            id_hash: old.id_hash,
            key: kek,
            created_epoch: epoch,
        };
        let mut table = Self::zeroed(self.len(), policy)?;
        for (target, raw) in table
            .bytes_mut()
            .chunks_exact_mut(ENTRY_LEN)
            .zip(self.bytes().chunks_exact(ENTRY_LEN))
        {
            if parse_entry(raw)?.dek_id == entry.dek_id {
                write_entry(target, &entry)?;
            } else {
                target.copy_from_slice(raw);
            }
        }
        Ok(table)
    }
}

/// Unverschlüsselte Kopffelder eines Platzes.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SlotHead {
    pub(crate) store_id: [u8; 16],
    pub(crate) epoch_kek_id: u64,
    pub(crate) generation: u64,
    pub(crate) boot_epoch: u64,
    pub(crate) has_recovery: bool,
}

/// Physischer Platz einer Generation: `generation & 1`.
pub(crate) fn slot_index(generation: u64) -> u8 {
    u8::from(generation & 1 == 1)
}

pub(crate) fn other_index(index: u8) -> u8 {
    u8::from(index == 0)
}

pub(crate) fn slot_offset(index: u8) -> usize {
    if index == 0 {
        0
    } else {
        SLOT_LEN
    }
}

pub(crate) fn slot_bytes(file: &[u8], index: u8) -> Result<&[u8]> {
    let start = slot_offset(index);
    file.get(start..start + SLOT_LEN)
        .ok_or(CryptoError::IntegrityViolation)
}

fn cipher(kek: &[u8; 32]) -> Result<Aes256GcmSiv> {
    Aes256GcmSiv::new_from_slice(kek)
        .map_err(|_| CryptoError::Crypto("KEK-Initialisierung".to_string()))
}

fn commitment(kek: &[u8; 32], nonce: &[u8], header: &[u8], tag: &[u8]) -> blake3::Hash {
    let mut hasher = blake3::Hasher::new_keyed(kek);
    hasher.update(CMT_INFO);
    hasher.update(nonce);
    hasher.update(header);
    hasher.update(tag);
    let out = hasher.finalize();
    // Der Hasher hält den Schlüssel.
    hasher.zeroize();
    out
}

/// Kodiert und verschlüsselt einen Platz.
pub(crate) fn seal_slot(kek: &[u8; 32], head: &SlotHead, table: &KeyTable) -> Result<Vec<u8>> {
    let plain = table.bytes();
    let count = u32::try_from(table.len())
        .map_err(|_| CryptoError::InvalidLength("Eintragszahl".to_string()))?;
    let ct_len = u32::try_from(plain.len())
        .map_err(|_| CryptoError::InvalidLength("Tabellenlänge".to_string()))?;
    // Bis zur Verschlüsselung an Ort und Stelle steht hier Klartext.
    let mut out = Zeroizing::new(vec![0u8; SLOT_LEN]);
    put(&mut out, 0, &MAGIC)?;
    put(&mut out, 8, &VERSION.to_le_bytes())?;
    let mut flags = 0;
    if head.has_recovery {
        flags |= FLAG_HAS_RECOVERY;
    }
    if table.leaf_count()? > 0 {
        flags |= FLAG_HAS_OVERFLOW_SHARDS;
    }
    put(&mut out, 12, &[slot_index(head.generation), flags])?;
    put(&mut out, 16, &head.store_id)?;
    put(&mut out, 32, &head.epoch_kek_id.to_le_bytes())?;
    put(&mut out, 40, &head.generation.to_le_bytes())?;
    put(&mut out, 48, &count.to_le_bytes())?;
    put(&mut out, 52, &ct_len.to_le_bytes())?;
    put(&mut out, 56, &head.boot_epoch.to_le_bytes())?;
    let header: [u8; HEADER_LEN] = take(&out, 0)?;
    let mut nonce = [0u8; 12];
    crate::zufall::fuellen(&mut nonce)?;
    put(&mut out, HEADER_LEN, &nonce)?;
    put(&mut out, CT_OFFSET, plain)?;
    let body = out
        .get_mut(CT_OFFSET..CT_OFFSET + plain.len())
        .ok_or_else(|| CryptoError::InvalidLength("Tabelle zu groß".to_string()))?;
    let tag = cipher(kek)?
        .encrypt_in_place_detached(Nonce::from_slice(&nonce), &header, body)
        .map_err(|_| CryptoError::Encryption("subjects.kdb".to_string()))?;
    let commit = commitment(kek, &nonce, &header, &tag);
    put(&mut out, 76, commit.as_bytes())?;
    put(&mut out, TAG_OFFSET, &tag)?;
    let hash = blake3::hash(
        out.get(..HASH_OFFSET)
            .ok_or(CryptoError::IntegrityViolation)?,
    );
    put(&mut out, HASH_OFFSET, hash.as_bytes())?;
    Ok(std::mem::take(&mut *out))
}

/// Prüft Kopf, Prüfsumme und Commitment ohne Entschlüsselung.
///
/// `Ok(None)`: Der Platz ist leer, unvollständig oder gehört nicht zu `(store_id, epoch)`.
///
/// # Errors
/// `UnsupportedStoreVersion` bei intaktem Platz mit unbekannter Version oder unbekannten Flags.
fn check_slot(
    kek: &[u8; 32],
    slot: &[u8],
    index: u8,
    store_id: &[u8; 16],
    epoch: u64,
) -> Result<Option<SlotHead>> {
    if slot.len() != SLOT_LEN || take::<8>(slot, 0)? != MAGIC {
        return Ok(None);
    }
    let hashed = slot
        .get(..HASH_OFFSET)
        .ok_or(CryptoError::IntegrityViolation)?;
    if blake3::hash(hashed) != blake3::Hash::from_bytes(take(slot, HASH_OFFSET)?) {
        return Ok(None);
    }
    let [stored_index, flags, r0, r1] = take::<4>(slot, 12)?;
    if u32::from_le_bytes(take(slot, 8)?) != VERSION
        || flags & !(FLAG_HAS_RECOVERY | FLAG_HAS_OVERFLOW_SHARDS) != 0
    {
        return Err(CryptoError::Storage(
            ContextraError::UnsupportedStoreVersion {
                found: "keys/subjects.kdb mit unbekannter Version oder Flags".into(),
            },
        ));
    }
    let head = SlotHead {
        store_id: take(slot, 16)?,
        epoch_kek_id: u64::from_le_bytes(take(slot, 32)?),
        generation: u64::from_le_bytes(take(slot, 40)?),
        boot_epoch: u64::from_le_bytes(take(slot, 56)?),
        has_recovery: flags & FLAG_HAS_RECOVERY != 0,
    };
    let count = usize::try_from(u32::from_le_bytes(take(slot, 48)?))
        .map_err(|_| CryptoError::IntegrityViolation)?;
    let ct_len = usize::try_from(u32::from_le_bytes(take(slot, 52)?))
        .map_err(|_| CryptoError::IntegrityViolation)?;
    let pad_start = CT_OFFSET.saturating_add(ct_len);
    let well_formed = stored_index == index
        && slot_index(head.generation) == index
        && r0 == 0
        && r1 == 0
        && take::<4>(slot, 108)? == [0; 4]
        && &head.store_id == store_id
        && head.epoch_kek_id == epoch
        && count <= MAX_SLOT_ENTRIES
        && count.checked_mul(ENTRY_LEN) == Some(ct_len)
        && slot
            .get(pad_start..TAG_OFFSET)
            .is_some_and(|pad| pad.iter().all(|&b| b == 0));
    if !well_formed {
        return Ok(None);
    }
    let nonce: [u8; 12] = take(slot, HEADER_LEN)?;
    let header: [u8; HEADER_LEN] = take(slot, 0)?;
    let tag: [u8; 16] = take(slot, TAG_OFFSET)?;
    // `blake3::Hash` vergleicht in konstanter Zeit.
    if commitment(kek, &nonce, &header, &tag) != blake3::Hash::from_bytes(take(slot, 76)?) {
        return Ok(None);
    }
    Ok(Some(head))
}

/// Gültiger Platz einer Datei: `(Generation, Index)`. Innerhalb einer Epoche gilt in der Wurzel die
/// höhere Generation; in einem Blatt passt der KEK immer nur zu einem Platz.
pub(crate) fn active_slot(
    kek: &[u8; 32],
    file: &[u8],
    store_id: &[u8; 16],
    epoch: u64,
) -> Result<Option<(u64, u8)>> {
    let mut active: Option<(u64, u8)> = None;
    for index in [0u8, 1] {
        if let Some(head) = check_slot(kek, slot_bytes(file, index)?, index, store_id, epoch)? {
            if active.is_none_or(|(generation, _)| head.generation > generation) {
                active = Some((head.generation, index));
            }
        }
    }
    Ok(active)
}

/// Ob der Platz neben `index` vollständig genullt ist.
pub(crate) fn other_slot_is_zero(file: &[u8], index: u8) -> Result<bool> {
    Ok(slot_bytes(file, other_index(index))?
        .iter()
        .all(|&b| b == 0))
}

/// Entschlüsselt einen mit [`check_slot`] geprüften Platz direkt in den Tresor.
pub(crate) fn open_slot(
    kek: &[u8; 32],
    slot: &[u8],
    role: Role,
    policy: VaultPinPolicy,
) -> Result<KeyTable> {
    let count = usize::try_from(u32::from_le_bytes(take(slot, 48)?))
        .map_err(|_| CryptoError::IntegrityViolation)?;
    let mut table = KeyTable::zeroed(count, policy)?;
    let body = slot
        .get(CT_OFFSET..CT_OFFSET + table.bytes().len())
        .ok_or(CryptoError::IntegrityViolation)?;
    table.bytes_mut().copy_from_slice(body);
    let nonce: [u8; 12] = take(slot, HEADER_LEN)?;
    let header: [u8; HEADER_LEN] = take(slot, 0)?;
    let tag: [u8; 16] = take(slot, TAG_OFFSET)?;
    cipher(kek)?
        .decrypt_in_place_detached(
            Nonce::from_slice(&nonce),
            &header,
            table.bytes_mut(),
            Tag::from_slice(&tag),
        )
        .map_err(|_| CryptoError::IntegrityViolation)?;
    table.validate(role)?;
    let [flags] = take::<1>(slot, 13)?;
    if (flags & FLAG_HAS_OVERFLOW_SHARDS != 0) != (table.leaf_count()? > 0) {
        return Err(CryptoError::IntegrityViolation);
    }
    Ok(table)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reserviertes_flag_bit_eines_eintrags_wird_abgelehnt() {
        let mut raw = [0u8; ENTRY_LEN];
        let entry = Entry {
            kind: KIND_HOLD,
            dek_id: 7,
            id_hash: [1; 16],
            key: &[2; 32],
            created_epoch: 1,
        };
        write_entry(&mut raw, &entry).unwrap();
        assert_eq!(raw[1], ENTRY_ACTIVE);
        assert!(parse_entry(&raw).is_ok());
        for bit in 1..8 {
            let mut bad = raw;
            bad[1] |= 1 << bit;
            assert!(parse_entry(&bad).is_err(), "Bit {bit}");
        }
    }

    #[test]
    fn without_many_und_without_entfernen_nur_ziel_eintraege() {
        let policy = VaultPinPolicy::DegradeIfDenied;
        let names = [
            ([1u8; 16], NonZeroU32::new(10).unwrap()),
            ([2u8; 16], NonZeroU32::new(11).unwrap()),
            ([3u8; 16], NonZeroU32::new(12).unwrap()),
        ];
        let table = KeyTable::empty()
            .with_new_deks(KIND_SUBJECT, &names, 1, policy)
            .unwrap();
        assert_eq!(table.len(), 3);

        let one_less = table.without(KIND_SUBJECT, &[2u8; 16], policy).unwrap();
        assert_eq!(one_less.len(), 2);
        assert!(one_less.find(|e| e.id_hash == [2u8; 16]).unwrap().is_none());
        assert!(one_less.find(|e| e.id_hash == [1u8; 16]).unwrap().is_some());
        assert!(one_less.find(|e| e.id_hash == [3u8; 16]).unwrap().is_some());

        let targets = BTreeSet::from([
            (KIND_SUBJECT, [1u8; 16]),
            (KIND_SUBJECT, [3u8; 16]),
            (KIND_DOCUMENT, [2u8; 16]),
        ]);
        let filtered = table.without_many(&targets, policy).unwrap();
        assert_eq!(filtered.len(), 1);
        assert!(filtered.find(|e| e.id_hash == [2u8; 16]).unwrap().is_some());
        assert!(filtered.find(|e| e.id_hash == [1u8; 16]).unwrap().is_none());
        assert!(filtered.find(|e| e.id_hash == [3u8; 16]).unwrap().is_none());
    }
}
