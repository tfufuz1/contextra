//! # Schlüssel der Katalogzeilen (`B-585`, `DR1-12`)
//!
//! Ein Byte vorn trennt die Arten, alle Zahlen stehen big-endian. Damit liegen die Zeilen einer
//! Collection beieinander, und [`CatalogKey`] ordnet genauso wie seine Bytes.
//!
//! | Präfix | Schlüssel danach | Wert |
//! | --- | --- | --- |
//! | `0x01` | `1 u16`, erste Sequenz `u64` | Block des Zeitindex |
//! | `0x02` | Mandant `u64`, Collection `u32` | Stand der Collection |
//! | `0x03` | Mandant, Collection, Dokumentschlüssel | Zustand der Quelle |
//! | `0x06` | Mandant, Collection, Generation `u64`, Slot `u32` | Sequenz der Ausblendung |
//!
//! `0x04` und `0x05` sind für Manifeste und Datensätze vergeben (Schritt 8). Die Werte stehen in
//! `lsm/catalog_kv.rs`; dieses Modul hängt nicht am Speicherpfad, das Loom-Modell des Gates
//! braucht es.

use bytes::Bytes;
use contextra_ports::erasure::KeyPattern;
use contextra_types::{
    CatalogColId, ChunkSlot, CommitSeq, ContextraError, DocKey, GenerationId, Result, TenantId,
};

pub(crate) const PREFIX_SYSTEM: u8 = 0x01;
const PREFIX_COLLECTION: u8 = 0x02;
const PREFIX_SOURCE: u8 = 0x03;
const PREFIX_RETIRED: u8 = 0x06;

const SYSTEM_TIME_INDEX: u16 = 1;
pub(crate) fn malformed(what: &str) -> ContextraError {
    ContextraError::Serialization(format!("Katalogzeile: {what}").into())
}

/// Kleinster Schlüssel hinter allen Katalogzeilen.
pub(crate) const BEYOND_ROWS: [u8; 1] = [PREFIX_RETIRED + 1];

/// `true` für Schlüssel des Stores. Rohe Schreibzugriffe darauf sind verboten.
pub(crate) fn is_reserved(key: &[u8]) -> bool {
    key.first()
        .is_some_and(|p| (PREFIX_SYSTEM..=PREFIX_RETIRED).contains(p))
}

/// Collection eines Mandanten.
pub(crate) type ColRef = (TenantId, CatalogColId);

/// Schlüssel einer Zeile. Die abgeleitete Ordnung ist die der kodierten Bytes, deshalb stehen
/// Varianten und Felder in Schlüsselreihenfolge.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum CatalogKey {
    TimeIndex(CommitSeq),
    Collection(ColRef),
    Source(ColRef, DocKey),
    Retired(ColRef, GenerationId, ChunkSlot),
}

impl CatalogKey {
    pub(crate) fn encode(&self) -> Vec<u8> {
        fn scoped(prefix: u8, col: &ColRef) -> Vec<u8> {
            let mut out = vec![prefix];
            out.extend_from_slice(&col.0.as_u64().to_be_bytes());
            out.extend_from_slice(&col.1.as_u32().to_be_bytes());
            out
        }
        match self {
            Self::TimeIndex(first) => {
                let mut out = vec![PREFIX_SYSTEM];
                out.extend_from_slice(&SYSTEM_TIME_INDEX.to_be_bytes());
                out.extend_from_slice(&first.as_u64().to_be_bytes());
                out
            }
            Self::Collection(col) => scoped(PREFIX_COLLECTION, col),
            Self::Source(col, doc_key) => {
                let mut out = scoped(PREFIX_SOURCE, col);
                out.extend_from_slice(doc_key.as_bytes());
                out
            }
            Self::Retired(col, gen, slot) => {
                let mut out = scoped(PREFIX_RETIRED, col);
                out.extend_from_slice(&gen.as_u64().to_be_bytes());
                out.extend_from_slice(&slot.as_u32().to_be_bytes());
                out
            }
        }
    }

