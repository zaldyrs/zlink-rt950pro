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
        // Silence and isolate before any potentially blocking receiver command.
        let mute=candidate_mmio::speaker_disable_only();
        let route=candidate_rx_route::isolate();
        let inhibit=candidate_mmio::candidate_rf_off_mmio()==0;
        let receiver=match active{
            Some(Receiver::Bk0|Receiver::Bk1)=>self.bk.end_muted_nfm().map_err(|_|()),
            Some(Receiver::Si4732)=>self.si.power_down().map_err(|_|()),
            None=>Ok(()),
        };
        // Each operation is attempted even when a previous operation failed.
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

/// Offline bounded input/display exercise. Caller supplies the unverified A/B/C
/// matrix positions and panel settings; no key mapping or timing is assumed.
/// Synthetic tick values are not milliseconds. Never called by reset.
fn candidate_rx_ui_common<F,T>(keys:u32,step_hz:u32,polls:u8,clock:u32,madctl:u8,invert:bool,watch_cfg:Option<zlink_core::multi_watch::Config>,make_time:F)->u32
where F:FnOnce()->Result<T,()>,T:FnMut(u8)->Result<u64,()>{
    use zlink_core::{ProfileId,rx_app::App,rx_profiles::{Profiles,RxProfile},
        navigation::Navigation,diagnostic_input::Encoder,communication_ui::CommView,
        panel_init::PanelControl};
    use super::{candidate_inputs,candidate_lcd};
    if keys & !0xfff != 0 || step_hz==0 || !(1..=64).contains(&polls)
        || !(1_000_000..=240_000_000).contains(&clock){return 1<<31;}
    let Ok(mut nav)=Navigation::new([(keys&15) as u8,((keys>>4)&15) as u8,((keys>>8)&15) as u8])else{return 1<<31;};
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
        if !candidate_inputs::prepare(){return None;}
        let Ok(mut panel)=candidate_lcd::open(clock,madctl,invert)else{return None;};
        let inner=(||{
            let mut time=make_time().ok()?;
            let first=candidate_inputs::sample_prepared();
            if first & (1<<31)!=0{return None;}
            // Power-sense polarity remains a reference hypothesis, never a
            // validated power-off mechanism. This only ends the exercise.
            if first & (1<<18)!=0{return Some(0);}
            let mut encoder=Encoder::new(first & (1<<17)!=0,first & (1<<16)!=0);
            let _=time(0).ok()?;
            app.select(ProfileId::A).ok()?;
            let tuned=time(0).ok()?;
            let mut watch=match watch_cfg{Some(cfg)=>Some(zlink_core::multi_watch::Watch::new(cfg,ProfileId::A,tuned).ok()?),None=>None};
            let mut previous=None;
            if !panel.refresh_rx_view(CommView::capture(&app),&mut previous){return None;}
            let _=time(0).ok()?;
            panel.backlight(true).ok()?;
            for n in 0..polls{
                let _=time(n).ok()?;
                let raw=candidate_inputs::sample_prepared();
                if raw & (1<<31)!=0{return None;}
                if raw & (1<<18)!=0{return Some(u32::from(n));}
                let _=time(n).ok()?;
                let selected=app.keypad(&mut nav,Some(raw as u16)).ok()?;
                let _=time(n).ok()?;
                let retuned=app.encoder(&mut encoder,raw & (1<<17)!=0,raw & (1<<16)!=0,step_hz).ok()?;
                let before=time(n).ok()?;
                let decision=if let Some(w)=watch.as_mut(){
                    if selected||retuned{w.switched(app.active()?,before).ok()?;}
                    app.watch_tick_timed(w,before,||time(n).ok()).ok()?
                }else{app.tick_timed(before,||time(n).ok()).ok()?};
                if decision.audible(){return None;}
                if !panel.refresh_rx_view(CommView::capture(&app),&mut previous){return None;}
                let _=time(n).ok()?;
            }
            Some(u32::from(polls))
        })();
        let dark=panel.backlight(false).is_ok();
        if dark{inner}else{None}
    })();
    let stopped=app.stop().is_ok();
    if stopped{result.unwrap_or(1<<31)}else{1<<31}
}

/// Existing synthetic-time exercise, retained for deterministic host tests.
#[unsafe(no_mangle)]
#[unsafe(link_section=".offline_candidate")]
pub extern "C" fn candidate_rx_ui_loop(keys:u32,step_hz:u32,polls:u8,clock:u32,madctl:u8,invert:bool)->u32{
    candidate_rx_ui_common(keys,step_hz,polls,clock,madctl,invert,None,||Ok(|n|Ok(u64::from(n))))
}

