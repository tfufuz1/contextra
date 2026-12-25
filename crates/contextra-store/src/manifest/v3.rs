//! # `MANIFEST` v3 (`B-534`, `DR1-12`)
//!
//! Eine Datei, vollständig geschrieben und durch `rename` ersetzt. Es gibt kein Anhängen und
//! kein abgerissenes Ende: Entweder stimmt der Digest über die ganze Datei, oder das Öffnen
//! scheitert. Eine SSTable kommt nur über einen [`DurableFileWitness`] hinein (`INV-PUB-1`).
//!
//! Aufbau, alles little-endian:
//!
//! | Offset | Länge | Feld |
//! | --- | --- | --- |
//! | 0 | 8 | `CMAN0003` |
//! | 8 | 4 | `store_format` = 8 |
//! | 12 | 4 | `manifest_version` = 3 |
//! | 16 | 8 | Dateilänge |
//! | 24 | 8 | `generation`, ab 1 |
//! | 32 | 16 | `store_id` |
//! | 48 | 4 | `profile_id` |
//! | 52 | 4 | `incompat_flags` |
//! | 56 | 8 | `next_sst_id`, ab 1 |
//! | 64 | 8 | `checkpoint.retired_hwm_seq`: So weit decken die SSTables alles ab |
//! | 72 | 4 | `checkpoint.min_replay_seg_id` |
//! | 76 | 4 | Segment der bestätigten WAL-Grenze |
//! | 80 | 8 | `checkpoint.min_replay_offset` |
//! | 88 | 8 | Offset der bestätigten WAL-Grenze |
//! | 96 | 16 | `checkpoint.anchor_tag` |
//! | 112 | 8 | `epoch_kek_id`, 0 = kein Schlüsselregister |
//! | 120 | 8 | `clock_hwm_unix_ms`: höchste je veröffentlichte Uhrzeit |
//! | 128 | 4 | Zahl der SSTables |
//! | 132 | 4 | Zahl der Erweiterungen |
//! | 136 | 56 je Datei | `sst_id u64`, `file_len u64`, `oldest_tombstone_unix_ms u64`, BLAKE3-Digest |
//! | … | 8 + n je Erweiterung | `tag u16`, `flags u16`, `len u32`, Wert |
//! | Ende − 64 | 32 | MAC über alles davor, ohne Schlüssel null |
//! | Ende − 32 | 32 | BLAKE3 über alles davor |

use std::collections::BTreeSet;
use std::io::ErrorKind;
use std::num::NonZeroU64;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use contextra_ports::{Vfs, VfsFile, VfsOpenOptions};
use contextra_types::{
    CommitSeq, ContextraError, PoisonCauseKind, ProfileId, Result, SegmentCorruptDetail,
};

use crate::io_seam::{IoWriteCategory, StoreIo};
use crate::wal::mfw5::{WalCheckpoint, MFW5_HEADER_LEN};

const MAGIC: [u8; 8] = *b"CMAN0003";
const STORE_FORMAT: u32 = 8;
const MANIFEST_VERSION: u32 = 3;
pub(crate) const FILE_NAME: &str = "MANIFEST";

const FIXED_LEN: usize = 136;
const SST_ENTRY_LEN: usize = 56;
const EXT_HEADER_LEN: usize = 8;
const MAC_LEN: usize = 32;
const TRAILER_LEN: usize = 64;
const MIN_LEN: usize = FIXED_LEN + TRAILER_LEN;
/// Mehr liest das Öffnen nie in den Speicher, und mehr schreibt niemand.
const MAX_LEN: usize = 16 * 1024 * 1024;
const MAX_SST_ENTRIES: usize = 65_536;
const MAX_EXTENSIONS: usize = 4_096;

const INCOMPAT_SINGLE_TRUTH_8R: u32 = 0x0001;
const INCOMPAT_ENCRYPTED: u32 = 0x0002;
pub(crate) const INCOMPAT_DOC_DEK: u32 = 0x0004;
pub(crate) const INCOMPAT_SEALED_SINCE_GENESIS: u32 = 0x0008;
const KNOWN_INCOMPAT: u32 = INCOMPAT_SINGLE_TRUTH_8R
    | INCOMPAT_ENCRYPTED
    | INCOMPAT_DOC_DEK
    | INCOMPAT_SEALED_SINCE_GENESIS;
/// Ende des Felds `incompat_flags`.
const FLAGS_END: usize = 56;

/// Ein Leser, der die Erweiterung nicht kennt, darf den Store nicht öffnen.
const EXT_CRITICAL: u16 = 0x0001;
/// Verweise auf ersetzbare Indexdateien. Sie müssen im `MANIFEST` stehen, weil der Löschlauf
/// jede unbekannte Datei als Rest wertet (`D-222` Nr. 3).
pub(crate) const EXT_DERIVED_FILES: u16 = 0x0001;
/// Erweiterungen, die dieser Stand schreibt und versteht. Alle sind zwingend.
const KNOWN_EXTENSIONS: &[u16] = &[EXT_DERIVED_FILES];

pub(super) fn corrupt(reason: impl Into<Box<str>>) -> ContextraError {
    ContextraError::SegmentCorrupt(Box::new(SegmentCorruptDetail {
        file: FILE_NAME.into(),
        block: 0,
        reason: reason.into(),
    }))
}

pub(super) fn unsupported(found: impl Into<Box<str>>) -> ContextraError {
    ContextraError::UnsupportedStoreVersion {
        found: found.into(),
    }
}

fn is_no_space(error: &ContextraError) -> bool {
    matches!(error, ContextraError::Io(io)
        if crate::io_seam::is_enospc_io(io) || io.kind() == ErrorKind::QuotaExceeded)
}

// ───────────────────────────── Dauerhaftes Anlegen ─────────────────────────────

/// Fehler beim Anlegen einer Datei samt Folge für den Store.
///
/// `poison == None` heißt: Das Ziel ist unberührt, ein neuer Versuch mit einer neuen Datei ist
/// erlaubt (volle Platte). Sonst ist der Zustand des Datenträgers unbekannt; der Aufrufer
/// vergiftet den Store, statt zu wiederholen.
#[derive(Debug)]
pub(crate) struct DurableWriteError {
    pub(crate) error: ContextraError,
    pub(crate) poison: Option<PoisonCauseKind>,
}

impl DurableWriteError {
    fn untouched(error: ContextraError) -> Self {
        Self {
            error,
            poison: None,
        }
    }

    fn poisoned(error: ContextraError, cause: PoisonCauseKind) -> Self {
        Self {
            error,
            poison: Some(cause),
        }
    }

