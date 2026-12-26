//! Schlüsselregistratur im getrennten Medium `keys/` (`B-300`, `B-307`, `D-203`, `D-215`, `D-221`).
//!
//! `subjects.kdb` ist die Wurzel. Reicht sie nicht, liegen weitere DEKs in Blättern
//! `subjects-{nr:04x}.kdb`, jedes unter einem eigenen KEK, der in der Wurzel steht.
//!
//! ## Schreibreihenfolge einer Rotation
//! 1. betrifft sie ein Blatt: neuer Stand unter neuem Blatt-KEK in dessen ungültigen Platz,
//! 2. neue Wurzel in den ungültigen Platz, je Schritt `fdatasync`, neu lesen und prüfen,
//! 3. `keys.hdr` atomar auf den neuen Epoch-KEK,
//! 4. der Aufrufer schreibt sein `MANIFEST` ([`Rotation::manifest_written`]),
//! 5. erst dann werden die alten Plätze überschrieben ([`Anchored::overwrite_previous`]).
//!
//! Neue DEKs brauchen nur 1, 2 und 5: Sie machen nichts Altes ungültig. Umgeschaltet wird immer in
//! der Wurzel; ein Blattplatz gilt nur, wenn ihn der KEK aus der gültigen Wurzel öffnet. Eine
//! Sammelanlage ([`SubjectKeyStore::ensure_keys`]) führt Schritt 1 für jedes betroffene Blatt aus
//! und wird mit der einen Wurzel aus Schritt 2 als Ganzes gültig.
//!
//! Solange Schritt 4 fehlt, ist jede weitere Änderung gesperrt: `keys.hdr` darf dem `MANIFEST`
//! höchstens um eins vorauseilen. Scheitert ein Schreibschritt, ist der Zustand auf dem Medium
//! unbekannt; die Instanz nimmt dann keine Änderung mehr an, erst erneutes Öffnen klärt ihn.
//!
//! Während einer Vernichtung liegt neben `keys.hdr` die Sperrdatei `keys.wipe`
//! ([`SubjectKeyStore::wipe_medium`]).
//!
//! **Grenze:** Überschreiben und Entfernen vernichten auf SSD, CoW- und Journal-Dateisystemen
//! nichts garantiert (`SPEC §9.2`).

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use contextra_ports::{Vfs, VfsOpenOptions};
use contextra_sys::vault::{LockedRegion, VaultLockStatus, VaultPinPolicy};
use contextra_types::{ContextraError, DeploymentProfile};
use zeroize::Zeroizing;

use crate::crypto::{derive_argon2id_key, KdfParams, KeyManager, SecretString};
use crate::deletion_proof::{self, DeletionProofInput, DeletionProofV4};
use crate::error::{CryptoError, Result};
use crate::kdb::{self, Entry, KeyTable, Role, SlotHead};
use crate::keys_file::{ensure_not_wiping, read_bounded, KEYS_FILE, WIPE_MARKER};
use crate::keys_v2::{self, HeaderV2, ParsedV2, RecoverySecret};
use crate::leaves::{self, Directory, LeafState, Location, Place};
use crate::record_crypto::RecordCipher;

/// Unterverzeichnis des Schlüsselmediums im Store.
pub const KEYS_DIR: &str = "keys";
/// Dateiname der Wurzeltabelle.
pub const SUBJECTS_FILE: &str = "subjects.kdb";
/// Gemeinsamer Namensanfang von Wurzel und Blättern.
const SUBJECTS_STEM: &str = "subjects";
/// Höchstzahl der `RecordCipher` im Speicher. Ohne Grenze lägen bei vielen Subjekten alle DEKs samt
/// Rundenschlüsseln außerhalb des Tresors.
const MAX_CIPHERS: usize = 1_024;

/// Angaben des Stores, die jede Öffnungsart braucht.
#[derive(Debug, Clone, Copy)]
pub struct KeyContext {
    /// Kennung des Stores; `keys.hdr` und `kdb` müssen sie tragen.
    pub store_id: [u8; 16],
    /// Laufende Boot-Epoche.
    pub boot_epoch: u64,
    /// Bestimmt die Politik des Tresors (`Regulated` verlangt gesperrte Seiten).
    pub profile: DeploymentProfile,
}

impl KeyContext {
    fn policy(&self) -> VaultPinPolicy {
        match self.profile {
            DeploymentProfile::Regulated => VaultPinPolicy::RequireLocked,
            _ => VaultPinPolicy::DegradeIfDenied,
        }
    }
}

/// Aussage des Aufrufers, dass sein `MANIFEST` noch keine Schlüssel-Epoche trägt. Nur damit darf
/// [`SubjectKeyStore::create`] eine vorhandene `subjects.kdb` ersetzen.
#[derive(Debug, Clone, Copy)]
pub struct NoAnchoredEpoch(());

impl NoAnchoredEpoch {
    /// `manifest_epoch` ist die Epoche aus dem `MANIFEST` (0, solange keines eine trägt).
    pub fn from_manifest(manifest_epoch: u64) -> Option<Self> {
        (manifest_epoch == 0).then_some(Self(()))
    }
}

/// Art eines widerrufbaren DEK.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyKind {
    /// Schlüssel eines Subjekts.
    Subject,
    /// Eigener Schlüssel eines Dokuments mit mehreren Subjekten.
    Document,
    /// Schlüssel einer gesetzlichen Aufbewahrung.
    Hold,
}

impl KeyKind {
    const fn code(self) -> u8 {
        match self {
            Self::Subject => kdb::KIND_SUBJECT,
            Self::Document => kdb::KIND_DOCUMENT,
            Self::Hold => kdb::KIND_HOLD,
        }
    }
}

/// Die beiden dauerhaft gehaltenen KEKs in einer gemeinsamen Region.
struct Keks(LockedRegion);

impl Keks {
    fn new(kek_pass: &[u8; 32], epoch_kek: &[u8; 32], policy: VaultPinPolicy) -> Result<Self> {
        let mut region = LockedRegion::new(64, policy).map_err(kdb::vault_error)?;
        keys_v2::put(region.as_mut_slice(), 0, kek_pass)?;
        keys_v2::put(region.as_mut_slice(), 32, epoch_kek)?;
        Ok(Self(region))
    }

    fn at(&self, offset: usize) -> Result<&[u8; 32]> {
        self.0
            .as_slice()
            .get(offset..)
            .and_then(|r| r.first_chunk::<32>())
            .ok_or(CryptoError::IntegrityViolation)
    }

    fn pass(&self) -> Result<&[u8; 32]> {
        self.at(0)
    }

    fn epoch(&self) -> Result<&[u8; 32]> {
        self.at(32)
    }
}

/// Ein Platz auf dem Medium samt Schlüssel, unter dem er steht.
struct SlotRef<'a> {
    path: PathBuf,
    role: Role,
    kek: &'a [u8; 32],
    epoch: u64,
    generation: u64,
}

/// Geschriebenes, noch nicht gültiges Blatt.
struct StagedLeaf {
    nr: u16,
    state: LeafState,
    /// `dek_id` des Blatt-KEK, wenn das Blatt neu ist.
    new_kek_id: Option<u32>,
}

/// Was eine Schreibfolge an den Tabellen ändert.
#[derive(Default)]
struct Change {
    /// Neue Wurzel; `None`, wenn nur der Epoch-KEK wechselt. Sie macht `leaves` gültig.
    root: Option<KeyTable>,
    leaves: Vec<StagedLeaf>,
}

fn next_generation(generation: u64) -> Result<u64> {
    generation
        .checked_add(1)
        .ok_or_else(|| CryptoError::InvalidLength("Generation erschöpft".to_string()))
}