    /// Liest einen Schlüssel mit reserviertem Präfix.
    ///
    /// # Errors
    /// `Serialization` bei unbekannter Art oder falscher Länge.
    pub(crate) fn decode(key: &[u8]) -> Result<Self> {
        let mut r = Reader(key);
        let prefix = r.u8()?;
        if prefix == PREFIX_SYSTEM {
            if u16::from_be_bytes(r.array()?) != SYSTEM_TIME_INDEX {
                return Err(malformed("unbekannter Systemschlüssel"));
            }
            let first = CommitSeq::from_wire(u64::from_be_bytes(r.array()?));
            r.finish()?;
            return Ok(Self::TimeIndex(first));
        }
        let col = (
            TenantId(u64::from_be_bytes(r.array()?)),
            CatalogColId(u32::from_be_bytes(r.array()?)),
        );
        match prefix {
            PREFIX_COLLECTION => {
                r.finish()?;
                Ok(Self::Collection(col))
            }
            PREFIX_SOURCE => Ok(Self::Source(col, DocKey::try_new(r.0.to_vec())?)),
            PREFIX_RETIRED => {
                let gen = GenerationId(u64::from_be_bytes(r.array()?));
                let slot = ChunkSlot(u32::from_be_bytes(r.array()?));
                r.finish()?;
                Ok(Self::Retired(col, gen, slot))
            }
            _ => Err(malformed("unbekanntes Präfix")),
        }
    }
}

/// Manifestschlüssel des Dokuments, zu dem eine Quellenzeile gehört; `None` für jeden anderen
/// Schlüssel. Ein Löschauftrag nennt nur das Manifest.
pub(crate) fn source_owner(key: &[u8]) -> Option<Bytes> {
    // Vorprüfung ohne Allokation: Das Gate fragt für jeden gelesenen Schlüssel.
    if key.first() != Some(&PREFIX_SOURCE) {
        return None;
    }
    match CatalogKey::decode(key) {
        Ok(CatalogKey::Source((tenant, col), doc_key)) => {
            Some(crate::record::manifest_key(tenant, col, &doc_key))
        }
        Ok(_) | Err(_) => None,
    }
}

/// Eigentümerschlüssel einer Katalogzeile (`0x02` Collection, `0x03` Quelle, `0x06` Retired),
/// dessen Löschung diese Katalogzeile physisch mit entfernt (`B-585`, `AP6`):
///
/// - `0x02` (`Collection(t, c)`) → `t:{t}:c:{c}:` (wird von Collection- und Mandanten-Löschung
///   erfasst, nie von einzelnen Dokumentlöschungen; verhindert Reste des Klartext-Namens),
/// - `0x03` (`Source(t, c, doc)`) → `t:{t}:c:{c}:dm:{doc}`,
/// - `0x06` (`Retired(t, c, g, s)`) → `t:{t}:c:{c}:g:{g}:r:{slot_be32}`.
pub(crate) fn catalog_owner(key: &[u8]) -> Option<Bytes> {
    // Vorprüfung ohne Allokation: Das Gate fragt für jeden gelesenen Schlüssel.
    match key.first().copied()? {
        PREFIX_SOURCE => source_owner(key),
        PREFIX_COLLECTION => match CatalogKey::decode(key) {
            Ok(CatalogKey::Collection((tenant, col))) => Some(Bytes::from(
                format!("t:{}:c:{}:", tenant.as_u64(), col.as_u32()).into_bytes(),
            )),
            Ok(_) | Err(_) => None,
        },
        PREFIX_RETIRED => match CatalogKey::decode(key) {
            Ok(CatalogKey::Retired((tenant, col), gen, slot)) => {
                Some(crate::record::record_key(tenant, col, gen, slot))
            }
            Ok(_) | Err(_) => None,
        },
        _ => None,
    }
}