    /// Fehler vor dem `rename`: Fehlender Platz betrifft nur die Temp-Datei, die verworfen wird.
    fn before_rename(error: std::io::Error, cause: PoisonCauseKind) -> Self {
        let error = ContextraError::Io(error);
        if is_no_space(&error) {
            Self::untouched(error)
        } else {
            Self::poisoned(error, cause)
        }
    }
}

/// Schreibt eine neue Datei und bildet dabei ihren Digest.
///
/// Der Digest entsteht aus den Bytes, die an das Dateisystem gehen. Läse man die Datei dafür
/// zurück, bestätigte er auch, was die Platte falsch gespeichert hat.
pub(crate) struct DurableFileWriter {
    vfs: Arc<dyn Vfs>,
    final_path: PathBuf,
    /// `None` nach dem `rename`: Dann gibt es keine Temp-Datei mehr, die `Drop` entfernen dürfte.
    tmp: Option<PathBuf>,
    file: Option<Box<dyn VfsFile>>,
    len: u64,
    hasher: blake3::Hasher,
}

impl DurableFileWriter {
    pub(crate) fn create(
        vfs: Arc<dyn Vfs>,
        final_path: &Path,
    ) -> std::result::Result<Self, DurableWriteError> {
        Self::create_at(vfs, final_path, crate::io_seam::temp_path_for(final_path))
    }

    /// Wie [`Self::create`] mit vorgegebenem Temp-Namen: Das Löschjournal vermerkt ihn, bevor
    /// die Datei entsteht (`B-571`).
    pub(crate) fn create_at(
        vfs: Arc<dyn Vfs>,
        final_path: &Path,
        tmp: PathBuf,
    ) -> std::result::Result<Self, DurableWriteError> {
        let options = VfsOpenOptions {
            write: true,
            create_new: true,
            ..VfsOpenOptions::default()
        };
        let file = vfs
            .open(&tmp, &options)
            .map_err(DurableWriteError::untouched)?;
        Ok(Self {
            vfs,
            final_path: final_path.to_path_buf(),
            tmp: Some(tmp),
            file: Some(file),
            len: 0,
            hasher: blake3::Hasher::new(),
        })
    }

    /// Hängt `data` an. Nach einem Fehler ist der Schreiber verbraucht: Ein `fsync` darauf
    /// könnte Erfolg für Bytes melden, die der Kern schon verworfen hat.
    pub(crate) fn write(&mut self, data: &[u8]) -> std::result::Result<(), DurableWriteError> {
        let Some(file) = self.file.take() else {
            return Err(Self::spent());
        };
        let mut rest = data;
        let mut offset = self.len;
        while !rest.is_empty() {
            let written = match file.write_at_dontcache(rest, offset) {
                Ok(0) => Err(std::io::Error::new(
                    ErrorKind::WriteZero,
                    "write_at wrote 0 bytes",
                )),
                other => other,
            }
            .map_err(|error| {
                DurableWriteError::before_rename(error, PoisonCauseKind::WriteFailed)
            })?;
            rest = rest.get(written..).unwrap_or_default();
            offset = offset.saturating_add(written as u64);
        }
        self.hasher.update(data);
        self.len = offset;
        self.file = Some(file);
        Ok(())
    }

    fn spent() -> DurableWriteError {
        let cause = PoisonCauseKind::WriteFailed;
        DurableWriteError::poisoned(ContextraError::Poisoned { cause }, cause)
    }

    /// `fsync`, `rename`, `sync_dir`, jeweils genau einmal.
    pub(crate) fn seal(mut self) -> std::result::Result<DurableFileWitness, DurableWriteError> {
        let (Some(file), Some(tmp)) = (self.file.take(), self.tmp.clone()) else {
            return Err(Self::spent());
        };
        crate::io_seam::sync_written(file.as_ref(), true).map_err(|error| {
            DurableWriteError::before_rename(error, PoisonCauseKind::FsyncFailed)
        })?;
        // Erst danach liest jemand die Datei über `O_DIRECT`; gemischt mit gepufferten Seiten
        // wäre das undefiniert.
        if let Err(error) = file.advise_dontneed(0, self.len) {
            tracing::debug!(%error, "fadvise(dontneed) nach dem Versiegeln gescheitert");
        }
        // Windows benennt keine offene Datei um.
        drop(file);
        self.vfs
            .rename(&tmp, &self.final_path)
            .map_err(|error| DurableWriteError::poisoned(error, PoisonCauseKind::WriteFailed))?;
        self.tmp = None;
        self.vfs
            .sync_dir(crate::io_seam::parent_dir(&self.final_path))
            .map_err(|error| {
                DurableWriteError::poisoned(
                    crate::io_seam::wrap_replaced_sync_open(&self.final_path, error),
                    PoisonCauseKind::FsyncFailed,
                )
            })?;
        Ok(DurableFileWitness {
            path: std::mem::take(&mut self.final_path),
            len: self.len,
            digest: *self.hasher.finalize().as_bytes(),
        })
    }
}

impl Drop for DurableFileWriter {
    fn drop(&mut self) {
        self.file = None;
        if let Some(tmp) = &self.tmp {
            if let Err(error) = self.vfs.remove_file(tmp) {
                tracing::debug!(%error, "Temp-Datei bleibt bis zum nächsten Öffnen liegen");
            }
        }
    }
}

/// Beleg, dass Inhalt und Name einer Datei dauerhaft sind (`INV-PUB-1`).
///
/// Entsteht nur in [`DurableFileWriter::seal`]. Kein `Clone`: Ein Beleg veröffentlicht eine
/// Datei genau einmal.
#[derive(Debug)]
#[must_use = "ohne Veröffentlichung im MANIFEST gilt die Datei als Waise"]
pub(crate) struct DurableFileWitness {
    path: PathBuf,
    len: u64,
    digest: [u8; 32],
}

// ───────────────────────────── Inhalt ─────────────────────────────

/// Dateiname einer SSTable.
pub(crate) fn sst_file_name(sst_id: u64) -> String {
    format!("sst-{sst_id:016x}.sst")
}

/// Kennung zu einem Dateinamen; `None` für jede andere Schreibweise.
pub(crate) fn parse_sst_file_name(name: &str) -> Option<u64> {
    let hex = name.strip_prefix("sst-")?.strip_suffix(".sst")?;
    let canonical = hex.len() == 16
        && hex
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    if !canonical {
        return None;
    }
    hex.bytes().try_fold(0u64, |acc, b| {
        let digit = char::from(b).to_digit(16)?;
        acc.checked_mul(16)?.checked_add(u64::from(digit))
    })
}

/// Eine lebende SSTable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SstEntry {
    sst_id: u64,
    file_len: u64,
    /// Frühester Zeitpunkt, zu dem ein Grabstein oder eine Überschreibung dieser Datei
    /// entstanden sein kann; 0, wenn sie nichts Älteres verdeckt. Daraus folgt die Löschfrist
    /// (`DR1-13`, `B-593`).
    pub(crate) oldest_tombstone_unix_ms: u64,
    digest: [u8; 32],
}

