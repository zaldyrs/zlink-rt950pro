//! Offline candidate for the reference 8080 LCD bus. No verified board timing or electrical safety.
#[cfg(not(feature="alpha01"))]
use zlink_core::communication_ui::{HEIGHT, WIDTH, render_tile};
use zlink_core::panel_init::{PanelControl, initialize};
use zlink_core::panel_transfer::PanelBus;
#[cfg(not(feature="alpha01"))]
use zlink_core::panel_transfer::send_tile;
#[cfg(not(feature="alpha01"))]
use zlink_core::{FrequencyHz, Mode, Profile, RadioState};

const CRM_ENABLE: usize = 0x4002_1018;
const C: usize = 0x4001_1000;
const D: usize = 0x4001_1400;
const WR: u32 = 1 << 0;
const CS: u32 = 1 << 1;
const RST: u32 = 1 << 2;
const DC: u32 = 1 << 3;
const DATA: u32 = 0xff00;
const LIGHT: u32 = 1 << 6;
const SCR: usize = 0x10;
const CLR: usize = 0x14;

fn read(addr: usize) -> u32 {
    // SAFETY: private callers use aligned reference GPIO/CRM addresses.
    unsafe { core::ptr::read_volatile(addr as *const u32) }
}
fn write(addr: usize, value: u32) {
    // SAFETY: private callers constrain port, register and output masks.
    unsafe {
        core::ptr::write_volatile(addr as *mut u32, value);
        core::arch::asm!("dsb sy", options(nostack, preserves_flags));
    }
}
fn level(port: usize, mask: u32, high: bool) {
    write(port + if high { SCR } else { CLR }, mask);
}
fn configure(addr: usize, mask: u32, value: u32) -> bool {
    write(addr, (read(addr) & !mask) | (value & mask));
    read(addr) & mask == value & mask
}

pub(crate) struct Panel {
    clock_hz_upper_bound: u32,
}
#[derive(Clone, Copy)]
pub(crate) enum Error { RegisterReadback, InvalidClock, Timer }

impl Panel {
    fn prepare(clock_hz_upper_bound: u32) -> Result<Self, Error> {
        if !(1_000_000..=240_000_000).contains(&clock_hz_upper_bound) {
            return Err(Error::InvalidClock);
        }
        // GPIOC/D clocks. Preserve unrelated configuration.
        if !configure(CRM_ENABLE, (1 << 4) | (1 << 5), (1 << 4) | (1 << 5)) {
            return Err(Error::RegisterReadback);
        }
        // Preload idle control levels and blank backlight before enabling pins.
        level(D, WR | CS | RST, true);
        level(D, DC | DATA, false);
        level(C, LIGHT, false);
        // PD0..3 only, leaving keypad sense PD4..7 untouched.
        if !configure(D, 0xffff, 0x2222)
            || !configure(D + 4, u32::MAX, 0x2222_2222)
            || !configure(C, 0xf << 24, 2 << 24) {
            return Err(Error::RegisterReadback);
        }
        Ok(Self { clock_hz_upper_bound })
    }

    fn guard(&self) {
        // Candidate conservative strobe interval; actual timing must be
        // measured. The NOP loop is not a calibrated timer.
        for _ in 0..32 {
            unsafe { core::arch::asm!("nop", options(nomem, nostack, preserves_flags)); }
        }
    }
    fn byte(&self, byte: u8) {
        let bits = u32::from(byte) << 8;
        level(D, DATA & !bits, false);
        level(D, bits, true);
        self.guard();
        level(D, WR, false);
        self.guard();
        level(D, WR, true);
        self.guard();
    }
    fn transaction(&self, data: bool, bytes: &[u8]) {
        level(D, DC, data);
        self.guard();
        level(D, CS, false);
        self.guard();
        for &byte in bytes { self.byte(byte); }
        level(D, CS, true);
        self.guard();
    }
}

