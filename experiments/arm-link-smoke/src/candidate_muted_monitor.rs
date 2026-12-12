//! Offline bridge to finite native muted diagnostic operations.
//! Never invoked by reset; no audio, PTT, persistent RX or packaging.
use zlink_core::{FrequencyHz,rx_plan::{plan,RxMode},muted_monitor::{self,MutedProbe},rx_controller::Level};
struct Native;
impl MutedProbe for Native{
    fn bk(&mut self,hz:u32)->u32{super::candidate_bk_probe::candidate_bk_muted_sample(hz)}
    fn si(&mut self,hz:u32,am:bool)->u32{super::candidate_si_identity::candidate_si_monitor(hz,am)}
}
#[unsafe(no_mangle)]
#[unsafe(link_section=".offline_candidate")]
pub extern "C" fn candidate_muted_monitor(hz:u32,mode:u32)->u32{
    let mode=match mode{0=>RxMode::Nfm,1=>RxMode::Am,2=>RxMode::Wfm,_=>return 1<<31};
    let Some(f)=FrequencyHz::new(hz)else{return 1<<31;};
    let Ok(p)=plan(f,mode,false)else{return 1<<31;};
    let Ok(sample)=muted_monitor::measure(p,&mut Native)else{return 1<<31;};
    match sample.level{
        Level::BkHalfDbm(v)=>u32::from(v as u16),
        Level::SiDbuv(v)=>u32::from(v)|(u32::from(sample.snr_db.unwrap_or(0))<<8)|(u32::from(sample.valid)<<16)|(1<<24),
    }
}