impl SstEntry {
    pub(crate) fn file_name(&self) -> String {
        sst_file_name(self.sst_id)
    }
}

/// Stelle im WAL: Segment, dann Byte-Offset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct WalPosition {
    pub(crate) seg_id: u32,
    pub(crate) offset: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Extension {
    tag: u16,
    flags: u16,
    value: Vec<u8>,
}

/// Schlüssel des Datei-MAC, aus dem Store-DEK abgeleitet (`CTX-MAN-MAC-V3`).
#[derive(Clone)]
pub(crate) struct ManifestMacKey([u8; 32]);

impl ManifestMacKey {
    pub(crate) fn new(derived: [u8; 32]) -> Self {
        Self(derived)
    }
}

/// Eine geprüfte Generation des `MANIFEST`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ManifestV3 {
    generation: u64,
    store_id: [u8; 16],
    profile: ProfileId,
    encrypted: bool,
    doc_dek: bool,
    sealed_since_genesis: bool,
    next_sst_id: u64,
    checkpoint: WalCheckpoint,
    confirmed: WalPosition,
    epoch_kek_id: Option<NonZeroU64>,
    /// Höchste je veröffentlichte Uhrzeit. Fristen laufen damit auch auf Geräten weiter, deren
    /// Uhr nach dem Einschalten bei null beginnt (`INV-CLOCK-1`).
    pub(crate) clock_hwm_unix_ms: u64,
    ssts: Vec<SstEntry>,
    extensions: Vec<Extension>,
}

impl ManifestV3 {
    /// Eindeutige 16-Byte-Kennung dieses Stores (`store_id`).
    pub(crate) fn store_id(&self) -> [u8; 16] {
        self.store_id
    }

    /// Im `MANIFEST` verankerte Schlüssel-Epoche (`0`, solange kein Schlüsselregister verankert ist).
    pub(crate) fn epoch_kek_id(&self) -> u64 {
        self.epoch_kek_id.map_or(0, NonZeroU64::get)
    }

    /// `true`, wenn der Store Dokument-DEKs führt (`INCOMPAT_DOC_DEK`).
    pub(crate) fn doc_dek(&self) -> bool {
        self.doc_dek
    }

    /// `true`, wenn der Store ab Generation 1 strikt versiegelt angelegt wurde
    /// (`INCOMPAT_SEALED_SINCE_GENESIS`).
    pub(crate) fn sealed_since_genesis(&self) -> bool {
        self.sealed_since_genesis
    }

    /// Ab hier spielt die Recovery das WAL ein; `retired_hwm_seq` steht vollständig in SSTables.
    pub(crate) fn checkpoint(&self) -> WalCheckpoint {
        self.checkpoint
    }

    /// Lebende SSTables, aufsteigend nach Kennung.
    pub(crate) fn ssts(&self) -> &[SstEntry] {
        &self.ssts
    }

    /// Wert einer Erweiterung.
    pub(crate) fn extension(&self, tag: u16) -> Option<&[u8]> {
        self.extensions
            .iter()
            .find(|e| e.tag == tag)
            .map(|e| e.value.as_slice())
    }

    /// Bis hierhin war das WAL mit `fsync` bestätigt, als diese Generation entstand (`B-551`).
    ///
    /// Ein defekter Frame davor ist Schaden, nie ein abgerissenes Ende; endet das WAL davor,
    /// fehlt ein Stück. Offset 0 heißt, dass in diesem Segment noch nichts bestätigt war: Es ist
    /// dann vielleicht noch gar nicht angelegt. Was nach dieser Generation bestätigt wurde, weiß
    /// nur das WAL selbst.
    pub(crate) fn confirmed_wal(&self) -> WalPosition {
        let WalPosition { seg_id, offset } = self.confirmed;
        let holds_frames = offset > MFW5_HEADER_LEN as u64;
        WalPosition {
            seg_id,
            offset: if holds_frames { offset } else { 0 },
        }
    }

    /// Prüft Vorhandensein und Länge aller SSTables. Den Inhalt prüft der Leser je Block; den
    /// Digest braucht erst die Vollprüfung (`B-504`).
    ///
    /// # Errors
    /// `SegmentCorrupt` nennt die erste Datei, die fehlt oder abweicht.
    pub(crate) fn verify_ssts(&self, vfs: &dyn Vfs, dir: &Path) -> Result<()> {
        self.ssts
            .iter()
            .try_for_each(|entry| verify_sst(entry, vfs, dir))
    }

