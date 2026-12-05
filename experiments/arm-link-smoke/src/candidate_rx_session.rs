//! Offline target binding for bounded, strictly silent receiver sessions.
//! Not called by reset; invalid model tags remain. Never execute on hardware.
//! Timing, watchdog, RF isolation and GPIO polarity are not qualified.
use zlink_core::{FrequencyHz, bk_probe::Probe, bk_rx::Chip,
    rx_plan::{plan,Plan,Path,Receiver,RxMode}, rx_protocol::{bk_tune,bk_rssi_half_dbm},
    rx_controller::{Level,Sample}, rx_session::{Backend,Session},
    rx_audio::{Config,Thresholds}, si_rx::Si, si_wire::Wire as SiWire};
use super::{candidate_bk_probe, candidate_si_identity, candidate_mmio, candidate_rx_route};

type Bk = Probe<candidate_bk_probe::Wire>;
type SiReceiver = Si<SiWire<candidate_si_identity::Lines>>;

struct MutedBoard { bk:Bk, si:SiReceiver, active:Option<Receiver> }
impl MutedBoard {
    fn prepare()->Result<Self,()> {
        let result=(||{
            if candidate_mmio::candidate_rf_off_mmio()!=0 || candidate_mmio::candidate_board_prepare()!=0
                || !candidate_mmio::speaker_disable_only(){return Err(());}
            let mut bk=Probe::new(candidate_bk_probe::Wire::prepare()?);
            if bk.stop_both().is_err(){return Err(());}
            let lines=candidate_si_identity::Lines::prepare()?;
            Ok(Self{bk,si:Si::new(SiWire::new(lines)),active:None})
        })();
        if result.is_err(){
            // Best effort only; clock/bus faults can prevent actual shutdown.
            let _=candidate_mmio::candidate_rf_off_mmio();
            let _=candidate_mmio::speaker_disable_only();
            let _=candidate_rx_route::isolate();
            let _=candidate_si_identity::Lines::hold_reset();
        }
        result
    }
}
impl Backend for MutedBoard {
    type Error=();
    fn amp(&mut self,on:bool)->Result<(),()>{
        if on{return Err(());} if candidate_mmio::speaker_disable_only(){Ok(())}else{Err(())}
    }
    fn source_mute(&mut self,on:bool)->Result<(),()>{
        // SI is hard-muted at startup; no BK audio or amp enable is provided.
        if on && candidate_mmio::speaker_disable_only(){Ok(())}else{Err(())}
    }
    fn volume(&mut self,percent:u8)->Result<(),()>{if percent==0{Ok(())}else{Err(())}}
    fn stop_isolate(&mut self)->Result<(),()>{
        let active=self.active.take();
        let receiver=match active{
            Some(Receiver::Bk0|Receiver::Bk1)=>self.bk.end_muted_nfm().map_err(|_|()),
            Some(Receiver::Si4732)=>self.si.power_down().map_err(|_|()),
            None=>Ok(()),
        };
        // Each operation is attempted even when a previous operation failed.
        let mute=candidate_mmio::speaker_disable_only();
        let route=candidate_rx_route::isolate();
        let inhibit=candidate_mmio::candidate_rf_off_mmio()==0;
        let reset=candidate_si_identity::Lines::hold_reset();
        let bk_off=self.bk.stop_both().is_ok();
        if receiver.is_ok()&&mute&&route&&inhibit&&reset&&bk_off{Ok(())}else{Err(())}
    }
    fn tune_muted(&mut self,p:Plan)->Result<(),()>{
        if self.active.is_some(){return Err(());}
        if !matches!((p.path(),p.mode()),(Path::BkVhf|Path::BkUhf,RxMode::Nfm)
            |(Path::SiHf,RxMode::Am)|(Path::SiBroadcast,RxMode::Wfm)){return Err(());}
        if !candidate_rx_route::connect(p.path()){return Err(());}
        match p.path().receiver(){
            Receiver::Bk0|Receiver::Bk1=>{
                let t=bk_tune(p).ok_or(())?;
                let chip=if t.receiver==Receiver::Bk0{Chip::Zero}else{Chip::One};
                self.bk.begin_muted_nfm(chip,t.low,t.high).map_err(|_|())?;
            },
            Receiver::Si4732=>self.si.start_muted(p).map_err(|_|())?,
        }
        self.active=Some(p.path().receiver());Ok(())
    }
    fn sample(&mut self)->Result<Option<Sample>,()>{
        match self.active.ok_or(())?{
            Receiver::Bk0|Receiver::Bk1=>Ok(Some(Sample{level:Level::BkHalfDbm(
                bk_rssi_half_dbm(self.bk.poll_muted_nfm().map_err(|_|())?)),snr_db:None,valid:true})),
            Receiver::Si4732=>{let q=self.si.quality().map_err(|_|())?;
                Ok(Some(Sample{level:Level::SiDbuv(q.rssi_dbuv),snr_db:Some(q.snr_db),valid:q.valid}))},
        }
    }
}

