//! RX audio policy only. No audio driver, amp control, or RF writes.
//! Separate thresholds for each receiver's native signal metric.
use crate::rx_controller::{Level,Sample};
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Thresholds{
    Bk{open_half_dbm:i16,close_half_dbm:i16},
    Si{open_dbuv:u8,close_dbuv:u8,min_snr:u8},
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct Config{pub thresholds:Thresholds,pub open_ms:u64,pub hang_ms:u64,pub max_age_ms:u64}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Error{Thresholds,Timing,Volume}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct Decision{pub squelch_open:bool,pub volume:u8}
impl Decision{pub fn audible(self)->bool{self.squelch_open&&self.volume!=0}}
pub struct Gate{cfg:Config,volume:u8,open:bool,strong_since:Option<u64>,weak_since:Option<u64>,last:Option<u64>}
impl Gate{
    pub fn new(cfg:Config,volume:u8)->Result<Self,Error>{
        let ok=match cfg.thresholds{Thresholds::Bk{open_half_dbm,close_half_dbm}=>close_half_dbm<=open_half_dbm,
            Thresholds::Si{open_dbuv,close_dbuv,..}=>close_dbuv<=open_dbuv};
        if !ok{return Err(Error::Thresholds);}
        if cfg.max_age_ms==0||cfg.open_ms==0{return Err(Error::Timing);}
        if volume>100{return Err(Error::Volume);}
        Ok(Self{cfg,volume,open:false,strong_since:None,weak_since:None,last:None})
    }
    pub fn set_volume(&mut self,v:u8)->Result<(),Error>{if v>100{return Err(Error::Volume);}self.volume=v;Ok(())}
    pub fn reset(&mut self){self.open=false;self.strong_since=None;self.weak_since=None;self.last=None;}
    fn decision(&self)->Decision{Decision{squelch_open:self.open,volume:if self.open{self.volume}else{0}}}
    /// Call periodically, including during loss of samples. Timestamp is the
    /// acquisition time, not UI repaint time. Stale/invalid/wrong-unit data
    /// closes immediately. Reset on every retune or receiver change.
    pub fn update(&mut self,now:u64,input:Option<(u64,Sample)>)->Decision{
        let Some((t,s))=input else{self.reset();return self.decision();};
        if !s.valid||t>now||now-t>self.cfg.max_age_ms||self.last.is_some_and(|last|t<last){
            self.reset();return self.decision();
        }
        let (strong,weak)=match (self.cfg.thresholds,s.level){
            (Thresholds::Bk{open_half_dbm,close_half_dbm},Level::BkHalfDbm(v))=>(v>=open_half_dbm,v<close_half_dbm),
            (Thresholds::Si{open_dbuv,close_dbuv,min_snr},Level::SiDbuv(v))=>{
                let snr=s.snr_db.is_some_and(|n|n>=min_snr);(v>=open_dbuv&&snr,v<close_dbuv||!snr)
            },
            _=>{self.reset();return self.decision();}
        };
        if self.last.is_some_and(|last|t-last>self.cfg.max_age_ms){self.reset();}
        if self.last==Some(t){return self.decision();}
        self.last=Some(t);
        if self.open{
            if weak{let since=*self.weak_since.get_or_insert(t);if t-since>=self.cfg.hang_ms{self.open=false;self.strong_since=None;self.weak_since=None;}}
            else{self.weak_since=None;}
        }else if strong{
            let since=*self.strong_since.get_or_insert(t);
            if t-since>=self.cfg.open_ms{self.open=true;self.weak_since=None;}
        }else{self.strong_since=None;}
        self.decision()
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn gate()->Gate{Gate::new(Config{thresholds:Thresholds::Bk{open_half_dbm:-220,close_half_dbm:-230},open_ms:20,hang_ms:30,max_age_ms:50},70).unwrap()}
    fn s(v:i16)->Sample{Sample{level:Level::BkHalfDbm(v),snr_db:None,valid:true}}
    #[test]fn delay_hysteresis_hang_and_volume(){
        let mut g=gate();
        assert!(!g.update(0,Some((0,s(-210)))).audible());
        assert!(g.update(20,Some((20,s(-210)))).audible());
        assert!(g.update(30,Some((30,s(-225)))).audible());
        assert!(g.update(40,Some((40,s(-240)))).audible());
        assert!(!g.update(70,Some((70,s(-240)))).audible());
        g.update(80,Some((80,s(-210))));g.set_volume(0).unwrap();
        let d=g.update(100,Some((100,s(-210))));assert!(d.squelch_open&&!d.audible());
    }
    #[test]fn missing_stale_wrong_unit_and_repeated_data(){
        let mut g=gate();g.update(0,Some((0,s(-200))));
        assert!(!g.update(30,Some((0,s(-200)))).audible());
        assert!(g.update(30,Some((30,s(-200)))).audible());
        assert!(!g.update(81,Some((30,s(-200)))).audible());
        assert!(!g.update(82,Some((82,Sample{level:Level::SiDbuv(60),snr_db:Some(30),valid:true}))).audible());
        assert!(!g.update(83,None).audible());
    }
    #[test]fn si_requires_snr(){
        let mut g=Gate::new(Config{thresholds:Thresholds::Si{open_dbuv:30,close_dbuv:25,min_snr:10},open_ms:10,hang_ms:0,max_age_ms:50},50).unwrap();
        let sample=|snr|Sample{level:Level::SiDbuv(45),snr_db:snr,valid:true};
        g.update(0,Some((0,sample(Some(15)))));
        assert!(g.update(10,Some((10,sample(Some(15))))).audible());
        assert!(!g.update(11,Some((11,sample(None)))).audible());
    }
}