fn next_epoch(header: &HeaderV2) -> Result<u64> {
    header
        .epoch_kek_id
        .checked_add(1)
        .ok_or_else(|| CryptoError::InvalidLength("Epoche erschöpft".to_string()))
}

/// Entsperrte Schlüsselregistratur eines Stores. Je Verzeichnis eine Instanz (Sperre des Stores).
pub struct SubjectKeyStore {
    vfs: Arc<dyn Vfs>,
    dir: PathBuf,
    ctx: KeyContext,
    header: HeaderV2,
    keks: Keks,
    /// Wurzeltabelle. Blätter werden nur für die Dauer eines Zugriffs entschlüsselt.
    table: KeyTable,
    generation: u64,
    directory: Directory,
    manifest_epoch: u64,
    poisoned: bool,
    /// Je DEK höchstens eine lebende `RecordCipher`, begrenzt auf [`MAX_CIPHERS`]. Eine verdrängte
    /// wird wie nach einem Neustart mit neuer zufälliger Nonce-Basis angelegt.
    ciphers: Mutex<BTreeMap<u32, Arc<RecordCipher>>>,
}

impl std::fmt::Debug for SubjectKeyStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SubjectKeyStore")
            .field("epoch_kek_id", &self.header.epoch_kek_id)
            .field("manifest_epoch", &self.manifest_epoch)
            .field("root_entries", &self.table.len())
            .field("leaves", &self.directory.leaves().len())
            .field("keys", &"***REDACTED***")
            .finish()
    }
}

/// Neuer Stand ist in `kdb` und `keys.hdr` dauerhaft; das `MANIFEST` fehlt noch.
#[must_use = "ohne MANIFEST bleibt die Registratur für Änderungen gesperrt"]
#[derive(Debug)]
pub struct Rotation<'a> {
    store: &'a mut SubjectKeyStore,
}

impl<'a> Rotation<'a> {
    /// Epoche, die in das `MANIFEST` gehört.
    pub fn epoch_kek_id(&self) -> u64 {
        self.store.header.epoch_kek_id
    }

    /// Führt `write` mit der neuen Epoche aus. `write` muss das `MANIFEST` dauerhaft schreiben
    /// und darf erst dann `Ok` melden.
    ///
    /// # Errors
    /// Der Fehler von `write`; die Rotation bleibt dann offen.
    pub fn manifest_written<E>(
        self,
        write: impl FnOnce(u64) -> std::result::Result<(), E>,
    ) -> std::result::Result<Anchored<'a>, E> {
        let epoch = self.store.header.epoch_kek_id;
        write(epoch)?;
        self.store.manifest_epoch = epoch;
        Ok(Anchored { store: self.store })
    }
}

/// Das `MANIFEST` trägt die Epoche; der alte Platz darf überschrieben werden.
#[must_use = "der alte Platz wird sonst erst beim nächsten Öffnen überschrieben"]
#[derive(Debug)]
pub struct Anchored<'a> {
    store: &'a mut SubjectKeyStore,
}

impl Anchored<'_> {
    /// Liest den aktiven Platz der Wurzel und jedes geänderten Blatts neu, prüft ihn und
    /// überschreibt den jeweils anderen mit Nullen.
    ///
    /// # Errors
    /// `IntegrityViolation`, wenn der aktive Platz nicht dem Stand im Speicher entspricht (dann
    /// wird nichts überschrieben); `Storage` bei I/O-Fehlern.
    pub fn overwrite_previous(self) -> Result<()> {
        self.store.ensure_writable()?;
        self.store.overwrite_stale()
    }
}

/// Über den Recovery-Slot entsperrt; nutzbar erst nach Setzen einer neuen Passphrase.
#[derive(Debug)]
pub struct Recovery {
    store: SubjectKeyStore,
}

impl Recovery {
    /// Offene Rotation von vor dem Verlust der Passphrase; sie ist zuerst zu verankern.
    pub fn pending_rotation(&mut self) -> Option<Rotation<'_>> {
        self.store.pending_rotation()
    }

    /// Setzt die neue Passphrase (`D-215`: zwingend, mit Rotation). Die Rotation ist danach wie
    /// jede andere über [`SubjectKeyStore::pending_rotation`] zu verankern.
    ///
    /// # Errors
    /// Wie [`SubjectKeyStore::change_passphrase`].
    pub fn set_passphrase(mut self, new: &SecretString) -> Result<SubjectKeyStore> {
        self.store.rotate_to_passphrase(new)?;
        Ok(self.store)
    }
}

fn keys_path(dir: &Path) -> PathBuf {
    dir.join(KEYS_FILE)
}

fn kdb_path(dir: &Path) -> PathBuf {
    dir.join(KEYS_DIR).join(SUBJECTS_FILE)
}

fn leaf_path(dir: &Path, nr: u16) -> PathBuf {
    dir.join(KEYS_DIR)
        .join(format!("{SUBJECTS_STEM}-{nr:04x}.kdb"))
}

fn random_u32() -> Result<u32> {
    let mut raw = [0u8; 4];
    crate::zufall::fuellen(&mut raw)?;
    Ok(u32::from_le_bytes(raw))
}

fn io_error(e: io::Error) -> CryptoError {
    CryptoError::Storage(ContextraError::Io(e))
}

/// Schreibt `data` an `offset` einer vorhandenen Datei und synchronisiert (auch ohne `data`).
fn write_in_place(vfs: &dyn Vfs, path: &Path, offset: usize, data: &[u8]) -> Result<()> {
    let options = VfsOpenOptions {
        write: true,
        ..Default::default()
    };
    let file = vfs.open(path, &options)?;
    let mut position = u64::try_from(offset)
        .map_err(|_| CryptoError::InvalidLength("Dateiposition".to_string()))?;
    let mut rest = data;
    while !rest.is_empty() {
        let written = file.write_at(rest, position).map_err(io_error)?;
        if written == 0 {
            return Err(io_error(io::ErrorKind::WriteZero.into()));
        }
        rest = rest
            .get(written..)
            .ok_or_else(|| io_error(io::ErrorKind::InvalidData.into()))?;
        position = position
            .checked_add(u64::try_from(written).map_err(|_| CryptoError::IntegrityViolation)?)
            .ok_or(CryptoError::IntegrityViolation)?;
    }
    file.sync_data().map_err(io_error)
}

/// Überschreibt eine Schlüsseldatei mit Nullen und entfernt sie. Scheitert das Überschreiben,
/// bleibt sie liegen: Entfernt ließe sie sich nie mehr überschreiben, und die Wiederholung meldete
/// Erfolg (`B-320`). Fehlt sie, wird trotzdem das Verzeichnis synchronisiert: Ein früherer Lauf
/// kann den Eintrag entfernt haben, ohne dass das dauerhaft ist, und `Ok` sagte dann mehr, als das
/// Medium hält (`B-315`).
fn wipe_file(vfs: &dyn Vfs, path: &Path, parent: &Path) -> Result<()> {
    if !vfs.exists(path)? {
        if vfs.exists(parent)? {
            vfs.sync_dir(parent)?;
        }
        return Ok(());
    }
    let len = usize::try_from(vfs.len(path)?)
        .map_err(|_| CryptoError::InvalidLength("Schlüsseldatei".to_string()))?;
    // Stückweise: Die Länge stammt aus dem Verzeichnis und darf den Speicher nicht bestimmen.
    let zeros = vec![0u8; len.min(kdb::SLOT_LEN)];
    (0..len).step_by(kdb::SLOT_LEN).try_for_each(|offset| {
        let chunk = zeros
            .get(..kdb::SLOT_LEN.min(len - offset))
            .ok_or(CryptoError::IntegrityViolation)?;
        write_in_place(vfs, path, offset, chunk)
    })?;
    vfs.remove_file(path)?;
    vfs.sync_dir(parent)?;
    Ok(())
}