    fn validate(&self) -> std::result::Result<(), &'static str> {
        let start = self.checkpoint.min_replay_offset;
        let ascending = |ids: &[u64]| ids.windows(2).all(|w| w.first() < w.last());
        let ids: Vec<u64> = self.ssts.iter().map(|e| e.sst_id).collect();
        let tags: Vec<u64> = self.extensions.iter().map(|e| u64::from(e.tag)).collect();
        let checks = [
            (self.generation >= 1, "generation ist 0"),
            (self.store_id != [0; 16], "store_id fehlt"),
            (
                !self.doc_dek || self.encrypted,
                "DOC_DEK setzt Verschlüsselung voraus",
            ),
            (
                !self.sealed_since_genesis || self.doc_dek,
                "SEALED_SINCE_GENESIS setzt DOC_DEK voraus",
            ),
            (
                start == 0 || start >= MFW5_HEADER_LEN as u64,
                "WAL-Schnitt liegt im Segmentkopf",
            ),
            (
                self.confirmed >= checkpoint_position(&self.checkpoint),
                "bestätigte WAL-Grenze liegt vor dem Schnitt",
            ),
            (
                self.ssts
                    .iter()
                    .all(|e| e.sst_id >= 1 && e.sst_id < self.next_sst_id && e.file_len > 0),
                "SSTable mit unzulässiger Kennung oder Länge",
            ),
            // Bei 0 fiele ein Stempel mit „kein Grabstein“ zusammen.
            (self.clock_hwm_unix_ms >= 1, "Uhrzeit fehlt"),
            (
                self.ssts
                    .iter()
                    .all(|e| e.oldest_tombstone_unix_ms <= self.clock_hwm_unix_ms),
                "Grabstein aus der Zukunft",
            ),
            (self.next_sst_id >= 1, "next_sst_id ist 0"),
            (ascending(&ids), "SSTables nicht streng aufsteigend"),
            (ascending(&tags), "Erweiterungen nicht streng aufsteigend"),
            (
                self.extensions
                    .iter()
                    .all(|e| e.flags & EXT_CRITICAL == 0 || KNOWN_EXTENSIONS.contains(&e.tag)),
                "zwingende Erweiterung ist unbekannt",
            ),
            (self.ssts.len() <= MAX_SST_ENTRIES, "zu viele SSTables"),
            (
                self.extensions.len() <= MAX_EXTENSIONS,
                "zu viele Erweiterungen",
            ),
        ];
        checks
            .iter()
            .find(|(ok, _)| !ok)
            .map_or(Ok(()), |(_, reason)| Err(*reason))
    }

    fn encode(&self, mac_key: Option<&ManifestMacKey>) -> Result<Vec<u8>> {
        self.validate().map_err(ContextraError::invalid_input)?;
        if self.encrypted != mac_key.is_some() {
            return Err(ContextraError::Internal(
                "MANIFEST: Verschlüsselungsstand und MAC-Schlüssel passen nicht zusammen".into(),
            ));
        }
        let extensions_len: usize = self
            .extensions
            .iter()
            .map(|e| EXT_HEADER_LEN.saturating_add(e.value.len()))
            .fold(0, usize::saturating_add);
        let total = MIN_LEN
            .saturating_add(self.ssts.len().saturating_mul(SST_ENTRY_LEN))
            .saturating_add(extensions_len);
        if total > MAX_LEN {
            return Err(ContextraError::limit_exceeded(MAX_LEN, "MANIFEST-Größe"));
        }
        let count = |n: usize| {
            u32::try_from(n).map_err(|_| ContextraError::limit_exceeded(MAX_LEN, "MANIFEST-Anzahl"))
        };
        let mut flags = INCOMPAT_SINGLE_TRUTH_8R;
        if self.encrypted {
            flags |= INCOMPAT_ENCRYPTED;
        }
        if self.doc_dek {
            flags |= INCOMPAT_DOC_DEK;
        }
        if self.sealed_since_genesis {
            flags |= INCOMPAT_SEALED_SINCE_GENESIS;
        }

        let mut out = Vec::with_capacity(total);
        out.extend_from_slice(&MAGIC);
        out.extend_from_slice(&STORE_FORMAT.to_le_bytes());
        out.extend_from_slice(&MANIFEST_VERSION.to_le_bytes());
        out.extend_from_slice(&(total as u64).to_le_bytes());
        out.extend_from_slice(&self.generation.to_le_bytes());
        out.extend_from_slice(&self.store_id);
        out.extend_from_slice(&u32::from(self.profile).to_le_bytes());
        out.extend_from_slice(&flags.to_le_bytes());
        out.extend_from_slice(&self.next_sst_id.to_le_bytes());
        out.extend_from_slice(&self.checkpoint.retired_hwm_seq.as_u64().to_le_bytes());
        out.extend_from_slice(&self.checkpoint.min_replay_seg_id.to_le_bytes());
        out.extend_from_slice(&self.confirmed.seg_id.to_le_bytes());
        out.extend_from_slice(&self.checkpoint.min_replay_offset.to_le_bytes());
        out.extend_from_slice(&self.confirmed.offset.to_le_bytes());
        out.extend_from_slice(&self.checkpoint.anchor_tag);
        out.extend_from_slice(&self.epoch_kek_id.map_or(0, NonZeroU64::get).to_le_bytes());
        out.extend_from_slice(&self.clock_hwm_unix_ms.to_le_bytes());
        out.extend_from_slice(&count(self.ssts.len())?.to_le_bytes());
        out.extend_from_slice(&count(self.extensions.len())?.to_le_bytes());
        for entry in &self.ssts {
            out.extend_from_slice(&entry.sst_id.to_le_bytes());
            out.extend_from_slice(&entry.file_len.to_le_bytes());
            out.extend_from_slice(&entry.oldest_tombstone_unix_ms.to_le_bytes());
            out.extend_from_slice(&entry.digest);
        }
        for ext in &self.extensions {
            out.extend_from_slice(&ext.tag.to_le_bytes());
            out.extend_from_slice(&ext.flags.to_le_bytes());
            out.extend_from_slice(&count(ext.value.len())?.to_le_bytes());
            out.extend_from_slice(&ext.value);
        }
        let mac = mac_key.map_or([0; MAC_LEN], |key| {
            *blake3::keyed_hash(&key.0, &out).as_bytes()
        });
        out.extend_from_slice(&mac);
        let hash = blake3::hash(&out);
        out.extend_from_slice(hash.as_bytes());
        Ok(out)
    }

    /// Reihenfolge: Kennung, Version und Länge, dann Digest, dann MAC, erst danach der Inhalt.
    /// So kostet eine gefälschte Länge weder Speicher noch Rechenzeit.
    fn decode(bytes: &[u8], mac_key: Option<&ManifestMacKey>) -> Result<Self> {
        check_magic(bytes)?;
        if bytes.len() < MIN_LEN || bytes.len() > MAX_LEN {
            return Err(corrupt(format!("unzulässige Länge {}", bytes.len())));
        }
        let mut head = Reader(bytes);
        head.take(MAGIC.len())?;
        let store_format = head.u32()?;
        let version = head.u32()?;
        if store_format != STORE_FORMAT || version != MANIFEST_VERSION {
            return Err(unsupported(format!(
                "MANIFEST v{version}, store_format={store_format}"
            )));
        }
        if head.u64()? != bytes.len() as u64 {
            return Err(corrupt("Dateilänge passt nicht zum Kopf"));
        }

        let (signed, hash) = bytes
            .split_last_chunk::<32>()
            .ok_or_else(|| corrupt("Digest fehlt"))?;
        // `blake3::Hash` vergleicht in konstanter Zeit.
        if blake3::hash(signed) != blake3::Hash::from(*hash) {
            return Err(corrupt("Digest stimmt nicht"));
        }
        let (body, mac) = signed
            .split_last_chunk::<MAC_LEN>()
            .ok_or_else(|| corrupt("MAC fehlt"))?;

        let mut r = Reader(body);
        r.take(24)?;
        let generation = r.u64()?;
        let store_id = r.array()?;
        let profile = ProfileId::try_from(r.u32()?).map_err(|_| corrupt("unbekanntes Profil"))?;
        let flags = r.u32()?;
        if flags & !KNOWN_INCOMPAT != 0 || flags & INCOMPAT_SINGLE_TRUTH_8R == 0 {
            return Err(unsupported(format!("MANIFEST v3, incompat={flags:#x}")));
        }
        let encrypted = flags & INCOMPAT_ENCRYPTED != 0;
        let doc_dek = flags & INCOMPAT_DOC_DEK != 0;
        let sealed_since_genesis = flags & INCOMPAT_SEALED_SINCE_GENESIS != 0;
        authenticate(body, mac, encrypted, mac_key)?;

        let next_sst_id = r.u64()?;
        let retired_hwm_seq = CommitSeq::from_wire(r.u64()?);
        let min_replay_seg_id = r.u32()?;
        let confirmed_seg = r.u32()?;
        let min_replay_offset = r.u64()?;
        let confirmed_offset = r.u64()?;
        let anchor_tag = r.array()?;
        let epoch_kek_id = NonZeroU64::new(r.u64()?);
        let clock_hwm_unix_ms = r.u64()?;
        let sst_count = r.count(MAX_SST_ENTRIES)?;
        let ext_count = r.count(MAX_EXTENSIONS)?;
        let least = sst_count
            .saturating_mul(SST_ENTRY_LEN)
            .saturating_add(ext_count.saturating_mul(EXT_HEADER_LEN));
        if least > r.0.len() {
            return Err(corrupt("Anzahl übersteigt die Dateilänge"));
        }
        let ssts = (0..sst_count)
            .map(|_| r.sst_entry())
            .collect::<Result<Vec<_>>>()?;
        let extensions = (0..ext_count)
            .map(|_| r.extension())
            .collect::<Result<Vec<_>>>()?;
        if !r.0.is_empty() {
            return Err(corrupt("überzählige Bytes"));
        }

        let manifest = Self {
            generation,
            store_id,
            profile,
            encrypted,
            doc_dek,
            sealed_since_genesis,
            next_sst_id,
            checkpoint: WalCheckpoint {
                min_replay_seg_id,
                min_replay_offset,
                anchor_tag,
                retired_hwm_seq,
            },
            confirmed: WalPosition {
                seg_id: confirmed_seg,
                offset: confirmed_offset,
            },
            epoch_kek_id,
            clock_hwm_unix_ms,
            ssts,
            extensions,
        };
        manifest.validate().map_err(corrupt)?;
        Ok(manifest)
    }
}