/// Exercise target drivers via the session controller, using synthetic tick
/// values only. One tune, 1-16 samples, shutdown; never enables audio. These
/// values do not demonstrate elapsed time, PLL lock, RF reception or safety.
#[unsafe(no_mangle)]
#[unsafe(link_section=".offline_candidate")]
pub extern "C" fn candidate_rx_session(hz:u32,mode:u32,count:u8)->u32{
    if !(1..=16).contains(&count){return 1<<31;}
    let mode=match mode{0=>RxMode::Nfm,1=>RxMode::Am,2=>RxMode::Wfm,_=>return 1<<31};
    let Some(f)=FrequencyHz::new(hz)else{return 1<<31;};
    let Ok(p)=plan(f,mode,false)else{return 1<<31;};
    let Ok(board)=MutedBoard::prepare()else{return 1<<31;};
    let thresholds=match p.path().receiver(){
        Receiver::Si4732=>Thresholds::Si{open_dbuv:30,close_dbuv:25,min_snr:10},
        _=>Thresholds::Bk{open_half_dbm:-220,close_half_dbm:-230},
    };
    let cfg=Config{thresholds,open_ms:1,hang_ms:1,max_age_ms:2};
    let mut session=Session::new(board);
    let result=(||{
        session.start(p,cfg,0).ok()?;
        let mut open=false;
        for n in 0..count{open=session.tick(u64::from(n)).ok()?.squelch_open;}
        Some(u32::from(open))
    })();
    let stopped=session.stop().is_ok();
    if stopped{result.unwrap_or(1<<31)}else{1<<31}
}

/// Offline A/B/C exercise using the real silent target binding. The fixed
/// frequencies and ticks are test inputs, not approved radio settings or time.
/// Sequentially tunes VHF, UHF and WFM, samples twice, then stops. No keypad,
/// display, audio, watchdog or real-time operating loop is provided.
#[unsafe(no_mangle)]
#[unsafe(link_section=".offline_candidate")]
pub extern "C" fn candidate_rx_profile_cycle()->u32{
    use zlink_core::{ProfileId,rx_app::App,rx_profiles::{Profiles,RxProfile}};
    let make=|hz,mode|FrequencyHz::new(hz).map(|frequency|RxProfile{frequency,mode,volume:0});
    let (Some(a),Some(b),Some(c))=(make(145_500_000,RxMode::Nfm),
        make(433_500_000,RxMode::Nfm),make(99_500_000,RxMode::Wfm))else{return 1<<31;};
    let Ok(profiles)=Profiles::new([a,b,c],false)else{return 1<<31;};
    let bk=Config{thresholds:Thresholds::Bk{open_half_dbm:-220,close_half_dbm:-230},
        open_ms:1,hang_ms:1,max_age_ms:2};
    let si=Config{thresholds:Thresholds::Si{open_dbuv:30,close_dbuv:25,min_snr:10},..bk};
    let Ok(board)=MutedBoard::prepare()else{return 1<<31;};
    let Ok(mut app)=App::new(profiles,board,bk,si)else{return 1<<31;};
    let result=(||{
        let mut visited=0;
        for profile in [ProfileId::A,ProfileId::B,ProfileId::C]{
            app.select(profile).ok()?;
            if app.active()!=Some(profile){return None;}
            for tick in 0..2{let d=app.tick(tick).ok()?;if d.audible(){return None;}}
            visited+=1;
        }
        Some(visited)
    })();
    if app.stop().is_ok(){result.unwrap_or(1<<31)}else{1<<31}
}
