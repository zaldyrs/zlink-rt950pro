//! Read-only SPI NOR command abstraction for a candidate 4 MiB chip.
//! No device registers, GPIO, write enable, erase, program, or raw bus access.
//! The bus backend must enforce chip select timing and report read failures.

use crate::calibration::ReadOnlyStorage;

pub const CAPACITY: u32 = 4 * 1024 * 1024;
pub const EXPECTED_JEDEC: [u8; 3] = [0x5e, 0x40, 0x16];

pub trait ReadTransaction {
    type Error;
    /// Send command bytes and receive exactly the requested bytes with
    /// chip select asserted for the entire transaction.
    fn read(&mut self, command: &[u8], result: &mut [u8]) -> Result<(), Self::Error>;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SpiReadError<E> {
    Bus(E),
    WrongChip([u8; 3]),
    Empty,
    OutOfRange,
}

pub struct ReadOnlyNor<B> {
    bus: B,
}

impl<B: ReadTransaction> ReadOnlyNor<B> {
    /// Probe first; refuse any chip other than the observed reference ID.
    pub fn probe(mut bus: B) -> Result<Self, SpiReadError<B::Error>> {
        let mut id = [0; 3];
        bus.read(&[0x9f], &mut id).map_err(SpiReadError::Bus)?;
        if id != EXPECTED_JEDEC {
            return Err(SpiReadError::WrongChip(id));
        }
        Ok(Self { bus })
    }
}

impl<B: ReadTransaction> ReadOnlyStorage for ReadOnlyNor<B> {
    type Error = SpiReadError<B::Error>;

    fn read_exact(&mut self, address: u32, buffer: &mut [u8]) -> Result<(), Self::Error> {
        if buffer.is_empty() {
            return Err(SpiReadError::Empty);
        }
        let len = u32::try_from(buffer.len()).map_err(|_| SpiReadError::OutOfRange)?;
        let end = address.checked_add(len).ok_or(SpiReadError::OutOfRange)?;
        if end > CAPACITY {
            return Err(SpiReadError::OutOfRange);
        }
        let bytes = address.to_be_bytes();
        let command = [0x03, bytes[1], bytes[2], bytes[3]];
        buffer.fill(0);
        if let Err(error) = self.bus.read(&command, buffer) {
            buffer.fill(0);
            return Err(SpiReadError::Bus(error));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Fake { id: [u8; 3], calls: usize, last: [u8; 4], fail: bool }
    impl ReadTransaction for Fake {
        type Error = u8;
        fn read(&mut self, command: &[u8], result: &mut [u8]) -> Result<(), u8> {
            self.calls += 1;
            if command == [0x9f] {
                result.copy_from_slice(&self.id);
            } else {
                assert_eq!(command.len(), 4);
                assert_eq!(command[0], 3);
                self.last.copy_from_slice(command);
                result.fill(42);
                if self.fail { return Err(1); }
            }
            Ok(())
        }
    }
    fn fake(id: [u8; 3]) -> Fake {
        Fake { id, calls: 0, last: [0; 4], fail: false }
    }
    #[test]
    fn rejects_unknown_chip() {
        assert!(matches!(ReadOnlyNor::probe(fake([0; 3])), Err(SpiReadError::WrongChip([0, 0, 0]))));
    }
    #[test]
    fn emits_read_command_and_big_endian_address() {
        let mut nor = ReadOnlyNor::probe(fake(EXPECTED_JEDEC)).unwrap();
        let mut bytes = [0; 8];
        assert_eq!(nor.read_exact(0xf000, &mut bytes), Ok(()));
        assert_eq!(nor.bus.last, [3, 0, 0xf0, 0]);
        assert_eq!(bytes, [42; 8]);
    }
    #[test]
    fn rejects_invalid_ranges_without_bus_access() {
        let mut nor = ReadOnlyNor::probe(fake(EXPECTED_JEDEC)).unwrap();
        assert_eq!(nor.read_exact(CAPACITY, &mut [0]), Err(SpiReadError::OutOfRange));
        assert_eq!(nor.read_exact(u32::MAX, &mut [0]), Err(SpiReadError::OutOfRange));
        assert_eq!(nor.read_exact(CAPACITY - 1, &mut [0; 2]), Err(SpiReadError::OutOfRange));
        assert_eq!(nor.read_exact(0, &mut []), Err(SpiReadError::Empty));
        assert_eq!(nor.bus.calls, 1);
        assert_eq!(nor.read_exact(CAPACITY - 1, &mut [0]), Ok(()));
    }
    #[test]
    fn bus_failure_discards_partial_read() {
        let mut nor = ReadOnlyNor::probe(fake(EXPECTED_JEDEC)).unwrap();
        nor.bus.fail = true;
        let mut buffer = [1; 8];
        assert_eq!(nor.read_exact(0, &mut buffer), Err(SpiReadError::Bus(1)));
        assert_eq!(buffer, [0; 8]);
    }
}
