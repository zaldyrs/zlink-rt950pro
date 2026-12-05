//! Read-only integrity checks for the reference calibration sector.
//!
//! No RF settings are interpreted and no transmit permission is granted.
//! A matching CRC is a consistency check, not proof of RF accuracy,
//! provenance or electrical safety. The expected CRC is supplied by the
//! caller; device-specific values must not be committed.

pub const CAL_START: u32 = 0x00F000;
pub const CAL_SIZE: usize = 4096;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CalibrationError {
    InvalidLength,
    Blank,
    MissingFingerprint,
    CrcMismatch { expected: u32, actual: u32 },
}

/// CRC-32/ISO-HDLC, compatible with zlib.crc32.
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = 0u32.wrapping_sub(crc & 1);
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }
    !crc
}

pub fn validate(data: &[u8], expected: Option<u32>) -> Result<u32, CalibrationError> {
    if data.len() != CAL_SIZE {
        return Err(CalibrationError::InvalidLength);
    }
    if data.iter().all(|&b| b == 0) || data.iter().all(|&b| b == 0xff) {
        return Err(CalibrationError::Blank);
    }
    let expected = expected.ok_or(CalibrationError::MissingFingerprint)?;
    let actual = crc32(data);
    if actual != expected {
        return Err(CalibrationError::CrcMismatch { expected, actual });
    }
    Ok(actual)
}

/// An abstract read-only source. The implementation must fill the entire
/// buffer or return an error; this interface provides no erase/program method.
/// This is not a physical safety barrier against an incorrect driver.
pub trait ReadOnlyStorage {
    type Error;
    fn read_exact(&mut self, address: u32, buffer: &mut [u8]) -> Result<(), Self::Error>;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CaptureError<E> {
    Read(E),
    Integrity(CalibrationError),
}

/// Read only the fixed reference sector, into caller-owned memory.
/// Discard previous buffer contents even if a read fails; never validate
/// partially read data. No heap allocation or mutable radio storage access.
pub fn capture<S: ReadOnlyStorage>(
    source: &mut S,
    buffer: &mut [u8; CAL_SIZE],
    expected: Option<u32>,
) -> Result<u32, CaptureError<S::Error>> {
    buffer.fill(0);
    if expected.is_none() {
        return Err(CaptureError::Integrity(CalibrationError::MissingFingerprint));
    }
    if let Err(error) = source.read_exact(CAL_START, buffer) {
        buffer.fill(0);
        return Err(CaptureError::Read(error));
    }
    match validate(buffer, expected) {
        Ok(crc) => Ok(crc),
        Err(error) => {
            buffer.fill(0);
            Err(CaptureError::Integrity(error))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FrequencyHz, Mode, Profile, RadioState, TransmitInhibited};

    fn fixture() -> [u8; CAL_SIZE] {
        let mut data = [0xff; CAL_SIZE];
        data[0] = 0x12;
        data[CAL_SIZE - 1] = 0x34;
        data
    }

    #[test]
    fn crc_standard_vectors() {
        assert_eq!(crc32(b""), 0);
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
    }

    #[test]
    fn accepts_only_matching_nonblank_sector() {
        let mut data = fixture();
        let expected = crc32(&data);
        assert_eq!(validate(&data, Some(expected)), Ok(expected));
        data[7] ^= 1;
        assert_eq!(
            validate(&data, Some(expected)),
            Err(CalibrationError::CrcMismatch { expected, actual: crc32(&data) })
        );
    }

    #[test]
    fn rejects_wrong_size_blank_and_missing_fingerprint() {
        assert_eq!(validate(&[], Some(0)), Err(CalibrationError::InvalidLength));
        assert_eq!(
            validate(&[0; CAL_SIZE + 1], Some(0)),
            Err(CalibrationError::InvalidLength)
        );
        for data in [[0; CAL_SIZE], [0xff; CAL_SIZE]] {
            assert_eq!(validate(&data, Some(crc32(&data))), Err(CalibrationError::Blank));
        }
        assert_eq!(validate(&fixture(), None), Err(CalibrationError::MissingFingerprint));
    }

    struct FakeStorage {
        calls: usize,
        fail: bool,
    }

    impl ReadOnlyStorage for FakeStorage {
        type Error = u8;

        fn read_exact(&mut self, address: u32, buffer: &mut [u8]) -> Result<(), u8> {
            self.calls += 1;
            assert_eq!(address, CAL_START);
            assert_eq!(buffer.len(), CAL_SIZE);
            if self.fail {
                buffer[0] = 1;
                return Err(7);
            }
            buffer.copy_from_slice(&fixture());
            Ok(())
        }
    }

    #[test]
    fn capture_reads_exact_sector_once() {
        let mut source = FakeStorage { calls: 0, fail: false };
        let mut buffer = [0; CAL_SIZE];
        let expected = crc32(&fixture());
        assert_eq!(capture(&mut source, &mut buffer, Some(expected)), Ok(expected));
        assert_eq!(source.calls, 1);
        assert_eq!(buffer, fixture());
    }

    #[test]
    fn missing_fingerprint_skips_io_and_clears_buffer() {
        let mut source = FakeStorage { calls: 0, fail: false };
        let mut buffer = fixture();
        assert_eq!(
            capture(&mut source, &mut buffer, None),
            Err(CaptureError::Integrity(CalibrationError::MissingFingerprint))
        );
        assert_eq!(source.calls, 0);
        assert_eq!(buffer, [0; CAL_SIZE]);
    }

    #[test]
    fn failed_or_mismatched_read_clears_buffer() {
        let mut source = FakeStorage { calls: 0, fail: true };
        let mut buffer = fixture();
        assert_eq!(capture(&mut source, &mut buffer, Some(0)), Err(CaptureError::Read(7)));
        assert_eq!(buffer, [0; CAL_SIZE]);
        source.fail = false;
        assert!(matches!(
            capture(&mut source, &mut buffer, Some(crc32(&fixture()) ^ 1)),
            Err(CaptureError::Integrity(CalibrationError::CrcMismatch { .. }))
        ));
        assert_eq!(buffer, [0; CAL_SIZE]);
        assert_eq!(source.calls, 2);
    }

    #[test]
    fn validated_calibration_never_unlocks_transmit() {
        let data = fixture();
        assert!(validate(&data, Some(crc32(&data))).is_ok());
        let profile = Profile::new(FrequencyHz::new(145_500_000).unwrap(), Mode::Fm);
        assert_eq!(RadioState::new([profile; 3]).request_transmit(), Err(TransmitInhibited));
    }
}
