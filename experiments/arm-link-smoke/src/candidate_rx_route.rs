//! Offline-only restricted receive selectors. No PA/TX or audio enable.
use zlink_core::{reference_gpio::Registers,rx_board_control,rx_board_lines::Lines,rx_plan::Path};
const A:u32=0x40010800;const B:u32=0x40010c00;const C:u32=0x40011000;const E:u32=0x40011800;
struct RxRegs;
fn mask(a:u32)->u32{match a{
    A=>0xf<<28,B=>0xf,C=>0xff<<16,
    x if x==E+4=>0xff<<16,_=>0
}}
fn rd(a:u32)->u32{unsafe{core::ptr::read_volatile(a as *const u32)}}
fn wr(a:u32,v:u32){unsafe{core::ptr::write_volatile(a as *mut u32,v);core::arch::asm!("dsb sy",options(nostack,preserves_flags));}}
impl Registers for RxRegs{
    type Error=();
    fn read(&mut self,a:u32)->Result<u32,()>{if mask(a)==0{return Err(());}Ok(rd(a))}
    fn write(&mut self,a:u32,v:u32)->Result<(),()>{
        let m=mask(a);
        if m!=0{
            let old=rd(a);
            if (old^v)&!m!=0{return Err(());}
            for s in (0..32).step_by(4){if (old^v)&(0xf<<s)!=0 && (v>>s)&0xf!=2{return Err(());}}
            wr(a,v);if rd(a)&m!=v&m{return Err(());}return Ok(());
        }
        let allowed=match a{
            x if x==A+0x10||x==A+0x14=>1<<7,
            x if x==B+0x10||x==B+0x14=>1,
            x if x==C+0x10=>1<<5,
            x if x==C+0x14=>(1<<4)|(1<<5),
            x if x==E+0x10=>1<<12,
            x if x==E+0x14=>(1<<12)|(1<<13),
            _=>0,
        };
        if v==0||v&!allowed!=0{return Err(());}
        wr(a,v);Ok(())
    }
}
pub(crate) fn isolate()->bool{rx_board_control::apply(&mut RxRegs,Lines::isolated()).is_ok()}
pub(crate) fn connect(p:Path)->bool{
    // RF inhibit clears paths and holds DAC reset. Then RX-only selection.
    if super::candidate_mmio::candidate_rf_off_mmio()!=0{return false;}
    rx_board_control::connect(&mut RxRegs,p).is_ok()
}
