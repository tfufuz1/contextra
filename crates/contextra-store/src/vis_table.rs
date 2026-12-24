//! Plattenkodierung der Sichtbarkeit (`D-94`): einzige Stelle außerhalb von WAL, Manifest und
//! Katalogzeilen, die `CommitSeq` aus Plattenbytes zurückgewinnt.

use contextra_types::CommitSeq;

/// Kodierung von „nie zurückgezogen“.
const NEVER_WIRE: u64 = u64::MAX;

/// Plattenkodierung eines `ret_seq` (`None` = nie zurückgezogen). Einzige Stelle für
/// `NEVER_WIRE`; auch der Segmentcontainer `CSG2` (Art `vis`) nutzt sie (`D-94`).
pub(crate) fn ret_to_wire(ret: Option<CommitSeq>) -> u64 {
    ret.map_or(NEVER_WIRE, CommitSeq::as_u64)
}

/// Dekodiert ein `ins_seq` von der Platte (`D-94`: `from_wire` nur in Wire-Dekodern).
pub(crate) fn ins_from_wire(raw: u64) -> CommitSeq {
    CommitSeq::from_wire(raw)
}

/// Dekodiert ein `ret_seq` von der Platte; `NEVER_WIRE` ergibt `None`.
pub(crate) fn ret_from_wire(raw: u64) -> Option<CommitSeq> {
    (raw != NEVER_WIRE).then_some(CommitSeq::from_wire(raw))
}
