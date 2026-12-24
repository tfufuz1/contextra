//! `MANIFEST` v3 in Bytes, für Tests ohne Zugriff auf den Store. Bewusst ein zweiter Leser nach
//! `docs/SPEC-IMPL-DR1.md` §2.3 statt des eigenen: So fällt auf, wenn Doku und Code auseinandergehen.
//! Nur unverschlüsselte Stores.

use std::collections::BTreeSet;
use std::path::Path;

const LENGTH: usize = 16;
const NEXT_SST_ID: usize = 56;
const RETIRED_HWM_SEQ: usize = 64;
const SST_COUNT: usize = 128;
const SST_TABLE: usize = 136;
const SST_ENTRY_LEN: usize = 56;
const TRAILER_LEN: usize = 64;
const HASH_LEN: usize = 32;

pub struct ManifestFile(Vec<u8>);

impl ManifestFile {
    pub fn read(dir: &Path) -> Self {
        Self::parse(std::fs::read(dir.join("MANIFEST")).unwrap())
    }

    pub fn parse(bytes: Vec<u8>) -> Self {
        assert_eq!(&bytes[..8], b"CMAN0003");
        let (content, hash) = bytes.split_at(bytes.len() - HASH_LEN);
        assert_eq!(blake3::hash(content).as_bytes(), hash);
        let file = Self(bytes);
        assert_eq!(file.u64(LENGTH), file.0.len() as u64);
        file
    }

    fn u64(&self, at: usize) -> u64 {
        u64::from_le_bytes(self.0[at..at + 8].try_into().unwrap())
    }

    fn set(&mut self, at: usize, value: u64) {
        self.0[at..at + 8].copy_from_slice(&value.to_le_bytes());
    }

    fn sst_count(&self) -> usize {
        u32::from_le_bytes(self.0[SST_COUNT..SST_COUNT + 4].try_into().unwrap()) as usize
    }

    pub fn sst_names(&self) -> BTreeSet<String> {
        (0..self.sst_count())
            .map(|i| sst_name(self.u64(SST_TABLE + i * SST_ENTRY_LEN)))
            .collect()
    }

    /// So weit decken die SSTables alles ab.
    pub fn retired_hwm_seq(&self) -> u64 {
        self.u64(RETIRED_HWM_SEQ)
    }

    pub fn set_retired_hwm_seq(&mut self, seq: u64) {
        self.set(RETIRED_HWM_SEQ, seq);
    }

    /// Kennung für die nächste SSTable.
    pub fn next_sst_id(&self) -> u64 {
        self.u64(NEXT_SST_ID)
    }

    /// Trägt eine SSTable mit dem Inhalt `sst` und der nächsten Kennung ein.
    pub fn add_sst(&mut self, sst: &[u8]) {
        let (id, count) = (self.next_sst_id(), self.sst_count());
        let mut entry = Vec::with_capacity(SST_ENTRY_LEN);
        entry.extend_from_slice(&id.to_le_bytes());
        entry.extend_from_slice(&(sst.len() as u64).to_le_bytes());
        entry.extend_from_slice(&0u64.to_le_bytes());
        entry.extend_from_slice(blake3::hash(sst).as_bytes());
        let at = SST_TABLE + count * SST_ENTRY_LEN;
        self.0.splice(at..at, entry);
        self.0[SST_COUNT..SST_COUNT + 4].copy_from_slice(&(count as u32 + 1).to_le_bytes());
        self.set(NEXT_SST_ID, id + 1);
    }

    /// Schreibt die Datei mit passender Länge und passendem Digest zurück.
    pub fn write(mut self, dir: &Path) {
        self.set(LENGTH, self.0.len() as u64);
        let content = self.0.len() - HASH_LEN;
        assert!(self.0[content - (TRAILER_LEN - HASH_LEN)..content]
            .iter()
            .all(|b| *b == 0));
        let hash = blake3::hash(&self.0[..content]);
        self.0[content..].copy_from_slice(hash.as_bytes());
        std::fs::write(dir.join("MANIFEST"), &self.0).unwrap();
    }
}

pub fn sst_name(id: u64) -> String {
    format!("sst-{id:016x}.sst")
}
