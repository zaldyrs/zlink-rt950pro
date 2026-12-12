//! Watchdog register interpretation only. No enable, reload or option writes.
//! Reference: Artery AT32F403A/407 FLASH USD, WDT DIV/RLD/STS, CRM CTRLSTS.
//! Readable registers cannot establish whether a software-started watchdog
//! is currently running, or how much time remains in its current count.
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum AutoStart { Enabled, Disabled, InvalidOptionData }
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct Observation {
    pub auto_start:AutoStart,
    pub stable_settings:bool,
    pub divider:Option<u16>,
    pub reload:u16,
    pub past_wdt_reset:bool,
    pub past_window_wdt_reset:bool,
}
pub fn decode(usd:u32, div:u32, rld:u32, sts:u32, reset_flags:u32)->Observation {
    Observation{
        auto_start:if usd & 1!=0 {AutoStart::InvalidOptionData}
            else if usd & 4==0 {AutoStart::Enabled} else {AutoStart::Disabled},
        stable_settings:sts & 3==0,
        divider:match div & 7 {n @ 0..=6=>Some(4u16<<n),_=>None},
        reload:(rld & 0xfff) as u16,
        past_wdt_reset:reset_flags & (1<<29)!=0,
        past_window_wdt_reset:reset_flags & (1<<30)!=0,
    }
}
/// Full reload interval only, not remaining time. Caller must supply an
/// independently supported oscillator frequency range. Invalid/busy settings
/// yield no estimate. Lower bound is rounded down, upper bound up.
pub fn reload_interval_us(o:Observation, min_hz:u32,max_hz:u32)->Option<(u64,u64)> {
    if o.auto_start == AutoStart::InvalidOptionData || !o.stable_settings || min_hz==0 || min_hz>max_hz {return None;}
    let ticks=(u64::from(o.reload)+1)*u64::from(o.divider?)*1_000_000;
    Some((ticks/u64::from(max_hz),ticks.div_ceil(u64::from(min_hz))))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn option_polarity_and_reset_flags() {
        let o=decode(4,4,4095,0,(1<<29)|(1<<30));
        assert_eq!(o.auto_start,AutoStart::Disabled);
        assert!(o.past_wdt_reset&&o.past_window_wdt_reset);
        assert_eq!(decode(0,0,0,0,0).auto_start,AutoStart::Enabled);
        assert_eq!(decode(5,0,0,0,0).auto_start,AutoStart::InvalidOptionData);
    }
    #[test]
    fn reference_full_reload_range_not_remaining_time() {
        let o=decode(4,4,4095,0,0);
        assert_eq!(reload_interval_us(o,30_000,60_000),Some((4_369_066,8_738_134)));
    }
    #[test]
    fn uncertain_configuration_rejects_estimate() {
        assert_eq!(reload_interval_us(decode(5,4,4095,0,0),30_000,60_000),None);
        assert_eq!(reload_interval_us(decode(1,4,4095,0,0),30_000,60_000),None);
        assert_eq!(reload_interval_us(decode(4,4,4095,0,0),60_000,30_000),None);
        assert_eq!(reload_interval_us(decode(4,7,4095,0,0),30_000,60_000),None);
        assert_eq!(reload_interval_us(decode(4,4,4095,1,0),30_000,60_000),None);
        assert_eq!(reload_interval_us(decode(4,4,4095,0,0),0,60_000),None);
    }
}
