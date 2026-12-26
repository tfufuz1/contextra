//! Vollständigkeit komprimierter Ströme (`B-613`).
//!
//! `lopdf` protokolliert einen abgeschnittenen oder defekten Flate- oder LZW-Strom nur und
//! liefert die Teilausgabe. Endet sie an einer Operatorgrenze, fehlt Text ohne Meldung.
//! Geprüft wird deshalb je Filterstufe, ob der Strom sein Ende erreicht. Die Ausgabe wird
//! dabei verworfen; ihre Größe hat der Aufrufer schon begrenzt.

use flate2::{Decompress, FlushDecompress, Status};
use weezl::{decode::Decoder, BitOrder, LzwStatus};

/// `true`, wenn jede Flate- und LZW-Stufe von `stream` vollständig ist. `cap` begrenzt die
/// Ausgabe der Vorstufen.
pub(super) fn is_complete(stream: &lopdf::Stream, cap: usize) -> Result<bool, lopdf::Error> {
    // `filters` meldet auch ein fehlendes `/Filter` als Fehler; dann gibt es nichts zu prüfen.
    if matches!(stream.dict.get(b"Filter"), Err(_) | Ok(lopdf::Object::Null)) {
        return Ok(true);
    }
    let filters = stream.filters()?;
    for (stage, filter) in filters.iter().enumerate() {
        let lzw = match *filter {
            b"FlateDecode" | b"Fl" => false,
            b"LZWDecode" | b"LZW" => true,
            _ => continue,
        };
        let input = if stage == 0 {
            stream.content.clone()
        } else {
            prefix(stream, stage).decompressed_content_with_limit(cap)?
        };
        if input.is_empty() {
            continue;
        }
        let complete = if lzw {
            lzw_ends(&input, early_change(stream, stage))
        } else {
            deflate_ends(&input)
        };
        if !complete {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Kopie von `stream` mit den ersten `stages` Filtern.
fn prefix(stream: &lopdf::Stream, stages: usize) -> lopdf::Stream {
    let mut head = stream.clone();
    for key in [b"Filter".as_slice(), b"DecodeParms".as_slice()] {
        if let Ok(lopdf::Object::Array(parts)) = stream.dict.get(key) {
            let parts = parts.iter().take(stages).cloned().collect();
            head.dict.set(key, lopdf::Object::Array(parts));
        }
    }
    head
}

/// `/EarlyChange` der LZW-Stufe; Vorgabe 1.
fn early_change(stream: &lopdf::Stream, stage: usize) -> bool {
    let params = match stream.dict.get(b"DecodeParms") {
        Ok(lopdf::Object::Array(parts)) => match parts.get(stage) {
            Some(lopdf::Object::Dictionary(dict)) => dict,
            _ => return true,
        },
        Ok(lopdf::Object::Dictionary(dict)) => dict,
        _ => return true,
    };
    !matches!(params.get(b"EarlyChange"), Ok(lopdf::Object::Integer(0)))
}

/// Ob die Deflate-Daten ihren Schlussblock erreichen. Ein fehlendes Adler-32 danach ist
/// kein Verlust und bleibt zulässig.
fn deflate_ends(input: &[u8]) -> bool {
    // zlib-Kopf wie in RFC 1950; ohne ihn liest auch `lopdf` rohes Deflate. Ein
    // vorgegebenes Wörterbuch (FDICT) gibt es in PDF nicht.
    let data = match input {
        [cmf, flags, rest @ ..]
            if cmf & 0x0f == 8 && u16::from_be_bytes([*cmf, *flags]) % 31 == 0 =>
        {
            if flags & 0x20 != 0 {
                return false;
            }
            rest
        }
        _ => input,
    };
    let mut inflate = Decompress::new(false);
    let mut scratch = [0u8; 8192];
    loop {
        let (read, written) = (inflate.total_in(), inflate.total_out());
        let Ok(at) = usize::try_from(read) else {
            return false;
        };
        let Some(rest) = data.get(at..) else {
            return false;
        };
        match inflate.decompress(rest, &mut scratch, FlushDecompress::None) {
            Ok(Status::StreamEnd) => return true,
            Ok(_) if inflate.total_in() != read || inflate.total_out() != written => {}
            _ => return false,
        }
    }
}

/// Ob der LZW-Strom seinen Endcode (EOD) erreicht.
fn lzw_ends(mut input: &[u8], early_change: bool) -> bool {
    let mut decoder = if early_change {
        Decoder::with_tiff_size_switch(BitOrder::Msb, 8)
    } else {
        Decoder::new(BitOrder::Msb, 8)
    };
    let mut scratch = [0u8; 8192];
    loop {
        let step = decoder.decode_bytes(input, &mut scratch);
        let Some(rest) = input.get(step.consumed_in..) else {
            return false;
        };
        input = rest;
        match step.status {
            Ok(LzwStatus::Done) => return true,
            Ok(LzwStatus::Ok) if step.consumed_in > 0 || step.consumed_out > 0 => {}
            _ => return false,
        }
    }
}
