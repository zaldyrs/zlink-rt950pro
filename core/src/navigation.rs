//! Logical A/B/C navigation. Physical matrix labels must be confirmed separately.
//! No hard-coded mapping or PTT action.
use crate::{ProfileId, diagnostic_input::{Debouncer,KeyEvent}};
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Error{InvalidMap,InputFault}
pub struct Navigation{keys:[u8;3],debounce:Debouncer,armed:bool,empty:u8}
impl Navigation{
    pub fn new(keys:[u8;3])->Result<Self,Error>{
        if keys.iter().any(|&k|k>=16)||keys[0]==keys[1]||keys[0]==keys[2]||keys[1]==keys[2]{
            return Err(Error::InvalidMap);
        }
        Ok(Self{keys,debounce:Debouncer::default(),armed:false,empty:0})
    }
    /// After boot, ghost keys or input loss, require three empty samples
    /// before accepting a new press. No action on a held key or release.
    pub fn sample(&mut self,raw:Option<u16>)->Result<Option<ProfileId>,Error>{
        let Some(raw)=raw else{self.disarm();return Err(Error::InputFault);};
        if raw.count_ones()>1{self.disarm();return Ok(None);}
        if !self.armed{
            self.empty=if raw==0{self.empty.saturating_add(1)}else{0};
            if self.empty>=3{self.armed=true;}
            return Ok(None);
        }
        let Some(KeyEvent::Press(k))=self.debounce.sample(raw)else{return Ok(None);};
        Ok(self.keys.iter().position(|&x|x==k).map(|i|[ProfileId::A,ProfileId::B,ProfileId::C][i]))
    }
    fn disarm(&mut self){self.armed=false;self.empty=0;self.debounce=Debouncer::default();}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn rejects_duplicate_and_out_of_range_mapping(){
        assert!(matches!(Navigation::new([0,0,2]),Err(Error::InvalidMap)));
        assert!(matches!(Navigation::new([0,1,16]),Err(Error::InvalidMap)));
    }
    #[test]fn held_boot_key_and_ghost_keys_require_release(){
        let mut n=Navigation::new([2,6,10]).unwrap();
        for _ in 0..8{assert_eq!(n.sample(Some(4)),Ok(None));}
        for _ in 0..3{assert_eq!(n.sample(Some(0)),Ok(None));}
        for _ in 0..2{assert_eq!(n.sample(Some(4)),Ok(None));}
        assert_eq!(n.sample(Some(4)),Ok(Some(ProfileId::A)));
        for _ in 0..4{assert_eq!(n.sample(Some(4)),Ok(None));}
        assert_eq!(n.sample(Some(68)),Ok(None));
        for _ in 0..5{assert_eq!(n.sample(Some(64)),Ok(None));}
        for _ in 0..3{n.sample(Some(0)).unwrap();}
        for _ in 0..2{assert_eq!(n.sample(Some(64)),Ok(None));}
        assert_eq!(n.sample(Some(64)),Ok(Some(ProfileId::B)));
    }
    #[test]fn input_failure_requires_rearming(){
        let mut n=Navigation::new([0,1,2]).unwrap();
        for _ in 0..3{n.sample(Some(0)).unwrap();}
        assert_eq!(n.sample(None),Err(Error::InputFault));
        for _ in 0..5{assert_eq!(n.sample(Some(4)),Ok(None));}
        for _ in 0..3{n.sample(Some(0)).unwrap();}
        for _ in 0..2{assert_eq!(n.sample(Some(4)),Ok(None));}
        assert_eq!(n.sample(Some(4)),Ok(Some(ProfileId::C)));
    }
}
