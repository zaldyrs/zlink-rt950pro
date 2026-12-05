//! Restricted clock handoff adapter for the guarded offline ELF.
use zlink_core::reference_gpio::Registers;
struct Crm;
impl Registers for Crm {
    type Error=();
    fn read(&mut self,a:u32)->Result<u32,()> {
        if !matches!(a,0x40021000|0x40021004) {return Err(());}
        Ok(unsafe{core::ptr::read_volatile(a as *const u32)})
    }
    fn write(&mut self,a:u32,v:u32)->Result<(),()> {
        let old=self.read(a)?;
        let mask=if a==0x40021000 {1}else{3};
        if (old^v)&!mask!=0 || (a==0x40021000 && v&1==0) || (a==0x40021004 && v&3!=0) {return Err(());}
        unsafe {
            core::ptr::write_volatile(a as *mut u32,v);
            core::arch::asm!("dsb sy","isb sy",options(nostack,preserves_flags));
        }
        Ok(())
    }
}
#[unsafe(no_mangle)]
#[unsafe(link_section=".offline_candidate")]
pub extern "C" fn candidate_clock_handoff()->u32 {
    if zlink_core::clock_handoff::select_internal(&mut Crm,1_000_000).is_ok(){0}else{1}
}
