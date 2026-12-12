//! Offline retained read-only observer, called once in Alpha 01.
//! No WDT command register access, option writes, flag clears or enabling.
use zlink_core::watchdog_observation::{decode,AutoStart};
fn read(address:usize)->u32 {
    // Only the fixed readable configuration/status addresses below are used.
    unsafe{core::ptr::read_volatile(address as *const u32)}
}
#[inline(never)]
#[unsafe(no_mangle)]
#[unsafe(link_section=".offline_candidate")]
pub extern "C" fn candidate_watchdog_observe()->u32 {
    let o=decode(read(0x4002201c),read(0x40003004),read(0x40003008),
                 read(0x4000300c),read(0x40021024));
    // Bits 0..1 option state, bit 2 stable settings, bits 3..4 historical
    // reset flags. No bit claims software watchdog is running/stopped.
    let auto=match o.auto_start{AutoStart::Enabled=>1,AutoStart::Disabled=>2,AutoStart::InvalidOptionData=>3};
    auto | (u32::from(o.stable_settings)<<2) | (u32::from(o.past_wdt_reset)<<3)
        | (u32::from(o.past_window_wdt_reset)<<4)
}