/// Anfang der Quellenzeilen, die ein Löschmuster über Manifeste mit erfasst. Endet ein Präfix
/// mitten in einer Zahl, trifft es vorsichtshalber alle Zeilen der nächstgrößeren Einheit.
pub(crate) fn source_sibling_prefix(pattern: &KeyPattern) -> Option<Vec<u8>> {
    let bytes = pattern.bytes();
    if let Some((tenant, col, doc_key)) = crate::record::decode_manifest_key(bytes) {
        return Some(CatalogKey::Source((tenant, col), doc_key).encode());
    }
    if matches!(pattern, KeyPattern::Exact(_)) || crate::record::is_slot_key_prefix(bytes) {
        return None;
    }
    let mut out = vec![PREFIX_SOURCE];
    let Some((tenant, rest)) = terminated_number(bytes, b"t:") else {
        return Some(out);
    };
    out.extend_from_slice(&tenant.to_be_bytes());
    if let Some((col, _)) = terminated_number(rest, b"c:") {
        match u32::try_from(col) {
            Ok(col) => out.extend_from_slice(&col.to_be_bytes()),
            // Eine solche Collection gibt es nicht.
            Err(_) => return None,
        }
    }
    Some(out)
}

/// Alle Katalog-Präfixe (`0x02`, `0x03`, `0x06`), die ein Löschmuster direkt oder über
/// [`catalog_owner`] erfassen kann (`AP6`). Konservativ für `scope_touches_sstable`:
/// falsch-positiv erlaubt, falsch-negativ verboten.
pub(crate) fn catalog_sibling_prefixes(pattern: &KeyPattern) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let bytes = pattern.bytes();
    if is_reserved(bytes) {
        out.push(bytes.to_vec());
    }
    if let Some(source_pfx) = source_sibling_prefix(pattern) {
        out.push(source_pfx);
    }
    if let Some(col_pfx) = collection_sibling_prefix(pattern) {
        out.push(col_pfx);
    }
    if let Some(ret_pfx) = retired_sibling_prefix(pattern) {
        out.push(ret_pfx);
    }
    out
}

/// Anfang der `0x02`-Collection-Zeilen, deren Eigentümer `t:{t}:c:{c}:` von `pattern`
/// getroffen werden kann.
fn collection_sibling_prefix(pattern: &KeyPattern) -> Option<Vec<u8>> {
    let bytes = pattern.bytes();
    match pattern {
        KeyPattern::Exact(_) => {
            let (tenant, rest) = terminated_number(bytes, b"t:")?;
            let (col, rest) = terminated_number(rest, b"c:")?;
            if !rest.is_empty() {
                return None;
            }
            let Ok(col) = u32::try_from(col) else {
                return None;
            };
            Some(CatalogKey::Collection((TenantId(tenant), CatalogColId(col))).encode())
        }
        KeyPattern::Prefix(_) => {
            if !bytes.starts_with(b"t:") && !b"t:".starts_with(bytes) {
                return None;
            }
            let mut out = vec![PREFIX_COLLECTION];
            let Some((tenant, rest)) = terminated_number(bytes, b"t:") else {
                return Some(out);
            };
            out.extend_from_slice(&tenant.to_be_bytes());
            if rest.is_empty() {
                return Some(out);
            }
            if let Some((col, tail)) = terminated_number(rest, b"c:") {
                if !tail.is_empty() {
                    // Länger als `t:{t}:c:{c}:` (z. B. `:g:0:r:` oder `:dm:`): trifft nie `0x02`.
                    return None;
                }
                let Ok(col) = u32::try_from(col) else {
                    return None;
                };
                out.extend_from_slice(&col.to_be_bytes());
                return Some(out);
            }
            // Präfix endet innerhalb von `c:{num}` (z. B. `t:1:c:` oder `t:1:c:1`): konservativ alle
            // Collections des Mandanten. Alles andere (z. B. `t:1:cat:`) trifft nie `t:1:c:`.
            if rest.starts_with(b"c:") || b"c:".starts_with(rest) {
                Some(out)
            } else {
                None
            }
        }
    }
}