/// Prüft den MAC. Auch das fehlende Flag ist ein Fehler: Sonst ließe er sich durch Löschen des
/// Bits abschalten.
fn authenticate(
    body: &[u8],
    mac: &[u8; MAC_LEN],
    encrypted: bool,
    mac_key: Option<&ManifestMacKey>,
) -> Result<()> {
    let failure = match mac_key {
        Some(_) if !encrypted => "MANIFEST ist nicht authentifiziert, der Store aber verschlüsselt",
        None if encrypted => "MANIFEST ist authentifiziert, der Schlüssel fehlt",
        Some(key) if blake3::keyed_hash(&key.0, body) != blake3::Hash::from(*mac) => {
            "MANIFEST: MAC stimmt nicht (falscher Schlüssel oder verändert)"
        }
        None if *mac != [0; MAC_LEN] => return Err(corrupt("MAC ohne Verschlüsselung")),
        _ => return Ok(()),
    };
    Err(ContextraError::Crypto(failure.into()))
}

fn checkpoint_position(checkpoint: &WalCheckpoint) -> WalPosition {
    WalPosition {
        seg_id: checkpoint.min_replay_seg_id,
        offset: checkpoint.min_replay_offset,
    }
}

/// Bestände mit altem Manifest werden abgelehnt, nicht umgewandelt (Umschaltplan im Backlog).
/// Ein Leser von v2 lehnt seinerseits v3 ab: Er erwartet an Stelle 4 das Byte 2.
fn check_magic(bytes: &[u8]) -> Result<()> {
    if bytes.starts_with(&MAGIC) {
        Ok(())
    } else if bytes.starts_with(b"CMAN\x02") {
        Err(unsupported("MANIFEST v2 (CMAN)"))
    } else if bytes.starts_with(b"MFMN") {
        Err(unsupported("MANIFEST v1 (MFMN)"))
    } else if bytes.starts_with(b"CMAN") && bytes.len() >= MAGIC.len() {
        Err(unsupported("MANIFEST mit neuerer Kennung"))
    } else {
        Err(corrupt("unbekannte Kennung"))
    }
}

fn verify_sst(entry: &SstEntry, vfs: &dyn Vfs, dir: &Path) -> Result<()> {
    let name = entry.file_name();
    let fail = |reason: String| {
        ContextraError::SegmentCorrupt(Box::new(SegmentCorruptDetail {
            file: name.as_str().into(),
            block: 0,
            reason: reason.into(),
        }))
    };
    let path = dir.join(&name);
    if !vfs.exists(&path)? {
        return Err(fail("im MANIFEST genannt, Datei fehlt".into()));
    }
    let len = vfs.len(&path)?;
    if len != entry.file_len {
        return Err(fail(format!("Länge {len}, im MANIFEST {}", entry.file_len)));
    }
    Ok(())
}

pub(super) struct Reader<'a>(pub(super) &'a [u8]);

impl<'a> Reader<'a> {
    pub(super) fn remaining(&self) -> usize {
        self.0.len()
    }

    pub(super) fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let (head, tail) = self
            .0
            .split_at_checked(n)
            .ok_or_else(|| corrupt("Feld reicht über das Dateiende"))?;
        self.0 = tail;
        Ok(head)
    }

    pub(super) fn array<const N: usize>(&mut self) -> Result<[u8; N]> {
        let (head, tail) = self
            .0
            .split_first_chunk::<N>()
            .ok_or_else(|| corrupt("Feld reicht über das Dateiende"))?;
        self.0 = tail;
        Ok(*head)
    }

    pub(super) fn u16(&mut self) -> Result<u16> {
        Ok(u16::from_le_bytes(self.array()?))
    }

    pub(super) fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.array()?))
    }

    pub(super) fn u64(&mut self) -> Result<u64> {
        Ok(u64::from_le_bytes(self.array()?))
    }

    fn sst_entry(&mut self) -> Result<SstEntry> {
        Ok(SstEntry {
            sst_id: self.u64()?,
            file_len: self.u64()?,
            oldest_tombstone_unix_ms: self.u64()?,
            digest: self.array()?,
        })
    }

    fn extension(&mut self) -> Result<Extension> {
        let tag = self.u16()?;
        let flags = self.u16()?;
        if flags & EXT_CRITICAL != 0 && !KNOWN_EXTENSIONS.contains(&tag) {
            return Err(unsupported(format!(
                "MANIFEST v3 mit Erweiterung {tag:#06x}"
            )));
        }
        let len = self.count(MAX_LEN)?;
        Ok(Extension {
            tag,
            flags,
            value: self.take(len)?.to_vec(),
        })
    }

    pub(super) fn count(&mut self, max: usize) -> Result<usize> {
        match usize::try_from(self.u32()?) {
            Ok(n) if n <= max => Ok(n),
            _ => Err(corrupt("Anzahl über der Obergrenze")),
        }
    }
}

// ───────────────────────────── Veröffentlichung ─────────────────────────────

