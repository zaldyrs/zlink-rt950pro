//! Pure input sampling model. No GPIO or TX action.
//! Matrix bit mapping is row*4+column; physical key labels remain unverified.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KeyEvent { Press(u8), Release(u8) }

#[derive(Clone, Copy, Debug, Default)]
pub struct Debouncer { stable: u16, candidate: u16, count: u8 }
impl Debouncer {
    /// Return changed stable bits after three identical consecutive samples.
    /// Reject multi-key matrices to avoid treating ghost keys as valid input.
    pub fn sample(&mut self, raw: u16) -> Option<KeyEvent> {
        if raw.count_ones() > 1 {
            self.candidate = self.stable;
            self.count = 0;
            return None;
        }
        if raw != self.candidate {
            self.candidate = raw;
            self.count = 1;
            return None;
        }
        self.count = self.count.saturating_add(1);
        if self.count < 3 || raw == self.stable { return None; }
        // Release an old key first; a replacement press can follow.
        if self.stable != 0 {
            let old = self.stable.trailing_zeros() as u8;
            self.stable = 0;
            return Some(KeyEvent::Release(old));
        }
        self.stable = raw;
        Some(KeyEvent::Press(raw.trailing_zeros() as u8))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Encoder { previous: u8, steps: i8 }
impl Encoder {
    pub fn new(a: bool, b: bool) -> Self {
        Self { previous: (u8::from(a)<<1)|u8::from(b), steps: 0 }
    }
    /// Return +/-1 only after a full four-edge Gray-code cycle.
    pub fn sample(&mut self, a: bool, b: bool) -> i8 {
        let next = (u8::from(a)<<1)|u8::from(b);
        let old = self.previous;
        self.previous = next;
        if next == old { return 0; }
        if next ^ old == 3 { self.steps=0; return 0; }
        let delta = match (old,next) {
            (0,1)|(1,3)|(3,2)|(2,0) => 1,
            _ => -1,
        };
        self.steps += delta;
        if self.steps.abs() == 4 {
            let result = self.steps.signum();
            self.steps = 0;
            result
        } else { 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn debounce_press_release_and_reject_ghosts() {
        let mut d=Debouncer::default();
        assert_eq!(d.sample(8),None);
        assert_eq!(d.sample(8),None);
        assert_eq!(d.sample(8),Some(KeyEvent::Press(3)));
        for _ in 0..5 {assert_eq!(d.sample(9),None);}
        assert_eq!(d.sample(0),None);
        assert_eq!(d.sample(0),None);
        assert_eq!(d.sample(0),Some(KeyEvent::Release(3)));
    }
    #[test]
    fn replacement_releases_before_press() {
        let mut d=Debouncer::default();
        for _ in 0..3 {d.sample(1);}
        assert_eq!(d.sample(2),None);
        assert_eq!(d.sample(2),None);
        assert_eq!(d.sample(2),Some(KeyEvent::Release(0)));
        assert_eq!(d.sample(2),Some(KeyEvent::Press(1)));
    }
    #[test]
    fn all_sixteen_matrix_positions_and_bounce(){
        for bit in 0..16 {
            let mut d=Debouncer::default();
            let raw=1u16<<bit;
            assert_eq!(d.sample(raw),None);
            assert_eq!(d.sample(0),None);
            assert_eq!(d.sample(raw),None);
            assert_eq!(d.sample(raw),None);
            assert_eq!(d.sample(raw),Some(KeyEvent::Press(bit)));
            for _ in 0..10{assert_eq!(d.sample(raw),None);}
            assert_eq!(d.sample(0),None);
            assert_eq!(d.sample(0),None);
            assert_eq!(d.sample(0),Some(KeyEvent::Release(bit)));
        }
    }
    #[test]
    fn quadrature_cycles_and_invalid_transitions() {
        let mut e=Encoder::new(false,false);
        assert_eq!(e.sample(false,true),0);
        assert_eq!(e.sample(true,true),0);
        assert_eq!(e.sample(true,false),0);
        assert_eq!(e.sample(false,false),1);
        assert_eq!(e.sample(true,false),0);
        assert_eq!(e.sample(true,true),0);
        assert_eq!(e.sample(false,true),0);
        assert_eq!(e.sample(false,false),-1);
        assert_eq!(e.sample(true,true),0);
    }
}
