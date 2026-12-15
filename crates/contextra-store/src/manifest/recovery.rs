//! # Manifest-Wiederherstellung (Ring 1)
//!
//! Liest vorhandene Manifest-Dateien beim Start und baut das aktive VersionSet auf.

use super::MAX_MANIFEST_ENTRY_SIZE;

/// Evaluates whether a truncated tail frame is a plausible tail truncation resulting from power loss,
/// rather than a corrupted length header in the middle of a file.
///
/// `claimed_len` is the 4-byte frame length stored in the header (`crc` + `payload`).
/// `partial` is whatever payload bytes (including the initial 4-byte CRC) were read up to EOF.
#[deny(clippy::indexing_slicing)]
pub(super) fn is_valid_tail_truncation_candidate(claimed_len: usize, partial: &[u8]) -> bool {
    // Minimum possible frame size for any ManifestEntry is 10 bytes (Remove with 1-char path)
    if claimed_len < 10 || claimed_len > MAX_MANIFEST_ENTRY_SIZE as usize {
        return false;
    }

    if partial.len() >= 5 {
        let op_tag = match partial.get(4) {
            Some(&tag) => tag,
            None => return false,
        };
        let remaining = match partial.get(5..) {
            Some(rem) => rem,
            None => return false,
        };

        match op_tag {
            0 => {
                // Add: min size 18 bytes
                if claimed_len < 18 {
                    return false;
                }
                if remaining.len() >= 12 {
                    if let Some(slice) = remaining.get(8..12) {
                        if let Ok(bytes) = slice.try_into() {
                            let path_len = u32::from_le_bytes(bytes) as usize;
                            let expected_total_len = 4 + 1 + 8 + 4 + path_len;
                            if claimed_len != expected_total_len {
                                return false;
                            }
                        }
                    }
                }
            }
            1 => {
                // Remove: min size 10 bytes
                if claimed_len < 10 {
                    return false;
                }
                if remaining.len() >= 4 {
                    if let Some(slice) = remaining.get(0..4) {
                        if let Ok(bytes) = slice.try_into() {
                            let path_len = u32::from_le_bytes(bytes) as usize;
                            let expected_total_len = 4 + 1 + 4 + path_len;
                            if claimed_len != expected_total_len {
                                return false;
                            }
                        }
                    }
                }
            }
            2 => {
                // RollbackComplete: exact size 13 bytes
                if claimed_len != 13 {
                    return false;
                }
            }
            3 => {
                // Replace: min size 30 bytes
                if claimed_len < 30 {
                    return false;
                }
                if remaining.len() >= 20 {
                    if let Some(added_slice) = remaining.get(16..20) {
                        if let Ok(added_bytes) = added_slice.try_into() {
                            let added_path_len = u32::from_le_bytes(added_bytes) as usize;
                            if remaining.len() >= 20 + added_path_len + 4 {
                                let offset = 20 + added_path_len;
                                if let Some(cnt_slice) = remaining.get(offset..offset + 4) {
                                    if let Ok(cnt_bytes) = cnt_slice.try_into() {
                                        let removed_count = u32::from_le_bytes(cnt_bytes) as usize;

                                        let mut rem_offset = offset + 4;
                                        let mut calculated_len =
                                            4 + 1 + 8 + 8 + 4 + added_path_len + 4;
                                        let mut all_removed_parsed = true;
                                        for _ in 0..removed_count {
                                            if remaining.len() >= rem_offset + 4 {
                                                if let Some(r_slice) =
                                                    remaining.get(rem_offset..rem_offset + 4)
                                                {
                                                    if let Ok(r_bytes) = r_slice.try_into() {
                                                        let r_len =
                                                            u32::from_le_bytes(r_bytes) as usize;
                                                        rem_offset += 4 + r_len;
                                                        calculated_len += 4 + r_len;
                                                    } else {
                                                        all_removed_parsed = false;
                                                        break;
                                                    }
                                                } else {
                                                    all_removed_parsed = false;
                                                    break;
                                                }
                                            } else {
                                                all_removed_parsed = false;
                                                break;
                                            }
                                        }
                                        if all_removed_parsed && claimed_len != calculated_len {
                                            return false;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            _ => {
                // Unknown op_tag is definitely corruption
                return false;
            }
        }
    }

    true
}

/// Validates whether a truncated manifest v2 frame at `entry_pos` is a plausible tail
/// truncation rather than mid-file length corruption.
#[deny(clippy::indexing_slicing)]
pub(super) fn is_valid_v2_tail_truncation_candidate(
    claimed_len: usize,
    entry_pos: usize,
    partial: &[u8],
) -> bool {
    const MAX_V2_FRAME_LEN: usize = 64 * 1024 * 1024;
    const MAX_NAME_LEN: usize = 4096;

    enum Step<T> {
        Parsed(T),
        Truncated,
    }

    fn read_u8(buf: &[u8], pos: &mut usize) -> Step<u8> {
        let Some(&b) = buf.get(*pos) else {
            return Step::Truncated;
        };
        *pos += 1;
        Step::Parsed(b)
    }

    fn read_u16(buf: &[u8], pos: &mut usize) -> Step<u16> {
        let Some(end) = pos.checked_add(2) else {
            return Step::Truncated;
        };
        let Some(slice) = buf.get(*pos..end) else {
            return Step::Truncated;
        };
        let Ok(bytes): Result<[u8; 2], _> = slice.try_into() else {
            return Step::Truncated;
        };
        *pos = end;
        Step::Parsed(u16::from_le_bytes(bytes))
    }

    fn read_u32(buf: &[u8], pos: &mut usize) -> Step<u32> {
        let Some(end) = pos.checked_add(4) else {
            return Step::Truncated;
        };
        let Some(slice) = buf.get(*pos..end) else {
            return Step::Truncated;
        };
        let Ok(bytes): Result<[u8; 4], _> = slice.try_into() else {
            return Step::Truncated;
        };
        *pos = end;
        Step::Parsed(u32::from_le_bytes(bytes))
    }

    fn skip_bytes(buf: &[u8], pos: &mut usize, len: usize) -> Step<()> {
        let Some(end) = pos.checked_add(len) else {
            return Step::Truncated;
        };
        if buf.get(*pos..end).is_none() {
            return Step::Truncated;
        }
        *pos = end;
        Step::Parsed(())
    }

    fn skip_name(buf: &[u8], pos: &mut usize) -> Option<Step<()>> {
        let name_len = match read_u16(buf, pos) {
            Step::Parsed(n) => n as usize,
            Step::Truncated => return Some(Step::Truncated),
        };
        if name_len == 0 || name_len > MAX_NAME_LEN {
            return None;
        }
        Some(skip_bytes(buf, pos, name_len))
    }

    /// Optionaler Name (Flag, `u16`-Länge, Bytes); `None` = ungültiges Flag.
    fn skip_str_opt(buf: &[u8], pos: &mut usize) -> Option<Step<()>> {
        match read_u8(buf, pos) {
            Step::Truncated => Some(Step::Truncated),
            Step::Parsed(0) => Some(Step::Parsed(())),
            Step::Parsed(1) => Some(match read_u16(buf, pos) {
                Step::Parsed(len) => skip_bytes(buf, pos, usize::from(len)),
                Step::Truncated => Step::Truncated,
            }),
            Step::Parsed(_) => None,
        }
    }

    /// Rumpf eines `FusedFlush` (op-Tag 8), Spiegel von `encode_v2_entry`.
    fn skip_fused_flush(buf: &[u8], pos: &mut usize) -> Option<Step<()>> {
        macro_rules! step {
            ($e:expr) => {
                match $e {
                    Step::Parsed(v) => v,
                    Step::Truncated => return Some(Step::Truncated),
                }
            };
        }
        // applied_seq
        step!(skip_bytes(buf, pos, 8));
        for _ in 0..step!(read_u32(buf, pos)) {
            step!(skip_name(buf, pos)?);
        }
        for _ in 0..3 {
            step!(skip_str_opt(buf, pos)?);
        }
        for _ in 0..step!(read_u32(buf, pos)) {
            // Art, Mandant, Collection, Generation, Slot-Bereich.
            step!(skip_bytes(buf, pos, 1 + 8 + 4 + 8 + 4 + 4));
            let name_len = step!(read_u16(buf, pos));
            // Dateiname, BLAKE3-Präfix, Dateigröße.
            step!(skip_bytes(buf, pos, usize::from(name_len) + 8 + 8));
        }
        let snapshots = match step!(read_u8(buf, pos)) {
            0 => 0,
            1 => 1,
            2 => step!(read_u32(buf, pos)),
            _ => return None,
        };
        for _ in 0..snapshots {
            step!(skip_bytes(buf, pos, 4));
            step!(skip_str_opt(buf, pos)?);
        }
        Some(Step::Parsed(()))
    }

    if !(5..=MAX_V2_FRAME_LEN).contains(&claimed_len) {
        return false;
    }

    let Some(&frame_tag) = partial.get(4) else {
        // Fewer than 5 bytes available (truncated inside CRC or tag).
        return true;
    };

    if (entry_pos == 5 && frame_tag != 2) || (entry_pos != 5 && frame_tag != 1) {
        return false;
    }

    let mut p = 5usize;
    match frame_tag {
        1 => {
            if claimed_len < 9 {
                return false;
            }
            let count = match read_u32(partial, &mut p) {
                Step::Parsed(c) => c,
                Step::Truncated => return true,
            };
            for _ in 0..count {
                let op_tag = match read_u8(partial, &mut p) {
                    Step::Parsed(t) => t,
                    Step::Truncated => return true,
                };
                match op_tag {
                    1 => {
                        match skip_name(partial, &mut p) {
                            Some(Step::Parsed(())) => {}
                            Some(Step::Truncated) => return true,
                            None => return false,
                        }
                        if matches!(skip_bytes(partial, &mut p, 8), Step::Truncated) {
                            return true;
                        }
                    }
                    2 => {
                        let removed_count = match read_u32(partial, &mut p) {
                            Step::Parsed(c) => c,
                            Step::Truncated => return true,
                        };
                        if removed_count > 1_000_000 {
                            return false;
                        }
                        for _ in 0..removed_count {
                            match skip_name(partial, &mut p) {
                                Some(Step::Parsed(())) => {}
                                Some(Step::Truncated) => return true,
                                None => return false,
                            }
                        }
                        match skip_name(partial, &mut p) {
                            Some(Step::Parsed(())) => {}
                            Some(Step::Truncated) => return true,
                            None => return false,
                        }
                        if matches!(skip_bytes(partial, &mut p, 8), Step::Truncated) {
                            return true;
                        }
                    }
                    3 => match skip_name(partial, &mut p) {
                        Some(Step::Parsed(())) => {}
                        Some(Step::Truncated) => return true,
                        None => return false,
                    },
                    4 => {
                        if matches!(skip_bytes(partial, &mut p, 8), Step::Truncated) {
                            return true;
                        }
                    }
                    5 => {
                        if matches!(skip_bytes(partial, &mut p, 32), Step::Truncated) {
                            return true;
                        }
                    }
                    6 => {
                        if matches!(skip_bytes(partial, &mut p, 4), Step::Truncated) {
                            return true;
                        }
                    }
                    7 => {
                        // Segment-ID, Offset, Anker-Tag, HWM-Sequenz.
                        if matches!(skip_bytes(partial, &mut p, 4 + 8 + 16 + 8), Step::Truncated) {
                            return true;
                        }
                    }
                    8 => match skip_fused_flush(partial, &mut p) {
                        Some(Step::Parsed(())) => {}
                        Some(Step::Truncated) => return true,
                        None => return false,
                    },
                    _ => return false,
                }
            }
            p == claimed_len
        }
        2 => {
            if claimed_len < 18 {
                return false;
            }
            let live_count = match read_u32(partial, &mut p) {
                Step::Parsed(c) => c,
                Step::Truncated => return true,
            };
            for _ in 0..live_count {
                match skip_name(partial, &mut p) {
                    Some(Step::Parsed(())) => {}
                    Some(Step::Truncated) => return true,
                    None => return false,
                }
                if matches!(skip_bytes(partial, &mut p, 8), Step::Truncated) {
                    return true;
                }
            }
            let dead_count = match read_u32(partial, &mut p) {
                Step::Parsed(c) => c,
                Step::Truncated => return true,
            };
            for _ in 0..dead_count {
                match skip_name(partial, &mut p) {
                    Some(Step::Parsed(())) => {}
                    Some(Step::Truncated) => return true,
                    None => return false,
                }
            }
            let rollback_count = match read_u32(partial, &mut p) {
                Step::Parsed(c) => c,
                Step::Truncated => return true,
            };
            for _ in 0..rollback_count {
                if matches!(skip_bytes(partial, &mut p, 8), Step::Truncated) {
                    return true;
                }
            }
            let hwm_tag = match read_u8(partial, &mut p) {
                Step::Parsed(t) => t,
                Step::Truncated => return true,
            };
            match hwm_tag {
                0 => {}
                1 => {
                    if matches!(skip_bytes(partial, &mut p, 32), Step::Truncated) {
                        return true;
                    }
                }
                _ => return false,
            }
            p == claimed_len
        }
        _ => false,
    }
}