/// Anfang der `0x06`-Retired-Zeilen, deren Eigentümer `t:{t}:c:{c}:g:{g}:r:{slot_be32}` von
/// `pattern` getroffen werden kann.
fn retired_sibling_prefix(pattern: &KeyPattern) -> Option<Vec<u8>> {
    let bytes = pattern.bytes();
    match pattern {
        KeyPattern::Exact(_) => {
            let (tenant, col, gen, slot) = crate::record::decode_record_key(bytes)?;
            Some(CatalogKey::Retired((tenant, col), gen, slot).encode())
        }
        KeyPattern::Prefix(_) => {
            if !bytes.starts_with(b"t:") && !b"t:".starts_with(bytes) {
                return None;
            }
            let mut out = vec![PREFIX_RETIRED];
            let Some((tenant, rest)) = terminated_number(bytes, b"t:") else {
                return Some(out);
            };
            out.extend_from_slice(&tenant.to_be_bytes());
            if rest.is_empty() {
                return Some(out);
            }
            let Some((col, rest)) = terminated_number(rest, b"c:") else {
                return (rest.starts_with(b"c:") || b"c:".starts_with(rest)).then_some(out);
            };
            let Ok(col) = u32::try_from(col) else {
                return None;
            };
            out.extend_from_slice(&col.to_be_bytes());
            if rest.is_empty() {
                return Some(out);
            }
            let Some((gen, rest)) = terminated_number(rest, b"g:") else {
                return (rest.starts_with(b"g:") || b"g:".starts_with(rest)).then_some(out);
            };
            out.extend_from_slice(&gen.to_be_bytes());
            if rest.is_empty() {
                return Some(out);
            }
            if let Some(slot_prefix) = rest.strip_prefix(b"r:") {
                if slot_prefix.len() > 4 {
                    return None;
                }
                out.extend_from_slice(slot_prefix);
                return Some(out);
            }
            b"r:".starts_with(rest).then_some(out)
        }
    }
}

/// Liest `{tag}{zahl}:` und liefert Zahl und Rest.
fn terminated_number<'a>(bytes: &'a [u8], tag: &[u8]) -> Option<(u64, &'a [u8])> {
    let rest = bytes.strip_prefix(tag)?;
    let end = rest.iter().position(|b| *b == b':')?;
    let (digits, rest) = rest.split_at_checked(end)?;
    let number = digits.iter().try_fold(0u64, |acc, b| {
        let digit = b.is_ascii_digit().then(|| u64::from(b - b'0'))?;
        acc.checked_mul(10)?.checked_add(digit)
    })?;
    (!digits.is_empty()).then_some((number, rest.get(1..)?))
}

/// Liest feste Felder von vorn; der Rest steht in `.0`.
pub(crate) struct Reader<'a>(pub(crate) &'a [u8]);

impl<'a> Reader<'a> {
    pub(crate) fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let (head, tail) = self
            .0
            .split_at_checked(n)
            .ok_or_else(|| malformed("zu kurz"))?;
        self.0 = tail;
        Ok(head)
    }

    pub(crate) fn array<const N: usize>(&mut self) -> Result<[u8; N]> {
        let (head, tail) = self
            .0
            .split_first_chunk::<N>()
            .ok_or_else(|| malformed("zu kurz"))?;
        self.0 = tail;
        Ok(*head)
    }

    pub(crate) fn u8(&mut self) -> Result<u8> {
        self.array::<1>().map(|[b]| b)
    }

    pub(crate) fn u32(&mut self) -> Result<u32> {
        self.array().map(u32::from_le_bytes)
    }

    pub(crate) fn u64(&mut self) -> Result<u64> {
        self.array().map(u64::from_le_bytes)
    }

    pub(crate) fn finish(&self) -> Result<()> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(malformed("überzählige Bytes"))
        }
    }
}