/// Änderungen, die gemeinsam oder gar nicht gelten.
#[derive(Debug, Default)]
pub(crate) struct ManifestEdit {
    added: Vec<(DurableFileWitness, u64)>,
    removed: BTreeSet<u64>,
    checkpoint: Option<WalCheckpoint>,
    confirmed: Option<WalPosition>,
    /// Epoche des Schlüsselregisters (`D-215`: nach `keys.hdr`, vor dem Nullen).
    epoch_kek_id: Option<NonZeroU64>,
    /// Schaltet `INCOMPAT_DOC_DEK` ein (v1→v2-Übernahme; setzt niemals `SEALED_SINCE_GENESIS`).
    enable_doc_dek: bool,
    extensions: Vec<(u16, Option<Vec<u8>>)>,
}

impl ManifestEdit {
    /// Nimmt eine versiegelte SSTable auf; `oldest_tombstone_unix_ms` ist 0 ohne Grabstein.
    pub(crate) fn add_sst(
        mut self,
        witness: DurableFileWitness,
        oldest_tombstone_unix_ms: u64,
    ) -> Self {
        self.added.push((witness, oldest_tombstone_unix_ms));
        self
    }

    /// Nimmt eine SSTable heraus. Die Datei selbst entfernt danach `pending-delete`.
    pub(crate) fn remove_sst(mut self, sst_id: u64) -> Self {
        self.removed.insert(sst_id);
        self
    }

    /// Wie [`Self::remove_sst`] für den Pfad einer lebenden SSTable.
    pub(crate) fn remove_file(self, path: &Path) -> Result<Self> {
        let name = path.file_name().and_then(|name| name.to_str());
        match name.and_then(parse_sst_file_name) {
            Some(sst_id) => Ok(self.remove_sst(sst_id)),
            None => Err(ContextraError::Internal(
                format!("MANIFEST: {} ist keine SSTable", path.display()).into(),
            )),
        }
    }

    /// Setzt den WAL-Schnitt; alles bis `retired_hwm_seq` muss in SSTables stehen.
    pub(crate) fn checkpoint(mut self, checkpoint: WalCheckpoint) -> Self {
        self.checkpoint = Some(checkpoint);
        self
    }

    /// Meldet, wie weit das WAL mit `fsync` bestätigt ist. Nie das nur Geschriebene angeben:
    /// Ein Absturz ließe den Store sonst als beschädigt gelten.
    pub(crate) fn confirmed_wal(mut self, end: WalPosition) -> Self {
        self.confirmed = Some(end);
        self
    }

    /// Ersetzt die Verweise auf Segmente und HNSW-Snapshots; `seq` ist der Stand, bis zu dem
    /// sie vollständig sind.
    pub(crate) fn artifacts(
        self,
        seq: CommitSeq,
        artifacts: &super::FusedFlushArtifacts,
    ) -> Result<Self> {
        let bytes = super::artifacts::encode(seq, artifacts)?;
        Ok(self.extension(EXT_DERIVED_FILES, Some(bytes)))
    }

    /// Verankert die Epoche des Schlüsselregisters; sie darf nie zurückgehen.
    pub(crate) fn epoch_kek_id(mut self, epoch: NonZeroU64) -> Self {
        self.epoch_kek_id = Some(epoch);
        self
    }

    /// Schaltet `INCOMPAT_DOC_DEK` für einen migrierten Store frei (`D-229`).
    /// Setzt **niemals** `INCOMPAT_SEALED_SINCE_GENESIS`.
    pub(crate) fn enable_doc_dek(mut self) -> Self {
        self.enable_doc_dek = true;
        self
    }

    /// Setzt eine Erweiterung aus [`KNOWN_EXTENSIONS`]; `None` entfernt sie.
    fn extension(mut self, tag: u16, value: Option<Vec<u8>>) -> Self {
        self.extensions.push((tag, value));
        self
    }
}

/// Einziger Schreiber des `MANIFEST` v3.
///
/// Nach einem Fehler mit unbekanntem Ausgang nimmt er nichts mehr an; der Aufrufer liest
/// [`ManifestStore::poison_cause`] und vergiftet den Store.
pub(crate) struct ManifestStore {
    io: StoreIo,
    dir: PathBuf,
    mac_key: Option<ManifestMacKey>,
    current: ManifestV3,
    /// Nächste freie Kennung, auch wenn die vergebenen noch unveröffentlicht sind.
    next_sst_id: u64,
    /// Vergeben, aber noch nicht veröffentlicht. Flush und Verdichtung laufen nebeneinander,
    /// die Reihenfolge der Veröffentlichung folgt nicht der Vergabe.
    allocated: BTreeSet<u64>,
    poison: Option<PoisonCauseKind>,
}

impl std::fmt::Debug for ManifestStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ManifestStore")
            .field("dir", &self.dir)
            .field("generation", &self.current.generation)
            .field("poison", &self.poison)
            .finish_non_exhaustive()
    }
}

/// Liest das `MANIFEST` in `dir`, ohne etwas zu verändern; `None`, wenn es fehlt.
///
/// # Errors
/// `UnsupportedStoreVersion` für ältere und neuere Stände, `SegmentCorrupt` bei Schaden,
/// `Crypto` bei falschem oder fehlendem Schlüssel.
pub(crate) fn load(
    vfs: &dyn Vfs,
    dir: &Path,
    mac_key: Option<&ManifestMacKey>,
) -> Result<Option<ManifestV3>> {
    match read_file(vfs, dir)? {
        Some(bytes) => ManifestV3::decode(&bytes, mac_key).map(Some),
        None => Ok(None),
    }
}

/// Liest die ganze Datei in den geprüften Größengrenzen; `None`, wenn sie fehlt.
fn read_file(vfs: &dyn Vfs, dir: &Path) -> Result<Option<Vec<u8>>> {
    let path = dir.join(FILE_NAME);
    if !vfs.exists(&path)? {
        return Ok(None);
    }
    // Kennung vor der Größe: Ein altes Manifest soll nicht als beschädigt gelten.
    check_format(vfs, dir)?;
    let file = vfs.open(&path, &VfsOpenOptions::read_only())?;
    let len = file.len().map_err(ContextraError::Io)?;
    let len = match usize::try_from(len) {
        Ok(len) if (MIN_LEN..=MAX_LEN).contains(&len) => len,
        _ => return Err(corrupt(format!("unzulässige Länge {len}"))),
    };
    let mut bytes = vec![0u8; len];
    if read_full(file.as_ref(), &mut bytes)? != len {
        return Err(corrupt("Datei kürzer als ihre gemeldete Länge"));
    }
    Ok(Some(bytes))
}

/// Kennung und Schlüssel-Epoche, ohne MAC gelesen (nur Digest geprüft). Sie wählen beim Öffnen
/// die Schlüssel, mit deren Store-DEK erst der MAC prüfbar ist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct KeyIdentity {
    pub(crate) store_id: [u8; 16],
    /// 0, solange keine Epoche verankert ist.
    pub(crate) epoch_kek_id: u64,
}