/// Offline DWT-clocked variant. The supplied exact clock and observation
/// bound are unverified assumptions; no watchdog, real-time or RF safety claim.
/// Never called from reset and never suitable for flashing on this basis.
#[unsafe(no_mangle)]
#[unsafe(link_section=".offline_candidate")]
pub extern "C" fn candidate_rx_ui_timed(keys:u32,step_hz:u32,polls:u8,clock:u32,madctl:u8,invert:bool,max_gap:u32)->u32{
    candidate_rx_ui_common(keys,step_hz,polls,clock,madctl,invert,None,||{
        let mut source=super::candidate_cycle_observe::CycleSource::new(clock,max_gap)?;
        Ok(move |_|source.sample())
    })
}

/// Bounded silent timed watch exercise; no reset entry or physical qualification.
#[unsafe(no_mangle)]
#[unsafe(link_section=".offline_candidate")]
pub extern "C" fn candidate_rx_ui_watch(keys:u32,step_hz:u32,polls:u8,clock:u32,madctl:u8,invert:bool,max_gap:u32,dwell_ms:u32,hold_ms:u32)->u32{
    if dwell_ms==0||hold_ms==0{return 1<<31;}
    let cfg=zlink_core::multi_watch::Config{dwell_ms:u64::from(dwell_ms),hold_ms:u64::from(hold_ms)};
    candidate_rx_ui_common(keys,step_hz,polls,clock,madctl,invert,Some(cfg),||{
        let mut source=super::candidate_cycle_observe::CycleSource::new(clock,max_gap)?;
        Ok(move |_|source.sample())
    })
}

/// Silent SI analog gain exercise through the native board binding.
/// No unmute, DAC, or amplifier enable. Return completed gain cycles only
/// after successful receiver shutdown. No electrical or acoustic claim.
#[unsafe(no_mangle)]
#[unsafe(link_section=".offline_candidate")]
pub extern "C" fn candidate_si_gain_cycle(hz:u32,am:bool,percent:u8,cycles:u8)->u32{
    if !(1..=20).contains(&percent)||!(1..=16).contains(&cycles){return 1<<31;}
    let mode=if am{RxMode::Am}else{RxMode::Wfm};
    let Some(f)=FrequencyHz::new(hz)else{return 1<<31;};
    let Ok(p)=plan(f,mode,false)else{return 1<<31;};
    if p.path().receiver()!=Receiver::Si4732{return 1<<31;}
    let Ok(mut board)=MutedBoard::prepare()else{return 1<<31;};
    let result=(||{
        board.tune_muted(p).ok()?;
        for _ in 0..cycles{
            if !candidate_mmio::speaker_disable_only(){return None;}
            board.si.bench_gain_muted(percent).ok()?;
            board.si.bench_gain_muted(0).ok()?;
        }
        Some(u32::from(cycles))
    })();
    let stopped=board.stop_isolate().is_ok();
    if stopped{result.unwrap_or(1<<31)}else{1<<31}
}

/// Offline checked BK monitor. One tune, bounded samples, fixed RX profile
/// readback and inactive chip off check before each sample. Both amps off.
/// Returns count only after cleanup, never a physical reception claim.
#[unsafe(no_mangle)]
#[unsafe(link_section=".offline_candidate")]
pub extern "C" fn candidate_bk_checked_monitor(hz:u32,count:u8)->u32{
    if !(1..=64).contains(&count){return 1<<31;}
    let Some(f)=FrequencyHz::new(hz)else{return 1<<31;};
    let Ok(p)=plan(f,RxMode::Nfm,false)else{return 1<<31;};
    if !matches!(p.path(),Path::BkVhf|Path::BkUhf){return 1<<31;}
    let Some(t)=bk_tune(p)else{return 1<<31;};
    let Ok(mut board)=MutedBoard::prepare()else{return 1<<31;};
    let result=(||{
        board.tune_muted(p).ok()?;
        for _ in 0..count{
            if !candidate_mmio::speaker_disable_only(){return None;}
            board.bk.verify_muted_nfm(t.low,t.high).ok()?;
            board.bk.poll_muted_nfm().ok()?;
        }
        Some(u32::from(count))
    })();
    let stopped=board.stop_isolate().is_ok();
    if stopped{result.unwrap_or(1<<31)}else{1<<31}
}