impl PanelBus for Panel {
    type Error = Error;
    fn command(&mut self, cmd: u8) -> Result<(), Error> {
        self.transaction(false, &[cmd]);
        Ok(())
    }
    fn data(&mut self, bytes: &[u8]) -> Result<(), Error> {
        self.transaction(true, bytes);
        Ok(())
    }
}
impl PanelControl for Panel {
    fn reset(&mut self, asserted: bool) -> Result<(), Error> {
        level(D, RST, !asserted);
        Ok(())
    }
    fn backlight(&mut self, enabled: bool) -> Result<(), Error> {
        level(C, LIGHT, enabled);
        Ok(())
    }
    fn delay_ms(&mut self, milliseconds: u32) -> Result<(),Error> {
        // DWT CYCCNT is a Cortex-M4 candidate timebase. Preserve other
        // debug settings and do not reset the shared cycle counter.
        const DEMCR:usize=0xe000_edfc;
        const DWT_CTRL:usize=0xe000_1000;
        const CYCCNT:usize=0xe000_1004;
        write(DEMCR,read(DEMCR)|(1<<24));
        if read(DWT_CTRL)&(1<<25)!=0{return Err(Error::Timer);}
        write(DWT_CTRL,read(DWT_CTRL)|1);
        if read(DWT_CTRL)&1==0{return Err(Error::Timer);}
        let polls=240_000u32.saturating_mul(milliseconds).saturating_add(1024);
        zlink_core::cycle_delay::wait_ms(||read(CYCCNT),self.clock_hz_upper_bound,milliseconds,polls)
            .map_err(|_|Error::Timer)
    }
}

/// Retained offline only. Caller-supplied clock bound and panel parameters
/// have not been established. Uses sample UI values, not live RF.
#[cfg(not(feature="alpha01"))]
#[unsafe(no_mangle)]
#[unsafe(link_section = ".offline_candidate")]
pub extern "C" fn candidate_lcd_mmio(clock_hz_upper_bound: u32, madctl: u8, invert: bool) -> u32 {
    if !(1_000_000..=240_000_000).contains(&clock_hz_upper_bound) { return 1; }
    let Ok(mut panel) = Panel::prepare(clock_hz_upper_bound) else { return 2; };
    if initialize(&mut panel, madctl, invert).is_err() { return 3; }
    let Some(frequency) = FrequencyHz::new(145_500_000) else { return 4; };
    let profile = Profile::new(frequency, Mode::Fm);
    let state = RadioState::new([profile; 3]);
    let mut row = [0u16; WIDTH];
    for y in 0..HEIGHT {
        if render_tile(&state, &mut row, y, 1).is_err()
            || send_tile(&mut panel, y, 1, &row).is_err() { return 5; }
    }
    if panel.backlight(true).is_err() { return 6; }
    0
}

/// Offline diagnostic snapshot display, no panel readback or electrical proof.
#[cfg(not(feature="alpha01"))]
pub fn show_report(clock: u32, madctl: u8, invert: bool, report: &zlink_core::diagnostic_flow::Report) -> bool {
    if !(1_000_000..=240_000_000).contains(&clock) {return false;}
    let Ok(mut panel)=Panel::prepare(clock) else {return false;};
    if initialize(&mut panel,madctl,invert).is_err() {return false;}
    let mut row=[0u16;WIDTH];
    for y in 0..HEIGHT {
        if zlink_core::communication_ui::render_diagnostic_tile(report,&mut row,y,1).is_err()
            || send_tile(&mut panel,y,1,&row).is_err() {return false;}
    }
    panel.backlight(true).is_ok()
}