/// Liest [`KeyIdentity`]; `None`, wenn kein `MANIFEST` existiert.
///
/// # Errors
/// Wie [`load`] ohne den MAC.
pub(crate) fn peek_key_identity(vfs: &dyn Vfs, dir: &Path) -> Result<Option<KeyIdentity>> {
    let Some(bytes) = read_file(vfs, dir)? else {
        return Ok(None);
    };
    let (signed, hash) = bytes
        .split_last_chunk::<32>()
        .ok_or_else(|| corrupt("Digest fehlt"))?;
    if blake3::hash(signed) != blake3::Hash::from(*hash) {
        return Err(corrupt("Digest stimmt nicht"));
    }
    let mut r = Reader(signed);
    r.take(STORE_ID_OFFSET)?;
    let store_id = r.array()?;
    r.take(EPOCH_OFFSET - STORE_ID_OFFSET - 16)?;
    let epoch_kek_id = r.u64()?;
    Ok(Some(KeyIdentity {
        store_id,
        epoch_kek_id,
    }))
}

/// Feldlagen laut Modul-Doku.
const STORE_ID_OFFSET: usize = 32;
const EPOCH_OFFSET: usize = 112;

/// Prüft nur die Kennung des `MANIFEST` in `dir`; dafür braucht es keinen Schlüssel.
///
/// # Errors
/// `UnsupportedStoreVersion` für andere Stände, `SegmentCorrupt` für fremde Inhalte.
pub(crate) fn check_format(vfs: &dyn Vfs, dir: &Path) -> Result<()> {
    let file = vfs.open(&dir.join(FILE_NAME), &VfsOpenOptions::read_only())?;
    let mut magic = [0u8; MAGIC.len()];
    let got = read_full(file.as_ref(), &mut magic)?;
    check_magic(magic.get(..got).unwrap_or_default())
}

/// `true`, wenn das `MANIFEST` in `dir` einen MAC trägt, der Store also verschlüsselt ist. Ein
/// verändertes Bit fällt erst beim Öffnen auf; hier entscheidet es nur über die Fehlerart.
///
/// # Errors
/// Lesefehler. Ein fehlendes oder zu kurzes `MANIFEST` ist `false`.
pub(crate) fn is_encrypted(vfs: &dyn Vfs, dir: &Path) -> Result<bool> {
    let path = dir.join(FILE_NAME);
    if !vfs.exists(&path)? {
        return Ok(false);
    }
    let file = vfs.open(&path, &VfsOpenOptions::read_only())?;
    let mut head = [0u8; FLAGS_END];
    if read_full(file.as_ref(), &mut head)? < FLAGS_END {
        return Ok(false);
    }
    let flags = head.last_chunk::<4>().map_or(0, |b| u32::from_le_bytes(*b));
    Ok(flags & INCOMPAT_ENCRYPTED != 0)
}

/// Füllt `buf` ab Offset 0 und liefert die gelesene Länge; weniger nur am Dateiende.
fn read_full(file: &dyn VfsFile, buf: &mut [u8]) -> Result<usize> {
    let mut done = 0usize;
    while let Some(rest) = buf.get_mut(done..).filter(|rest| !rest.is_empty()) {
        match file.read_at(rest, done as u64) {
            Ok(0) => break,
            Ok(n) => done = done.saturating_add(n),
            Err(error) => return Err(ContextraError::Io(error)),
        }
    }
    Ok(done)
}

impl ManifestStore {
    /// Legt Generation 1 ohne Dokument-DEK-Flags an (Kompatibilität für Unit-Tests).
    #[cfg(test)]
    pub(crate) fn create(
        io: StoreIo,
        dir: &Path,
        store_id: [u8; 16],
        profile: ProfileId,
        mac_key: Option<ManifestMacKey>,
        now_unix_ms: u64,
    ) -> Result<Self> {
        Self::create_with_flags(io, dir, store_id, profile, mac_key, now_unix_ms, false)
    }

    /// Legt Generation 1 an. `store_id` kommt aus dem `Rng` des Stores und ändert sich nie.
    /// Bei `sealed_since_genesis == true` werden `INCOMPAT_DOC_DEK | INCOMPAT_SEALED_SINCE_GENESIS`
    /// gesetzt.
    ///
    /// Nur unter der Verzeichnissperre und nur für ein leeres Verzeichnis aufrufen.
    ///
    /// # Errors
    /// `InvalidInput`, wenn schon ein `MANIFEST` existiert, `store_id` null ist oder
    /// `sealed_since_genesis` ohne Verschlüsselung verlangt wird.
    pub(crate) fn create_with_flags(
        io: StoreIo,
        dir: &Path,
        store_id: [u8; 16],
        profile: ProfileId,
        mac_key: Option<ManifestMacKey>,
        now_unix_ms: u64,
        sealed_since_genesis: bool,
    ) -> Result<Self> {
        if io.vfs().exists(&dir.join(FILE_NAME))? {
            return Err(ContextraError::invalid_input("MANIFEST existiert bereits"));
        }
        let start = WalPosition {
            seg_id: 0,
            offset: 0,
        };
        let genesis = ManifestV3 {
            generation: 1,
            store_id,
            profile,
            encrypted: mac_key.is_some(),
            doc_dek: sealed_since_genesis,
            sealed_since_genesis,
            next_sst_id: 1,
            checkpoint: WalCheckpoint {
                min_replay_seg_id: start.seg_id,
                min_replay_offset: start.offset,
                anchor_tag: [0; 16],
                retired_hwm_seq: CommitSeq::ZERO,
            },
            confirmed: start,
            epoch_kek_id: None,
            clock_hwm_unix_ms: now_unix_ms.max(1),
            ssts: Vec::new(),
            extensions: Vec::new(),
        };
        let mut store = Self {
            io,
            dir: dir.to_path_buf(),
            mac_key,
            current: genesis.clone(),
            next_sst_id: 1,
            allocated: BTreeSet::new(),
            poison: None,
        };
        store.replace(genesis)?;
        Ok(store)
    }