/// Wie [`wipe_file`] für alle Dateien in `parent`, deren Name (auch als Temp-Datei `.{name}…`) mit
/// `stem` beginnt.
fn wipe_matching(vfs: &dyn Vfs, parent: &Path, stem: &str) -> Result<()> {
    if !vfs.exists(parent)? {
        return Ok(());
    }
    let mut result = Ok(());
    for name in vfs.list_dir(parent)? {
        if name.strip_prefix('.').unwrap_or(&name).starts_with(stem) {
            result = result.and(wipe_file(vfs, &parent.join(&name), parent));
        }
    }
    result
}

fn read_kdb(vfs: &dyn Vfs, path: &Path) -> Result<Vec<u8>> {
    let file = read_bounded(vfs, path, kdb::FILE_LEN)?;
    if file.len() != kdb::FILE_LEN {
        return Err(CryptoError::IntegrityViolation);
    }
    Ok(file)
}

fn read_header(vfs: &dyn Vfs, dir: &Path) -> Result<ParsedV2> {
    ensure_not_wiping(vfs, dir)?;
    let path = keys_path(dir);
    let missing = |found: &str| {
        CryptoError::Storage(ContextraError::UnsupportedStoreVersion {
            found: found.into(),
        })
    };
    if !vfs.exists(&path)? {
        return Err(missing("verschlüsselter Store ohne keys.hdr"));
    }
    // v1 ist kürzer als v2.
    let bytes = read_bounded(vfs, &path, keys_v2::KEYS_V2_LEN)?;
    if bytes.starts_with(b"CKH1") {
        return Err(missing("keys.hdr v1, Migration nötig"));
    }
    ParsedV2::parse(&bytes)
}

/// Format und Klartextfelder eines vorhandenen `keys.hdr`, ohne Passphrase gelesen. Die Angaben
/// sind **nicht** authentifiziert: Sie wählen nur den Öffnungsweg, die Prüfung folgt beim
/// Entsperren.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeysHeaderKind {
    /// `CKH1`: ein umhüllter Store-DEK, ohne Schlüsselmedium.
    V1,
    /// `CKH2` mit Schlüsselmedium `keys/subjects.kdb`.
    V2 {
        /// Kennung des Stores.
        store_id: [u8; 16],
        /// Epoche des aktuellen Epoch-KEK.
        epoch_kek_id: u64,
    },
}

/// Liest `keys.hdr` in `dir`; `None`, wenn es fehlt.
///
/// # Errors
/// `Crypto` bei beschädigter Datei oder unvollständiger Vernichtung, `UnsupportedStoreVersion`
/// bei unbekannten Flags, `Storage` bei Lesefehlern.
pub fn inspect_keys_header(vfs: &dyn Vfs, dir: &Path) -> Result<Option<KeysHeaderKind>> {
    ensure_not_wiping(vfs, dir)?;
    let path = keys_path(dir);
    if !vfs.exists(&path)? {
        return Ok(None);
    }
    let bytes = read_bounded(vfs, &path, keys_v2::KEYS_V2_LEN)?;
    if bytes.starts_with(b"CKH1") {
        return Ok(Some(KeysHeaderKind::V1));
    }
    let header = ParsedV2::parse(&bytes)?.header;
    Ok(Some(KeysHeaderKind::V2 {
        store_id: header.store_id,
        epoch_kek_id: header.epoch_kek_id,
    }))
}

/// Prüft Zugehörigkeit und Abstand zum `MANIFEST` vor jeder teuren Ableitung.
fn check_anchor(header: &HeaderV2, ctx: &KeyContext, manifest_epoch: u64) -> Result<()> {
    let epoch = header.epoch_kek_id;
    let in_step = epoch == manifest_epoch || manifest_epoch.checked_add(1) == Some(epoch);
    if header.store_id == ctx.store_id && epoch >= 1 && in_step {
        Ok(())
    } else {
        Err(CryptoError::IntegrityViolation)
    }
}

impl SubjectKeyStore {
    /// Legt Schlüsselmedium und `keys.hdr` eines neuen Stores an. Die Epoche 1 ist danach über
    /// [`Self::pending_rotation`] im `MANIFEST` zu verankern.
    ///
    /// Eine vorhandene `subjects.kdb` ohne `keys.hdr` stammt entweder von einem abgebrochenen
    /// Anlegen oder `keys.hdr` ging verloren. Das unterscheidet nur das `MANIFEST` des Aufrufers.
    ///
    /// # Errors
    /// `InvalidInput` bei zu schwachen Kosten oder vorhandenem `keys.hdr`; `SubjectKeysExist`,
    /// wenn `subjects.kdb` existiert und `unanchored` fehlt; `Storage` bei I/O.
    pub fn create(
        vfs: Arc<dyn Vfs>,
        dir: &Path,
        ctx: KeyContext,
        passphrase: &SecretString,
        params: &KdfParams,
        unanchored: Option<NoAnchoredEpoch>,
    ) -> Result<Self> {
        params.validate_new_store()?;
        ensure_not_wiping(&*vfs, dir)?;
        if vfs.exists(&keys_path(dir))? {
            return Err(CryptoError::InvalidInput(
                "keys.hdr existiert bereits".to_string(),
            ));
        }
        if unanchored.is_none() && vfs.exists(&kdb_path(dir))? {
            return Err(CryptoError::SubjectKeysExist);
        }
        let mut store_dek = Zeroizing::new([0u8; 32]);
        crate::zufall::fuellen(store_dek.as_mut_slice())?;
        Self::initialize(vfs, dir, ctx, passphrase, params, &store_dek)
    }

    /// Migriert `keys.hdr` v1: Der DEK wird Store-DEK, die Argon2id-Kosten bleiben. Bis zum
    /// Ersetzen von `keys.hdr` gilt v1; nach einem Absturz davor wird erneut migriert.
    ///
    /// # Errors
    /// `IntegrityViolation`, wenn das `MANIFEST` schon eine Epoche trägt (eine zurückgespielte
    /// v1-Datei würde sonst die Schlüsseltabelle ersetzen); sonst wie beim Entsperren von v1.
    pub fn migrate_v1(
        vfs: Arc<dyn Vfs>,
        dir: &Path,
        ctx: KeyContext,
        passphrase: &SecretString,
        manifest_epoch: u64,
    ) -> Result<Self> {
        if manifest_epoch != 0 {
            return Err(CryptoError::IntegrityViolation);
        }
        let (bytes, parsed) = crate::keys_file::read_parsed(&*vfs, dir)?;
        let store_dek = crate::keys_file::unwrap_with_passphrase(&bytes, &parsed, passphrase)?;
        Self::initialize(vfs, dir, ctx, passphrase, &parsed.params, &store_dek)
    }

    fn initialize(
        vfs: Arc<dyn Vfs>,
        dir: &Path,
        ctx: KeyContext,
        passphrase: &SecretString,
        params: &KdfParams,
        store_dek: &[u8; 32],
    ) -> Result<Self> {
        let mut salt = [0u8; 16];
        crate::zufall::fuellen(&mut salt)?;
        let kek_pass = derive_argon2id_key(passphrase.expose(), &salt, params)?;
        let mut epoch_kek = Zeroizing::new([0u8; 32]);
        crate::zufall::fuellen(epoch_kek.as_mut_slice())?;
        let header = HeaderV2 {
            compat_flags: 0,
            store_id: ctx.store_id,
            epoch_kek_id: 1,
            params: *params,
            salt,
            recovery_public: None,
        };
        let table = KeyTable::initial(store_dek, 1, ctx.policy())?;
        let mut directory = Directory::default();
        directory.add_table(&table, None)?;
        let header_file = header.seal(&kek_pass, &epoch_kek)?;
        let keks = Keks::new(&kek_pass, &epoch_kek, ctx.policy())?;

        vfs.create_dir_all(&dir.join(KEYS_DIR))?;
        vfs.sync_dir(dir)?;
        let store = Self {
            vfs,
            dir: dir.to_path_buf(),
            ctx,
            header,
            keks,
            table,
            generation: 0,
            directory,
            manifest_epoch: 0,
            poisoned: false,
            ciphers: Mutex::new(BTreeMap::new()),
        };
        store.write_slot(&store.root_slot()?, &store.table)?;
        store
            .vfs
            .write_atomic_private(&keys_path(dir), &header_file)?;
        Ok(store)
    }

