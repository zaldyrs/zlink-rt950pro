//! Pure span validation; this module does not read or write physical storage.
//!
//! The caller supplies all boundaries. Until independently verified for the
//! target, the reference memory map must not be used to enable radio writes.

/// Half-open byte range: `[start, end)`. Empty or reversed ranges are invalid.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Region {
    pub start: u32,
    pub end: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GuardError {
    NoAllowedRegions,
    InvalidRegion,
    EmptySpan,
    Overflow,
    OutsideAllowed,
    Protected,
}

/// Checks a prospective operation against caller-supplied ranges. A device
/// driver could ignore this policy, so this is not a physical safety barrier.
pub struct Guard<'a> {
    allowed: &'a [Region],
    protected: &'a [Region],
}

impl<'a> Guard<'a> {
    pub fn new(allowed: &'a [Region], protected: &'a [Region]) -> Result<Self, GuardError> {
        if allowed.is_empty() {
            return Err(GuardError::NoAllowedRegions);
        }
        if allowed.iter().chain(protected).any(|r| r.start >= r.end) {
            return Err(GuardError::InvalidRegion);
        }
        Ok(Self { allowed, protected })
    }

    /// An entire nonempty span must fit inside one allowed region, and it may
    /// not touch any protected region. Endpoints are exclusive, never wrapping.
    pub fn check(&self, start: u32, len: u32) -> Result<(), GuardError> {
        if len == 0 {
            return Err(GuardError::EmptySpan);
        }
        let end = start.checked_add(len).ok_or(GuardError::Overflow)?;
        if self
            .protected
            .iter()
            .any(|r| start < r.end && r.start < end)
        {
            return Err(GuardError::Protected);
        }
        if !self
            .allowed
            .iter()
            .any(|r| start >= r.start && end <= r.end)
        {
            return Err(GuardError::OutsideAllowed);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requires_valid_nonempty_configuration() {
        assert!(matches!(
            Guard::new(&[], &[]),
            Err(GuardError::NoAllowedRegions)
        ));
        assert!(matches!(
            Guard::new(&[Region { start: 3, end: 3 }], &[]),
            Err(GuardError::InvalidRegion)
        ));
        assert!(matches!(
            Guard::new(
                &[Region { start: 0, end: 9 }],
                &[Region { start: 8, end: 7 }]
            ),
            Err(GuardError::InvalidRegion)
        ));
    }

    #[test]
    fn denies_crossing_protected_and_unallocated_boundaries() {
        let allowed = [
            Region {
                start: 100,
                end: 200,
            },
            Region {
                start: 300,
                end: 400,
            },
        ];
        let protected = [Region {
            start: 150,
            end: 160,
        }];
        let guard = Guard::new(&allowed, &protected).unwrap();
        assert_eq!(guard.check(100, 50), Ok(()));
        assert_eq!(guard.check(160, 40), Ok(()));
        assert_eq!(guard.check(149, 2), Err(GuardError::Protected));
        assert_eq!(guard.check(159, 2), Err(GuardError::Protected));
        assert_eq!(guard.check(100, 100), Err(GuardError::Protected));
        assert_eq!(guard.check(199, 2), Err(GuardError::OutsideAllowed));
        assert_eq!(guard.check(200, 100), Err(GuardError::OutsideAllowed));
        assert_eq!(guard.check(300, 100), Ok(()));
    }

    #[test]
    fn rejects_empty_and_wrapping_operations() {
        let regions = [Region {
            start: 1,
            end: u32::MAX,
        }];
        let guard = Guard::new(&regions, &[]).unwrap();
        assert_eq!(guard.check(1, 0), Err(GuardError::EmptySpan));
        assert_eq!(guard.check(u32::MAX - 1, 2), Err(GuardError::Overflow));
        assert_eq!(guard.check(u32::MAX - 1, 1), Ok(()));
    }
}
