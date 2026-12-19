//! Pure register sequence for reference RX selectors only.
//! PA/TX/DAC and audio must be isolated by a separate prerequisite.
use crate::{reference_gpio::Registers,rx_board_lines::Lines,rx_plan::Path};
const A:u32=0x40010800;const B:u32=0x40010c00;const C:u32=0x40011000;const E:u32=0x40011800;
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Error<T>{Bus(T),Unsupported,UnsafeLines}
fn set<R:Registers>(r:&mut R,port:u32,pin:u32,high:bool)->Result<(),Error<R::Error>>{
    r.write(port+if high{0x10}else{0x14},1<<pin).map_err(Error::Bus)?;
    let addr=port+if pin<8{0}else{4};
    let sh=(pin%8)*4;
    let old=r.read(addr).map_err(Error::Bus)?;
    r.write(addr,(old&!(0xf<<sh))|(2<<sh)).map_err(Error::Bus)
}
/// Clear all receive selects before moving the reference SI inputs.
/// HF BK and relay activation remain deferred. No amplifier enable.
pub fn apply<R:Registers>(r:&mut R,lines:Lines)->Result<(),Error<R::Error>>{
    if lines.hf||lines.relay||lines.vhf&&lines.uhf{return Err(Error::UnsafeLines);}
    for (port,pin) in [(B,0),(E,12),(E,13),(C,4)]{set(r,port,pin,false)?;}
    set(r,A,7,lines.si_a)?;set(r,C,5,lines.si_b)?;
    if lines.vhf{set(r,B,0,true)?;}else if lines.uhf{set(r,E,12,true)?;}
    Ok(())
}
pub fn connect<R:Registers>(r:&mut R,path:Path)->Result<(),Error<R::Error>>{
    apply(r,Lines::for_path(path).ok_or(Error::Unsupported)?)
}
#[cfg(test)]
mod tests{
    extern crate std;
    use super::*;use std::vec::Vec;
    #[derive(Default)]struct Fake{writes:Vec<(u32,u32)>}
    impl Registers for Fake{
        type Error=();
        fn read(&mut self,_:u32)->Result<u32,()>{Ok(0)}
        fn write(&mut self,a:u32,v:u32)->Result<(),()>{self.writes.push((a,v));Ok(())}
    }
    #[test]fn rx_only_break_before_make(){
        let mut r=Fake::default();connect(&mut r,Path::BkUhf).unwrap();
        assert_eq!(r.writes[0],(B+0x14,1));assert_eq!(r.writes[2],(E+0x14,1<<12));
        assert_eq!(r.writes[12],(E+0x10,1<<12));
        assert!(!r.writes.contains(&(B+0x10,2)));
        assert!(!r.writes.contains(&(E+0x10,1<<7)));
    }
    #[test]fn invalid_lines_refused_before_writes(){
        let mut r=Fake::default();let mut l=Lines::isolated();l.vhf=true;l.uhf=true;
        assert_eq!(apply(&mut r,l),Err(Error::UnsafeLines));assert!(r.writes.is_empty());
    }
}