    /// Entsperrt mit der Passphrase. `manifest_epoch` ist die Epoche aus dem `MANIFEST`
    /// (0, solange keines eine trägt). Stimmt sie mit `keys.hdr` überein, werden
    /// stehengebliebene zweite Plätze überschrieben, bevor die Registratur herausgegeben wird.
    ///
    /// # Errors
    /// `InvalidInput` mit gleicher Meldung bei falscher Passphrase; `IntegrityViolation` bei
    /// fremdem Store, Rückfall oder fehlendem gültigem Platz; `UnsupportedStoreVersion`.
    pub fn open(
        vfs: Arc<dyn Vfs>,
        dir: &Path,
        ctx: KeyContext,
        passphrase: &SecretString,
        manifest_epoch: u64,
    ) -> Result<Self> {
        let parsed = read_header(&*vfs, dir)?;
        check_anchor(&parsed.header, &ctx, manifest_epoch)?;
        let kek_pass = derive_argon2id_key(
            passphrase.expose(),
            &parsed.header.salt,
            &parsed.header.params,
        )?;
        let epoch_kek = parsed.open_passphrase(&kek_pass)?;
        let keks = Keks::new(&kek_pass, &epoch_kek, ctx.policy())?;
        Self::load(vfs, dir, ctx, parsed, keks, manifest_epoch)
    }

    /// Entsperrt mit dem Recovery-Geheimnis (64 Hex-Zeichen).
    ///
    /// # Errors
    /// Wie [`Self::open`]; `InvalidInput` auch ohne Recovery-Slot, mit derselben Meldung.
    pub fn recover(
        vfs: Arc<dyn Vfs>,
        dir: &Path,
        ctx: KeyContext,
        secret: &SecretString,
        manifest_epoch: u64,
    ) -> Result<Recovery> {
        let parsed = read_header(&*vfs, dir)?;
        check_anchor(&parsed.header, &ctx, manifest_epoch)?;
        let epoch_kek = parsed.open_recovery(secret.expose())?;
        // Kein `KEK_pass`: `Recovery` lässt bis zur neuen Passphrase kein Schreiben von
        // `keys.hdr` zu.
        let keks = Keks::new(&[0; 32], &epoch_kek, ctx.policy())?;
        let store = Self::load(vfs, dir, ctx, parsed, keks, manifest_epoch)?;
        Ok(Recovery { store })
    }

    fn load(
        vfs: Arc<dyn Vfs>,
        dir: &Path,
        ctx: KeyContext,
        parsed: ParsedV2,
        keks: Keks,
        manifest_epoch: u64,
    ) -> Result<Self> {
        let root_path = kdb_path(dir);
        let file = read_kdb(&*vfs, &root_path)?;
        let epoch = parsed.header.epoch_kek_id;
        let (generation, index) = kdb::active_slot(keks.epoch()?, &file, &ctx.store_id, epoch)?
            .ok_or(CryptoError::IntegrityViolation)?;
        let active = kdb::slot_bytes(&file, index)?;
        let table = kdb::open_slot(keks.epoch()?, active, Role::Root, ctx.policy())?;

        // Nach einem gescheiterten `fsync` oder einem beendeten Prozess ist der gelesene Stand
        // womöglich nur im Seitencache. Er wird neu geschrieben, bevor irgendetwas auf ihm aufbaut:
        // Sonst fehlten nach einem Stromausfall der neue und der genullte alte Stand zugleich.
        let anchored = epoch == manifest_epoch;
        if !anchored {
            vfs.write_atomic_private(&keys_path(dir), parsed.as_bytes())?;
        } else if !kdb::other_slot_is_zero(&file, index)? {
            write_in_place(&*vfs, &root_path, kdb::slot_offset(index), active)?;
        }

        let mut directory = Directory::default();
        directory.add_table(&table, None)?;
        for nr in 0..table.leaf_count()? {
            let kek = table.leaf_kek(nr)?;
            let path = leaf_path(dir, nr);
            let file = read_kdb(&*vfs, &path)?;
            let (generation, index) =
                kdb::active_slot(kek.key, &file, &ctx.store_id, kek.created_epoch)?
                    .ok_or(CryptoError::IntegrityViolation)?;
            let slot = kdb::slot_bytes(&file, index)?;
            let leaf = kdb::open_slot(kek.key, slot, Role::Leaf, ctx.policy())?;
            directory.add_table(&leaf, Some(nr))?;
            let stale = !kdb::other_slot_is_zero(&file, index)?;
            if anchored && !stale {
                // Die gelesenen Nullen können noch im Seitencache stehen. Hier genügt der `fsync`:
                // Den KEK des alten Blattplatzes trug nur die alte Wurzel, und die wird genullt.
                write_in_place(&*vfs, &path, 0, &[])?;
            }
            let state = LeafState {
                generation,
                len: leaf.len(),
                stale,
            };
            directory.set_leaf(nr, state)?;
        }

        let mut store = Self {
            vfs,
            dir: dir.to_path_buf(),
            ctx,
            header: parsed.header,
            keks,
            table,
            generation,
            directory,
            manifest_epoch,
            poisoned: false,
            ciphers: Mutex::new(BTreeMap::new()),
        };
        if anchored {
            store.overwrite_stale()?;
        }
        Ok(store)
    }

