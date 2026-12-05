//! Offline SI4732 GPIO candidate. Not called from reset, no antenna route,
//! PA, speaker, RF selector or transmitter writes. Both I2C lines open drain.
//! Pullups, reset ownership and timing require board review.
use zlink_core::{si_wire::{Pins,Wire},si_rx::Si,rx_plan::RxMode};
const A:usize=0x40010800;
const B:usize=0x40010c00;
const CRM:usize=0x40021018;
fn read(a:usize)->u32{unsafe{core::ptr::read_volatile(a as *const u32)}}
fn write(a:usize,v:u32){unsafe{core::ptr::write_volatile(a as *mut u32,v);core::arch::asm!("dsb sy",options(nostack,preserves_flags));}}
fn level(port:usize,mask:u32,high:bool){write(port+if high{0x10}else{0x14},mask);}
fn config(addr:usize,mask:u32,v:u32)->Result<(),()>{
    write(addr,(read(addr)&!mask)|v);
    if read(addr)&mask==v{Ok(())}else{Err(())}
}
pub(crate) struct Lines;
impl Lines{
    /// Check the GPIO output latch and mode, not electrical reset voltage.
    pub(crate) fn hold_reset()->bool{
        level(A,1<<6,false);
        config(A,0xf<<24,2<<24).is_ok()&&read(A+0x0c)&(1<<6)==0
    }
    pub(crate) fn prepare()->Result<Self,()>{
        write(CRM,read(CRM)|(3<<2));
        if read(CRM)&(3<<2)!=3<<2{return Err(());}
        // Hold SI reset low while setting bus output latches to released.
        if !Self::hold_reset(){return Err(());}
        level(B,(1<<6)|(1<<7),true);
        // GPIO output open-drain, candidate moderate speed.
        config(B,0xff<<24,0x66<<24)?;
        Ok(Self)
    }
}
impl Pins for Lines{
    type Error=();
    fn scl_low(&mut self,low:bool)->Result<(),()>{level(B,1<<6,!low);Ok(())}
    fn sda_low(&mut self,low:bool)->Result<(),()>{level(B,1<<7,!low);Ok(())}
    fn scl_high(&mut self)->Result<bool,()>{Ok(read(B+8)&(1<<6)!=0)}
    fn sda_high(&mut self)->Result<bool,()>{Ok(read(B+8)&(1<<7)!=0)}
    fn reset_pulse(&mut self)->Result<(),()>{
        level(A,1<<6,false);self.delay_ms(20);level(A,1<<6,true);self.delay_ms(20);Ok(())
    }
    fn delay_half(&mut self){
        for _ in 0..1200{unsafe{core::arch::asm!("nop",options(nomem,nostack,preserves_flags));}}
    }
    fn delay_ms(&mut self,ms:u32){
        for _ in 0..ms{for _ in 0..240000{unsafe{core::arch::asm!("nop",options(nomem,nostack,preserves_flags));}}}
    }
}
/// Offline SI FM/AM power/identity/power-down exercise; no tuning or audio.
/// Keep reset asserted on return even if command handling failed.
#[unsafe(no_mangle)]
#[unsafe(link_section=".offline_candidate")]
pub extern "C" fn candidate_si_identity(am:bool)->u32{
    if super::candidate_mmio::candidate_rf_off_mmio()!=0{return 1;}
    let Ok(lines)=Lines::prepare()else{return 2;};
    let mut si=Si::new(Wire::new(lines));
    let ok=si.power_up(if am{RxMode::Am}else{RxMode::Wfm}).is_ok()&&si.power_down().is_ok();
    let reset=Lines::hold_reset();
    if ok&&reset{0}else{3}
}

/// Offline isolated tune exercise. No antenna routing or speaker enable.
/// Returned quality is a chip response, not evidence of usable reception.
/// Reset held low after success/failure. No access from native reset.
#[unsafe(no_mangle)]
#[unsafe(link_section=".offline_candidate")]
pub extern "C" fn candidate_si_isolated_tune(hz:u32,am:bool)->u32{
    use zlink_core::{FrequencyHz,rx_plan::{plan,Receiver}};
    let mode=if am{RxMode::Am}else{RxMode::Wfm};
    let Some(f)=FrequencyHz::new(hz)else{return 1<<31;};
    let Ok(p)=plan(f,mode,false)else{return 1<<31;};
    if p.path().receiver()!=Receiver::Si4732{return 1<<31;}
    if super::candidate_mmio::candidate_rf_off_mmio()!=0{return 1<<31;}
    let Ok(lines)=Lines::prepare()else{return 1<<31;};
    let mut si=Si::new(Wire::new(lines));
    let result=(||{
        si.power_up(mode).ok()?;si.tune(p).ok()?;
        let q=si.quality().ok()?;si.power_down().ok()?;
        Some(u32::from(q.rssi_dbuv)|(u32::from(q.snr_db)<<8)|(u32::from(q.valid)<<16))
    })();
    if !Lines::hold_reset(){return 1<<31;}
    result.unwrap_or(1<<31)
}

/// Bounded routed SI monitoring exercise, with hard mute and volume zero.
/// No speaker amp enable. Not called by reset; no physical execution.
/// Return last valid chip response, only after power-down and isolation.
#[unsafe(no_mangle)]
#[unsafe(link_section=".offline_candidate")]
pub extern "C" fn candidate_si_monitor(hz:u32,am:bool)->u32{
    use zlink_core::{FrequencyHz,rx_plan::{plan,Receiver}};
    let mode=if am{RxMode::Am}else{RxMode::Wfm};
    let Some(f)=FrequencyHz::new(hz)else{return 1<<31;};
    let Ok(p)=plan(f,mode,false)else{return 1<<31;};
    if p.path().receiver()!=Receiver::Si4732{return 1<<31;}
    if super::candidate_mmio::candidate_rf_off_mmio()!=0||super::candidate_mmio::candidate_board_prepare()!=0{return 1<<31;}
    if !super::candidate_bk_probe::stop_both_isolated(){return 1<<31;}
    let Ok(lines)=Lines::prepare()else{return 1<<31;};
    let mut si=Si::new(Wire::new(lines));
    let result=(||{
        si.start_muted(p).ok()?;
        if !super::candidate_rx_route::connect(p.path()){return None;}
        si.bench_gain_muted(10).ok()?;
        si.bench_gain_muted(0).ok()?;
        let mut last=None;
        for _ in 0..4 {
            let q=si.quality().ok()?;
            last=Some(u32::from(q.rssi_dbuv)|(u32::from(q.snr_db)<<8)|(u32::from(q.valid)<<16));
        }
        si.power_down().ok()?;last
    })();
    let reset=Lines::hold_reset();
    let a=super::candidate_rx_route::isolate();
    let b=super::candidate_mmio::candidate_rf_off_mmio()==0;
    let stopped=super::candidate_bk_probe::stop_both_isolated();
    if !reset||!a||!b||!stopped{return 1<<31;}
    result.unwrap_or(1<<31)
}
