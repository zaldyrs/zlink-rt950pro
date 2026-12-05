//! SI4732 FM/AM receiver command lifecycle; mock transport only.
//! AN332 command facts plus pinned RT-950 reference crystal timings.
//! SSB patch, physical reset/route, I2C bus ownership are not implemented.
use crate::{rx_plan::{Plan,Receiver,RxMode},rx_protocol::{si_tune,si_quality,SiQuality}};
pub trait Bus{
    type Error;
    /// Reset must be a bounded, board-reviewed operation in a future backend.
    fn reset(&mut self)->Result<(),Self::Error>;
    fn write(&mut self,data:&[u8])->Result<(),Self::Error>;
    fn read(&mut self,data:&mut[u8])->Result<(),Self::Error>;
    fn delay_ms(&mut self,ms:u32);
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Error<E>{Bus(E),CtsTimeout,TuneTimeout,Rejected,Identity,FrequencyMismatch,WrongMode,NotReady,Fault}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
enum State{Off,Powered(RxMode),Tuned(RxMode),Fault}
pub struct Si<B>{bus:B,state:State}
impl<B:Bus>Si<B>{
    pub fn new(bus:B)->Self{Self{bus,state:State::Off}}
    fn wait_cts(&mut self)->Result<u8,Error<B::Error>>{
        for _ in 0..120{
            let mut s=[0];
            self.bus.read(&mut s).map_err(Error::Bus)?;
            if s[0]&0x80!=0{
                return if s[0]&0x40!=0{Err(Error::Rejected)}else{Ok(s[0])};
            }
            self.bus.delay_ms(1);
        }
        Err(Error::CtsTimeout)
    }
    fn command(&mut self,c:&[u8],r:&mut[u8])->Result<(),Error<B::Error>>{
        self.bus.write(c).map_err(Error::Bus)?;
        self.wait_cts()?;
        if !r.is_empty(){
            self.bus.read(r).map_err(Error::Bus)?;
            if r[0]&0xc0!=0x80{return Err(Error::Rejected);}
        }
        Ok(())
    }
    fn fail<T>(&mut self,e:Error<B::Error>)->Result<T,Error<B::Error>>{
        self.state=State::Fault;
        // A future board reset implementation must leave RF/audio isolated.
        let _=self.bus.reset();
        Err(e)
    }
    pub fn power_up(&mut self,mode:RxMode)->Result<(),Error<B::Error>>{
        if self.state==State::Fault{return Err(Error::Fault);}
        if self.state!=State::Off{return Err(Error::NotReady);}
        let arg=match mode{RxMode::Wfm=>0x10,RxMode::Am=>0x11,_=>return Err(Error::WrongMode)};
        let result=(||{
            self.bus.reset().map_err(Error::Bus)?;
            self.wait_cts()?;
            self.command(&[0x01,arg,0x05],&mut[])?;
            self.bus.delay_ms(500);
            let mut rev=[0;9];self.command(&[0x10],&mut rev)?;
            if rev[1]!=32{return Err(Error::Identity);}
            Ok(())
        })();
        match result{Ok(())=>{self.state=State::Powered(mode);Ok(())},Err(e)=>self.fail(e)}
    }
    /// Start an isolated, muted receive session before any external route is connected.
    pub fn start_muted(&mut self,p:Plan)->Result<(),Error<B::Error>>{
        if p.path().receiver()!=Receiver::Si4732{return Err(Error::WrongMode);}
        self.power_up(p.mode())?;
        self.hard_mute(true)?;
        self.volume(0)?;
        self.tune(p)
    }
    /// Set a bounded bench gain while keeping the analog output hard-muted.
    /// The external amplifier remains under independent board control.
    pub fn bench_gain_muted(&mut self,percent:u8)->Result<(),Error<B::Error>>{
        if !matches!(self.state,State::Tuned(_)){return Err(Error::NotReady);}
        if percent>20{return Err(Error::Rejected);}
        self.hard_mute(true)?;
        self.volume(((u16::from(percent)*63+50)/100) as u8)
    }
    pub fn tune(&mut self,p:Plan)->Result<(),Error<B::Error>>{
        let mode=match self.state{State::Powered(m)|State::Tuned(m)=>m,State::Fault=>return Err(Error::Fault),_=>return Err(Error::NotReady)};
        if p.mode()!=mode||p.path().receiver()!=Receiver::Si4732{return Err(Error::WrongMode);}
        let t=si_tune(p).ok_or(Error::WrongMode)?;
        let status_op=if mode==RxMode::Wfm{0x22}else{0x42};
        let expected=(p.frequency().get()/if mode==RxMode::Wfm{10_000}else{1_000}) as u16;
        let result=(||{
            self.command(t.bytes(),&mut[])?;
            // Poll STC via GET_INT_STATUS, then acknowledge and check
            // actual readback frequency. Bounded calls, not wall time.
            for _ in 0..200{
                let mut status=[0];self.command(&[0x14],&mut status)?;
                if status[0]&1!=0{
                    let mut r=[0;8];self.command(&[status_op,1],&mut r)?;
                    if u16::from_be_bytes([r[2],r[3]])!=expected{return Err(Error::FrequencyMismatch);}
                    return Ok(());
                }
                self.bus.delay_ms(5);
            }
            Err(Error::TuneTimeout)
        })();
        match result{Ok(())=>{self.state=State::Tuned(mode);Ok(())},Err(e)=>self.fail(e)}
    }
    pub fn quality(&mut self)->Result<SiQuality,Error<B::Error>>{
        let mode=match self.state{State::Tuned(m)=>m,State::Fault=>return Err(Error::Fault),_=>return Err(Error::NotReady)};
        let mut r=[0;6];
        let result=self.command(&[if mode==RxMode::Wfm{0x23}else{0x43},0],&mut r)
            .and_then(|_|si_quality(&r,mode==RxMode::Wfm).ok_or(Error::Rejected));
        match result{Ok(q)=>Ok(q),Err(e)=>self.fail(e)}
    }
    /// Receiver analog output volume (0–63); no external amp control.
    pub fn volume(&mut self,v:u8)->Result<(),Error<B::Error>>{
        if !matches!(self.state,State::Powered(_)|State::Tuned(_)){return Err(Error::NotReady);}
        if v>63{return Err(Error::Rejected);}
        match self.command(&[0x12,0,0x40,0,0,v],&mut[]){Ok(())=>Ok(()),Err(e)=>self.fail(e)}
    }
    pub fn hard_mute(&mut self,on:bool)->Result<(),Error<B::Error>>{
        if !matches!(self.state,State::Powered(_)|State::Tuned(_)){return Err(Error::NotReady);}
        match self.command(&[0x12,0,0x40,1,0,if on{3}else{0}],&mut[]){Ok(())=>Ok(()),Err(e)=>self.fail(e)}
    }
    pub fn power_down(&mut self)->Result<(),Error<B::Error>>{
        if self.state==State::Fault{return Err(Error::Fault);}
        if self.state==State::Off{return Ok(());}
        match self.command(&[0x11],&mut[]){Ok(())=>{self.state=State::Off;Ok(())},Err(e)=>self.fail(e)}
    }
}
#[cfg(test)]
mod tests{
    extern crate std;
    use super::*;use std::vec::Vec;
    use crate::{FrequencyHz,rx_plan::plan};
    #[derive(Default)]struct Mock{writes:Vec<Vec<u8>>,resets:u32,busy:bool,stc:bool,bad_freq:bool,cmd:u8,reads:u32}
    impl Bus for Mock{
        type Error=();
        fn reset(&mut self)->Result<(),()>{self.resets+=1;self.cmd=0;Ok(())}
        fn write(&mut self,c:&[u8])->Result<(),()>{self.writes.push(c.to_vec());self.cmd=c[0];Ok(())}
        fn read(&mut self,r:&mut[u8])->Result<(),()>{
            self.reads+=1;r.fill(0);
            if self.busy{return Ok(());}
            r[0]=0x80;
            if self.cmd==0x14&&self.stc{r[0]|=1;}
            if r.len()==9{r[1]=32;}
            if r.len()==8{let hz=if self.bad_freq{7101u16}else if self.cmd==0x22{9950u16}else{7100u16};r[2..4].copy_from_slice(&hz.to_be_bytes());}
            if r.len()==6{r[2]=1;r[4]=42;r[5]=17;}
            Ok(())
        }
        fn delay_ms(&mut self,_:u32){}
    }
    fn p(hz:u32,m:RxMode)->Plan{plan(FrequencyHz::new(hz).unwrap(),m,false).unwrap()}
    #[test]fn am_lifecycle_and_frequency_readback(){
        let mut s=Si::new(Mock{stc:true,..Mock::default()});s.power_up(RxMode::Am).unwrap();
        s.tune(p(7_100_000,RxMode::Am)).unwrap();assert_eq!(s.quality().unwrap().rssi_dbuv,42);s.power_down().unwrap();
        assert_eq!(s.bus.writes.iter().map(|c|c[0]).collect::<Vec<_>>(),[1,0x10,0x40,0x14,0x42,0x43,0x11]);
    }
    #[test]fn fm_and_wrong_mode(){
        let mut s=Si::new(Mock{stc:true,..Mock::default()});s.power_up(RxMode::Wfm).unwrap();
        assert_eq!(s.tune(p(7_100_000,RxMode::Am)),Err(Error::WrongMode));
        s.tune(p(99_500_000,RxMode::Wfm)).unwrap();assert!(s.quality().unwrap().stereo.is_some());
    }
    #[test]fn busy_and_stc_timeouts_latch(){
        let mut s=Si::new(Mock{busy:true,..Mock::default()});assert_eq!(s.power_up(RxMode::Am),Err(Error::CtsTimeout));assert_eq!(s.bus.reads,120);
        let mut s=Si::new(Mock::default());s.power_up(RxMode::Am).unwrap();assert_eq!(s.tune(p(7_100_000,RxMode::Am)),Err(Error::TuneTimeout));
        assert_eq!(s.bus.writes.iter().filter(|c|c[0]==0x14).count(),200);
        assert_eq!(s.quality(),Err(Error::Fault));
    }
    #[test]fn volume_and_mute_require_power_and_strict_values(){
        let mut s=Si::new(Mock{stc:true,..Mock::default()});
        assert_eq!(s.volume(1),Err(Error::NotReady));
        s.power_up(RxMode::Am).unwrap();s.hard_mute(true).unwrap();
        s.volume(31).unwrap();assert_eq!(s.volume(64),Err(Error::Rejected));
        assert_eq!(s.bus.writes.last().unwrap().as_slice(),[0x12,0,0x40,0,0,31]);
        s.hard_mute(false).unwrap();
        assert_eq!(s.bus.writes.last().unwrap().as_slice(),[0x12,0,0x40,1,0,0]);
    }
    #[test]fn muted_session_and_bench_gain(){
        let mut s=Si::new(Mock{stc:true,..Mock::default()});
        s.start_muted(p(99_500_000,RxMode::Wfm)).unwrap();
        assert_eq!(s.bus.writes[2].as_slice(),[0x12,0,0x40,1,0,3]);
        assert_eq!(s.bus.writes[3].as_slice(),[0x12,0,0x40,0,0,0]);
        for _ in 0..16{assert!(s.quality().unwrap().valid);}
        let before=s.bus.writes.len();
        assert_eq!(s.bench_gain_muted(21),Err(Error::Rejected));
        assert_eq!(s.bus.writes.len(),before);
        s.bench_gain_muted(10).unwrap();
        assert_eq!(s.bus.writes.last().unwrap().as_slice(),[0x12,0,0x40,0,0,6]);
        s.bench_gain_muted(0).unwrap();s.power_down().unwrap();
        assert_eq!(s.quality(),Err(Error::NotReady));
        assert_eq!(s.bus.resets,1);
    }
    #[test]fn mismatched_tune_readback_latches(){
        let mut s=Si::new(Mock{stc:true,bad_freq:true,..Mock::default()});s.power_up(RxMode::Am).unwrap();
        assert_eq!(s.tune(p(7_100_000,RxMode::Am)),Err(Error::FrequencyMismatch));assert_eq!(s.bus.resets,2);
    }
}