    /// Die noch nicht im `MANIFEST` verankerte Rotation, falls es eine gibt.
    pub fn pending_rotation(&mut self) -> Option<Rotation<'_>> {
        if self.manifest_epoch == self.header.epoch_kek_id {
            None
        } else {
            Some(Rotation { store: self })
        }
    }

    /// Epoche des aktuellen Epoch-KEK.
    pub fn epoch_kek_id(&self) -> u64 {
        self.header.epoch_kek_id
    }

    /// Ob alle Tresor-Regionen dieser Registratur gesperrt sind.
    pub fn lock_status(&self) -> VaultLockStatus {
        match self.keks.0.status() {
            VaultLockStatus::Locked => self.table.status(),
            degraded => degraded,
        }
    }

    fn ensure_writable(&self) -> Result<()> {
        if self.poisoned {
            return Err(CryptoError::Crypto(
                "Schlüsselregistratur nach Schreibfehler gesperrt, neu öffnen".to_string(),
            ));
        }
        Ok(())
    }

    fn ensure_anchored(&self) -> Result<()> {
        self.ensure_writable()?;
        if self.manifest_epoch != self.header.epoch_kek_id {
            return Err(CryptoError::InvalidInput(
                "Rotation ist noch nicht im MANIFEST verankert".to_string(),
            ));
        }
        Ok(())
    }

    fn root_slot(&self) -> Result<SlotRef<'_>> {
        Ok(SlotRef {
            path: kdb_path(&self.dir),
            role: Role::Root,
            kek: self.keks.epoch()?,
            epoch: self.header.epoch_kek_id,
            generation: self.generation,
        })
    }

    fn leaf_slot(&self, nr: u16) -> Result<SlotRef<'_>> {
        let kek = self.table.leaf_kek(nr)?;
        let state = self
            .directory
            .leaves()
            .get(usize::from(nr))
            .ok_or(CryptoError::IntegrityViolation)?;
        Ok(SlotRef {
            path: leaf_path(&self.dir, nr),
            role: Role::Leaf,
            kek: kek.key,
            epoch: kek.created_epoch,
            generation: state.generation,
        })
    }

    /// Liest eine Datei neu und entschlüsselt ihren gültigen Platz; er muss `slot` sein.
    fn read_slot(&self, slot: &SlotRef<'_>) -> Result<KeyTable> {
        let file = read_kdb(&*self.vfs, &slot.path)?;
        let index = kdb::slot_index(slot.generation);
        let active = kdb::active_slot(slot.kek, &file, &self.ctx.store_id, slot.epoch)?;
        if active != Some((slot.generation, index)) {
            return Err(CryptoError::IntegrityViolation);
        }
        let bytes = kdb::slot_bytes(&file, index)?;
        kdb::open_slot(slot.kek, bytes, slot.role, self.ctx.policy())
    }

    fn open_leaf(&self, nr: u16) -> Result<KeyTable> {
        self.read_slot(&self.leaf_slot(nr)?)
    }

    /// Schreibt `table` dauerhaft in den Platz `slot` und liest sie zur Prüfung zurück.
    /// Generation 0 legt die Datei an.
    fn write_slot(&self, slot: &SlotRef<'_>, table: &KeyTable) -> Result<()> {
        let head = SlotHead {
            store_id: self.ctx.store_id,
            epoch_kek_id: slot.epoch,
            generation: slot.generation,
            boot_epoch: self.ctx.boot_epoch,
            has_recovery: slot.role == Role::Root && self.header.recovery_public.is_some(),
        };
        let mut bytes = kdb::seal_slot(slot.kek, &head, table)?;
        if slot.generation == 0 {
            bytes.resize(kdb::FILE_LEN, 0);
            self.vfs.write_atomic_private(&slot.path, &bytes)?;
        } else {
            let offset = kdb::slot_offset(kdb::slot_index(slot.generation));
            write_in_place(&*self.vfs, &slot.path, offset, &bytes)?;
        }
        if self.read_slot(slot)?.bytes() == table.bytes() {
            Ok(())
        } else {
            Err(CryptoError::IntegrityViolation)
        }
    }

    /// Schreibt `table` unter neuem KEK in Blatt `nr` und trägt den KEK in die Wurzel von `change`
    /// ein. Gültig wird beides erst mit dieser Wurzel. Der KEK wechselt auch beim bloßen Ergänzen:
    /// So öffnet eine alte Kopie der Wurzel keinen späteren Stand des Blatts.
    ///
    /// `reserved` sind vergebene, noch nicht eingetragene `dek_id`. Lässt `poisoned` gesetzt, bis
    /// der Aufrufer den Stand übernommen hat.
    fn stage_leaf(
        &mut self,
        change: &mut Change,
        nr: u16,
        table: &KeyTable,
        epoch: u64,
        reserved: &mut BTreeSet<u32>,
    ) -> Result<()> {
        let policy = self.ctx.policy();
        let mut kek = Zeroizing::new([0u8; 32]);
        crate::zufall::fuellen(kek.as_mut_slice())?;
        let existing = self.directory.leaves().get(usize::from(nr)).copied();
        let base = change.root.as_ref().unwrap_or(&self.table);
        let (root, generation, new_kek_id) = match existing {
            Some(state) => {
                let generation = next_generation(state.generation)?;
                let root = base.with_leaf_kek(nr, &kek, epoch, policy)?;
                (root, generation, None)
            }
            None => {
                let id = leaves::unused_dek_id(random_u32, |c| {
                    reserved.contains(&c) || self.directory.leaf_of(c).is_some()
                })?;
                reserved.insert(id.get());
                let entry = Entry {
                    kind: kdb::KIND_LEAF_KEK,
                    dek_id: id.get(),
                    id_hash: kdb::leaf_id(nr),
                    key: &kek,
                    created_epoch: epoch,
                };
                (base.with_entry(&entry, policy)?, 0, Some(id.get()))
            }
        };
        let slot = SlotRef {
            path: leaf_path(&self.dir, nr),
            role: Role::Leaf,
            kek: &kek,
            epoch,
            generation,
        };
        self.poisoned = true;
        self.write_slot(&slot, table)?;
        change.root = Some(root);
        change.leaves.push(StagedLeaf {
            nr,
            state: LeafState {
                generation,
                len: table.len(),
                stale: existing.is_some(),
            },
            new_kek_id,
        });
        Ok(())
    }

    /// Übernimmt Wurzel und Blätter in den Speicher, nachdem alle auf dem Medium gültig sind.
    fn adopt(&mut self, change: Change, generation: u64) -> Result<()> {
        self.generation = generation;
        if let Some(root) = change.root {
            self.table = root;
        }
        for staged in change.leaves {
            self.directory.set_leaf(staged.nr, staged.state)?;
            if let Some(dek_id) = staged.new_kek_id {
                let at = Location { dek_id, leaf: None };
                self.directory
                    .insert(kdb::KIND_LEAF_KEK, kdb::leaf_id(staged.nr), at)?;
            }
        }
        Ok(())
    }

    /// Schreibt die Wurzel zu `change` unter `epoch_kek` in den ungültigen Platz. Lässt `poisoned`
    /// gesetzt, bis der Aufrufer den Stand übernommen hat.
    fn write_next_root(
        &mut self,
        change: &Change,
        epoch_kek: &[u8; 32],
        epoch: u64,
    ) -> Result<u64> {
        let generation = next_generation(self.generation)?;
        let slot = SlotRef {
            path: kdb_path(&self.dir),
            role: Role::Root,
            kek: epoch_kek,
            epoch,
            generation,
        };
        self.poisoned = true;
        self.write_slot(&slot, change.root.as_ref().unwrap_or(&self.table))?;
        Ok(generation)
    }

    /// Nullt den ungültigen Platz der Wurzel und jedes geänderten Blatts, jeweils erst, nachdem der
    /// gültige gelesen und entschlüsselt wurde.
    fn overwrite_stale(&mut self) -> Result<()> {
        let table = self.read_slot(&self.root_slot()?)?;
        if table.bytes() != self.table.bytes() {
            return Err(CryptoError::IntegrityViolation);
        }
        drop(table);
        self.zero_other_slot(&kdb_path(&self.dir), self.generation)?;
        for (nr, state) in (0u16..).zip(self.directory.leaves().to_vec()) {
            if state.stale {
                drop(self.open_leaf(nr)?);
                self.zero_other_slot(&leaf_path(&self.dir, nr), state.generation)?;
                let clean = LeafState {
                    stale: false,
                    ..state
                };
                self.directory.set_leaf(nr, clean)?;
            }
        }
        Ok(())
    }

    /// Schreibt immer, auch über schon gelesene Nullen: Nach einem gescheiterten `fsync` stünden
    /// sie nur im Seitencache, und der alte Stand läge weiter auf dem Medium.
    fn zero_other_slot(&mut self, path: &Path, generation: u64) -> Result<()> {
        let other = kdb::other_index(kdb::slot_index(generation));
        self.poisoned = true;
        write_in_place(
            &*self.vfs,
            path,
            kdb::slot_offset(other),
            &vec![0u8; kdb::SLOT_LEN],
        )?;
        self.poisoned = false;
        Ok(())
    }

    /// Neuer Epoch-KEK für die Wurzel zu `change`, beide Slots von `keys.hdr` neu.
    fn rotate(&mut self, change: Change, mut header: HeaderV2, kek_pass: &[u8; 32]) -> Result<()> {
        let epoch = next_epoch(&header)?;
        header.epoch_kek_id = epoch;
        let mut epoch_kek = Zeroizing::new([0u8; 32]);
        crate::zufall::fuellen(epoch_kek.as_mut_slice())?;
        let header_file = header.seal(kek_pass, &epoch_kek)?;
        let keks = Keks::new(kek_pass, &epoch_kek, self.ctx.policy())?;

        let generation = self.write_next_root(&change, &epoch_kek, epoch)?;
        self.vfs
            .write_atomic_private(&keys_path(&self.dir), &header_file)?;
        self.header = header;
        self.keks = keks;
        self.adopt(change, generation)?;
        self.poisoned = false;
        Ok(())
    }

    /// Kennung des vorhandenen DEK zu `(kind, id_hash)`.
    pub fn find(&self, kind: KeyKind, id_hash: &[u8; 16]) -> Option<NonZeroU32> {
        self.directory
            .locate(kind.code(), id_hash)
            .and_then(|at| NonZeroU32::new(at.dek_id))
    }

    /// Ob mindestens einer der Einträge `(kind, id_hash)` im Verzeichnis vorhanden ist; reine
    /// RAM-Prüfung ohne I/O.
    pub fn contains_any(&self, targets: &[(KeyKind, [u8; 16])]) -> bool {
        targets
            .iter()
            .any(|(kind, id_hash)| self.directory.locate(kind.code(), id_hash).is_some())
    }

    /// `id_hash` des DEK `dek_id`, wenn er von der Art `kind` ist; ohne I/O. Ein Leser nimmt
    /// damit die Kennung zum Umschlagkopf.
    pub fn id_of(&self, kind: KeyKind, dek_id: NonZeroU32) -> Option<[u8; 16]> {
        self.directory
            .name_of(dek_id.get())
            .and_then(|(k, id_hash)| (k == kind.code()).then_some(id_hash))
    }

    /// Kennung des Stores aus dem [`KeyContext`].
    pub fn store_id(&self) -> [u8; 16] {
        self.ctx.store_id
    }

    /// Alle `(id_hash, dek_id)` der Art `kind`, nach Hash geordnet; ohne I/O.
    pub fn ids(&self, kind: KeyKind) -> impl Iterator<Item = ([u8; 16], NonZeroU32)> + '_ {
        self.directory
            .of_kind(kind.code())
            .filter_map(|(id_hash, at)| Some((*id_hash, NonZeroU32::new(at.dek_id)?)))
    }

    /// Wie [`Self::ensure_keys`] für eine Kennung.
    ///
    /// # Errors
    /// Wie [`Self::ensure_keys`].
    pub fn ensure_key(&mut self, kind: KeyKind, id_hash: &[u8; 16]) -> Result<NonZeroU32> {
        self.ensure_keys(kind, std::slice::from_ref(id_hash))?
            .first()
            .copied()
            .ok_or(CryptoError::IntegrityViolation)
    }

    /// Liefert je Eintrag von `id_hashes` den DEK zu `(kind, id_hash)`, in derselben Reihenfolge,
    /// und legt die fehlenden ohne Rotation an (`B-308`). Kehrt erst zurück, wenn sie dauerhaft
    /// sind. Nach einem Abbruch oder Fehler sind alle fehlenden Kennungen angelegt oder keine.
    ///
    /// Geschrieben werden je betroffenem Blatt ein neuer Platz und eine Wurzel, dann werden die
    /// alten Plätze genullt: `2k + 2` Sync-Aufrufe für `k` vorhandene Blätter.
    ///
    /// # Errors
    /// `InvalidInput` bei offener Rotation; `Storage` mit `LimitExceeded`, wenn nicht alle Platz
    /// haben (dann ist nichts geschrieben; andere Arten als `Hold` lassen 1 021 Plätze für
    /// Aufbewahrungen frei), oder bei I/O.
    pub fn ensure_keys(
        &mut self,
        kind: KeyKind,
        id_hashes: &[[u8; 16]],
    ) -> Result<Vec<NonZeroU32>> {
        let mut seen = BTreeSet::new();
        let missing: Vec<[u8; 16]> = id_hashes
            .iter()
            .filter(|h| self.find(kind, h).is_none() && seen.insert(**h))
            .copied()
            .collect();
        if !missing.is_empty() {
            self.create_keys(kind, &missing)?;
        }
        id_hashes
            .iter()
            .map(|h| self.find(kind, h).ok_or(CryptoError::IntegrityViolation))
            .collect()
    }

    /// Legt DEKs für `missing` an; die Kennungen sind verschieden und fehlen noch.
    fn create_keys(&mut self, kind: KeyKind, missing: &[[u8; 16]]) -> Result<()> {
        self.ensure_anchored()?;
        let holds = self.directory.of_kind(kdb::KIND_HOLD).count();
        leaves::check_capacity(
            kind.code(),
            self.directory.dek_count(),
            holds,
            missing.len(),
        )?;
        let states = self.directory.leaves();
        let root_used = self.table.len().saturating_sub(states.len());
        let posts = leaves::plan(root_used, states, missing.len())?;

        let mut reserved = BTreeSet::new();
        let mut names = Vec::with_capacity(missing.len());
        for &id_hash in missing {
            let dek_id = leaves::unused_dek_id(random_u32, |c| {
                reserved.contains(&c) || self.directory.leaf_of(c).is_some()
            })?;
            reserved.insert(dek_id.get());
            names.push((id_hash, dek_id));
        }

        let policy = self.ctx.policy();
        let epoch = self.header.epoch_kek_id;
        let mut change = Change::default();
        let mut locations = Vec::with_capacity(names.len());
        let mut rest = names.as_slice();
        for (place, count) in posts {
            let (batch, tail) = rest
                .split_at_checked(count)
                .ok_or(CryptoError::IntegrityViolation)?;
            rest = tail;
            let leaf = match place {
                // Steht im Plan immer vorn, also vor jedem Blatt-KEK dieser Wurzel.
                Place::Root => {
                    let root = self
                        .table
                        .with_new_deks(kind.code(), batch, epoch, policy)?;
                    change.root = Some(root);
                    None
                }
                Place::Leaf(nr) | Place::NewLeaf(nr) => {
                    // Höchstens zwei Blatttabellen zugleich: alt und neu, danach neu und geprüft.
                    let old = match place {
                        Place::Leaf(_) => self.open_leaf(nr)?,
                        _ => KeyTable::empty(),
                    };
                    let table = old.with_new_deks(kind.code(), batch, epoch, policy)?;
                    drop(old);
                    self.stage_leaf(&mut change, nr, &table, epoch, &mut reserved)?;
                    Some(nr)
                }
            };
            locations.extend(batch.iter().map(|&(id_hash, dek_id)| {
                let at = Location {
                    dek_id: dek_id.get(),
                    leaf,
                };
                (id_hash, at)
            }));
        }

        let epoch_kek = Zeroizing::new(*self.keks.epoch()?);
        let generation = self.write_next_root(&change, &epoch_kek, epoch)?;
        self.adopt(change, generation)?;
        for (id_hash, at) in locations {
            self.directory.insert(kind.code(), id_hash, at)?;
        }
        self.poisoned = false;
        self.overwrite_stale()
    }

    /// Entfernt den DEK zu `(kind, id_hash)` und rotiert den Epoch-KEK. Rotiert auch, wenn es
    /// keinen solchen DEK gibt, damit ein wiederholter Löschauftrag gleich verläuft. Geschrieben
    /// werden höchstens ein Blatt und die Wurzel.
    ///
    /// Für eine gesetzliche Aufbewahrung legt der Aufrufer vorher den `Hold`-DEK an und schlüsselt
    /// die gesperrten Records darauf um.
    ///
    /// # Errors
    /// `InvalidInput` bei offener Rotation; `Storage` bei I/O.
    pub fn revoke(&mut self, kind: KeyKind, id_hash: &[u8; 16]) -> Result<Rotation<'_>> {
        self.revoke_many(&[(kind, *id_hash)])
    }

    /// Entfernt alle vorhandenen DEKs aus `targets` über Wurzel und alle betroffenen Blätter in
    /// genau einer Epochen-Rotation (`epoch + 1`). Rotiert auch, wenn kein Ziel vorhanden ist.
    ///
    /// Jedes betroffene Blatt wird einzeln geöffnet, gefiltert, geschrieben und wieder freigegeben,
    /// sodass immer höchstens ein Blatt zusätzlich zur Wurzel im Tresor liegt.
    ///
    /// # Errors
    /// `InvalidInput` bei offener Rotation; `Storage` bei I/O.
    pub fn revoke_many(&mut self, targets: &[(KeyKind, [u8; 16])]) -> Result<Rotation<'_>> {
        self.ensure_anchored()?;
        let policy = self.ctx.policy();

        let mut root_targets: BTreeSet<(u8, [u8; 16])> = BTreeSet::new();
        let mut leaf_targets: BTreeMap<u16, BTreeSet<(u8, [u8; 16])>> = BTreeMap::new();
        let mut removed: Vec<(u8, [u8; 16], u32)> = Vec::new();
        let mut seen: BTreeSet<(u8, [u8; 16])> = BTreeSet::new();

        for &(kind, id_hash) in targets {
            let code = kind.code();
            if !seen.insert((code, id_hash)) {
                continue;
            }
            if let Some(at) = self.directory.locate(code, &id_hash) {
                match at.leaf {
                    None => {
                        root_targets.insert((code, id_hash));
                    }
                    Some(nr) => {
                        leaf_targets.entry(nr).or_default().insert((code, id_hash));
                    }
                }
                removed.push((code, id_hash, at.dek_id));
            }
        }

        let mut change = Change::default();
        if !root_targets.is_empty() {
            change.root = Some(self.table.without_many(&root_targets, policy)?);
        }
        if !leaf_targets.is_empty() {
            let epoch = next_epoch(&self.header)?;
            let mut reserved = BTreeSet::new();
            for (nr, leaf_set) in leaf_targets {
                let old = self.open_leaf(nr)?;
                let table = old.without_many(&leaf_set, policy)?;
                drop(old);
                self.stage_leaf(&mut change, nr, &table, epoch, &mut reserved)?;
            }
        }

        let kek_pass = Zeroizing::new(*self.keks.pass()?);
        self.rotate(change, self.header.clone(), &kek_pass)?;
        let ciphers = self
            .ciphers
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner);
        for (code, id_hash, dek_id) in removed {
            self.directory.remove(code, &id_hash);
            ciphers.remove(&dek_id);
        }
        Ok(Rotation { store: self })
    }

    /// Wie [`Self::revoke_many`] für mehrere Kennungen derselben Art; rotiert aber nur, wenn
    /// mindestens ein Eintrag im Verzeichnis vorhanden ist. Fehlt jeder Eintrag, wird ohne I/O
    /// `Ok(None)` geliefert.
    ///
    /// # Errors
    /// Wie [`Self::revoke_many`], sofern mindestens ein Eintrag vorhanden ist.
    pub fn revoke_many_if_present(
        &mut self,
        kind: KeyKind,
        id_hashes: &[[u8; 16]],
    ) -> Result<Option<Rotation<'_>>> {
        let present: Vec<(KeyKind, [u8; 16])> = id_hashes
            .iter()
            .filter(|id_hash| self.directory.locate(kind.code(), id_hash).is_some())
            .map(|&id_hash| (kind, id_hash))
            .collect();
        if present.is_empty() {
            return Ok(None);
        }
        self.revoke_many(&present).map(Some)
    }

    /// Prüft, ob `passphrase` die aktuelle ist. [`Self::change_passphrase`] prüft das nicht.
    ///
    /// # Errors
    /// `InvalidInput` mit derselben Meldung wie beim Entsperren; `Storage` bei I/O.
    pub fn verify_passphrase(&self, passphrase: &SecretString) -> Result<()> {
        let parsed = read_header(&*self.vfs, &self.dir)?;
        let kek = derive_argon2id_key(
            passphrase.expose(),
            &parsed.header.salt,
            &parsed.header.params,
        )?;
        parsed.open_passphrase(&kek).map(drop)
    }

    /// Neue Passphrase mit neuem Salt **und** neuem Epoch-KEK. Der Recovery-Slot bleibt gültig.
    ///
    /// # Errors
    /// `InvalidInput` bei leerer Passphrase oder offener Rotation; `Storage` bei I/O.
    pub fn change_passphrase(&mut self, new: &SecretString) -> Result<Rotation<'_>> {
        self.rotate_to_passphrase(new)?;
        Ok(Rotation { store: self })
    }

    fn rotate_to_passphrase(&mut self, new: &SecretString) -> Result<()> {
        self.ensure_anchored()?;
        let mut header = self.header.clone();
        crate::zufall::fuellen(&mut header.salt)?;
        let kek_pass = derive_argon2id_key(new.expose(), &header.salt, &header.params)?;
        self.rotate(Change::default(), header, &kek_pass)
    }

    fn rewrite_header(&mut self, header: HeaderV2) -> Result<()> {
        let file = header.seal(self.keks.pass()?, self.keks.epoch()?)?;
        self.poisoned = true;
        self.vfs
            .write_atomic_private(&keys_path(&self.dir), &file)?;
        self.header = header;
        self.poisoned = false;
        Ok(())
    }

    /// Legt den Recovery-Slot an oder ersetzt ihn. Das Geheimnis wird nur hier ausgegeben.
    ///
    /// # Errors
    /// `InvalidInput` bei offener Rotation; `Storage` bei I/O.
    pub fn enable_recovery(&mut self) -> Result<RecoverySecret> {
        self.ensure_anchored()?;
        let (secret, public) = keys_v2::generate_recovery()?;
        let mut header = self.header.clone();
        header.recovery_public = Some(public);
        self.rewrite_header(header)?;
        Ok(secret)
    }

    /// Entfernt den Recovery-Slot.
    ///
    /// # Errors
    /// Wie [`Self::enable_recovery`].
    pub fn remove_recovery(&mut self) -> Result<()> {
        self.ensure_anchored()?;
        let mut header = self.header.clone();
        header.recovery_public = None;
        self.rewrite_header(header)
    }

    /// `KeyManager` zum Store-DEK (Dateien und WAL). Je Prozess nur einmal holen, der
    /// Nonce-Zähler liegt in der Instanz.
    ///
    /// # Errors
    /// `IntegrityViolation` ohne Store-DEK.
    pub fn store_key_manager(&self) -> Result<KeyManager> {
        let entry = self
            .table
            .find(|e| e.kind == kdb::KIND_STORE)?
            .ok_or(CryptoError::IntegrityViolation)?;
        KeyManager::from_key(Zeroizing::new(*entry.key))
    }

    /// Führt `use_cipher` mit der `RecordCipher` des DEK aus.
    ///
    /// # Errors
    /// `IntegrityViolation`, wenn es den DEK nicht (mehr) gibt; `Storage`, wenn sein Blatt nicht
    /// lesbar ist.
    pub fn with_cipher<R>(
        &self,
        dek_id: NonZeroU32,
        use_cipher: impl FnOnce(&RecordCipher) -> Result<R>,
    ) -> Result<R> {
        let leaf = self
            .directory
            .leaf_of(dek_id.get())
            .ok_or(CryptoError::IntegrityViolation)?;
        let found = self.ciphers_of(leaf, BTreeSet::from([dek_id]))?;
        let (_, cipher) = found.first().ok_or(CryptoError::IntegrityViolation)?;
        use_cipher(cipher)
    }

    /// Wie [`Self::with_cipher`] für viele DEKs (`B-308`): Jede Schlüsseldatei wird dabei höchstens
    /// einmal gelesen und entschlüsselt. `use_cipher` läuft je verschiedener Kennung einmal, nach
    /// Dateien gruppiert, nicht in der Reihenfolge von `dek_ids`, und ohne gehaltene Sperre.
    ///
    /// # Errors
    /// `IntegrityViolation` vor jedem Zugriff, wenn es eine Kennung nicht gibt; sonst wie
    /// [`Self::with_cipher`] oder der Fehler von `use_cipher`.
    pub fn with_ciphers(
        &self,
        dek_ids: &[NonZeroU32],
        mut use_cipher: impl FnMut(NonZeroU32, &RecordCipher) -> Result<()>,
    ) -> Result<()> {
        let mut files: BTreeMap<Option<u16>, BTreeSet<NonZeroU32>> = BTreeMap::new();
        for &dek_id in dek_ids {
            let leaf = self
                .directory
                .leaf_of(dek_id.get())
                .ok_or(CryptoError::IntegrityViolation)?;
            files.entry(leaf).or_default().insert(dek_id);
        }
        for (leaf, wanted) in files {
            for (dek_id, cipher) in self.ciphers_of(leaf, wanted)? {
                use_cipher(dek_id, &cipher)?;
            }
        }
        Ok(())
    }

    /// Die `RecordCipher` zu `wanted`, alle aus derselben Datei. Gelesen wird sie höchstens einmal.
    fn ciphers_of(
        &self,
        leaf: Option<u16>,
        mut wanted: BTreeSet<NonZeroU32>,
    ) -> Result<Vec<(NonZeroU32, Arc<RecordCipher>)>> {
        // Die Sperre bleibt beim Lesen eines Blatts gehalten: So liegt höchstens eines davon im
        // Tresor, dessen Obergrenze je Prozess gilt, und je DEK entsteht nur eine Instanz.
        let mut cache = self.ciphers.lock().unwrap_or_else(PoisonError::into_inner);
        let mut found = Vec::with_capacity(wanted.len());
        wanted.retain(|&dek_id| match cache.get(&dek_id.get()) {
            Some(cipher) => {
                found.push((dek_id, Arc::clone(cipher)));
                false
            }
            None => true,
        });
        if wanted.is_empty() {
            return Ok(found);
        }
        let opened = leaf.map(|nr| self.open_leaf(nr)).transpose()?;
        for entry in opened.as_ref().unwrap_or(&self.table).entries() {
            let entry = entry?;
            if matches!(entry.kind, kdb::KIND_SIGNING_SEED | kdb::KIND_LEAF_KEK) {
                continue;
            }
            let Some(dek_id) = NonZeroU32::new(entry.dek_id).filter(|id| wanted.remove(id)) else {
                continue;
            };
            let cipher = Arc::new(RecordCipher::new(
                entry.key,
                self.ctx.store_id,
                dek_id,
                entry.created_epoch,
                self.ctx.boot_epoch,
            )?);
            if cache.len() >= MAX_CIPHERS {
                // Kennungen sind zufällig, die Wahl ist also beliebig. Die kleinste ist der
                // Store-DEK und bleibt.
                cache.pop_last();
            }
            cache.insert(dek_id.get(), Arc::clone(&cipher));
            found.push((dek_id, cipher));
        }
        if wanted.is_empty() {
            Ok(found)
        } else {
            Err(CryptoError::IntegrityViolation)
        }
    }

    fn signing_seed(&self) -> Result<&[u8; 32]> {
        Ok(self
            .table
            .find(|e| e.kind == kdb::KIND_SIGNING_SEED)?
            .ok_or(CryptoError::IntegrityViolation)?
            .key)
    }

    /// Öffentlicher Schlüssel der Löschnachweise. Der Betreiber hält ihn zusammen mit der
    /// `store_id` außerhalb des Stores fest (`D-216`).
    ///
    /// # Errors
    /// `IntegrityViolation` ohne Seed-Eintrag.
    pub fn proof_verifying_key(&self) -> Result<[u8; 32]> {
        Ok(deletion_proof::verifying_key(self.signing_seed()?))
    }

    /// Unterschreibt einen Löschnachweis dieses Stores.
    ///
    /// Nach einem gescheiterten Schreibschritt wird nichts mehr unterschrieben: Welcher
    /// Schlüsselstand auf dem Medium liegt, klärt erst erneutes Öffnen (`B-316`).
    ///
    /// # Errors
    /// `InvalidInput` bei fremder `store_id`, einer noch nicht erreichten `key_epoch` oder
    /// unzulässigem Inhalt; `Crypto`, wenn die Registratur gesperrt ist.
    pub fn sign_deletion_proof(&self, input: DeletionProofInput) -> Result<DeletionProofV4> {
        self.ensure_writable()?;
        if input.key_epoch > self.header.epoch_kek_id {
            return Err(CryptoError::InvalidInput(
                "Löschnachweis für eine noch nicht erreichte Schlüssel-Epoche".to_string(),
            ));
        }
        if input.store_id != self.ctx.store_id {
            return Err(CryptoError::InvalidInput(
                "Löschnachweis für einen fremden Store".to_string(),
            ));
        }
        DeletionProofV4::sign(self.signing_seed()?, input)
    }

    /// Vernichtet das Schlüsselmedium ([`Self::wipe_medium`]). Die Schlüssel im Speicher werden mit
    /// `self` genullt.
    ///
    /// # Errors
    /// Wie [`Self::wipe_medium`].
    pub fn emergency_wipe(self) -> Result<()> {
        Self::wipe_medium(&*self.vfs, &self.dir)
    }

    /// Überschreibt `keys.hdr` (alle Slots), die Wurzel und danach alle Blätter und Temp-Dateien
    /// mit Nullen und entfernt sie. Braucht keine Schlüssel und ist wiederholbar, setzt also auch
    /// eine unterbrochene Vernichtung fort. Auf SSD, CoW- und Journal-Dateisystemen können ältere
    /// Kopien erhalten bleiben (`SPEC §9.2`). Eine noch offene Registratur ist vorher zu schließen
    /// ([`Self::emergency_wipe`]).
    ///
    /// Vor dem ersten Schritt entsteht die Sperrdatei `keys.wipe`; erst nach vollständigem Erfolg
    /// verschwindet sie. Solange sie liegt, lehnt jedes Öffnen und Anlegen ab (`B-320`).
    ///
    /// # Errors
    /// `WipeIncomplete` mit dem ersten Fehler; die übrigen Schritte werden trotzdem ausgeführt.
    /// Was sich nicht überschreiben ließ, bleibt für den nächsten Aufruf liegen.
    pub fn wipe_medium(vfs: &dyn Vfs, dir: &Path) -> Result<()> {
        let keys_dir = dir.join(KEYS_DIR);
        let marker = dir.join(WIPE_MARKER);
        // Scheitert die Sperre, wird trotzdem vernichtet; gelingt alles, fehlt sie nicht.
        let marked = vfs.write_atomic_private(&marker, &[]);
        // Diese beiden zuerst: Ohne Epoch-KEK ist die Wurzel, ohne Wurzel jedes Blatt unlesbar.
        let header = wipe_file(vfs, &keys_path(dir), dir);
        let root = wipe_file(vfs, &kdb_path(dir), &keys_dir);
        let header_rest = wipe_matching(vfs, dir, KEYS_FILE);
        let leaves = wipe_matching(vfs, &keys_dir, SUBJECTS_STEM);
        let wiped = header.and(root).and(header_rest).and(leaves);
        let finished = wiped.and_then(|()| wipe_file(vfs, &marker, dir));
        finished.map_err(|cause| CryptoError::WipeIncomplete {
            locked: marked.is_ok(),
            cause: Box::new(cause),
        })
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod negativprobe_tests;
