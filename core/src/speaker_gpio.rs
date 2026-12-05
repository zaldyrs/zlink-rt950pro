//! Reference amplifier GPIO model; pin mapping remains unverified electrically.
//! Both candidate amplifiers are disabled before selecting one. No TX or DAC.
use crate::reference_gpio::Registers;
const B:u32=0x40010c00;const E:u32=0x40011800;
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Amp{Pb8,Pe4}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Error<T>{Bus(T),Denied,Readback}
fn set<R:Registers>(r:&mut R,amp:Amp,on:bool)->Result<(),Error<R::Error>>{
    let (port,pin)=match amp{Amp::Pb8=>(B,8),Amp::Pe4=>(E,4)};
    r.write(port+if on{0x10}else{0x14},1<<pin).map_err(Error::Bus)?;
    let addr=port+if pin<8{0}else{4};let shift=(pin%8)*4;
    let old=r.read(addr).map_err(Error::Bus)?;
    r.write(addr,(old&!(0xf<<shift))|(2<<shift)).map_err(Error::Bus)?;
    let mode=r.read(addr).map_err(Error::Bus)?;
    let latch=r.read(port+0x0c).map_err(Error::Bus)?;
    if (mode>>shift)&0xf!=2||((latch&(1<<pin))!=0)!=on{return Err(Error::Readback);}
    Ok(())
}
pub fn disable<R:Registers>(r:&mut R)->Result<(),Error<R::Error>>{
    let a=set(r,Amp::Pb8,false);let b=set(r,Amp::Pe4,false);a.and(b)
}
/// Abstract bench operation only. Authorization represents a verified
/// electrical mapping and independent RF inhibition, not a runtime bypass.
pub fn select<R:Registers>(r:&mut R,amp:Amp,authorized:bool)->Result<(),Error<R::Error>>{
    if let Err(e)=disable(r){let _=disable(r);return Err(e);}
    if !authorized{return Err(Error::Denied);}
    match set(r,amp,true){Ok(())=>Ok(()),Err(e)=>{let _=disable(r);Err(e)}}
}
#[cfg(test)]
mod tests{
    extern crate std;
    use super::*;use std::{collections::BTreeMap,vec::Vec};
    #[derive(Default)]struct Fake{regs:BTreeMap<u32,u32>,writes:Vec<(u32,u32)>,fail_at:Option<usize>,ops:usize}
    impl Registers for Fake{
        type Error=();
        fn read(&mut self,a:u32)->Result<u32,()>{self.ops+=1;if self.fail_at==Some(self.ops){return Err(());}Ok(*self.regs.get(&a).unwrap_or(&0))}
        fn write(&mut self,a:u32,v:u32)->Result<(),()>{
            self.ops+=1;if self.fail_at==Some(self.ops){return Err(());}
            self.writes.push((a,v));
            for p in [B,E]{
                if a==p+0x10||a==p+0x14{
                    let l=self.regs.entry(p+0x0c).or_default();
                    if a==p+0x10{*l|=v;}else{*l&=!v;}
                    return Ok(());
                }
            }
            self.regs.insert(a,v);Ok(())
        }
    }
    #[test]fn inject_each_of_fifteen_selection_transactions(){
        for amp in [Amp::Pb8,Amp::Pe4]{
            for fail_at in 1..=15{
                let mut f=Fake{fail_at:Some(fail_at),..Fake::default()};
                assert!(select(&mut f,amp,true).is_err());
                assert_eq!(*f.regs.get(&(B+0x0c)).unwrap_or(&0)&(1<<8),0);
                assert_eq!(*f.regs.get(&(E+0x0c)).unwrap_or(&0)&(1<<4),0);
            }
        }
    }
    #[test]fn switching_from_active_amp_recovers_single_transaction_failure(){
        for previous in [Amp::Pb8,Amp::Pe4]{
            for offset in 1..=15{
                let mut f=Fake::default();select(&mut f,previous,true).unwrap();
                f.fail_at=Some(f.ops+offset);
                let next=match previous{Amp::Pb8=>Amp::Pe4,Amp::Pe4=>Amp::Pb8};
                assert!(select(&mut f,next,true).is_err());
                assert_eq!(*f.regs.get(&(B+0x0c)).unwrap_or(&0)&(1<<8),0);
                assert_eq!(*f.regs.get(&(E+0x0c)).unwrap_or(&0)&(1<<4),0);
            }
        }
    }
    #[test]fn only_one_amp_selected_and_denial_mutes(){
        let mut f=Fake::default();
        assert_eq!(select(&mut f,Amp::Pb8,false),Err(Error::Denied));
        assert!(!f.writes.iter().any(|(a,_)|*a==B+0x10||*a==E+0x10));
        select(&mut f,Amp::Pb8,true).unwrap();
        assert_eq!(f.read(B+0x0c),Ok(1<<8));assert_eq!(f.read(E+0x0c),Ok(0));
        select(&mut f,Amp::Pe4,true).unwrap();
        assert_eq!(f.read(B+0x0c),Ok(0));assert_eq!(f.read(E+0x0c),Ok(1<<4));
        disable(&mut f).unwrap();assert_eq!(f.read(E+0x0c),Ok(0));
    }
}
