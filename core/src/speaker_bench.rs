//! Bench speaker-test sequencer. Abstract backend only; no DAC or PA writes.
//! Requires explicit bench authorization and a verified local audio source.
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Error<E>{Denied,Invalid,Backend(E),Cleanup}
pub trait SpeakerBench{
    type Error;
    fn isolate_rf(&mut self)->Result<(),Self::Error>;
    fn amp(&mut self,on:bool)->Result<(),Self::Error>;
    fn local_tone(&mut self,on:bool)->Result<(),Self::Error>;
    /// Zero must clear the gain, including during cleanup.
    fn gain(&mut self,percent:u8)->Result<(),Self::Error>;
    fn wait_ms(&mut self,ms:u32)->Result<(),Self::Error>;
}
pub fn test<B:SpeakerBench>(b:&mut B,authorized:bool,volume:u8,ms:u32)->Result<(),Error<B::Error>>{
    if !authorized{return Err(Error::Denied);}
    if !(1..=20).contains(&volume)||!(100..=1000).contains(&ms){return Err(Error::Invalid);}
    let result=(||{
        b.amp(false)?;b.isolate_rf()?;b.local_tone(false)?;
        b.gain(volume)?;b.local_tone(true)?;b.amp(true)?;b.wait_ms(ms)
    })();
    let a=b.amp(false);let c=b.local_tone(false);let d=b.isolate_rf();let g=b.gain(0);
    if a.is_err()||c.is_err()||d.is_err()||g.is_err(){return Err(Error::Cleanup);}
    result.map_err(Error::Backend)
}
#[cfg(test)]
mod tests{
    extern crate std;
    use super::*;use std::vec::Vec;
    #[derive(Default)]struct Fake{calls:Vec<u8>,fail:u8}
    impl Fake{fn op(&mut self,n:u8)->Result<(),u8>{self.calls.push(n);if n==self.fail{Err(n)}else{Ok(())}}}
    impl SpeakerBench for Fake{
        type Error=u8;
        fn isolate_rf(&mut self)->Result<(),u8>{self.op(2)}
        fn amp(&mut self,on:bool)->Result<(),u8>{self.op(if on{6}else{1})}
        fn local_tone(&mut self,on:bool)->Result<(),u8>{self.op(if on{5}else{3})}
        fn gain(&mut self,_:u8)->Result<(),u8>{self.op(4)}
        fn wait_ms(&mut self,_:u32)->Result<(),u8>{self.op(7)}
    }
    #[test]fn bounded_tone_and_cleanup(){
        let mut f=Fake::default();
        assert_eq!(test(&mut f,false,10,500),Err(Error::Denied));assert!(f.calls.is_empty());
        assert_eq!(test(&mut f,true,21,500),Err(Error::Invalid));assert!(f.calls.is_empty());
        assert_eq!(test(&mut f,true,10,500),Ok(()));
        assert_eq!(f.calls,[1,2,3,4,5,6,7,1,3,2,4]);
    }
    #[test]fn every_failure_attempts_shutdown(){
        for fail in 1..=7{
            let mut f=Fake{fail,..Fake::default()};
            assert!(test(&mut f,true,10,500).is_err());
            assert!(f.calls.ends_with(&[1,3,2,4]));
        }
    }
}