/// Retain panel ownership after initialization; update tiles without reset.
pub(crate) fn open(clock:u32,madctl:u8,invert:bool)->Result<Panel,Error> {
    let mut panel=Panel::prepare(clock)?;
    initialize(&mut panel,madctl,invert)?;
    Ok(panel)
}
#[cfg(not(feature="alpha01"))]
impl Panel {
    /// Reuse the existing communication renderer without allocating a frame.
    /// This binding is for the offline candidate; it does not activate RF.
    pub(crate) fn draw_rx_app<B:zlink_core::rx_session::Backend>(
        &mut self,app:&zlink_core::rx_app::App<B>,top:usize,end:usize
    )->bool{
        if top>=end||end>HEIGHT{return false;}
        let mut row=[0u16;WIDTH];
        for y in top..end {
            if zlink_core::communication_ui::render_rx_app_tile(app,&mut row,y,1).is_err()
                ||send_tile(self,y,1,&row).is_err(){
                let _=self.backlight(false);
                return false;
            }
        }
        true
    }
    /// Update only changed rows. Invalidate the snapshot on a failed transfer
    /// so a subsequent attempt cannot assume the physical panel is coherent.
    pub(crate) fn refresh_rx_view(&mut self,view:zlink_core::communication_ui::CommView,
        previous:&mut Option<zlink_core::communication_ui::CommView>)->bool{
        let dirty=view.dirty_rows(previous.as_ref());
        let mut row=[0u16;WIDTH];
        for (top,end) in dirty.into_iter().flatten(){
            for y in top..end{
                if view.render(&mut row,y,1).is_err()||send_tile(self,y,1,&row).is_err(){
                    *previous=None;let _=self.backlight(false);return false;
                }
            }
        }
        *previous=Some(view);true
    }
    pub(crate) fn draw_report(&mut self, report:&zlink_core::diagnostic_flow::Report, top:usize, end:usize)->bool {
        if top>=end || end>HEIGHT {return false;}
        let mut row=[0u16;WIDTH];
        for y in top..end {
            if zlink_core::communication_ui::render_diagnostic_tile(report,&mut row,y,1).is_err()
                || send_tile(self,y,1,&row).is_err() {return false;}
        }
        true
    }
}

// Retain the integrated display path in the offline ARM link artifact.
// This backend rejects every RF operation. No simulated reception is shown.
#[cfg(not(feature="alpha01"))]
struct DisplayOnly;
#[cfg(not(feature="alpha01"))]
impl zlink_core::rx_session::Backend for DisplayOnly {
    type Error=();
    fn amp(&mut self,_:bool)->Result<(),()>{Err(())}
    fn source_mute(&mut self,_:bool)->Result<(),()>{Err(())}
    fn volume(&mut self,_:u8)->Result<(),()>{Err(())}
    fn stop_isolate(&mut self)->Result<(),()>{Err(())}
    fn tune_muted(&mut self,_:zlink_core::rx_plan::Plan)->Result<(),()>{Err(())}
    fn sample(&mut self)->Result<Option<zlink_core::rx_controller::Sample>,()>{Err(())}
}
#[cfg(not(feature="alpha01"))]
#[unsafe(no_mangle)]
#[unsafe(link_section=".offline_candidate")]
pub extern "C" fn candidate_rx_display_only(clock:u32,madctl:u8,invert:bool)->u32 {
    use zlink_core::{rx_app::App,rx_profiles::{Profiles,RxProfile},
        rx_plan::RxMode,rx_audio::{Config,Thresholds}};
    if super::candidate_mmio::candidate_rf_off_mmio()!=0{return 1;}
    let make=|hz,mode|FrequencyHz::new(hz).map(|frequency|RxProfile{frequency,mode,volume:0});
    let (Some(a),Some(b),Some(c))=(make(145_500_000,RxMode::Nfm),
        make(433_500_000,RxMode::Nfm),make(99_500_000,RxMode::Wfm))else{return 2;};
    let Ok(profiles)=Profiles::new([a,b,c],false)else{return 2;};
    let bk=Config{thresholds:Thresholds::Bk{open_half_dbm:-220,close_half_dbm:-230},
        open_ms:20,hang_ms:30,max_age_ms:100};
    let si=Config{thresholds:Thresholds::Si{open_dbuv:30,close_dbuv:25,min_snr:10},..bk};
    let Ok(app)=App::new(profiles,DisplayOnly,bk,si)else{return 2;};
    let Ok(mut panel)=open(clock,madctl,invert)else{return 3;};
    let mut previous=None;
    if !panel.refresh_rx_view(zlink_core::communication_ui::CommView::capture(&app),&mut previous){return 4;}
    if panel.backlight(true).is_err(){return 5;}
    0
}