/// Offline muted BK gain cycling, not a speaker output test. Never unmute,
/// enable the amp, or write generic AF/PA registers. Count only after cleanup.
#[unsafe(no_mangle)]
#[unsafe(link_section=".offline_candidate")]
pub extern "C" fn candidate_bk_gain_cycle(hz:u32,percent:u8,cycles:u8)->u32{
    if !(1..=20).contains(&percent)||!(1..=16).contains(&cycles){return 1<<31;}
    let Some(f)=FrequencyHz::new(hz)else{return 1<<31;};
    let Ok(p)=plan(f,RxMode::Nfm,false)else{return 1<<31;};
    if !matches!(p.path(),Path::BkVhf|Path::BkUhf){return 1<<31;}
    let Some(t)=bk_tune(p)else{return 1<<31;};
    let Ok(mut board)=MutedBoard::prepare()else{return 1<<31;};
    let result=(||{
        board.tune_muted(p).ok()?;
        for _ in 0..cycles{
            if !candidate_mmio::speaker_disable_only(){return None;}
            board.bk.bench_gain_muted(t.low,t.high,percent).ok()?;
            board.bk.bench_gain_muted(t.low,t.high,0).ok()?;
        }
        Some(u32::from(cycles))
    })();
    let stopped=board.stop_isolate().is_ok();
    if stopped{result.unwrap_or(1<<31)}else{1<<31}
}


/// Host-only integration of the native muted receiver binding, read-only DWT
/// observer and cooperative supervisor. No installable entry or WDT writes.
#[cfg(test)]
pub(crate) fn candidate_supervised_rx_test(clock:u32,max_gap:u32,count:u8)->u32{
    candidate_supervised_rx_mode_test(clock,max_gap,count,0)
}
#[cfg(test)]
pub(crate) fn candidate_supervised_rx_mode_test(clock:u32,max_gap:u32,count:u8,mode:u8)->u32{
    use zlink_core::{ProfileId,rx_app::{App,BoundedRxTask,SupervisedRx,RxCycleTiming},
        rx_profiles::{Profiles,RxProfile},runtime_supervisor::{Supervisor,Task,Fault}};
    struct Timing{source:super::candidate_cycle_observe::CycleSource,feeds:u32}
    impl RxCycleTiming for Timing{
        fn now(&mut self)->Result<u64,Fault>{self.source.sample().map_err(|_|Fault::External)}
        fn feed(&mut self)->bool{self.feeds+=1;true}
    }
    if !(1..=16).contains(&count)||mode>3{return 1<<31;}
    let Ok(mut source)=super::candidate_cycle_observe::CycleSource::new(clock,max_gap)else{return 1<<31;};
    let make=|hz,mode|FrequencyHz::new(hz).map(|frequency|RxProfile{frequency,mode,volume:0});
    let (Some(a),Some(b),Some(c))=(make(145_500_000,RxMode::Nfm),
        make(433_500_000,RxMode::Nfm),if mode==3{make(7_100_000,RxMode::Am)}else{make(99_500_000,RxMode::Wfm)})else{return 1<<31;};
    let Ok(profiles)=Profiles::new([a,b,c],false)else{return 1<<31;};
    let bk=Config{thresholds:Thresholds::Bk{open_half_dbm:-220,close_half_dbm:-230},
        open_ms:1,hang_ms:1,max_age_ms:2};
    let si=Config{thresholds:Thresholds::Si{open_dbuv:30,close_dbuv:25,min_snr:10},..bk};
    // Require a progressing counter before touching the board, then check
    // preparation latency before tuning. These are host-only observations.
    if source.sample().is_err(){return 1<<31;}
    let Ok(mut board)=MutedBoard::prepare()else{return 1<<31;};
    if source.sample().is_err(){let _=board.stop_isolate();return 1<<31;}
    let Ok(app)=App::new(profiles,board,bk,si)else{return 1<<31;};
    let mut task=BoundedRxTask::new(app);
    let id=match mode{0=>ProfileId::A,1=>ProfileId::B,_=>ProfileId::C};
    if task.select(id).is_err(){return 1<<31;}
    let start=match source.sample(){Ok(now)=>now,Err(_)=>{let _=task.shutdown();return 1<<31;}};
    let mut rx=SupervisedRx::new(task,Timing{source,feeds:0});
    let mut supervisor=Supervisor::new(start,20,15,Task::Receiver.mask()).unwrap();
    let mut completed=0;
    for _ in 0..count{
        if supervisor.run_cycle(&mut rx).is_err(){return 1<<31;}
        completed+=1;
    }
    // Count completed cycles only when software shutdown also succeeds.
    // This is not evidence of physical isolation.
    if rx.shutdown().is_ok(){completed}else{1<<31}
}
