//! One-pass seek/survey execution using the existing finite Scan and
//! mocked receiver controller. A hit stops on that frequency; cancel mutes
//! and isolates through the controller. No audio unmute or TX.
use crate::{rx_scan::Scan,rx_plan::Plan,rx_controller::{Controller,RxBackend,Sample,Level,Error}};
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Threshold{Bk(i16),Si{dbuv:u8,snr:u8}}
impl Threshold{
    fn hit(self,s:Sample)->bool{
        s.valid&&match(self,s.level){
            (Self::Bk(t),Level::BkHalfDbm(v))=>v>=t,
            (Self::Si{dbuv,snr},Level::SiDbuv(v))=>v>=dbuv&&s.snr_db.is_some_and(|n|n>=snr),
            _=>false
        }
    }
    fn compatible(self,p:Plan)->bool{
        use crate::rx_plan::Receiver;
        matches!((self,p.path().receiver()),(Self::Bk(_),Receiver::Bk0|Receiver::Bk1)|(Self::Si{..},Receiver::Si4732))
    }
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Event{Tuning(Plan),Waiting,Sampled(Plan,Sample),Hit(Plan,Sample),Complete,Cancelled}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum SeekError<E>{Receiver(Error<E>),ThresholdMismatch,InvalidTiming}
pub struct Seek<B>{scan:Scan,rx:Controller<B>,threshold:Threshold,dwell:u64,current:Option<(Plan,u64)>,done:bool,stop_on_hit:bool}
impl<B:RxBackend> Seek<B>{
    pub fn new(scan:Scan,rx:Controller<B>,threshold:Threshold,dwell:u64,stop_on_hit:bool)->Result<Self,SeekError<B::Error>>{
        if dwell==0{return Err(SeekError::InvalidTiming);}
        Ok(Self{scan,rx,threshold,dwell,current:None,done:false,stop_on_hit})
    }
    pub fn tick(&mut self,now:u64)->Result<Event,SeekError<B::Error>>{
        if self.done{return Ok(Event::Complete);}
        if let Some((p,start))=self.current{
            let sample=match self.rx.poll(now){Ok(s)=>s,Err(e)=>{self.done=true;return Err(SeekError::Receiver(e));}};
            if now.saturating_sub(start)<self.dwell{return Ok(Event::Waiting);}
            if let Some(s)=sample{
                self.current=None;
                if self.stop_on_hit&&self.threshold.hit(s){self.done=true;return Ok(Event::Hit(p,s));}
                return Ok(Event::Sampled(p,s));
            }
            return Ok(Event::Waiting);
        }
        if let Some(p)=self.scan.next_plan(){
            if !self.threshold.compatible(p){
                self.done=true;self.rx.stop().map_err(SeekError::Receiver)?;
                return Err(SeekError::ThresholdMismatch);
            }
            if let Err(e)=self.rx.start(p,now){self.done=true;return Err(SeekError::Receiver(e));}
            self.current=Some((p,now));Ok(Event::Tuning(p))
        }else{
            self.done=true;self.rx.stop().map_err(SeekError::Receiver)?;Ok(Event::Complete)
        }
    }
    /// Cancel even after a hit, when the selected receiver is still active.
    pub fn cancel(&mut self)->Result<Event,SeekError<B::Error>>{
        self.done=true;self.current=None;self.rx.stop().map_err(SeekError::Receiver)?;Ok(Event::Cancelled)
    }
}
#[cfg(test)]
mod tests{
    use super::*;use crate::rx_plan::RxMode;
    struct Fake{hz:u32}
    impl RxBackend for Fake{
        type Error=();
        fn mute(&mut self)->Result<(),()>{Ok(())}
        fn isolate(&mut self)->Result<(),()>{Ok(())}
        fn configure_rx(&mut self,p:Plan)->Result<(),()>{self.hz=p.frequency().get();Ok(())}
        fn ready(&mut self)->Result<bool,()>{Ok(true)}
        fn sample(&mut self)->Result<Sample,()>{Ok(Sample{level:Level::BkHalfDbm(if self.hz==144_012_500{-180}else{-260}),snr_db:None,valid:true})}
    }
    fn seek(hit:bool,threshold:Threshold)->Seek<Fake>{
        Seek::new(Scan::new(144_000_000,144_025_000,12_500,RxMode::Nfm,false).unwrap(),Controller::new(Fake{hz:0},10,100).unwrap(),threshold,20,hit).unwrap()
    }
    #[test]fn seek_stops_at_hit(){
        let mut s=seek(true,Threshold::Bk(-220));
        assert!(matches!(s.tick(0),Ok(Event::Tuning(_))));
        assert_eq!(s.tick(10),Ok(Event::Waiting));
        assert!(matches!(s.tick(20),Ok(Event::Sampled(_, _))));
        s.tick(21).unwrap();
        assert!(matches!(s.tick(41),Ok(Event::Hit(p,_)) if p.frequency().get()==144_012_500));
        assert_eq!(s.cancel(),Ok(Event::Cancelled));
    }
    #[test]fn survey_is_finite_and_wrong_metric_rejected(){
        let mut s=seek(false,Threshold::Bk(-220));
        for n in 0..3{assert!(matches!(s.tick(n*30),Ok(Event::Tuning(_))));assert!(matches!(s.tick(n*30+20),Ok(Event::Sampled(_, _))));}
        assert_eq!(s.tick(90),Ok(Event::Complete));
        let mut s=seek(true,Threshold::Si{dbuv:30,snr:10});
        assert_eq!(s.tick(0),Err(SeekError::ThresholdMismatch));
    }
}
