//! Offline Alpha variant. Inherit the cable UART only if already enabled.
//! No pin, clock, baud, interrupt, DMA, watchdog or flash configuration writes.
const UART: usize = 0x4000_4c00;
const ENABLE: usize = 0x4002_101c;
const GPIO: usize = 0x4001_1004;
const CFG: usize = 0x4002_1004;
const LIMIT: usize = 16384;

trait Port {
    fn read(&mut self, address: usize) -> u32;
    fn put(&mut self, byte: u8);
}

fn send(p: &mut impl Port, mut budget: usize) -> bool {
    if p.read(ENABLE) & (1 << 19) == 0 || (p.read(GPIO) >> 8) & 15 != 11 {
        return false;
    }
    let mode = p.read(UART + 12);
    if !matches!(mode, 0x2008 | 0x200c) || p.read(UART + 16) != 0
        || p.read(UART + 20) != 0 || p.read(UART) & 0xc0 != 0xc0 {
        return false;
    }
    let divisor = p.read(UART + 8);
    if !(16..=65535).contains(&divisor) { return false; }
    // Version 1, stage 1 = software RF GPIO acknowledgment only.
    let mut frame = [0u8; 32];
    frame[..4].copy_from_slice(b"ZL\x01\x01");
    for (i, value) in [p.read(CFG), divisor, p.read(0x4002_201c) & 5,
        p.read(0x4000_3004) & 7, p.read(0x4000_3008) & 4095,
        p.read(0x4000_300c) & 3].into_iter().enumerate() {
        frame[4+i*4..8+i*4].copy_from_slice(&value.to_le_bytes());
    }
    let mut crc = !0u32;
    for &byte in &frame[..28] {
        crc ^= byte as u32;
        for _ in 0..8 { crc = (crc >> 1) ^ (0xedb88320 & (crc & 1).wrapping_neg()); }
    }
    frame[28..].copy_from_slice(&(!crc).to_le_bytes());
    for i in 0..=frame.len() {
        let mask = if i == frame.len() { 64 } else { 128 };
        loop {
            if budget == 0 { return false; }
            budget -= 1;
            if p.read(UART) & mask != 0 { break; }
        }
        if let Some(&byte) = frame.get(i) { p.put(byte); }
    }
    true
}

#[cfg(target_arch="arm")]
struct Cable;
#[cfg(target_arch="arm")]
impl Port for Cable {
    fn read(&mut self, a: usize) -> u32 {
        unsafe { core::ptr::read_volatile(a as *const u32) }
    }
    fn put(&mut self, b: u8) {
        unsafe { core::ptr::write_volatile((UART+4) as *mut u32, b as u32) }
    }
}

#[cfg(target_arch="arm")]
#[unsafe(no_mangle)]
pub extern "C" fn candidate_cable_observe() -> u32 {
    send(&mut Cable, LIMIT) as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Mock { bad: usize, sent: Vec<u8>, polls: usize, stall: bool }
    impl Port for Mock {
        fn read(&mut self, a: usize) -> u32 {
            if a == self.bad { return if a == UART+16 || a == UART+20 { 1 } else { 0 }; }
            if a == UART { self.polls += 1; return if self.stall && self.polls > 1 { 0 } else { 192 }; }
            if a == ENABLE { return 1<<19; }
            if a == GPIO { return 11<<8; }
            if a == UART+12 { return 0x200c; }
            if a == UART+8 { return 521; }
            0
        }
        fn put(&mut self, b:u8) { self.sent.push(b); }
    }
    #[test]
    fn unsupported_handoff_is_silent() {
        for bad in [ENABLE, GPIO, UART, UART+8, UART+12, UART+16, UART+20] {
            let mut p = Mock { bad, ..Mock::default() };
            assert!(!send(&mut p, LIMIT));
            assert!(p.sent.is_empty());
        }
    }
    #[test]
    fn single_poll_budget_includes_drain() {
        let mut p = Mock { stall:true, ..Mock::default() };
        assert!(!send(&mut p, 9));
        assert_eq!(p.polls, 10);
        assert!(p.sent.is_empty());
        let mut p = Mock::default();
        assert!(!send(&mut p, 32));
        assert_eq!(p.sent.len(), 32);
    }
    #[test]
    fn synthetic_capture() {
        let mut p = Mock::default();
        assert!(send(&mut p, 33));
        assert_eq!(p.sent.len(), 32);
        if let Ok(path) = std::env::var("ZLINK_TEST_CAPTURE") {
            std::fs::write(path, &p.sent).unwrap();
        }
    }
}