    /// Übernimmt einen Bestand aus [`load`] und schreibt ihn sofort neu.
    ///
    /// Scheiterte zuletzt der `sync_dir` nach dem `rename`, ist die gelesene Fassung vielleicht
    /// nur im Seitencache. Löschte die Recovery danach Dateien, die bloß die ältere Fassung
    /// nennt, und fiele dann der Strom aus, stünde wieder die ältere da, ohne ihre Dateien.
    ///
    /// `highest_sst_on_disk` ist die größte Kennung im Verzeichnis: Eine Datei aus einem
    /// Absturz vor der Veröffentlichung darf ihren Namen nicht an eine neue verlieren.
    pub(crate) fn resume(
        io: StoreIo,
        dir: &Path,
        loaded: ManifestV3,
        mac_key: Option<ManifestMacKey>,
        highest_sst_on_disk: Option<u64>,
        now_unix_ms: u64,
    ) -> Result<Self> {
        let after_disk = match highest_sst_on_disk {
            Some(id) => next_id(id)?,
            None => 1,
        };
        let mut store = Self {
            io,
            dir: dir.to_path_buf(),
            mac_key,
            next_sst_id: loaded.next_sst_id.max(after_disk),
            allocated: BTreeSet::new(),
            current: loaded,
            poison: None,
        };
        match store.publish(ManifestEdit::default(), now_unix_ms) {
            // Eine volle Platte darf das Öffnen und damit das Löschen nicht verhindern. Der
            // Inhalt war vor dem `rename` dauerhaft, offen ist höchstens der Name.
            Err(error) if store.poison.is_none() && is_no_space(&error) => {
                store.io.vfs().sync_dir(dir)?;
                store.io.write_stats().record_sync_dir();
            }
            other => other?,
        }
        Ok(store)
    }

    pub(crate) fn current(&self) -> &ManifestV3 {
        &self.current
    }

    pub(crate) fn poison_cause(&self) -> Option<PoisonCauseKind> {
        self.poison
    }

    /// Vergibt eine Kennung für eine neue SSTable; sie kehrt nie wieder, auch wenn die Datei
    /// verworfen wird.
    pub(crate) fn allocate_sst_id(&mut self) -> Result<u64> {
        let id = self.next_sst_id;
        self.next_sst_id = next_id(id)?;
        self.allocated.insert(id);
        Ok(id)
    }

    /// Veröffentlicht `edit` als neue Generation. `Ok` heißt dauerhaft. Läuft die Uhr hinter
    /// der zuletzt veröffentlichten Zeit, gilt diese weiter.
    ///
    /// # Errors
    /// Bei unzulässiger Änderung oder voller Platte bleibt der bisherige Stand gültig. Jeder
    /// andere Fehler vergiftet; `is_replaced_sync_open` erkennt den mehrdeutigen Ausgang.
    pub(crate) fn publish(&mut self, edit: ManifestEdit, now_unix_ms: u64) -> Result<()> {
        if let Some(cause) = self.poison {
            return Err(ContextraError::Poisoned { cause });
        }
        let next = self.apply(edit, now_unix_ms)?;
        self.replace(next)
    }

    fn apply(&self, edit: ManifestEdit, now_unix_ms: u64) -> Result<ManifestV3> {
        let refuse = |reason: String| Err(ContextraError::Internal(reason.into()));
        let mut next = self.current.clone();
        next.generation = next
            .generation
            .checked_add(1)
            .ok_or_else(|| ContextraError::Internal("MANIFEST: Generation erschöpft".into()))?;
        next.next_sst_id = self.next_sst_id;
        next.clock_hwm_unix_ms = next.clock_hwm_unix_ms.max(now_unix_ms);

        let before = next.ssts.len();
        next.ssts.retain(|e| !edit.removed.contains(&e.sst_id));
        if before.saturating_sub(next.ssts.len()) != edit.removed.len() {
            return refuse("MANIFEST: zu entfernende SSTable ist nicht bekannt".into());
        }
        for (witness, oldest_tombstone_unix_ms) in edit.added {
            let id = witness
                .path
                .file_name()
                .and_then(|name| name.to_str())
                .and_then(parse_sst_file_name)
                .filter(|_| witness.path.parent() == Some(self.dir.as_path()));
            match id.filter(|id| self.allocated.contains(id)) {
                Some(sst_id) => next.ssts.push(SstEntry {
                    sst_id,
                    file_len: witness.len,
                    // Ein Stempel aus der Zukunft verlängerte die Löschfrist.
                    oldest_tombstone_unix_ms: oldest_tombstone_unix_ms.min(next.clock_hwm_unix_ms),
                    digest: witness.digest,
                }),
                None => {
                    return refuse(format!(
                        "MANIFEST: {} trägt keine vergebene Kennung",
                        witness.path.display()
                    ))
                }
            }
        }
        next.ssts.sort_by_key(|e| e.sst_id);

        if let Some(checkpoint) = edit.checkpoint {
            let old = &next.checkpoint;
            if checkpoint_position(&checkpoint) < checkpoint_position(old)
                || checkpoint.retired_hwm_seq < old.retired_hwm_seq
            {
                return refuse("MANIFEST: WAL-Schnitt liefe rückwärts".into());
            }
            next.checkpoint = checkpoint;
        }
        // Die Grenze wächst nur; ein Schnitt dahinter zieht sie mit.
        next.confirmed = next
            .confirmed
            .max(checkpoint_position(&next.checkpoint))
            .max(edit.confirmed.unwrap_or(next.confirmed));

        if let Some(epoch) = edit.epoch_kek_id {
            if next.epoch_kek_id.is_some_and(|old| epoch < old) {
                return refuse("MANIFEST: Schlüssel-Epoche liefe rückwärts".into());
            }
            next.epoch_kek_id = Some(epoch);
        }
        if edit.enable_doc_dek {
            if !next.encrypted {
                return refuse("MANIFEST: DOC_DEK setzt einen verschlüsselten Store voraus".into());
            }
            next.doc_dek = true;
        }
        for (tag, value) in edit.extensions {
            next.extensions.retain(|e| e.tag != tag);
            next.extensions.extend(value.map(|value| Extension {
                tag,
                flags: EXT_CRITICAL,
                value,
            }));
        }
        next.extensions.sort_by_key(|e| e.tag);
        Ok(next)
    }

    fn replace(&mut self, next: ManifestV3) -> Result<()> {
        let bytes = next.encode(self.mac_key.as_ref())?;
        let written =
            DurableFileWriter::create(Arc::clone(self.io.vfs()), &self.dir.join(FILE_NAME))
                .and_then(|mut writer| {
                    writer.write(&bytes)?;
                    writer.seal()
                });
        match written {
            Ok(witness) => {
                let stats = self.io.write_stats();
                stats.record_write(IoWriteCategory::Manifest, witness.len);
                stats.record_sync_written(true);
                stats.record_sync_dir();
                for entry in &next.ssts {
                    self.allocated.remove(&entry.sst_id);
                }
                self.current = next;
                Ok(())
            }
            Err(failure) => {
                self.poison = failure.poison;
                Err(failure.error)
            }
        }
    }
}

fn next_id(id: u64) -> Result<u64> {
    id.checked_add(1)
        .ok_or_else(|| ContextraError::Internal("MANIFEST: SSTable-Kennungen erschöpft".into()))
}

#[cfg(test)]
mod tests;
