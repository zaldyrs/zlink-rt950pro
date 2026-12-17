//! Versioned track records and admission rules. Storage integration is
//! deliberately separate; this module does not access a device or flash.

use crate::data::Pos;
use ferrite_ui::text::Buf;

/// A serialized track record's size in bytes.
pub const RECORD_BYTES: usize = 48;
/// Supported capture intervals in seconds.
pub const INTERVALS_S: [u32; 4] = [10, 30, 60, 300];
/// Retention choices. `None` means retain until the storage owner is full.
pub const RETENTION_S: [Option<u32>; 5] = [Some(86_400), Some(259_200), Some(604_800), Some(2_592_000), None];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Source {
    Own = 0,
    Rf = 1,
    Gateway = 2,
    Server = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Point {
    pub pos: Pos,
    pub call: Buf<9>,
    pub source: Source,
    /// UTC seconds, if the radio's clock is valid at reception.
    pub received_utc: Option<u32>,
    /// UTC seconds only when the source timestamp could be resolved
    /// unambiguously.
    pub position_utc: Option<u32>,
    pub altitude_m: Option<i32>,
    pub speed_kmh: Option<u16>,
    /// True course 0..359 degrees, when provided and valid.
    pub course_deg: Option<u16>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Record {
    pub seq: u32,
    pub point: Point,
    pub deleted: bool,
}

/// Reject invalid coordinates, station addresses or headings; never repair a
/// damaged coordinate.
pub fn valid(point: &Point) -> bool {
    (-900_000_000..=900_000_000).contains(&point.pos.lat)
        && (-1_800_000_000..=1_800_000_000).contains(&point.pos.lon)
        && point.course_deg.is_none_or(|d| d < 360)
        && if point.source == Source::Own && point.call.is_empty() {
            true
        } else {
            !point.call.as_bytes().ends_with(b"*") && uaprs::ax25::Address::from_text(point.call.as_bytes()).is_some()
        }
}

/// Whether a newer observation adds a useful point to the same station/source
/// trail.
pub fn accept(previous: Option<&Point>, next: &Point) -> bool {
    if !valid(next) {
        return false;
    }
    let Some(old) = previous.filter(|p| p.source == next.source && p.call == next.call) else {
        return true;
    };
    if old.pos == next.pos {
        return false;
    }
    if let (Some(a), Some(b)) = (old.position_utc, next.position_utc) {
        if b <= a {
            return false;
        }
    }
    if let (Some(a), Some(b)) = (old.received_utc, next.received_utc) {
        if b < a {
            return false;
        }
    }
    true
}

/// With no reliable clock or an apparently future timestamp, retain the point
/// rather than guessing.
pub fn expired(point: &Point, now_utc: Option<u32>, limit_s: Option<u32>) -> bool {
    match (point.received_utc, now_utc, limit_s) {
        (Some(t), Some(now), Some(limit)) if now >= t => now - t >= limit,
        _ => false,
    }
}

/// Encode without allocation. Byte 31 is outside the CRC so a deletion only
/// clears NOR bits.
pub fn encode(seq: u32, point: &Point) -> Option<[u8; RECORD_BYTES]> {
    if !valid(point) {
        return None;
    }
    let mut b = [0u8; RECORD_BYTES];
    b[0..4].copy_from_slice(&seq.to_le_bytes());
    b[4..8].copy_from_slice(&point.pos.lat.to_le_bytes());
    b[8..12].copy_from_slice(&point.pos.lon.to_le_bytes());
    let mut flags = 0u8;
    if let Some(t) = point.received_utc {
        b[12..16].copy_from_slice(&t.to_le_bytes());
        flags |= 1;
    }
    if let Some(t) = point.position_utc {
        b[16..20].copy_from_slice(&t.to_le_bytes());
        flags |= 2;
    }
    b[20..20 + point.call.len()].copy_from_slice(point.call.as_bytes());
    b[29] = point.source as u8;
    if let Some(v) = point.altitude_m {
        b[32..36].copy_from_slice(&v.to_le_bytes());
        flags |= 4;
    }
    if let Some(v) = point.speed_kmh {
        b[36..38].copy_from_slice(&v.to_le_bytes());
        flags |= 8;
    }
    if let Some(v) = point.course_deg {
        b[38..40].copy_from_slice(&v.to_le_bytes());
        flags |= 16;
    }
    b[30] = flags;
    b[31] = 0xFF;
    b[40..44].copy_from_slice(b"ZTP1");
    let c = crc(&b);
    b[46..48].copy_from_slice(&c.to_le_bytes());
    Some(b)
}

fn crc(b: &[u8; RECORD_BYTES]) -> u16 {
    let mut c = 0xFFFFu16;
    for (i, &x) in b[..46].iter().enumerate() {
        if i == 31 {
            continue;
        }
        c ^= (x as u16) << 8;
        for _ in 0..8 {
            c = if c & 0x8000 != 0 { (c << 1) ^ 0x1021 } else { c << 1 };
        }
    }
    c
}

/// Decode only intact, supported records. An interrupted delete is considered
/// deleted, never live.
pub fn decode(b: &[u8; RECORD_BYTES]) -> Option<Record> {
    if &b[40..44] != b"ZTP1" || crc(b) != u16::from_le_bytes([b[46], b[47]]) || b[30] & !31 != 0 {
        return None;
    }
    let u32_at = |i| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    let i32_at = |i| i32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    let u16_at = |i| u16::from_le_bytes([b[i], b[i + 1]]);
    let source = match b[29] {
        0 => Source::Own,
        1 => Source::Rf,
        2 => Source::Gateway,
        3 => Source::Server,
        _ => return None,
    };
    let call_len = b[20..29].iter().position(|&x| x == 0).unwrap_or(9);
    if b[20 + call_len..29].iter().any(|&x| x != 0) {
        return None;
    }
    let point = Point {
        pos: Pos { lat: i32_at(4), lon: i32_at(8) },
        call: Buf::from(&b[20..20 + call_len]),
        source,
        received_utc: if b[30] & 1 != 0 { Some(u32_at(12)) } else { None },
        position_utc: if b[30] & 2 != 0 { Some(u32_at(16)) } else { None },
        altitude_m: if b[30] & 4 != 0 { Some(i32_at(32)) } else { None },
        speed_kmh: if b[30] & 8 != 0 { Some(u16_at(36)) } else { None },
        course_deg: if b[30] & 16 != 0 { Some(u16_at(38)) } else { None },
    };
    valid(&point).then_some(Record { seq: u32_at(0), point, deleted: b[31] != 0xFF })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Point {
        Point {
            pos: Pos { lat: -62_000_000, lon: 1_068_000_000 },
            call: Buf::from(b"YB1ABC-9".as_slice()),
            source: Source::Rf,
            received_utc: Some(1_795_000_000),
            position_utc: Some(1_794_999_995),
            altitude_m: Some(-30),
            speed_kmh: Some(54),
            course_deg: Some(359),
        }
    }

    #[test]
    fn roundtrip_optional_data_and_deletion() {
        let p = sample();
        let mut b = encode(42, &p).unwrap();
        assert_eq!(decode(&b), Some(Record { seq: 42, point: p, deleted: false }));
        b[31] = 0xFE;
        assert_eq!(decode(&b), Some(Record { seq: 42, point: p, deleted: true }));
        let p = Point {
            source: Source::Own,
            call: Buf::new(),
            received_utc: None,
            position_utc: None,
            altitude_m: None,
            speed_kmh: None,
            course_deg: None,
            ..p
        };
        assert_eq!(decode(&encode(0, &p).unwrap()).unwrap().point, p);
    }

    #[test]
    fn corruption_and_invalid_input_are_rejected() {
        let p = sample();
        let b = encode(42, &p).unwrap();
        for i in 0..RECORD_BYTES {
            if i == 31 {
                continue;
            }
            let mut damaged = b;
            damaged[i] ^= 1;
            assert!(decode(&damaged).is_none(), "byte {i}");
        }
        assert!(encode(0, &Point { pos: Pos { lat: 900_000_001, lon: 0 }, ..p }).is_none());
        assert!(encode(0, &Point { course_deg: Some(360), ..p }).is_none());
        assert!(encode(0, &Point { call: Buf::new(), ..p }).is_none());
    }

    #[test]
    fn rejects_unchanged_and_out_of_order_positions_without_guessing_time() {
        let old = sample();
        assert!(!accept(Some(&old), &old));
        let moved = Point { pos: Pos { lat: old.pos.lat + 1, ..old.pos }, position_utc: Some(1_794_999_994), ..old };
        assert!(!accept(Some(&old), &moved));
        let moved = Point { position_utc: None, ..moved };
        assert!(accept(Some(&old), &moved));
        assert!(!expired(&old, None, Some(10)));
        assert!(!expired(&old, Some(1_794_999_999), Some(10)));
        assert!(expired(&old, Some(1_795_000_010), Some(10)));
        assert!(!expired(&old, Some(u32::MAX), None));
    }
}
