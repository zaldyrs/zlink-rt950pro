//! Offline physical BK read-only probe. Never invoked from reset.
//! PE8/15 selects, PE10 clock, PE11 bidirectional data. No RF path enable.
use zlink_core::{bk_probe::{Pins,Probe},bk_rx::Chip};
const CRM:usize=0x40021018;
const E:usize=0x40011800;
const CS:u32=(1<<8)|(1<<15);
const CLK:u32=1<<10;
const DATA:u32=1<<11;
fn read(a:usize)->u32{unsafe{core::ptr::read_volatile(a as *const u32)}}
fn write(a:usize,v:u32){unsafe{core::ptr::write_volatile(a as *mut u32,v);core::arch::asm!("dsb sy",options(nostack,preserves_flags));}}
fn level(mask:u32,high:bool){write(E+if high{0x10}else{0x14},mask);}
fn config(mask:u32,value:u32)->Result<(),()>{
    write(E+4,(read(E+4)&!mask)|value);
    if read(E+4)&mask==value{Ok(())}else{Err(())}
}
pub(crate) struct Wire;
impl Wire{
    pub(crate) fn prepare()->Result<Self,()>{
        write(CRM,read(CRM)|(1<<6));
        if read(CRM)&(1<<6)==0{return Err(());}
        level(CS,true);level(CLK,false);
        config(0xf000_ff0f,0x2000_4202)?;
        // Explicit fields: PE8, PE10, PE11, PE15 only.
        Ok(Self)
    }
}
impl Pins for Wire{
    type Error=();
    fn deselect_all(&mut self)->Result<(),()>{level(CS,true);Ok(())}
    fn select(&mut self,c:Chip)->Result<(),()>{level(CS,true);level(match c{Chip::Zero=>1<<8,Chip::One=>1<<15},false);Ok(())}
    fn clock(&mut self,v:bool)->Result<(),()>{level(CLK,v);Ok(())}
    fn data_out(&mut self,v:bool)->Result<(),()>{level(DATA,v);config(0xf<<12,2<<12)}
    fn release_data(&mut self)->Result<(),()>{config(0xf<<12,4<<12)}
    fn data_in(&mut self)->Result<bool,()>{Ok(read(E+8)&DATA!=0)}
    fn delay_half(&mut self){
        // Conservative uncalibrated delay: no physical timing claim.
        for _ in 0..1200{unsafe{core::arch::asm!("nop",options(nomem,nostack,preserves_flags));}}
    }
}
/// Caller must establish board RF inhibit before invoking this helper.
pub(crate) fn stop_both_isolated()->bool{
    let Ok(wire)=Wire::prepare()else{return false;};
    Probe::new(wire).stop_both().is_ok()
}
#[unsafe(no_mangle)]
#[unsafe(link_section=".offline_candidate")]
pub extern "C" fn candidate_bk_readonly_probe()->u32{
    // Keep both RF paths disabled, DAC reset; no physical execution permitted.
    if super::candidate_mmio::candidate_rf_off_mmio()!=0{return 1<<31;}
    let Ok(wire)=Wire::prepare() else{return 1<<31;};
    let mut probe=Probe::new(wire);
    let a=match probe.identify(Chip::Zero){Ok(_)=>true,Err(zlink_core::bk_probe::Error::Protocol(_))=>false,Err(_)=>return 1<<31};
    let b=match probe.identify(Chip::One){Ok(_)=>true,Err(zlink_core::bk_probe::Error::Protocol(_))=>false,Err(_)=>return 1<<31};
    u32::from(a)|(u32::from(b)<<1)
}

/// Offline staging exercise: identify, force power off, write/read back
/// frequency words while idle, leave power off. No RX/TX activation.
#[unsafe(no_mangle)]
#[unsafe(link_section=".offline_candidate")]
pub extern "C" fn candidate_bk_idle_tune(hz:u32)->u32{
    use zlink_core::{FrequencyHz,rx_plan::{plan,RxMode,Receiver},rx_protocol::bk_tune};
    let Some(f)=FrequencyHz::new(hz)else{return 1;};
    let Ok(p)=plan(f,RxMode::Nfm,false)else{return 1;};
    let Some(t)=bk_tune(p)else{return 1;};
    let chip=match t.receiver{Receiver::Bk0=>Chip::Zero,Receiver::Bk1=>Chip::One,_=>return 1};
    if super::candidate_mmio::candidate_rf_off_mmio()!=0{return 2;}
    let Ok(w)=Wire::prepare()else{return 2;};
    let mut probe=Probe::new(w);
    if probe.identify(chip).is_err(){return 3;}
    if probe.stage_idle(chip,0x30,0).is_err(){return 4;}
    if probe.stage_idle(chip,0x38,t.low).is_err()||probe.stage_idle(chip,0x39,t.high).is_err(){return 5;}
    if probe.stage_idle(chip,0x30,0).is_err(){return 6;}
    0
}

/// Isolated, finite, muted RX candidate, retained for inspection only.
/// Does not run from reset. No full cold-start or PLL-lock proof.
#[unsafe(no_mangle)]
#[unsafe(link_section=".offline_candidate")]
pub extern "C" fn candidate_bk_muted_sample(hz:u32)->u32{candidate_bk_muted_monitor(hz,1)}

/// Offline bounded polling with one bus owner and one tune. Never called from reset.
#[unsafe(no_mangle)]
#[unsafe(link_section=".offline_candidate")]
pub extern "C" fn candidate_bk_muted_monitor(hz:u32,count:u8)->u32{
    if !(1..=16).contains(&count){return 1<<31;}
    use zlink_core::{FrequencyHz,rx_plan::{plan,RxMode,Path,Receiver},rx_protocol::bk_tune};
    let Some(f)=FrequencyHz::new(hz)else{return 1<<31;};
    let Ok(p)=plan(f,RxMode::Nfm,false)else{return 1<<31;};
    if !matches!(p.path(),Path::BkVhf|Path::BkUhf){return 1<<31;}
    let Some(t)=bk_tune(p)else{return 1<<31;};
    let chip=match t.receiver{Receiver::Bk0=>Chip::Zero,Receiver::Bk1=>Chip::One,_=>return 1<<31};
    if super::candidate_mmio::candidate_rf_off_mmio()!=0||super::candidate_mmio::candidate_board_prepare()!=0{return 1<<31;}
    let Ok(w)=Wire::prepare()else{return 1<<31;};
    let mut probe=Probe::new(w);
    // Verify BOTH chips off before connecting any receive path.
    let ready=probe.stop_both().is_ok();
    let result=if ready && super::candidate_rx_route::connect(p.path()){
        let mut last=None;
        if probe.monitor_muted_nfm(chip,t.low,t.high,count,|v|last=Some(v)).is_ok(){last}else{None}
    }else{None};
    // Independent board isolation even if serial cleanup failed.
    let a=super::candidate_rx_route::isolate();
    let b=super::candidate_mmio::candidate_rf_off_mmio()==0;
    let stopped=probe.stop_both().is_ok();
    if !a||!b||!stopped{return 1<<31;}
    result.map(u32::from).unwrap_or(1<<31)
}
